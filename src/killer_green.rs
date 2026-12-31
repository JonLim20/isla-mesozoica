// The hunter killers' second gun (Jon, 27 Dec 2026): "a slow moving green pulse weapon that creates 3 homing pulses. They home slightly,
// but then commit to heading straight ahead once 2/3rds to me". Only at a target out of doors, "as they impact walls".
//
// It is there to keep him moving: it fires them while its rifle recovers and goes round him as they fly. They are slow enough to be seen
// coming, turn after him only a little, and burn white from the moment they fly straight: that is when to step aside. A wall, a rock or
// an animal in the way stops them. `ISLA_GREEN=off` leaves them out, to compare.

use super::*;

/// How many*, how far apart they set off (radians), how fast they fly (he walks at 45 and runs at 79), and how far they turn after him
/// in a second (radians).
pub const HOW_MANY_GREEN: usize = 3;
const FAN: f32 = 0.40;
pub const GREEN_SPEED: f32 = 115.0;
const TURNS: f32 = 0.75;
/// They turn after him for this share of the way to him, and then fly straight on.*
pub const COMMITS: f32 = 2.0 / 3.0;
/// What one does to him (not enough by itself to send the hunters off content, as a hit of the rifle does), how big it is, how long it flies.
const GREEN_HURTS: f32 = 18.0;
pub const GREEN_R: f32 = 6.0;
const GREEN_SECS: f32 = 5.5;
/// They gather for so long, and it needn't stand for that: a good shot would have driven it off by then. It fires from so near to so far, and not again for so long.
pub const GATHERS: f32 = 0.7;
const GREEN_FROM: (f32, f32) = (140.0, 460.0);
const GREEN_AGAIN: (f32, f32) = (9.0, 13.0);
/// Only while the rifle has so long to go yet. As a fight begins it opens with them this often, and so soon: they take 2 s from there
/// to reach him, so it still never strikes in the moment it finds him.
const RIFLE_RESTS: f32 = 1.6;
/// Those that burst: what one does to whatever it strikes and to all else within `fight::BURST` of it; from so near to so far; they fly on for so much
/// more than the way it was to him, and go off there; and among many men each hunter waits so many times as long between them.
const BURST_HURTS: (f32, f32) = (18.0, 10.0);
const BURST_FROM: (f32, f32) = (75.0, 760.0);
const FLIES_ON: f32 = 1.3;
const GOOD_FOR: f32 = 3.0;
const MANY_AGAIN: f32 = 0.65;
const OPENS: (f32, f32) = (0.75, 0.4);
/// How long the splash of one shows.
pub const SPLASH: f32 = 0.45;

#[derive(Clone, Copy, Debug)]
pub struct Green {
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub t: f32,
    /// How far it was to him as it was fired, how far it has flown, and whether it flies straight by now.
    pub far: f32,
    pub went: f32,
    pub set: bool,
    /// He rolled clear of this one: it is past him.
    past: bool,
    pub by: u32,
    /// Which of the three.
    pub n: u8,
    /// Which salvo.
    pub salvo: u32,
}

impl Green {
    /// One on its way. (For checks and pictures.)
    pub fn at(p: (f32, f32), a: f32, far: f32) -> Green {
        Green { x: p.0, y: p.1, a, t: 0.0, far, went: 0.0, set: false, past: false, by: 0, n: 0, salvo: 0 }
    }
}

pub fn green_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_GREEN").map_or(false, |v| v == "off"))
}

impl World {
    /// Whether this is a moment for them: he is in its sight and out of doors, with nothing in the way of any of the three, and neither
    /// rifle is about to fire.
    fn wants_green(&self, h: &Hunt, k: &Killer, c: &Creature, g: &Glimpse, d: f32) -> bool {
        let (ux, uy) = ((g.x - c.x) / d.max(1.0), (g.y - c.y) / d.max(1.0));
        let (bursts, many) = (self.pulses_burst(h), self.keeps_off(k.id));
        let from = if bursts { BURST_FROM } else { GREEN_FROM };
        !green_off()
            && self.knows_well(h, k, g)
            && k.since > OPENS.1
            && !k.arms.melee_only
            && k.arms.truce <= 0.0
            && k.arms.green_t <= 0.0
            // (under fire they come first: it needn't stand still for them; and so they do where they burst)
            && (bursts || nerve::on() && k.arms.smart > TOO_HOT || k.arms.shoot_t > if k.since < SIZES_UP { 0.0 } else { RIFLE_RESTS })
            && (from.0..from.1).contains(&d)
            && (many || h.show.greens.is_empty())
            && h.killers.iter().filter(|q| !many || q.id == k.id).all(|q| q.arms.beam.map_or(true, |b| b.at.is_some()))
            && !self.indoors(g.x, g.y)
            && !self.indoors(c.x, c.y)
            // (one that bursts does its harm at a corner too: it is enough that the middle one gets by)
            && [-26.0, 0.0, 26.0].iter().all(|s| bursts && *s != 0.0 || !self.blocks_green((c.x, c.y), (g.x - uy * s, g.y + ux * s)))
            // (among many men whoever is in the way will do)
            && (many || self.nothing_between(c, uy.atan2(ux), d))
    }

    /// It sees him; or, where they burst, it knew a moment ago where he was (of many men, by what it heard as well): they find the rest of the way.
    fn knows_well(&self, h: &Hunt, k: &Killer, g: &Glimpse) -> bool {
        k.sees || self.pulses_burst(h) && self.time - g.at < if self.keeps_off(k.id) { GOOD_FOR } else { 1.0 }
    }

    /// A wall or a rock between two places.
    fn blocks_green(&self, p: (f32, f32), q: (f32, f32)) -> bool {
        if self.wall_between(p.0, p.1, q.0, q.1) {
            return true;
        }
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        let m = ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
        self.rock_grid.any(m.0, m.1, l2.sqrt() * 0.5 + 60.0, |i| {
            let r = &self.rocks[i];
            let t = (((r.x - p.0) * dx + (r.y - p.1) * dy) / l2).clamp(0.0, 1.0);
            dist(p.0 + dx * t, p.1 + dy * t, r.x, r.y) < r.r * 0.9
        })
    }

    /// They gather as it goes, and it lets all three go at once.
    pub(in super::super) fn fires_green(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        let (d, to) = (dist(c.x, c.y, g.x, g.y), (g.y - c.y).atan2(g.x - c.x));
        let Some(began) = k.arms.gathers.filter(|t| self.time - t < GATHERS + 0.2) else {
            k.arms.gathers = None;
            if self.wants_green(h, k, c, g, d) {
                if k.since < SIZES_UP && !h.rng.chance(OPENS.0) {
                    k.arms.green_t = 2.0;
                    return;
                }
                k.arms.gathers = Some(self.time);
                self.says("killer_green_charge", 1.0, c.x, c.y, 1300.0);
            }
            return;
        };
        // (he may have gone in, or behind something, meanwhile)
        if !self.knows_well(h, k, g) || self.indoors(g.x, g.y) {
            (k.arms.gathers, k.arms.green_t) = (None, 1.5);
            return;
        }
        if self.time - began < GATHERS {
            return;
        }
        k.arms.gathers = None;
        if self.pulses_burst(h) {
            k.arms.choice.rifle = h.rng.chance(choice::RIFLE_FIRST);
        }
        k.arms.green_t = { let again = if self.pulses_burst(h) { SOON_GREEN } else { GREEN_AGAIN }; h.rng.range(again.0, again.1) * if self.keeps_off(k.id) { MANY_AGAIN } else { 1.0 } };
        k.arms.spot_t = 0.0;
        let salvo = h.tally.greens + 1;
        for n in 0..HOW_MANY_GREEN {
            let a = to + (n as f32 - (HOW_MANY_GREEN as f32 - 1.0) * 0.5) * FAN;
            h.show.greens.push(Green { x: c.x + a.cos() * 16.0, y: c.y + a.sin() * 16.0, a, t: 0.0, far: d, went: 16.0, set: false, past: false, by: c.id, n: n as u8, salvo });
        }
        h.tally.greens += HOW_MANY_GREEN as u32;
        h.jot(self.time, c, "green pulses", format!("three at him, {d:.0} away"), (g.x, g.y));
        self.says("killer_green", 1.0, c.x, c.y, 2500.0);
    }

    /// Whether a green pulse misses the man `id` because he crouches or lies (spy.rs, `MISSES`). The same for as long
    /// as it is by him, so that each has one chance at him.
    fn passes_over(&self, id: u32, salvo: u32, n: u8) -> bool {
        let often = self.often_missed(id);
        often > 0.0 && Rng::new((id as u64) << 32 ^ (salvo as u64) << 8 ^ n as u64).chance(often)
    }

    /// (For the checks.)
    pub fn greens_for_test(&mut self, h: &mut Hunt, show: &mut Show, dt: f32) {
        self.greens_fly(h, show, dt);
    }

    /// One has struck something at `p`: where they burst, all about it is hurt too.
    fn green_bursts(&mut self, h: &mut Hunt, show: &mut Show, by: u32, p: (f32, f32), but: Option<u32>) {
        if !self.pulses_burst(h) {
            return;
        }
        let Some(c) = self.get(by).copied() else { return };
        h.show = std::mem::take(show);
        if self.pulse_bursts(h, &c, p, BURST_HURTS.1, but, "hunter killer's green pulse") {
            h.tally.near_hits += 1;
        }
        *show = std::mem::take(&mut h.show);
    }

    /// They fly on.
    pub(super) fn greens_fly(&mut self, h: &mut Hunt, show: &mut Show, dt: f32) {
        for q in &mut show.splashes {
            q.2 += dt;
        }
        show.splashes.retain(|q| q.2 < SPLASH);
        let bursts = self.pulses_burst(h);
        let hurts = if bursts { BURST_HURTS.0 } else { GREEN_HURTS };
        let mut left = Vec::new();
        for mut p in std::mem::take(&mut show.greens) {
            let him = self.spy.as_ref().and_then(|s| self.get(s.id)).copied();
            p.t += dt;
            if let Some(m) = him.filter(|_| !p.set) {
                let d = dist(p.x, p.y, m.x, m.y);
                if p.went >= p.far * COMMITS || d <= p.far * (1.0 - COMMITS) {
                    p.set = true;
                } else if !self.wall_between(p.x, p.y, m.x, m.y) {
                    // (they lead him by the way he goes: whoever keeps to it is hit, whoever changes it as they turn bright isn't)
                    let ahead = d / GREEN_SPEED;
                    let off = turn_between((m.y + m.vy * ahead - p.y).atan2(m.x + m.vx * ahead - p.x), p.a);
                    p.a += off.clamp(-TURNS * dt, TURNS * dt);
                }
            }
            let was = (p.x, p.y);
            let go = GREEN_SPEED * dt;
            (p.x, p.y, p.went) = (p.x + p.a.cos() * go, p.y + p.a.sin() * go, p.went + go);
            if self.blocks_green(was, (p.x, p.y)) {
                show.splashes.push((was.0, was.1, 0.0));
                self.says("killer_green_hit", 0.5, p.x, p.y, 900.0);
                self.green_bursts(h, show, p.by, was, None);
                continue;
            }
            // (never through a wall: one on the other side of it isn't touched)
            if let Some(m) = him.filter(|m| !p.past && dist(m.x, m.y, p.x, p.y) < m.radius() + GREEN_R && !self.wall_between(m.x, m.y, p.x, p.y)) {
                if !self.passes_over(m.id, p.salvo, p.n) && self.hurts_him(h, hurts, "hunter killer's green pulse") {
                    h.tally.green_hits += 1;
                    h.file(p.by).hits += 1;
                    h.tell(self.time, p.by, "Hit you with a green pulse.".into());
                    show.splashes.push((p.x, p.y, 0.0));
                    self.says("killer_green_hit", 1.0, p.x, p.y, 900.0);
                    let him = Some(m.id);
                    self.green_bursts(h, show, p.by, (p.x, p.y), him);
                    continue;
                }
                p.past = true;
            }
            let mut near = Vec::new();
            self.creature_grid.query(p.x, p.y, 60.0, &mut near);
            let who = near.iter().map(|&j| j as usize).find(|&j| {
                let q = &self.creatures[j];
                q.alive && !self.muster.rolls.contains(&q.id) && !self.passes_over(q.id, p.salvo, p.n) && !self.is_him(q.id) && !self.is_killer(q.id) && dist(q.x, q.y, p.x, p.y) < q.radius() * q.draw_scale() + GREEN_R * 0.5
            });
            if let Some(j) = who {
                if let Some(c) = self.get(p.by).copied() {
                    self.killer_hurts(h, j, hurts, &c, 0.0);
                }
                show.splashes.push((p.x, p.y, 0.0));
                self.says("killer_green_hit", 0.6, p.x, p.y, 900.0);
                let struck = Some(self.creatures[j].id);
                self.green_bursts(h, show, p.by, (p.x, p.y), struck);
                continue;
            }
            if bursts && p.went > p.far * FLIES_ON + 40.0 {
                show.splashes.push((p.x, p.y, 0.0));
                self.says("killer_green_hit", 0.5, p.x, p.y, 900.0);
                self.green_bursts(h, show, p.by, (p.x, p.y), None);
            } else if bursts || p.t < GREEN_SECS {
                left.push(p);
            } else {
                show.splashes.push((p.x, p.y, SPLASH * 0.3));
            }
        }
        show.greens = left;
    }
}

impl Killer {
    /// How far they have gathered, 0 to 1. (For the pictures.)
    pub fn gathering(&self, now: f32) -> Option<f32> {
        self.arms.gathers.map(|t| (now - t) / GATHERS).filter(|v| *v <= 1.15)
    }
}
