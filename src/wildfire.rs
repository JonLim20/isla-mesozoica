// Wildfires (Jon, 27 Dec 2026): fire that spreads over the island cell by cell, what it does to plants, animals and buildings, and how
// animals get away from it. How big a fire grows is never rolled for: it follows from how dry the ground is, the wind, the slope, what
// grows there and how far it is grazed down, and what lies in the way (rivers, roads, bare and burnt ground).
//
// The numbers at the top are starting values, there to be changed. Fire has dice of its own, so an island where nothing burns runs exactly
// as it would without this file. ISLA_FIRES=off leaves it out, with the storms;
// ISLA_STORMS=<share> sets how many rains are storms, and ISLA_LIGHTNING=<n> how many strikes there are in the hour before and after one.

use super::*;
use crate::ruins::Kind;

/// Seconds between one look at the flames and the next.
const TICK: f32 = 0.25;
/// (Jon, 27 Dec 2026) Each rain has a chance to be a storm. In the hour before a storm and the hour after it lightning may strike dry
/// ground and set it alight; in the storm itself everything is too wet. The share of rains that are storms, and about how many strikes
/// the island gets in the hour before, in the hour after, and in each hour of the rain. (Jon, 28 Dec 2026: a fire from lightning about once
/// in 5 hours of play, which is 10 days; `--fire-test storms` measures it.)
pub const STORMS: f32 = 0.15;
pub const STRIKES: f32 = 0.53;
const STRIKES_IN_RAIN: f32 = 4.0;
/// How wet the ground becomes in rain, mild and dry weather (0 bone dry, 1 soaked), and how many seconds it takes to get most of the way.
const WETS: [(f32, f32); 3] = [(1.0, 60.0), (0.35, 200.0), (0.0, 130.0)];
/// What the night's damp adds.
const DEW: f32 = 0.08;
/// How long burnt ground stays bare of anything to burn, and how long until no trace is left.
const BARE_SECS: f32 = 0.6 * DAY_SECONDS;
pub const SCAR_SECS: f32 = 2.0 * DAY_SECONDS;
/// New growth on the ash comes this much faster.
const FLUSH: f32 = 1.6;
/// The share of its health an animal of radius 10 loses a second standing in flames. Bigger ones lose less.
const SEARS: f32 = 0.17;
/// A burn as bad as can be takes this long to heal, costs this share of its speed, and makes it this much thirstier.
pub const BURN_HEALS: f32 = 1.5 * DAY_SECONDS;
pub const BURN_SLOWS: f32 = 0.45;
pub const BURN_PARCHES: f32 = 1.0;
/// A burn worse than this wastes the animal, and until it is better than that no health comes back.
pub const BURN_FESTERS: f32 = 0.35;
const BURN_WASTES: f32 = 0.0035;
/// How near flames may come before an animal leaves, how much further off it smells them from downwind, how much further it runs than it
/// need have, and how fast flames close by make it panic. (Jon, 27 Dec 2026: "a bit more afraid"; they were 130, 330, 1.25 and 0.)
const KEEPS_OFF: f32 = 200.0;
const SMELLS: f32 = 420.0;
const RUNS_ON: f32 = 1.5;
/// Seconds between the calls of one that runs from a fire.
const CALLS: (f32, f32) = (1.2, 2.8);
pub const FIRE_DREAD: f32 = 0.8;
/// A wooden building burns so long.
const HOUSE_SECS: f32 = 150.0;
/// What the inside of a burning building costs a second, as a share of health.
const HOUSE_COSTS: f32 = 0.09;
/// Seconds he must hold the button at a campfire to set the brush alight, and how near something must grow.
pub const TORCH_SECS: f32 = 2.0;
pub const TORCH_REACH: f32 = 130.0;

/// What a cell has to burn: how fast fire runs through it in still, dry air (units a second), for how long it burns, and how wet the
/// ground must be before it won't, and what share of the ground carries fire when it is bone dry (greener patches never do).
#[derive(Clone, Copy)]
struct Fuel {
    pace: f32,
    lasts: f32,
    damp: f32,
    share: f32,
}

fn fuel_of(b: Biome) -> Option<Fuel> {
    Some(match b {
        // (grass: quick and soon over)
        Biome::Plains => Fuel { pace: 17.0, lasts: 9.0, damp: 0.62, share: 0.73 },
        // (jungle: slow and long, and only after a real drought)
        Biome::Jungle => Fuel { pace: 5.0, lasts: 40.0, damp: 0.36, share: 0.55 },
        Biome::Highlands => Fuel { pace: 9.0, lasts: 17.0, damp: 0.5, share: 0.64 },
        Biome::Coast => Fuel { pace: 7.0, lasts: 7.0, damp: 0.45, share: 0.45 },
        Biome::River | Biome::Ocean => return None,
    })
}

/// A storm: an hour of dry thunder first, then the rain, then an hour of its last lightning. (Seconds left.)
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Storm {
    #[default]
    None,
    Gathers(f32),
    Rains,
    Passes(f32),
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Blaze {
    pub cell: u32,
    pub left: f32,
    pub lasts: f32,
}

/// What a fire did, for the log and the tests.
#[derive(Clone, Default, Debug)]
pub struct Tally {
    pub since: f32,
    pub until: f32,
    pub cells: u32,
    pub deaths: [u16; NSP],
    pub burnt: u32,
    pub houses: u32,
    pub nests: u32,
    pub jumps: u32,
}

/// What a saved island keeps of its fires: what burns, what is burnt and when, how wet it is, the storm, and who is burnt or charred.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Kept {
    wet: f32,
    storm: Storm,
    burning: Vec<Blaze>,
    scars: Vec<(u32, f32)>,
    houses: Vec<(usize, f32)>,
    gutted: Vec<usize>,
    counts: (u32, (u32, u32), (u32, u32, u32)),
    burns: Vec<(u32, f32)>,
    charred: Vec<u32>,
}

#[derive(Clone)]
pub struct Wildfire {
    pub off: bool,
    pub wet: f32,
    pub burning: Vec<Blaze>,
    /// For each cell: 0 not burning, 1 burning (empty until the first fire).
    alight: Vec<u8>,
    /// For each cell: when it last burnt (far in the past: never).
    scar: Vec<f32>,
    scars: bool,
    /// For each cell: how green a patch it lies in, 0 to 1, evenly spread. Fire takes the driest patches first.
    green: Vec<f32>,
    /// Wooden buildings on fire, with the seconds left, and those burnt out.
    pub houses: Vec<(usize, f32)>,
    pub gutted: Vec<usize>,
    /// Round all the flames: x0, y0, x1, y1.
    bounds: (f32, f32, f32, f32),
    rng: Rng,
    t: f32,
    /// The last flash of lightning: where, and when.
    pub flash: Option<(f32, f32, f32)>,
    /// Where and when each fire that burns, or burnt along with it, was lit: hunter killers see that from anywhere. (Not saved.)
    pub lit: Vec<(f32, f32, f32)>,
    /// When lightning last lit a fire where nothing burnt yet. (Not saved.)
    struck: Option<f32>,
    pub storm: Storm,
    /// The share of rains that are storms, and the strikes in the hour before and after one.
    pub stormy: f32,
    pub strikes_an_hour: f32,
    /// Storms so far.
    pub storms: u32,
    /// Lightning strikes before and after storms so far, those that lit something, fires so far, and all that they burnt and killed.
    pub strikes: (u32, u32),
    pub fires: (u32, u32, u32),
    pub now: Tally,
    pub last: Option<Tally>,
}

impl Tally {
    pub fn hectares(&self) -> f32 {
        self.cells as f32 * (CELL_SIZE / 30.0).powi(2) / 10_000.0
    }
    pub fn dead(&self) -> u32 {
        self.deaths.iter().map(|&d| d as u32).sum()
    }
    /// "3.2 hectares burnt, 2 animals dead".
    pub fn words(&self) -> String {
        let (h, dead) = (self.hectares(), self.dead());
        let burnt = if h < 0.1 { "less than 0.1 hectares".into() } else { format!("{h:.1} hectares") };
        format!("{burnt} burnt, {}", match dead { 0 => "no animals dead".into(), 1 => "1 animal dead".into(), n => format!("{n} animals dead") })
    }
}

impl Wildfire {
    pub fn new(seed: u32) -> Wildfire {
        let set = |k: &str| std::env::var(k).ok();
        Wildfire {
            off: matches!(set("ISLA_FIRES").as_deref(), Some("off" | "0" | "no")),
            wet: 0.42,
            burning: Vec::new(),
            alight: Vec::new(),
            scar: Vec::new(),
            scars: false,
            green: Vec::new(),
            houses: Vec::new(),
            gutted: Vec::new(),
            bounds: (0.0, 0.0, 0.0, 0.0),
            rng: Rng::new(seed as u64 * 77 + 13),
            t: 0.0,
            flash: None,
            lit: Vec::new(),
            struck: None,
            storm: Storm::None,
            stormy: set("ISLA_STORMS").and_then(|v| v.parse().ok()).unwrap_or(STORMS),
            strikes_an_hour: set("ISLA_LIGHTNING").and_then(|v| v.parse().ok()).unwrap_or(STRIKES),
            storms: 0,
            strikes: (0, 0),
            fires: (0, 0, 0),
            now: Tally::default(),
            last: None,
        }
    }
    fn at(x: f32, y: f32) -> Option<usize> {
        let (i, j) = ((x / CELL_SIZE).floor(), (y / CELL_SIZE).floor());
        (i >= 0.0 && j >= 0.0 && i < GRID_W as f32 && j < GRID_H as f32).then(|| j as usize * GRID_W + i as usize)
    }
    pub fn mid(cell: u32) -> (f32, f32) {
        ((cell as usize % GRID_W) as f32 * CELL_SIZE + 25.0, (cell as usize / GRID_W) as f32 * CELL_SIZE + 25.0)
    }
    pub fn any_scars(&self) -> bool {
        self.scars
    }
    pub fn quiet(&self) -> bool {
        self.burning.is_empty() && self.houses.is_empty()
    }
    pub fn flames_at(&self, x: f32, y: f32) -> bool {
        !self.burning.is_empty() && Self::at(x, y).map_or(false, |c| self.alight[c] == 1)
    }
    /// How burnt the ground looks here: 1 black, 0 no trace.
    pub fn scar_at(&self, x: f32, y: f32, now: f32) -> f32 {
        if !self.scars { 0.0 } else { Self::at(x, y).map_or(0.0, |c| (1.0 - (now - self.scar[c]) / SCAR_SECS).clamp(0.0, 1.0)) }
    }
    /// How much faster plants come up here for the ash.
    pub fn flush_at(&self, x: f32, y: f32, now: f32) -> f32 {
        let s = self.scar_at(x, y, now);
        if s > 0.05 { FLUSH } else { 1.0 }
    }
    /// The nearest flames within `r`: where, and how far.
    pub fn nearest(&self, x: f32, y: f32, r: f32) -> Option<(f32, f32, f32)> {
        let b = self.bounds;
        if self.burning.is_empty() || x < b.0 - r || y < b.1 - r || x > b.2 + r || y > b.3 + r {
            return None;
        }
        let k = (r / CELL_SIZE).ceil() as i32;
        let (cx, cy) = ((x / CELL_SIZE) as i32, (y / CELL_SIZE) as i32);
        let mut best: Option<(f32, f32, f32)> = None;
        for j in (cy - k).max(0)..=(cy + k).min(GRID_H as i32 - 1) {
            for i in (cx - k).max(0)..=(cx + k).min(GRID_W as i32 - 1) {
                if self.alight[j as usize * GRID_W + i as usize] == 1 {
                    let (fx, fy) = (i as f32 * CELL_SIZE + 25.0, j as f32 * CELL_SIZE + 25.0);
                    let d = dist(x, y, fx, fy);
                    if d < r && best.map_or(true, |b| d < b.2) {
                        best = Some((fx, fy, d));
                    }
                }
            }
        }
        best
    }
}

impl World {
    /// The fires, to be saved.
    pub fn fires_out(&self) -> Kept {
        let w = &self.wild;
        let fresh = |t: f32| self.time - t < SCAR_SECS;
        Kept {
            wet: w.wet,
            storm: w.storm,
            burning: w.burning.clone(),
            scars: w.scar.iter().enumerate().filter(|s| fresh(*s.1)).map(|(c, t)| (c as u32, *t)).collect(),
            houses: w.houses.clone(),
            gutted: w.gutted.clone(),
            counts: (w.storms, w.strikes, w.fires),
            burns: self.creatures.iter().filter(|c| c.burn > 0.0).map(|c| (c.id, c.burn)).collect(),
            charred: self.carcasses.iter().enumerate().filter(|k| k.1.charred).map(|k| k.0 as u32).collect(),
        }
    }

    /// And back from a save.
    pub fn fires_in(&mut self, k: Kept) {
        let n = GRID_W * GRID_H;
        let mut w = Wildfire::new(self.terrain.seed);
        // (other dice than when the island was new, or every load would bring the same storms)
        w.rng = Rng::new(self.terrain.seed as u64 * 77 + 13 + (self.time * 20.0) as u64);
        (w.wet, w.storm, w.gutted, w.houses) = (k.wet.clamp(0.0, 1.0), k.storm, k.gutted, k.houses);
        (w.storms, w.strikes, w.fires) = k.counts;
        if !k.scars.is_empty() {
            (w.scars, w.scar) = (true, vec![-1e9; n]);
            for (c, t) in k.scars.into_iter().filter(|s| (s.0 as usize) < n) {
                w.scar[c as usize] = t;
            }
        }
        if !k.burning.is_empty() {
            w.alight = vec![0; n];
            w.burning = k.burning.into_iter().filter(|q| (q.cell as usize) < n).collect();
            for q in &w.burning {
                w.alight[q.cell as usize] = 1;
            }
            w.now.since = self.time;
        }
        self.wild = w;
        for (id, b) in k.burns {
            if let Some(&i) = self.index.get(&id) {
                self.creatures[i].burn = b.clamp(0.0, 1.0);
            }
        }
        for i in k.charred {
            if let Some(q) = self.carcasses.get_mut(i as usize) {
                q.charred = true;
            }
        }
        self.lay_patches();
        self.measure_fire();
    }

    /// How hard it blows, 0 to 1: gusts and lulls over minutes.
    pub fn gust(&self) -> f32 {
        let (t, a) = (self.time, self.wind_base);
        (0.42 + 0.33 * (t / 410.0 + a * 3.0).sin() + 0.25 * (t / 137.0 + a * 7.0).sin()).clamp(0.0, 1.0)
    }

    /// How readily fire runs in a cell with the ground this wet, 0 (it won't) to 1.
    fn dryness(&self, cell: usize, f: &Fuel, wet: f32) -> f32 {
        let share = f.share * (1.0 - wet / f.damp).max(0.0).powf(0.6);
        let g = self.wild.green[cell];
        if g >= share { 0.0 } else { (0.35 + 0.65 * ((share - g) / 0.35).min(1.0)) * (1.0 - wet / f.damp).powf(0.7) }
    }

    /// Lays out the greener and the drier patches, the first time they are wanted. They stay where they are.
    fn lay_patches(&mut self) {
        if !self.wild.green.is_empty() {
            return;
        }
        let seed = self.terrain.seed;
        let dot = |i: i32, j: i32, k: u32| {
            let h = (i as u32).wrapping_mul(374_761_393) ^ (j as u32).wrapping_mul(668_265_263) ^ (seed ^ k).wrapping_mul(2_654_435_761);
            let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
            ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
        };
        let field = |x: f32, y: f32, k: u32| {
            let (i, j) = (x.floor(), y.floor());
            let s = |u: f32| u * u * (3.0 - 2.0 * u);
            let (u, v, i, j) = (s(x - i), s(y - j), i as i32, j as i32);
            let row = |j: i32| dot(i, j, k) * (1.0 - u) + dot(i + 1, j, k) * u;
            row(j) * (1.0 - v) + row(j + 1) * v
        };
        let raw: Vec<f32> = (0..GRID_W * GRID_H).map(|c| {
            let (x, y) = ((c % GRID_W) as f32, (c / GRID_W) as f32);
            field(x / 16.0, y / 16.0, 1) + 0.6 * field(x / 6.0, y / 6.0, 2) + 0.3 * field(x / 2.2, y / 2.2, 3)
        }).collect();
        let mut order: Vec<u32> = (0..raw.len() as u32).collect();
        order.sort_unstable_by(|a, b| raw[*a as usize].total_cmp(&raw[*b as usize]));
        self.wild.green = vec![0.0; raw.len()];
        for (k, c) in order.iter().enumerate() {
            self.wild.green[*c as usize] = k as f32 / raw.len() as f32;
        }
    }

    /// What there is to burn in a cell now: nothing on water, roads, floors and bare or lately burnt ground, and less where it is grazed.
    fn fuel(&self, cell: usize) -> Option<Fuel> {
        let (x, y) = Wildfire::mid(cell as u32);
        let mut f = fuel_of(self.terrain.biome[cell])?;
        match self.terrain.water[cell] {
            Water::None => {}
            Water::Seasonal if !self.ponds_active() => {}
            _ => return None,
        }
        let w = &self.wild;
        if w.scars && self.time - w.scar[cell] < BARE_SECS {
            return None;
        }
        if self.pools.iter().any(|p| p.contains(x, y)) || self.nav.as_ref().map_or(false, |n| n.ruins.built_on(x, y, 0.0)) {
            return None;
        }
        // (how much of what grows round about is still standing)
        let (mut food, mut most) = (0.0, 0.0);
        self.plant_grid.any(x, y, 140.0, |i| {
            let p = &self.plants[i];
            if p.kind < FISH && dist(x, y, p.x, p.y) < 140.0 {
                food += p.food;
                most += p.max;
            }
            false
        });
        let left = if most > 0.0 { food / most } else { 0.55 };
        let k = 0.25 + 0.75 * left;
        f.pace *= k;
        f.lasts *= 0.5 + 0.5 * k;
        Some(f)
    }

    /// Sets a cell alight, if it will burn.
    fn kindle(&mut self, cell: usize, f: Fuel) {
        let n = GRID_W * GRID_H;
        if self.wild.alight.is_empty() {
            self.wild.alight = vec![0; n];
        }
        if !self.wild.scars {
            self.wild.scar = vec![-1e9; n];
            self.wild.scars = true;
        }
        if self.wild.quiet() {
            self.wild.now = Tally { since: self.time, ..Default::default() };
        }
        let lasts = f.lasts * self.wild.rng.range(0.7, 1.3);
        self.wild.alight[cell] = 1;
        self.wild.scar[cell] = self.time;
        self.wild.burning.push(Blaze { cell: cell as u32, left: lasts, lasts });
        self.wild.now.cells += 1;
        // what grew, lay and lived here
        let (x, y) = Wildfire::mid(cell as u32);
        let half = CELL_SIZE * 0.5;
        let here = |px: f32, py: f32| (px - x).abs() <= half && (py - y).abs() <= half;
        let mut near = Vec::new();
        self.plant_grid.query(x, y, half, &mut near);
        for &i in &near {
            let p = &mut self.plants[i as usize];
            if p.kind < FISH && here(p.x, p.y) {
                p.food = 0.0;
                p.vigor = (p.vigor * 0.8).max(0.3);
            }
        }
        near.clear();
        self.tree_grid.query(x, y, half, &mut near);
        for &i in &near {
            let t = &mut self.trees[i as usize];
            if here(t.x, t.y) {
                t.foliage = 0.0;
            }
        }
        for k in self.carcasses.iter_mut().filter(|k| here(k.x, k.y)) {
            k.meat *= 0.8;
        }
        for k in self.colonies.iter_mut().filter(|k| k.home != crate::smallgame::H_BURROW && here(k.x, k.y)) {
            k.count *= 0.2;
        }
        let nests = self.nests.len();
        self.nests.retain(|k| !here(k.x, k.y));
        self.wild.now.nests += (nests - self.nests.len()) as u32;
        // a wooden building beside it may catch
        if let Some(nav) = self.nav.clone() {
            for (b, h) in nav.ruins.buildings.iter().enumerate().filter(|(_, h)| (h.x - x).abs() < 500.0 && (h.y - y).abs() < 500.0 && wooden(h.kind) && h.covers(x, y, 40.0)) {
                if self.wild.rng.chance(0.3) {
                    self.light_house(b);
                }
            }
        }
    }

    fn light_house(&mut self, b: usize) {
        if !self.wild.houses.iter().any(|h| h.0 == b) && !self.wild.gutted.contains(&b) {
            self.wild.houses.push((b, HOUSE_SECS));
            self.wild.now.houses += 1;
        }
    }

    /// Starts a fire at the nearest place within `r` that will burn, and says whether it could.
    pub fn start_fire(&mut self, x: f32, y: f32, r: f32) -> bool {
        if self.wild.off {
            return false;
        }
        self.lay_patches();
        let k = (r / CELL_SIZE).ceil() as i32;
        let mut best: Option<(f32, usize, Fuel)> = None;
        for j in -k..=k {
            for i in -k..=k {
                let Some(c) = Wildfire::at(x + i as f32 * CELL_SIZE, y + j as f32 * CELL_SIZE) else { continue };
                let (cx, cy) = Wildfire::mid(c as u32);
                let d = dist(x, y, cx, cy);
                if d <= r.max(36.0) && best.map_or(true, |b| d < b.0) && !(self.wild.alight.get(c) == Some(&1)) {
                    if let Some(f) = self.fuel(c).filter(|f| self.dryness(c, f, self.wild.wet) > 0.0) {
                        best = Some((d, c, f));
                    }
                }
            }
        }
        let Some((_, c, f)) = best else { return false };
        let first = self.wild.quiet();
        if first {
            self.wild.lit.clear();
        }
        let (lx, ly) = Wildfire::mid(c as u32);
        self.wild.lit.push((lx, ly, self.time));
        self.kindle(c, f);
        self.measure_fire();
        if first {
            self.push_log("Fire! The brush is burning".to_string(), (240, 150, 70));
        }
        true
    }

    /// What the person watching is told while a fire burns (Jon, 2 Jan 2027): where it is, whether lightning lit it, and what it
    /// has done so far. None while nothing burns.
    pub fn fire_news(&self) -> Option<String> {
        let w = &self.wild;
        if w.quiet() {
            return None;
        }
        let lit = w.lit.first().copied();
        let (x, y) = lit.map(|l| (l.0, l.1)).or_else(|| w.burning.first().map(|q| Wildfire::mid(q.cell))).or_else(|| self.fire_front(true))?;
        let bolt = lit.map_or(false, |l| w.struck == Some(l.2));
        Some(format!("{} {}. So far {}.", if bolt { "Lightning has set the brush alight" } else { "The brush is burning" }, self.whereabouts(x, y), w.now.words()))
    }

    /// Which part of the island a place is in: "in the north-west of the island".
    fn whereabouts(&self, x: f32, y: f32) -> String {
        let (dx, dy) = ((x - WORLD_W * 0.5) / WORLD_W, (y - WORLD_H * 0.5) / WORLD_H);
        if dx.hypot(dy) < 0.12 {
            return "in the middle of the island".into();
        }
        let k = (dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as usize % 8;
        format!("in the {} of the island", BEACH_NAMES[k])
    }

    fn measure_fire(&mut self) {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for q in &self.wild.burning {
            let (x, y) = Wildfire::mid(q.cell);
            b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
        self.wild.bounds = b;
    }

    /// Whether the rain now due is a storm. If so it holds off for an hour while the storm gathers.
    pub(super) fn storm_gathers(&mut self) -> bool {
        let w = &mut self.wild;
        if w.off || !w.rng.chance(w.stormy) {
            return false;
        }
        w.storm = Storm::Gathers(sleep::HOUR);
        w.storms += 1;
        self.push_log("A storm is gathering".to_string(), (170, 180, 210));
        true
    }

    /// The storm comes on and passes, and its lightning strikes.
    fn storm_step(&mut self, dt: f32) {
        let rain = self.weather == Weather::Monsoon;
        let next = match self.wild.storm {
            Storm::None => return,
            // (the rain comes with the next change of the weather, which is when the hour is up)
            Storm::Gathers(_) if rain => Storm::Rains,
            // (and if the weather was changed some other way, the storm never came)
            Storm::Gathers(t) if t < -1.0 => Storm::None,
            Storm::Gathers(t) => Storm::Gathers(t - dt),
            Storm::Rains if rain => Storm::Rains,
            Storm::Rains => Storm::Passes(sleep::HOUR),
            Storm::Passes(t) if rain || t <= 0.0 => Storm::None,
            Storm::Passes(t) => Storm::Passes(t - dt),
        };
        self.wild.storm = next;
        let an_hour = match next {
            Storm::None => return,
            Storm::Rains => STRIKES_IN_RAIN,
            _ => self.wild.strikes_an_hour,
        };
        if !self.wild.rng.chance(dt / sleep::HOUR * an_hour) {
            return;
        }
        for _ in 0..40 {
            let (x, y) = (self.wild.rng.f() * WORLD_W, self.wild.rng.f() * WORLD_H);
            if self.terrain.is_land(x, y) {
                self.wild.flash = Some((x, y, self.time));
                if next != Storm::Rains {
                    let caught = self.start_fire(x, y, 40.0);
                    if caught && self.wild.lit.len() == 1 {
                        self.wild.struck = Some(self.time);
                    }
                    self.wild.strikes.0 += 1;
                    self.wild.strikes.1 += caught as u32;
                    self.push_log(if caught { "Lightning has set the brush alight" } else { "Lightning strikes, and nothing catches" }.to_string(), (240, 220, 140));
                }
                break;
            }
        }
    }

    pub(super) fn wildfire_step(&mut self, dt: f32) {
        if self.wild.off {
            return;
        }
        let (to, secs) = WETS[match self.weather { Weather::Monsoon => 0, Weather::Mild => 1, Weather::Dry => 2 }];
        self.wild.wet += (to - self.wild.wet) * (dt / secs).min(1.0);
        self.storm_step(dt);
        if self.wild.quiet() {
            return;
        }
        self.wild.t += dt;
        while self.wild.t >= TICK {
            self.wild.t -= TICK;
            self.burn_on();
            self.sear();
        }
        if self.wild.quiet() {
            let t = Tally { until: self.time, ..self.wild.now.clone() };
            let dead = t.dead();
            self.push_log(format!("The fire is out: {}", t.words()), (200, 180, 160));
            if self.probe_on {
                println!("WILDFIRE {} for {:.0} s: {} cells, {} dead, {} burnt, {} houses", self.season().name(), self.time - t.since, t.cells, dead, t.burnt, t.houses);
            }
            let f = &mut self.wild.fires;
            *f = (f.0 + 1, f.1 + t.cells, f.2 + dead);
            self.wild.last = Some(t);
        }
    }

    /// The flames run on, and burn out.
    fn burn_on(&mut self) {
        let wet = self.wild.wet + DEW * self.night();
        let rain = self.weather == Weather::Monsoon;
        let (wx, wy) = self.wind_dir();
        let gust = self.gust();
        let mut burning = std::mem::take(&mut self.wild.burning);
        let mut caught: Vec<usize> = Vec::new();
        for q in &burning {
            let (cx, cy) = (q.cell as i32 % GRID_W as i32, q.cell as i32 / GRID_W as i32);
            let (x, y) = Wildfire::mid(q.cell);
            let h0 = self.terrain.height_at(x, y);
            for (i, j) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (nx, ny) = (cx + i, cy + j);
                if nx < 0 || ny < 0 || nx >= GRID_W as i32 || ny >= GRID_H as i32 {
                    continue;
                }
                let n = ny as usize * GRID_W + nx as usize;
                if self.wild.alight[n] == 1 {
                    continue;
                }
                let Some(top) = fuel_of(self.terrain.biome[n]) else { continue };
                let dry = self.dryness(n, &top, wet);
                if dry <= 0.0 {
                    continue;
                }
                let far = if i != 0 && j != 0 { 70.7 } else { 50.0 };
                let along = (i as f32 * wx + j as f32 * wy) * 50.0 / far;
                // (downwind it is driven on, upwind it creeps back; uphill it climbs, downhill it lags)
                let blown = ((along * 1.5 - 0.25) * gust).exp();
                let (px, py) = Wildfire::mid(n as u32);
                let climb = ((self.terrain.height_at(px, py) - h0) / far * 1.6).clamp(-0.6, 1.0).exp();
                // (the most it could be first, as what is left to burn there takes some working out)
                let k = blown * climb * dry * TICK / far;
                let roll = -(1.0 - self.wild.rng.f()).max(1e-9).ln();
                if roll < top.pace * k {
                    if let Some(f) = self.fuel(n) {
                        if roll < f.pace * k {
                            caught.push(n);
                        }
                    }
                }
            }
            // in a hard, dry wind embers fly ahead, over rivers and roads
            if gust > 0.55 && wet < 0.18 && self.wild.rng.chance(0.0016 * TICK * (gust - 0.4) / 0.6) {
                let d = self.wild.rng.range(120.0, 340.0);
                let a = wy.atan2(wx) + self.wild.rng.range(-0.35, 0.35);
                if let Some(n) = Wildfire::at(x + a.cos() * d, y + a.sin() * d) {
                    if self.wild.alight[n] == 0 && self.fuel(n).map_or(false, |f| self.dryness(n, &f, wet) > 0.0) {
                        caught.push(n);
                        self.wild.now.jumps += 1;
                    }
                }
            }
        }
        for q in &mut burning {
            q.left -= TICK * if rain { 3.0 } else { 1.0 };
            if q.left <= 0.0 {
                self.wild.alight[q.cell as usize] = 0;
                self.wild.scar[q.cell as usize] = self.time;
            }
        }
        burning.retain(|q| q.left > 0.0);
        self.wild.burning = burning;
        for n in caught {
            if self.wild.alight[n] == 0 {
                if let Some(f) = self.fuel(n) {
                    self.kindle(n, f);
                }
            }
        }
        self.burn_tracks();
        for k in self.carcasses.iter_mut().filter(|k| !k.charred) {
            k.charred = self.wild.flames_at(k.x, k.y);
        }
        // buildings
        let Some(nav) = self.nav.clone().filter(|_| !self.wild.houses.is_empty()) else {
            self.measure_fire();
            return;
        };
        let mut houses = std::mem::take(&mut self.wild.houses);
        let mut lit = Vec::new();
        for (b, left) in &mut houses {
            *left -= TICK * if rain { 2.0 } else { 1.0 };
            let h = &nav.ruins.buildings[*b];
            if *left <= 0.0 {
                self.wild.gutted.push(*b);
            } else if self.wild.rng.chance(0.012 * (1.0 - wet).max(0.0) * TICK / 0.25) {
                // (it passes to the next wooden one, or back to the brush)
                if let Some(o) = nav.ruins.buildings.iter().position(|o| wooden(o.kind) && (o.x, o.y) != (h.x, h.y) && o.overlaps(h, 45.0)) {
                    lit.push(o);
                }
                let a = wy.atan2(wx) + self.wild.rng.range(-0.8, 0.8);
                let r = h.w.max(h.h) * 0.5 + 40.0;
                if let Some(n) = Wildfire::at(h.x + a.cos() * r, h.y + a.sin() * r) {
                    if let Some(f) = self.fuel(n).filter(|f| self.dryness(n, f, wet) > 0.0 && self.wild.alight[n] == 0) {
                        self.kindle(n, f);
                    }
                }
            }
        }
        houses.retain(|h| h.1 > 0.0);
        houses.append(&mut self.wild.houses);
        self.wild.houses = houses;
        for o in lit {
            self.light_house(o);
        }
        self.measure_fire();
    }

    /// (Jon, 27 Dec 2026) Fire wipes out his footprints, and blood on the ground, wherever it burns: nothing can follow a trail past there.
    fn burn_tracks(&mut self) {
        let wild = &self.wild;
        if let Some(h) = self.hunt.as_mut() {
            h.prints.retain(|p| !wild.flames_at(p.x, p.y));
        }
        self.blood.retain(|b| !wild.flames_at(b.x, b.y));
    }

    /// Everything in the flames is burnt.
    fn sear(&mut self) {
        let b = self.wild.bounds;
        let nav = self.nav.clone();
        for i in 0..self.creatures.len() {
            let c = self.creatures[i];
            if !c.alive {
                continue;
            }
            let near = c.x > b.0 - 60.0 && c.x < b.2 + 60.0 && c.y > b.1 - 60.0 && c.y < b.3 + 60.0;
            let room = if near || !self.wild.houses.is_empty() { nav.as_ref().and_then(|n| n.room_at(c.x, c.y)) } else { None };
            let in_house = room.map_or(false, |r| self.wild.houses.iter().any(|h| h.0 == r.0));
            let up = self.is_him(c.id) && self.spy.as_ref().map_or(false, |s| s.kit.aloft());
            let flames = near && !up && room.is_none() && self.wild.flames_at(c.x, c.y) && c.depth < 0.15;
            if !(flames || in_house) {
                continue;
            }
            let share = if flames { SEARS * (10.0 / c.radius().max(4.0)).powf(0.4) } else { HOUSE_COSTS } * TICK;
            if self.is_killer(c.id) {
                self.sear_killer(i, share);
                continue;
            }
            if self.is_commando(c.id) {
                self.creatures[i].health -= spy::HEALTH * share;
                continue;
            }
            if self.is_spy(c.id) {
                self.creatures[i].health -= spy::HEALTH * share;
                self.singe_spy(share);
                continue;
            }
            let c = &mut self.creatures[i];
            if c.burn <= 0.0 {
                self.wild.now.burnt += 1;
            }
            c.health -= c.max_health() * share;
            c.burn = (c.burn + share * 1.3).min(1.0);
            c.hurt_t = c.hurt_t.max(0.3);
            if c.health <= 0.0 {
                c.alive = false;
                c.cause = "fire";
                self.wild.now.deaths[c.sp] += 1;
            }
        }
    }

    /// A burn heals slowly; a bad one wastes the animal first.
    pub(super) fn nurse_burn(&mut self, c: &mut Creature, dt: f32) {
        if c.burn <= 0.0 {
            return;
        }
        if c.burn > BURN_FESTERS {
            c.health -= c.max_health() * BURN_WASTES * (c.burn - BURN_FESTERS) / (1.0 - BURN_FESTERS) * dt;
            if c.cause.is_empty() {
                c.cause = "burns";
            }
        } else if c.cause == "burns" {
            c.cause = "";
        }
        let rest = if matches!(c.state, State::Sleeping | State::Resting) { 2.0 } else { 1.0 };
        c.burn = (c.burn - dt * rest / BURN_HEALS).max(0.0);
    }

    /// One that runs from a fire calls out again and again, all the way*.
    fn cries_fire(&mut self, c: &mut Creature) {
        if c.vocal_cd <= 0.0 {
            c.vocal_cd = self.wild.rng.range(CALLS.0, CALLS.1);
            self.hear(heard::ALARM, c.x, c.y, c.sp);
        }
    }

    /// Fire near: it gets out of the way. How well depends on its wits, and whether it makes it on its legs. True while it does.
    pub(super) fn flee_fire(&mut self, c: &mut Creature, frac: &mut f32) -> bool {
        // (out of a burning building first)
        if !self.wild.houses.is_empty() {
            if let Some(nav) = self.nav.clone() {
                if let Some(r) = nav.room_at(c.x, c.y).filter(|r| self.wild.houses.iter().any(|h| h.0 == r.0)) {
                    if let Some(out) = nav.way_out(c) {
                        self.startled(c);
                        let h = &nav.ruins.buildings[r.0];
                        (c.state, c.flee_t, c.fx, c.fy) = (State::Fleeing, 3.0, h.x, h.y);
                        (c.tx, c.ty) = out;
                        *frac = 1.0;
                        self.cries_fire(c);
                        return true;
                    }
                }
            }
        }
        let wind = self.wind_now;
        let gust = self.gust();
        let Some((fx, fy, d)) = self.wild.nearest(c.x, c.y, KEEPS_OFF + SMELLS) else { return false };
        let down = ((c.x - fx) * wind.0 + (c.y - fy) * wind.1) / d.max(1.0);
        let running = c.state == State::Fleeing && dist(c.fx, c.fy, fx, fy) < 200.0;
        let keep = (KEEPS_OFF + SMELLS * down.max(0.0) * (0.3 + 0.7 * gust)) * if running { RUNS_ON } else { 1.0 } * if c.state == State::Sleeping { 0.75 } else { 1.0 };
        if d > keep {
            return false;
        }
        // stone walls keep the fire off: one already inside stays in
        if self.indoors(c.x, c.y) {
            (c.state, c.tx, c.ty) = (State::Sheltering, c.x, c.y);
            *frac = 0.0;
            return true;
        }
        if c.depth > 0.3 {
            // (in the water it is safe)
            (c.tx, c.ty) = (c.x, c.y);
            *frac = 0.0;
            return true;
        }
        if c.state != State::Fleeing {
            self.startled(c);
            if c.vocal_cd <= 0.0 {
                self.fx(Fx::Alarm, c.x, c.y, c.sp, 0.0, c.radius() * 4.0);
                c.vocal_cd = self.wild.rng.range(CALLS.0, CALLS.1);
            }
            c.wander_t = 0.0;
        }
        self.cries_fire(c);
        (c.state, c.flee_t, c.fx, c.fy) = (State::Fleeing, 1.0, fx, fy);
        (c.target_id, c.committed_to) = (None, None);
        c.irate = 0.0;
        *frac = 1.0;
        if c.wander_t > 0.0 && dist(c.x, c.y, c.tx, c.ty) > 40.0 && !self.wild.flames_at(c.tx, c.ty) {
            return true;
        }
        c.wander_t = 1.0;
        // which way: clear of flames, across the wind rather than before it, to water or ground already burnt. One without the wits for
        // that, or in a panic, just runs from the flames it sees.
        let wits = (c.stat(INT) / 10.0).clamp(0.0, 1.0) * (1.0 - 0.6 * (c.panic / 100.0));
        let away = (c.y - fy).atan2(c.x - fx);
        let mut best = (f32::MIN, c.x + away.cos() * 300.0, c.y + away.sin() * 300.0);
        for k in 0..16 {
            let a = away + k as f32 * std::f32::consts::TAU / 16.0;
            let (ax, ay) = (a.cos(), a.sin());
            let mut s = 60.0 * (a - away).cos() - 90.0 * wits * gust * (ax * wind.0 + ay * wind.1).max(0.0);
            for r in [40.0f32, 90.0, 150.0, 230.0, 320.0] {
                let (px, py) = (c.x + ax * r, c.y + ay * r);
                if !self.terrain.is_land(px, py) {
                    s -= if r < 100.0 { 300.0 } else { 60.0 };
                    break;
                }
                if self.wild.flames_at(px, py) {
                    s -= 260.0 * (1.2 - r / 400.0);
                } else if r > 60.0 && self.wild.scar_at(px, py, self.time) > 0.9 {
                    s += 45.0 * wits;
                } else if self.terrain.depth_at(px, py) > 0.05 {
                    s += 35.0 * wits - if aquatic(c.sp) { 0.0 } else { 12.0 };
                }
            }
            if s > best.0 {
                best = (s, c.x + ax * 300.0, c.y + ay * 300.0);
            }
        }
        (c.tx, c.ty) = (best.1, best.2);
        true
    }
}

/// Built of wood: it burns. The rest are stone and concrete, and keep fire out.
pub fn wooden(k: Kind) -> bool {
    matches!(k, Kind::Shack | Kind::Barn | Kind::BoatShed | Kind::NetStore)
}

impl World {
    /// For trying it out: a dry spell of a few minutes, and a fire here if anything will burn.
    pub fn trial_fire(&mut self, x: f32, y: f32) {
        self.wild.storm = Storm::None;
        (self.weather, self.weather_timer) = (Weather::Dry, 240.0);
        self.wild.wet = self.wild.wet.min(0.1);
        if !self.start_fire(x, y, 160.0) {
            self.push_log("Nothing will burn there".to_string(), (200, 180, 160));
        }
    }

    /// For pictures: a dry, windy day, and a fire among a herd (or at a wooden building) that has burnt for `secs`.
    pub fn stage_fire(&mut self, secs: f32, night: bool, house: bool) {
        self.quiet = true;
        self.wild.stormy = 0.0;
        self.time = DAY_SECONDS * if night { 0.95 } else { 0.4 };
        for _ in 0..80 {
            self.step(DT);
        }
        self.weather = Weather::Dry;
        self.weather_timer = 1e9;
        self.wild.wet = 0.08;
        let wind = self.wind_dir();
        let mut places: Vec<(f32, f32)> = if house {
            self.nav.as_ref().map_or(Vec::new(), |n| n.ruins.buildings.iter().filter(|b| wooden(b.kind)).map(|b| (b.x, b.y)).collect())
        } else {
            let mut herds: Vec<&Group> = self.groups.iter().filter(|g| self.terrain.biome_at(g.cx, g.cy) == Biome::Plains).collect();
            herds.sort_by_key(|g| std::cmp::Reverse(g.count));
            herds.iter().map(|g| (g.cx, g.cy)).collect()
        };
        places.truncate(40);
        // (the first that grows into something worth a picture)
        for (x, y) in places {
            let mut w = self.clone();
            if !w.start_fire(x - wind.0 * 330.0, y - wind.1 * 330.0, 160.0) {
                continue;
            }
            for _ in 0..(secs / DT) as usize {
                w.wild.wet = 0.08;
                w.step(DT);
            }
            if if house { !w.wild.houses.is_empty() } else { w.wild.burning.len() as f32 > secs * 0.8 } {
                *self = w;
                return;
            }
        }
    }

    /// Where to look: the flames with the most animals about, or a burning building.
    pub fn fire_front(&self, house: bool) -> Option<(f32, f32)> {
        if house {
            if let (Some(n), Some(h)) = (&self.nav, self.wild.houses.last()) {
                let b = &n.ruins.buildings[h.0];
                return Some((b.x, b.y));
            }
        }
        self.wild.burning.iter().map(|q| Wildfire::mid(q.cell)).max_by_key(|p| self.creatures.iter().filter(|c| dist(c.x, c.y, p.0, p.1) < 450.0).count())
    }

    /// `--fire-test spread`: fires started at the same places in different weather, held as it is, and how far they get and what they kill.
    /// ISLA_SEED=<n> for the island, ISLA_N=<n> for how many of each.
    pub fn fire_test(seed: u32, what: &str) {
        if what == "when" {
            // how often a place chosen by chance would take fire, by season and by what grows there
            let mut w = World::new(seed);
            w.quiet = true;
            w.wild.stormy = 0.0;
            w.immigration = false;
            w.creatures.clear();
            w.nests.clear();
            w.colonies.clear();
            w.rebuild_index();
            let mut dice = Rng::new(seed as u64);
            let mut got: std::collections::BTreeMap<String, (f32, f32, u32, u32)> = Default::default();
            for k in 0..(SEASON_SECS * 16.0 / DT) as usize {
                w.step(DT);
                if k % 40 == 0 {
                    w.lay_patches();
                    for _ in 0..40 {
                        let Some(c) = Wildfire::at(dice.f() * WORLD_W, dice.f() * WORLD_H) else { continue };
                        let Some(f) = fuel_of(w.terrain.biome[c]) else { continue };
                        let e = got.entry(format!("{:<14} {}", w.season().name(), w.terrain.biome[c].name())).or_default();
                        (e.0, e.2) = (e.0 + w.wild.wet, e.2 + 1);
                        e.3 += (w.dryness(c, &f, w.wild.wet + DEW * w.night()) > 0.0) as u32;
                    }
                }
            }
            for (k, e) in got {
                println!("WHEN {k:<28} wetness {:.2}  would burn {:.0}%", e.0 / e.2 as f32, e.3 as f32 / e.2 as f32 * 100.0);
            }
            return;
        }
        if what == "storms" {
            // how often lightning would start a fire, over ISLA_N days (40) of the island's own weather, without animals. Each fire is put
            // out and forgotten at once, so that one doesn't stand in the way of the next, and strikes are 20 times as many for a steadier count
            const MORE: f32 = 20.0;
            let days: f32 = std::env::var("ISLA_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40.0);
            let mut w = World::new(seed);
            w.quiet = true;
            w.immigration = false;
            w.creatures.clear();
            w.nests.clear();
            w.colonies.clear();
            w.rebuild_index();
            w.wild.strikes_an_hour *= MORE;
            let from = w.time;
            while w.time - from < days * DAY_SECONDS {
                w.step(DT);
                if !w.wild.quiet() {
                    w.wild.burning.clear();
                    w.wild.houses.clear();
                    w.wild.alight.fill(0);
                    w.wild.scar.fill(-1e9);
                }
            }
            let (struck, lit) = w.wild.strikes;
            println!("STORMS seed {seed}: {days} days, {} storms, {struck} strikes, {lit} lit: a fire every {:.1} days, or {:.1} hours of play", w.wild.storms, days * MORE / lit.max(1) as f32, days * MORE / lit.max(1) as f32 * DAY_SECONDS / 3600.0);
            return;
        }
        let n: usize = std::env::var("ISLA_N").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
        let mut base = World::new(seed);
        base.quiet = true;
        base.wild.stormy = 0.0;
        // (let them settle in)
        for _ in 0..400 {
            base.step(DT);
        }
        let land = base.terrain.biome.iter().filter(|b| **b != Biome::Ocean).count() as f32;
        let mut dice = Rng::new(seed as u64 + 99);
        let mut places = Vec::new();
        while places.len() < n {
            let (x, y) = (dice.f() * WORLD_W, dice.f() * WORLD_H);
            base.lay_patches();
            // (somewhere that will carry a fire in ordinary dry weather)
            if Wildfire::at(x, y).map_or(false, |c| base.fuel(c).map_or(false, |f| base.dryness(c, &f, 0.2) > 0.0)) {
                places.push((x, y));
            }
        }
        // (`held`: the weather stays as it is; `real`: the season's own weather runs on from a dry spell or not)
        for (name, wet, weather, season) in [("damp", 0.42, Weather::Mild, 0u32), ("dry", 0.2, Weather::Dry, 3), ("drought", 0.05, Weather::Dry, 3)] {
            for (k, &(x, y)) in places.iter().enumerate() {
                let mut w = base.clone();
                w.wild.rng = Rng::new(k as u64 * 991 + 7);
                let start = w.time;
                // (into the season, at a time of the wind's own that differs from fire to fire)
                if what == "real" {
                    let cycle = SEASON_SECS * 4.0;
                    let into = Season::CYCLE.iter().position(|s| (*s == Season::DrySpell) == (season == 3)).unwrap() as f32 * SEASON_SECS;
                    w.time = (w.time / cycle).floor() * cycle + cycle * 4.0 + into + 60.0 + 47.0 * k as f32;
                }
                w.wind_base += k as f32 * 0.9;
                (w.wild.wet, w.weather) = (wet, weather);
                w.weather_timer = if what == "real" { 20.0 } else { 1e9 };
                let _ = start;
                let from = w.time;
                let before = w.creatures.len();
                let gust = w.gust();
                let biome = w.terrain.biome_at(x, y);
                if !w.start_fire(x, y, 60.0) {
                    println!("FIRE {name} seed {seed} #{k} {biome:?} gust {gust:.2} nocatch");
                    continue;
                }
                let mut most = 0;
                let (mut busy, mut busy_steps) = (0.0f32, 0);
                while !w.wild.quiet() && w.time - from < 1500.0 {
                    if what != "real" {
                        w.wild.wet = wet;
                    }
                    let t0 = std::time::Instant::now();
                    w.step(DT);
                    if w.wild.burning.len() >= 500 {
                        (busy, busy_steps) = (busy + t0.elapsed().as_secs_f32() * 1000.0, busy_steps + 1);
                    }
                    most = most.max(w.wild.burning.len());
                }
                let t = w.wild.now.clone();
                let d: Vec<String> = (0..NSP).filter(|&s| t.deaths[s] > 0).map(|s| format!("{}={}", SPECIES[s].id, t.deaths[s])).collect();
                println!("FIRE {name} seed {seed} #{k} {biome:?} gust {gust:.2} share {:.2}% cells {} secs {:.0} most {most} jumps {} houses {} nests {} animals {before} dead {} burnt {} stepms {:.2} | {}", t.cells as f32 / land * 100.0, t.cells, w.time - from, t.jumps, t.houses, t.nests, t.deaths.iter().sum::<u16>(), t.burnt, busy / (busy_steps.max(1)) as f32, d.join(" "));
            }
        }
    }
}
