// Distress cries (Jon, 24 Dec 2026): a wounded or trapped animal, or a young one that has lost its mother, cries out.
// The bigger it is the further the cry carries, and walls muffle it. Whoever hears it makes what it will of it:
// plant- and egg-eaters grow nervous, a mother may come running, and a hungry hunter may come to see what is to be
// had, a kill to steal included. Nothing here knows more than an animal could hear.

use super::*;

/// Seconds for the worst fright a cry gives to wear off.
pub const UNEASE_SECS: f32 = 40.0;
/// How nervous an animal must be to stop and look up, and to be woken.
pub const LOOKS_UP: f32 = 0.25;
pub const WAKES: f32 = 0.5;
/// How much further off a thoroughly nervous animal notices a hunter.
pub const UNEASY_EYES: f32 = 0.25;
/// Another kind's cry is less alarming than its own kind's.
const OTHER_KIND: f32 = 0.6;
/// A lost young one's call says nothing of a hunter: it unsettles others only this much as a cry of pain.
const ONLY_LOST: f32 = 0.5;
/// The share of the most nervous member's fright that spreads to the rest of its herd.
const SPREADS: f32 = 0.6;
/// A sleeper hears a cry only from this share of the distance.
const ASLEEP: f32 = 0.4;
/// A mother knows her own young's voice from further off.
const MOTHERS_EAR: f32 = 1.6;
/// How much of a cry's reach is left past a wall, and past a wall with a window in the way.
const PAST_WALL: f32 = 0.5;
const PAST_WINDOW: f32 = 0.75;
/// A hunter less hungry than this doesn't bother with a cry.
const HUNTER_HUNGER: f32 = 75.0;
/// A youngster this far from its mother, with no grown one of its kind within `COMPANY`, is lost.
const LOST: f32 = 400.0;
const COMPANY: f32 = 300.0;
/// An ordinary call carries this share of a distress cry's reach, and is this much as likely to tempt a hunter.
const LOUD: f32 = 0.6;
const TEMPTS: f32 = 0.35;
/// From this Intelligence on an animal holds its tongue while a hunter it has reason to fear, other than the one it is calling at, is about.
const DISCREET: f32 = 7.0;

/// Why an animal cries out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Woe {
    Wounded,
    Trapped,
    Lost,
    /// No woe at all: a plant- or egg-eater's ordinary call, threat or alarm (Jon, 2 Jan 2027: those draw hungry hunters too).
    Loud,
}

/// Why an animal goes to a cry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Heed {
    #[default]
    None,
    /// Hers.
    Young,
    /// Something to eat.
    Meal,
    /// Meat the Poacher threw (poach.rs).
    Bait,
}

/// A cry, given at the end of the step in which it is made (see `World::answer_cries`).
#[derive(Clone, Copy, Debug)]
pub struct Cry {
    pub x: f32,
    pub y: f32,
    pub sp: usize,
    pub reach: f32,
    pub why: Woe,
    /// The animal crying, and its mother. (None: something that only sounds like one.)
    pub who: Option<u32>,
    pub mother: Option<u32>,
    /// The hunter that has it.
    pub by: Option<u32>,
}

/// Counts for the soak report.
#[derive(Clone, Copy, Default)]
pub struct CryTally {
    pub given: [u32; 4],
    /// Hunters that set out for an ordinary voice, and calls a clever animal kept to itself.
    pub overheard: u32,
    pub hushed: u32,
    /// Mothers that set out, that got there, and hunters they drove off their young.
    pub mothers: u32,
    pub reunited: u32,
    pub rescued: u32,
    /// Hunters and packs that set out; lone hunters that found nothing there but had a look round, that went for live prey
    /// there, that found meat, and that took it from another.
    /// went for live prey there, that found meat, and that took it from another.
    pub hunters: u32,
    pub packs: u32,
    pub came: u32,
    pub joined: u32,
    pub meals: u32,
    pub stolen: u32,
    /// Times an animal was made nervous.
    pub uneased: u32,
}

impl CryTally {
    pub fn report(&self) -> String {
        format!(
            "distress cries: {} wounded, {} trapped, {} lost young (and {} ordinary calls, which drew a hunter {} times; {} kept back with a hunter near); animals made nervous {}; mothers set out {}, reached their young {}, drove a hunter off it {}; hunters set out {} and packs {}, lone ones found nothing {}, went for prey there {}, found meat {}, took it from another {}",
            self.given[0], self.given[1], self.given[2], self.given[3], self.overheard, self.hushed, self.uneased, self.mothers, self.reunited, self.rescued, self.hunters, self.packs, self.came, self.joined, self.meals, self.stolen
        )
    }
}

/// ISLA_CRIES=off keeps every animal silent (for comparisons).
fn silenced() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| matches!(std::env::var("ISLA_CRIES").ok().as_deref(), Some("off" | "0" | "no")))
}

/// How far a cry from a body of this radius carries in the open to middling ears: a hatchling's about 430, a
/// Parasaurolophus' 860, a Brachiosaurus' 1330.
pub fn reach(radius: f32) -> f32 {
    250.0 + 45.0 * radius
}

/// How far off `c` hears a cry of this reach.
fn hears_from(c: &Creature, cry: &Cry) -> f32 {
    let own = cry.mother == Some(c.id);
    cry.reach * (0.7 + 0.06 * c.stat(ALE)) * if own { MOTHERS_EAR } else { 1.0 } * if c.state == State::Sleeping { ASLEEP } else { 1.0 }
}

impl World {
    /// The share of a sound's reach left between two points: walls muffle it.
    pub fn muffled(&self, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        if !self.wall_between(ax, ay, bx, by) {
            1.0
        } else if self.view_share(ax, ay, bx, by) > 0.0 {
            PAST_WINDOW
        } else {
            PAST_WALL
        }
    }

    /// What `c` has to cry about, if anything, and the hunter to blame.
    fn woe(&self, c: &Creature) -> Option<(Woe, Option<u32>)> {
        let by = self.hunted_by.get(&c.id).and_then(|v| {
            v.iter().filter_map(|h| self.get(h.0)).filter(|h| matches!(h.state, State::Hunting | State::Stalking)).map(|h| (h, dist(c.x, c.y, h.x, h.y))).filter(|h| h.1 < 260.0 + h.0.radius()).min_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0)
        });
        let hp = c.health / c.max_health();
        // (one hiding in a room or a thicket keeps quiet, and one that is fighting back has no breath for it until it is losing)
        if matches!(c.state, State::HoldingOut | State::Freezing) || (matches!(c.state, State::Defending | State::Mobbing | State::Vendetta) && hp > 0.35) {
            return None;
        }
        let young = c.growth() < bonds::LEAVES_MOTHER;
        if let Some(h) = by {
            let near = dist(c.x, c.y, h.x, h.y) < 90.0 + h.radius() + c.radius();
            let shut_in = || self.nav.as_ref().map_or(false, |n| n.room_at(c.x, c.y).map_or(false, |r| n.room_at(h.x, h.y).map_or(false, |q| q.0 == r.0)));
            // held down, crippled, bogged down, or run into a corner indoors
            if near && (c.fracture_t > 0.0 || c.broken_leg > 0.0 || (c.depth > 0.5 && !aquatic(c.sp)) || shut_in()) {
                return Some((Woe::Trapped, Some(h.id)));
            }
            if (c.hurt_t > 0.0 || c.bleed_t > 0.0) && (young || hp < 0.7) {
                return Some((Woe::Wounded, Some(h.id)));
            }
            return None;
        }
        if c.bleed_t > 0.0 && hp < 0.4 {
            return Some((Woe::Wounded, None));
        }
        if young && c.state != State::Sleeping {
            let m = self.get(c.mother_id()?)?;
            // (it doesn't dare with a hunter in sight)
            let watched = self.sight_of(c).and_then(|s| s.hunters.as_ref()).map_or(false, |h| !h.is_empty());
            if dist(c.x, c.y, m.x, m.y) < LOST || watched {
                return None;
            }
            let company = self.creature_grid.any(c.x, c.y, COMPANY, |j| {
                let o = &self.creatures[j];
                o.alive && o.sp == c.sp && o.id != c.id && o.growth() >= bonds::LEAVES_MOTHER && dist(c.x, c.y, o.x, o.y) < COMPANY
            });
            if !company {
                return Some((Woe::Lost, None));
            }
        }
        None
    }

    /// An animal in trouble cries out: every 3.5-6 s under attack, every 14-24 s when lost or left bleeding.
    pub(super) fn cry_for_help(&mut self, c: &mut Creature) {
        if c.cry_cd > 0.0 || silenced() {
            return;
        }
        let Some((why, by)) = self.woe(c) else {
            c.cry_cd = 0.5; // (looks again in half a second)
            return;
        };
        c.cry_cd = if by.is_some() { self.rng.range(3.5, 6.0) } else { self.rng.range(14.0, 24.0) };
        self.cry_out(Cry { x: c.x, y: c.y, sp: c.sp, reach: reach(c.radius()), why, who: Some(c.id), mother: c.mother_id(), by });
    }

    /// A cry goes up. (It needn't come from an animal: a lure would do as well.)
    pub fn cry_out(&mut self, cry: Cry) {
        self.probe.cries.given[cry.why as usize] += 1;
        let voice = if cry.why == Woe::Lost { heard::YOUNG_LOST } else { heard::DISTRESS };
        self.fx_as(Fx::Cry, cry.x, cry.y, cry.sp, 0.0, cry.reach * 0.25, Some(voice));
        self.cries.push(cry);
    }

    /// The voice of a plant- or egg-eater at (x, y), to be overheard at the end of the step.
    pub(super) fn overheard(&mut self, x: f32, y: f32, sp: usize) {
        if SPECIES[sp].diet == Diet::Carn || silenced() || wary::off() {
            return;
        }
        let who = {
            let mut near = Vec::new();
            self.creature_grid.query(x, y, 60.0, &mut near);
            near.iter().map(|&j| &self.creatures[j as usize]).filter(|c| c.alive && c.sp == sp).min_by(|a, b| dist(a.x, a.y, x, y).total_cmp(&dist(b.x, b.y, x, y))).map(|c| c.id)
        };
        if who.map_or(true, |id| self.is_spy(id)) {
            return;
        }
        self.probe.cries.given[Woe::Loud as usize] += 1;
        self.cries.push(Cry { x, y, sp, reach: reach(SPECIES[sp].base_radius) * LOUD, why: Woe::Loud, who, mother: None, by: None });
    }

    /// Whether `c` had better keep its mouth shut: a clever plant- or egg-eater that knows of a hunter to fear close by, not counting
    /// `at`, the one it would be calling at.
    pub(super) fn holds_its_tongue(&mut self, c: &Creature, at: Option<u32>) -> bool {
        if c.is_carn() || c.stat(INT) < DISCREET || wary::off() {
            return false;
        }
        let knows = self.sight_of(c).and_then(|s| s.hunters.as_ref()).map_or(false, |h| h.iter().any(|h| Some(h.id) != at && self.get(h.id).map_or(false, |o| self.fears(c, o))));
        self.probe.cries.hushed += knows as u32;
        knows
    }

    /// At the end of a step, everyone within earshot of its cries makes up its mind about them.
    pub(super) fn answer_cries(&mut self) {
        let mut near = Vec::new();
        for cry in std::mem::take(&mut self.cries) {
            near.clear();
            self.creature_grid.query(cry.x, cry.y, cry.reach * 1.3 * MOTHERS_EAR, &mut near);
            // (nervousness spreading through each herd that has heard it)
            let mut herds: Vec<(u32, f32)> = Vec::new();
            let mut packs: Vec<u32> = Vec::new();
            for &j in &near {
                let c = self.creatures[j as usize];
                if !c.alive || Some(c.id) == cry.who || Some(c.id) == cry.by || (cry.why == Woe::Loud && !c.is_carn()) {
                    continue;
                }
                let d = dist(c.x, c.y, cry.x, cry.y);
                let far = hears_from(&c, &cry);
                if d > far || d > far * self.muffled(cry.x, cry.y, c.x, c.y) {
                    continue;
                }
                if cry.mother == Some(c.id) {
                    self.call_mother(j as usize, &cry);
                } else if c.is_carn() {
                    self.tempt(j as usize, &cry, d, &mut packs);
                } else {
                    let v = (0.3 + 0.7 * (1.0 - d / far)) * if c.sp == cry.sp { 1.0 } else { OTHER_KIND } * if cry.why == Woe::Lost { ONLY_LOST } else { 1.0 };
                    self.unsettle(j as usize, &cry, v);
                    if let Some(g) = c.group {
                        match herds.iter_mut().find(|h| h.0 == g) {
                            Some(h) => h.1 = h.1.max(v),
                            None => herds.push((g, v)),
                        }
                    }
                }
            }
            if !herds.is_empty() {
                for j in 0..self.creatures.len() {
                    let c = &self.creatures[j];
                    if !c.alive || Some(c.id) == cry.who || c.state == State::Sleeping {
                        continue;
                    }
                    if let Some(h) = c.group.and_then(|g| herds.iter().find(|h| h.0 == g)) {
                        let v = h.1 * SPREADS;
                        self.unsettle(j, &cry, v);
                    }
                }
            }
        }
    }

    fn unsettle(&mut self, j: usize, cry: &Cry, v: f32) {
        let c = self.creatures[j];
        let v = v * (1.0 - 0.3 * c.lean(NRV));
        if v <= c.unease {
            return;
        }
        if c.unease <= LOOKS_UP && v > LOOKS_UP {
            self.probe.cries.uneased += 1;
        }
        // a loner about nothing in particular moves off, away from it
        let (ax, ay) = (c.x - cry.x, c.y - cry.y);
        let l = (ax * ax + ay * ay).sqrt().max(1.0);
        let (tx, ty) = (c.x + ax / l * 400.0, c.y + ay / l * 400.0);
        let off = c.group.is_none() && c.state == State::Wandering && v > WAKES && !armoured(&c) && self.mother_near(&c).is_none() && self.terrain.is_land(tx, ty);
        let c = &mut self.creatures[j];
        c.unease = v.min(1.0);
        c.unease_at = (cry.x, cry.y);
        if off {
            c.lure = Lure::None;
            (c.tx, c.ty) = (tx, ty);
            c.wander_t = 10.0;
        }
    }

    /// Her own young: a mother sets out for one that is lost, and the bolder she is the sooner for one under attack.
    fn call_mother(&mut self, j: usize, cry: &Cry) {
        let c = self.creatures[j];
        if c.thirst < 10.0 || matches!(c.state, State::Fleeing | State::Vendetta | State::Defending | State::Mobbing | State::HoldingOut) {
            return;
        }
        let new = c.heed != Heed::Young;
        if new && cry.by.is_some() && !self.rng.chance(0.25 + 0.06 * c.stat(AGG)) {
            return;
        }
        if new {
            self.probe.cries.mothers += 1;
            if c.state == State::Sleeping {
                let mut up = c;
                self.startled(&mut up);
                self.creatures[j] = up;
            }
        }
        let c = &mut self.creatures[j];
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        c.rouse_t = 0.0;
        c.has_bed = false;
        c.heed = Heed::Young;
        c.heed_id = cry.who.unwrap_or(0);
        c.heed_at = (cry.x, cry.y);
        c.heed_t = 25.0;
    }

    /// Going to her young, straight to it. It ends when they are together with no hunter at it, or it is dead, or she
    /// has heard nothing more for 25 s.
    pub(super) fn go_to_young(&mut self, c: &mut Creature, frac: &mut f32) -> bool {
        let young = self.get(c.heed_id).copied();
        let Some(y) = young.filter(|_| c.heed_t > 0.0 && c.thirst > 6.0) else {
            c.heed = Heed::None;
            return false;
        };
        let hunted = self.hunted_by.get(&y.id).map_or(false, |v| !v.is_empty());
        let near = 60.0 + c.radius() + y.radius();
        if dist(c.x, c.y, y.x, y.y) < near {
            // (close by she sees it, wherever it has got to)
            if !hunted {
                self.probe.cries.reunited += 1;
                c.heed = Heed::None;
                return false;
            }
            c.heed_at = (y.x, y.y);
        } else if dist(c.x, c.y, c.heed_at.0, c.heed_at.1) < 40.0 {
            // where the cry came from, and it isn't here: she goes on if she can see it, or else waits for the next
            if self.can_see(c, &y, c.vision() * self.vision_mult()) {
                c.heed_at = (y.x, y.y);
            }
        }
        c.state = State::Answering;
        c.lure = Lure::None;
        (c.tx, c.ty) = c.heed_at;
        *frac = if hunted { 1.0 } else { 0.7 };
        true
    }

    /// A hunter hears it. A hungry one that isn't after something already may go and look: the hungrier, the cleverer
    /// and the nearer the likelier, unless it knows the voice for no prey of its own. With another hunter on the spot it
    /// goes only if it would not give way to it, or is starving. A pack goes together or not at all.
    fn tempt(&mut self, j: usize, cry: &Cry, d: f32, packs: &mut Vec<u32>) {
        let c = self.creatures[j];
        // (one only creeping up on something, or getting its breath back after a hunt that failed, is open to a better offer)
        let hunting = c.committed_to.is_some() || (c.target_id.is_some() && !matches!(c.state, State::Stalking | State::LyingInWait));
        if c.hunger >= HUNTER_HUNGER || c.thirst < 20.0 || c.growth() < 0.6 || c.fatigue > 85.0 || c.flee_t > 0.0 || hunting || c.is_phobic(cry.sp) || self.mending(&c) {
            return;
        }
        if matches!(c.state, State::Sleeping | State::Feeding | State::Fishing | State::Vendetta | State::Duelling | State::Courting | State::SeekingMate | State::HoldingOut | State::Defending) {
            return;
        }
        // (a hunter that keeps to the water leaves cries on land alone)
        if c.sp == DSUC && self.terrain.water_at(cry.x, cry.y) == Water::None {
            return;
        }
        if c.sp == cry.sp && c.hunger >= 40.0 {
            return;
        }
        if c.heed == Heed::Meal && cry.who != Some(c.heed_id) {
            return;
        }
        let new = c.heed != Heed::Meal;
        let pack = c.group.filter(|_| pack_raptor(c.sp)).and_then(|g| self.group_idx(g)).filter(|&gi| self.groups[gi].count >= 2);
        if let Some(h) = cry.by.and_then(|id| self.get(id)) {
            if (h.group.is_some() && h.group == c.group) || (c.hunger > 20.0 && gives_way(&c, self.side_of(&c), self.side_of(h))) {
                return;
            }
        }
        // (with nobody at it, only a cry from something it could take is worth the walk)
        let prey = cry.who.and_then(|id| self.get(id));
        if cry.by.is_none() && prey.map_or(false, |o| !self.valid_prey(&c, o, pack.is_some())) {
            return;
        }
        if new {
            let p = (0.2 + 0.04 * c.stat(INT)) * (1.4 - c.hunger / HUNTER_HUNGER) * (1.2 - 0.6 * d / cry.reach).max(0.2) * if cry.why == Woe::Loud { TEMPTS } else { 1.0 };
            if !self.rng.chance(p) || !self.can_get_to(&c, cry.x, cry.y) {
                return;
            }
        }
        self.probe.cries.overheard += (new && cry.why == Woe::Loud) as u32;
        if let Some(gi) = pack {
            let g = &mut self.groups[gi];
            if g.hunt_target.is_none() && !packs.contains(&g.id) {
                packs.push(g.id);
                (g.tx, g.ty) = (cry.x, cry.y);
                g.state = GroupState::Migrating;
                g.timer = 0.0;
                self.probe.cries.packs += 1;
            }
            return;
        }
        if new {
            self.probe.cries.hunters += 1;
        }
        let c = &mut self.creatures[j];
        c.target_id = None;
        c.hunt_rest = 0.0;
        c.heed = Heed::Meal;
        c.heed_id = cry.who.unwrap_or(0);
        c.heed_at = (cry.x, cry.y);
        // (long enough to walk there and look about)
        c.heed_t = 12.0 + d / (c.def().max_speed * c.speed_mult() * 0.4).max(5.0);
    }

    /// On its way to where the cry came from, then a few seconds looking about there. Prey or meat it comes in sight of
    /// is dealt with as any other (see `carn_hunt`).
    pub(super) fn follow_cry(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        if c.heed_t <= 0.0 || c.thirst < 15.0 {
            c.heed = Heed::None;
            return false;
        }
        c.state = State::Investigating;
        if dist(c.x, c.y, c.heed_at.0, c.heed_at.1) < 40.0 + c.radius() {
            if c.heed_t > 4.0 + dt {
                self.probe.cries.came += 1;
                c.heed_t = 4.0;
            }
            (c.tx, c.ty) = (c.x, c.y);
            *frac = 0.0;
        } else {
            (c.tx, c.ty) = c.heed_at;
            *frac = 0.65;
        }
        true
    }

    /// The hunter that followed a cry has meat before it, at (x, y): counted, and whether it was another's.
    pub(super) fn found_meal(&mut self, c: &mut Creature, x: f32, y: f32) {
        c.heed = Heed::None;
        if dist(x, y, c.heed_at.0, c.heed_at.1) > 400.0 {
            return;
        }
        self.probe.cries.meals += 1;
        let others = self.creature_grid.any(x, y, 200.0, |j| {
            let o = &self.creatures[j];
            o.alive && o.id != c.id && o.state == State::Feeding && o.is_carn() && (o.group.is_none() || o.group != c.group) && dist(x, y, o.x, o.y) < 200.0
        });
        if others {
            self.probe.cries.stolen += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty stretch of open land, and animals set down on it.
    fn field() -> (World, f32, f32) {
        let mut w = World::new(5);
        w.creatures.clear();
        w.groups.clear();
        w.carcasses.clear();
        w.immigration = false;
        let far = |w: &World, x: f32, y: f32| w.nav.as_ref().map_or(true, |n| n.far_from_all(x, y));
        let (x, y) = (0..20000)
            .map(|k| ((k % 160) as f32 * 80.0, (k / 160) as f32 * 80.0))
            .find(|&(x, y)| (-6..=6).all(|i| (-2..=2).all(|j| { let (px, py) = (x + i as f32 * 80.0, y + j as f32 * 80.0); w.terrain.is_land(px, py) && w.terrain.water_at(px, py) == Water::None && far(&w, px, py) })))
            .expect("open land");
        (w, x, y)
    }
    fn put(w: &mut World, sp: usize, x: f32, y: f32) -> usize {
        w.spawn(sp, x, y, 1.0, false, None);
        let c = w.creatures.last_mut().unwrap();
        c.stats = [5.0; 6];
        c.temper = [5.5; 3];
        c.health = c.max_health();
        c.hunger = 80.0;
        c.thirst = 90.0;
        c.fatigue = 0.0;
        c.state = State::Wandering;
        w.rebuild_index();
        w.creatures.len() - 1
    }
    fn cry(sp: usize, x: f32, y: f32) -> Cry {
        Cry { x, y, sp, reach: reach(SPECIES[sp].base_radius), why: Woe::Wounded, who: None, mother: None, by: None }
    }

    #[test]
    fn the_bigger_the_louder() {
        let mut w = World::new(1);
        let far = |w: &mut World, sp| reach(w.new_creature(sp, 0.0, 0.0, 1.0, true, false).radius());
        assert!(far(&mut w, PSIT) < far(&mut w, PARA) && far(&mut w, PARA) < far(&mut w, BRACH));
        let hatchling = w.new_creature(PARA, 0.0, 0.0, 1.0, true, true);
        assert!(reach(hatchling.radius()) < reach(SPECIES[PARA].base_radius) * 0.75);
    }

    #[test]
    fn a_cry_unsettles_plant_eaters_in_earshot() {
        let (mut w, x, y) = field();
        let own = put(&mut w, DRYO, x - 200.0, y);
        let other = put(&mut w, PARA, x + 200.0, y);
        let away = put(&mut w, DRYO, x, y + 1500.0);
        w.cry_out(cry(DRYO, x, y));
        w.answer_cries();
        let u = |w: &World, i: usize| w.creatures[i].unease;
        assert!(u(&w, own) > u(&w, other) && u(&w, other) > LOOKS_UP && u(&w, away) == 0.0, "{} {} {}", u(&w, own), u(&w, other), u(&w, away));
    }

    #[test]
    fn nerves_spread_through_a_herd() {
        let (mut w, x, y) = field();
        let g = w.new_group(DRYO, x, y);
        let near = put(&mut w, DRYO, x + 60.0, y);
        let far = put(&mut w, DRYO, x, y + 1500.0);
        w.creatures[near].group = Some(g);
        w.creatures[far].group = Some(g);
        w.cry_out(cry(DRYO, x, y));
        w.answer_cries();
        let (a, b) = (w.creatures[near].unease, w.creatures[far].unease);
        assert!(b > LOOKS_UP && b < a, "{a} {b}");
    }

    #[test]
    fn only_a_hungry_hunter_is_tempted() {
        let (mut w, x, y) = field();
        let rex = put(&mut w, TREX, x + 400.0, y);
        let mut went = |w: &mut World, hunger: f32| {
            (0..200)
                .filter(|_| {
                    let c = &mut w.creatures[rex];
                    c.hunger = hunger;
                    c.heed = Heed::None;
                    w.cry_out(cry(PARA, x, y));
                    w.answer_cries();
                    w.creatures[rex].heed == Heed::Meal
                })
                .count()
        };
        let (fed, peckish, starving) = (went(&mut w, 80.0), went(&mut w, 55.0), went(&mut w, 15.0));
        assert!(fed == 0 && peckish > 5 && starving > peckish, "{fed} {peckish} {starving}");
    }

    #[test]
    fn the_weaker_hunter_leaves_the_stronger_to_its_catch() {
        let (mut w, x, y) = field();
        let rex = put(&mut w, TREX, x, y);
        let carno = put(&mut w, CARN, x + 300.0, y);
        let mut c = cry(PARA, x, y);
        let mut went = |w: &mut World, holder: usize, comer: usize| {
            c.by = Some(w.creatures[holder].id);
            (0..100).filter(|_| {
                w.creatures[comer].hunger = 35.0;
                w.creatures[comer].heed = Heed::None;
                w.cry_out(c);
                w.answer_cries();
                w.creatures[comer].heed == Heed::Meal
            }).count()
        };
        let (carno_to_rex, rex_to_carno) = (went(&mut w, rex, carno), went(&mut w, carno, rex));
        assert!(carno_to_rex == 0 && rex_to_carno > 5, "{carno_to_rex} {rex_to_carno}");
    }

    #[test]
    fn a_lost_youngster_calls_and_its_mother_comes() {
        let (mut w, x, y) = field();
        let mum = put(&mut w, ANKY, x - 250.0, y);
        let baby = put(&mut w, ANKY, x + 250.0, y);
        let mum_id = w.creatures[mum].id;
        let c = &mut w.creatures[baby];
        c.born = true;
        c.age = 0.0;
        c.health = c.max_health();
        learn(c, mum_id, ANKY, Tie::Mother, 30.0);
        let id = c.id;
        for _ in 0..1200 {
            w.step(0.05);
            if w.probe.cries.reunited > 0 {
                break;
            }
        }
        let t = w.probe.cries;
        assert!(t.given[Woe::Lost as usize] > 0 && t.mothers > 0 && t.reunited > 0, "{}", t.report());
        let (m, b) = (w.get(mum_id).unwrap(), w.get(id).unwrap());
        assert!(dist(m.x, m.y, b.x, b.y) < 200.0);
    }

    #[test]
    fn walls_muffle() {
        let w = World::new(3);
        let nav = w.nav.clone().unwrap();
        let mut seen = [false; 3];
        for b in &nav.ruins.buildings {
            for r in &b.rooms {
                let (mx, my) = r.mid();
                let (ax, ay) = b.to_world(mx, my);
                for k in 0..12 {
                    let a = k as f32 * 0.52;
                    let (bx, by) = (ax + a.cos() * 400.0, ay + a.sin() * 400.0);
                    match w.muffled(ax, ay, bx, by) {
                        m if m == PAST_WALL => seen[0] = true,
                        m if m == PAST_WINDOW => seen[1] = true,
                        _ => seen[2] = true,
                    }
                }
            }
        }
        assert_eq!(seen, [true; 3]);
    }
}
