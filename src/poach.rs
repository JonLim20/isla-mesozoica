// The Poacher's Tale (Jon, 31 Dec 2026), its first two steps: the Poacher's own body and pack (quicker, quieter, more of everything),
// snares, meat thrown for predators, and the egg hunt. All of it hangs on `Kit::bag`: without it (the Spy's Tale, The Living Island, the
// Poacher of the battle room) nothing here does anything. The betrayal, the portal camp and the escape come later: for now a boat
// comes to the dock once the contract is filled. Numbers with a * are guesses to be tuned in play. How it looks is in poach_ui.rs; how it
// is saved in keep.rs.

use super::*;

/// A new thing kept here must be given a value for runs saved before it: `#[serde(default)]` on the struct sees to that.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Satchel {
    pub snares: u32,
    /// Snares set, and meat lying about.
    pub laid: Vec<Snare>,
    pub bait: Vec<Bait>,
    /// The last snare to go off: where, how long ago, and whether it held.
    #[serde(skip)]
    pub sprung: Option<(f32, f32, f32, bool)>,
    #[serde(skip)]
    look_t: f32,
    #[serde(skip)]
    throw_t: f32,
    /// The contract and its eggs (none in the testing room).
    pub tale: Option<Tale>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Snare {
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub age: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Bait {
    pub x: f32,
    pub y: f32,
    pub raw: bool,
    /// Seconds of eating it has had.
    #[serde(default)]
    pub eaten: f32,
}

/// An egg that glows and never hatches.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Glow {
    /// The number of the clutch it came with, or one of its own.
    pub id: u32,
    pub sp: usize,
    pub x: f32,
    pub y: f32,
    pub mother: u32,
    pub until: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Taken {
    pub sp: usize,
    pub t: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Tale {
    pub contract: u32,
    /// Eggs in hand, a T. rex's or a Carnotaurus's counting as two.
    pub got: u32,
    pub taken: Vec<Taken>,
    pub eggs: Vec<Glow>,
    /// (its own luck, so that the island's is left alone)
    rng: Rng,
    /// Clutches from this number on haven't been looked at.
    next: u32,
    called: bool,
    /// How many have been laid in all, for the tests.
    #[serde(default)]
    pub laid: u32,
}

/// The three contracts (Jon).
pub const CONTRACTS: [u32; 3] = [6, 12, 18];
/// Whose eggs glow.
pub const LAYS: [usize; 7] = [VELO, DEINO, UTAH, BARY, CARN, TREX, DSUC];
/// One clutch in so many leaves one, and how long it lies there.
const ONE_IN: f32 = 1.0 / 6.0;
const LIES: f32 = DAY_SECONDS;
/// A parent whose other eggs have hatched is back at the glowing one for this share of the time*, in turns of so long*.
const BACK: f32 = 0.4;
const TURNS: f32 = 300.0;
pub const EGG_SECS: f32 = 3.5;

// the body
pub const BREATH: f32 = 13.0;
pub(super) const PACE: f32 = 50.0 / 45.0;
pub(super) const RUNS: Gait = Gait { speed: 1.72, seen: 1.02, heard: SPRINT.heard };
pub(super) const STANDS: Gait = Gait { speed: UPRIGHT.speed, seen: 0.85, heard: UPRIGHT.heard };
pub(super) const CROUCHES: Gait = Gait { speed: CROUCHED.speed, seen: 0.4, heard: CROUCHED.heard };
pub(super) const LIES_FLAT: Gait = Gait { speed: PRONE.speed, seen: 0.2, heard: PRONE.heard };
/// 100 units in a dodge.
pub(super) const ROLLS: f32 = 263.0;
/// How long making things takes, against the Spy.
pub(super) const DEFT: f32 = 0.6;
pub(super) const MOST: [u32; 4] = [18, 12, 14, 16];
pub const MOST_RAW: u32 = 4;
pub const MOST_SNARES: u32 = 2;
/// Arrows in the quiver to begin with*.
const QUIVER: u32 = 6;

// snares
const SNARED: f32 = 2.0;
const LEG: f32 = 0.04;
/// Set so close a dodge drops one: a hunter this near.
const CLOSE_BY: f32 = 170.0;
/// Of a kind this heavy, a well-grown one breaks it.
const GIANT: f32 = 5000.0;
/// The oldest goes when more than so many are set.
const MOST_LAID: usize = 6;

// meat
const THROW: f32 = 340.0;
const TEMPTED: f32 = 97.0;
/// A cooked ration is noticed from this share of the way*.
const COOKED: f32 = 0.5;
const MEAL_SECS: f32 = 3.0;
const FILLS: f32 = 5.0;
const MOST_BAIT: usize = 12;

/// What it counts for.
pub fn worth(sp: usize) -> u32 {
    1 + matches!(sp, TREX | CARN) as u32
}

impl Tale {
    fn new(contract: u32, seed: u64, next: u32) -> Tale {
        Tale { contract, got: 0, taken: Vec::new(), eggs: Vec::new(), rng: Rng::new(seed), next, called: false, laid: 0 }
    }

    pub fn filled(&self) -> bool {
        self.got >= self.contract
    }
}

impl Spy {
    pub fn bag(&self) -> Option<&Satchel> {
        self.kit.bag.as_deref()
    }

    pub fn tale(&self) -> Option<&Tale> {
        self.bag().and_then(|b| b.tale.as_ref())
    }

    /// The most breath there is.
    pub fn breath(&self) -> f32 {
        if self.kit.bag.is_some() { BREATH } else { STAMINA }
    }

    /// The Poacher's body and hands. (The tale also takes the guns away.)
    pub fn be_poacher(&mut self) {
        self.kit.blades = Some(Default::default());
        self.kit.bag = Some(Default::default());
        self.kit.bow = true;
        self.tool = Tool::Bow;
        self.stamina = BREATH;
    }
}

impl World {
    /// The Poacher's Tale begins, with this many eggs to bring. False on an island without a settlement or a pier.
    pub fn land_poacher(&mut self, contract: u32) -> bool {
        if !self.land_spy() {
            return false;
        }
        let seed = (self.terrain.seed as u64) << 20 ^ self.time.to_bits() as u64 ^ 0xe66;
        let mut tale = Tale::new(contract, seed, self.next_id);
        self.first_eggs(&mut tale);
        let Some(mut s) = self.spy.take() else { return false };
        s.be_poacher();
        s.kit.arrows = QUIVER;
        // (a bow and a blade, and no scanner: nothing for a gun lies about, and there is no shard)
        (s.loaded, s.spare) = ([0; 2], [0; 2]);
        s.ammo.retain(|a| a.gun >= GUNS.len());
        (s.shard.found, s.shard.taken) = (true, true);
        s.by_air = false;
        s.notes.clear();
        s.note(format!("Find {contract} glowing eggs. Predators leave them by their nests, and come back to them."));
        s.kit.bag.as_mut().unwrap().tale = Some(tale);
        self.names.insert(s.id, "The Poacher".into());
        self.spy = Some(s);
        true
    }

    /// Those there are already: of the mothers that laid in the last day, one in six left one.
    fn first_eggs(&self, tale: &mut Tale) {
        for c in self.creatures.iter().filter(|c| c.alive && !c.male && c.is_adult() && LAYS.contains(&c.sp)) {
            let all = breed_cd_mult(c.sp) * MOTHER_COOLDOWN;
            let nest = self.nests.iter().find(|n| n.mother == c.id);
            let ago = if nest.is_some() { 0.0 } else { all - c.breed_cd };
            if (c.breed_cd <= 0.0 && nest.is_none()) || !(0.0..LIES).contains(&ago) || !tale.rng.chance(ONE_IN) {
                continue;
            }
            let (x, y) = nest.map_or((c.x, c.y), |n| (n.x + 9.0, n.y));
            if self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) < 0.3 {
                tale.eggs.push(Glow { id: nest.map_or(c.id, |n| n.id), sp: c.sp, x, y, mother: c.id, until: self.time + LIES - ago });
            }
        }
    }

    /// A step of what only the Poacher has.
    pub(super) fn poach(&mut self, s: &mut Spy, c: &Creature, o: &Orders, dt: f32) {
        if s.kit.bag.is_none() {
            return;
        }
        self.throws(s, c, o, dt);
        if o.snare {
            self.sets_snare(s, c);
        }
        self.tend_snares(s, dt);
        self.draws_to_bait(s, c, dt);
        self.tend_eggs(s);
    }

    // ---------------------------------------------------------------- meat

    fn throws(&mut self, s: &mut Spy, c: &Creature, o: &Orders, dt: f32) {
        let g = s.kit.bag.as_mut().unwrap();
        g.throw_t = (g.throw_t - dt).max(0.0);
        if !o.throw || g.throw_t > 0.0 || s.swimming || s.kit.asleep || s.dodge_t > 0.0 || s.bandage_t > 0.0 || s.kit.job.is_some() {
            return;
        }
        let raw = s.kit.raw > 0;
        if !raw && s.kit.rations == 0 {
            s.note("No meat to throw. Cut some from a carcass with the machete.");
            s.cue("ui_error", 0.3);
            return;
        }
        if raw { s.kit.raw -= 1 } else { s.kit.rations -= 1 }
        s.kit.bag.as_mut().unwrap().throw_t = 0.5;
        let far = o.look.map_or(THROW, |l| dist(l.0, l.1, c.x, c.y)).clamp(20.0, THROW);
        // (over the animals' heads, but not through a wall)
        let mut end = 0.0;
        while end < far && !self.wall_between(c.x, c.y, c.x + s.aim.cos() * (end + 6.0), c.y + s.aim.sin() * (end + 6.0)) {
            end += 6.0;
        }
        let end = end.min(far);
        let to = (c.x + s.aim.cos() * end, c.y + s.aim.sin() * end);
        s.kit.flights.push(kit::Flight { from: (c.x, c.y), to, t: 0.0, secs: (end / 420.0).max(0.15), what: kit::Thrown::Meat(raw) });
        s.cue("rock_throw", 0.5);
    }

    /// It comes down.
    pub(super) fn meat_lands(&mut self, s: &mut Spy, x: f32, y: f32, raw: bool) {
        let Some(g) = s.kit.bag.as_mut() else { return };
        if !self.terrain.is_land(x, y) || self.terrain.depth_at(x, y) > 0.5 {
            s.note("The water has taken it.");
            return;
        }
        if g.bait.len() >= MOST_BAIT {
            g.bait.remove(0);
        }
        g.bait.push(Bait { x, y, raw, eaten: 0.0 });
        g.look_t = 0.0;
    }

    /// Any predator with room for it that can see a piece goes for it, even one that was after him; not one in a rage at him that has
    /// him in sight, nor one that sleeps or runs.
    fn draws_to_bait(&mut self, s: &mut Spy, me: &Creature, dt: f32) {
        let g = s.kit.bag.as_mut().unwrap();
        g.look_t -= dt;
        if g.bait.is_empty() || g.look_t > 0.0 {
            return;
        }
        g.look_t = 0.25;
        let mut near = Vec::new();
        for b in g.bait.clone() {
            near.clear();
            self.creature_grid.query(b.x, b.y, 1600.0, &mut near);
            for &j in &near {
                let mut q = self.creatures[j as usize];
                let d = dist(q.x, q.y, b.x, b.y);
                if !q.alive || !q.is_carn() || q.hunger >= TEMPTED || q.heed == Heed::Bait || q.flee_t > 0.0 || matches!(q.state, State::Sleeping | State::Duelling | State::Fleeing) || d > q.vision() * if b.raw { 1.0 } else { COOKED } || self.is_killer(q.id) || self.is_a_man(q.id) || q.id == me.id {
                    continue;
                }
                // (a crocodile doesn't leave its bank for a scrap)
                if (q.sp == DSUC && d > 300.0) || self.wall_between(q.x, q.y, b.x, b.y) {
                    continue;
                }
                let angry = q.irate_at == Some(me.id);
                if angry && self.view_of(&q, me) > 0.0 && dist(q.x, q.y, me.x, me.y) < q.vision() {
                    continue;
                }
                if angry {
                    (q.irate_at, q.irate, q.state) = (None, 0.0, State::Wandering);
                } else if q.state == State::Vendetta {
                    continue;
                }
                s.strikes.retain(|k| k.0 != q.id);
                (q.target_id, q.committed_to, q.search_t, q.chase_t) = (None, None, 0.0, 0.0);
                (q.heed, q.heed_id, q.heed_at) = (Heed::Bait, 0, (b.x, b.y));
                q.heed_t = 6.0 + d / (q.def().max_speed * q.speed_mult() * 0.5).max(5.0);
                self.creatures[j as usize] = q;
            }
        }
    }

    /// On its way to a piece of meat, and eating it.
    pub(in crate::sim) fn to_bait(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let g = self.spy.as_mut().and_then(|s| s.kit.bag.as_mut());
        let lies = g.and_then(|g| { let k = g.bait.iter().position(|b| dist(b.x, b.y, c.heed_at.0, c.heed_at.1) < 1.0)?; Some((g, k)) });
        let Some((g, k)) = lies.filter(|_| c.heed_t > 0.0) else {
            c.heed = Heed::None;
            return false;
        };
        let b = &mut g.bait[k];
        if dist(c.x, c.y, b.x, b.y) > 14.0 + c.radius() {
            c.state = State::Investigating;
            (c.tx, c.ty) = (b.x, b.y);
            *frac = 0.85;
            return true;
        }
        c.state = State::Feeding;
        (c.tx, c.ty) = (c.x, c.y);
        *frac = 0.0;
        c.heed_t = c.heed_t.max(1.0);
        b.eaten += dt;
        if b.eaten >= MEAL_SECS {
            g.bait.remove(k);
            c.hunger = (c.hunger + FILLS).min(100.0);
            c.heed = Heed::None;
            c.state = State::Wandering;
        }
        true
    }

    // ---------------------------------------------------------------- snares

    fn sets_snare(&mut self, s: &mut Spy, c: &Creature) {
        if s.swimming || s.kit.asleep || s.kit.up.is_some() || !self.terrain.is_land(c.x, c.y) {
            return;
        }
        let g = s.kit.bag.as_mut().unwrap();
        if g.snares == 0 {
            s.note("No snares. One takes 3 River Reeds.");
            s.cue("ui_error", 0.3);
            return;
        }
        g.drop_snare(c.x, c.y);
        s.cue("pickup_herb", 0.6);
        s.note("Snare set. [F] takes it up again.");
    }

    /// A dodge drops one, if something is after him or a hunter is close by.
    pub(super) fn dodge_snare(&mut self, s: &mut Spy, c: &Creature) {
        if s.kit.bag.as_ref().map_or(true, |g| g.snares == 0) {
            return;
        }
        let close = !s.strikes.is_empty() || self.creature_grid.any(c.x, c.y, CLOSE_BY + 30.0, |j| {
            let q = &self.creatures[j];
            q.alive && q.id != s.id && dist(q.x, q.y, c.x, c.y) < CLOSE_BY && q.state != State::Sleeping && (q.is_carn() || q.irate_at == Some(s.id) || self.is_killer(q.id) || self.is_a_man(q.id)) && !self.wall_between(c.x, c.y, q.x, q.y)
        });
        if close {
            s.kit.bag.as_mut().unwrap().drop_snare(c.x, c.y);
            s.cue("pickup_herb", 0.6);
        }
    }

    fn tend_snares(&mut self, s: &mut Spy, dt: f32) {
        let mut g = s.kit.bag.take().unwrap();
        g.sprung = g.sprung.map(|q| (q.0, q.1, q.2 + dt, q.3)).filter(|q| q.2 < 1.2);
        g.laid.iter_mut().for_each(|t| t.age += dt);
        let mut near = Vec::new();
        let mut k = 0;
        while k < g.laid.len() {
            let t = g.laid[k];
            near.clear();
            self.creature_grid.query(t.x, t.y, 45.0, &mut near);
            let in_it = near.iter().map(|&j| j as usize).find(|&j| {
                let q = &self.creatures[j];
                q.alive && q.id != s.id && t.age > 0.15 && dist(q.x, q.y, t.x, t.y) < q.radius() * 0.8 + 5.0 && !self.is_dazed(q.id) && !s.dazed.iter().any(|d| d.0 == q.id)
            });
            let Some(j) = in_it else {
                k += 1;
                continue;
            };
            g.laid.remove(k);
            let mut q = self.creatures[j];
            let breaks = q.def().mass >= GIANT && q.growth() > 0.6;
            g.sprung = Some((t.x, t.y, 0.0, !breaks));
            s.cue_at(if breaks { "arrow_land_wall" } else { "stunned_small" }, 0.8, t.x, t.y, 900.0);
            if breaks {
                continue;
            }
            s.strikes.retain(|b| b.0 != q.id);
            if self.is_a_man(q.id) {
                self.man_snared(q.id, SNARED);
                continue;
            }
            s.dazed.push((q.id, SNARED));
            q.wound_minor = q.wound_minor.max(self.rng.range(40.0, 90.0));
            if !self.is_killer(q.id) && q.broken_leg <= 0.0 && self.rng.chance(LEG) {
                q.broken_leg = self.rng.range(400.0, 900.0);
                s.cue_at("bone_break", 0.8, t.x, t.y, 700.0);
            }
            self.creatures[j] = q;
        }
        s.kit.bag = Some(g);
    }

    /// A commando in one: he stands where he is for that long.
    fn man_snared(&mut self, id: u32, secs: f32) {
        let other = self.commando.as_mut().and_then(|k| k.other.as_deref_mut());
        let many = self.squad.as_mut().into_iter().flat_map(|q| q.men.iter_mut()).filter_map(|m| m.body.as_deref_mut());
        for b in other.into_iter().chain(many).filter(|b| b.id == id) {
            b.stunned = b.stunned.max(secs);
            (b.fanning, b.fan_t) = (false, 0.0);
        }
    }

    // ---------------------------------------------------------------- eggs

    /// New ones by new clutches, old ones gone, and the boat once there are enough.
    fn tend_eggs(&mut self, s: &mut Spy) {
        let busy = s.kit.job.and_then(|j| match j.work { kit::Work::Egg(id) => Some(id), _ => None });
        let Some(t) = s.kit.bag.as_mut().unwrap().tale.as_mut() else { return };
        if self.next_id > t.next {
            for n in self.nests.iter().filter(|n| n.id >= t.next && LAYS.contains(&n.sp)) {
                if t.rng.chance(ONE_IN) {
                    t.eggs.push(Glow { id: n.id, sp: n.sp, x: n.x + 9.0, y: n.y, mother: n.mother, until: self.time + LIES });
                    t.laid += 1;
                }
            }
            t.next = self.next_id;
        }
        t.eggs.retain(|e| e.until > self.time || busy == Some(e.id));
        // (from what is saved anyway, so that it still works when the run is carried on)
        if t.filled() && self.portal_since.is_none() {
            self.portal_since = Some(t.taken.last().map_or(self.time, |e| e.t));
        }
        if t.filled() && !t.called {
            t.called = true;
            let comes = self.time + BOAT_COMES;
            s.boat = Some(Boat { air: false, comes, leaves: comes + BOAT_STAYS, told: 0 });
            s.note(format!("That is all of them. A boat comes to the dock, map square {}, in 6 hours.", self.dock_square()));
            if let Some(p) = self.nav.as_ref().and_then(|n| n.ruins.portal) {
                s.note(format!("The old portal, map square {}, has come to life.", square(p.x, p.y)));
            }
        }
    }

    /// The boat has gone without him: it tries again.
    pub(super) fn boat_again(&mut self, s: &mut Spy) {
        let comes = self.time + BOAT_COMES_AGAIN;
        s.boat = Some(Boat { air: false, comes, leaves: comes + BOAT_STAYS, told: 0 });
        s.note(format!("The boat has left. It comes back to the dock, map square {}, in 12 hours.", self.dock_square()));
    }

    /// The glowing egg within reach.
    pub(super) fn egg_at(&self, s: &Spy, x: f32, y: f32) -> Option<Glow> {
        s.tale()?.eggs.iter().find(|e| dist(e.x, e.y, x, y) < REACH && !self.wall_between(e.x, e.y, x, y)).copied()
    }

    pub(super) fn egg_taken(&mut self, s: &mut Spy, id: u32) {
        let now = self.time;
        let Some(t) = s.kit.bag.as_mut().and_then(|g| g.tale.as_mut()) else { return };
        let Some(k) = t.eggs.iter().position(|e| e.id == id) else { return };
        let e = t.eggs.remove(k);
        t.got += worth(e.sp);
        t.taken.push(Taken { sp: e.sp, t: now, x: e.x, y: e.y });
        let line = format!("A glowing {} egg{}: {} of {}.", SPECIES[e.sp].name, if worth(e.sp) > 1 { ", worth two" } else { "" }, t.got.min(t.contract), t.contract);
        s.cue("shard_pickup", 0.7);
        s.note(line);
    }

    /// A parent goes back to its glowing egg now and then, fed and watered.
    pub(in crate::sim) fn back_to_egg(&self, c: &mut Creature, frac: &mut f32) -> bool {
        let Some(t) = self.spy.as_ref().and_then(|s| s.tale()) else { return false };
        let Some(e) = t.eggs.iter().find(|e| e.mother == c.id) else { return false };
        if c.thirst < 35.0 || c.hunger < 35.0 || c.target_id.is_some() || ((self.time + e.id as f32 * 37.0) / TURNS).fract() > BACK {
            return false;
        }
        c.state = State::GuardingNest;
        if dist(c.x, c.y, e.x, e.y) > 60.0 {
            (c.tx, c.ty) = (e.x, e.y);
            *frac = 0.35;
        }
        true
    }
}

impl World {
    /// How long the portal has been at work, in seconds: since the Poacher took the last egg he needed (Jon, 31 Dec 2026).
    pub fn portal_on(&self) -> Option<f32> {
        self.portal_since.map(|t| self.time - t)
    }

    /// For pictures: the Poacher by a glowing egg with its mother near (`egg`), in a fix (`egg-play`), or with the boat on its way (`egg-boat`).
    pub fn stage_poacher(&mut self, what: &str) {
        let mut rng = Rng::new(self.terrain.seed as u64 ^ 11);
        for _ in 0..20000 {
            let (x, y) = (rng.range(800.0, WORLD_W - 800.0), rng.range(800.0, WORLD_H - 800.0));
            if matches!(self.terrain.biome_at(x, y), Biome::Plains) && (0..8).all(|k| { let a = k as f32 * 0.785; self.roomy(x + a.cos() * 160.0, y + a.sin() * 160.0, 20.0) }) {
                let Some(me) = self.spy.as_ref().map(|s| s.id) else { return };
                self.creatures.retain(|c| c.id == me || dist(c.x, c.y, x, y) > 700.0);
                self.rebuild_index();
                if let Some(&i) = self.index.get(&me) {
                    (self.creatures[i].x, self.creatures[i].y) = (x, y);
                }
                let sp = if what == "egg-play" { DEINO } else { UTAH };
                let mother = self.spawn(sp, x + 190.0, y - 70.0, 1.0, false, None);
                let c = self.creatures.last_mut().unwrap();
                c.age = c.def().growth_s() * 1.4;
                c.health = c.max_health();
                c.heading = 2.8;
                self.rebuild_index();
                let until = self.time + LIES;
                let Some(s) = self.spy.as_mut() else { return };
                (s.x, s.y, s.aim) = (x, y, -0.35);
                s.notes.clear();
                (s.kit.twigs, s.kit.stones, s.kit.herbs, s.kit.arrows, s.kit.raw, s.kit.rations) = (11, 5, 6, 12, 3, 4);
                let g = s.kit.bag.as_mut().unwrap();
                g.snares = 1;
                let t = g.tale.as_mut().unwrap();
                t.got = 3;
                t.eggs.push(Glow { id: 4_000_000, sp, x: x + if what == "egg" { 24.0 } else { 60.0 }, y: y - 14.0, mother, until });
                if what == "egg-play" {
                    g.laid.push(Snare { x: x + 95.0, y: y - 45.0, age: 9.0 });
                    g.bait.push(Bait { x: x + 130.0, y: y + 55.0, raw: true, eaten: 0.0 });
                    s.kit.flights.push(kit::Flight { from: (x, y), to: (x + 170.0, y + 20.0), t: 0.25, secs: 0.5, what: kit::Thrown::Meat(true) });
                } else if what == "egg-boat" {
                    (t.got, t.called) = (6, true);
                    s.boat = Some(Boat { air: false, comes: self.time + BOAT_COMES, leaves: self.time + BOAT_COMES + BOAT_STAYS, told: 0 });
                }
                return;
            }
        }
    }
}

impl Satchel {
    fn drop_snare(&mut self, x: f32, y: f32) {
        self.snares -= 1;
        if self.laid.len() >= MOST_LAID {
            self.laid.remove(0);
        }
        self.laid.push(Snare { x, y, age: 0.0 });
    }
}
