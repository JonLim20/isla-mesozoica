// Small game (wave 1 of the ecosystem update): lizards, small mammals, frogs and large insects living in
// fixed colonies - plains burrows, jungle logs, leaf-litter mounds and pond reeds. Each colony holds a
// hidden head count that regrows (faster in the wet seasons). When a hunter or a large animal comes close,
// a few animals burst out and dash for cover: they exist only for those seconds (runners), so they are
// cheap to run. Catching one takes a well-timed pounce, so Agility and stealth matter. Colonies run down
// when they are hunted and go quiet; busy colonies spread into empty neighbouring sites.
//
// Small game feeds Troodon, Velociraptor and Oviraptor (and, in later waves, Struthiomimus and
// Pachycephalosaurus) when their main food is scarce. Nothing keeps a colony alive: one hunted to nothing
// stays empty until a busy neighbour spreads into it.

use crate::sim::*;
use crate::species::*;
use crate::terrain::*;
use serde::{Deserialize, Serialize};

/// Colony homes (rows of small_game_homes.png).
pub const H_BURROW: u8 = 0;
pub const H_LOG: u8 = 1;
pub const H_LITTER: u8 = 2;
pub const H_REEDS: u8 = 3;
pub const HOME_NAMES: [&str; 4] = ["plains burrow", "jungle log", "leaf-litter mound", "pond reeds"];

/// Small animals (rows of small_game_animals.png).
pub const A_LIZARD_GREEN: u8 = 0;
pub const A_LIZARD_SANDY: u8 = 1;
pub const A_MAMMAL_GREY: u8 = 2;
pub const A_MAMMAL_RUSSET: u8 = 3;
pub const A_FROG_GREEN: u8 = 4;
pub const A_FROG_BROWN: u8 = 5;
pub const A_BEETLE: u8 = 6;
pub const A_ROACH: u8 = 7;
pub const ANIMAL_NAMES: [&str; 8] = ["lizard", "lizard", "small mammal", "small mammal", "frog", "frog", "beetle", "roach"];

/// Hunger a catch fills, by animal.
pub fn sg_food(animal: u8) -> f32 {
    match animal {
        A_LIZARD_GREEN | A_LIZARD_SANDY => 7.0,
        A_MAMMAL_GREY | A_MAMMAL_RUSSET => 9.0,
        A_FROG_GREEN | A_FROG_BROWN => 5.0,
        A_BEETLE => 3.0,
        _ => 2.0,
    }
}

/// Running speed of a fleeing small animal (world units a second).
pub fn sg_speed(animal: u8) -> f32 {
    match animal {
        A_LIZARD_GREEN | A_LIZARD_SANDY => 115.0,
        A_MAMMAL_GREY | A_MAMMAL_RUSSET => 125.0,
        A_FROG_GREEN | A_FROG_BROWN => 80.0,
        A_BEETLE => 55.0,
        _ => 95.0,
    }
}

/// How long a burst-out animal freezes, alert, before it runs (the moment for a well-timed pounce).
pub const SG_ALERT: f32 = 0.4;
/// A colony that has just scattered stays hidden this long.
pub const SG_REST: f32 = 6.0;
/// Regrowth per day at the colony's best (logistic: fastest at half full), before the season.
pub const SG_REGROW: f32 = 0.35;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Colony {
    pub x: f32,
    pub y: f32,
    pub home: u8,
    pub animal: u8,
    /// Hidden head count (0 = an empty site, waiting for a busy neighbour to spread into it).
    pub count: f32,
    pub cap: f32,
    /// Seconds until the colony, scattered by an intruder, comes out again.
    pub rest_t: f32,
}

impl Colony {
    /// Busy (drawn with its residents' signs) or quiet (hunted out, or empty).
    pub fn busy(&self) -> bool {
        self.count >= (self.cap * 0.3).max(2.0)
    }
}

/// An animal that burst out of a colony, dashing for cover. Exists only for those few seconds.
#[derive(Clone, Copy)]
pub struct Runner {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub speed: f32,
    pub age: f32,
    pub life: f32,
    pub animal: u8,
    pub colony: u32,
    /// The species (+1) of the first hunter to go after it, 0 if none has (for the soak report).
    pub chased_by: u8,
}

impl World {
    /// Lay out the colony sites: about two-thirds start with residents.
    pub fn populate_colonies(&mut self) {
        let specs: [(u8, &[Biome], usize, f32); 3] = [
            (H_BURROW, &[Biome::Plains, Biome::Highlands], by_area(110), 14.0),
            (H_LOG, &[Biome::Jungle], by_area(70), 12.0),
            (H_LITTER, &[Biome::Jungle, Biome::Coast], by_area(80), 16.0),
        ];
        for (home, biomes, n, cap) in specs {
            for _ in 0..n {
                let mut placed = None;
                for _ in 0..20 {
                    let x = 500.0 + self.rng.f() * (WORLD_W - 1000.0);
                    let y = 420.0 + self.rng.f() * (WORLD_H - 840.0);
                    if !biomes.contains(&self.terrain.biome_at(x, y)) || self.terrain.water_at(x, y) != Water::None {
                        continue;
                    }
                    if self.colonies.iter().any(|c| dist(c.x, c.y, x, y) < 320.0) {
                        continue;
                    }
                    placed = Some((x, y));
                    break;
                }
                if let Some((x, y)) = placed {
                    self.add_colony(home, x, y, cap);
                }
            }
        }
        // reeds: on the banks of rivers, lakes and seasonal ponds
        let n = by_area(60);
        let wps = self.terrain.water_points.len();
        for _ in 0..n * 3 {
            if self.colonies.iter().filter(|c| c.home == H_REEDS).count() >= n || wps == 0 {
                break;
            }
            let wp = self.terrain.water_points[self.rng.below(wps)];
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(50.0, 130.0);
            let (x, y) = (wp.x + a.cos() * r, wp.y + a.sin() * r);
            if !self.terrain.is_land(x, y) || self.terrain.water_at(x, y) != Water::None || self.colonies.iter().any(|c| dist(c.x, c.y, x, y) < 320.0) {
                continue;
            }
            self.add_colony(H_REEDS, x, y, 12.0);
        }
    }

    fn add_colony(&mut self, home: u8, x: f32, y: f32, cap: f32) {
        let pick = |r: f32, opts: &[u8]| opts[((r * opts.len() as f32) as usize).min(opts.len() - 1)];
        let r = self.rng.f();
        let animal = match home {
            H_BURROW => pick(r, &[A_LIZARD_SANDY, A_LIZARD_SANDY, A_MAMMAL_GREY, A_MAMMAL_RUSSET]),
            H_LOG => pick(r, &[A_MAMMAL_RUSSET, A_LIZARD_GREEN, A_BEETLE]),
            H_LITTER => pick(r, &[A_ROACH, A_BEETLE, A_LIZARD_GREEN]),
            _ => pick(r, &[A_FROG_GREEN, A_FROG_BROWN]),
        };
        let cap = cap * self.rng.range(0.8, 1.2);
        let count = if self.rng.chance(0.65) { (cap * self.rng.range(0.4, 0.9)).round() } else { 0.0 };
        self.colonies.push(Colony { x, y, home, animal, count, cap, rest_t: 0.0 });
    }

    /// A den indoors, at a place already chosen (see indoors.rs).
    pub fn den_at(&mut self, x: f32, y: f32, rng: &mut crate::noise::Rng) {
        let animal = [A_MAMMAL_GREY, A_MAMMAL_RUSSET, A_ROACH, A_LIZARD_SANDY][rng.below(4)];
        let cap = rng.range(8.0, 12.0);
        let count = if rng.chance(0.65) { (cap * rng.range(0.4, 0.9)).round() } else { 0.0 };
        self.colonies.push(Colony { x, y, home: H_LITTER, animal, count, cap, rest_t: 0.0 });
    }

    /// Each step: colonies regrow and settle; intruders flush their residents; runners dash for cover.
    pub fn update_colonies(&mut self, dt: f32) {
        let season = match self.season() {
            Season::HighWet => 1.5,
            Season::EarlyRains => 1.3,
            Season::Bloom => 1.0,
            Season::DrySpell => 0.35,
        } * match self.weather {
            Weather::Monsoon => 1.2,
            Weather::Dry => 0.7,
            Weather::Mild => 1.0,
        };
        let k = SG_REGROW * season * dt / BEAT;
        for c in &mut self.colonies {
            if c.count >= 0.5 && c.count < c.cap {
                c.count = (c.count + k * c.count * (1.0 - c.count / c.cap)).min(c.cap);
            }
            if c.rest_t > 0.0 {
                c.rest_t -= dt;
            }
        }
        // runners dash for cover, and vanish into it
        let nav = self.nav.clone();
        for r in &mut self.runners {
            r.age += dt;
            if r.age > SG_ALERT {
                let (x, y) = (r.x + r.heading.cos() * r.speed * dt, r.y + r.heading.sin() * r.speed * dt);
                // (indoors it turns along the wall it comes to)
                if nav.as_ref().map_or(false, |n| n.wall_between(r.x, r.y, x + r.heading.cos() * 5.0, y + r.heading.sin() * 5.0)) {
                    r.heading += self.rng.range(1.2, 5.0);
                } else {
                    (r.x, r.y) = (x, y);
                }
            }
        }
        for r in self.runners.iter().filter(|r| r.age >= r.life && r.chased_by > 0) {
            self.probe.sg_escaped[r.chased_by as usize - 1] += 1;
        }
        self.runners.retain(|r| r.age < r.life);
        // intruders: a hunter, egg thief or large animal close to a colony with residents flushes a few
        let mut near = Vec::new();
        for ci in 0..self.colonies.len() {
            let col = self.colonies[ci];
            if col.count < 1.0 || col.rest_t > 0.0 {
                continue;
            }
            self.creature_grid.query(col.x, col.y, 140.0, &mut near);
            let mut by: Option<(f32, f32)> = None;
            for &j in &near {
                let o = &self.creatures[j as usize];
                if !o.alive || !(o.def().diet != Diet::Herb || o.radius() >= 12.0) {
                    continue;
                }
                // a big animal shakes the ground from further off; a small hunter creeping in low and
                // slow gets much closer before anything bolts (Agility: see sneak_conceal)
                let mut reach = 45.0 + o.radius() * 3.0;
                if o.speed_now < o.def().max_speed * 0.3 {
                    reach *= sneak_conceal(o).clamp(0.25, 1.0);
                }
                if dist(o.x, o.y, col.x, col.y) < reach && !self.wall_between(o.x, o.y, col.x, col.y) {
                    by = Some((o.x, o.y));
                    break;
                }
            }
            if let Some((ox, oy)) = by {
                self.flush_colony(ci, ox, oy);
            }
        }
    }

    /// A few residents burst out of colony `ci`, away from an intruder at (ox, oy).
    pub fn flush_colony(&mut self, ci: usize, ox: f32, oy: f32) {
        let col = self.colonies[ci];
        let most = ((col.count / 3.0) as usize).clamp(1, 3);
        let n = 1 + self.rng.below(most);
        let away = (col.y - oy).atan2(col.x - ox);
        for _ in 0..n {
            let heading = away + self.rng.range(-0.9, 0.9);
            let speed = sg_speed(col.animal) * self.rng.range(0.85, 1.15);
            self.runners.push(Runner {
                x: col.x + self.rng.range(-8.0, 8.0),
                y: col.y + self.rng.range(-8.0, 8.0),
                heading,
                speed,
                age: 0.0,
                life: SG_ALERT + self.rng.range(1.4, 2.8),
                animal: col.animal,
                colony: ci as u32,
                chased_by: 0,
            });
        }
        self.colonies[ci].rest_t = SG_REST;
        self.probe.sg_flushes += 1;
    }

    /// Once a day: busy colonies spread into empty sites of their kind nearby.
    pub fn spread_colonies(&mut self) {
        for ci in 0..self.colonies.len() {
            let c = self.colonies[ci];
            if c.count < c.cap * 0.6 || !self.rng.chance(0.35) {
                continue;
            }
            let target = self
                .colonies
                .iter()
                .enumerate()
                .filter(|(_, o)| o.home == c.home && o.count < 0.5 && dist(o.x, o.y, c.x, c.y) < 1600.0)
                .min_by(|a, b| dist(a.1.x, a.1.y, c.x, c.y).partial_cmp(&dist(b.1.x, b.1.y, c.x, c.y)).unwrap())
                .map(|(i, _)| i);
            if let Some(ti) = target {
                self.colonies[ti].count = 2.0;
                self.colonies[ti].animal = c.animal;
                self.colonies[ci].count -= 2.0;
                self.probe.sg_spread += 1;
            }
        }
    }

    /// (wave 3) Whether a small animal has just burst out within `r` of `c` (a moment to pounce).
    pub fn runner_near(&self, c: &Creature, r: f32) -> bool {
        self.runners.iter().any(|q| dist(c.x, c.y, q.x, q.y) < r)
    }

    /// A hungry small-game hunter works the colonies it can sense: it creeps up on one, and pounces on
    /// what bursts out. Returns false if there is nothing worth working nearby.
    pub fn small_game_hunt(&mut self, c: &mut Creature, _dt: f32, frac: &mut f32) -> bool {
        let vision = c.vision();
        // 1. something just burst out near it: pounce, or give chase
        let near_runner = self
            .runners
            .iter()
            .enumerate()
            .map(|(i, r)| (i, dist(c.x, c.y, r.x, r.y)))
            .filter(|&(i, d)| d < vision * 0.5 && !self.wall_between(c.x, c.y, self.runners[i].x, self.runners[i].y))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        if let Some((ri, d)) = near_runner {
            if self.runners[ri].chased_by == 0 {
                self.runners[ri].chased_by = c.sp as u8 + 1;
                self.probe.sg_chased[c.sp] += 1;
            }
            let r = self.runners[ri];
            c.state = State::HuntingSmallGame;
            c.heading = (r.y - c.y).atan2(r.x - c.x);
            let reach = c.radius() + 22.0 + 2.5 * c.stat(AGI);
            if d < reach && c.attack_cd <= 0.0 {
                // the pounce: Agility decides it, and one timed for the moment the animal freezes,
                // before it bolts, lands far more often
                c.attack_cd = 1.0;
                c.lunge_t = 0.3;
                self.probe.sg_pounces[c.sp] += 1;
                let timed = if r.age < SG_ALERT + 0.15 { 0.2 } else { 0.0 };
                let p = 0.1 + 0.05 * c.stat(AGI) + timed;
                if self.rng.chance(p) {
                    self.runners.swap_remove(ri);
                    let col = &mut self.colonies[r.colony as usize];
                    remember(c, col.x, col.y, VERMIN); // a good place for small game
                    col.count = (col.count - 1.0).max(0.0);
                    if col.count < 0.5 {
                        col.count = 0.0;
                    }
                    // (a lizard is worth the same to every small hunter, however little it needs)
                    let food = sg_food(r.animal) * c.calorie_mult().max(1.0);
                    c.hunger = (c.hunger + food).min(100.0);
                    c.thirst = (c.thirst + food * c.food_quench()).min(100.0);
                    self.stats.food_eaten += food;
                    self.probe.sg_catches[c.sp] += 1;
                } else if let Some(rr) = self.runners.get_mut(ri) {
                    // a miss: it jinks away
                    rr.heading += self.rng.range(-0.8, 0.8);
                    rr.age = rr.age.max(SG_ALERT);
                }
                c.tx = c.x;
                c.ty = c.y;
            } else {
                c.tx = r.x + r.heading.cos() * r.speed * 0.25;
                c.ty = r.y + r.heading.sin() * r.speed * 0.25;
                *frac = 1.0;
            }
            return true;
        }
        // 2. a colony worth working (two or more residents) that it can see, hear or smell
        let sense = vision * 1.6;
        let already = c.state == State::HuntingSmallGame;
        // (where it has caught small game before, it hunts more gladly)
        let spots = c.spots;
        let fond = |x: f32, y: f32| spots.iter().filter(|m| m.uses > 0 && m.kind == VERMIN && dist(m.x, m.y, x, y) < 120.0).map(|m| 40.0 * m.uses.min(8) as f32).fold(0.0, f32::max);
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, col) in self.colonies.iter().enumerate() {
            if col.count < 2.0 {
                continue;
            }
            let d = dist(c.x, c.y, col.x, col.y);
            if d > sense || !self.can_get_to(c, col.x, col.y) {
                continue;
            }
            let s = col.count * 25.0 - d * 0.06 + if c.state == State::HuntingSmallGame && dist(col.x, col.y, c.tx, c.ty) < 140.0 { 60.0 } else { 0.0 } + fond(col.x, col.y);
            if best.map_or(true, |b| s > b.2) {
                best = Some((i, d, s));
            }
        }
        if self.back_to_vermin(c, best.map_or(f32::MIN, |b| b.2), sense, frac) {
            return true;
        }
        let Some((ci, d, _)) = best else { return false };
        let col = self.colonies[ci];
        self.probe.vermin_trips += u32::from(!already && fond(col.x, col.y) > 0.0);
        c.state = State::HuntingSmallGame;
        if col.rest_t > 0.0 && d < 160.0 {
            // they've gone to ground: wait, still, for them to come out again
            c.tx = c.x;
            c.ty = c.y;
            c.heading = (col.y - c.y).atan2(col.x - c.x);
            *frac = 0.0;
        } else {
            c.tx = col.x;
            c.ty = col.y;
            // the last stretch at a creep, low and slow
            *frac = if d > 260.0 { 0.5 } else { 0.22 };
        }
        true
    }

    /// The place where it has caught the most small game, too far off to see: it goes back there if nothing it can see
    /// (worth `seen` to it) promises better. It can't know how many are at home, and expects a fair number. If there is
    /// nothing there any more, the memory fades. (A herd or pack member goes only a short way from the others.)
    fn back_to_vermin(&mut self, c: &mut Creature, seen: f32, sense: f32, frac: &mut f32) -> bool {
        let Some(s) = best_spot(c, VERMIN).filter(|s| self.can_get_to(c, s.x, s.y)) else { return false };
        let d = dist(c.x, c.y, s.x, s.y);
        if d < 150.0 && !self.colonies.iter().any(|k| k.count >= 2.0 && dist(k.x, k.y, s.x, s.y) < 120.0) {
            if let Some(m) = c.spots.iter_mut().find(|m| m.kind == VERMIN && m.x == s.x && m.y == s.y) {
                m.uses /= 2;
            }
        }
        let going = c.state == State::HuntingSmallGame && (c.tx, c.ty) == (s.x, s.y);
        let hope = 200.0 - d * 0.06 + 40.0 * s.uses.min(8) as f32 + if going { 60.0 } else { 0.0 };
        if d < sense || d > if c.group.is_some() { 700.0 } else { 2000.0 } || hope <= seen {
            return false;
        }
        self.probe.vermin_trips += u32::from(!going);
        c.state = State::HuntingSmallGame;
        (c.tx, c.ty) = (s.x, s.y);
        *frac = 0.5;
        true
    }
}
