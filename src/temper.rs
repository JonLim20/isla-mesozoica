// Temperament (Jon, 22 Dec 2026): curiosity, sociability and nerve, 1-10 like the stats and inherited the
// same way, but separate from them: none is better high or low. Each bends choices an animal already
// makes, with something to gain and something to lose either way, and 5.5 is neutral. Which temperaments
// last on the island is left to the island: nothing here looks at what is common or rare.

use super::*;

pub const CUR: usize = 0;
pub const SOC: usize = 1;
pub const NRV: usize = 2;
pub const TEMPER_NAMES: [&str; 3] = ["Curiosity", "Sociability", "Nerve"];
pub type Temper = [f32; 3];

/// What a curious animal has gone to look at.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Lure {
    #[default]
    None,
    Carcass,
    Colony,
    Pond,
    Animal,
}

/// Seconds a curious outing may last, and the look it takes on arriving.
pub const CURIO_MAX: f32 = 40.0;
pub const CURIO_LOOK: f32 = 4.0;
/// How far off a thing may be to be worth going to look at.
pub const CURIO_R: f32 = 520.0;
/// What it finds is learned as well as this many ordinary visits would teach it (3% better feeding there each).
pub const FIND_VISITS: usize = 4;

/// A stream of its own for each animal's temperament, so that it doesn't disturb the island's.
fn own_rng(id: u32, x: f32, y: f32) -> Rng {
    let k = (id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((x.to_bits() as u64) << 32 | y.to_bits() as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    let mut r = Rng::new(k ^ (k >> 29));
    for _ in 0..4 {
        r.f();
    }
    r
}

/// The temperament of an animal with no parents on the island.
pub fn random_temper(id: u32, x: f32, y: f32) -> Temper {
    let mut r = own_rng(id, x, y);
    [0; 3].map(|_: i32| normal(&mut r, 5.5, 1.7).round().clamp(1.0, 10.0))
}

/// A hatchling's: each trait 65% inherited (mother 50%, father 25%, their average 25%) with a small
/// nudge, otherwise fresh - as for the stats.
pub fn inherit_temper(id: u32, x: f32, y: f32, m: &Temper, f: &Temper) -> Temper {
    let mut r = own_rng(id, x, y);
    let mut t = [0.0; 3];
    for k in 0..3 {
        t[k] = if m[k] > 0.0 && f[k] > 0.0 && r.f() < 0.65 {
            let p = r.f();
            let base = if p < 0.5 { m[k] } else if p < 0.75 { f[k] } else { (m[k] + f[k]) * 0.5 };
            base + normal(&mut r, 0.0, 0.7)
        } else {
            normal(&mut r, 5.5, 1.7)
        }
        .round()
        .clamp(1.0, 10.0);
    }
    t
}

impl Creature {
    /// How far a trait leans from neutral: -1 (1) through 0 (5.5) to +1 (10).
    pub fn lean(&self, k: usize) -> f32 {
        if self.temper[k] <= 0.0 { 0.0 } else { ((self.temper[k] - 5.5) / 4.5).clamp(-1.0, 1.0) }
    }
    /// "curious, a loner, nervous": only the traits that stand out.
    pub fn temper_words(&self) -> String {
        let words = [("incurious", "curious"), ("a loner", "sociable"), ("nervous", "steady")];
        let v: Vec<&str> = (0..3)
            .filter_map(|k| match self.temper[k] {
                t if t >= 7.0 => Some(words[k].1),
                t if t > 0.0 && t <= 4.0 => Some(words[k].0),
                _ => None,
            })
            .collect();
        if v.is_empty() { "even-tempered".into() } else { v.join(", ") }
    }
}

/// What temperament did for the animals that had it (soak report only): for plant- and egg-eaters (0) and
/// hunters (1), each trait, and low (1-4), middling (5-6) or high (7-10).
#[derive(Clone, Copy, Default)]
pub struct TemperTally {
    /// Grown animals counted once a day, and their hunger (0-100, 100 is full) added up.
    pub days: u32,
    pub fed: f64,
    pub killed: u32,
    pub other_deaths: u32,
    /// Clutches, counted for each parent.
    pub clutches: u32,
}
pub type TemperTable = [[[TemperTally; 3]; 3]; 2];

fn band(t: f32) -> usize {
    if t <= 4.0 { 0 } else if t < 7.0 { 1 } else { 2 }
}

pub fn tally(table: &mut TemperTable, c: &Creature, f: impl Fn(&mut TemperTally)) {
    for k in 0..3 {
        if c.temper[k] > 0.0 {
            f(&mut table[c.is_carn() as usize][k][band(c.temper[k])]);
        }
    }
}

impl World {
    /// Temperaments, to save after everything else, and putting them back. An animal or nest without one
    /// (from a save made before they existed) gets one of its own.
    pub fn tempers_out(&self) -> (Vec<(u32, Temper)>, Vec<(u32, Temper, Temper)>) {
        (self.creatures.iter().map(|c| (c.id, c.temper)).collect(), self.nests.iter().map(|n| (n.id, n.m_temper, n.f_temper)).collect())
    }
    pub fn tempers_in(&mut self, animals: Vec<(u32, Temper)>, nests: Vec<(u32, Temper, Temper)>) {
        let a: HashMap<u32, Temper> = animals.into_iter().collect();
        for c in self.creatures.iter_mut() {
            c.temper = a.get(&c.id).copied().filter(|t| t[0] > 0.0).unwrap_or_else(|| random_temper(c.id, c.home_x, c.home_y));
        }
        let n2: HashMap<u32, (Temper, Temper)> = nests.into_iter().map(|n| (n.0, (n.1, n.2))).collect();
        for n in self.nests.iter_mut() {
            if let Some(t) = n2.get(&n.id) {
                (n.m_temper, n.f_temper) = *t;
            }
        }
    }

    /// Now and then a curious animal (6+) that is fed, watered and at ease finds something nearby worth a
    /// look. Asked each time it would otherwise shift about: chance 4% per point of Curiosity over 5.
    pub(super) fn find_lure(&mut self, c: &mut Creature) {
        let t = c.temper[CUR];
        if t < 6.0 || c.curio_cd > 0.0 || c.hunger < 55.0 || c.thirst < 50.0 || c.fatigue > 70.0 || c.growth() < 0.35 || c.nest.is_some() || !self.rng.chance(0.04 * (t - 5.0)) {
            return;
        }
        if aquatic(c.sp) || c.injury_speed() < 0.7 || self.sight_of(c).and_then(|s| s.hunters.as_ref()).map_or(false, |h| !h.is_empty()) {
            return;
        }
        let mut best: Option<(f32, f32, Lure, f32)> = None;
        let (cx, cy, last) = (c.x, c.y, c.curio);
        // (not the thing it looked at last)
        let mut offer = |x: f32, y: f32, l: Lure| {
            let d = dist(cx, cy, x, y);
            if d > 120.0 && d < CURIO_R && dist(last.0, last.1, x, y) > 200.0 && best.map_or(true, |b| d < b.3) {
                best = Some((x, y, l, d));
            }
        };
        for k in &self.carcasses {
            offer(k.x, k.y, Lure::Carcass);
        }
        for p in self.pools.iter().filter(|p| p.wet()) {
            offer(p.x, p.y, Lure::Pond);
        }
        for k in self.colonies.iter().filter(|k| k.busy()) {
            offer(k.x, k.y, Lure::Colony);
        }
        let mut near = Vec::new();
        self.creature_grid.query(cx, cy, CURIO_R, &mut near);
        for &j in &near {
            let o = &self.creatures[j as usize];
            // (another kind, not one it has reason to fear, or that it would hunt)
            if o.alive && o.sp != c.sp && o.is_carn() == c.is_carn() && !self.fears(c, o) && o.might() < c.might() * 3.0 && dist(cx, cy, o.x, o.y) < CURIO_R * self.noticed(c, o) && self.view_of(c, o) > 0.0 {
                offer(o.x, o.y, Lure::Animal);
            }
        }
        if let Some((x, y, l, _)) = best.filter(|b| self.terrain.is_land(b.0, b.1)) {
            c.curio = (x, y);
            c.lure = l;
            c.curio_t = CURIO_MAX;
            c.curio_look = CURIO_LOOK;
            c.curio_cd = 60.0;
            self.probe.outings += 1;
        }
    }

    /// Going to look, and looking. When it has seen enough it remembers the best feeding within 300 of the
    /// place (a plant-eater: a meadow; a hunter: where the prey was), which is what curiosity earns it.
    pub(super) fn follow_lure(&mut self, c: &mut Creature, frac: &mut f32) -> bool {
        if c.lure == Lure::None {
            return false;
        }
        if c.curio_t <= 0.0 || c.hunger < 45.0 || c.thirst < 40.0 || c.flee_t > 0.0 {
            c.lure = Lure::None;
            return false;
        }
        c.state = State::Wandering;
        let (x, y) = c.curio;
        if dist(c.x, c.y, x, y) > 70.0 + c.radius() {
            c.tx = x;
            c.ty = y;
            *frac = 0.4;
            return true;
        }
        c.tx = c.x;
        c.ty = c.y;
        *frac = 0.0;
        if c.curio_look > 0.0 {
            return true;
        }
        c.lure = Lure::None;
        c.wander_t = 0.0;
        let mut out = Vec::new();
        if c.is_carn() {
            self.creature_grid.query(x, y, 300.0, &mut out);
            let prey = out.iter().map(|&j| self.creatures[j as usize]).find(|o| self.valid_prey(c, o, false)).map(|o| (o.x, o.y));
            if let Some((px, py)) = prey {
                for _ in 0..FIND_VISITS {
                    remember(c, px, py, 3);
                }
                self.probe.finds += 1;
            }
        } else {
            self.plant_grid.query(x, y, 300.0, &mut out);
            let worth = |p: &Plant| p.food * digest(c.sp, p.kind);
            let good = out.iter().map(|&i| &self.plants[i as usize]).filter(|p| p.kind < FISH && p.food > p.max * 0.5).max_by(|a, b| worth(a).partial_cmp(&worth(b)).unwrap()).map(|p| (p.x, p.y));
            if let Some((px, py)) = good {
                for _ in 0..FIND_VISITS {
                    remember(c, px, py, 0);
                }
                self.probe.finds += 1;
            }
        }
        false
    }

    pub(super) fn lure_name(l: Lure) -> &'static str {
        match l {
            Lure::Carcass => "a carcass",
            Lure::Colony => "small animals moving about",
            Lure::Pond => "a new pond",
            Lure::Animal => "an unfamiliar animal",
            Lure::None => "something",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperament_runs_in_families() {
        let (hi, lo) = ([9.0; 3], [2.0; 3]);
        let mean = |p: &Temper| (0..2000u32).map(|i| inherit_temper(i, i as f32, 7.0, p, p)[NRV]).sum::<f32>() / 2000.0;
        assert!(mean(&hi) > 7.2 && mean(&lo) < 3.8, "{} {}", mean(&hi), mean(&lo));
        let founders = (0..4000u32).map(|i| random_temper(i, i as f32 * 3.0, 11.0)[CUR]).sum::<f32>() / 4000.0;
        assert!((founders - 5.5).abs() < 0.15, "{}", founders);
    }

    #[test]
    fn a_middling_temper_bends_nothing() {
        let mut w = World::new(1);
        let mut c = w.new_creature(DRYO, 0.0, 0.0, 1.0, true, false);
        let bare = {
            c.temper = [0.0; 3];
            (c.personal_space(), odds_wanted(&c), desperate(&c))
        };
        c.temper = [5.5; 3];
        assert_eq!(bare, (c.personal_space(), odds_wanted(&c), desperate(&c)));
        assert_eq!(desperate(&c), DANGER_DESPERATE);
    }

    #[test]
    fn an_island_from_before_temperament_gets_some() {
        let mut w = World::new(2);
        let kept = w.tempers_out();
        for c in w.creatures.iter_mut() {
            c.temper = [0.0; 3];
        }
        w.tempers_in(Vec::new(), Vec::new());
        assert!(w.creatures.iter().all(|c| c.temper.iter().all(|t| (1.0..=10.0).contains(t))));
        w.tempers_in(kept.0.clone(), kept.1);
        assert!(w.creatures.iter().zip(&kept.0).all(|(c, k)| c.id == k.0 && c.temper == k.1));
    }
}
