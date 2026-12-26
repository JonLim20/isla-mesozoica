// Lays out the abandoned human settlements of an island. indoors.rs is how the animals live with them, and
// ruins_art.rs draws them.
//
// From the island's seed it sets out two towns (one a port where the coast allows), a small airport town, villages, outposts and lone
// shacks, a decayed road network between them, and the rooms and doors of every building.
//
// A building is a list of rooms (rectangles in the building's own frame, x along the front, front at +y) and a
// list of openings, each joining two rooms or a room to the outside. Walls follow from the two, so routes can be
// found over rooms and openings without looking at walls at all.

use crate::noise::{noise2, Rng};
use crate::terrain::*;
use serde::{Deserialize, Serialize};
use std::collections::{BinaryHeap, HashMap};
use std::f32::consts::{FRAC_PI_2, PI};

/// Door widths, by the body radius that can pass: small animals, mid-sized ones, T. rex, Brachiosaurus.
pub const DOOR_S: f32 = 20.0;
pub const DOOR_M: f32 = 32.0;
pub const DOOR_L: f32 = 50.0;
pub const DOOR_XL: f32 = 72.0;
/// This island's area against today's, and its sides: two towns whatever the size, more of the rest.
const AREA: f32 = WORLD_W * WORLD_H / (26450.0 * 18600.0);
fn more(n: usize) -> usize {
    (n as f32 * AREA.powf(0.75)).round() as usize
}
/// Share of doors standing open.
const OPEN: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Shack,
    House,
    Shop,
    Garage,
    Barn,
    Chapel,
    Market,
    Clinic,
    School,
    Hotel,
    Hospital,
    Warehouse,
    Factory,
    DryDock,
    // (added on 24 Dec 2026; saves know a kind by its place in this list)
    HarbourOffice,
    BoatShed,
    FishMarket,
    NetStore,
    // (added on 25 Dec 2026 with the airport town)
    Terminal,
    Hangar,
    ControlTower,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Shack => "shack",
            Kind::House => "house",
            Kind::Shop => "shop",
            Kind::Garage => "garage",
            Kind::Barn => "barn",
            Kind::Chapel => "chapel",
            Kind::Market => "market",
            Kind::Clinic => "clinic",
            Kind::School => "school",
            Kind::Hotel => "hotel",
            Kind::Hospital => "hospital",
            Kind::Warehouse => "warehouse",
            Kind::Factory => "factory",
            Kind::DryDock => "dry dock",
            Kind::HarbourOffice => "harbour office",
            Kind::BoatShed => "boat shed",
            Kind::FishMarket => "fish market",
            Kind::NetStore => "net store",
            Kind::Terminal => "airport terminal",
            Kind::Hangar => "hangar",
            Kind::ControlTower => "control tower",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Use {
    Room,
    Hall,
    Corridor,
    Ward,
    Class,
    Office,
    Store,
    Basin,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Room {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub kind: Use,
}

impl Room {
    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> f32 {
        self.y1 - self.y0
    }
    pub fn mid(&self) -> (f32, f32) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }
}

/// Narrowest and widest a window is.
const WINDOW: (f32, f32) = (16.0, 28.0);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Opening {
    /// Middle of the gap, in the building's frame.
    pub x: f32,
    pub y: f32,
    /// The wall it is in runs along y.
    pub vertical: bool,
    pub width: f32,
    /// A hole broken in the wall: always passable, and no door to shut.
    pub breach: bool,
    pub open: bool,
    pub a: usize,
    /// The room on the other side; None is outdoors.
    pub b: Option<usize>,
}

/// A window: dirty glass. It can be seen through, but nothing gets through it. (Only the spy opens one, a crack: spy_smoke.rs.)
#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// Which of the building's `walls()` it is in, and its middle, in the building's frame.
    pub wall: usize,
    pub x: f32,
    pub y: f32,
    pub vertical: bool,
    pub width: f32,
    /// Which side is outdoors: +1 towards larger x (or y), -1 towards smaller, 0 when there is a room on both sides.
    pub out: i8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Building {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub w: f32,
    pub h: f32,
    pub rooms: Vec<Room>,
    pub openings: Vec<Opening>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Site {
    Town,
    Port,
    Village,
    Outpost,
    /// A small town round an airfield, laid out differently on every island (Jon, 25 Dec 2026).
    Airport,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settlement {
    pub site: Site,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    /// Half-extents of the ground it was laid out on.
    pub hw: f32,
    pub hh: f32,
    pub connected: bool,
    gates: Vec<(f32, f32)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Road {
    pub pts: Vec<(f32, f32)>,
    pub width: f32,
    pub bridge: bool,
    pub street: bool,
}

/// Somewhere to drink: a pond in a park or on a green, a fountain basin still holding rain, or a trough.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Drink {
    Pond,
    Fountain,
    Trough,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pool {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub kind: Drink,
}

/// Something growing: gardens run wild, parks, orchards.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Green {
    Tree,
    Fruit,
    Shrub,
}

/// A pier: a long deck from the quay out to sea with a wider head across its end, where a boat can lie alongside.
/// In its own frame y runs out to sea from the shoreline, x along the shore.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pier {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    /// From the shoreline to the head, and the deck's width.
    pub len: f32,
    pub w: f32,
    /// The head: from x0 to x1, and its depth.
    pub x0: f32,
    pub x1: f32,
    pub depth: f32,
    /// The line of the paved harbour front.
    pub quay: Vec<(f32, f32)>,
}

/// How far the deck reaches back over the shore; how much of its edge is railing and kerb; open sea a boat needs off the head.
const PIER_ROOT: f32 = 60.0;
const PIER_EDGE: f32 = 7.0;
const BERTH: f32 = 220.0;
/// Width of the harbour front.
const QUAY: f32 = 84.0;

impl Pier {
    pub fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        let (a, b) = turn(x, y, self.angle);
        (self.x + a, self.y + b)
    }

    /// What can be walked on.
    pub fn decks(&self) -> [Deck; 2] {
        let (ux, uy) = turn(0.0, 1.0, self.angle);
        let deck = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let (x, y) = self.to_world((x0 + x1) * 0.5, (y0 + y1) * 0.5);
            Deck { x, y, ux, uy, half_len: (y1 - y0) * 0.5, half_w: (x1 - x0) * 0.5 }
        };
        let (h, e) = (self.w * 0.5, PIER_EDGE);
        [deck(-h + e, -PIER_ROOT, h - e, self.len + self.depth - e), deck(self.x0 + e, self.len + e, self.x1 - e, self.len + self.depth - e)]
    }

    pub fn corners(&self) -> [(f32, f32); 4] {
        let y = self.len + self.depth;
        [self.to_world(self.x0, -PIER_ROOT), self.to_world(self.x1, -PIER_ROOT), self.to_world(self.x1, y), self.to_world(self.x0, y)]
    }

    /// How far a place is from the harbour front, and from the pier's deck.
    pub fn how_near(&self, x: f32, y: f32) -> (f32, f32) {
        let front = self.quay.iter().map(|q| (q.0 - x).hypot(q.1 - y)).fold(f32::MAX, f32::min);
        let (u, v) = turn(x - self.x, y - self.y, -self.angle);
        let off = |x0: f32, y0: f32, x1: f32, y1: f32| (u - u.clamp(x0, x1)).hypot(v - v.clamp(y0, y1));
        let h = self.w * 0.5;
        (front, off(-h, 0.0, h, self.len).min(off(self.x0, self.len, self.x1, self.len + self.depth)))
    }

    fn on_quay(&self, x: f32, y: f32, margin: f32) -> bool {
        self.quay.iter().any(|q| (q.0 - x).hypot(q.1 - y) < QUAY * 0.5 + margin)
    }
}

/// An aeroplane left behind on the airfield. Its body is solid (a row of `Rock`s of kind `PLANE`); its wings are over the animals' heads.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Plane {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub size: f32,
    pub twin: bool,
    /// One wing off.
    pub broken: bool,
    pub paint: u8,
}

/// The `Rock::kind` of the parts of an aeroplane's body, which are not drawn as boulders.
pub const PLANE: u8 = 255;
/// The same for the pillars of the broken portal (every real boulder's kind is lower).
pub const PORTAL: u8 = 254;

/// The broken portal: a ruined stone arch in the jungle. `x, y` is between the feet of its two pillars; it faces south.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Portal {
    pub x: f32,
    pub y: f32,
}

impl Portal {
    /// Its height, from the top of the arch to the foot of the steps: three times the spy's (Jon).
    pub const TALL: f32 = 102.0;
    /// How much of that is above the feet of the pillars, as the picture has it.
    pub const ABOVE: f32 = 0.685;
    /// The widest body that walks through the arch; a wider one goes round the whole of it.
    const THROUGH: f32 = 13.0;

    /// What is solid: the pillars, the two blocks before them, and the console.
    pub fn body(&self) -> [(f32, f32, f32); 5] {
        [(-27.0, 0.0, 9.0), (27.0, 0.0, 9.0), (-27.0, 13.0, 6.5), (27.0, 13.0, 6.5), (42.0, 15.0, 5.0)].map(|(x, y, r)| (self.x + x, self.y + y, r))
    }

    /// The whole of it as one round thing, for a body `r` in radius that is too wide to go through.
    pub fn round(&self, r: f32) -> Option<(f32, f32, f32)> {
        (r > Portal::THROUGH).then_some((self.x + 2.0, self.y + 6.0, 43.0))
    }

    /// Whether a place is on its steps and rubble.
    fn on_it(&self, x: f32, y: f32, margin: f32) -> bool {
        ((x - self.x) / (56.0 + margin)).hypot((y - self.y - 4.0) / (30.0 + margin)) < 1.0
    }

    /// Whether the crown of a tree standing here would be drawn over it.
    pub fn under(&self, t: &crate::sim::Tree) -> bool {
        let (top, foot) = (self.y - Portal::TALL * Portal::ABOVE, self.y + Portal::TALL * (1.0 - Portal::ABOVE));
        (t.x - self.x).abs() < 54.0 + t.r * 1.3 && t.y + t.r * 1.5 > top && t.y - t.r * 1.8 < foot
    }

    /// Somewhere in the middle of the island, with a lot of leeway (Jon): any level piece of jungle within a wide oval round the middle of
    /// the land, away from the settlements. When there is none, the ground nearest to that, so that every island has one.
    fn place(t: &Terrain, out: &Ruins) -> Option<Portal> {
        let mut rng = Rng::new(t.seed as u64 * 53 + 2611);
        let (mx, my) = middle(t);
        let mut best: Option<(f32, Portal)> = None;
        for _ in 0..6000 {
            let (a, d) = (rng.range(0.0, std::f32::consts::TAU), rng.f().sqrt());
            let p = Portal { x: mx + a.cos() * d * WORLD_W * LEEWAY, y: my + a.sin() * d * WORLD_H * LEEWAY };
            let ring = |r: f32| (0..12).map(move |k| { let a = k as f32 * std::f32::consts::TAU / 12.0; (p.x + a.cos() * r, p.y + a.sin() * r) });
            if !dry(t, p.x, p.y) || !ring(60.0).chain(ring(120.0)).all(|q| dry(t, q.0, q.1)) || out.built_on(p.x, p.y, 160.0) {
                continue;
            }
            let jungle = ring(120.0).chain(ring(250.0)).chain(ring(400.0)).filter(|q| t.biome_at(q.0, q.1) == Biome::Jungle).count() as f32 / 36.0;
            let (lo, hi) = ring(60.0).chain(ring(120.0)).map(|q| t.elev_at(q.0, q.1)).fold((f32::MAX, f32::MIN), |(l, h), e| (l.min(e), h.max(e)));
            let steep = (hi - lo) * crate::terrain::HEIGHT_SCALE / 240.0;
            let near = out.settlements.iter().any(|s| (s.x - p.x).hypot(s.y - p.y) < s.hw.max(s.hh) + 500.0);
            let on = t.biome_at(p.x, p.y) == Biome::Jungle;
            // (the first that is good enough, so that it may be anywhere in the oval)
            if on && jungle > 0.9 && steep < LEVEL && !near {
                return Some(p);
            }
            let score = jungle + on as u8 as f32 - (steep - LEVEL).max(0.0) * 6.0 - near as u8 as f32 * 0.5;
            if best.map_or(true, |b| score > b.0) {
                best = Some((score, p));
            }
        }
        best.map(|b| b.1)
    }
}

/// How far from the middle of the land the portal may stand, as a share of the map's width and height; and how steep its ground may be.
const LEEWAY: f32 = 0.25;
const LEVEL: f32 = 0.05;

/// The middle of the land.
fn middle(t: &Terrain) -> (f32, f32) {
    let land = (0..t.elev.len()).filter(|&i| t.elev[i] >= SEA_LEVEL);
    let (n, x, y) = land.fold((0.0f64, 0.0f64, 0.0f64), |a, i| (a.0 + 1.0, a.1 + (i % crate::terrain::GRID_W) as f64, a.2 + (i / crate::terrain::GRID_W) as f64));
    (((x / n.max(1.0) + 0.5) as f32) * CELL_SIZE, ((y / n.max(1.0) + 0.5) as f32) * CELL_SIZE)
}

impl Plane {
    /// Whether its body lies across the line between two points.
    pub fn between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        let (a, b) = (turn(ax - self.x, ay - self.y, -self.angle), turn(bx - self.x, by - self.y, -self.angle));
        if (a.1 > 0.0) == (b.1 > 0.0) {
            return false;
        }
        let u = a.0 + (b.0 - a.0) * a.1 / (a.1 - b.1);
        u < 52.0 * self.size && u > -58.0 * self.size
    }

    /// The point to make for so as to get past it, if it lies in the way of something `r` in radius going from one point to
    /// another: round the nose or the tail, whichever is shorter.
    pub fn round(&self, x: f32, y: f32, gx: f32, gy: f32, r: f32) -> Option<(f32, f32)> {
        let w = 9.0 * self.size + r + 3.0;
        if (self.x - x).hypot(self.y - y) > 55.0 * self.size + w + 60.0 {
            return None;
        }
        let (c, g) = (turn(x - self.x, y - self.y, -self.angle), turn(gx - self.x, gy - self.y, -self.angle));
        let (nose, tail) = (53.0 * self.size, -58.0 * self.size);
        // (the part of the way within `w` of its long axis has to be clear of its length)
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        let dv = g.1 - c.1;
        if dv.abs() < 0.01 {
            if c.1.abs() >= w {
                return None;
            }
        } else {
            let (p, q) = ((-w - c.1) / dv, (w - c.1) / dv);
            (t0, t1) = (t0.max(p.min(q)), t1.min(p.max(q)));
        }
        if t0 >= t1 {
            return None;
        }
        let (p, q) = (c.0 + (g.0 - c.0) * t0, c.0 + (g.0 - c.0) * t1);
        if p.max(q) <= tail - r || p.min(q) >= nose + r {
            return None;
        }
        // (going to something right beside it, on the same side, needs no way round)
        if (c.1 > 0.0) == (g.1 > 0.0) && c.1.abs() > w * 0.8 && g.1.abs() > w * 0.5 {
            return None;
        }
        let (side, theirs) = (if c.1 >= 0.0 { 1.0 } else { -1.0 }, if g.1 >= 0.0 { 1.0 } else { -1.0 });
        [(nose, 1.0f32), (tail, -1.0)].into_iter().map(|(end, out)| {
            let past = (c.0 - end) * out;
            // to the corner on this side, and from there across to the side it is going to
            let to = if past > r * 0.7 { (end + out * (r + 14.0), theirs * w * 1.3) } else { (end + out * (r + 14.0), side * w * 1.05) };
            let cost = (to.0 - c.0).hypot(to.1 - c.1) + (g.0 - to.0).hypot(g.1 - to.1);
            (cost, to)
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| { let q = turn(b.1 .0, b.1 .1, self.angle); (self.x + q.0, self.y + q.1) })
    }

    /// The circles its body stops animals, shots and sight with: nose to tail, narrowing.
    pub fn body(&self) -> impl Iterator<Item = (f32, f32, f32)> + '_ {
        (0..9).map(move |i| {
            let u = 44.0 - i as f32 * 12.0;
            let (dx, dy) = turn(u * self.size, 0.0, self.angle);
            (self.x + dx, self.y + dy, (9.0 - i as f32 * 0.5) * self.size)
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Ruins {
    pub pools: Vec<Pool>,
    pub greens: Vec<(f32, f32, Green)>,
    pub settlements: Vec<Settlement>,
    pub buildings: Vec<Building>,
    pub roads: Vec<Road>,
    /// Length of road between settlements as first laid, and as it survives.
    pub laid: f32,
    pub left: f32,
    /// (saved after the rest, so that islands from before there were piers still load)
    #[serde(skip)]
    pub piers: Vec<Pier>,
    /// (and after those)
    #[serde(skip)]
    pub planes: Vec<Plane>,
    /// (and after those)
    #[serde(skip)]
    pub portal: Option<Portal>,
}

pub fn turn(x: f32, y: f32, a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (x * c - y * s, x * s + y * c)
}

// ---------------------------------------------------------------- one building

#[derive(Default)]
struct Plan {
    rooms: Vec<Room>,
    openings: Vec<Opening>,
}

impl Plan {
    fn room(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, kind: Use) -> usize {
        self.rooms.push(Room { x0, y0, x1, y1, kind });
        self.rooms.len() - 1
    }

    /// The wall two rooms share: (vertical, its line, from, to).
    fn shared(&self, a: usize, b: usize) -> Option<(bool, f32, f32, f32)> {
        let (p, q) = (&self.rooms[a], &self.rooms[b]);
        let same = |u: f32, v: f32| (u - v).abs() < 0.1;
        let ys = (p.y0.max(q.y0), p.y1.min(q.y1));
        let xs = (p.x0.max(q.x0), p.x1.min(q.x1));
        if ys.1 - ys.0 > 1.0 {
            if same(p.x1, q.x0) {
                return Some((true, p.x1, ys.0, ys.1));
            }
            if same(p.x0, q.x1) {
                return Some((true, p.x0, ys.0, ys.1));
            }
        }
        if xs.1 - xs.0 > 1.0 {
            if same(p.y1, q.y0) {
                return Some((false, p.y1, xs.0, xs.1));
            }
            if same(p.y0, q.y1) {
                return Some((false, p.y0, xs.0, xs.1));
            }
        }
        None
    }

    fn cut(&mut self, rng: &mut Rng, wall: (bool, f32, f32, f32), width: f32, breach: bool, a: usize, b: Option<usize>) -> bool {
        let (vertical, line, from, to) = wall;
        let room = width * 0.5 + 6.0;
        if to - from < room * 2.0 {
            return false;
        }
        for _ in 0..12 {
            let p = rng.range(from + room, to - room);
            let clear = self.openings.iter().all(|o| {
                let (l, q) = if o.vertical { (o.x, o.y) } else { (o.y, o.x) };
                o.vertical != vertical || (l - line).abs() > 0.1 || (q - p).abs() > (o.width + width) * 0.5 + 8.0
            });
            if clear {
                let (x, y) = if vertical { (line, p) } else { (p, line) };
                self.openings.push(Opening { x, y, vertical, width, breach, open: breach || rng.chance(OPEN), a, b });
                return true;
            }
        }
        false
    }

    fn join(&mut self, rng: &mut Rng, a: usize, b: usize, width: f32) -> bool {
        self.shared(a, b).map_or(false, |w| self.cut(rng, w, width, false, a, Some(b)))
    }

    /// The stretches of a room's four walls that face outdoors.
    fn outer(&self, a: usize) -> Vec<(bool, f32, f32, f32)> {
        let r = self.rooms[a];
        let mut out = Vec::new();
        for (vertical, line, from, to) in [(false, r.y1, r.x0, r.x1), (false, r.y0, r.x0, r.x1), (true, r.x0, r.y0, r.y1), (true, r.x1, r.y0, r.y1)] {
            let mut free = vec![(from, to)];
            for b in (0..self.rooms.len()).filter(|&b| b != a) {
                if let Some((v, l, f, t)) = self.shared(a, b) {
                    if v == vertical && (l - line).abs() < 0.1 {
                        free = minus(&free, f, t);
                    }
                }
            }
            out.extend(free.into_iter().filter(|s| s.1 - s.0 > 10.0).map(|s| (vertical, line, s.0, s.1)));
        }
        out
    }

    /// A way outdoors, by the front (+y) if asked and possible.
    fn exit(&mut self, rng: &mut Rng, a: usize, width: f32, front: bool, breach: bool) -> bool {
        let mut walls = self.outer(a);
        if front {
            let y1 = self.rooms[a].y1;
            walls.retain(|w| !w.0 && (w.1 - y1).abs() < 0.1);
        }
        walls.retain(|w| w.3 - w.2 >= width + 12.0);
        for _ in 0..walls.len() * 2 {
            let w = walls[rng.below(walls.len())];
            if self.cut(rng, w, width, breach, a, None) {
                return true;
            }
        }
        false
    }

    /// Cuts a rectangle into about `n` rooms and joins them all up, with the odd extra door to make a loop.
    fn divide(&mut self, rng: &mut Rng, rect: (f32, f32, f32, f32), n: usize, min: f32, kind: Use, door: f32) -> Vec<usize> {
        let mut parts = vec![rect];
        let mut guard = 0;
        while parts.len() < n && guard < 40 {
            guard += 1;
            let k = (0..parts.len()).max_by(|&a, &b| {
                let s = |r: &(f32, f32, f32, f32)| (r.2 - r.0) * (r.3 - r.1);
                s(&parts[a]).total_cmp(&s(&parts[b]))
            });
            let Some(k) = k else { break };
            let r = parts[k];
            let (w, h) = (r.2 - r.0, r.3 - r.1);
            let across = w > h * rng.range(0.8, 1.25);
            if (if across { w } else { h }) < min * 2.0 {
                break;
            }
            let f = rng.range(0.36, 0.64);
            parts.swap_remove(k);
            if across {
                let c = (r.0 + w * f).clamp(r.0 + min, r.2 - min);
                parts.push((r.0, r.1, c, r.3));
                parts.push((c, r.1, r.2, r.3));
            } else {
                let c = (r.1 + h * f).clamp(r.1 + min, r.3 - min);
                parts.push((r.0, r.1, r.2, c));
                parts.push((r.0, c, r.2, r.3));
            }
        }
        let ids: Vec<usize> = parts.iter().map(|r| self.room(r.0, r.1, r.2, r.3, kind)).collect();
        let mut done = vec![ids[0]];
        let mut left: Vec<usize> = ids[1..].to_vec();
        while !left.is_empty() {
            let mut pairs = Vec::new();
            for &a in &done {
                for &b in &left {
                    if self.shared(a, b).map_or(false, |w| w.3 - w.2 >= door + 12.0) {
                        pairs.push((a, b));
                    }
                }
            }
            if pairs.is_empty() {
                break;
            }
            let (a, b) = pairs[rng.below(pairs.len())];
            self.join(rng, a, b, door);
            done.push(b);
            left.retain(|&x| x != b);
        }
        for i in 0..ids.len() {
            for j in i + 1..ids.len() {
                let joined = self.openings.iter().any(|o| (o.a == ids[i] && o.b == Some(ids[j])) || (o.a == ids[j] && o.b == Some(ids[i])));
                if !joined && rng.chance(0.25) {
                    self.join(rng, ids[i], ids[j], door);
                }
            }
        }
        ids
    }

    /// A row of rooms of uneven width, each opening on the corridor `onto`.
    fn row(&mut self, rng: &mut Rng, rect: (f32, f32, f32, f32), along_x: bool, n: usize, kinds: &[Use], onto: usize) -> Vec<usize> {
        let mut sizes: Vec<f32> = (0..n).map(|_| rng.range(0.7, 1.35)).collect();
        let sum: f32 = sizes.iter().sum();
        let len = if along_x { rect.2 - rect.0 } else { rect.3 - rect.1 };
        for s in sizes.iter_mut() {
            *s *= len / sum;
        }
        let mut at = if along_x { rect.0 } else { rect.1 };
        let end = if along_x { rect.2 } else { rect.3 };
        let mut ids = Vec::new();
        for (i, s) in sizes.iter().enumerate() {
            let to = if i + 1 == n { end } else { at + s };
            let k = kinds[rng.below(kinds.len())];
            let id = if along_x { self.room(at, rect.1, to, rect.3, k) } else { self.room(rect.0, at, rect.2, to, k) };
            let door = if rng.chance(0.3) { DOOR_M } else { DOOR_S };
            self.join(rng, onto, id, door);
            if let Some(&p) = ids.last() {
                if rng.chance(0.2) {
                    self.join(rng, p, id, DOOR_S);
                }
            }
            ids.push(id);
            at = to;
        }
        ids
    }

    /// Clinics, schools, hotels, hospitals: a front range of rooms and a corridor, with none, one or two wings
    /// running back from it (a bar, an L or a U round a yard).
    fn institution(&mut self, rng: &mut Rng, w: f32, h: f32, wings: usize, kinds: &[Use], room_len: f32) {
        let corr = rng.range(38.0, 46.0);
        let depth = rng.range(72.0, 90.0);
        let (hw, hh) = (w * 0.5, h * 0.5);
        let n = |l: f32| ((l / room_len).round() as usize).max(1);
        let cy1 = hh - depth;
        let cy0 = cy1 - corr;
        let main = self.room(-hw, cy0, hw, cy1, Use::Corridor);
        // the front range, with the lobby somewhere along it
        let lobby_w = rng.range(80.0, 110.0);
        let lx = rng.range(-hw + 60.0, hw - 60.0 - lobby_w);
        let lobby = self.room(lx, cy1, lx + lobby_w, hh, Use::Hall);
        self.join(rng, main, lobby, DOOR_L);
        self.exit(rng, lobby, DOOR_L, true, false);
        self.row(rng, (-hw, cy1, lx, hh), true, n(lx + hw), kinds, main);
        self.row(rng, (lx + lobby_w, cy1, hw, hh), true, n(hw - lx - lobby_w), kinds, main);
        self.exit(rng, main, DOOR_M, false, false);
        self.exit(rng, main, DOOR_M, false, false);
        let back = cy0 + hh;
        if wings == 0 {
            self.row(rng, (-hw, -hh, hw, cy0), true, n(w), kinds, main);
            return;
        }
        let ww = depth * 2.0 + corr;
        let left = rng.chance(0.5);
        for k in 0..wings {
            let x0 = if (k == 0) == left { -hw } else { hw - ww };
            // one wing may be a single great hall instead (assembly hall, ballroom, canteen)
            if k == 1 && rng.chance(0.45) || wings == 1 && rng.chance(0.2) {
                let hall = self.room(x0, -hh, x0 + ww, cy0, Use::Hall);
                self.join(rng, main, hall, DOOR_L);
                self.exit(rng, hall, DOOR_L, false, false);
                continue;
            }
            let c = self.room(x0 + depth, -hh, x0 + depth + corr, cy0, Use::Corridor);
            self.join(rng, main, c, DOOR_M.min(corr - 13.0));
            self.exit(rng, c, DOOR_M.min(corr - 13.0), false, false);
            self.row(rng, (x0, -hh, x0 + depth, cy0), false, n(back), kinds, c);
            self.row(rng, (x0 + depth + corr, -hh, x0 + ww, cy0), false, n(back), kinds, c);
        }
    }
}

/// `spans` with from..to taken out.
fn minus(spans: &[(f32, f32)], from: f32, to: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for &(a, b) in spans {
        if to <= a || from >= b {
            out.push((a, b));
            continue;
        }
        if from > a {
            out.push((a, from));
        }
        if to < b {
            out.push((to, b));
        }
    }
    out
}

fn design(rng: &mut Rng, kind: Kind) -> Building {
    let mut p = Plan::default();
    let (w, h);
    // the smallest way in that suits what the building is for
    let mut main_door = DOOR_S;
    match kind {
        Kind::Shack => {
            w = rng.range(64.0, 112.0);
            h = rng.range(56.0, 84.0);
            let n = if w > 96.0 { 2 } else { 1 };
            let ids = p.divide(rng, (-w / 2.0, -h / 2.0, w / 2.0, h / 2.0), n, 40.0, Use::Room, DOOR_S);
            p.exit(rng, ids[0], DOOR_S, false, false);
        }
        Kind::House => {
            w = rng.range(120.0, 190.0);
            h = rng.range(92.0, 138.0);
            let n = 2 + rng.below(4);
            let ids = p.divide(rng, (-w / 2.0, -h / 2.0, w / 2.0, h / 2.0), n, 44.0, Use::Room, DOOR_S);
            let front = ids.iter().copied().find(|&i| p.rooms[i].y1 > h / 2.0 - 1.0).unwrap_or(ids[0]);
            p.exit(rng, front, DOOR_S, true, false);
            if rng.chance(0.65) {
                let back = ids[rng.below(ids.len())];
                p.exit(rng, back, DOOR_S, false, false);
            }
        }
        Kind::Shop => {
            main_door = DOOR_M;
            w = rng.range(130.0, 200.0);
            h = rng.range(120.0, 150.0);
            let y = h / 2.0 - h * rng.range(0.52, 0.62);
            let shop = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Store);
            let n = 1 + rng.below(3);
            let back = p.divide(rng, (-w / 2.0, -h / 2.0, w / 2.0, y), n, 44.0, Use::Office, DOOR_S);
            for &b in back.iter().take(2) {
                p.join(rng, shop, b, DOOR_S);
            }
            p.exit(rng, shop, DOOR_M, true, false);
            p.exit(rng, back[0], DOOR_S, false, false);
        }
        Kind::Garage => {
            main_door = DOOR_L;
            w = rng.range(170.0, 250.0);
            h = rng.range(120.0, 150.0);
            let ox = w / 2.0 - rng.range(52.0, 66.0);
            let bay = p.room(-w / 2.0, -h / 2.0, ox, h / 2.0, Use::Hall);
            let office = p.room(ox, -h / 2.0, w / 2.0, h / 2.0, Use::Office);
            p.join(rng, bay, office, DOOR_S);
            p.exit(rng, bay, DOOR_L, true, false);
            p.exit(rng, bay, DOOR_L, true, false);
            p.exit(rng, office, DOOR_S, false, false);
        }
        Kind::Barn => {
            main_door = DOOR_L;
            w = rng.range(150.0, 220.0);
            h = rng.range(110.0, 140.0);
            let barn = p.room(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0, Use::Store);
            p.exit(rng, barn, DOOR_L, true, false);
            p.exit(rng, barn, DOOR_L, false, false);
        }
        Kind::Chapel => {
            main_door = DOOR_M;
            w = rng.range(100.0, 124.0);
            h = rng.range(190.0, 240.0);
            let y = -h / 2.0 + rng.range(48.0, 58.0);
            let nave = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Hall);
            let c = rng.range(-6.0, 6.0);
            let a = p.room(-w / 2.0, -h / 2.0, c, y, Use::Office);
            let b = p.room(c, -h / 2.0, w / 2.0, y, Use::Office);
            p.join(rng, nave, a, DOOR_S);
            p.join(rng, nave, b, DOOR_S);
            p.exit(rng, nave, DOOR_M, true, false);
            let vestry = if rng.chance(0.5) { a } else { b };
            p.exit(rng, vestry, DOOR_S, false, false);
        }
        Kind::Market => {
            main_door = DOOR_L;
            w = rng.range(300.0, 390.0);
            h = rng.range(230.0, 280.0);
            let y = -h / 2.0 + rng.range(60.0, 78.0);
            let floor = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Store);
            p.exit(rng, floor, DOOR_L, true, false);
            p.exit(rng, floor, DOOR_L, true, false);
            let n = 3 + rng.below(3);
            let rooms = p.row(rng, (-w / 2.0, -h / 2.0, w / 2.0, y), true, n, &[Use::Office, Use::Store, Use::Room], floor);
            p.exit(rng, rooms[0], DOOR_M, false, false);
        }
        Kind::Clinic => {
            main_door = DOOR_M;
            w = rng.range(290.0, 340.0);
            h = rng.range(196.0, 216.0);
            p.institution(rng, w, h, 0, &[Use::Ward, Use::Office, Use::Store], 105.0);
        }
        Kind::School => {
            main_door = DOOR_M;
            let wings = rng.below(3);
            w = rng.range(520.0, 640.0);
            h = if wings == 0 { rng.range(210.0, 230.0) } else { rng.range(350.0, 420.0) };
            p.institution(rng, w, h, wings, &[Use::Class, Use::Class, Use::Class, Use::Office], 115.0);
        }
        Kind::Hotel => {
            main_door = DOOR_M;
            let wings = 1 + rng.below(2);
            w = rng.range(500.0, 620.0);
            h = rng.range(360.0, 440.0);
            p.institution(rng, w, h, wings, &[Use::Room], 68.0);
        }
        Kind::Hospital => {
            main_door = DOOR_M;
            w = rng.range(560.0, 680.0);
            h = rng.range(390.0, 450.0);
            p.institution(rng, w, h, 2, &[Use::Ward, Use::Ward, Use::Office, Use::Store], 88.0);
        }
        Kind::Warehouse => {
            main_door = DOOR_XL;
            w = rng.range(320.0, 460.0);
            h = rng.range(210.0, 270.0);
            let left = rng.chance(0.5);
            let oy = rng.range(-0.1, 0.1) * h;
            let ow = rng.range(62.0, 80.0);
            let hall_x = if left { (-w / 2.0 + ow, w / 2.0) } else { (-w / 2.0, w / 2.0 - ow) };
            let hall = p.room(hall_x.0, -h / 2.0, hall_x.1, h / 2.0, Use::Store);
            let ox = if left { (-w / 2.0, -w / 2.0 + ow) } else { (w / 2.0 - ow, w / 2.0) };
            let a = p.room(ox.0, -h / 2.0, ox.1, oy, Use::Office);
            let b = p.room(ox.0, oy, ox.1, h / 2.0, Use::Office);
            p.join(rng, hall, a, DOOR_S);
            p.join(rng, hall, b, DOOR_S);
            p.join(rng, a, b, DOOR_S);
            p.exit(rng, b, DOOR_S, true, false);
            p.exit(rng, hall, DOOR_XL, true, false);
            p.exit(rng, hall, DOOR_XL, false, false);
        }
        Kind::Factory => {
            main_door = DOOR_XL;
            w = rng.range(600.0, 780.0);
            h = rng.range(380.0, 460.0);
            let (hw, hh) = (w / 2.0, h / 2.0);
            let bay = rng.range(0.24, 0.34) * w;
            let depth = rng.range(70.0, 84.0);
            let corr = rng.range(34.0, 40.0);
            // offices at the back behind a passage, the loading bay at one end, the works in the middle
            let bx = if rng.chance(0.5) { -hw + bay } else { hw - bay };
            let y = -hh + depth + corr;
            let (works, load) = if bx < 0.0 {
                (p.room(bx, y, hw, hh, Use::Hall), p.room(-hw, -hh, bx, hh, Use::Store))
            } else {
                (p.room(-hw, y, bx, hh, Use::Hall), p.room(bx, -hh, hw, hh, Use::Store))
            };
            let ox = if bx < 0.0 { (bx, hw) } else { (-hw, bx) };
            let pass = p.room(ox.0, -hh + depth, ox.1, y, Use::Corridor);
            let n = 4 + rng.below(3);
            let offices = p.row(rng, (ox.0, -hh, ox.1, -hh + depth), true, n, &[Use::Office, Use::Office, Use::Store], pass);
            p.join(rng, works, load, DOOR_XL);
            p.join(rng, works, pass, DOOR_M);
            p.join(rng, works, pass, DOOR_M);
            p.join(rng, load, pass, DOOR_S.min(corr - 13.0));
            p.exit(rng, works, DOOR_XL, true, false);
            p.exit(rng, load, DOOR_XL, true, false);
            p.exit(rng, load, DOOR_XL, false, false);
            let last = offices[rng.below(n)];
            p.exit(rng, last, DOOR_S, false, false);
        }
        Kind::DryDock => {
            // the seaward end is the front
            main_door = DOOR_XL;
            w = rng.range(330.0, 400.0);
            h = rng.range(560.0, 680.0);
            let (hw, hh) = (w / 2.0, h / 2.0);
            let sx = hw - rng.range(76.0, 92.0);
            let shed = p.room(-hw, -hh, sx, hh, Use::Basin);
            // the sea gate has gone: a great gap across the front
            p.openings.push(Opening { x: (sx - hw) * 0.5, y: hh, vertical: false, width: (sx + hw) * 0.6, breach: true, open: true, a: shed, b: None });
            let n = 3 + rng.below(3);
            let shops = p.row(rng, (sx, -hh, hw, hh), false, n, &[Use::Store, Use::Office], shed);
            p.exit(rng, shed, DOOR_XL, false, false);
            p.exit(rng, shops[0], DOOR_M, false, false);
        }
        // (the harbour's own buildings all face the sea)
        Kind::HarbourOffice => {
            w = rng.range(170.0, 220.0);
            h = rng.range(110.0, 140.0);
            // a counter hall along the front, offices behind
            let y = h / 2.0 - rng.range(48.0, 58.0);
            let hall = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Hall);
            let n = 2 + rng.below(2);
            let back = p.row(rng, (-w / 2.0, -h / 2.0, w / 2.0, y), true, n, &[Use::Office, Use::Store, Use::Office], hall);
            p.exit(rng, hall, DOOR_M, true, false);
            p.exit(rng, back[0], DOOR_S, false, false);
        }
        Kind::BoatShed => {
            main_door = DOOR_L;
            w = rng.range(190.0, 240.0);
            h = rng.range(220.0, 280.0);
            // one long hall open to the slip, a workshop down the side
            let sx = w / 2.0 - rng.range(58.0, 70.0);
            let hall = p.room(-w / 2.0, -h / 2.0, sx, h / 2.0, Use::Hall);
            p.openings.push(Opening { x: (sx - w / 2.0) * 0.5, y: h / 2.0, vertical: false, width: (sx + w / 2.0) * 0.7, breach: true, open: true, a: hall, b: None });
            let shops = p.row(rng, (sx, -h / 2.0, w / 2.0, h / 2.0), false, 2, &[Use::Store], hall);
            p.exit(rng, shops[0], DOOR_S, false, false);
        }
        Kind::FishMarket => {
            main_door = DOOR_L;
            w = rng.range(280.0, 340.0);
            h = rng.range(170.0, 210.0);
            let y = -h / 2.0 + rng.range(54.0, 66.0);
            let floor = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Hall);
            for _ in 0..3 {
                p.exit(rng, floor, DOOR_L, true, false);
            }
            // cold stores along the back
            let n = 3 + rng.below(2);
            let cold = p.row(rng, (-w / 2.0, -h / 2.0, w / 2.0, y), true, n, &[Use::Store, Use::Store, Use::Office], floor);
            p.exit(rng, cold[n - 1], DOOR_M, false, false);
        }
        Kind::Terminal => {
            main_door = DOOR_L;
            w = rng.range(360.0, 460.0);
            h = rng.range(170.0, 205.0);
            // a waiting hall along the apron, the check-in, baggage and offices behind
            let y = -h / 2.0 + rng.range(62.0, 76.0);
            let hall = p.room(-w / 2.0, y, w / 2.0, h / 2.0, Use::Hall);
            p.exit(rng, hall, DOOR_L, true, false);
            p.exit(rng, hall, DOOR_L, true, false);
            let n = 4 + rng.below(3);
            let back = p.row(rng, (-w / 2.0, -h / 2.0, w / 2.0, y), true, n, &[Use::Office, Use::Store, Use::Office, Use::Room], hall);
            p.exit(rng, back[n / 2], DOOR_M, false, false);
            p.exit(rng, back[0], DOOR_S, false, false);
        }
        Kind::Hangar => {
            main_door = DOOR_XL;
            w = rng.range(230.0, 310.0);
            h = rng.range(190.0, 250.0);
            // the great doors were left open; stores down one side in the bigger ones
            let sx = if rng.chance(0.6) { w / 2.0 - rng.range(52.0, 62.0) } else { w / 2.0 };
            let hall = p.room(-w / 2.0, -h / 2.0, sx, h / 2.0, Use::Hall);
            p.openings.push(Opening { x: (sx - w / 2.0) * 0.5, y: h / 2.0, vertical: false, width: (sx + w / 2.0) * 0.74, breach: true, open: true, a: hall, b: None });
            if sx < w / 2.0 {
                let n = 2 + rng.below(2);
                p.row(rng, (sx, -h / 2.0, w / 2.0, h / 2.0), false, n, &[Use::Store, Use::Office], hall);
            }
            p.exit(rng, hall, DOOR_M, false, false);
        }
        Kind::ControlTower => {
            w = rng.range(92.0, 108.0);
            h = rng.range(92.0, 108.0);
            let ids = p.divide(rng, (-w / 2.0, -h / 2.0, w / 2.0, h / 2.0), 2, 42.0, Use::Office, DOOR_S);
            p.exit(rng, ids[0], DOOR_S, false, false);
        }
        Kind::NetStore => {
            w = rng.range(70.0, 92.0);
            h = rng.range(84.0, 110.0);
            let all = p.room(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0, Use::Store);
            p.exit(rng, all, DOOR_M, true, false);
            p.exit(rng, all, DOOR_S, false, false);
        }
    }
    // Weather and time: holes in the walls, more of them in bigger buildings.
    let tries = 1 + (w * h / 45000.0) as usize;
    for _ in 0..tries {
        if rng.chance(0.35) {
            let a = rng.below(p.rooms.len());
            let width = rng.range(22.0, 40.0);
            p.exit(rng, a, width, false, true);
        }
    }
    // Every building can be entered by what it was built for: if all its proper doors are shut, a wall is down.
    let way_in = |p: &Plan| p.openings.iter().any(|o| o.b.is_none() && o.open && o.width >= main_door);
    if !way_in(&p) {
        let mut ids: Vec<usize> = p.openings.iter().filter(|o| o.b.is_none() && o.width >= main_door).map(|o| o.a).collect();
        ids.extend(0..p.rooms.len());
        for a in ids {
            if p.exit(rng, a, main_door + 4.0, false, true) {
                break;
            }
        }
    }
    // Great halls always have a second way out.
    for a in 0..p.rooms.len() {
        if matches!(p.rooms[a].kind, Use::Hall | Use::Basin | Use::Store) && p.rooms[a].w() * p.rooms[a].h() > 14000.0 {
            let ways = p.openings.iter().filter(|o| o.open && (o.a == a || o.b == Some(a))).count();
            for _ in ways..2 {
                let width = rng.range(30.0, 52.0);
                p.exit(rng, a, width, false, true);
            }
        }
    }
    Building { kind, x: 0.0, y: 0.0, angle: 0.0, w, h, rooms: p.rooms, openings: p.openings }
}

impl Building {
    pub fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        let (a, b) = turn(x, y, self.angle);
        (self.x + a, self.y + b)
    }

    pub fn to_local(&self, x: f32, y: f32) -> (f32, f32) {
        turn(x - self.x, y - self.y, -self.angle)
    }

    pub fn covers(&self, x: f32, y: f32, margin: f32) -> bool {
        let (a, b) = self.to_local(x, y);
        self.rooms.iter().any(|r| a > r.x0 - margin && a < r.x1 + margin && b > r.y0 - margin && b < r.y1 + margin)
    }

    /// The walls left standing: (x0, y0, x1, y1) in the building's frame.
    pub fn walls(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut lines: HashMap<(bool, i32), Vec<(f32, f32)>> = HashMap::new();
        for r in &self.rooms {
            for (v, l, f, t) in [(false, r.y0, r.x0, r.x1), (false, r.y1, r.x0, r.x1), (true, r.x0, r.y0, r.y1), (true, r.x1, r.y0, r.y1)] {
                lines.entry((v, (l * 10.0).round() as i32)).or_default().push((f, t));
            }
        }
        let mut out = Vec::new();
        let mut lines: Vec<_> = lines.into_iter().collect();
        lines.sort_by_key(|l| l.0);
        for ((v, l), mut s) in lines {
            s.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut spans: Vec<(f32, f32)> = Vec::new();
            for (f, t) in s {
                match spans.last_mut() {
                    Some(p) if f <= p.1 + 0.1 => p.1 = p.1.max(t),
                    _ => spans.push((f, t)),
                }
            }
            for o in self.openings.iter().filter(|o| o.vertical == v) {
                let (line, p) = if v { (o.x, o.y) } else { (o.y, o.x) };
                if ((line * 10.0).round() as i32 - l).abs() <= 1 {
                    // (cut back by half a wall's thickness, so that the gap is the full width)
                    spans = minus(&spans, p - o.width * 0.5 - 3.0, p + o.width * 0.5 + 3.0);
                }
            }
            let l = l as f32 / 10.0;
            out.extend(spans.into_iter().map(|(f, t)| if v { (l, f, l, t) } else { (f, l, t, l) }));
        }
        out
    }

    /// The windows in these `walls()`. They follow from the building and where it stands, so they need no place in a
    /// save, and an island saved before there were windows has them too.
    pub fn windows(&self, walls: &[(f32, f32, f32, f32)]) -> Vec<Window> {
        let mut rng = Rng::new((self.x.to_bits() as u64) << 32 ^ self.y.to_bits() as u64 ^ 0x57ab);
        let room = |x: f32, y: f32| self.rooms.iter().find(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1).map(|r| r.kind);
        let mut out = Vec::new();
        for (wall, &(x0, y0, x1, y1)) in walls.iter().enumerate() {
            let vertical = x0 == x1;
            let (line, from, to) = if vertical { (x0, y0, y1) } else { (y0, x0, x1) };
            // one piece of wall at a time, between the corners of the rooms along it
            let mut cuts = vec![from, to];
            for r in &self.rooms {
                let (l, e) = if vertical { ([r.x0, r.x1], [r.y0, r.y1]) } else { ([r.y0, r.y1], [r.x0, r.x1]) };
                if l.iter().any(|l| (l - line).abs() < 0.2) {
                    cuts.extend(e.into_iter().filter(|&e| e > from && e < to));
                }
            }
            cuts.sort_by(f32::total_cmp);
            for c in cuts.windows(2) {
                let (len, mid) = (c[1] - c[0], (c[0] + c[1]) * 0.5);
                if len < WINDOW.0 + 16.0 {
                    continue;
                }
                let side = |k: f32| if vertical { room(line + k, mid) } else { room(mid, line + k) };
                let (lo, hi) = (side(-2.0), side(2.0));
                let chance = match (lo, hi) {
                    (None, None) | (Some(Use::Basin), _) | (_, Some(Use::Basin)) => 0.0,
                    (Some(k), None) | (None, Some(k)) => match k {
                        Use::Store => 0.25,
                        _ if self.kind == Kind::Shack || self.kind == Kind::Barn => 0.4,
                        _ if self.kind == Kind::Warehouse => 0.25,
                        _ => 0.7,
                    },
                    // (indoors: onto corridors, mostly)
                    (Some(a), Some(b)) => match (a == Use::Corridor, b == Use::Corridor) {
                        _ if a == Use::Store || b == Use::Store => 0.1,
                        (true, false) | (false, true) => 0.45,
                        _ => 0.2,
                    },
                };
                let n = ((len / 75.0) as usize).max(1);
                for k in 0..n {
                    if !rng.chance(chance) {
                        continue;
                    }
                    let width = rng.range(WINDOW.0, WINDOW.1).min(len / n as f32 - 16.0);
                    let p = c[0] + len * (k as f32 + 0.5) / n as f32;
                    let (x, y) = if vertical { (line, p) } else { (p, line) };
                    out.push(Window { wall, x, y, vertical, width, out: if hi.is_none() { 1 } else if lo.is_none() { -1 } else { 0 } });
                }
            }
        }
        out
    }

    /// Which rooms an animal of this body radius can walk to from outdoors, as the doors stand.
    pub fn reachable(&self, radius: f32) -> Vec<bool> {
        let mut seen = vec![false; self.rooms.len()];
        let fits = |o: &&Opening| o.open && o.width >= radius * 2.0;
        loop {
            let mut grew = false;
            for o in self.openings.iter().filter(fits) {
                let from = o.b.map_or(true, |b| seen[b]);
                if from && !seen[o.a] {
                    seen[o.a] = true;
                    grew = true;
                }
                if let Some(b) = o.b {
                    if seen[o.a] && !seen[b] {
                        seen[b] = true;
                        grew = true;
                    }
                }
            }
            if !grew {
                return seen;
            }
        }
    }

    pub fn corners(&self, margin: f32) -> [(f32, f32); 4] {
        let (w, h) = (self.w * 0.5 + margin, self.h * 0.5 + margin);
        [self.to_world(-w, -h), self.to_world(w, -h), self.to_world(w, h), self.to_world(-w, h)]
    }

    /// Whether two buildings' ground plans (grown by `margin` each) overlap.
    pub fn overlaps(&self, o: &Building, margin: f32) -> bool {
        let reach = (self.w + self.h + o.w + o.h) * 0.5 + margin * 3.0;
        if (self.x - o.x).abs() > reach || (self.y - o.y).abs() > reach {
            return false;
        }
        let (a, b) = (self.corners(margin), o.corners(margin));
        for ang in [self.angle, self.angle + FRAC_PI_2, o.angle, o.angle + FRAC_PI_2] {
            let (s, c) = ang.sin_cos();
            let span = |p: &[(f32, f32); 4]| p.iter().map(|q| q.0 * c + q.1 * s).fold((f32::MAX, f32::MIN), |m, v| (m.0.min(v), m.1.max(v)));
            let (u, v) = (span(&a), span(&b));
            if u.1 <= v.0 || v.1 <= u.0 {
                return false;
            }
        }
        true
    }
}

// ---------------------------------------------------------------- the island

fn dry(t: &Terrain, x: f32, y: f32) -> bool {
    x > 100.0 && y > 100.0 && x < WORLD_W - 100.0 && y < WORLD_H - 100.0 && t.is_land(x, y) && t.water_at(x, y) == Water::None && t.elev_at(x, y) > SEA_LEVEL + 0.008
}

/// Dry ground, level enough to have been built on.
fn buildable(t: &Terrain, b: &Building) -> bool {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    let nx = (b.w / 40.0).ceil() as i32;
    let ny = (b.h / 40.0).ceil() as i32;
    for i in 0..=nx {
        for j in 0..=ny {
            let (x, y) = b.to_world((i as f32 / nx as f32 - 0.5) * (b.w + 20.0), (j as f32 / ny as f32 - 0.5) * (b.h + 20.0));
            if !dry(t, x, y) {
                return false;
            }
            let e = t.elev_at(x, y);
            lo = lo.min(e);
            hi = hi.max(e);
        }
    }
    b.corners(0.0).iter().all(|c| dry(t, c.0, c.1)) && hi - lo < 0.05 + (b.w + b.h) * 0.00006
}

struct Maker<'a> {
    t: &'a Terrain,
    rng: Rng,
    out: Ruins,
}

type Rect4 = (f32, f32, f32, f32);

impl Maker<'_> {
    fn put(&mut self, mut b: Building, x: f32, y: f32, angle: f32, gap: f32) -> bool {
        b.x = x;
        b.y = y;
        b.angle = angle;
        if self.out.piers.iter().any(|p| p.quay.iter().any(|q| b.covers(q.0, q.1, QUAY * 0.5 + 4.0))) {
            return false;
        }
        if !buildable(self.t, &b) || self.out.buildings.iter().any(|o| o.overlaps(&b, gap * 0.5)) {
            return false;
        }
        self.out.buildings.push(b);
        true
    }

    /// The best of many random spots for a settlement of this size: (x, y, angle, score).
    fn find_site(&mut self, hw: f32, hh: f32, tries: usize, ok: &dyn Fn(f32, f32) -> bool, port: bool) -> Option<(f32, f32, f32)> {
        let mut best: Option<(f32, (f32, f32, f32))> = None;
        for _ in 0..tries {
            let x = self.rng.range(1200.0, WORLD_W - 1200.0);
            let y = self.rng.range(1200.0, WORLD_H - 1200.0);
            let angle = self.rng.range(-FRAC_PI_2, FRAC_PI_2);
            if !dry(self.t, x, y) || !ok(x, y) {
                continue;
            }
            let (mut land, mut sea, mut n, mut sum, mut sq) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for i in -5..=5 {
                for j in -5..=5 {
                    let (dx, dy) = turn(i as f32 / 5.0 * hw, j as f32 / 5.0 * hh, angle);
                    let e = self.t.elev_at((x + dx).clamp(0.0, WORLD_W), (y + dy).clamp(0.0, WORLD_H));
                    n += 1.0;
                    if dry(self.t, x + dx, y + dy) {
                        land += 1.0;
                        sum += e;
                        sq += e * e;
                    } else if e < SEA_LEVEL {
                        sea += 1.0;
                    }
                }
            }
            let mean: f32 = sum / land;
            let rough = (sq / land - mean * mean).max(0.0).sqrt();
            let mut score = land / n - rough * 5.0 - (mean - 0.5).max(0.0) * 3.0 + self.rng.range(0.0, 0.08);
            // people settle by fresh water
            let mut near = 0.0;
            for i in 0..16 {
                let a = i as f32 * PI / 8.0;
                for k in [0.7, 1.15] {
                    let (px, py) = (x + a.cos() * hw * k, y + a.sin() * hw * k);
                    if px > 0.0 && py > 0.0 && px < WORLD_W && py < WORLD_H && matches!(self.t.water_at(px, py), Water::River | Water::Lake) {
                        near += 1.0;
                    }
                }
            }
            score += f32::min(near, 3.0) * 0.05;
            if port {
                // a town with one side on the sea
                let s: f32 = sea / n;
                score += if s > 0.03 && s < 0.17 { 0.35 + s } else { 0.0 };
            }
            if best.map_or(true, |b| score > b.0) {
                best = Some((score, (x, y, angle)));
            }
        }
        best.map(|b| b.1)
    }

    /// Lays a town out, and again somewhere else if the ground left it too small (keeping the biggest).
    fn town(&mut self, port: bool) {
        let mut best: Option<Ruins> = None;
        for _ in 0..5 {
            let before = self.out.clone();
            self.lay_town(port);
            let n = self.out.buildings.len();
            let done = n - before.buildings.len() >= 55;
            let tried = std::mem::replace(&mut self.out, before);
            if best.as_ref().map_or(true, |b| n > b.buildings.len()) {
                best = Some(tried);
            }
            if done {
                break;
            }
        }
        if let Some(b) = best {
            self.out = b;
        }
    }

    fn lay_town(&mut self, port: bool) {
        let hw = self.rng.range(1150.0, 1500.0);
        let hh = self.rng.range(850.0, 1120.0);
        let others: Vec<(f32, f32)> = self.out.settlements.iter().map(|s| (s.x, s.y)).collect();
        let far = move |d: f32| {
            let o = others.clone();
            move |x: f32, y: f32| o.iter().all(|p| (p.0 - x).hypot(p.1 - y) > d)
        };
        let site = self.find_site(hw, hh, 700, &far(8500.0 * AREA.sqrt()), port).or_else(|| self.find_site(hw, hh, 700, &far(5000.0 * AREA.sqrt()), port));
        let Some((x, y, angle)) = site else { return };
        let at = |u: f32, v: f32| {
            let (a, b) = turn(u, v, angle);
            (x + a, y + b)
        };

        // Streets split the ground again and again, wide ones first, leaving blocks between them.
        let mut blocks: Vec<Rect4> = Vec::new();
        let mut streets: Vec<(Rect4, f32)> = Vec::new();
        // (one or two blocks are left whole, for the factory and the like)
        let mut whole = if port { 1 } else { 2 };
        let mut todo = vec![((-hw, -hh, hw, hh), 0)];
        while let Some((r, depth)) = todo.pop() {
            let (w, h) = (r.2 - r.0, r.3 - r.1);
            let long = w.max(h);
            let big_enough = long < 860.0 && w.min(h) > 400.0 && self.rng.chance(0.30);
            let yard = whole > 0 && long < 1250.0 && long > 840.0 && w.min(h) > 500.0;
            if yard {
                whole -= 1;
            }
            if long < 580.0 || big_enough || yard {
                blocks.push(r);
                continue;
            }
            let s = [58.0, 48.0, 40.0, 34.0][depth.min(3)];
            let f = self.rng.range(0.36, 0.64);
            // the main street runs the length of the town
            if (w > h) != (depth == 0) {
                let c = r.0 + w * f;
                streets.push(((c, r.1, c, r.3), s));
                todo.push(((r.0, r.1, c - s / 2.0, r.3), depth + 1));
                todo.push(((c + s / 2.0, r.1, r.2, r.3), depth + 1));
            } else {
                let c = r.1 + h * f;
                streets.push(((r.0, c, r.2, c), s));
                todo.push(((r.0, r.1, r.2, c - s / 2.0), depth + 1));
                todo.push(((r.0, c + s / 2.0, r.2, r.3), depth + 1));
            }
        }
        // a ragged outline: blocks towards the corners were never built, nor those on water or steep ground
        let t = self.t;
        blocks.retain(|b| {
            let (cx, cy) = ((b.0 + b.2) * 0.5, (b.1 + b.3) * 0.5);
            let out = (cx / hw).powi(2) + (cy / hh).powi(2);
            let land = [(b.0, b.1), (b.2, b.1), (b.0, b.3), (b.2, b.3), (cx, cy)].iter().filter(|p| { let q = at(p.0, p.1); dry(t, q.0, q.1) }).count();
            land >= 2 && !self.rng.chance((out - 0.45) * 0.75)
        });

        let before = self.out.buildings.len();
        if port {
            self.dock(x, y, hw, hh);
            self.harbour(x, y, hw);
        }
        // The big buildings: a different set in every town
        let mut big: Vec<Kind> = if port { vec![Kind::Warehouse, Kind::Warehouse, Kind::Hotel] } else { vec![Kind::Factory, Kind::Warehouse, Kind::School] };
        big.push(if self.rng.chance(0.5) { Kind::Hospital } else { Kind::Clinic });
        for (k, p) in [(Kind::Market, 0.8), (Kind::School, 0.5), (Kind::Hotel, 0.45), (Kind::Factory, 0.45), (Kind::Clinic, 0.4), (Kind::Warehouse, 0.6), (Kind::Chapel, 0.9)] {
            if self.rng.chance(p) {
                big.push(k);
            }
        }
        for k in big {
            // (a few tries: a different design, or a different block)
            for _ in 0..14 {
                let b = design(&mut self.rng, k);
                let fits: Vec<usize> = (0..blocks.len()).filter(|&i| {
                    let (w, h) = (blocks[i].2 - blocks[i].0 - 24.0, blocks[i].3 - blocks[i].1 - 24.0);
                    (b.w <= w && b.h <= h) || (b.h <= w && b.w <= h)
                }).collect();
                if fits.is_empty() {
                    continue;
                }
                let i = fits[self.rng.below(fits.len())];
                let r = blocks[i];
                let (w, h) = (r.2 - r.0, r.3 - r.1);
                let side = b.w + 24.0 > w || b.h + 24.0 > h;
                let (bw, bh) = if side { (b.h, b.w) } else { (b.w, b.h) };
                if bw + 24.0 > w || bh + 24.0 > h {
                    continue;
                }
                let at_left = self.rng.chance(0.5);
                let cx = if at_left { r.0 + 12.0 + bw / 2.0 } else { r.2 - 12.0 - bw / 2.0 };
                let cy = r.3 - 12.0 - bh / 2.0;
                let turned = if side { if at_left { FRAC_PI_2 } else { -FRAC_PI_2 } } else { 0.0 };
                let p = at(cx, cy);
                if self.put(b, p.0, p.1, angle + turned, 16.0) {
                    // what is left of the block is built up as usual
                    let rest = if at_left { (r.0 + bw + 30.0, r.1, r.2, r.3) } else { (r.0, r.1, r.2 - bw - 30.0, r.3) };
                    if rest.2 - rest.0 > 150.0 {
                        blocks[i] = rest;
                    } else {
                        blocks.swap_remove(i);
                        // (the streets still pass it)
                        streets.push((r, -1.0));
                    }
                    break;
                }
            }
        }
        // One or two blocks are parks, gone wild round their ponds; the rest are built up.
        let parks = 1 + self.rng.below(2);
        let mut order: Vec<usize> = (0..blocks.len()).collect();
        // (the most central of a few picked at random)
        for i in 0..parks.min(blocks.len()) {
            let mid = |b: &Rect4| ((b.0 + b.2) * 0.5).hypot((b.1 + b.3) * 0.5);
            let k = (0..3).map(|_| i + self.rng.below(order.len() - i)).min_by(|&a, &b| mid(&blocks[order[a]]).total_cmp(&mid(&blocks[order[b]]))).unwrap_or(i);
            order.swap(i, k);
        }
        for (n, &i) in order.iter().enumerate() {
            if n < parks {
                self.park(blocks[i], x, y, angle);
            } else {
                self.block(blocks[i], x, y, angle);
            }
        }
        // Streets survive beside blocks that were built, with gaps.
        let kept: Vec<Rect4> = blocks.iter().copied().chain(streets.iter().filter(|s| s.1 < 0.0).map(|s| s.0)).collect();
        for (k, (s, width)) in streets.iter().enumerate().filter(|s| s.1 .1 > 0.0) {
            let len = (s.2 - s.0).hypot(s.3 - s.1);
            let n = (len / 25.0) as usize + 1;
            let mut run = Vec::new();
            for i in 0..=n {
                let f = i as f32 / n as f32;
                let (u, v) = (s.0 + (s.2 - s.0) * f, s.1 + (s.3 - s.1) * f);
                let p = at(u, v);
                let lived = kept.iter().any(|b| u > b.0 - 70.0 && u < b.2 + 70.0 && v > b.1 - 70.0 && v < b.3 + 70.0);
                let whole = noise2(f * len / 260.0, k as f32 * 7.3 + 0.5, t.seed ^ (x as u32)) > -0.26;
                if lived && whole && dry(t, p.0, p.1) && !self.out.buildings.iter().any(|b| b.covers(p.0, p.1, *width * 0.5)) {
                    run.push(p);
                } else {
                    self.piece(&mut run, *width, false, true);
                }
            }
            self.piece(&mut run, *width, false, true);
        }
        self.grow(before, x, y, hh);
        let m = streets[0].0;
        let mut gates = vec![at(m.0, m.1), at(m.2, m.3)];
        if let Some(s) = streets.get(1) {
            gates.push(at(s.0 .0, s.0 .1));
            gates.push(at(s.0 .2, s.0 .3));
        }
        gates.retain(|g| dry(t, g.0, g.1));
        if gates.is_empty() {
            gates.push((x, y));
        }
        self.out.settlements.push(Settlement { site: if port { Site::Port } else { Site::Town }, x, y, angle, hw, hh, connected: false, gates });
    }

    fn piece(&mut self, run: &mut Vec<(f32, f32)>, width: f32, bridge: bool, street: bool) {
        if run.len() > 1 {
            self.out.roads.push(Road { pts: std::mem::take(run), width, bridge, street });
        }
        run.clear();
    }

    /// Dry dock: a shed at the water's edge near the town, its open end to the sea.
    fn dock(&mut self, x: f32, y: f32, hw: f32, hh: f32) {
        let mut best: Option<(f32, Building)> = None;
        for _ in 0..4000 {
            let mut b = spot_near(&mut self.rng, x, y, hw + 500.0, hh + 500.0);
            if !dry(self.t, b.0, b.1) {
                continue;
            }
            // seaward is downhill
            let gx = self.t.elev_at(b.0 + 150.0, b.1) - self.t.elev_at(b.0 - 150.0, b.1);
            let gy = self.t.elev_at(b.0, b.1 + 150.0) - self.t.elev_at(b.0, b.1 - 150.0);
            b.2 = (-gy).atan2(-gx) - FRAC_PI_2;
            let (h2, w2) = (310.0, 180.0);
            let at = |u: f32, v: f32| { let (p, q) = turn(u, v, b.2); (b.0 + p, b.1 + q) };
            let sea = |p: (f32, f32)| self.t.elev_at(p.0, p.1) < SEA_LEVEL;
            let front = [-0.8, 0.0, 0.8].iter().all(|&u| sea(at(u * w2, h2 + 90.0)));
            let body = [(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 0.6), (1.0, 0.6)].iter().all(|p| { let q = at(p.0 * w2, p.1 * h2); dry(self.t, q.0, q.1) });
            if !front || !body {
                continue;
            }
            let d = (b.0 - x).hypot(b.1 - y);
            if best.as_ref().map_or(true, |o| d < o.0) {
                let mut shed = design(&mut self.rng, Kind::DryDock);
                (shed.x, shed.y, shed.angle) = b;
                best = Some((d, shed));
            }
        }
        if let Some((_, b)) = best {
            self.out.buildings.push(b);
        }
    }

    /// The harbour: a pier from the nearest shore with room for it, a paved front along the water, and the buildings
    /// that go with them behind it.
    fn harbour(&mut self, x: f32, y: f32, hw: f32) {
        let t = self.t;
        // (its own dice, so that the rest of the island is laid out as it was)
        let mut rng = Rng::new(t.seed as u64 * 131 + x as u64);
        let w = rng.range(84.0, 100.0);
        let depth = rng.range(92.0, 116.0);
        let arm = rng.range(190.0, 260.0);
        // the head reaches further to one side than the other
        let (x0, x1) = if rng.chance(0.5) { (-w * 0.5, arm) } else { (-arm, w * 0.5) };
        let sea = |p: (f32, f32)| p.0 > 60.0 && p.1 > 60.0 && p.0 < WORLD_W - 60.0 && p.1 < WORLD_H - 60.0 && !t.is_land(p.0, p.1);
        let mut best: Option<(f32, Pier)> = None;
        for reach in [hw + 500.0, hw + 1400.0, hw + 3000.0] {
            for _ in 0..5000 {
                let (px, py, _) = spot_near(&mut rng, x, y, reach, reach);
                if !dry(t, px, py) {
                    continue;
                }
                let gx = t.elev_at(px + 150.0, py) - t.elev_at(px - 150.0, py);
                let gy = t.elev_at(px, py + 150.0) - t.elev_at(px, py - 150.0);
                let angle = (-gy).atan2(-gx) - FRAC_PI_2;
                // down to the water's edge
                let (dx, dy) = turn(0.0, 1.0, angle);
                let Some(k) = (1..40).map(|k| k as f32 * 6.0).find(|k| !t.is_land(px + dx * k, py + dy * k)) else { continue };
                let mut p = Pier { x: px + dx * k, y: py + dy * k, angle, len: 0.0, w, x0, x1, depth, quay: Vec::new() };
                // solid ground behind, and nothing but sea in front, out to where a boat would lie
                if ![-1.0, 0.0, 1.0].iter().all(|u| [-70.0, -130.0, -200.0].iter().all(|&v| { let q = p.to_world(u * 70.0, v); dry(t, q.0, q.1) })) {
                    continue;
                }
                let fits = |p: &Pier, len: f32| {
                    let far = len + depth + BERTH;
                    (1..).map(|i| i as f32 * 30.0).take_while(|v| *v < far).all(|v| {
                        let (a, b) = if v < 45.0 { (0.0, 0.0) } else if v < len - 90.0 { (-w, w) } else { (x0 - 50.0, x1 + 50.0) };
                        (0..=6).all(|i| sea(p.to_world(a + (b - a) * i as f32 / 6.0, v)))
                    })
                };
                let Some(len) = [640.0, 560.0, 480.0, 400.0, 330.0].into_iter().find(|&l| fits(&p, l)) else { continue };
                p.len = len;
                if self.out.buildings.iter().any(|b| (-2..=(len / 40.0) as i32).any(|i| { let q = p.to_world(0.0, i as f32 * 40.0); b.covers(q.0, q.1, w * 0.5 + 60.0) })) {
                    continue;
                }
                // (near the town, with level dry ground along the front to build on, and long)
                let mut good = 0;
                for i in -6..=6 {
                    for j in 0..4 {
                        let q = p.to_world(i as f32 * 80.0, -70.0 - j as f32 * 80.0);
                        good += dry(t, q.0, q.1) as u32;
                    }
                }
                let score = good as f32 / 52.0 * 1.6 - (p.x - x).hypot(p.y - y) / 1800.0 + len / 1600.0;
                if best.as_ref().map_or(true, |b| score > b.0) {
                    best = Some((score, p));
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some((_, mut pier)) = best else { return };
        // the front follows the shore, a little back from it
        let mut run: Vec<(f32, f32)> = Vec::new();
        const N: i32 = 17;
        let clear = |q: (f32, f32)| dry(t, q.0, q.1) && (0..8).all(|k| { let a = k as f32 * PI / 4.0; t.is_land(q.0 + a.cos() * QUAY * 0.5, q.1 + a.sin() * QUAY * 0.5) })
            && !self.out.buildings.iter().any(|b| b.covers(q.0, q.1, QUAY * 0.5 + 6.0));
        let line: Vec<Option<f32>> = (-N..=N).map(|i| {
            let u = i as f32 * 30.0;
            let shore = (-14..=10).rev().map(|k| k as f32 * 12.0).find(|&v| { let q = pier.to_world(u, v); t.is_land(q.0, q.1) })?;
            (0..10).map(|k| shore - QUAY * 0.5 - 14.0 - k as f32 * 12.0).find(|&v| clear(pier.to_world(u, v)))
        }).collect();
        for i in 0..line.len() {
            let near: Vec<f32> = line[i.saturating_sub(3)..(i + 4).min(line.len())].iter().flatten().copied().collect();
            let at = |v: f32| pier.to_world((i as i32 - N) as f32 * 30.0, v);
            let even = at(near.iter().sum::<f32>() / near.len().max(1) as f32);
            match line[i] {
                Some(v) => run.push(if clear(even) { even } else { at(v) }),
                // (one stretch, the one the pier is on)
                None if i < N as usize => run.clear(),
                None => break,
            }
        }
        // (whatever the lie of the shore, there is paving from the front onto the deck)
        let root = [pier.to_world(0.0, -150.0), pier.to_world(0.0, -20.0)];
        pier.quay = run.clone();
        pier.quay.extend(root);
        self.out.piers.push(pier.clone());
        self.piece(&mut run, QUAY, false, true);
        self.piece(&mut root.to_vec(), w, false, true);
        let mut kinds = vec![Kind::HarbourOffice, Kind::FishMarket, Kind::BoatShed, Kind::NetStore, Kind::NetStore, Kind::Warehouse];
        if rng.chance(0.5) {
            kinds.push(Kind::NetStore);
        }
        for (n, k) in kinds.into_iter().enumerate() {
            'tries: for i in 0..60 {
                let b = design(&mut rng, k);
                // (the first of them close by the pier, on alternate sides)
                let side = if (n + i) % 2 == 0 { 1.0 } else { -1.0 };
                let u = side * (w * 0.5 + 30.0 + b.w * 0.5 + rng.range(0.0, 60.0 + i as f32 * 8.0));
                for j in 0..14 {
                    let q = pier.to_world(u, -90.0 - b.h * 0.5 - j as f32 * 14.0);
                    if self.put(b.clone(), q.0, q.1, pier.angle, 26.0) {
                        break 'tries;
                    }
                }
            }
        }
    }

    fn pool(&mut self, x: f32, y: f32, r: f32, kind: Drink) -> bool {
        let clear = !self.out.piers.iter().any(|p| p.on_quay(x, y, r + 10.0)) && (0..8).all(|i| { let a = i as f32 * PI / 4.0; dry(self.t, x + a.cos() * r, y + a.sin() * r) }) && !self.out.buildings.iter().any(|b| b.covers(x, y, r + 14.0));
        if clear {
            self.out.pools.push(Pool { x, y, r, kind });
        }
        clear
    }

    fn green(&mut self, x: f32, y: f32, kind: Green) {
        let room = if kind == Green::Shrub { 12.0 } else { 26.0 };
        if dry(self.t, x, y) && !self.out.buildings.iter().any(|b| b.covers(x, y, room)) && !self.out.pools.iter().any(|p| (p.x - x).hypot(p.y - y) < p.r + room) {
            self.out.greens.push((x, y, kind));
        }
    }

    fn park(&mut self, r: Rect4, x: f32, y: f32, angle: f32) {
        let (w, h) = (r.2 - r.0, r.3 - r.1);
        let at = |u: f32, v: f32| { let (p, q) = turn(u, v, angle); (x + p, y + q) };
        let c = at((r.0 + r.2) * 0.5 + self.rng.range(-0.12, 0.12) * w, (r.1 + r.3) * 0.5 + self.rng.range(-0.12, 0.12) * h);
        let size = (w.min(h) * self.rng.range(0.17, 0.27)).min(110.0);
        self.pool(c.0, c.1, size, Drink::Pond);
        let f = at(r.0 + w * self.rng.range(0.12, 0.2), r.3 - 60.0);
        self.pool(f.0, f.1, 26.0, Drink::Fountain);
        for i in 0..(w * h / 5200.0) as usize {
            let p = at(self.rng.range(r.0 + 15.0, r.2 - 15.0), self.rng.range(r.1 + 15.0, r.3 - 15.0));
            self.green(p.0, p.1, [Green::Tree, Green::Shrub, Green::Shrub, Green::Fruit][i % 4]);
        }
    }

    /// Gardens run wild round the houses from `from` on, and water for a settlement that has none yet.
    fn grow(&mut self, from: usize, x: f32, y: f32, reach: f32) {
        for i in from..self.out.buildings.len() {
            let b = self.out.buildings[i].clone();
            let n = match b.kind {
                Kind::House => 5,
                Kind::Chapel | Kind::Clinic => 6,
                Kind::School | Kind::Hotel | Kind::Hospital => 14,
                _ => 2,
            };
            for k in 0..n {
                let u = self.rng.range(-0.5, 0.5) * (b.w + 90.0);
                let v = -b.h * 0.5 + self.rng.range(-70.0, if n > 10 { b.h * 0.6 } else { 10.0 });
                let p = b.to_world(u, v);
                self.green(p.0, p.1, [Green::Shrub, Green::Fruit, Green::Shrub, Green::Shrub, Green::Tree][k % 5]);
            }
        }
        let wet = self.out.pools.iter().any(|p| (p.x - x).hypot(p.y - y) < reach);
        if !wet {
            for i in 0..60 {
                let (a, d) = (self.rng.range(0.0, PI * 2.0), reach * self.rng.f().sqrt());
                // a pond on the green if there is room for one, otherwise a trough
                let (r, kind) = if reach > 300.0 && i < 40 { (self.rng.range(44.0, 72.0), Drink::Pond) } else { (15.0, Drink::Trough) };
                let (px, py) = (x + a.cos() * d, y + a.sin() * d);
                if !self.out.roads.iter().any(|q| q.pts.iter().any(|p| (p.0 - px).hypot(p.1 - py) < r + if q.width > 80.0 { 14.0 + q.width * 0.5 } else { 32.0 })) && self.pool(px, py, r, kind) {
                    if kind == Drink::Pond {
                        for k in 0..9 {
                            let (a, d) = (self.rng.range(0.0, PI * 2.0), r + self.rng.range(14.0, 60.0));
                            self.green(px + a.cos() * d, py + a.sin() * d, if k % 3 == 0 { Green::Tree } else { Green::Shrub });
                        }
                    }
                    break;
                }
            }
        }
    }

    /// An old orchard at the edge of a village.
    fn orchard(&mut self, x: f32, y: f32, angle: f32, len: f32) {
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let u0 = self.rng.range(-0.7, 0.3) * len;
        for i in 0..5 {
            for j in 0..4 {
                if self.rng.chance(0.78) {
                    let (p, q) = turn(u0 + i as f32 * 58.0, side * (270.0 + j as f32 * 58.0), angle);
                    self.green(x + p, y + q, Green::Fruit);
                }
            }
        }
    }

    /// Houses and shops along the top and bottom of a block, facing their streets.
    fn block(&mut self, r: Rect4, x: f32, y: f32, angle: f32) {
        let rows: &[bool] = if r.3 - r.1 > 285.0 { &[true, false] } else { &[true] };
        let shops = self.rng.range(0.05, 0.4);
        for &front in rows {
            let mut u = r.0 + self.rng.range(4.0, 40.0);
            while u < r.2 - 90.0 {
                if self.rng.chance(0.11) {
                    u += self.rng.range(90.0, 180.0); // an empty lot
                    continue;
                }
                let kind = if self.rng.chance(shops) { Kind::Shop } else if self.rng.chance(0.08) { Kind::Garage } else if self.rng.chance(0.07) { Kind::Shack } else { Kind::House };
                let mut b = design(&mut self.rng, kind);
                // (the last lot in the row takes something small enough)
                for _ in 0..4 {
                    if u + b.w > r.2 - 4.0 {
                        let small = if r.2 - u > 126.0 { Kind::House } else { Kind::Shack };
                        b = design(&mut self.rng, small);
                    }
                }
                let w = b.w;
                if u + w > r.2 - 4.0 {
                    break;
                }
                let back = self.rng.range(8.0, 22.0) + b.h / 2.0;
                let v = if front { r.3 - back } else { r.1 + back };
                let (p, q) = turn(u + w / 2.0, v, angle);
                let lean = self.rng.range(-0.02, 0.02);
                self.put(b, x + p, y + q, angle + lean + if front { 0.0 } else { PI }, 8.0);
                u += w + self.rng.range(12.0, 52.0);
            }
        }
    }

    /// A small airport and the town that lived off it. What varies from island to island: one runway, two that
    /// cross or two that meet at one end; the town behind the terminal, beside it or over the runway; and its streets
    /// a grid, one long street with lanes off it, or a ring of houses.
    fn airport(&mut self) {
        let shape = self.rng.below(9);
        let mut best: Option<Ruins> = None;
        for k in 0..24 {
            // (the shape drawn first is given every chance before another is tried)
            let shape = if k < 5 { shape } else { self.rng.below(9) };
            let before = self.out.clone();
            let apart = if k < 3 { 5200.0 } else { 3600.0 };
            let long = self.rng.range(1500.0, 1950.0) * if k < 2 { 1.0 } else if k < 5 { 0.87 } else { 0.75 };
            self.lay_airport(shape % 3, shape / 3, long, apart);
            // (it is no airport without its terminal and tower)
            let has = |k: Kind| self.out.buildings.iter().any(|b| b.kind == k);
            let whole = has(Kind::Terminal) && has(Kind::ControlTower);
            let n = self.out.buildings.len();
            let done = whole && n >= before.buildings.len() + 17;
            let tried = std::mem::replace(&mut self.out, before);
            if whole && best.as_ref().map_or(true, |b| n > b.buildings.len()) {
                best = Some(tried);
            }
            if done {
                break;
            }
        }
        if let Some(b) = best {
            self.out = b;
        }
    }

    fn lay_airport(&mut self, runways: usize, place: usize, long: f32, apart: f32) {
        let t = self.t;
        let half = long * 0.5;
        // u along the runway, v away from it on the terminal's side
        let apron = (self.rng.range(300.0, 380.0), 190.0, self.rng.range(410.0, 460.0));
        let behind = apron.2 + 330.0;
        let (qw, qh) = (self.rng.range(430.0, 540.0), self.rng.range(300.0, 370.0));
        let (au, town) = match place {
            0 => (self.rng.range(-0.15, 0.15) * long, (self.rng.range(-0.15, 0.15) * long, behind + 60.0 + qh)),
            1 => (-half + apron.0 + 40.0, (half - qw * 0.45, 250.0 + qh)),
            _ => (self.rng.range(-0.2, 0.2) * long, (self.rng.range(-0.25, 0.25) * long, -(230.0 + qh))),
        };
        let second = match runways {
            1 => {
                let (u, a) = (if au > 0.0 { -0.3 } else { 0.32 } * long, self.rng.range(0.75, 1.15));
                let (s, c) = a.sin_cos();
                let k = long * 0.36;
                Some(((u - c * k, -s * k), (u + c * k * 0.45, s * k * 0.45)))
            }
            2 => {
                let a = self.rng.range(0.42, 0.7);
                let side = if place == 2 { 1.0 } else { -1.0 };
                let k = long * 0.72;
                Some(((-half + 60.0, 0.0), (-half + 60.0 + a.cos() * k, side * a.sin() * k)))
            }
            _ => None,
        };
        // (over the runway from the terminal, a town and a second runway get in each other's way)
        let second = if place == 2 && runways > 0 { None } else { second };

        // The levellest, driest ground for it
        let others: Vec<(f32, f32)> = self.out.settlements.iter().map(|s| (s.x, s.y)).collect();
        let mut best: Option<(f32, f32, f32, f32, f32)> = None;
        let mut must: Vec<(f32, f32)> = (0..=24).flat_map(|i| [-60.0, 0.0, 60.0].map(|v| (-half + long * i as f32 / 24.0, v))).collect();
        if let Some((a, b)) = second {
            must.extend((0..=16).map(|i| { let f = i as f32 / 16.0; (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f) }));
        }
        let mut want: Vec<(f32, f32)> = Vec::new();
        for i in -3..=3 {
            for j in -3..=3 {
                want.push((town.0 + i as f32 / 3.0 * qw, town.1 + j as f32 / 3.0 * qh));
            }
            for v in [230.0, apron.2, behind] {
                want.push((au + i as f32 / 3.0 * (apron.0 + 260.0), v));
            }
        }
        for _ in 0..9000 {
            let (x, y) = (self.rng.range(1300.0, WORLD_W - 1300.0), self.rng.range(1300.0, WORLD_H - 1300.0));
            let (angle, m) = (self.rng.range(-PI, PI), if self.rng.chance(0.5) { 1.0 } else { -1.0 });
            if !dry(t, x, y) || others.iter().any(|p| (p.0 - x).hypot(p.1 - y) < apart * AREA.sqrt()) {
                continue;
            }
            let at = |p: &(f32, f32)| { let q = turn(p.0, p.1 * m, angle); (x + q.0, y + q.1) };
            if !must.iter().all(|p| { let q = at(p); dry(t, q.0, q.1) }) {
                continue;
            }
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for p in &must {
                let q = at(p);
                let e = t.elev_at(q.0, q.1);
                (lo, hi) = (lo.min(e), hi.max(e));
            }
            let ground = want.iter().filter(|p| { let q = at(p); dry(t, q.0, q.1) }).count() as f32 / want.len() as f32;
            let score = ground * 2.0 - (hi - lo) * 4.0;
            if ground > 0.8 && best.map_or(true, |b| score > b.4) {
                best = Some((x, y, angle, m, score));
            }
        }
        let Some((x, y, angle, m, _)) = best else { return };
        let at = |p: (f32, f32)| { let q = turn(p.0, p.1 * m, angle); (x + q.0, y + q.1) };
        // a building's angle, for its front to look along (du, dv)
        let face = |du: f32, dv: f32| { let q = turn(du, dv * m, angle); (-q.0).atan2(q.1) };
        let line = |a: (f32, f32), b: (f32, f32)| { let n = ((b.0 - a.0).hypot(b.1 - a.1) / 25.0).ceil().max(1.0) as usize; (0..=n).map(|i| { let f = i as f32 / n as f32; (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f) }).collect::<Vec<_>>() };
        let before = self.out.buildings.len();

        // Paving: (line, width). The runways, a taxiway beside the first, links between them, and the apron.
        let mut paved = vec![(line((-half, 0.0), (half, 0.0)), 104.0)];
        if let Some((a, b)) = second {
            paved.push((line(a, b), 88.0));
        }
        let (ta, tb) = if place == 1 { (-half + 30.0, au + apron.0) } else { (-half + 30.0, half - 30.0) };
        paved.push((line((ta, 135.0), (tb, 135.0)), 40.0));
        for u in [ta, (ta + tb) * 0.5 + self.rng.range(-90.0, 90.0), tb] {
            paved.push((line((u, 40.0), (u, 140.0)), 40.0));
        }
        paved.push((line((au - apron.0, (apron.1 + apron.2) * 0.5), (au + apron.0, (apron.1 + apron.2) * 0.5)), apron.2 - apron.1));
        for u in [-0.55, 0.55] {
            paved.push((line((au + u * apron.0, 135.0), (au + u * apron.0, 200.0)), 44.0));
        }

        // Streets: a road behind the terminal, the town's own, and the way between the two
        let mut streets: Vec<(Vec<(f32, f32)>, f32, bool)> = vec![(line((au - apron.0 - 240.0, behind), (au + apron.0 + 240.0, behind)), 38.0, false)];
        let lean = self.rng.range(-0.22, 0.22);
        let q = |a: f32, b: f32| { let r = turn(a, b, lean); (town.0 + r.0, town.1 + r.1) };
        let plan = self.rng.below(3);
        match plan {
            0 => {
                let rows = if qh > 335.0 { 3 } else { 2 };
                for i in 0..rows {
                    let v = (i as f32 / (rows - 1) as f32 - 0.5) * 2.0 * (qh - 120.0) + self.rng.range(-15.0, 15.0);
                    streets.push((line(q(-qw, v), q(qw, v)), if i == 0 { 38.0 } else { 30.0 }, true));
                }
                for f in [-0.62, 0.05, 0.66] {
                    let u = (f + self.rng.range(-0.12, 0.12)) * qw;
                    streets.push((line(q(u, -qh), q(u, qh)), 30.0, true));
                }
            }
            1 => {
                let bend = self.rng.range(90.0, 170.0) * if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let (a, w) = (qw * 1.2, bend / (qw * qw));
                streets.push(((0..=54).map(|i| { let u = -a + i as f32 / 27.0 * a; q(u, u * u * w - bend * 0.5) }).collect(), 38.0, true));
                let mut side = 1.0;
                for f in [-0.7, -0.2, 0.3, 0.8] {
                    let u = (f + self.rng.range(-0.1, 0.1)) * qw;
                    let v = u * u * w - bend * 0.5;
                    let to = self.rng.range(-70.0, 70.0);
                    streets.push((line(q(u, v), q(u + to, v + side * self.rng.range(280.0, 380.0))), 28.0, true));
                    side = -side;
                }
            }
            _ => {
                let (a, b) = (qw * 0.86, qh * 0.8);
                streets.push(((0..=90).map(|i| { let k = i as f32 / 90.0 * PI * 2.0; q(k.cos() * a, k.sin() * b) }).collect(), 34.0, true));
                streets.push((line(q(-a, 0.0), q(a, 0.0)), 34.0, true));
            }
        }
        let gate = streets[1..].iter().flat_map(|s| s.0.iter().copied()).min_by(|a, b| {
            let d = |p: &(f32, f32)| (p.1 - behind).abs() + ((p.0 - au).abs() - apron.0 - 240.0).max(0.0) * 1.4;
            d(a).total_cmp(&d(b))
        }).unwrap_or(town);
        let end = (gate.0.clamp(au - apron.0 - 240.0, au + apron.0 + 240.0), behind);
        if place == 2 {
            // round the end of the runway
            let s = if au + town.0 > 0.0 { 1.0 } else { -1.0 };
            let far = s * (half + 130.0);
            let near = streets[1..].iter().flat_map(|q| q.0.iter().copied()).max_by(|a, b| (a.0 * s).total_cmp(&(b.0 * s))).unwrap_or(town);
            let mut way = line((au + s * (apron.0 + 240.0), behind), (far - s * 60.0, behind - 90.0));
            way.extend(line((far - s * 60.0, behind - 90.0), (far, 60.0)));
            way.extend(line((far, 60.0), (far - s * 50.0, near.1 * 0.8)));
            way.extend(line((far - s * 50.0, near.1 * 0.8), near));
            streets.push((way, 34.0, false));
        } else {
            streets.push((line(end, gate), 34.0, false));
        }

        // Ground to keep clear of buildings
        let mut keep: Vec<(f32, f32)> = streets.iter().flat_map(|s| s.0.iter().map(|p| at(*p))).collect();
        for (l, w) in &paved {
            let (a, b) = (l[0], l[l.len() - 1]);
            let d = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
            let (nx, ny) = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
            let n = (w / 30.0).ceil() as i32;
            for p in l {
                for i in 0..=n {
                    let k = (i as f32 / n as f32 - 0.5) * w;
                    keep.push(at((p.0 + nx * k, p.1 + ny * k)));
                }
            }
        }
        // Along the apron: the terminal and its tower, hangars, a freight shed, the fire station
        let mut row = vec![Kind::Terminal, Kind::ControlTower, Kind::Hangar];
        row.push([Kind::Warehouse, Kind::Hangar, Kind::Garage][self.rng.below(3)]);
        for i in (1..row.len()).rev() {
            let j = self.rng.below(i + 1);
            row.swap(i, j);
        }
        let made: Vec<Building> = row.into_iter().map(|k| design(&mut self.rng, k)).collect();
        let total: f32 = made.iter().map(|b| b.w + 26.0).sum();
        let mut u = au - total * 0.5;
        for b in made {
            let (w, h) = (b.w, b.h);
            let p = at((u + w * 0.5, apron.2 + 16.0 + h * 0.5));
            self.airside(b, p, face(0.0, -1.0), &keep);
            u += w + 26.0;
        }
        for s in [-1.0, 1.0] {
            if self.rng.chance(0.75) {
                let k = if self.rng.chance(0.75) { Kind::Hangar } else { Kind::Garage };
                let b = design(&mut self.rng, k);
                let p = at((au + s * (apron.0 + 16.0 + b.h * 0.5), apron.2 - 10.0 - b.w * 0.5));
                self.airside(b, p, face(-s, 0.0), &keep);
            }
        }
        // The town: a few places everybody used, and houses
        let mut special = vec![Kind::Chapel, Kind::Garage, [Kind::Clinic, Kind::Market, Kind::Hotel, Kind::School][self.rng.below(4)]];
        for (l, width, homes) in &streets {
            if !homes {
                continue;
            }
            let mut along = vec![0.0f32];
            for k in l.windows(2) {
                along.push(along[along.len() - 1] + (k[1].0 - k[0].0).hypot(k[1].1 - k[0].1));
            }
            let whole = along[along.len() - 1];
            for side in [1.0f32, -1.0] {
                let mut s = self.rng.range(0.0, 40.0);
                while s < whole - 60.0 {
                    if self.rng.chance(0.05) {
                        s += self.rng.range(70.0, 150.0);
                        continue;
                    }
                    let big = !special.is_empty() && self.rng.chance(0.35);
                    let kind = if big { special[special.len() - 1] } else if self.rng.chance(0.16) { Kind::Shop } else if self.rng.chance(0.1) { Kind::Shack } else { Kind::House };
                    let b = design(&mut self.rng, kind);
                    let w = b.w;
                    let mid = s + w * 0.5;
                    let i = along.iter().position(|d| *d >= mid).unwrap_or(along.len() - 1).max(1);
                    let (a, c) = (l[i - 1], l[i]);
                    let d = (c.0 - a.0).hypot(c.1 - a.1).max(0.1);
                    let (nx, ny) = (-(c.1 - a.1) / d * side, (c.0 - a.0) / d * side);
                    let off = width * 0.5 + self.rng.range(16.0, 30.0) + b.h * 0.5;
                    let p = at((c.0 + nx * off, c.1 + ny * off));
                    let lean = self.rng.range(-0.03, 0.03);
                    if self.airside(b, p, face(-nx, -ny) + lean, &keep) {
                        if big {
                            special.pop();
                        }
                        s += w + self.rng.range(14.0, 48.0);
                    } else {
                        s += 24.0;
                    }
                }
            }
        }
        for (l, w) in &paved {
            let mut run = Vec::new();
            for p in l {
                let p = at(*p);
                if dry(t, p.0, p.1) { run.push(p) } else { self.piece(&mut run, *w, false, true) }
            }
            self.piece(&mut run, *w, false, true);
        }
        for (k, (l, w, _)) in streets.iter().enumerate() {
            let mut run = Vec::new();
            for (i, p) in l.iter().enumerate() {
                let p = at(*p);
                if dry(t, p.0, p.1) && noise2(i as f32 / 10.0, k as f32 * 6.1 + 0.4, t.seed ^ (x as u32)) > -0.3 && !self.out.buildings.iter().any(|b| b.covers(p.0, p.1, w * 0.5)) {
                    run.push(p);
                } else {
                    self.piece(&mut run, *w, false, true);
                }
            }
            self.piece(&mut run, *w, false, true);
        }
        // What never took off: aeroplanes on the apron, and one that ran off the side of the runway
        let mut u = au - apron.0 + 90.0 + self.rng.range(0.0, 60.0);
        while u < au + apron.0 - 70.0 {
            if self.rng.chance(0.75) {
                let p = at((u, (apron.1 + apron.2) * 0.5 + self.rng.range(-22.0, 22.0)));
                let twin = self.rng.chance(0.4);
                let broken = self.rng.chance(0.3);
                let lean = self.rng.range(-0.5, 0.5);
                let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                self.park_plane(p, angle + FRAC_PI_2 * way + lean, if twin { 1.25 } else { 0.85 }, twin, broken);
            }
            u += self.rng.range(150.0, 210.0);
        }
        let (e, off) = (if self.rng.chance(0.5) { 1.0 } else { -1.0 }, self.rng.range(20.0, 50.0));
        let p = at((e * (half - self.rng.range(200.0, 420.0)), -off));
        let a = angle + self.rng.range(-PI, PI);
        self.park_plane(p, a, 1.35, true, true);
        let c = at(town);
        self.grow(before, c.0, c.1, qh);
        // the box round all of it
        let (mut lo, mut hi) = ((-half, -80.0f32), (half, behind + 40.0));
        for b in &self.out.buildings[before..] {
            let p = turn(b.x - x, b.y - y, -angle);
            let (u, v, e) = (p.0, p.1 * m, b.w.max(b.h) * 0.5);
            lo = (lo.0.min(u - e), lo.1.min(v - e));
            hi = (hi.0.max(u + e), hi.1.max(v + e));
        }
        if let Some((a, b)) = second {
            lo.1 = lo.1.min(a.1).min(b.1);
            hi.1 = hi.1.max(a.1).max(b.1);
        }
        let mid = at(((lo.0 + hi.0) * 0.5, (lo.1 + hi.1) * 0.5));
        let mut gates: Vec<(f32, f32)> = streets.iter().flat_map(|s| [at(s.0[0]), at(s.0[s.0.len() - 1])]).filter(|g| dry(t, g.0, g.1) && !self.out.buildings.iter().any(|b| b.covers(g.0, g.1, 40.0))).collect();
        if gates.is_empty() {
            gates.push(c);
        }
        self.out.settlements.push(Settlement { site: Site::Airport, x: mid.0, y: mid.1, angle, hw: (hi.0 - lo.0) * 0.5, hh: (hi.1 - lo.1) * 0.5, connected: false, gates });
    }

    fn park_plane(&mut self, p: (f32, f32), angle: f32, size: f32, twin: bool, broken: bool) {
        let plane = Plane { x: p.0, y: p.1, angle, size, twin, broken, paint: self.rng.below(4) as u8 };
        if plane.body().all(|q| dry(self.t, q.0, q.1) && !self.out.buildings.iter().any(|b| b.covers(q.0, q.1, 45.0))) {
            self.out.planes.push(plane);
        }
    }

    /// Puts a building up clear of the airport's paving and streets.
    fn airside(&mut self, b: Building, p: (f32, f32), angle: f32, keep: &[(f32, f32)]) -> bool {
        let mut probe = b.clone();
        (probe.x, probe.y, probe.angle) = (p.0, p.1, angle);
        !keep.iter().any(|q| probe.covers(q.0, q.1, 13.0)) && self.put(b, p.0, p.1, angle, 22.0)
    }

    fn village(&mut self) {
        let len = self.rng.range(420.0, 640.0);
        let sites: Vec<(f32, f32, bool)> = self.out.settlements.iter().map(|s| (s.x, s.y, matches!(s.site, Site::Town | Site::Port | Site::Airport))).collect();
        let near = move |x: f32, y: f32| {
            let d = |s: &(f32, f32, bool)| (s.0 - x).hypot(s.1 - y);
            sites.iter().all(|s| d(s) > if s.2 { 2900.0 } else { 2300.0 }) && sites.iter().any(|s| s.2 && d(s) < 7500.0 * AREA.powf(0.35))
        };
        let Some((x, y, angle)) = self.find_site(len, 260.0, 120, &near, false) else { return };
        let before = self.out.buildings.len();
        let cross = self.rng.chance(0.55);
        let cx = self.rng.range(-0.3, 0.3) * len;
        let bend = self.rng.range(-0.28, 0.28);
        // the village street, gently bent, and perhaps a lane off it
        let street = |u: f32| bend * u * u / len;
        let mut special = vec![Kind::Chapel, Kind::Barn];
        special.push([Kind::Clinic, Kind::Market, Kind::Warehouse, Kind::Garage][self.rng.below(4)]);
        for side in [1.0f32, -1.0] {
            let mut u = -len + self.rng.range(0.0, 90.0);
            while u < len - 60.0 {
                if self.rng.chance(0.2) {
                    u += self.rng.range(80.0, 200.0);
                    continue;
                }
                let kind = if !special.is_empty() && self.rng.chance(0.3) { special.swap_remove(self.rng.below(special.len())) } else if self.rng.chance(0.15) { Kind::Shop } else if self.rng.chance(0.2) { Kind::Shack } else { Kind::House };
                let b = design(&mut self.rng, kind);
                let w = b.w;
                let mid = u + w / 2.0;
                if !(cross && (mid - cx).abs() < w / 2.0 + 30.0) {
                    let v = street(mid) + side * (b.h / 2.0 + self.rng.range(34.0, 62.0));
                    let slope = (2.0 * bend * mid / len).atan();
                    let (p, q) = turn(mid, v, angle);
                    let lean = self.rng.range(-0.09, 0.09);
                    self.put(b, x + p, y + q, angle + slope + lean + if side > 0.0 { PI } else { 0.0 }, 14.0);
                }
                u += w + self.rng.range(25.0, 90.0);
            }
        }
        if self.out.buildings.len() < before + 6 {
            self.out.buildings.truncate(before);
            return;
        }
        let mut run = Vec::new();
        for i in 0..=48 {
            let u = -len + i as f32 / 48.0 * len * 2.0;
            let (p, q) = turn(u, street(u), angle);
            if dry(self.t, x + p, y + q) && noise2(u / 230.0, x, self.t.seed) > -0.22 {
                run.push((x + p, y + q));
            } else {
                self.piece(&mut run, 36.0, false, true);
            }
        }
        self.piece(&mut run, 36.0, false, true);
        if cross {
            for i in 0..=12 {
                let (p, q) = turn(cx, street(cx) + (i as f32 / 12.0 - 0.5) * 520.0, angle);
                if dry(self.t, x + p, y + q) && !self.out.buildings.iter().any(|b| b.covers(x + p, y + q, 18.0)) {
                    run.push((x + p, y + q));
                } else {
                    self.piece(&mut run, 26.0, false, true);
                }
            }
            self.piece(&mut run, 26.0, false, true);
        }
        self.grow(before, x, y, 420.0);
        if self.rng.chance(0.6) {
            self.orchard(x, y, angle, len);
        }
        let mut gates: Vec<(f32, f32)> = [-len, len].iter().map(|&u| { let (p, q) = turn(u, street(u), angle); (x + p, y + q) }).collect();
        gates.retain(|g| dry(self.t, g.0, g.1));
        if gates.is_empty() {
            gates.push((x, y));
        }
        self.out.settlements.push(Settlement { site: Site::Village, x, y, angle, hw: len, hh: 300.0, connected: false, gates });
    }

    fn outpost(&mut self) {
        let sites: Vec<(f32, f32)> = self.out.settlements.iter().map(|s| (s.x, s.y)).collect();
        let far = move |x: f32, y: f32| sites.iter().all(|s| (s.0 - x).hypot(s.1 - y) > 2300.0);
        // (few tries: outposts stand in rougher places than villages)
        let Some((x, y, angle)) = self.find_site(220.0, 220.0, 14, &far, false) else { return };
        let before = self.out.buildings.len();
        let first = [Kind::Warehouse, Kind::Garage, Kind::Barn, Kind::Clinic, Kind::House][self.rng.below(5)];
        let mut kinds = vec![first];
        for _ in 0..1 + self.rng.below(4) {
            kinds.push([Kind::Shack, Kind::Shack, Kind::House, Kind::Garage][self.rng.below(4)]);
        }
        let start = self.rng.range(0.0, PI * 2.0);
        let n = kinds.len();
        for (i, k) in kinds.into_iter().enumerate() {
            // round a yard, fronts to the middle
            let b = design(&mut self.rng, k);
            let a = start + i as f32 / n as f32 * PI * 2.0 + self.rng.range(-0.25, 0.25);
            let d = 90.0 + b.h / 2.0 + if n > 3 { 40.0 } else { 0.0 } + self.rng.range(0.0, 50.0);
            self.put(b, x + a.cos() * d, y + a.sin() * d, a + FRAC_PI_2, 14.0);
        }
        if self.out.buildings.len() < before + 2 {
            self.out.buildings.truncate(before);
            return;
        }
        if self.rng.chance(0.7) {
            self.grow(before, x, y, 260.0);
        }
        self.out.settlements.push(Settlement { site: Site::Outpost, x, y, angle, hw: 230.0, hh: 230.0, connected: false, gates: vec![(x, y)] });
    }

    /// Cheapest way over the ground from a gate to any goal cell: round steep slopes, over rivers only where it must.
    fn route(&self, from: &[(f32, f32)], goal: &dyn Fn(usize) -> bool, cost: &[f32]) -> Option<Vec<(f32, f32)>> {
        let mut best = vec![f32::MAX; GRID_W * GRID_H];
        let mut prev = vec![usize::MAX; GRID_W * GRID_H];
        let mut heap = BinaryHeap::new();
        // (whole numbers, smallest first)
        let key = |c: f32| std::cmp::Reverse((c * 16.0) as u64);
        for g in from {
            let i = self.t.cell(g.0, g.1);
            best[i] = 0.0;
            heap.push((key(0.0), i));
        }
        while let Some((k, i)) = heap.pop() {
            if k.0 > key(best[i]).0 {
                continue;
            }
            if goal(i) {
                let mut path = vec![i];
                let mut j = i;
                while prev[j] != usize::MAX {
                    j = prev[j];
                    path.push(j);
                }
                path.reverse();
                return Some(path.iter().map(|&c| ((c % GRID_W) as f32 * CELL_SIZE + 25.0, (c / GRID_W) as f32 * CELL_SIZE + 25.0)).collect());
            }
            let (gx, gy) = ((i % GRID_W) as i32, (i / GRID_W) as i32);
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (x, y) = (gx + dx, gy + dy);
                if x < 1 || y < 1 || x >= GRID_W as i32 - 1 || y >= GRID_H as i32 - 1 {
                    continue;
                }
                let j = y as usize * GRID_W + x as usize;
                if cost[j] > 1e6 {
                    continue;
                }
                let step = if dx != 0 && dy != 0 { 1.414 } else { 1.0 };
                let climb = (self.t.elev[j] - self.t.elev[i]).abs() * 130.0;
                let c = best[i] + step * (cost[j] + climb);
                if c < best[j] {
                    best[j] = c;
                    prev[j] = i;
                    heap.push((key(c), j));
                }
            }
        }
        None
    }

    fn roads(&mut self) {
        let n = GRID_W * GRID_H;
        let mut cost = vec![1.0f32; n];
        for i in 0..n {
            let (x, y) = ((i % GRID_W) as f32 * CELL_SIZE + 25.0, (i / GRID_W) as f32 * CELL_SIZE + 25.0);
            // (a little wander, so that roads aren't ruled straight)
            cost[i] = 1.0 + noise2(x / 900.0, y / 900.0, self.t.seed + 5).abs() * 1.6;
            match self.t.water[i] {
                Water::River => cost[i] = 9.0,
                Water::Lake => cost[i] = 60.0,
                Water::Seasonal => cost[i] = 8.0,
                Water::None => {}
            }
            if self.t.elev[i] < SEA_LEVEL + 0.006 {
                cost[i] = f32::MAX;
            }
        }
        for b in &self.out.buildings {
            let r = (b.w.hypot(b.h) / 2.0 / CELL_SIZE) as i32 + 2;
            let (cx, cy) = ((b.x / CELL_SIZE) as i32, (b.y / CELL_SIZE) as i32);
            for gy in cy - r..=cy + r {
                for gx in cx - r..=cx + r {
                    if gx >= 0 && gy >= 0 && gx < GRID_W as i32 && gy < GRID_H as i32 && b.covers(gx as f32 * CELL_SIZE + 25.0, gy as f32 * CELL_SIZE + 25.0, 36.0) {
                        cost[gy as usize * GRID_W + gx as usize] = f32::MAX;
                    }
                }
            }
        }
        for r in self.out.roads.iter().filter(|r| r.street) {
            for p in &r.pts {
                let i = self.t.cell(p.0, p.1);
                cost[i] = cost[i].min(0.6);
            }
        }
        let mut network = vec![false; n];
        let mut routes: Vec<(Vec<(f32, f32)>, f32)> = Vec::new();
        let gates: Vec<Vec<(f32, f32)>> = self.out.settlements.iter().map(|s| s.gates.clone()).collect();
        let lay = |path: Vec<(f32, f32)>, width: f32, cost: &mut Vec<f32>, network: &mut Vec<bool>, routes: &mut Vec<(Vec<(f32, f32)>, f32)>, t: &Terrain| {
            for p in &path {
                let i = t.cell(p.0, p.1);
                network[i] = true;
                cost[i] = cost[i].min(0.45);
            }
            routes.push((path, width));
        };
        // the highway between the towns
        if gates.len() > 1 {
            let goals: Vec<usize> = gates[1].iter().map(|g| self.t.cell(g.0, g.1)).collect();
            if let Some(p) = self.route(&gates[0], &|i| goals.contains(&i), &cost) {
                lay(p, 44.0, &mut cost, &mut network, &mut routes, self.t);
                self.out.settlements[0].connected = true;
                self.out.settlements[1].connected = true;
            }
        }
        if routes.is_empty() {
            for g in gates.iter().take(2).flatten() {
                network[self.t.cell(g.0, g.1)] = true;
            }
        }
        for k in 2..gates.len() {
            let air = self.out.settlements[k].site == Site::Airport;
            let village = air || self.out.settlements[k].site == Site::Village;
            if !self.rng.chance(if air { 1.0 } else if village { 0.78 } else { 0.5 }) {
                continue;
            }
            if let Some(p) = self.route(&gates[k], &|i| network[i], &cost) {
                lay(p, if village { 34.0 } else { 26.0 }, &mut cost, &mut network, &mut routes, self.t);
                self.out.settlements[k].connected = true;
            }
        }
        // the harbour front to the nearest of the town's streets
        for p in &self.out.piers {
            let streets: Vec<usize> = self.out.roads.iter().filter(|r| r.street).flat_map(|r| &r.pts).filter(|q| !p.on_quay(q.0, q.1, 30.0)).map(|q| self.t.cell(q.0, q.1)).collect();
            if let Some(way) = self.route(&p.quay, &|i| streets.contains(&i), &cost) {
                if way.len() > 1 {
                    lay(way, 44.0, &mut cost, &mut network, &mut routes, self.t);
                }
            }
        }
        // Rounded off, then broken by time.
        for (k, (path, width)) in routes.into_iter().enumerate() {
            // (every fourth cell, so the curves are the road's and not the grid's)
            let last = path.len() - 1;
            let mut p: Vec<(f32, f32)> = path.into_iter().enumerate().filter(|(i, _)| i % 4 == 0 || *i == last).map(|q| q.1).collect();
            for _ in 0..3 {
                let mut q = vec![p[0]];
                for w in p.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    q.push((a.0 * 0.75 + b.0 * 0.25, a.1 * 0.75 + b.1 * 0.25));
                    q.push((a.0 * 0.25 + b.0 * 0.75, a.1 * 0.25 + b.1 * 0.75));
                }
                q.push(p[p.len() - 1]);
                p = q;
            }
            let mut at = 0.0f32;
            let mut run: Vec<(f32, f32)> = Vec::new();
            let mut over = false;
            let mut standing = true;
            for i in 0..p.len() {
                let step = if i > 0 { (p[i].0 - p[i - 1].0).hypot(p[i].1 - p[i - 1].1) } else { 0.0 };
                at += step;
                self.out.laid += step;
                let wet = self.t.water_at(p[i].0, p[i].1) != Water::None;
                if wet != over {
                    // onto or off a bridge
                    let last = run.last().copied();
                    self.piece(&mut run, width, over, false);
                    if let Some(l) = last {
                        run.push(l);
                    }
                    over = wet;
                    standing = !wet || self.rng.chance(0.45);
                }
                let whole = if wet { standing } else { noise2(at / 520.0, k as f32 * 3.7 + 0.3, self.t.seed + 99) + 0.35 * noise2(at / 130.0, k as f32 * 5.1, self.t.seed + 98) > -0.07 };
                let clear = !self.out.buildings.iter().any(|b| (b.x - p[i].0).abs() < 600.0 && (b.y - p[i].1).abs() < 600.0 && b.covers(p[i].0, p[i].1, width * 0.5));
                if whole && clear {
                    self.out.left += step;
                    run.push(p[i]);
                } else {
                    self.piece(&mut run, width, over, false);
                }
            }
            self.piece(&mut run, width, over, false);
        }
    }

    fn shacks(&mut self) {
        let want = ((26 + self.rng.below(12)) as f32 * AREA) as usize;
        let mut lone: Vec<(f32, f32)> = self.out.settlements.iter().map(|s| (s.x, s.y)).collect();
        let first = lone.len();
        for _ in 0..16000 {
            if lone.len() >= first + want {
                break;
            }
            let (x, y) = (self.rng.range(400.0, WORLD_W - 400.0), self.rng.range(400.0, WORLD_H - 400.0));
            let clear = lone.iter().enumerate().all(|(i, s)| (s.0 - x).hypot(s.1 - y) > if i < 2 { 2000.0 } else if i < first { 1000.0 } else { 1100.0 });
            if !clear || self.out.roads.iter().any(|r| r.pts.iter().any(|p| (p.0 - x).abs() < 110.0 && (p.1 - y).abs() < 110.0)) {
                continue;
            }
            let kind = if self.rng.chance(0.15) { Kind::Barn } else { Kind::Shack };
            let b = design(&mut self.rng, kind);
            let a = self.rng.range(0.0, PI * 2.0);
            if self.put(b, x, y, a, 20.0) {
                lone.push((x, y));
            }
        }
    }
}

fn spot_near(rng: &mut Rng, x: f32, y: f32, hw: f32, hh: f32) -> (f32, f32, f32) {
    let r = hw.max(hh);
    ((x + rng.range(-r, r)).clamp(400.0, WORLD_W - 400.0), (y + rng.range(-r, r)).clamp(400.0, WORLD_H - 400.0), 0.0)
}

pub fn generate(t: &Terrain) -> Ruins {
    let empty = Ruins { pools: Vec::new(), greens: Vec::new(), settlements: Vec::new(), buildings: Vec::new(), roads: Vec::new(), laid: 0.0, left: 0.0, piers: Vec::new(), planes: Vec::new(), portal: None };
    let mut m = Maker { t, rng: Rng::new(t.seed as u64 * 31 + 4099), out: empty };
    m.town(true);
    m.town(false);
    // ISLA_AIRPORT=off lays islands out as they were before 25 Dec 2026: no airport, 5 to 8 villages
    let before = matches!(std::env::var("ISLA_AIRPORT").ok().as_deref(), Some("off" | "0" | "no"));
    if !before {
        m.airport();
    }
    // (Jon: 3 to 6, evenly)
    let villages = if before { 5 } else { 3 } + m.rng.below(4);
    let want = m.out.settlements.len() + more(villages);
    // (some spots turn out too cramped, and are given up)
    for _ in 0..more(villages) * if before { 4 } else { 12 } {
        if m.out.settlements.len() < want {
            m.village();
        }
    }
    let outposts = 5 + m.rng.below(4);
    for _ in 0..more(outposts) {
        m.outpost();
    }
    m.roads();
    m.shacks();
    let mut out = m.out;
    let greens = std::mem::take(&mut out.greens);
    out.portal = Portal::place(t, &out);
    out.greens = greens.into_iter().filter(|g| !out.built_on(g.0, g.1, 12.0)).collect();
    out
}

impl Ruins {
    /// Clear ground: whether a spot is under a building, in a pool or on surviving road.
    pub fn built_on(&self, x: f32, y: f32, margin: f32) -> bool {
        let near = |r: &Road| if r.width > 80.0 { 50.0 + r.width } else { 80.0 };
        self.buildings.iter().any(|b| (b.x - x).abs() < 600.0 && (b.y - y).abs() < 600.0 && b.covers(x, y, margin))
            || self.pools.iter().any(|p| (p.x - x).hypot(p.y - y) < p.r + margin)
            || self.piers.iter().any(|p| p.on_quay(x, y, margin))
            || self.portal.is_some_and(|p| p.on_it(x, y, margin))
            || self.roads.iter().any(|r| r.pts.iter().any(|p| (p.0 - x).abs() < near(r) && (p.1 - y).abs() < near(r)) && r.pts.windows(2).any(|w| near_line(w[0], w[1], x, y) < r.width * 0.5 + margin))
    }
}

fn near_line(a: (f32, f32), b: (f32, f32), x: f32, y: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
    (a.0 + dx * k - x).hypot(a.1 + dy * k - y)
}

/// `--ruins-stats <n>`: lays out n islands and checks each one.
pub fn stats(n: u32) {
    println!("seed  towns villages outposts linked  buildings rooms  doors open%  enter%  rooms small%/mid%  T.rex-size  road left%  overlaps wet onroad  smallest-town  land%  pools greens dry-settlements  secs");
    for seed in 1..=n {
        let t = Terrain::generate_natural(seed);
        let t0 = crate::clock::Instant::now();
        let r = generate(&t);
        let secs = t0.elapsed().as_secs_f32();
        let count = |f: &dyn Fn(&Settlement) -> bool| r.settlements.iter().filter(|s| f(s)).count();
        let doors: Vec<&Opening> = r.buildings.iter().flat_map(|b| b.openings.iter()).filter(|o| !o.breach).collect();
        let rooms: usize = r.buildings.iter().map(|b| b.rooms.len()).sum();
        let reach = |radius: f32| r.buildings.iter().map(|b| b.reachable(radius).iter().filter(|x| **x).count()).sum::<usize>();
        // (7: a raptor; 13.5: a mid-sized hunter; 21: a big T. rex)
        let enter = r.buildings.iter().filter(|b| b.reachable(7.0).iter().any(|x| *x)).count();
        let rex = r.buildings.iter().filter(|b| b.reachable(21.0).iter().any(|x| *x)).count();
        let mut over = 0;
        for i in 0..r.buildings.len() {
            for j in i + 1..r.buildings.len() {
                over += r.buildings[i].overlaps(&r.buildings[j], 0.0) as usize;
            }
        }
        let wet = r.buildings.iter().filter(|b| b.kind != Kind::DryDock && !b.corners(0.0).iter().all(|c| dry(&t, c.0, c.1))).count();
        let onroad = r.buildings.iter().filter(|b| r.roads.iter().any(|q| q.pts.iter().any(|p| b.covers(p.0, p.1, 0.0)))).count();
        let land = t.elev.iter().filter(|e| **e >= SEA_LEVEL).count() as f32 * CELL_SIZE * CELL_SIZE;
        let used: f32 = r.settlements.iter().map(|s| s.hw * s.hh * 4.0).sum();
        let smallest = r.settlements.iter().filter(|s| matches!(s.site, Site::Town | Site::Port)).map(|s| r.buildings.iter().filter(|b| (b.x - s.x).hypot(b.y - s.y) < 2000.0).count()).min().unwrap_or(0);
        let mut big: Vec<Kind> = r.buildings.iter().map(|b| b.kind).filter(|k| (Kind::Market..=Kind::DryDock).contains(k)).collect();
        big.sort();
        let mut t = t;
        t.decks = r.piers.iter().flat_map(|p| p.decks()).collect();
        // a pier can be walked from the town's side of the front to the end of its head, and has sea for a boat beyond it
        let pier = r.piers.first().map_or("NO PIER".to_string(), |p| {
            let end = p.len + p.depth - 20.0;
            let line = (-15..=(end / 10.0) as i32).all(|i| { let q = p.to_world(0.0, i as f32 * 10.0); t.is_land(q.0, q.1) });
            let across = ((p.x0 / 10.0) as i32 + 1..(p.x1 / 10.0) as i32).all(|i| { let q = p.to_world(i as f32 * 10.0, end); t.on_deck(q.0, q.1) });
            let berth = (0..=8).all(|i| (1..8).all(|j| { let q = p.to_world(p.x0 + (p.x1 - p.x0) * i as f32 / 8.0, p.len + p.depth + j as f32 * 25.0); !t.is_land(q.0, q.1) }));
            let town = r.settlements.iter().find(|s| s.site == Site::Port).map_or(-1.0, |s| (s.x - p.x).hypot(s.y - p.y));
            let has: Vec<Kind> = r.buildings.iter().filter(|b| b.kind > Kind::DryDock).map(|b| b.kind).collect();
            format!("pier {:.0} long, {:.0} from the middle of town, front {} walk {} head {} berth {} {:?}", p.len + p.depth, town, p.quay.len() - 2, line, across, berth, has)
        });
        let portal = r.portal.map_or("NONE".to_string(), |p| {
            let m = middle(&t);
            let ring = |r: f32| (0..12).map(move |k| { let a = k as f32 * std::f32::consts::TAU / 12.0; (p.x + a.cos() * r, p.y + a.sin() * r) });
            let jungle = ring(120.0).chain(ring(250.0)).chain(ring(400.0)).filter(|q| t.biome_at(q.0, q.1) == Biome::Jungle).count();
            let (lo, hi) = ring(60.0).chain(ring(120.0)).map(|q| t.height_at(q.0, q.1)).fold((f32::MAX, f32::MIN), |(l, h), e| (l.min(e), h.max(e)));
            let wet = !ring(60.0).all(|q| dry(&t, q.0, q.1));
            let town = r.settlements.iter().map(|s| (s.x - p.x).hypot(s.y - p.y) - s.hw.max(s.hh)).fold(f32::MAX, f32::min);
            format!("at {:.0},{:.0}, off the middle {:+.0},{:+.0}, on {:?}, jungle round it {:.0}%, slope {:.3}, wet {}, settlement {:.0} off", p.x, p.y, p.x - m.0, p.y - m.1, t.biome_at(p.x, p.y), jungle as f32 / 0.36, (hi - lo) / 240.0, wet, town)
        });
        let docks = r.buildings.iter().filter(|b| b.kind == Kind::DryDock).count();
        // (a town or village with nowhere to drink within its bounds, or a river or lake just beyond)
        let thirsty = r.settlements.iter().filter(|s| s.site != Site::Outpost && !r.pools.iter().any(|p| (p.x - s.x).hypot(p.y - s.y) < s.hw.max(420.0))).count();
        let airport = r.settlements.iter().find(|s| s.site == Site::Airport).map_or("NONE".to_string(), |s| {
            let here: Vec<&Building> = r.buildings.iter().filter(|b| { let q = turn(b.x - s.x, b.y - s.y, -s.angle); q.0.abs() < s.hw && q.1.abs() < s.hh }).collect();
            let hangars = here.iter().filter(|b| b.kind == Kind::Hangar).count();
            format!("{} buildings, {} hangars, {} planes, road {}", here.len(), hangars, r.planes.len(), s.connected)
        });
        println!(
            "{:4}  {:5} {:8} {:8} {:6}  {:9} {:5}  {:5} {:5.0}  {:5.0}  {:9.0}/{:.0}  {:9}  {:8.0}  {:8} {:3} {:6}  {:13}  {:5.1}  {:5} {:6} {:15}  {:.1}  docks {}  big {:?}  {}  airport {}  portal {}",
            seed, count(&|s| matches!(s.site, Site::Town | Site::Port)), count(&|s| s.site == Site::Village), count(&|s| s.site == Site::Outpost), count(&|s| s.connected),
            r.buildings.len(), rooms, doors.len(), 100.0 * doors.iter().filter(|o| o.open).count() as f32 / doors.len() as f32,
            100.0 * enter as f32 / r.buildings.len() as f32, 100.0 * reach(7.0) as f32 / rooms as f32, 100.0 * reach(13.5) as f32 / rooms as f32, rex,
            100.0 * r.left / r.laid.max(1.0), over, wet, onroad, smallest, 100.0 * used / land, r.pools.len(), r.greens.len(), thirsty, secs, docks, big, pier, airport, portal
        );
    }
}
