// Wary of each other (Jon, 2 Jan 2027: "make dinos more reactive to each other and to the player ... wary and vocalise and threaten
// and warn", some kinds and some individuals more peaceful than others, huge differences in weight left out, and hunger still able to
// draw them in; "other incentives to come near include illogical decisions while panicked or with low intelligence").
//
// An animal that comes upon a neighbour looks it over first. If it comes too near, a touchy animal turns to it, threatens, and may
// make a mock charge; a peaceful one puts up with it. The one that is warned gives way, answers back, or, when it is hungry or thirsty
// enough, comes on all the same. Once an animal has made up its mind about a neighbour, or a neighbour's whole herd, it gets on with
// its day. Real shoves and fights are still `personal_space` and `vendetta`. Grudges are in grudge.rs.
//
// It throws none of the island's dice. ISLA_WARY=off leaves it out. All figures are mine.

use super::*;

/// From this many times the weight on, neither takes notice of the other; up to `ALIKE` times it makes no difference.
const ALIKE: f32 = 12.0;
const HUGE: f32 = 45.0;
/// The player's shape and gun count for more than his weight: only the very largest take no notice of him.
const HUGE_TO_HIM: f32 = 300.0;
/// How touchy an animal must be to threaten at all, and to make a mock charge.
const WARNS_FROM: f32 = 0.45;
const MOCKS_FROM: f32 = 0.55;
/// Seconds between looks about, between two threats, and that a mock charge lasts at most.
const LOOKS: f32 = 0.5;
const AGAIN: f32 = 3.5;
const MOCK: f32 = 1.6;
/// How long it takes a neighbour it has looked over, and one it has warned, as settled.
const SEEN: f32 = 40.0;
const SETTLED: f32 = 110.0;
/// A touchy animal's warnings reach no further than this (between skin and skin).
const FAR: f32 = 260.0;

pub(super) fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_WARY").as_deref() == Ok("off"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stage {
    #[default]
    None,
    /// Looking it over.
    Eyes,
    Warns,
    /// A mock charge.
    Mocks,
    /// Moving off.
    Yields,
    /// Walking right up to it, for no good reason.
    Blunders,
    /// The same, because it is sure it would win.
    Struts,
}

/// What an animal makes of its neighbours. (Not saved: a matter of seconds.)
#[derive(Clone, Copy, Debug, Default)]
pub struct Mind {
    pub stage: Stage,
    /// Whom it has its eye on, and for how long it has been at this stage.
    pub of: u32,
    pub t: f32,
    /// Seconds until it looks about again, and since it last threatened.
    look: f32,
    pub called: f32,
    /// Its last threat was without a sound: there is a hunter about that needn't hear it (cries.rs).
    pub mute: bool,
    /// Who has just threatened it, and whether by a mock charge.
    by: Option<(u32, bool)>,
    /// Where it moves off to.
    to: (f32, f32),
    /// Neighbours (a herd counts as one) it has made up its mind about: until when, and whether that goes for warnings too.
    known: [(u32, f32, bool); 5],
    next: u8,
}

impl Mind {
    pub fn drop_it(&mut self) {
        (self.stage, self.of, self.t) = (Stage::None, 0, 0.0);
    }
    fn begin(&mut self, stage: Stage, of: u32) {
        (self.stage, self.of, self.t) = (stage, of, 0.0);
        if stage == Stage::Warns {
            self.called = AGAIN;
        }
    }
    fn settle(&mut self, key: u32, until: f32, warned: bool) {
        if let Some(k) = self.known.iter_mut().find(|k| k.0 == key) {
            *k = (key, k.1.max(until), k.2 || warned);
            return;
        }
        self.known[self.next as usize % 5] = (key, until, warned);
        self.next = self.next.wrapping_add(1);
    }
    /// 0: new to it; 1: looked over; 2: nothing more to be said.
    fn knows(&self, key: u32, now: f32) -> u8 {
        self.known.iter().find(|k| k.0 == key && k.1 > now).map_or(0, |k| 1 + k.2 as u8)
    }
}

/// A herd counts as one neighbour.
fn key(o: &Creature) -> u32 {
    o.group.map_or(o.id, |g| g | 0x8000_0000)
}

/// A throw of its own, 0 to 1, that stays the same for 20 seconds: none of the island's dice.
fn lot(a: u32, b: u32, t: f32) -> f32 {
    let k = a.wrapping_mul(0x9E37_79B1) ^ b.rotate_left(13).wrapping_mul(0x85EB_CA77) ^ ((t / 20.0) as u32).wrapping_mul(0xC2B2_AE35);
    ((k ^ k >> 15).wrapping_mul(0x2C1B_3C6D) >> 12 & 0xFFFF) as f32 / 65536.0
}

impl Creature {
    /// How touchy it is, 0 to 1: half its kind (`temperament`), half its own Aggression, and up to a fifth less if it is sociable.
    pub fn touchy(&self) -> f32 {
        let kind = (self.def().temperament / 0.7).min(1.0);
        let own = ((self.stat(AGG) - 1.0) / 9.0).clamp(0.0, 1.0);
        ((0.5 * kind + 0.5 * own) * (1.0 - 0.2 * self.lean(SOC))).clamp(0.0, 1.0)
    }
    /// How badly it wants food or water, 0 to 1.
    pub fn want(&self) -> f32 {
        ((70.0 - self.hunger) / 55.0).max((55.0 - self.thirst) / 45.0).clamp(0.0, 1.0)
    }
    /// How likely it is to get a neighbour wrong: in a panic, or by nature when it isn't bright.
    pub fn muddle(&self) -> f32 {
        (((self.panic - 35.0) / 50.0).clamp(0.0, 1.0) * 0.6 + ((4.5 - self.stat(INT)) / 3.5).clamp(0.0, 1.0) * 0.3).min(0.75)
    }
}

/// What comes of it on an island (soak report).
#[derive(Clone, Copy, Default, Debug)]
pub struct Tally {
    pub eyed: u32,
    pub warned: u32,
    pub mocked: u32,
    pub gave_way: u32,
    pub answered: u32,
    /// Came on all the same: only for hunger or thirst, and from a muddled head.
    pub drawn: u32,
    pub muddled: u32,
    pub blunders: u32,
    /// Walked up to one it was sure of beating.
    pub struts: u32,
    /// Grudges acted on, enemies caught up with, and trails lost or given up.
    pub grudges: u32,
    pub met: u32,
    pub lost: u32,
}

impl World {
    /// How much the difference in weight leaves of their interest in each other, 1 to 0.
    fn matters(&self, c: &Creature, o: &Creature) -> f32 {
        let (a, b) = (c.mass().max(0.1), o.mass().max(0.1));
        let r = (a / b).max(b / a);
        if self.is_spy(o.id) {
            return if r < HUGE_TO_HIM { 1.0 } else { 0.0 };
        }
        (1.0 - (r - ALIKE) / (HUGE - ALIKE)).clamp(0.0, 1.0)
    }

    /// Whether `o` is somebody `c` would have to make up its mind about.
    fn company(&self, c: &Creature, o: &Creature) -> bool {
        if !o.alive || o.id == c.id || (o.group.is_some() && o.group == c.group) || o.growth() < 0.4 || c.dear(o.id) {
            return false;
        }
        // (what it can't have noticed, and what is no bother)
        if matches!(o.state, State::Sleeping | State::Freezing | State::Sneaking | State::Stalking | State::LyingInWait | State::Ambushing) || o.depth > 0.6 {
            return false;
        }
        if self.is_killer(o.id) || (self.is_spy(o.id) && !self.is_him(o.id)) || c.target_id == Some(o.id) || c.committed_to == Some(o.id) {
            return false;
        }
        if let Some(s) = self.spy.as_ref().filter(|s| s.id == o.id) {
            if s.end.is_some() || s.kit.asleep || s.kit.up.is_some() || self.decoy.is_some() || World::stands_off(c) {
                return false;
            }
        }
        if o.sp == c.sp && (o.male != c.male || o.target_id == Some(c.id)) {
            return false; // (they may yet pair up)
        }
        // a hunter with an appetite has other ideas, and one it fears is a matter for `scan_threats`
        !(c.is_carn() && !o.is_carn() && c.hunger < 60.0) && !(o.is_carn() && self.fears(c, o) && !c.is_carn())
    }

    /// From how far off (skin to skin) `c` minds `o`: looks it over, and warns it.
    fn minds_from(&self, c: &Creature, o: &Creature) -> (f32, f32) {
        let k = self.matters(c, o) * self.noticed(c, o) * (1.0 - 0.6 * c.dim) * self.spy.as_ref().filter(|s| s.id == o.id).map_or(1.0, |s| s.seen_still() * (1.0 - 0.65 * Self::at_ease_with(s, c)));
        if k <= 0.0 {
            return (0.0, 0.0);
        }
        let g = c.grudge(o.id);
        let own = c.personal_space() - 2.0 * c.radius();
        let warns = (25.0 + 0.75 * own) * (0.5 + c.touchy()) * if c.nest.is_some() { 1.4 } else { 1.0 } * (1.0 + 0.6 * g);
        let warns = warns.min(FAR);
        let eyes = (warns + 60.0 + 6.0 * c.stat(ALE)) * (1.0 - 0.25 * c.lean(NRV)) * (1.0 + 0.3 * c.unease) * (1.0 + 0.5 * g);
        (eyes * k, warns * k)
    }

    /// Whether `c` moves off when `o` threatens it. Hunger, thirst and eggs to guard make it stand more.
    fn bows_to(&self, c: &Creature, o: &Creature, hard: bool, want: f32) -> bool {
        let stands = self.side_of(c) * (0.65 + 0.06 * c.stat(AGG)) * (1.0 + 0.25 * c.lean(NRV)) * (1.0 + 1.6 * want) * if c.nest.is_some() { 1.5 } else { 1.0 };
        self.side_of(o) * (0.6 + 0.6 * o.touchy()) * if hard { 1.35 } else { 1.0 } > stands
    }

    fn moves_off(&mut self, c: &mut Creature, o: &Creature) {
        (c.fx, c.fy) = (o.x, o.y);
        c.mind.begin(Stage::Yields, o.id);
        c.mind.to = self.flee_point(c);
        c.mind.settle(key(o), self.time + SETTLED * 0.6, true);
        self.probe.wary.gave_way += 1;
    }

    /// One step of what an animal makes of its neighbours. True if that is all it does just now.
    pub(super) fn minds_company(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        if off() {
            return false;
        }
        let ours = matches!(c.state, State::Eyeing | State::Warning) || (c.state == State::Wary && c.mind.stage == Stage::Yields);
        let taken = matches!(
            c.state,
            State::Sleeping | State::Roused | State::Fleeing | State::Vendetta | State::Duelling | State::Irate | State::Courting | State::SeekingMate | State::Hunting | State::Stalking | State::Sneaking | State::LyingInWait
                | State::Ambushing | State::HoldingOut | State::Freezing | State::Besieging | State::Searching | State::TrackingBlood | State::Mobbing | State::Defending | State::Answering | State::Investigating | State::Avenging
        );
        if taken || (c.flee_t > 0.0 && !ours) || c.growth() < 0.5 || c.injury_speed() < 0.5 {
            c.mind.drop_it();
            c.mind.by = None;
            return false;
        }
        let now = self.time;
        c.mind.t += dt;
        c.mind.called += dt;
        let want = c.want();
        // (it has something better to do: it looks and calls, but doesn't stop for it)
        let busy = want > 0.35
            || matches!(c.state, State::Feeding | State::Grazing | State::Drinking | State::SeekingWater | State::Foraging | State::Fishing | State::RaidingNest | State::HuntingSmallGame | State::SnappingInsects | State::Migrating | State::SeekingShelter | State::Sheltering | State::Resting | State::GuardingNest | State::TrackingHerd);

        // ---- it has been threatened
        if let Some((id, hard)) = c.mind.by.take() {
            if let Some(o) = self.get(id).copied().filter(|o| o.alive && c.mind.stage != Stage::Yields) {
                if lot(c.id, id, now) < c.muddle() {
                    self.probe.wary.muddled += 1;
                } else if self.bows_to(c, &o, hard, want) {
                    self.moves_off(c, &o);
                } else if self.bows_to(c, &o, hard, 0.0) {
                    self.probe.wary.drawn += 1;
                } else if matches!(c.mind.stage, Stage::None | Stage::Eyes) && c.touchy() >= WARNS_FROM && c.mind.knows(key(&o), now) < 2 {
                    c.mind.begin(Stage::Warns, id);
                    self.probe.wary.answered += 1;
                }
            }
        }

        // ---- somebody new?
        c.mind.look -= dt;
        if c.mind.stage == Stage::None && c.mind.look <= 0.0 {
            c.mind.look = LOOKS + 0.2 * (c.id % 7) as f32 / 7.0;
            self.broods(c);
            self.eyes_company(c);
        }
        if c.mind.stage == Stage::None {
            if matches!(c.state, State::Eyeing | State::Warning) {
                c.state = State::Wandering;
            }
            return false;
        }

        // ---- what it is about
        if c.mind.stage == Stage::Yields {
            if c.mind.t > 2.2 + 1.8 * lot(c.id, c.mind.of, 0.0) {
                c.mind.drop_it();
                c.state = State::Wandering;
                c.wander_t = 0.0;
                return false;
            }
            c.state = State::Wary;
            (c.tx, c.ty) = c.mind.to;
            *frac = 0.5;
            return true;
        }
        let o = self.get(c.mind.of).copied().filter(|o| self.company(c, o));
        let gap = o.map_or(f32::MAX, |o| dist(c.x, c.y, o.x, o.y) - c.radius() - o.radius());
        let (eyes, warns) = o.map_or((0.0, 0.0), |o| self.minds_from(c, &o));
        let Some(o) = o.filter(|_| gap < eyes * 1.3 + 10.0) else {
            c.mind.drop_it();
            if matches!(c.state, State::Eyeing | State::Warning) {
                c.state = State::Wandering;
            }
            return false;
        };
        let (k, touchy, g) = (key(&o), c.touchy(), c.grudge(o.id));
        let hold = |c: &mut Creature, s: State| {
            (c.state, c.tx, c.ty) = (s, c.x, c.y);
        };
        match c.mind.stage {
            Stage::Eyes => {
                let close = gap < warns;
                let near = (o.vx * (c.x - o.x) + o.vy * (c.y - o.y)) > 0.0;
                if c.mind.t > if close && near { 0.7 } else { 1.0 + 0.15 * c.stat(INT) } {
                    let threatens = touchy >= WARNS_FROM || g > 0.3;
                    if !busy && lot(c.id, k ^ 7, now) < c.muddle() * 0.5 {
                        c.mind.begin(Stage::Blunders, o.id);
                        self.probe.wary.blunders += 1;
                    } else if !busy && !self.is_spy(o.id) && self.sure_to_beat(c, &o) && lot(c.id, k ^ 11, now) < 0.8 * touchy {
                        c.mind.begin(Stage::Struts, o.id);
                        self.probe.wary.struts += 1;
                    } else if close && !busy && (!threatens || c.lean(NRV) < -0.5) && self.bows_to(c, &o, near, want) {
                        self.moves_off(c, &o);
                    } else if close && threatens && self.warning_mates(c, o.id) < 2 {
                        c.mind.begin(Stage::Warns, o.id);
                    } else {
                        c.mind.settle(k, now + if close { SETTLED } else { SEEN }, close);
                        c.mind.drop_it();
                    }
                }
                if busy {
                    return false;
                }
                hold(c, State::Eyeing);
                true
            }
            Stage::Warns => {
                self.turn_to(c, &o, busy, dt);
                if c.mind.called >= AGAIN {
                    self.threatens(c, &o, false);
                }
                let patience = (3.0 + 6.0 * (1.0 - touchy)) * (1.0 - 0.4 * g);
                if gap > warns * 1.25 + 8.0 {
                    c.mind.settle(k, now + SEEN, false);
                    c.mind.drop_it();
                } else if c.mind.t > patience {
                    if !busy && (touchy >= MOCKS_FROM || g > 0.3) && !self.is_spy(o.id) && !self.bows_to(c, &o, false, 0.0) {
                        c.mind.begin(Stage::Mocks, o.id);
                    } else {
                        c.mind.settle(k, now + SETTLED, true);
                        c.mind.drop_it();
                    }
                }
                if busy {
                    return false;
                }
                hold(c, State::Warning);
                true
            }
            Stage::Mocks => {
                c.state = State::Warning;
                if gap > 14.0 && c.mind.t < MOCK && !self.wall_between(c.x, c.y, o.x, o.y) {
                    (c.tx, c.ty) = (o.x, o.y);
                    *frac = 0.85;
                    return true;
                }
                // (it pulls up short)
                hold(c, State::Warning);
                (c.vx, c.vy) = (c.vx * 0.2, c.vy * 0.2);
                c.lunge_t = 0.35;
                self.threatens(c, &o, true);
                c.mind.settle(k, now + SETTLED, true);
                c.mind.drop_it();
                self.probe.wary.mocked += 1;
                // an enemy that still won't go has a fight on its hands; any other neighbour may yet be shoved (`personal_space`)
                if g > 0.35 && c.vindictive() && self.would_take_on(c, &o) {
                    self.has_it_out(c, &o);
                } else {
                    c.irate = c.irate.max(3.5);
                }
                true
            }
            Stage::Blunders => {
                if gap < 6.0 || c.mind.t > 4.0 || busy {
                    c.mind.settle(k, now + SETTLED, true);
                    c.mind.drop_it();
                    return false;
                }
                c.state = State::Wandering;
                (c.tx, c.ty) = (o.x, o.y);
                *frac = 0.4;
                true
            }
            Stage::Struts => {
                if gap > 30.0 && c.mind.t < 6.0 && !busy {
                    (c.state, c.tx, c.ty) = (State::Warning, o.x, o.y);
                    *frac = 0.35;
                    return true;
                }
                c.mind.begin(Stage::Warns, o.id);
                true
            }
            _ => false,
        }
    }

    /// Whether it is certain it would beat the other: twice as mighty at least, sound, and with little to lose by it.
    fn sure_to_beat(&self, c: &Creature, o: &Creature) -> bool {
        c.health > c.max_health() * 0.7 && self.side_of(c) > 2.0 * self.side_of(o) && fight_cost(c, o) < 0.25
    }

    /// The nearest neighbour it hasn't made up its mind about.
    fn eyes_company(&mut self, c: &mut Creature) {
        let (own, now) = (c.radius(), self.time);
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, FAR + 180.0 + own, &mut near);
        let mut best: Option<(f32, u32, Stage)> = None;
        for &j in &near {
            let o = &self.creatures[j as usize];
            let gap = dist(c.x, c.y, o.x, o.y) - own - o.radius();
            if best.map_or(false, |b| gap >= b.0) || gap > FAR * 1.6 {
                continue;
            }
            let known = c.mind.knows(key(o), now);
            if known == 2 || !self.company(c, o) {
                continue;
            }
            let (eyes, warns) = self.minds_from(c, o);
            if eyes <= 0.0 || gap > if known == 1 { warns } else { eyes } || self.wall_between(c.x, c.y, o.x, o.y) || self.view_of(c, o) <= 0.0 || self.view_blocked(c.x, c.y, o.x, o.y, o.radius()) {
                continue;
            }
            best = Some((gap, o.id, if known == 1 && c.touchy() >= WARNS_FROM { Stage::Warns } else { Stage::Eyes }));
        }
        let Some((_, id, stage)) = best else { return };
        c.mind.begin(stage, id);
        if stage == Stage::Eyes {
            self.probe.wary.eyed += 1;
            // (now and then it lets its own kind know)
            if c.vocal_cd <= 0.0 && lot(c.id, id ^ 3, now) < 0.25 {
                c.vocal_cd = 6.0;
                if !self.holds_its_tongue(c, Some(id)) {
                    self.fx(Fx::Call, c.x, c.y, c.sp, 0.0, own * 2.0);
                }
            }
        }
    }

    /// How many of its herd are at it already: two voices are enough.
    fn warning_mates(&self, c: &Creature, of: u32) -> usize {
        let Some(g) = c.group else { return 0 };
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 200.0, &mut near);
        near.iter().map(|&j| &self.creatures[j as usize]).filter(|q| q.group == Some(g) && q.id != c.id && q.mind.stage == Stage::Warns && q.mind.of == of).count()
    }

    fn turn_to(&self, c: &mut Creature, o: &Creature, busy: bool, dt: f32) {
        if busy {
            return;
        }
        let pi = std::f32::consts::PI;
        let off = ((o.y - c.y).atan2(o.x - c.x) - c.heading + pi).rem_euclid(2.0 * pi) - pi;
        c.heading += off.clamp(-3.0 * dt, 3.0 * dt);
    }

    /// It threatens: a voice, and the other knows it is meant.
    fn threatens(&mut self, c: &mut Creature, o: &Creature, hard: bool) {
        c.mind.called = 0.0;
        c.vocal_cd = c.vocal_cd.max(3.0);
        // (without a sound, if that is wiser: the other sees well enough that it is meant)
        c.mind.mute = self.holds_its_tongue(c, Some(o.id));
        if !c.mind.mute {
            self.fx_as(Fx::Roar, c.x, c.y, c.sp, (o.y - c.y).atan2(o.x - c.x), c.radius() * if hard { 3.5 } else { 2.6 }, Some(heard::THREAT));
        }
        self.probe.wary.warned += 1;
        if let Some(&j) = self.index.get(&o.id).filter(|_| !self.is_spy(o.id)) {
            self.creatures[j].mind.by = Some((c.id, hard));
        }
    }

    /// What it is thinking, while that is its neighbour.
    pub fn minds_what(&self, c: &Creature) -> Option<String> {
        if let Some(f) = c.hound.foe.filter(|_| c.state == State::Avenging).and_then(|id| self.get(id)) {
            return Some(format!("It has a score to settle: following the trail of {}", self.name_of(f.id, f.sp)));
        }
        let o = self.get(c.mind.of).filter(|_| c.mind.stage != Stage::None)?;
        let n = if self.is_spy(o.id) { "the man".into() } else { self.name_of(o.id, o.sp) };
        Some(match c.mind.stage {
            Stage::Eyes => format!("Keeping an eye on {n}"),
            Stage::Warns if c.mind.mute => format!("Warning {n} off without a sound: there is a hunter about"),
            Stage::Warns if c.grudge(o.id) > 0.2 => format!("Hasn't forgotten what {n} did: warning it off"),
            Stage::Warns => format!("Warning {n} to keep off"),
            Stage::Mocks => format!("A mock charge, to make {n} go"),
            Stage::Yields => format!("Warned off by {n}: moving away"),
            Stage::Struts => format!("Sure of itself: walking up to {n}"),
            Stage::Blunders if c.panic > 50.0 => format!("In a panic, and running right up to {n}"),
            Stage::Blunders => format!("Not the brightest: walking right up to {n}"),
            Stage::None => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::grudge::Trail;

    /// Two grown animals so far apart (skin to skin) on open ground, alone on the island, and whatever `set` makes of them.
    fn pair(a: usize, b: usize, gap: f32, set: impl Fn(&mut Creature, &mut Creature)) -> (World, u32, u32) {
        let mut w = World::new(3);
        w.immigration = false;
        let open = |x: f32, y: f32| {
            (-8..=8).all(|k| {
                let q = (x + k as f32 * 50.0, y);
                w.terrain.is_land(q.0, q.1) && w.terrain.water_at(q.0, q.1) == Water::None && !w.in_cover(q.0, q.1) && !w.view_blocked(x, y, q.0, q.1, 5.0) && !w.wall_between(x, y, q.0, q.1)
            })
        };
        let (x, y) = (0..6000).map(|k| (WORLD_W * 0.5 + (k % 80) as f32 * 120.0 - 4800.0, WORLD_H * 0.5 + (k / 80) as f32 * 120.0 - 4500.0)).find(|p| open(p.0, p.1)).unwrap();
        w.creatures.clear();
        w.nests.clear();
        w.groups.clear();
        w.time = DAY_SECONDS * 0.45;
        let mut make = |sp: usize, x: f32| {
            let mut c = w.new_creature(sp, x, y, 1.0, true, false);
            c.age = c.def().growth_s() * 1.3;
            c.stats = [5.5; 6];
            c.temper = [5.5; 3];
            (c.hunger, c.thirst, c.fatigue, c.sleep_need, c.health) = (95.0, 95.0, 0.0, 0.0, c.max_health());
            c
        };
        let (mut p, mut q) = (make(a, x), make(b, x));
        q.x += p.radius() + q.radius() + gap;
        set(&mut p, &mut q);
        let ids = (p.id, q.id);
        w.creatures.extend([p, q]);
        w.rebuild_index();
        (w, ids.0, ids.1)
    }

    fn seconds(w: &mut World, t: f32, mut each: impl FnMut(&mut World)) {
        for _ in 0..(t * 20.0) as usize {
            w.step(0.05);
            each(w);
        }
    }

    #[test]
    fn a_touchy_animal_warns_and_a_peaceful_one_only_looks() {
        let (mut w, _, _) = pair(ANKY, PACH, 60.0, |p, q| (p.stats[AGG], q.stats[AGG]) = (8.0, 2.0));
        seconds(&mut w, 12.0, |_| {});
        let t = w.probe.wary;
        assert!(t.warned > 0 && t.gave_way > 0, "{t:?}");
        let (mut w, _, _) = pair(PARA, PACH, 40.0, |p, q| (p.stats[AGG], q.stats[AGG]) = (2.0, 2.0));
        seconds(&mut w, 12.0, |_| {});
        let t = w.probe.wary;
        assert!(t.eyed > 0 && t.warned == 0, "{t:?}");
    }

    #[test]
    fn giants_and_midgets_take_no_notice_of_each_other() {
        let (mut w, _, _) = pair(BRACH, VELO, 30.0, |p, q| (p.stats[AGG], q.stats[AGG]) = (9.0, 9.0));
        seconds(&mut w, 10.0, |w| assert_eq!(w.creatures.len(), 2));
        assert_eq!((w.probe.wary.eyed, w.probe.wary.warned), (0, 0));
    }

    #[test]
    fn a_plant_eaters_voice_draws_a_hungry_hunter_and_a_clever_one_knows_it() {
        // (the same call over and over, from something it could eat, out of its sight; a fed hunter stays where it is)
        for (hunger, comes) in [(30.0, true), (90.0, false)] {
            let (mut w, _, q) = pair(CARN, PACH, 300.0, |p, _| (p.hunger, p.eyes_lost) = (hunger, 2));
            let o = *w.get(q).unwrap();
            for _ in 0..60 {
                w.overheard(o.x, o.y, PACH);
                w.answer_cries();
            }
            assert_eq!(w.probe.cries.overheard > 0, comes, "hunger {hunger}");
        }
        // (the hunter it can see holds the clever one's tongue, unless it is that hunter it calls at, and never a dim one's)
        let (mut w, p, q) = pair(CARN, PACH, 120.0, |_, q| q.stats[INT] = 9.0);
        w.step(0.05);
        let mut c = *w.get(q).unwrap();
        assert!(w.holds_its_tongue(&c, None) && !w.holds_its_tongue(&c, Some(p)));
        c.stats[INT] = 4.0;
        assert!(!w.holds_its_tongue(&c, None));
    }

    #[test]
    fn hunger_and_a_muddled_head_outweigh_a_warning() {
        let (w, p, q) = pair(ANKY, PACH, 40.0, |p, _| p.stats[AGG] = 8.0);
        let (o, c) = (*w.get(p).unwrap(), *w.get(q).unwrap());
        assert!(w.bows_to(&c, &o, false, c.want()));
        let (w, p, q) = pair(CARN, UTAH, 40.0, |_, _| {});
        let (o, mut c) = (*w.get(p).unwrap(), *w.get(q).unwrap());
        assert!(w.bows_to(&c, &o, true, c.want()));
        c.hunger = 15.0;
        assert!(!w.bows_to(&c, &o, true, c.want()));
        assert_eq!(c.muddle(), 0.0);
        c.panic = 90.0;
        assert!(c.muddle() > 0.5);
        (c.panic, c.stats[INT]) = (0.0, 1.0);
        assert!(c.muddle() > 0.2);
    }

    #[test]
    fn a_vindictive_animal_follows_the_trail_of_its_enemy_and_loses_it_in_the_water() {
        // (an enemy 700 off and out of sight behind it, which has walked there in a bow)
        let (mut w, p, q) = pair(CARN, UTAH, 600.0, |p, _| (p.stats[AGG], p.stats[ALE]) = (9.0, 1.0));
        let j = w.index[&p];
        // (a number that makes it vindictive)
        let id = (w.next_id + 1..).find(|&k| { let mut c = w.creatures[j]; c.id = k; c.vindictive() }).unwrap();
        w.creatures[j].id = id;
        w.creatures[j].eyes_lost = 2;
        w.rebuild_index();
        let (c, o) = (w.creatures[w.index[&id]], *w.get(q).unwrap());
        w.trails.push(Trail::walked(q, (0..14).map(|k| { let f = k as f32 / 13.0; (c.x + (o.x - c.x) * f, c.y + 90.0 * (f * 3.1).sin(), w.time - 60.0 + 4.0 * k as f32) }).collect()));
        let mut c = c;
        assert!(w.wont_let_go(&mut c, &o));
        let i = w.index[&id];
        w.creatures[i] = c;
        let mut tracked = 0;
        seconds(&mut w, 25.0, |w| {
            let Some(&k) = w.index.get(&q) else { return };
            (w.creatures[k].x, w.creatures[k].y, w.creatures[k].state) = (o.x, o.y, State::Wandering);
            tracked += w.get(id).map_or(false, |c| c.state == State::Avenging) as u32;
        });
        assert!(tracked > 40 && w.probe.wary.met > 0, "{tracked} steps on the trail, {:?}", w.probe.wary);
        assert_eq!(w.rages.len(), 1);
        assert!(w.rage_news(&w.rages[0]).map_or(w.get(q).is_none(), |n| n.0.contains("has a grudge against")));
    }
}
