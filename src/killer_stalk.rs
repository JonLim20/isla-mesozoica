// Dread (Jon, 27 Dec 2026, after a fight that nearly killed him and hadn't frightened him: "no fear in the fights, because I always open with
// a revolver burst, which is enough to send it running"). What frightens him is not knowing where it is.
//
// - *It answers a burst*: it shakes off the bang and charges him, much faster than before, or dives for cover.
// - *It vanishes* when he hurts it badly, where it used to flee across the open: behind a building, if there is one, and roars from there,
//   out of his sight. That is the last he hears of it for a while.
// - *It stalks him*: from hiding place to hiding place, round to where he isn't looking, and strikes from behind, or when his hands are
//   full, or when he stands in a doorway; or, when it has waited long enough, it looks round its corner and fires. It goes by what it sees
//   and hears of him, no more. If he gets into a building or it loses him, it searches for him as ever.
// - *The last charge*: close to death it comes at him once with all it has left, and only then gets away.
//
// `ISLA_STALK=off` leaves all this out. A child of killer_fight.rs. The numbers are mine.
use super::*;

/// How fast it comes at him with its teeth (94 before), and in its last charge; and how fast it runs for its life while he may see it.
pub const RUSHES: f32 = 165.0;
const FRENZIED: f32 = 185.0;
pub const FLEES: f32 = 140.0;
/// It answers his burst from so far off at most, so often of ten with a charge, and no sooner again than this.
const ANSWERS: f32 = 270.0;
const CHARGES: f32 = 0.65;
const ANSWERS_AGAIN: f32 = 20.0;
/// What it takes in a few seconds before it vanishes, 
pub const VANISHES: f32 = 90.0;
/// How long it takes at most to get out of his sight, the whole of a stalk, and how long it may have been without word of him.
const AWAY_SECS: f32 = 6.0;
const GONE: f32 = 175.0;
/// It takes cover this near, if there is any, and goes backwards to it with its face to him.
const DASHES: (f32, f32) = (35.0, 260.0);
/// Under this share of its health it goes to eat for its wounds' sake, once it has lost him.
const FEEDS_AT: f32 = 0.4;
const STALKS: f32 = 50.0;
const NO_WORD: f32 = 24.0;
/// With no word of him for so long it creeps up to where he was, for another look.
const LOOKS_AGAIN: f32 = 4.0;
const LIES_THERE: f32 = 12.0;
/// How far round him it goes, how fast (its steps are heard), and how long it waits in one place.
const ROUND: (f32, f32) = (170.0, 330.0);
const CREEPS: f32 = 78.0;
const WAITS: (f32, f32) = (2.0, 5.5);
/// How often, when it has waited long enough, it comes at him from round its corner; else it looks round it and fires, or goes on to another.
const OUT_OF_HIDING: f32 = 0.7;
/// It strikes from so near, and calls it behind him when he faces so far away from it.
const STRIKES: f32 = 330.0;
const BEHIND: f32 = 1.9;
/// Among many men it lies in wait farther off, and shoots from there.
const FAR_ROUND: (f32, f32) = (480.0, 680.0);
const FAR_STRIKES: f32 = 820.0;
/// The last charge: at this share of its health, from so far off, for so long, and how often it bites. It has another in it once it is well again.
const LAST_FROM: f32 = 280.0;
const LAST_SECS: f32 = 10.0;
const LAST_BITES: f32 = 1.3;
const WELL_AGAIN: f32 = 0.6;
/// By the door of a house he is in: how long it waits there, how often it then goes to another, from how near it goes for him when it sees
/// him, and after how long without word of him it looks through the rooms instead of coming at him.
const BY_A_DOOR: (f32, f32) = (2.5, 7.0);
const ANOTHER_DOOR: f32 = 0.35;
const AT_THE_DOOR: f32 = 130.0;
const LOOKS_FOR_HIM: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Out of his sight.
    Away,
    /// Round him, unseen.
    Round,
    /// In hiding, waiting for its moment.
    Near(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Stalk {
    pub way: Way,
    at: (f32, f32),
    since: f32,
    began: f32,
    /// It has had enough, and is off for good once it is out of his sight.
    leaves: bool,
    /// The house he is in and the door it waits by.
    door: Option<(usize, usize)>,
}

impl Stalk {
    pub(super) fn began(&self) -> f32 {
        self.began
    }
}

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    nerve::on() && *ON.get_or_init(|| std::env::var("ISLA_STALK").map_or(true, |v| v != "off"))
}

/// Under what share of its health it goes to eat rather than after him.
pub fn feeds_at() -> f32 {
    if on() { FEEDS_AT } else { 0.62 }
}

/// Whether it keeps its face to him whichever way it goes: giving ground, and in sight of him (it doesn't turn its back on him to change places).
pub fn backs(k: &Killer) -> bool {
    on() && k.plan == Plan::Fight && k.arms.stalk.map_or(k.sees, |s| !s.leaves && (k.sees || s.way == Way::Away))
}

/// So taken up with stalking him or its last charge that nothing else counts.
pub fn intent(k: &Killer) -> bool {
    k.plan == Plan::Fight && (k.arms.stalk.is_some() || k.arms.frenzy > 0.0)
}

impl World {
    /// Whether he, standing at `from`, could see it at `p`.
    pub(in super::super) fn shows_at(&self, from: (f32, f32), p: (f32, f32), r: f32) -> bool {
        self.view_share(from.0, from.1, p.0, p.1) > 0.0 && self.line_of_sight(from.0, from.1, p.0, p.1) && !self.view_blocked(from.0, from.1, p.0, p.1, r)
    }

    /// Whether `p` is in a doorway: a room on one side, another or the open on the other, and no wall in between.
    fn in_doorway(&self, p: (f32, f32)) -> bool {
        let Some(n) = self.nav.as_ref() else { return false };
        (0..4).any(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let (q, r) = ((p.0 + a.cos() * 16.0, p.1 + a.sin() * 16.0), (p.0 - a.cos() * 16.0, p.1 - a.sin() * 16.0));
            n.room_at(q.0, q.1) != n.room_at(r.0, r.1) && !self.wall_between(q.0, q.1, r.0, r.1)
        })
    }

    /// The bang of his burst has worn off: at him, or out of his sight.
    pub(super) fn answers_burst(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let Some(g) = k.seen.filter(|g| on() && k.plan == Plan::Fight && self.time - g.at < 2.0 && self.time >= k.arms.answer_at) else { return };
        if k.arms.frenzy > 0.0 || c.health < VIGOUR * (ENOUGH + 0.05) {
            return;
        }
        k.arms.answer_at = self.time + ANSWERS_AGAIN;
        if dist(c.x, c.y, g.x, g.y) < ANSWERS && k.arms.truce <= 0.0 && !self.holds_off(h, k, &g) && h.rng.chance(CHARGES) {
            k.arms.bite_t = 0.0;
            self.strikes(h, k, c, "at your burst");
        } else {
            self.vanishes(h, k, c, &g);
        }
    }

    /// At him with its teeth, and it means it: his fire doesn't turn it.
    pub(super) fn strikes(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, why: &'static str) {
        // (its teeth don't reach him up a tree: it keeps to what it can shoot)
        if self.spy.as_ref().map_or(false, |s| s.treed()) {
            k.arms.bite_t = k.arms.bite_t.max(2.0);
            return;
        }
        if c.health < VIGOUR * ENOUGH && self.last_charge(h, k, c, true) {
            return;
        }
        let d = k.seen.map_or(200.0, |g| dist(c.x, c.y, g.x, g.y));
        // (many men: out of hiding with the rifle, not with its teeth)
        if self.keeps_off(k.id) && d > 110.0 {
            (k.arms.stalk, k.arms.duck, k.arms.hide_t) = (None, None, 0.0);
            k.arms.shoot_t = k.arms.shoot_t.min(0.1);
            return;
        }
        k.arms.stalk = None;
        k.arms.duck = None;
        k.arms.rush = d / 75.0 + 1.5;
        k.arms.bold = k.arms.rush;
        k.arms.smart = 0.0;
        h.tally.strikes += 1;
        h.jot(self.time, c, "strikes", why, (c.x, c.y));
        self.says("killer_rush", 1.0, c.x, c.y, 1200.0);
        if k.arms.roar.is_none() {
            self.roars(h, k, c, FRIGHT_AT_HIM);
        }
    }

    /// Out of his sight, and then it stalks him.
    pub(in super::super) fn vanishes(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        self.slips_off(h, k, c, g);
        // (never without a threat: a grenade into the room he is in, or a trap where it stood; and green pulses as it goes, see `stalks`)
        if self.indoors(g.x, g.y) {
            self.lobs(h, k, c, (g.x, g.y));
        } else if h.show.greens.is_empty() {
            k.arms.green_t = 0.0;
        }
        self.drops_trap(h, k, c);
    }

    /// The same without that.
    pub(super) fn slips_off(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        let away = (c.y - g.y).atan2(c.x - g.x);
        let at = self.cover_within(h, c, (g.x, g.y), away, DASHES).or_else(|| self.to_cover(h, c, (g.x, g.y), away)).unwrap_or_else(|| self.way_off(h, k, c));
        // (the green pulses it can go on gathering as it runs, where they burst)
        let gathers = k.arms.gathers.filter(|_| self.pulses_burst(h));
        (k.arms.beam, k.arms.gathers, k.arms.duck) = (None, gathers, None);
        (k.arms.rush, k.arms.bold, k.arms.smart) = (0.0, 0.0, 0.0);
        k.arms.stalk = Some(Stalk { way: Way::Away, at, since: self.time, began: self.time, leaves: false, door: None });
        h.tally.vanished += 1;
        h.jot(self.time, c, "gives ground", "", at);
    }

    /// It has had its last charge, and is close to death.
    pub(super) fn is_spent(&self, k: &Killer) -> bool {
        on() && k.plan == Plan::Fight && k.arms.spent && k.arms.frenzy <= 0.0
    }

    /// It has nothing left: out of his sight as fast as it can, and only then away to eat.
    pub(in super::super) fn leaves(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let g = k.seen.unwrap_or(Glimpse { x: c.x, y: c.y, vx: 0.0, vy: 0.0, aim: 0.0, at: self.time, open: false, weak: false });
        self.slips_off(h, k, c, &g);
        // (its roar breaks off*)
        k.arms.roar = None;
        if let Some(s) = k.arms.stalk.as_mut() {
            s.leaves = true;
        }
    }

    /// He has slipped out of its sight close by: round to where he may be seen again, instead of standing where he was.
    pub(super) fn slips_round(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        if on() && k.arms.stalk.is_none() && !self.indoors(g.x, g.y) && !self.indoors(c.x, c.y) {
            if let Some(at) = self.lurks(h, c, (g.x, g.y), g.aim) {
                k.arms.stalk = Some(Stalk { way: Way::Round, at, since: self.time, began: self.time, leaves: false, door: None });
            }
        }
    }

    /// One moment of a stalk. `None`: there is none, or it is over; `Some(true)`: it stands still.
    pub(super) fn stalks(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) -> Option<bool> {
        let now = self.time;
        if on() && k.arms.stalk.is_none() && k.arms.bold <= 0.0 && k.arms.smart > VANISHES {
            self.vanishes(h, k, c, g);
        }
        let mut s = k.arms.stalk?;
        let word = word_of(k).unwrap_or((g.x, g.y, g.at));
        let him = (word.0, word.1);
        let news = now - word.2;
        let (d, bearing) = (dist(c.x, c.y, him.0, him.1), (c.y - him.1).atan2(c.x - him.0));
        // (gone from it, or into a building: it looks for him as it always does)
        if news > NO_WORD || now - s.began > STALKS {
            k.arms.stalk = None;
            return None;
        }
        // (he is in a house: by one of its doors)
        if s.way != Way::Away && self.indoors(him.0, him.1) && !self.in_doorway(him) {
            // (nothing of him for so long: it doesn't lie there while he walks away)
            if press::on() && news > LIES_THERE && !k.sees {
                k.arms.stalk = None;
                return None;
            }
            return self.haunts(h, k, c, s, him, news);
        }
        s.door = None;
        let strikes = if self.keeps_off(k.id) { FAR_STRIKES } else { STRIKES };
        let last = self.out_at_last(k, c, d);
        let shown = self.shows_at(him, (c.x, c.y), c.radius());
        // its moment
        let fresh = k.sees && now - g.at < 0.5;
        if s.way != Way::Away && fresh && k.arms.truce <= 0.0 && k.arms.bite_t <= 0.0 && d < strikes {
            let off = turn_between(bearing, g.aim).abs();
            let why = if last {
                "with the last of its strength"
            } else if self.wary_of_burst(h, k, d) {
                ""
            } else if g.open { "your hands were full" } else if self.in_doorway(him) { "you stood in a doorway" } else if off > BEHIND { "from behind" } else { "" };
            if !why.is_empty() {
                self.strikes(h, k, c, why);
                return None;
            }
        }
        // (at its corners: out to where it has a shot at him)
        let (corner, waits_out) = self.at_corners(h, k);
        if corner && s.way != Way::Away && !waits_out && news > LOOKS_AGAIN && news < plays::AFTER_HIM && now - s.began > LOOKS_AGAIN && k.arms.truce <= 0.0 && self.steps_out(h, k, c, him) {
            return None;
        }
        // (roused by his shot it needn't guess: where he was it takes up his track)
        if s.way != Way::Away && news > LOOKS_AGAIN && d < 100.0 && (k.keen() > 0.0 || press::on()) && !k.sees {
            k.arms.stalk = None;
            return None;
        }
        if s.way != Way::Away && news > LOOKS_AGAIN && d > 40.0 {
            (k.goal, k.pace) = (him, CREEPS);
            k.arms.stalk = Some(s);
            return Some(false);
        }
        match s.way {
            Way::Away => {
                (k.goal, k.pace) = (s.at, if s.leaves { FLEES } else { GONE });
                if !s.leaves && k.sees {
                    self.fires_green(h, k, c, g);
                }
                if dist(c.x, c.y, s.at.0, s.at.1) < 22.0 || now - s.since > AWAY_SECS || (!shown && now - s.since > 1.2) {
                    if shown && now - s.since <= AWAY_SECS {
                        // (he has come after it: on to the next)
                        s.at = self.to_cover(h, c, him, bearing).unwrap_or(s.at);
                    } else if s.leaves {
                        // (out of his sight: away, without a sound. Else as it always fled, with its thunderblast)
                        if shown {
                            self.breaks_off(h, k, c, Some(true));
                        } else {
                            self.steals_away(h, k, c);
                        }
                        return None;
                    } else {
                        if k.arms.roar.is_none() {
                            self.roars(h, k, c, FRIGHT_AT_HIM);
                        }
                        (s.way, s.since, s.at) = (Way::Round, now, self.lurks(h, c, him, g.aim).unwrap_or(s.at));
                    }
                }
            }
            Way::Round => {
                // (round him, not past him)
                let turn = turn_between((s.at.1 - him.1).atan2(s.at.0 - him.0), bearing);
                k.goal = if turn.abs() > 0.8 {
                    let (a, r) = (bearing + 0.6 * turn.signum(), { let q = if self.keeps_off(k.id) { FAR_ROUND } else { ROUND }; d.clamp(q.0 + 60.0, q.1 + 60.0) });
                    let p = (him.0 + a.cos() * r, him.1 + a.sin() * r);
                    if self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 { p } else { s.at }
                } else {
                    s.at
                };
                k.pace = if shown { nerve::DIVES } else { CREEPS };
                if dist(c.x, c.y, s.at.0, s.at.1) < 24.0 {
                    let waits = if self.at_corners(h, k).0 { 0.35 } else { 1.0 };
                    (s.way, s.since) = (Way::Near(now + h.rng.range(WAITS.0, WAITS.1) * waits), now);
                } else if now - s.since > 12.0 {
                    (s.since, s.at) = (now, self.lurks(h, c, him, g.aim).unwrap_or(s.at));
                }
            }
            Way::Near(until) => {
                k.pace = 0.0;
                // (he has emptied his gun at nothing: now)
                if corner && !self.holds_off(h, k, g) && k.arms.suspects >= 1.0 && now - k.arms.shot_at < 3.0 && k.arms.truce <= 0.0 && k.arms.bite_t <= 0.0 && d < strikes {
                    self.strikes(h, k, c, "you had emptied your gun");
                    return None;
                }
                let ready = now > until && k.arms.truce <= 0.0 && !waits_out;
                if ready && k.arms.bite_t <= 0.0 && news < 5.0 && d < strikes && !self.wary_of_burst(h, k, d) && (last || !self.holds_off(h, k, g)) && h.rng.chance(if corner { 0.35 } else { OUT_OF_HIDING }) {
                    self.strikes(h, k, c, "out of hiding");
                    return None;
                }
                if shown && turn_between(bearing, g.aim).abs() < 0.5 && k.sees && now - s.since > 0.6 || ready && (corner && news < plays::AFTER_HIM || now - g.at < 4.0 && h.rng.chance(0.4)) {
                    // (he has found it, or it has waited long enough: it steps out and fires)
                    if corner && self.steps_out(h, k, c, him) {
                        return None;
                    }
                    k.arms.stalk = None;
                    k.arms.shoot_t = k.arms.shoot_t.min(0.3);
                    k.arms.green_t = k.arms.green_t.min(0.8);
                    k.arms.spot_t = 0.0;
                    return None;
                }
                if now > until && !waits_out {
                    // (or on to another corner)
                    (s.way, s.since, s.at) = (Way::Round, now, self.lurks(h, c, him, g.aim).unwrap_or(s.at));
                }
            }
        }
        k.arms.stalk = Some(s);
        Some(k.pace <= 0.0)
    }

    /// He is in a house and has hurt it from there: it doesn't go away. It waits beside one of the doors, out of his sight, goes to another
    /// now and then, and comes in. (Unhurt and with no word of him, it goes through the rooms for him as it always did.)
    fn haunts(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, mut s: Stalk, him: (f32, f32), news: f32) -> Option<bool> {
        let now = self.time;
        let nav = self.nav.clone()?;
        let Some((b, _)) = nav.room_at(him.0, him.1) else {
            k.arms.stalk = None;
            return None;
        };
        if s.door.map_or(true, |q| q.0 != b) {
            let Some((i, at)) = self.by_a_door(h, c, b, him, None) else {
                k.arms.stalk = None;
                return None;
            };
            (s.way, s.since, s.at, s.door) = (Way::Round, now, at, Some((b, i)));
            h.jot(now, c, "goes to a door", "", at);
        }
        let (d, ready) = (dist(c.x, c.y, him.0, him.1), k.arms.truce <= 0.0 && k.arms.bite_t <= 0.0);
        // (face to face with him)
        if k.sees && ready && d < AT_THE_DOOR && !self.wall_between(c.x, c.y, him.0, him.1) {
            self.strikes(h, k, c, "at the door");
            return None;
        }
        match s.way {
            Way::Near(until) => {
                k.pace = 0.0;
                if now > until && ready {
                    let other = if h.rng.chance(ANOTHER_DOOR) { self.by_a_door(h, c, b, him, s.door.map(|q| q.1)) } else { None };
                    if let Some((i, at)) = other {
                        (s.way, s.since, s.at, s.door) = (Way::Round, now, at, Some((b, i)));
                        h.jot(now, c, "goes to a door", "another", at);
                    } else if news > LOOKS_FOR_HIM && c.health > VIGOUR * WELL_AGAIN {
                        k.arms.stalk = None;
                        return None;
                    } else {
                        // (in, to where it last knew him to be)
                        if !k.sees {
                            k.seen = k.seen.map(|g| Glimpse { x: him.0, y: him.1, vx: 0.0, vy: 0.0, at: now - 1.1, open: false, ..g });
                        }
                        self.strikes(h, k, c, "in through a door");
                        return None;
                    }
                }
            }
            _ => {
                (k.goal, k.pace) = (s.at, if self.shows_at(him, (c.x, c.y), c.radius()) { nerve::DIVES } else { CREEPS });
                if dist(c.x, c.y, s.at.0, s.at.1) < 20.0 || now - s.since > 14.0 {
                    (s.way, s.since) = (Way::Near(now + h.rng.range(BY_A_DOOR.0, BY_A_DOOR.1)), now);
                }
            }
        }
        k.arms.stalk = Some(s);
        Some(k.pace <= 0.0)
    }

    /// Beside one of the ways into house `b`, where he doesn't see it: rather not the nearest, and not `but`.
    fn by_a_door(&self, h: &mut Hunt, c: &Creature, b: usize, him: (f32, f32), but: Option<usize>) -> Option<(usize, (f32, f32))> {
        let p = &self.nav.as_ref()?.ruins.buildings[b];
        let wide = indoors::shoulder(c) * 2.0;
        let mut found = Vec::new();
        for (i, o) in p.openings.iter().enumerate().filter(|(i, o)| o.b.is_none() && o.width > wide && but != Some(*i)) {
            let (door, out) = (p.to_world(o.x, o.y), self.before_that(b, i));
            // (along the wall, to either side of it)
            let e = if o.vertical { p.to_world(o.x, o.y + 1.0) } else { p.to_world(o.x + 1.0, o.y) };
            let (tx, ty) = (e.0 - door.0, e.1 - door.1);
            for side in [-1.0, 1.0] {
                let l = side * (o.width * 0.5 + 20.0);
                let q = (out.0 + tx * l, out.1 + ty * l);
                if self.terrain.is_land(q.0, q.1) && self.terrain.depth_at(q.0, q.1) < 0.3 && !self.indoors(q.0, q.1) && !self.shows_at(him, q, c.radius()) {
                    found.push((dist(q.0, q.1, c.x, c.y), i, q));
                }
            }
        }
        let nearest = found.iter().min_by(|x, y| x.0.total_cmp(&y.0)).map(|f| f.1);
        found.into_iter().map(|(d, i, q)| (0.4 * d + if Some(i) == nearest { 110.0 } else { 0.0 } + h.rng.range(0.0, 90.0), i, q)).min_by(|x, y| x.0.total_cmp(&y.0)).map(|f| (f.1, f.2))
    }

    /// A place to lie in wait: out of his sight, behind a wall if it can be, and the further round to his back the better.
    fn lurks(&self, h: &mut Hunt, c: &Creature, him: (f32, f32), aim: f32) -> Option<(f32, f32)> {
        let mut best: Option<(f32, (f32, f32))> = None;
        let round = if self.keeps_off(c.id) { FAR_ROUND } else { ROUND };
        for _ in 0..28 {
            let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), h.rng.range(round.0, round.1));
            let p = (him.0 + a.cos() * r, him.1 + a.sin() * r);
            if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.3 || self.indoors(p.0, p.1) || self.shows_at(him, p, c.radius()) || self.others_see(p, c.radius()) {
                continue;
            }
            let walled = self.view_share(him.0, him.1, p.0, p.1) <= 0.0;
            let cost = turn_between(a, aim + std::f32::consts::PI).abs() * 90.0 + dist(c.x, c.y, p.0, p.1) * 0.4 + if walled { 0.0 } else { 80.0 };
            if best.map_or(true, |b| cost < b.0) {
                best = Some((cost, p));
            }
        }
        best.map(|b| b.1)
    }

    /// Close to death by his hand: one last charge, if it has one in it. True if it makes it. `now`: from wherever it is, his gun or no.
    pub(super) fn last_charge(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, now: bool) -> bool {
        let Some(g) = k.seen.filter(|g| on() && self.time - g.at < if k.arms.stalk.is_some() { NO_WORD } else { 3.0 }) else { return false };
        if k.arms.spent || k.arms.truce > 0.0 && k.plan != Plan::Fight || dist(c.x, c.y, g.x, g.y) > LAST_FROM || self.spy.as_ref().map_or(true, |s| s.stunned > 0.0 || s.treed()) || !now && self.waits_with_last(k, c, &g) {
            return false;
        }
        k.arms.spent = true;
        k.arms.frenzy = LAST_SECS;
        (k.arms.beam, k.arms.gathers, k.arms.duck, k.arms.stalk) = (None, None, None, None);
        (k.arms.bite_t, k.arms.truce, k.lull) = (0.0, 0.0, 0.0);
        k.plan = Plan::Fight;
        k.set_out();
        h.tally.frenzies += 1;
        h.jot(self.time, c, "last charge", format!("health {:.0}", c.health), (c.x, c.y));
        k.arms.roar = None;
        self.roars(h, k, c, FRIGHT_AT_HIM);
        true
    }

    /// Close to death, but too far off for its last charge: it gets out of his sight and makes it from there. True if it does so.
    pub(super) fn saves_it(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) -> bool {
        let Some(g) = k.seen.filter(|g| on() && k.plan == Plan::Fight && !k.arms.spent && self.time - g.at < NO_WORD) else { return false };
        if k.arms.stalk.is_none() {
            self.vanishes(h, k, c, &g);
        }
        true
    }

    /// Its last charge goes on. True while it does.
    pub(super) fn raves(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, dt: f32) -> bool {
        k.arms.spent &= c.health < VIGOUR * WELL_AGAIN;
        if k.arms.frenzy <= 0.0 {
            return false;
        }
        k.arms.frenzy -= dt;
        // (it is over, or he has got away from it)
        if k.arms.frenzy <= 0.0 || self.time - g.at > 3.0 || self.spy.as_ref().map_or(false, |s| s.treed()) {
            k.arms.frenzy = 0.0;
            self.leaves(h, k, c);
            return false;
        }
        k.arms.bite_t = k.arms.bite_t.min(LAST_BITES);
        k.arms.smart = 0.0;
        if k.arms.bite_t <= 0.0 {
            k.arms.rush = k.arms.rush.max(1.0);
        }
        k.arms.bold = 1.0;
        true
    }
}

impl Killer {
    /// How fast it comes at him.
    pub(super) fn rushes(&self) -> f32 {
        if self.arms.frenzy > 0.0 { FRENZIED } else if on() { RUSHES } else { CHARGE }
    }
}
