// Island generation: warped fractal landmass, ridged mountain chains, depression-filled
// drainage so rivers follow the real slope down to the sea, lakes where water pools,
// seasonal ponds in shallow hollows, and moisture-driven biomes.

use serde::{Deserialize, Serialize};
use crate::noise::{fbm, ridged, Rng};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const WORLD_W: f32 = 21600.0;
pub const WORLD_H: f32 = 15200.0;
pub const CELL_SIZE: f32 = 50.0;
pub const GRID_W: usize = 432; // ceil(21600 / 50)
pub const GRID_H: usize = 304; // ceil(15200 / 50)
pub const SEA_LEVEL: f32 = 0.20;
/// World units of height for elevation 1.0 (estimated; used for slope / uphill effort).
pub const HEIGHT_SCALE: f32 = 1500.0;
pub const TEX_PX: usize = 4; // terrain picture pixels per cell

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Biome {
    Ocean,
    Coast,
    Plains,
    Jungle,
    River,
    Highlands,
}

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Biome::Ocean => "Ocean",
            Biome::Coast => "Coast",
            Biome::Plains => "Plains",
            Biome::Jungle => "Jungle",
            Biome::River => "River / Lake",
            Biome::Highlands => "Highlands",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Water {
    None,
    River,
    Lake,
    Seasonal,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct WaterPoint {
    pub x: f32,
    pub y: f32,
    pub permanent: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Pond {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Terrain {
    pub elev: Vec<f32>,
    pub moisture: Vec<f32>,
    pub biome: Vec<Biome>,
    pub water: Vec<Water>,
    pub flow: Vec<f32>,
    /// Fresh-water depth 0..1 (river bathymetry from flow, lake depth from the filled hollow).
    pub depth: Vec<f32>,
    pub water_points: Vec<WaterPoint>,
    pub ponds: Vec<Pond>,
    pub seed: u32,
}

#[derive(PartialEq, Serialize, Deserialize)]
struct Item(f32, usize);
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        // min-heap on height
        o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal).then(o.1.cmp(&self.1))
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

const N8: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

impl Terrain {
    pub fn generate(seed: u32) -> Terrain {
        let n = GRID_W * GRID_H;
        let mut rng = Rng::new(seed as u64 + 17);
        let mut elev = vec![0.0f32; n];

        // A few volcanic cones placed at random inland spots (not fixed positions).
        let mut cones: Vec<(f32, f32, f32, f32)> = Vec::new();
        for _ in 0..(2 + rng.below(2)) {
            let cu = rng.range(-0.55, 0.55);
            let cv = rng.range(-0.5, 0.5);
            cones.push((cu, cv, rng.range(0.09, 0.15), rng.range(0.22, 0.34)));
        }

        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                let u = (gx as f32 + 0.5) / GRID_W as f32 * 2.0 - 1.0;
                let v = (gy as f32 + 0.5) / GRID_H as f32 * 2.0 - 1.0;
                let s = seed;
                let wx = u + 0.30 * fbm(u * 1.3 + 5.2, v * 1.3 + 1.3, s + 1, 4);
                let wy = v + 0.30 * fbm(u * 1.3 + 9.1, v * 1.3 + 7.7, s + 2, 4);
                let d = (wx * wx + wy * wy).sqrt();
                let coast_noise = fbm(wx * 2.6, wy * 2.6, s + 3, 5) * 0.20;
                let dd = d + coast_noise;
                let mask = 1.0 - smoothstep(0.50, 1.02, dd);
                let inland = smoothstep(0.15, 0.62, 1.0 - dd);
                let hills = fbm(wx * 3.1, wy * 3.1, s + 4, 6) * 0.5 + 0.5;
                let ridge = ridged(wx * 2.3 + 3.0, wy * 2.3 - 1.7, s + 5, 5);
                let region = smoothstep(-0.15, 0.45, fbm(wx * 1.15 + 2.0, wy * 1.15, s + 6, 3));
                let mountain = ridge.powf(1.7) * inland * region;
                let mut e = 0.07 + mask * 0.19 + mask * hills * 0.17 + mountain * 0.48;
                for &(cu, cv, r, h) in &cones {
                    let rr = ((u - cu).powi(2) + (v - cv).powi(2) * 0.6).sqrt();
                    e += h * (-(rr / r).powi(2)).exp() * inland;
                }
                // gentle seafloor texture
                e += fbm(u * 6.0, v * 6.0, s + 9, 3) * 0.012;
                elev[gy * GRID_W + gx] = e.clamp(0.0, 1.0);
            }
        }

        // Soften with one blur pass (natural rounded hills, no grid artefacts).
        let mut blurred = elev.clone();
        for gy in 1..GRID_H - 1 {
            for gx in 1..GRID_W - 1 {
                let i = gy * GRID_W + gx;
                let mut s = elev[i] * 4.0;
                for &(dx, dy) in &N8 {
                    let j = ((gy as i32 + dy) as usize) * GRID_W + (gx as i32 + dx) as usize;
                    s += elev[j];
                }
                blurred[i] = elev[i] * 0.4 + (s / 12.0) * 0.6;
            }
        }
        elev = blurred;
        // Force the map border to be sea.
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                let edge = gx.min(GRID_W - 1 - gx).min(gy).min(GRID_H - 1 - gy) as f32;
                if edge < 6.0 {
                    let i = gy * GRID_W + gx;
                    elev[i] = elev[i].min(0.05 + edge * 0.02);
                }
            }
        }

        // Seasonal ponds: shallow hollows carved in lowland plains.
        let mut ponds = Vec::new();
        let mut tries = 0;
        while ponds.len() < 9 && tries < 4000 {
            tries += 1;
            let gx = 20 + rng.below(GRID_W - 40);
            let gy = 20 + rng.below(GRID_H - 40);
            let e = elev[gy * GRID_W + gx];
            if !(0.25..0.40).contains(&e) {
                continue;
            }
            let x = gx as f32 * CELL_SIZE + 25.0;
            let y = gy as f32 * CELL_SIZE + 25.0;
            if ponds.iter().any(|p: &Pond| ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt() < 2400.0) {
                continue;
            }
            let r = rng.range(2.6, 4.2);
            ponds.push(Pond { x, y, r: r * CELL_SIZE });
            let ri = r.ceil() as i32 + 2;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let cx = gx as i32 + dx;
                    let cy = gy as i32 + dy;
                    let dist = ((dx * dx + dy * dy) as f32).sqrt();
                    let j = cy as usize * GRID_W + cx as usize;
                    let dent = 0.018 * (1.0 - (dist / (r + 2.0)).min(1.0));
                    elev[j] -= dent;
                }
            }
        }

        // Priority-flood: fill depressions, find each cell's downhill receiver.
        let mut filled = elev.clone();
        let mut visited = vec![false; n];
        let mut receiver = vec![usize::MAX; n];
        let mut order: Vec<usize> = Vec::with_capacity(n);
        let mut heap = BinaryHeap::new();
        for i in 0..n {
            if elev[i] < SEA_LEVEL {
                visited[i] = true;
                heap.push(Item(elev[i], i));
            }
        }
        while let Some(Item(h, i)) = heap.pop() {
            order.push(i);
            let gx = (i % GRID_W) as i32;
            let gy = (i / GRID_W) as i32;
            for &(dx, dy) in &N8 {
                let x = gx + dx;
                let y = gy + dy;
                if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                    continue;
                }
                let j = y as usize * GRID_W + x as usize;
                if visited[j] {
                    continue;
                }
                visited[j] = true;
                filled[j] = elev[j].max(h + 1e-5);
                receiver[j] = i;
                heap.push(Item(filled[j], j));
            }
        }

        // Rain: wetter on the windward (east) side and in noisy rain belts.
        let mut flow = vec![0.0f32; n];
        for i in 0..n {
            if elev[i] >= SEA_LEVEL {
                let gx = (i % GRID_W) as f32;
                let gy = (i / GRID_W) as f32;
                let r = fbm(gx * 0.02, gy * 0.02, seed + 21, 3) * 0.5 + 0.5;
                flow[i] = 0.6 + r + gx / GRID_W as f32 * 0.4;
            }
        }
        for &i in order.iter().rev() {
            let r = receiver[i];
            if r != usize::MAX && elev[i] >= SEA_LEVEL {
                flow[r] += flow[i];
            }
        }

        // Water: rivers from drainage, lakes where depressions are deep enough.
        let mut water = vec![Water::None; n];
        let river_t = 340.0;
        for i in 0..n {
            if elev[i] < SEA_LEVEL {
                continue;
            }
            let depth = filled[i] - elev[i];
            if depth > 0.010 {
                water[i] = Water::Lake;
            }
        }
        for i in 0..n {
            if elev[i] < SEA_LEVEL || flow[i] < river_t {
                continue;
            }
            let width = if flow[i] > 6000.0 {
                2
            } else if flow[i] > 1600.0 {
                1
            } else {
                0
            };
            let gx = (i % GRID_W) as i32;
            let gy = (i / GRID_W) as i32;
            for dy in -width..=width {
                for dx in -width..=width {
                    if dx * dx + dy * dy > width * width + 1 {
                        continue;
                    }
                    let x = gx + dx;
                    let y = gy + dy;
                    if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                        continue;
                    }
                    let j = y as usize * GRID_W + x as usize;
                    if elev[j] >= SEA_LEVEL && water[j] == Water::None {
                        water[j] = Water::River;
                    }
                }
            }
        }
        // Remove tiny lakes (puddles under 4 cells) by turning them into marsh land.
        {
            let mut seen = vec![false; n];
            for i in 0..n {
                if water[i] != Water::Lake || seen[i] {
                    continue;
                }
                let mut stack = vec![i];
                let mut comp = vec![];
                seen[i] = true;
                while let Some(c) = stack.pop() {
                    comp.push(c);
                    let gx = (c % GRID_W) as i32;
                    let gy = (c / GRID_W) as i32;
                    for &(dx, dy) in &N8 {
                        let x = gx + dx;
                        let y = gy + dy;
                        if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                            continue;
                        }
                        let j = y as usize * GRID_W + x as usize;
                        if !seen[j] && water[j] == Water::Lake {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
                if comp.len() < 4 {
                    for c in comp {
                        water[c] = Water::None;
                    }
                }
            }
        }
        // A pond hollow that a river or lake has swallowed (or that sits by the sea) is no pond: it would
        // only draw as a ring of mud in open water, so it is dropped.
        ponds.retain(|p: &Pond| {
            let gx = (p.x / CELL_SIZE) as i32;
            let gy = (p.y / CELL_SIZE) as i32;
            let r = (p.r / CELL_SIZE) as i32 + 3;
            for dy in -r..=r {
                for dx in -r..=r {
                    let (x, y) = (gx + dx, gy + dy);
                    if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                        return false;
                    }
                    let j = y as usize * GRID_W + x as usize;
                    if matches!(water[j], Water::River | Water::Lake) || elev[j] < SEA_LEVEL + 0.01 {
                        return false;
                    }
                }
            }
            true
        });
        // Seasonal ponds override (they dry out in dry spells).
        for p in &ponds {
            let gx = (p.x / CELL_SIZE) as i32;
            let gy = (p.y / CELL_SIZE) as i32;
            let r = (p.r / CELL_SIZE) as i32 + 1;
            for dy in -r..=r {
                for dx in -r..=r {
                    let d = ((dx * dx + dy * dy) as f32).sqrt() * CELL_SIZE;
                    if d > p.r {
                        continue;
                    }
                    let j = (gy + dy) as usize * GRID_W + (gx + dx) as usize;
                    if water[j] == Water::None && elev[j] >= SEA_LEVEL {
                        water[j] = Water::Seasonal;
                    }
                }
            }
        }

        // Bathymetry: rivers deepen with the water they carry, lakes with the hollow they fill.
        let mut depth = vec![0.0f32; n];
        for i in 0..n {
            depth[i] = match water[i] {
                Water::River => ((flow[i].max(1.0) / 200.0).ln() / (80.0f32).ln()).clamp(0.12, 1.0),
                Water::Lake => ((filled[i] - elev[i]) / 0.035).clamp(0.2, 1.0),
                Water::Seasonal => 0.25,
                Water::None => 0.0,
            };
        }
        // river banks are shallower than the channel centre
        let snapshot = depth.clone();
        for gy in 1..GRID_H - 1 {
            for gx in 1..GRID_W - 1 {
                let i = gy * GRID_W + gx;
                if water[i] != Water::River {
                    continue;
                }
                let land_near = N8.iter().any(|&(dx, dy)| {
                    let j = ((gy as i32 + dy) as usize) * GRID_W + (gx as i32 + dx) as usize;
                    water[j] == Water::None
                });
                if land_near {
                    depth[i] = snapshot[i] * 0.55;
                }
            }
        }

        // Moisture: distance to fresh water + noise + windward bias.
        let mut dist = vec![f32::MAX; n];
        let mut queue = std::collections::VecDeque::new();
        for i in 0..n {
            if water[i] != Water::None {
                dist[i] = 0.0;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            let gx = (i % GRID_W) as i32;
            let gy = (i / GRID_W) as i32;
            for &(dx, dy) in &N8 {
                let x = gx + dx;
                let y = gy + dy;
                if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                    continue;
                }
                let j = y as usize * GRID_W + x as usize;
                let nd = dist[i] + if dx != 0 && dy != 0 { 1.414 } else { 1.0 };
                if nd < dist[j] && nd < 60.0 {
                    dist[j] = nd;
                    queue.push_back(j);
                }
            }
        }
        let mut moisture = vec![0.0f32; n];
        let mut biome = vec![Biome::Ocean; n];
        for i in 0..n {
            let gx = (i % GRID_W) as f32;
            let gy = (i / GRID_W) as f32;
            let m = (fbm(gx * 0.028, gy * 0.028, seed + 333, 3) * 0.5 + 0.5) * 0.55
                + 0.45 * (-dist[i].min(60.0) / 13.0).exp()
                + (gx / GRID_W as f32 - 0.5) * 0.12
                - (elev[i] - 0.4).max(0.0) * 0.5;
            moisture[i] = m.clamp(0.0, 1.0);
            let e = elev[i];
            biome[i] = if e < SEA_LEVEL {
                Biome::Ocean
            } else if water[i] != Water::None {
                Biome::River
            } else if e < 0.232 {
                Biome::Coast
            } else if e > 0.56 {
                Biome::Highlands
            } else if moisture[i] > 0.50 {
                Biome::Jungle
            } else {
                Biome::Plains
            };
        }

        // Drinking spots (every ~6th fresh-water cell, as in the original).
        let mut water_points = Vec::new();
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                let i = gy * GRID_W + gx;
                if water[i] != Water::None && (gx + gy) % 6 == 0 {
                    water_points.push(WaterPoint {
                        x: gx as f32 * CELL_SIZE + CELL_SIZE * 0.5,
                        y: gy as f32 * CELL_SIZE + CELL_SIZE * 0.5,
                        permanent: water[i] != Water::Seasonal,
                    });
                }
            }
        }

        Terrain { elev, moisture, biome, water, flow, depth, water_points, ponds, seed }
    }

    #[inline]
    pub fn cell(&self, x: f32, y: f32) -> usize {
        let gx = ((x / CELL_SIZE) as i32).clamp(0, GRID_W as i32 - 1) as usize;
        let gy = ((y / CELL_SIZE) as i32).clamp(0, GRID_H as i32 - 1) as usize;
        gy * GRID_W + gx
    }

    pub fn biome_at(&self, x: f32, y: f32) -> Biome {
        if x < 0.0 || y < 0.0 || x >= WORLD_W || y >= WORLD_H {
            return Biome::Ocean;
        }
        self.biome[self.cell(x, y)]
    }

    pub fn water_at(&self, x: f32, y: f32) -> Water {
        self.water[self.cell(x, y)]
    }

    /// Smooth elevation (0..1) by bilinear interpolation between cell centres.
    pub fn elev_at(&self, x: f32, y: f32) -> f32 {
        let fx = (x / CELL_SIZE - 0.5).clamp(0.0, GRID_W as f32 - 1.001);
        let fy = (y / CELL_SIZE - 0.5).clamp(0.0, GRID_H as f32 - 1.001);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let i = y0 * GRID_W + x0;
        let a = self.elev[i] + (self.elev[i + 1] - self.elev[i]) * tx;
        let b = self.elev[i + GRID_W] + (self.elev[i + GRID_W + 1] - self.elev[i + GRID_W]) * tx;
        a + (b - a) * ty
    }

    /// Ground height in world units.
    pub fn height_at(&self, x: f32, y: f32) -> f32 {
        self.elev_at(x, y) * HEIGHT_SCALE
    }

    pub fn is_land(&self, x: f32, y: f32) -> bool {
        self.biome_at(x, y) != Biome::Ocean
    }

    /// Bilinear sample of any per-cell field.
    /// Fresh-water depth (0 on land, up to 1 in deep channels and lakes), smoothly interpolated.
    pub fn depth_at(&self, x: f32, y: f32) -> f32 {
        self.field(x, y, |i| self.depth[i])
    }

    pub fn field(&self, wx: f32, wy: f32, f: impl Fn(usize) -> f32) -> f32 {
        let fx = (wx / CELL_SIZE - 0.5).clamp(0.0, GRID_W as f32 - 1.001);
        let fy = (wy / CELL_SIZE - 0.5).clamp(0.0, GRID_H as f32 - 1.001);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let i = y0 * GRID_W + x0;
        let a = f(i) + (f(i + 1) - f(i)) * tx;
        let b = f(i + GRID_W) + (f(i + GRID_W + 1) - f(i + GRID_W)) * tx;
        a + (b - a) * ty
    }

    /// RGBA picture of the island, TEX_PX pixels per cell. Colours come from continuous
    /// fields (height, moisture, water) with a little noise, so biome edges are organic.
    pub fn render_rgba(&self) -> (usize, usize, Vec<u8>) {
        use crate::noise::noise2;
        let w = GRID_W * TEX_PX;
        let h = GRID_H * TEX_PX;
        let mut buf = vec![0u8; w * h * 4];
        let inv = 1.0 / TEX_PX as f32;
        let s = self.seed;
        // Smooth the fresh-water mask twice so river banks curve instead of stepping cell by cell.
        let n = GRID_W * GRID_H;
        let blur = |field: &mut Vec<f32>, passes: usize| {
            for _ in 0..passes {
                let src = field.clone();
                for gy in 1..GRID_H - 1 {
                    for gx in 1..GRID_W - 1 {
                        let mut sum = 0.0;
                        for dy in 0..3 {
                            for dx in 0..3 {
                                sum += src[(gy + dy - 1) * GRID_W + gx + dx - 1];
                            }
                        }
                        field[gy * GRID_W + gx] = sum / 9.0;
                    }
                }
            }
        };
        let mut wet: Vec<f32> = (0..n).map(|i| if matches!(self.water[i], Water::River | Water::Lake) { 1.0 } else { 0.0 }).collect();
        blur(&mut wet, 2);
        // the lake tint and water depth are smoothed too, so a river channel running through a lake
        // doesn't show as a stepped line of cells
        let mut lakes: Vec<f32> = (0..n).map(|i| if self.water[i] == Water::Lake { 1.0 } else { 0.0 }).collect();
        blur(&mut lakes, 3);
        let mut deep = self.depth.clone();
        blur(&mut deep, 2);
        for py in 0..h {
            for px in 0..w {
                let wx = (px as f32 + 0.5) * inv * CELL_SIZE;
                let wy = (py as f32 + 0.5) * inv * CELL_SIZE;
                let e = self.elev_at(wx, wy);
                let ex = self.elev_at(wx + 20.0, wy) - self.elev_at(wx - 20.0, wy);
                let ey = self.elev_at(wx, wy + 20.0) - self.elev_at(wx, wy - 20.0);
                let k = 26.0;
                let (nx, ny, nz) = (-ex * k, -ey * k, 1.0f32);
                let len = (nx * nx + ny * ny + nz * nz).sqrt();
                let (lx, ly, lz) = (-0.55f32, -0.62f32, 0.56f32);
                let shade = ((nx * lx + ny * ly + nz * lz) / len / 0.56).clamp(0.4, 1.3);
                let n1 = noise2(wx * 0.004, wy * 0.004, s + 71) * 0.7 + noise2(wx * 0.017, wy * 0.017, s + 72) * 0.3;
                let n2 = noise2(wx * 0.03, wy * 0.03, s + 73);
                let grain = 1.0 + noise2(wx * 0.05, wy * 0.05, s + 77) * 0.05 + noise2(wx * 0.23, wy * 0.23, s + 78) * 0.035;

                let mut c: [f32; 3];
                if e < SEA_LEVEL {
                    let t = (e / SEA_LEVEL).clamp(0.0, 1.0);
                    c = lerp3([0.06, 0.17, 0.31], [0.18, 0.47, 0.56], t * t * t);
                    // surf and shallows near the shore
                    let foam = smoothstep(SEA_LEVEL - 0.016, SEA_LEVEL, e + n2 * 0.003);
                    c = lerp3(c, [0.55, 0.78, 0.78], foam * 0.55);
                    let wave = 1.0 + noise2(wx * 0.01, wy * 0.035, s + 90) * 0.05;
                    for ch in c.iter_mut() {
                        *ch *= wave;
                    }
                } else {
                    let m = self.field(wx, wy, |i| self.moisture[i]) + n1 * 0.10;
                    let plains = lerp3([0.76, 0.71, 0.42], [0.55, 0.64, 0.33], smoothstep(0.15, 0.5, m));
                    let jungle = lerp3([0.27, 0.50, 0.25], [0.13, 0.34, 0.19], smoothstep(0.5, 0.85, m));
                    c = lerp3(plains, jungle, smoothstep(0.46, 0.54, m));
                    let hi = smoothstep(0.52, 0.60, e + n1 * 0.02);
                    let t = ((e - 0.56) / 0.30).clamp(0.0, 1.0);
                    let highland = if t < 0.5 {
                        lerp3([0.47, 0.52, 0.32], [0.56, 0.51, 0.41], t * 2.0)
                    } else {
                        lerp3([0.56, 0.51, 0.41], [0.74, 0.72, 0.68], (t - 0.5) * 2.0)
                    };
                    c = lerp3(c, highland, hi);
                    let sand = smoothstep(SEA_LEVEL + 0.034, SEA_LEVEL + 0.012, e + n2 * 0.004);
                    c = lerp3(c, [0.87, 0.80, 0.60], sand);
                    for ch in c.iter_mut() {
                        *ch *= shade * grain;
                    }
                    // seasonal pond basin: dried mud (live water is drawn over it)
                    let pond = self.field(wx, wy, |i| if self.water[i] == Water::Seasonal { 1.0 } else { 0.0 });
                    c = lerp3(c, [0.45, 0.39, 0.27], smoothstep(0.25, 0.6, pond + n2 * 0.1));
                    // fresh water: rivers and lakes with soft banks
                    let fresh = self.field(wx, wy, |i| wet[i]);
                    let lake = self.field(wx, wy, |i| lakes[i]);
                    let wv = smoothstep(0.10, 0.21, fresh + n2 * 0.02);
                    if wv > 0.0 {
                        let ripple = 1.0 + noise2(wx * 0.04, wy * 0.04, s + 91) * 0.05;
                        let dep = self.field(wx, wy, |i| deep[i]).max(lake * 0.5);
                        let water = lerp3([0.34, 0.63, 0.66], [0.07, 0.26, 0.42], smoothstep(0.05, 0.9, dep));
                        let water = lerp3(water, [0.10, 0.30, 0.45], lake * 0.3);
                        let water = [water[0] * ripple, water[1] * ripple, water[2] * ripple];
                        let bank = lerp3(c, [0.42, 0.40, 0.28], 0.5);
                        c = lerp3(c, bank, smoothstep(0.0, 0.5, wv) * 0.6);
                        c = lerp3(c, water, smoothstep(0.35, 1.0, wv));
                    }
                }
                let o = (py * w + px) * 4;
                buf[o] = (c[0].clamp(0.0, 1.0) * 255.0) as u8;
                buf[o + 1] = (c[1].clamp(0.0, 1.0) * 255.0) as u8;
                buf[o + 2] = (c[2].clamp(0.0, 1.0) * 255.0) as u8;
                buf[o + 3] = 255;
            }
        }
        (w, h, buf)
    }
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
