// Island generation: warped fractal landmass, ridged mountain chains, depression-filled
// drainage so rivers follow the real slope down to the sea, lakes where water pools,
// seasonal ponds in shallow hollows, and moisture-driven biomes.

use serde::{Deserialize, Serialize};
use crate::noise::{fbm, ridged, Rng};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

// The island was made 50% bigger (by area) on 2026-12-20: both sides x1.225 (sqrt 1.5). It was
// 21600 x 15200 (432 x 304 cells).
// (PREVIEW: the size2 and size4 build features make the island two or four times the area, for trials.)
pub const WORLD_W: f32 = if cfg!(feature = "size4") { 52900.0 } else if cfg!(feature = "size2") { 37400.0 } else { 26450.0 };
pub const WORLD_H: f32 = if cfg!(feature = "size4") { 37200.0 } else if cfg!(feature = "size2") { 26300.0 } else { 18600.0 };
pub const CELL_SIZE: f32 = 50.0;
pub const GRID_W: usize = (WORLD_W / CELL_SIZE) as usize;
pub const GRID_H: usize = (WORLD_H / CELL_SIZE) as usize;
/// The map's area against the original 432 x 304 cells (about 1.5). Counts of things set out on the
/// island (plants, trees, boulders, scenery, fresh-water cells) are scaled by it so their density stays
/// the same; the starting dinosaurs are not.
pub const AREA_SCALE: f32 = (GRID_W * GRID_H) as f32 / (432.0 * 304.0);
/// `n` scaled by AREA_SCALE (for counts measured on the original map).
pub const fn by_area(n: usize) -> usize {
    (n as f32 * AREA_SCALE + 0.5) as usize
}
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
    /// Piers standing in the sea: ground to walk on (set from the settlements; not saved here).
    #[serde(skip)]
    pub decks: Vec<Deck>,
}

/// A rectangle of planking over the sea, `ux, uy` pointing along its length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub x: f32,
    pub y: f32,
    pub ux: f32,
    pub uy: f32,
    pub half_len: f32,
    pub half_w: f32,
}

impl Deck {
    pub fn holds(&self, x: f32, y: f32) -> bool {
        let (dx, dy) = (x - self.x, y - self.y);
        (dx * self.ux + dy * self.uy).abs() < self.half_len && (dy * self.ux - dx * self.uy).abs() < self.half_w
    }
}

/// How far under the sea's surface the bottom may lie for wading (a gentle beach goes further out than a steep shore),
/// how far from land at most, and how deep that counts (swimming begins at 0.5).
const WADE_FALL: f32 = 0.012;
const WADE_OUT: f32 = 120.0;
const WADE_DEPTH: f32 = 0.4;
/// Height of a pier's deck, as an elevation.
pub const DECK_ELEV: f32 = SEA_LEVEL + 0.012;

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

/// The reference island the natural generator is calibrated to: the classic generator's island for
/// seed 20261217 (the one the tests and screenshots use). Elevation quantiles of the whole map after
/// smoothing (257 points, lowest to highest) - matching them gives a new island the same land area,
/// beaches (elevation < 0.232) and highlands (> 0.56) - and its fresh water and woodland.
/// (Measured with `--terrain-stats`; regenerate if the classic generator ever changes.)
const REF_ELEV_Q: [f32; 257] = include!("ref_elev_q.in");
/// Fresh-water cells on the reference island: river, lake and seasonal pond (measured on the original
/// 432 x 304 map: 3598, 556 and 82; scaled with the map so fresh water keeps its share of the land).
const REF_RIVER_CELLS: usize = by_area(3598);
const REF_LAKE_CELLS: usize = by_area(556);
const REF_POND_CELLS: usize = by_area(82);
/// Share of the lowland (neither beach, highland nor water) that is jungle on the reference island.
const REF_JUNGLE_SHARE: f32 = 0.5740;

/// The classic island's height quantiles for `seed` (257 points), as REF_ELEV_Q stores them for the
/// reference, plus that island's river, lake and pond cells and the jungle share of its lowland.
pub fn reference_measures(seed: u32) -> (Vec<f32>, usize, usize, usize, f32) {
    let mut rng = Rng::new(seed as u64 + 17);
    let mut e = classic_elevation(seed, &mut rng);
    e.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let q: Vec<f32> = (0..257).map(|k| e[((k as f32 / 256.0) * (e.len() - 1) as f32).round() as usize]).collect();
    let t = Terrain::generate_classic(seed);
    let count = |k: Water| t.water.iter().filter(|&&x| x == k).count();
    let low = t.biome.iter().filter(|&&b| matches!(b, Biome::Plains | Biome::Jungle)).count();
    let jungle = t.biome.iter().filter(|&&b| b == Biome::Jungle).count();
    (q, count(Water::River), count(Water::Lake), count(Water::Seasonal), jungle as f32 / low.max(1) as f32)
}

/// Elevation of the classic island before ponds are carved (warped radial landmass, ridges, cones,
/// one blur pass, sea round the border).
fn classic_elevation(seed: u32, rng: &mut Rng) -> Vec<f32> {
    let n = GRID_W * GRID_H;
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
    soften_and_border(&mut elev);
    elev
}

/// One blur pass (natural rounded hills, no grid artefacts), then sea round the map border.
fn soften_and_border(elev: &mut Vec<f32>) {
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
    *elev = blurred;
    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let edge = gx.min(GRID_W - 1 - gx).min(gy).min(GRID_H - 1 - gy) as f32;
            if edge < 6.0 {
                let i = gy * GRID_W + gx;
                elev[i] = elev[i].min(0.05 + edge * 0.02);
            }
        }
    }
}

/// Elevation of a natural island: a different shape for every seed - turned any way, longer or
/// rounder, off-centre, sometimes with one or two lobes (peninsulas, a second massif) - with ridged
/// mountain chains, volcanic cones on land, and its shores fading out before the map's edge.
fn natural_elevation(seed: u32, rng: &mut Rng) -> Vec<f32> {
    use std::f32::consts::TAU;
    let n = GRID_W * GRID_H;
    let s = seed;
    let rot = rng.range(0.0, TAU);
    let (cr, sr) = (rot.cos(), rot.sin());
    let stretch = rng.range(0.84, 1.2);
    let (ox, oy) = (rng.range(-0.10, 0.10), rng.range(-0.08, 0.08));
    let warp = rng.range(0.22, 0.40);
    let coast_amp = rng.range(0.15, 0.27);
    let wiggle = rng.range(2.0, 3.4);
    let lobes: Vec<(f32, f32, f32)> = (0..rng.below(3))
        .map(|_| {
            let a = rng.range(0.0, TAU);
            let r = rng.range(0.35, 0.60);
            (ox + a.cos() * r, oy + a.sin() * r * 0.85, rng.range(0.50, 0.78))
        })
        .collect();
    let ridge_freq = rng.range(1.8, 2.8);
    let relief = rng.range(0.85, 1.15);
    // the landmass: distance from the centre in the island's own (turned, stretched) frame, softly joined
    // to its lobes, with a warped, noisy coast
    let mut dds = vec![0.0f32; n];
    let mut rims = vec![0.0f32; n];
    let mut warped = vec![(0.0f32, 0.0f32); n];
    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let i = gy * GRID_W + gx;
            let u = (gx as f32 + 0.5) / GRID_W as f32 * 2.0 - 1.0;
            let v = (gy as f32 + 0.5) / GRID_H as f32 * 2.0 - 1.0;
            let dwx = warp * fbm(u * 1.3 + 5.2, v * 1.3 + 1.3, s + 1, 4);
            let dwy = warp * fbm(u * 1.3 + 9.1, v * 1.3 + 7.7, s + 2, 4);
            let (pu, pv) = (u - ox + dwx, v - oy + dwy);
            let ru = (pu * cr + pv * sr) / stretch;
            let rv = (-pu * sr + pv * cr) * stretch;
            let mut d = (ru * ru + rv * rv).sqrt();
            for &(lx, ly, ls) in &lobes {
                let dl = ((u - lx + dwx).powi(2) + (v - ly + dwy).powi(2)).sqrt() / ls;
                // smooth union: no seam where a lobe meets the main body
                let k = 0.18;
                let h = (0.5 + 0.5 * (dl - d) / k).clamp(0.0, 1.0);
                d = dl + (d - dl) * h - k * h * (1.0 - h);
            }
            let (wx, wy) = (u + dwx, v + dwy);
            dds[i] = d + fbm(wx * wiggle, wy * wiggle, s + 3, 5) * coast_amp;
            // shores fade out well before the edge of the map, along a rounded, ragged line, so no
            // coast is cut straight along it
            rims[i] = 1.0 - (u.abs().powi(4) + v.abs().powi(4)).powf(0.25) + fbm(u * 2.6 + 11.0, v * 2.6, s + 7, 4) * 0.11;
            warped[i] = (wx, wy);
        }
    }
    // size the shape so its own coastline (where dd is 0.76) encloses about the reference's land, so the
    // coast follows the shape rather than the fade at the map's edge
    let scale = {
        let mut sorted = dds.clone();
        let k = (0.46 * n as f32) as usize;
        let (_, q, _) = sorted.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        0.76 / q.max(0.05)
    };
    let mut mask = vec![0.0f32; n];
    let mut inland = vec![0.0f32; n];
    for i in 0..n {
        let dd = dds[i] * scale;
        let edge = smoothstep(0.0, 0.30, rims[i]);
        mask[i] = (1.0 - smoothstep(0.50, 1.02, dd)) * edge;
        inland[i] = smoothstep(0.15, 0.62, 1.0 - dd) * edge;
    }
    // volcanic cones, set on solid land
    let mut cones: Vec<(f32, f32, f32, f32)> = Vec::new();
    let want = 2 + rng.below(2);
    let mut tries = 0;
    while cones.len() < want && tries < 2000 {
        tries += 1;
        let i = rng.below(n);
        if inland[i] < 0.6 {
            continue;
        }
        let u = ((i % GRID_W) as f32 + 0.5) / GRID_W as f32 * 2.0 - 1.0;
        let v = ((i / GRID_W) as f32 + 0.5) / GRID_H as f32 * 2.0 - 1.0;
        if cones.iter().any(|c| (c.0 - u).hypot(c.1 - v) < 0.35) {
            continue;
        }
        cones.push((u, v, rng.range(0.09, 0.15), rng.range(0.22, 0.34)));
    }
    let mut elev = vec![0.0f32; n];
    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let i = gy * GRID_W + gx;
            let u = (gx as f32 + 0.5) / GRID_W as f32 * 2.0 - 1.0;
            let v = (gy as f32 + 0.5) / GRID_H as f32 * 2.0 - 1.0;
            let (wx, wy) = warped[i];
            let hills = fbm(wx * 3.1, wy * 3.1, s + 4, 6) * 0.5 + 0.5;
            let ridge = ridged(wx * ridge_freq + 3.0, wy * ridge_freq - 1.7, s + 5, 5);
            let region = smoothstep(-0.15, 0.45, fbm(wx * 1.15 + 2.0, wy * 1.15, s + 6, 3));
            let mountain = ridge.powf(1.7) * inland[i] * region * relief;
            let mut e = 0.07 + mask[i] * 0.19 + mask[i] * hills * 0.17 + mountain * 0.48;
            for &(cu, cv, r, h) in &cones {
                let rr = ((u - cu).powi(2) + (v - cv).powi(2) * 0.6).sqrt();
                e += h * (-(rr / r).powi(2)).exp() * inland[i];
            }
            e += fbm(u * 6.0, v * 6.0, s + 9, 3) * 0.012;
            elev[i] = e.clamp(0.0, 1.0);
        }
    }
    soften_and_border(&mut elev);
    elev
}

/// Give `elev` exactly the reference island's distribution of heights, keeping its own order (what is
/// higher stays higher), so its land area, beaches and highlands match the reference.
fn match_heights(elev: &mut [f32]) {
    let n = elev.len();
    let mut idx: Vec<u32> = (0..n as u32).collect();
    idx.sort_unstable_by(|&a, &b| elev[a as usize].partial_cmp(&elev[b as usize]).unwrap_or(Ordering::Equal).then(a.cmp(&b)));
    let m = REF_ELEV_Q.len() - 1;
    for (rank, &i) in idx.iter().enumerate() {
        let t = rank as f32 / (n - 1) as f32 * m as f32;
        let k = (t as usize).min(m - 1);
        let f = t - k as f32;
        elev[i as usize] = REF_ELEV_Q[k] + (REF_ELEV_Q[k + 1] - REF_ELEV_Q[k]) * f;
    }
}

/// Land cells (as a component id per cell, usize::MAX for sea) joined edge to edge, and each one's size.
fn land_components(elev: &[f32]) -> (Vec<usize>, Vec<usize>) {
    let n = GRID_W * GRID_H;
    let mut comp = vec![usize::MAX; n];
    let mut sizes = Vec::new();
    for s0 in 0..n {
        if elev[s0] < SEA_LEVEL || comp[s0] != usize::MAX {
            continue;
        }
        let id = sizes.len();
        let mut size = 0;
        let mut stack = vec![s0];
        comp[s0] = id;
        while let Some(c) = stack.pop() {
            size += 1;
            let (gx, gy) = ((c % GRID_W) as i32, (c / GRID_W) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (gx + dx, gy + dy);
                if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                    continue;
                }
                let j = y as usize * GRID_W + x as usize;
                if elev[j] >= SEA_LEVEL && comp[j] == usize::MAX {
                    comp[j] = id;
                    stack.push(j);
                }
            }
        }
        sizes.push(size);
    }
    (comp, sizes)
}

/// Priority-flood: fill depressions, find each cell's downhill receiver. Returns the filled heights,
/// receivers and the order cells were reached in (sea first, then uphill).
fn flood(elev: &[f32]) -> (Vec<f32>, Vec<usize>, Vec<usize>) {
    let n = GRID_W * GRID_H;
    let mut filled = elev.to_vec();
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
    (filled, receiver, order)
}

/// Rain on the land (wetter on the windward side, `windward` 0..1, and in noisy rain belts), run down
/// to the sea along the receivers: each cell's flow is the rain gathered above it.
fn rain_flow(elev: &[f32], receiver: &[usize], order: &[usize], seed: u32, windward: &dyn Fn(usize) -> f32) -> Vec<f32> {
    let n = GRID_W * GRID_H;
    let mut flow = vec![0.0f32; n];
    for i in 0..n {
        if elev[i] >= SEA_LEVEL {
            let gx = (i % GRID_W) as f32;
            let gy = (i / GRID_W) as f32;
            let r = fbm(gx * 0.02, gy * 0.02, seed + 21, 3) * 0.5 + 0.5;
            flow[i] = 0.6 + r + windward(i) * 0.4;
        }
    }
    for &i in order.iter().rev() {
        let r = receiver[i];
        if r != usize::MAX && elev[i] >= SEA_LEVEL {
            flow[r] += flow[i];
        }
    }
    flow
}

/// Lakes where a filled hollow is deeper than `depth_t`.
fn mark_lakes(elev: &[f32], filled: &[f32], water: &mut [Water], depth_t: f32) {
    for i in 0..elev.len() {
        if elev[i] >= SEA_LEVEL && filled[i] - elev[i] > depth_t {
            water[i] = Water::Lake;
        }
    }
}

/// Rivers wherever more than `t` cells' worth of rain has gathered (wider past 4.7x and 17.6x that).
fn mark_rivers(elev: &[f32], flow: &[f32], water: &mut [Water], t: f32) {
    for i in 0..elev.len() {
        if elev[i] < SEA_LEVEL || flow[i] < t {
            continue;
        }
        let width = if flow[i] > t * (6000.0 / 340.0) {
            2
        } else if flow[i] > t * (1600.0 / 340.0) {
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
}

/// Remove tiny lakes (puddles under 4 cells) by turning them into marsh land.
fn remove_puddles(water: &mut [Water]) {
    let n = water.len();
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

/// Fill each pond's basin with seasonal water.
fn mark_ponds(elev: &[f32], water: &mut [Water], ponds: &[Pond]) {
    for p in ponds {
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
}

/// Whether a pond's hollow (with 3 cells to spare) is clear of rivers, lakes and the sea.
fn pond_clear(elev: &[f32], water: &[Water], p: &Pond) -> bool {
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
}

/// Carve a pond's shallow hollow.
fn carve_pond(elev: &mut [f32], gx: usize, gy: usize, r: f32) {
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

/// The cells of `set` that hang together with `from` (edge to edge or corner to corner).
fn joined(from: usize, set: &dyn Fn(usize) -> bool, seen: &mut [bool]) -> Vec<usize> {
    seen[from] = true;
    let mut cells = vec![from];
    let mut k = 0;
    while k < cells.len() {
        let (gx, gy) = ((cells[k] % GRID_W) as i32, (cells[k] / GRID_W) as i32);
        k += 1;
        for &(dx, dy) in &N8 {
            let (x, y) = (gx + dx, gy + dy);
            if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                continue;
            }
            let j = y as usize * GRID_W + x as usize;
            if !seen[j] && set(j) {
                seen[j] = true;
                cells.push(j);
            }
        }
    }
    cells
}

/// How many steps each cell is from the nearest cell of `from` (0 on them), up to `max`.
fn steps_from(from: &dyn Fn(usize) -> bool, max: u16) -> Vec<u16> {
    let n = GRID_W * GRID_H;
    let mut d = vec![max; n];
    let mut queue = std::collections::VecDeque::new();
    for i in 0..n {
        if from(i) {
            d[i] = 0;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (gx, gy) = ((i % GRID_W) as i32, (i / GRID_W) as i32);
        for &(dx, dy) in &N8 {
            let (x, y) = (gx + dx, gy + dy);
            if x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 {
                continue;
            }
            let j = y as usize * GRID_W + x as usize;
            if d[i] + 1 < d[j] {
                d[j] = d[i] + 1;
                queue.push_back(j);
            }
        }
    }
    d
}

/// The widest open water in a lake, in steps from shore to shore.
fn lake_width(cells: &[usize]) -> u16 {
    let mut wet = vec![false; GRID_W * GRID_H];
    for &c in cells {
        wet[c] = true;
    }
    let d = steps_from(&|i| !wet[i], 200);
    cells.iter().map(|&c| d[c]).max().unwrap_or(0) * 2
}

/// The least cells and the least width of a lake worth the name: about 600 units of open water to cross.
const LAKE_LEAST: f32 = 300.0;
const LAKE_LEAST_WIDTH: u16 = 12;
/// Dry ground, in cells, between one lake and the next.
const LAKE_APART: u16 = 45;

/// An island's lakes: one, two or three of them (30%, 40% and 30% of islands), each wide enough to be
/// something to cross. Hollows the land already has are flooded first, each to its own size; the rest are
/// sunk into level ground inland, which lowers `elev` there. Returns each lake's cells.
fn lay_lakes(elev: &mut [f32], seed: u32) -> Vec<Vec<usize>> {
    use std::f32::consts::{PI, TAU};
    let n = GRID_W * GRID_H;
    // (its own dice, so the rest of the island comes out as it would without it)
    let mut rng = Rng::new(seed as u64 * 13 + 90_001);
    let roll = rng.range(0.0, 1.0);
    let want = if roll < 0.30 { 1 } else if roll < 0.70 { 2 } else { 3 };
    let sizes: Vec<f32> = (0..want).map(|k| if k == 0 { rng.range(500.0, 900.0) } else { rng.range(400.0, 750.0) } * AREA_SCALE / 1.4985).collect();
    let mut lakes: Vec<Vec<usize>> = Vec::new();

    // the land's own hollows, biggest first
    let (filled, _, _) = flood(elev);
    let deep: Vec<f32> = (0..n).map(|i| if elev[i] >= SEA_LEVEL { filled[i] - elev[i] } else { 0.0 }).collect();
    let mut seen = vec![false; n];
    let mut hollows: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if deep[i] > 0.004 && !seen[i] {
            let c = joined(i, &|j| deep[j] > 0.004, &mut seen);
            if c.len() as f32 >= LAKE_LEAST {
                hollows.push(c);
            }
        }
    }
    hollows.sort_by(|a, b| b.len().cmp(&a.len()));
    for hollow in &hollows {
        if lakes.len() == want {
            break;
        }
        // the largest sheet of water in this hollow when it is flooded down to `t` deep
        let sheet = |t: f32| {
            let mut seen = vec![false; n];
            let mut best: Vec<usize> = Vec::new();
            for &c in hollow {
                if deep[c] > t && !seen[c] {
                    let s = joined(c, &|j| deep[j] > t, &mut seen);
                    if s.len() > best.len() {
                        best = s;
                    }
                }
            }
            best
        };
        let (mut lo, mut hi) = (0.004f32, 0.12f32);
        for _ in 0..10 {
            let mid = (lo * hi).sqrt();
            if sheet(mid).len() as f32 > sizes[lakes.len()] {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        // (where a small step in depth joins two sheets, the smaller may be too small and the larger too big)
        let (small, large) = (sheet(hi), sheet(lo));
        let lake = if small.len() as f32 >= LAKE_LEAST { small } else { large };
        if (lake.len() as f32) < LAKE_LEAST || lake.len() as f32 > 1200.0 || lake_width(&lake) < LAKE_LEAST_WIDTH {
            continue;
        }
        if !lakes.is_empty() {
            let d = steps_from(&|i| lakes.iter().any(|l| l.contains(&i)), LAKE_APART);
            if lake.iter().any(|&c| d[c] < LAKE_APART / 2) {
                continue;
            }
        }
        lakes.push(lake);
    }

    // the rest sunk into the levellest of many places tried
    let shore = steps_from(&|i| elev[i] < SEA_LEVEL, 200);
    while lakes.len() < want {
        let area = sizes[lakes.len()];
        let mut taken = vec![false; n];
        lakes.iter().flatten().for_each(|&c| taken[c] = true);
        let near = steps_from(&|i| taken[i], 200);
        let mut best: Option<(f32, f32, Vec<usize>)> = None;
        for _ in 0..1500 {
            let i = rng.below(n);
            let (long, turn, ns) = (rng.range(1.0, 1.5), rng.range(0.0, TAU), rng.below(10_000) as f32);
            let r = (area / PI).sqrt();
            if shore[i] < r as u16 + 8 || near[i] < LAKE_APART + r as u16 || !(0.27..0.46).contains(&elev[i]) {
                continue;
            }
            let (cx, cy) = ((i % GRID_W) as f32, (i / GRID_W) as f32);
            let (ct, st) = (turn.cos(), turn.sin());
            let inside = |j: usize| {
                let (dx, dy) = ((j % GRID_W) as f32 - cx, (j / GRID_W) as f32 - cy);
                let (a, b) = ((dx * ct + dy * st) / long.sqrt(), (dy * ct - dx * st) * long.sqrt());
                (a * a + b * b).sqrt() / r + fbm(dx / r * 1.1 + ns, dy / r * 1.1, seed + 41, 4) * 0.75 < 1.0
            };
            if !inside(i) {
                continue;
            }
            let mut seen = vec![false; n];
            let cells = joined(i, &inside, &mut seen);
            if (cells.len() as f32) < area * 0.75 || cells.len() as f32 > area * 1.25 || cells.iter().any(|&c| shore[c] < 10 || near[c] < LAKE_APART) {
                continue;
            }
            // its water stands at the lowest point of the ground round it
            let mut rim = f32::MAX;
            for &c in &cells {
                for &(dx, dy) in &N8 {
                    let j = ((c / GRID_W) as i32 + dy) as usize * GRID_W + ((c % GRID_W) as i32 + dx) as usize;
                    if !seen[j] {
                        rim = rim.min(elev[j]);
                    }
                }
            }
            // (how much ground has to be dug away: none on level ground)
            let dug = cells.iter().map(|&c| (elev[c] - rim).max(0.0)).sum::<f32>() / cells.len() as f32;
            if rim < SEA_LEVEL + 0.045 || best.as_ref().map_or(false, |b| b.0 <= dug) || lake_width(&cells) < LAKE_LEAST_WIDTH {
                continue;
            }
            best = Some((dug, rim, cells));
        }
        let Some((_, rim, cells)) = best else { break };
        let mut wet = vec![false; n];
        cells.iter().for_each(|&c| wet[c] = true);
        let into = steps_from(&|i| !wet[i], 200);
        let out = steps_from(&|i| wet[i], 200);
        let bed = (rim - SEA_LEVEL - 0.012).min(0.045);
        for i in 0..n {
            if wet[i] {
                elev[i] = elev[i].min(rim - 0.006 - (bed - 0.006) * smoothstep(0.0, 7.0, into[i] as f32));
            } else if out[i] < 14 {
                // banks that rise gently from the water
                let d = out[i] as f32;
                elev[i] = elev[i].min(rim + 0.004 * d + 0.0011 * d * d);
            }
        }
        lakes.push(cells);
    }
    lakes
}

impl Terrain {
    /// A new island. The natural generator (the default) shapes a different island for every seed and
    /// calibrates it to the reference island's land area, biome shares, fresh water and ponds;
    /// `ISLA_TERRAIN=classic` (desktop) uses the earlier generator, whose seed-20261217 island is that
    /// reference.
    pub fn generate(seed: u32) -> Terrain {
        if std::env::var("ISLA_TERRAIN").map_or(false, |v| v == "classic") {
            Terrain::generate_classic(seed)
        } else {
            Terrain::generate_natural(seed)
        }
    }

    /// The earlier generator: one warped round landmass, rain from the east, fixed thresholds, so land,
    /// highlands, lakes and ponds vary a good deal from island to island.
    pub fn generate_classic(seed: u32) -> Terrain {
        let n = GRID_W * GRID_H;
        let mut rng = Rng::new(seed as u64 + 17);
        let mut elev = classic_elevation(seed, &mut rng);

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
            carve_pond(&mut elev, gx, gy, r);
        }

        let (filled, receiver, order) = flood(&elev);
        let flow = rain_flow(&elev, &receiver, &order, seed, &|i| (i % GRID_W) as f32 / GRID_W as f32);
        // Water: rivers from drainage, lakes where depressions are deep enough.
        let mut water = vec![Water::None; n];
        mark_lakes(&elev, &filled, &mut water, 0.010);
        mark_rivers(&elev, &flow, &mut water, 340.0);
        remove_puddles(&mut water);
        // A pond hollow that a river or lake has swallowed (or that sits by the sea) is no pond: it would
        // only draw as a ring of mud in open water, so it is dropped.
        ponds.retain(|p| pond_clear(&elev, &water, p));
        // Seasonal ponds override (they dry out in dry spells).
        mark_ponds(&elev, &mut water, &ponds);
        Terrain::finish(elev, filled, flow, water, ponds, seed, &|i| (i % GRID_W) as f32 / GRID_W as f32, None)
    }

    /// The natural generator: a fresh island shape for every seed, rain from a random quarter, then
    /// calibrated to the reference island - the same heights (so the same land area, beaches and
    /// highlands), one landmass with no stray islets, rivers, lakes and seasonal ponds covering the same
    /// ground, and the same share of jungle to plains. The plants, trees, boulders, fish and crabs set
    /// out on it follow the biomes, so they come out in the same proportions too.
    pub fn generate_natural(seed: u32) -> Terrain {
        let n = GRID_W * GRID_H;
        let mut rng = Rng::new(seed as u64 * 7 + 1013);
        let mut elev = natural_elevation(seed, &mut rng);
        // heights matched to the reference; stray islets are sunk and the heights matched again (the
        // main island grows a little to make up the land), until there is a single landmass
        for _ in 0..6 {
            match_heights(&mut elev);
            let (comp, sizes) = land_components(&elev);
            let Some(main) = (0..sizes.len()).max_by_key(|&k| sizes[k]) else { break };
            if sizes.len() <= 1 {
                break;
            }
            for i in 0..n {
                if comp[i] != usize::MAX && comp[i] != main {
                    elev[i] *= 0.3;
                }
            }
        }
        // whatever the last pass left over (a cell or two) goes under too
        {
            let (comp, sizes) = land_components(&elev);
            if let Some(main) = (0..sizes.len()).max_by_key(|&k| sizes[k]) {
                for i in 0..n {
                    if comp[i] != usize::MAX && comp[i] != main {
                        elev[i] = SEA_LEVEL - 0.005;
                    }
                }
            }
        }
        // the prevailing wind: rain falls heaviest on the windward side
        let wind = rng.range(0.0, std::f32::consts::TAU);
        let (wc, ws) = (wind.cos(), wind.sin());
        let windward = move |i: usize| -> f32 {
            let u = ((i % GRID_W) as f32 + 0.5) / GRID_W as f32 * 2.0 - 1.0;
            let v = ((i / GRID_W) as f32 + 0.5) / GRID_H as f32 * 2.0 - 1.0;
            (0.5 + (u * wc + v * ws) * 0.42).clamp(0.0, 1.0)
        };

        // One to three proper lakes (ISLA_LAKES=off: the islands as they were before, for comparisons)
        let own_lakes = !std::env::var("ISLA_LAKES").map_or(false, |v| v == "off");
        let laid = if own_lakes { lay_lakes(&mut elev, seed) } else { Vec::new() };
        let (filled, receiver, order) = flood(&elev);
        let flow = rain_flow(&elev, &receiver, &order, seed, &windward);
        // As they were before: the hollow depth that floods as much ground as the reference's lakes (within natural
        // bounds - a dry island keeps its few shallow lakes, a pitted one only its deepest)
        let lakes_with = |t: f32| {
            let mut w = vec![Water::None; n];
            mark_lakes(&elev, &filled, &mut w, t);
            remove_puddles(&mut w);
            w
        };
        let count = |w: &[Water], k: Water| w.iter().filter(|&&x| x == k).count();
        let (mut lo, mut hi) = (0.004f32, 0.12f32);
        for _ in 0..if own_lakes { 0 } else { 18 } {
            let mid = (lo * hi).sqrt();
            if count(&lakes_with(mid), Water::Lake) > REF_LAKE_CELLS {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let lake_t = if (count(&lakes_with(lo), Water::Lake) as i64 - REF_LAKE_CELLS as i64).abs() < (count(&lakes_with(hi), Water::Lake) as i64 - REF_LAKE_CELLS as i64).abs() { lo } else { hi };
        let lakes = if own_lakes {
            let mut w = vec![Water::None; n];
            laid.iter().flatten().for_each(|&c| w[c] = Water::Lake);
            w
        } else {
            lakes_with(lake_t)
        };
        // Rivers: the gathering of rain that gives as much river as the reference's
        let rivers_with = |t: f32| {
            let mut w = lakes.clone();
            mark_rivers(&elev, &flow, &mut w, t);
            w
        };
        let (mut lo, mut hi) = (40.0f32, 8000.0f32);
        for _ in 0..22 {
            let mid = (lo * hi).sqrt();
            if count(&rivers_with(mid), Water::River) > REF_RIVER_CELLS {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let river_t = if (count(&rivers_with(lo), Water::River) as i64 - REF_RIVER_CELLS as i64).abs() < (count(&rivers_with(hi), Water::River) as i64 - REF_RIVER_CELLS as i64).abs() { lo } else { hi };
        let mut water = rivers_with(river_t);
        if std::env::var("ISLA_TERRAIN_DEBUG").is_ok() {
            println!("seed {}: lake depth {:.4}, river gathering {:.0}", seed, lake_t, river_t);
        }
        // Seasonal ponds: shallow hollows in the lowlands, clear of rivers, lakes and the sea, until they
        // cover as much ground as the reference's
        let mut ponds: Vec<Pond> = Vec::new();
        let mut tries = 0;
        let mut pond_cells = 0;
        while pond_cells < REF_POND_CELLS && tries < 6000 {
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
            // (the last one is made just big enough to make up the area)
            let room = ((REF_POND_CELLS - pond_cells) as f32 / std::f32::consts::PI).sqrt();
            let r = rng.range(2.6, 4.2).min(room.max(2.0));
            let p = Pond { x, y, r: r * CELL_SIZE };
            if !pond_clear(&elev, &water, &p) {
                continue;
            }
            carve_pond(&mut elev, gx, gy, r);
            mark_ponds(&elev, &mut water, std::slice::from_ref(&p));
            pond_cells = count(&water, Water::Seasonal);
            ponds.push(p);
        }
        let mut t = Terrain::finish(elev, filled, flow, water, ponds, seed, &windward, Some(REF_JUNGLE_SHARE));
        if own_lakes {
            // a lake deepens away from its shores however shallow its hollow: out of depth from the third
            // cell
            let shore = steps_from(&|i| !matches!(t.water[i], Water::Lake | Water::River), 200);
            for i in 0..n {
                if t.water[i] == Water::Lake {
                    t.depth[i] = t.depth[i].max((0.2 * shore[i] as f32).min(1.0));
                }
            }
        }
        t
    }

    /// Shared last steps: water depth, moisture (from fresh water, noise and the windward side; shifted
    /// to give `jungle_share` of the lowland as jungle when asked), biomes and drinking spots.
    #[allow(clippy::too_many_arguments)]
    fn finish(elev: Vec<f32>, filled: Vec<f32>, flow: Vec<f32>, water: Vec<Water>, ponds: Vec<Pond>, seed: u32, windward: &dyn Fn(usize) -> f32, jungle_share: Option<f32>) -> Terrain {
        let n = GRID_W * GRID_H;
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
        for i in 0..n {
            let gx = (i % GRID_W) as f32;
            let gy = (i / GRID_W) as f32;
            moisture[i] = (fbm(gx * 0.028, gy * 0.028, seed + 333, 3) * 0.5 + 0.5) * 0.55
                + 0.45 * (-dist[i].min(60.0) / 13.0).exp()
                + (windward(i) - 0.5) * 0.12
                - (elev[i] - 0.4).max(0.0) * 0.5;
        }
        let lowland = |i: usize| elev[i] >= 0.232 && elev[i] <= 0.56 && water[i] == Water::None;
        let shift = match jungle_share {
            Some(share) => {
                let mut m: Vec<f32> = (0..n).filter(|&i| lowland(i)).map(|i| moisture[i].clamp(0.0, 1.0)).collect();
                if m.is_empty() {
                    0.0
                } else {
                    let k = (((1.0 - share) * m.len() as f32) as usize).min(m.len() - 1);
                    let (_, q, _) = m.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                    0.5 - *q
                }
            }
            None => 0.0,
        };
        let mut biome = vec![Biome::Ocean; n];
        for i in 0..n {
            moisture[i] = (moisture[i] + shift).clamp(0.0, 1.0);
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

        Terrain { elev, moisture, biome, water, flow, depth, water_points, ponds, seed, decks: Vec::new() }
    }

    /// Every lake, biggest first: its cells, how many of them are deep enough to swim in, and its widest
    /// open water (the diameter, in cells, of the biggest circle that fits in it, rivers through it included).
    pub fn lakes(&self) -> Vec<(usize, usize, f32)> {
        let n = GRID_W * GRID_H;
        let mut seen = vec![false; n];
        let mut out = Vec::new();
        for i in 0..n {
            if self.water[i] != Water::Lake || seen[i] {
                continue;
            }
            let cells = joined(i, &|j| self.water[j] == Water::Lake, &mut seen);
            let mut across = 0.0f32;
            for &c in &cells {
                let (gx, gy) = ((c % GRID_W) as i32, (c / GRID_W) as i32);
                // (how far this cell is from the nearest shore, looking no further than it needs to)
                let mut near = f32::MAX;
                let mut r = 1i32;
                while (r as f32) < near && r < 60 {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx.abs().max(dy.abs()) != r {
                                continue;
                            }
                            let (x, y) = (gx + dx, gy + dy);
                            let dry = x < 0 || y < 0 || x >= GRID_W as i32 || y >= GRID_H as i32 || !matches!(self.water[y as usize * GRID_W + x as usize], Water::Lake | Water::River);
                            if dry {
                                near = near.min(((dx * dx + dy * dy) as f32).sqrt());
                            }
                        }
                    }
                    r += 1;
                }
                across = across.max(near.min(60.0) * 2.0 - 1.0);
            }
            out.push((cells.len(), cells.iter().filter(|&&c| self.depth[c] > 0.5).count(), across));
        }
        out.sort_by(|a, b| b.0.cmp(&a.0));
        out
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
        let e = self.elev_at(x, y);
        (if e < DECK_ELEV && self.on_deck(x, y) { DECK_ELEV } else { e }) * HEIGHT_SCALE
    }

    /// Somewhere to stand: land, or a pier.
    pub fn is_land(&self, x: f32, y: f32) -> bool {
        self.biome_at(x, y) != Biome::Ocean || self.on_deck(x, y)
    }

    /// How deep the sea is for wading: 0 on land and piers, `WADE_DEPTH` at the limit and beyond.
    /// (Only The Spy's Tale asks: no animal goes into the sea by itself.)
    pub fn sea_depth(&self, x: f32, y: f32) -> f32 {
        let under = SEA_LEVEL - self.elev_at(x, y);
        if under <= 0.0 || self.on_deck(x, y) { 0.0 } else { (under / WADE_FALL).min(1.0) * WADE_DEPTH }
    }

    /// Whether a place in the sea is shallow enough to wade in, and not far out.
    pub fn wadeable(&self, x: f32, y: f32) -> bool {
        self.elev_at(x, y) >= SEA_LEVEL - WADE_FALL && (0..16).any(|k| {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            [0.35, 0.7, 1.0].iter().any(|r| self.is_land(x + a.cos() * r * WADE_OUT, y + a.sin() * r * WADE_OUT))
        })
    }

    /// Whether a place is on a pier.
    pub fn on_deck(&self, x: f32, y: f32) -> bool {
        self.decks.iter().any(|d| d.holds(x, y))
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
