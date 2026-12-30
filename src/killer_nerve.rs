// Nerve and quick feet (Jon, 27 Dec 2026: "lets make it 450 hp but give them more nerve and mobility in a fight"). Until then four rounds
// of the rifle sent a hunter running, 3 to 5 seconds into a fight, with its unplated back to him.
//
// Now it leaps aside when he has his gun on it, keeping its plated front to him; a burst sends it behind something, not away, and it comes
// out again on another side; and when it does run for its life it leaps from side to side and folds its plates over its back.
// `ISLA_NERVE=off` leaves the leaps and the ducking out. A child of killer_fight.rs. The numbers are mine.
use super::*;

/// A leap: how fast, for how long, and how long until the next (longer as it tires). It has to see the gun on it first, for so long.
const LEAPS: f32 = 270.0;
const LEAP_SECS: f32 = 0.28;
const LEAP_AGAIN: (f32, f32) = (0.9, 1.9);
const LEAP_SEES: f32 = 0.18;
/// Among many men it minds every gun on it, and leaps nearly all the time (Jon, 30 Dec 2026, of the version of 27 Dec: "really good at range and dodged
/// bullets all the time and skirmished").
const LEAP_ON: (f32, f32) = (0.35, 0.95);
/// How nearly his gun must point at it (radians).
const ON_IT: f32 = 0.2;
/// What it takes in a few seconds before it ducks, how soon it does so again, how long it may take to get behind something, how long it
/// stays there, and how long it takes coming round.
const DUCKS_AT: f32 = 40.0;
const DUCK_AGAIN: f32 = 6.0;
const DUCK_SECS: f32 = 3.5;
/// How fast it dives for it, its plates folded over its back as when it runs.
pub(super) const DIVES: f32 = 165.0;
const LIES_LOW: (f32, f32) = (0.7, 1.5);
const COMES_ROUND: f32 = 4.5;
const ROUND_AT: (f32, f32) = (170.0, 260.0);

#[derive(Clone, Copy, Debug)]
pub enum Duck {
    /// Behind something: where, and until when at most.
    To((f32, f32), f32),
    /// There, out of his sight, until then.
    Low(f32),
    /// Out again on another side of him: where, and until when at most.
    Round((f32, f32), f32),
}

pub fn on() -> bool {
    !nerve_off()
}

fn nerve_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_NERVE").map_or(false, |v| v == "off"))
}

impl World {
    /// Leaps aside, now and then, from a gun that points at it.
    pub(super) fn leaps(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, dt: f32) {
        let a = &mut k.arms;
        a.leap_t -= dt;
        a.leap = a.leap.map(|l| (l.0 - dt, l.1)).filter(|l| l.0 > 0.0);
        let runs = k.plan == Plan::Break && a.grim > 0.0 || a.stalk.map_or(false, |s| s.way == stalk::Way::Away);
        if nerve_off() || a.bold > 0.0 || a.leap.is_some() || a.beam.is_some() || !(k.plan == Plan::Fight || runs) || self.indoors(c.x, c.y) {
            return;
        }
        let Some(g) = k.seen else { return };
        // (killer_pack.rs)
        let many = self.keeps_off(c.id);
        let gun = self.muster.guns.iter().find(|q| q.0 == c.id).filter(|_| many);
        let g = gun.map_or(g, |q| Glimpse { x: q.1, y: q.2, ..g });
        let d = dist(g.x, g.y, c.x, c.y);
        // (one that runs has its back to him: it goes by the shots that strike about it)
        let armed = self.spy.as_ref().map_or(false, |s| s.gun().is_some() || s.tool == Tool::Bow);
        let aimed = gun.is_some() || armed && (60.0..600.0).contains(&d) && if runs { a.smart > 1.0 } else { k.sees && turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < ON_IT };
        a.aimed_t = if aimed { a.aimed_t + dt } else { 0.0 };
        if a.leap_t > 0.0 || a.aimed_t < LEAP_SEES {
            return;
        }
        // to the side its way lies on, if there is room
        let away = (c.y - g.y).atan2(c.x - g.x);
        let goal = turn_between((k.goal.1 - c.y).atan2(k.goal.0 - c.x), away);
        let first = if goal.abs() < 0.3 || goal.abs() > 2.8 { if h.rng.chance(0.5) { 1.0 } else { -1.0 } } else { goal.signum() };
        let lean = h.rng.range(1.15, 1.75);
        let far = LEAPS * LEAP_SECS + 14.0;
        let way = [first, -first].into_iter().map(|s| away + s * lean).find(|a| {
            let p = (c.x + a.cos() * far, c.y + a.sin() * far);
            self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.2 && !self.wall_between(c.x, c.y, p.0, p.1) && !self.rock_grid.any(p.0, p.1, 70.0, |i| dist(p.0, p.1, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 12.0)
        });
        k.arms.leap_t = { let q = if many { LEAP_ON } else { LEAP_AGAIN }; h.rng.range(q.0, q.1) } * (1.0 + 0.5 * k.tired());
        if let Some(a) = way {
            k.arms.leap = Some((LEAP_SECS, a));
            h.tally.leaps += 1;
        }
    }

    /// A burst has hurt it: behind something, and out again elsewhere. True while that is all it does; `Some(true)`: it stands still.
    pub(super) fn ducks(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) -> Option<bool> {
        if nerve_off() {
            return None;
        }
        let now = self.time;
        let (d, away) = (dist(c.x, c.y, g.x, g.y), (c.y - g.y).atan2(c.x - g.x));
        if k.arms.duck.is_none() && k.arms.bold <= 0.0 && k.arms.smart > DUCKS_AT && k.arms.gathers.is_none() && now >= k.arms.duck_at && d > 60.0 {
            k.arms.duck_at = now + DUCK_AGAIN;
            if let Some(p) = self.to_cover(h, c, (g.x, g.y), away).filter(|p| dist(p.0, p.1, c.x, c.y) < 340.0) {
                k.arms.duck = Some(Duck::To(p, now + DUCK_SECS));
                k.arms.rush = 0.0;
                h.tally.ducks += 1;
                h.jot(now, c, "ducks", "", p);
            }
        }
        let low = |h: &mut Hunt| Duck::Low(now + h.rng.range(LIES_LOW.0, LIES_LOW.1));
        match k.arms.duck? {
            Duck::To(p, until) => {
                (k.goal, k.pace) = (p, DIVES);
                if now > until || dist(c.x, c.y, p.0, p.1) < 20.0 {
                    k.arms.duck = if k.sees { None } else { Some(low(h)) };
                }
                Some(false)
            }
            Duck::Low(until) => {
                k.pace = 0.0;
                if k.sees {
                    // (he has come after it)
                    k.arms.duck = None;
                    k.arms.shoot_t = k.arms.shoot_t.min(0.2);
                } else if now > until {
                    let side = if h.rng.chance(0.5) { 1.0 } else { -1.0 };
                    let at = (0..16).map(|n| {
                        let (a, r) = (away + side * h.rng.range(0.9, 2.3) * if n < 10 { 1.0 } else { -1.0 }, h.rng.range(ROUND_AT.0, ROUND_AT.1));
                        (g.x + a.cos() * r, g.y + a.sin() * r)
                    }).find(|p| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) <= 0.3 && !self.indoors(p.0, p.1));
                    k.arms.duck = at.map(|p| Duck::Round(p, now + COMES_ROUND));
                    // (ready to fire as it comes out)
                    k.arms.shoot_t = k.arms.shoot_t.min(0.6);
                    k.arms.green_t = k.arms.green_t.min(1.0);
                }
                Some(true)
            }
            Duck::Round(p, until) => {
                (k.goal, k.pace) = (p, CHARGE);
                if k.sees || now > until || dist(c.x, c.y, p.0, p.1) < 25.0 {
                    k.arms.duck = None;
                    k.arms.spot_t = 0.0;
                    return None;
                }
                Some(false)
            }
        }
    }
}

impl Killer {
    /// The way it leaps just now, and how fast.
    pub fn leaping(&self) -> Option<(f32, f32)> {
        self.arms.leap.map(|l| (l.1, LEAPS))
    }
}
