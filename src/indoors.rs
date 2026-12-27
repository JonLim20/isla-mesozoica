// Buildings as the animals live with them (Jon, 23 Dec 2026): walls that stop them and hide them, finding a way
// through doors, bolting to rooms a hunter can't squeeze into, roofs for the night and the rain, and the places
// indoors they remember. ruins.rs lays the buildings out; this file is what they mean to an animal.
//
// Nothing here decides who may live: a room protects an animal only because its doorway is too narrow for the
// hunter outside.

use super::*;
use crate::ruins::{self, Drink, Green, Ruins, Use};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Half a wall's thickness.
pub const WALL: f32 = 3.0;
/// An animal is narrower across the shoulders than its body circle: what has to fit through a door.
pub const SHOULDER: f32 = 0.75;
/// Side of a cell of the ground plan that ways are planned on.
const CELL: f32 = 4.0;
/// Clear ground is measured up to this far from a wall.
const FAR: f32 = 40.0;
/// Walls are looked up by squares of this side.
const BUCKET: f32 = 64.0;
/// The map is divided into squares of this side to tell which built-up area, if any, a place is in.
const PATCH: f32 = 100.0;
/// Smallest shoulder ways are planned for (narrower bodies keep the same distance from walls).
const SLIM: f32 = 3.5;
/// A plan gives up after looking at this many cells, and heads for the nearest place to its goal found so far.
const PLAN_MAX: usize = 16_000;
/// How long an animal getting away from a hunter keeps to the way it chose round the buildings, in seconds.
const HOLDS_LINE: f32 = 1.5;
/// A plan's longest stride, in cells: from this near the edge of a built-up area it may not land on the very edge.
const EDGE: usize = 4;
/// Paving is noted in squares of this side.
const PAVE: f32 = 10.0;
/// How much faster an animal goes on paving.
pub const PAVED: f32 = 1.1;
/// How strongly a roof draws an animal looking for a bed, on the scale where thick undergrowth is worth 1.4 to a
/// small one; how much more when no hunter of its size could follow it in; and how much more in the rain.
const ROOF: f32 = 0.6;
const ROOF_SAFE: f32 = 0.8;
const ROOF_WET: f32 = 0.8;
/// Each good sleep in a favourite place adds this much to its pull, up to DEN_MAX of them.
const DEN_PULL: f32 = 0.6;
const DEN_MAX: u8 = 6;
/// How far it will go back to a favourite place to sleep.
const DEN_REACH: f32 = 1500.0;
/// Rain chills a small wet animal: it burns this much more food in the open.
const CHILL: f32 = 0.12;

/// How far an animal sees through a window, as a share of its sight: out from a dim room into the light, in from
/// outdoors, and from one room into the next. Through two windows it is the two shares multiplied; through more, nothing.
pub const LOOK_OUT: f32 = 0.7;
pub const LOOK_IN: f32 = 0.4;
pub const LOOK_ACROSS: f32 = 0.5;
/// The same shares for one kind of eye, and how much of the wall's thickness narrows its view.
pub struct Looks {
    pub out: f32,
    pub inwards: f32,
    pub across: f32,
    pub jamb: f32,
}
const ANIMAL: Looks = Looks { out: LOOK_OUT, inwards: LOOK_IN, across: LOOK_ACROSS, jamb: 1.0 };
const PANES_MAX: usize = 2;
/// An animal of less than this radius that is lying down is below the sill, and can't be seen through a window.
const SILL: f32 = 14.0;

/// A window in a wall: from and to, as shares of the wall's length, and which side of the wall is outdoors (the sign
/// of `side_of_line` there; 0: neither).
#[derive(Clone, Copy)]
struct Pane {
    from: f32,
    to: f32,
    out: f32,
}

/// Which side of the line through p and q the point is on: the sign tells.
fn side_of_line(px: f32, py: f32, qx: f32, qy: f32, x: f32, y: f32) -> f32 {
    (qx - px) * (y - py) - (qy - py) * (x - px)
}

#[derive(Clone)]
struct Site {
    /// The ground it takes up, and its buildings.
    ground: [f32; 4],
    members: Vec<usize>,
    ox: f32,
    oy: f32,
    w: usize,
    h: usize,
    bw: usize,
    bh: usize,
    /// Quarter-units of clear ground round each cell, up to FAR (0: wall, boulder or sea).
    clear: Vec<u8>,
    /// The same without the buildings.
    bare: Vec<u8>,
    /// The same measure of the tightest squeeze on the best way to each cell from the open country.
    reach: Vec<u8>,
    walls: Vec<(f32, f32, f32, f32)>,
    /// The windows in each of them.
    panes: Vec<Vec<Pane>>,
    /// Walls, and buildings, by square.
    wall_at: Vec<Vec<u16>>,
    house_at: Vec<Vec<u16>>,
}

#[derive(Clone)]
pub struct Nav {
    pub ruins: Ruins,
    /// Each building's walls in its own frame, closed doors left out (for drawing).
    pub walls: Vec<Vec<(f32, f32, f32, f32)>>,
    /// Each building's windows, in its own frame.
    pub windows: Vec<Vec<ruins::Window>>,
    /// The widest shoulder that can get from outdoors to each room of each building (0: shut off).
    pub fits: Vec<Vec<f32>>,
    /// Each building's ways in from the street: the ground just outside, and the widest shoulder that can get from
    /// there to each room.
    doors: Vec<Vec<Door>>,
    sites: Vec<Site>,
    patch: Vec<u16>,
    paved: Vec<u64>,
    decks: Vec<Deck>,
}

const PATCH_W: usize = (WORLD_W / PATCH) as usize + 1;
const PATCH_H: usize = (WORLD_H / PATCH) as usize + 1;
const PAVE_W: usize = (WORLD_W / PAVE) as usize + 1;
const PAVE_H: usize = (WORLD_H / PAVE) as usize + 1;

#[derive(Clone)]
struct Door {
    at: (f32, f32),
    /// The opening itself.
    gate: (f32, f32),
    fits: Vec<f32>,
    /// How far it is from here, room by room, to each opening of the building.
    far: Vec<f32>,
}

/// The way an animal is following.
#[derive(Clone)]
struct Route {
    goal: (f32, f32),
    /// What it was about when it set out.
    state: State,
    at: f32,
    k: usize,
    pts: Vec<(f32, f32)>,
    /// Whether it leads there, or at least on the way there.
    good: bool,
    /// Where it was about a second ago, to notice when it is wedged; and where it backs off to, until when.
    was: (f32, f32),
    was_at: f32,
    clear_to: (f32, f32),
    clear_t: f32,
    /// How often it has been wedged on this way.
    jams: u32,
}

/// Ways being followed, and working space for planning them.
#[derive(Clone, Default)]
pub struct Routes {
    held: HashMap<u32, Route>,
    cost: Vec<f32>,
    from: Vec<u32>,
    mark: Vec<u32>,
    turn: u32,
    /// Ways planned so far (for the reports).
    pub plans: u64,
}

/// Animal, its favourite place, and how attached to it it is.
pub type Dens = Vec<(u32, (f32, f32), u8)>;

/// A hunter hungrier than this doesn't wait about for a quarry it can't get at.
pub(super) const TOO_HUNGRY: f32 = 30.0;
/// How long a hunter stays at a door it has broken down but can't get through, before its aggression adds to it.
const VIGIL: f32 = 25.0;

/// From this Intelligence on it waits for the player much longer the better fed it is*: so many times as long again when it is this
/// much above `TOO_HUNGRY`.
const PATIENT: (f32, f32, f32) = (8.0, 4.0, 30.0);

/// A hunter outside a room its quarry is in.
#[derive(Clone, Copy, Default)]
pub struct Siege {
    /// How much longer it will stay (0: no such thing going on).
    pub left: f32,
    /// Lying in wait, not roaring.
    pub hidden: bool,
    /// The building, and the door it watches.
    pub b: usize,
    pub door: (f32, f32),
    /// Where it is going, which way round, and how long it stands (hidden: how long it may take to get there).
    pub at: (f32, f32),
    pub turn: f32,
    pub pause: f32,
    /// It has broken the door down and can't follow: it stands over the doorway.
    pub vigil: bool,
}

impl Siege {
    pub fn stand_over(&mut self, door: (f32, f32), agg: f32) {
        self.vigil = true;
        self.left = VIGIL + 2.0 * agg;
        self.door = door;
        self.pause = 0.0;
    }
}

pub fn shoulder(c: &Creature) -> f32 {
    if spy::killer::outsized(c) { spy::killer::SQUEEZES } else { c.radius() * SHOULDER }
}

/// What is still good of an earlier ground plan when one door has changed: the squares round that door and its building.
struct Changed {
    bare: Vec<u8>,
    clear: Vec<u8>,
    reach: Vec<u8>,
    round: [f32; 4],
    house: [f32; 4],
}

impl Site {
    fn holds(&self, x: f32, y: f32) -> bool {
        x > self.ox && y > self.oy && x < self.ox + self.w as f32 * CELL && y < self.oy + self.h as f32 * CELL
    }
    fn cell(&self, x: f32, y: f32) -> usize {
        let i = ((x - self.ox) / CELL).clamp(0.0, self.w as f32 - 1.0) as usize;
        let j = ((y - self.oy) / CELL).clamp(0.0, self.h as f32 - 1.0) as usize;
        j * self.w + i
    }
    fn centre(&self, i: usize) -> (f32, f32) {
        (self.ox + ((i % self.w) as f32 + 0.5) * CELL, self.oy + ((i / self.w) as f32 + 0.5) * CELL)
    }
    fn clear_at(&self, x: f32, y: f32) -> f32 {
        if self.holds(x, y) { self.clear[self.cell(x, y)] as f32 * 0.25 } else { FAR }
    }
    fn reach_at(&self, x: f32, y: f32) -> f32 {
        if self.holds(x, y) { self.reach[self.cell(x, y)] as f32 * 0.25 } else { FAR }
    }
    /// As `reach_at`, for a place that may itself be close up against a wall.
    fn reach_by(&self, x: f32, y: f32) -> f32 {
        // (from its own side of the wall)
        [(0.0, 0.0), (14.0, 0.0), (-14.0, 0.0), (0.0, 14.0), (0.0, -14.0)].iter().filter(|k| !self.wall_across(x, y, x + k.0, y + k.1)).map(|k| self.reach_at(x + k.0, y + k.1)).fold(0.0, f32::max)
    }
    /// How broad a body can come in from the edge to each cell: from the roomiest cells down to the tightest.
    /// (With an earlier answer and a building's square, only the ways into that square are looked for again.)
    fn ways_in(&self, was: Option<(Vec<u8>, [f32; 4])>) -> Vec<u8> {
        let mut open: Vec<Vec<u32>> = vec![Vec::new(); 256];
        let mut within = (0, 0, self.w, self.h);
        let mut reach = vec![0u8; self.clear.len()];
        if let Some((old, r)) = was {
            let (a, b) = (self.cell(r[0], r[1]), self.cell(r[2], r[3]));
            within = (a % self.w, a / self.w, b % self.w + 1, b / self.w + 1);
            reach = old;
            for y in within.1.saturating_sub(1)..(within.3 + 1).min(self.h) {
                for x in within.0.saturating_sub(1)..(within.2 + 1).min(self.w) {
                    let i = y * self.w + x;
                    if x >= within.0 && x < within.2 && y >= within.1 && y < within.3 {
                        reach[i] = 0;
                    } else if reach[i] > 0 {
                        open[reach[i] as usize].push(i as u32);
                    }
                }
            }
        }
        for i in 0..self.clear.len() {
            let (x, y) = (i % self.w, i / self.w);
            if (x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1) && self.clear[i] > 0 && x >= within.0 && x < within.2 && y >= within.1 && y < within.3 {
                reach[i] = self.clear[i];
                open[reach[i] as usize].push(i as u32);
            }
        }
        for g in (1..256).rev() {
            while let Some(i) = open[g].pop() {
                let (x, y) = ((i as usize % self.w) as i32, (i as usize / self.w) as i32);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < within.0 as i32 || ny < within.1 as i32 || nx >= within.2 as i32 || ny >= within.3 as i32 {
                        continue;
                    }
                    let j = ny as usize * self.w + nx as usize;
                    let r = self.clear[j].min(g as u8);
                    if r > reach[j] {
                        reach[j] = r;
                        open[r as usize].push(j as u32);
                    }
                }
            }
        }
        reach
    }
    fn bucket(&self, x: f32, y: f32) -> usize {
        let i = ((x - self.ox) / BUCKET).clamp(0.0, self.bw as f32 - 1.0) as usize;
        let j = ((y - self.oy) / BUCKET).clamp(0.0, self.bh as f32 - 1.0) as usize;
        j * self.bw + i
    }
    /// Every square a box touches.
    fn buckets(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> impl Iterator<Item = usize> {
        let (a, b) = (self.bucket(x0, y0), self.bucket(x1, y1));
        let bw = self.bw;
        (a / bw..=b / bw).flat_map(move |j| (a % bw..=b % bw).map(move |i| j * bw + i))
    }
    /// Whether a body with this much shoulder can walk the straight line.
    fn open(&self, ax: f32, ay: f32, bx: f32, by: f32, sh: f32) -> bool {
        let d = dist(ax, ay, bx, by);
        let (ux, uy) = ((bx - ax) / d.max(0.01), (by - ay) / d.max(0.01));
        let mut t = 0.0;
        // (it may itself be standing a little too close to a wall, so long as it isn't heading into it)
        let own = self.clear_at(ax, ay);
        while t < d {
            let c = self.clear_at(ax + ux * t, ay + uy * t);
            if c < sh && (t > 6.0 || c < own) {
                return false;
            }
            t += (c - sh - 2.0).max(3.0);
        }
        self.clear_at(bx, by) >= sh
    }
    /// Goes through the walls standing between two points, each once or more, until `f` says to stop (true).
    fn walls_across(&self, ax: f32, ay: f32, bx: f32, by: f32, mut f: impl FnMut(usize) -> bool) -> bool {
        let n = (dist(ax, ay, bx, by) / (BUCKET * 0.25)).ceil().max(1.0) as usize;
        let mut last = usize::MAX;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
            if !self.holds(x, y) {
                continue;
            }
            let b = self.bucket(x, y);
            if b == last {
                continue;
            }
            last = b;
            for &i in &self.wall_at[b] {
                let w = self.walls[i as usize];
                if side_of_line(w.0, w.1, w.2, w.3, ax, ay) * side_of_line(w.0, w.1, w.2, w.3, bx, by) < 0.0 && side_of_line(ax, ay, bx, by, w.0, w.1) * side_of_line(ax, ay, bx, by, w.2, w.3) < 0.0 && f(i as usize) {
                    return true;
                }
            }
        }
        false
    }
    fn wall_across(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.walls_across(ax, ay, bx, by, |_| true)
    }
    /// Whether a body this wide walking straight from a to b would meet a wall.
    fn walls_in_way(&self, a: (f32, f32), b: (f32, f32), sh: f32) -> bool {
        let d = dist(a.0, a.1, b.0, b.1).max(0.01);
        let (ux, uy) = ((b.0 - a.0) / d, (b.1 - a.1) / d);
        // (no further than this area goes)
        let l = d.min((self.w + self.h) as f32 * CELL);
        let (bx, by) = (a.0 + ux * l, a.1 + uy * l);
        [-sh, 0.0, sh].iter().any(|k| self.wall_across(a.0 - uy * k, a.1 + ux * k, bx - uy * k, by + ux * k))
    }
    /// How far (a share of its sight) an eye at a sees through wall `i` towards b: 0 where there is no window in the way.
    fn through(&self, i: usize, ax: f32, ay: f32, bx: f32, by: f32, eye: &Looks) -> f32 {
        if self.panes[i].is_empty() {
            return 0.0;
        }
        let w = self.walls[i];
        let (p, q) = (side_of_line(ax, ay, bx, by, w.0, w.1), side_of_line(ax, ay, bx, by, w.2, w.3));
        let at = p / (p - q);
        // the wall's own thickness narrows the view of anything not straight ahead
        let (lx, ly, dx, dy) = (w.2 - w.0, w.3 - w.1, bx - ax, by - ay);
        let slant = (lx * dx + ly * dy).abs() / (lx * dy - ly * dx).abs().max(0.001);
        let jamb = eye.jamb * WALL * slant / (lx * lx + ly * ly).sqrt().max(0.01);
        let from = side_of_line(w.0, w.1, w.2, w.3, ax, ay);
        self.panes[i].iter().find(|o| at > o.from + jamb && at < o.to - jamb).map_or(0.0, |o| if o.out == 0.0 { eye.across } else if o.out * from > 0.0 { eye.inwards } else { eye.out })
    }
}

impl Nav {
    /// The ground plan of one built-up area, with its doors as they stand.
    fn lay_out(bx: [f32; 4], members: &[usize], ruins: &Ruins, walls: &[Vec<(f32, f32, f32, f32)>], windows: &[Vec<ruins::Window>], terrain: &Terrain, rocks: &[Rock], was: Option<Changed>) -> Site {
        let (w, h) = ((bx[2] - bx[0]) as usize / CELL as usize, (bx[3] - bx[1]) as usize / CELL as usize);
        let (bw, bh) = ((w as f32 * CELL / BUCKET).ceil() as usize, (h as f32 * CELL / BUCKET).ceil() as usize);
        let mut s = Site { ground: bx, members: members.to_vec(), ox: bx[0], oy: bx[1], w, h, bw, bh, clear: vec![(FAR * 4.0) as u8; w * h], bare: Vec::new(), reach: Vec::new(), walls: Vec::new(), panes: Vec::new(), wall_at: vec![Vec::new(); bw * bh], house_at: vec![Vec::new(); bw * bh] };
        for &i in members {
            let b = &ruins.buildings[i];
            let shut = b.openings.iter().filter(|o| !o.open && !o.breach).map(|o| if o.vertical { (o.x, o.y - o.width * 0.5 - WALL, o.x, o.y + o.width * 0.5 + WALL) } else { (o.x - o.width * 0.5 - WALL, o.y, o.x + o.width * 0.5 + WALL, o.y) });
            for (k, q) in walls[i].iter().copied().chain(shut).enumerate() {
                let (p, r) = (b.to_world(q.0, q.1), b.to_world(q.2, q.3));
                s.walls.push((p.0, p.1, r.0, r.1));
                let len = (q.2 - q.0) + (q.3 - q.1);
                s.panes.push(windows[i].iter().filter(|o| o.wall == k).map(|o| {
                    let at = if o.vertical { o.y - q.1 } else { o.x - q.0 };
                    let (u, v) = if o.vertical { (o.x + o.out as f32, o.y) } else { (o.x, o.y + o.out as f32) };
                    Pane { from: (at - o.width * 0.5) / len, to: (at + o.width * 0.5) / len, out: if o.out == 0 { 0.0 } else { side_of_line(q.0, q.1, q.2, q.3, u, v).signum() } }
                }).collect());
            }
            let c = b.corners(8.0);
            let edge = |k: fn(&(f32, f32)) -> f32| (c.iter().map(k).fold(f32::MAX, f32::min), c.iter().map(k).fold(f32::MIN, f32::max));
            let (ex, ey) = (edge(|p| p.0), edge(|p| p.1));
            for k in s.buckets(ex.0, ey.0, ex.1, ey.1) {
                s.house_at[k].push(i as u16);
            }
        }
        for (i, q) in s.walls.iter().enumerate() {
            let pad = 34.0;
            for k in s.buckets(q.0.min(q.2) - pad, q.1.min(q.3) - pad, q.0.max(q.2) + pad, q.1.max(q.3) + pad) {
                s.wall_at[k].push(i as u16);
            }
        }
        // the ground plan: how much room there is either side of each cell
        let near = |s: &Site, x0: f32, y0: f32, x1: f32, y1: f32| {
            let (a, b) = (s.cell(x0, y0), s.cell(x1, y1));
            let w = s.w;
            (a / w..=b / w).flat_map(move |j| (a % w..=b % w).map(move |i| j * w + i))
        };
        // (the ground itself, rocks and water, which no door changes, is worked out once)
        let (bare, was, ways) = was.map_or((None, None, None), |c| (Some(c.bare), Some((c.clear, c.round)), Some((c.reach, c.house))));
        s.bare = bare.unwrap_or_else(|| {
            let mut bare = vec![(FAR * 4.0) as u8; w * h];
            for r in rocks {
                if !s.holds(r.x, r.y) {
                    continue;
                }
                let m = FAR + r.r;
                for i in near(&s, r.x - m, r.y - m, r.x + m, r.y + m) {
                    let (x, y) = s.centre(i);
                    let gap = ((dist(x, y, r.x, r.y) - r.r) * 4.0).clamp(0.0, 255.0) as u8;
                    bare[i] = bare[i].min(gap);
                }
            }
            for i in 0..bare.len() {
                let (x, y) = s.centre(i);
                if !terrain.is_land(x, y) {
                    bare[i] = 0;
                } else if terrain.on_deck(x, y) {
                    // (on a pier, broad animals keep to the middle)
                    let drop = (0..8).filter_map(|k| {
                        let (dy, dx) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                        (1..=(FAR / CELL) as i32).map(|m| m as f32 * CELL).find(|m| !terrain.is_land(x + dx * m, y + dy * m))
                    });
                    bare[i] = bare[i].min((drop.fold(FAR, f32::min) * 4.0) as u8);
                }
            }
            bare
        });
        s.clear.copy_from_slice(&s.bare);
        // (where only a door has changed, only the ground round it needs working out again)
        let mut round = (0, 0, w, h);
        if let Some((clear, r)) = was {
            let (a, b) = (s.cell(r[0], r[1]), s.cell(r[2], r[3]));
            round = (a % w, a / w, b % w + 1, b / w + 1);
            for (i, c) in clear.iter().enumerate() {
                if i % w < round.0 || i % w >= round.2 || i / w < round.1 || i / w >= round.3 {
                    s.clear[i] = *c;
                }
            }
        }
        let near = |s: &Site, x0: f32, y0: f32, x1: f32, y1: f32| {
            let (a, b) = (s.cell(x0, y0), s.cell(x1, y1));
            let w = s.w;
            ((a / w).max(round.1)..(b / w + 1).min(round.3)).flat_map(move |j| ((a % w).max(round.0)..(b % w + 1).min(round.2)).map(move |i| j * w + i))
        };
        for k in 0..s.walls.len() {
            let q = s.walls[k];
            let m = FAR + WALL + 3.0;
            for i in near(&s, q.0.min(q.2) - m, q.1.min(q.3) - m, q.0.max(q.2) + m, q.1.max(q.3) + m) {
                let (x, y) = s.centre(i);
                let gap = ((seg_dist(q.0, q.1, q.2, q.3, x, y) - WALL) * 4.0).clamp(0.0, 255.0) as u8;
                s.clear[i] = s.clear[i].min(gap);
            }
        }
        // (2 less than half the gap: nothing walks through a door by the skin of its teeth)
        for &i in members {
            let b = &ruins.buildings[i];
            for o in b.openings.iter().filter(|o| o.open || o.breach) {
                let (hx, hy) = if o.vertical { (WALL + 3.0, o.width * 0.5) } else { (o.width * 0.5, WALL + 3.0) };
                let (cx, cy) = b.to_world(o.x, o.y);
                let m = hx + hy;
                for i in near(&s, cx - m, cy - m, cx + m, cy + m) {
                    let (u, v) = b.to_local(s.centre(i).0, s.centre(i).1);
                    if (u - o.x).abs() < hx && (v - o.y).abs() < hy {
                        s.clear[i] = s.clear[i].min(((o.width * 0.5 - 2.0) * 4.0).clamp(0.0, 255.0) as u8);
                    }
                }
            }
        }
        s.reach = s.ways_in(ways);
        s
    }

    pub fn new(ruins: Ruins, terrain: &Terrain, rocks: &[Rock]) -> Nav {
        let walls: Vec<_> = ruins.buildings.iter().map(|b| b.walls()).collect();
        // ISLA_WINDOWS=off leaves the walls blank (for comparisons)
        let blank = matches!(std::env::var("ISLA_WINDOWS").ok().as_deref(), Some("off" | "0" | "no"));
        let windows: Vec<Vec<ruins::Window>> = ruins.buildings.iter().zip(&walls).map(|(b, w)| if blank { Vec::new() } else { b.windows(w) }).collect();
        // built-up areas: buildings whose surroundings overlap are taken together
        let mut boxes: Vec<([f32; 4], Vec<usize>)> = Vec::new();
        // (a pier is one too, with no walls: the way back from it has to be found round the water)
        let plots = ruins.buildings.iter().enumerate().map(|(i, b)| (b.corners(PATCH), vec![i])).chain(ruins.piers.iter().map(|p| (p.corners(), Vec::new())));
        for (c, member) in plots {
            let lo = |k: fn(&(f32, f32)) -> f32| (c.iter().map(k).fold(f32::MAX, f32::min) / PATCH).floor().max(0.0) * PATCH;
            let hi = |k: fn(&(f32, f32)) -> f32, top: f32| (c.iter().map(k).fold(0.0, f32::max) / PATCH).ceil().min((top / PATCH).ceil()) * PATCH;
            let mut new = ([lo(|p| p.0), lo(|p| p.1), hi(|p| p.0, WORLD_W), hi(|p| p.1, WORLD_H)], member);
            while let Some(k) = boxes.iter().position(|(o, _)| o[0] < new.0[2] && new.0[0] < o[2] && o[1] < new.0[3] && new.0[1] < o[3]) {
                let (o, m) = boxes.swap_remove(k);
                new.0 = [o[0].min(new.0[0]), o[1].min(new.0[1]), o[2].max(new.0[2]), o[3].max(new.0[3])];
                new.1.extend(m);
            }
            boxes.push(new);
        }
        let mut patch = vec![0u16; PATCH_W * PATCH_H];
        let mut sites = Vec::new();
        for (bx, mut members) in boxes {
            members.sort_unstable();
            sites.push(Nav::lay_out(bx, &members, &ruins, &walls, &windows, terrain, rocks, None));
            for j in (bx[1] / PATCH) as usize..(bx[3] / PATCH) as usize {
                for i in (bx[0] / PATCH) as usize..(bx[2] / PATCH) as usize {
                    if i < PATCH_W && j < PATCH_H {
                        patch[j * PATCH_W + i] = sites.len() as u16;
                    }
                }
            }
        }
        let mut paved = vec![0u64; PAVE_W * PAVE_H / 64 + 1];
        for r in &ruins.roads {
            let h = r.width * 0.5;
            for q in r.pts.windows(2) {
                let ((ax, ay), (bx, by)) = (q[0], q[1]);
                for j in ((ay.min(by) - h) / PAVE).max(0.0) as usize..=((ay.max(by) + h) / PAVE).max(0.0) as usize {
                    for i in ((ax.min(bx) - h) / PAVE).max(0.0) as usize..=((ax.max(bx) + h) / PAVE).max(0.0) as usize {
                        if i < PAVE_W && j < PAVE_H && seg_dist(ax, ay, bx, by, (i as f32 + 0.5) * PAVE, (j as f32 + 0.5) * PAVE) < h {
                            let k = j * PAVE_W + i;
                            paved[k / 64] |= 1 << (k % 64);
                        }
                    }
                }
            }
        }
        let decks = terrain.decks.clone();
        let mut nav = Nav { decks, ruins, walls, windows, fits: Vec::new(), doors: Vec::new(), sites, patch, paved };
        let all = nav.ruins.buildings.len();
        nav.fits = (0..all).map(|i| nav.fits_of(i)).collect();
        nav.doors = (0..all).map(|i| nav.doors_of(i)).collect();
        nav
    }

    /// The widest shoulder that can get to each room of building `i`.
    fn fits_of(&self, i: usize) -> Vec<f32> {
        let b = &self.ruins.buildings[i];
        let mut fits = widest(b, self, None);
        // (more exactly, going by the ground plan that ways are planned on)
        for (q, f) in b.rooms.iter().zip(&mut fits) {
            let (x, y) = b.to_world(q.mid().0, q.mid().1);
            if let Some(s) = self.sites.iter().find(|s| s.holds(x, y)) {
                // (anywhere in the room: there may be a boulder in the middle)
                let (n, m) = ((q.w() / 6.0) as usize, (q.h() / 6.0) as usize);
                let best = (1..n.max(2)).flat_map(|i| (1..m.max(2)).map(move |j| (i, j))).map(|(i, j)| {
                    let (x, y) = b.to_world(q.x0 + q.w() * i as f32 / n.max(2) as f32, q.y0 + q.h() * j as f32 / m.max(2) as f32);
                    s.reach_at(x, y)
                });
                *f = best.fold(0.0, f32::max);
            }
        }
        fits
    }

    /// The street doors of building `i` that something can come in by.
    fn doors_of(&self, i: usize) -> Vec<Door> {
        let b = &self.ruins.buildings[i];
        let free = |k: usize| b.openings[k].open || b.openings[k].breach;
        (0..b.openings.len()).filter(|&k| b.openings[k].b.is_none() && free(k)).map(|k| {
            let at = front(b, &b.openings[k]);
            let ground = self.site(at.0, at.1).map_or(FAR, |s| s.reach_at(at.0, at.1));
            let fits = widest(b, self, Some(k)).into_iter().map(|f| f.min(ground)).collect();
            let mut far = vec![f32::MAX; b.openings.len()];
            far[k] = 0.0;
            for _ in 0..b.rooms.len() {
                for m in 0..far.len() {
                    for n in (0..far.len()).filter(|&n| n != m && free(n) && free(m)) {
                        let (o, q) = (&b.openings[m], &b.openings[n]);
                        if far[m] < f32::MAX && [Some(o.a), o.b].iter().any(|r| r.is_some() && (*r == Some(q.a) || *r == q.b)) {
                            far[n] = far[n].min(far[m] + dist(o.x, o.y, q.x, q.y));
                        }
                    }
                }
            }
            Door { at, gate: b.to_world(b.openings[k].x, b.openings[k].y), fits, far }
        }).collect()
    }

    /// Opens or shuts openings, each given as its building and its number there (a gap in a wall that is blocked up counts as shut).
    fn change(&mut self, which: &[(usize, usize)], open: bool, breach: bool, terrain: &Terrain, rocks: &[Rock]) {
        for &(b, k) in which {
            let o = &mut self.ruins.buildings[b].openings[k];
            (o.open, o.breach) = (open, breach);
        }
        let mut all: Vec<usize> = which.iter().map(|w| w.0).collect();
        all.dedup();
        for i in 0..self.sites.len() {
            if self.sites[i].members.iter().any(|m| all.contains(m)) {
                let was = if let [(b, k)] = *which {
                    let h = &self.ruins.buildings[b];
                    let (o, m) = (&h.openings[k], FAR + WALL * 2.0 + 14.0 + h.openings[k].width);
                    let (x, y) = h.to_world(o.x, o.y);
                    let s = &mut self.sites[i];
                    let c = h.corners(16.0);
                    let edge = |k: fn(&(f32, f32)) -> f32| (c.iter().map(k).fold(f32::MAX, f32::min), c.iter().map(k).fold(f32::MIN, f32::max));
                    let (ex, ey) = (edge(|p| p.0), edge(|p| p.1));
                    Some(Changed { bare: std::mem::take(&mut s.bare), clear: std::mem::take(&mut s.clear), reach: std::mem::take(&mut s.reach), round: [x - m, y - m, x + m, y + m], house: [ex.0.min(x - m), ey.0.min(y - m), ex.1.max(x + m), ey.1.max(y + m)] })
                } else {
                    None
                };
                let s = Nav::lay_out(self.sites[i].ground, &self.sites[i].members, &self.ruins, &self.walls, &self.windows, terrain, rocks, was);
                self.sites[i] = s;
            }
        }
        for b in all {
            self.fits[b] = self.fits_of(b);
            self.doors[b] = self.doors_of(b);
        }
    }

    fn site(&self, x: f32, y: f32) -> Option<&Site> {
        let (i, j) = ((x / PATCH).max(0.0) as usize, (y / PATCH).max(0.0) as usize);
        let k = *self.patch.get(j.min(PATCH_H - 1) * PATCH_W + i.min(PATCH_W - 1))?;
        if k == 0 { None } else { Some(&self.sites[k as usize - 1]) }
    }

    /// Whether this is in or close by a settlement.
    pub fn built_up(&self, x: f32, y: f32) -> bool {
        self.site(x, y).is_some()
    }

    /// The ground plans boiled down to a number, for the tests.
    pub fn plan_sum(&self) -> u64 {
        self.sites.iter().flat_map(|s| s.clear.iter().chain(&s.reach)).fold(0u64, |a, &b| a.wrapping_mul(1_000_003).wrapping_add(b as u64))
    }

    /// Clear ground round a place (up to FAR), for the tests; and whether nothing at all is built near it.
    pub fn room_to_stand(&self, x: f32, y: f32) -> f32 {
        self.site(x, y).map_or(FAR, |s| s.clear_at(x, y))
    }
    /// How broad a body can get to (x, y) from the open country.
    pub fn way_in(&self, x: f32, y: f32) -> f32 {
        self.site(x, y).map_or(FAR, |s| s.reach_at(x, y))
    }
    pub fn far_from_all(&self, x: f32, y: f32) -> bool {
        self.ruins.buildings.iter().all(|b| dist(b.x, b.y, x, y) > 700.0)
    }

    pub fn on_pier(&self, x: f32, y: f32) -> bool {
        self.decks.iter().any(|d| d.holds(x, y))
    }

    pub fn on_paving(&self, x: f32, y: f32) -> bool {
        let k = ((y / PAVE).max(0.0) as usize).min(PAVE_H - 1) * PAVE_W + ((x / PAVE).max(0.0) as usize).min(PAVE_W - 1);
        self.paved[k / 64] >> (k % 64) & 1 == 1
    }

    /// The building and room a place is in.
    pub fn room_at(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let s = self.site(x, y)?;
        s.house_at[s.bucket(x, y)].iter().find_map(|&b| {
            let (u, v) = self.ruins.buildings[b as usize].to_local(x, y);
            self.ruins.buildings[b as usize].rooms.iter().position(|r| u > r.x0 && u < r.x1 && v > r.y0 && v < r.y1).map(|r| (b as usize, r))
        })
    }

    /// The widest shoulder that can walk to (x, y) from outdoors: no limit in the open.
    pub fn width_to(&self, x: f32, y: f32) -> f32 {
        self.room_at(x, y).map_or(f32::MAX, |(b, r)| self.fits[b][r])
    }

    /// Goes through the built-up areas between two points until `f` says to stop (true).
    fn sites_across(&self, ax: f32, ay: f32, bx: f32, by: f32, mut f: impl FnMut(&Site) -> bool) -> bool {
        let n = (dist(ax, ay, bx, by) / (PATCH * 0.5)).ceil().max(1.0) as usize;
        let mut last = 0;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
            let (i, j) = ((x / PATCH).max(0.0) as usize, (y / PATCH).max(0.0) as usize);
            let s = self.patch[j.min(PATCH_H - 1) * PATCH_W + i.min(PATCH_W - 1)];
            if s != 0 && s != last {
                last = s;
                if f(&self.sites[s as usize - 1]) {
                    return true;
                }
            }
        }
        false
    }

    /// Whether a wall or a shut door stands between two points (a window is no way through).
    pub fn wall_between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.sites_across(ax, ay, bx, by, |s| s.wall_across(ax, ay, bx, by))
    }

    /// How far an eye at a sees towards b past the buildings, as a share of its sight: 1 with no wall in the way (or
    /// through an open door), less through a window, 0 when a wall or a shut door hides it.
    pub fn view_share(&self, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        self.view_share_of(ax, ay, bx, by, &ANIMAL)
    }

    pub fn view_share_of(&self, ax: f32, ay: f32, bx: f32, by: f32, eye: &Looks) -> f32 {
        let (mut share, mut n) = (1.0, 0);
        // (a wall is listed in every square it passes: each window counts once)
        let mut been = [(usize::MAX, usize::MAX); PANES_MAX];
        let hidden = self.sites_across(ax, ay, bx, by, |s| {
            let site = s as *const Site as usize;
            s.walls_across(ax, ay, bx, by, |i| {
                if been.contains(&(site, i)) {
                    return false;
                }
                let k = s.through(i, ax, ay, bx, by, eye);
                if k <= 0.0 || n == PANES_MAX {
                    return true;
                }
                been[n] = (site, i);
                n += 1;
                share *= k;
                false
            })
        });
        if hidden { 0.0 } else { share }
    }

    /// The shoulder `c` makes its way with: one that has grown up in a room squeezes out by the way it came in.
    fn squeeze(&self, c: &Creature) -> f32 {
        shoulder(c).min(self.width_to(c.x, c.y)).max(SLIM)
    }

    /// The door `c` would watch for an animal in room `r` of building `b` (the nearest way out of the building, or of the
    /// room if `c` is in the same building), and which way is out.
    fn door_to(&self, b: usize, r: usize, c: &Creature) -> ((f32, f32), f32) {
        let h = &self.ruins.buildings[b];
        let inside = self.room_at(c.x, c.y).map(|k| k.0) == Some(b);
        let best = h.openings.iter().filter(|o| (o.open || o.breach) && if inside { o.a == r || o.b == Some(r) } else { o.b.is_none() }).map(|o| (o, h.to_world(o.x, o.y))).min_by(|p, q| dist(p.1 .0, p.1 .1, c.x, c.y).total_cmp(&dist(q.1 .0, q.1 .1, c.x, c.y)));
        let Some((o, at)) = best else { return ((h.x, h.y), (c.y - h.y).atan2(c.x - h.x)) };
        let m = h.rooms[if inside { r } else { o.a }].mid();
        let away = if o.vertical { (o.x - m.0, 0.0) } else { (0.0, o.y - m.1) };
        (at, away.1.atan2(away.0) + h.angle)
    }

    /// Just outside the nearest street door that `c`, in a room, can get out by.
    pub(super) fn way_out(&self, c: &Creature) -> Option<(f32, f32)> {
        let (b, r) = self.room_at(c.x, c.y)?;
        let sh = self.squeeze(c);
        self.doors[b].iter().filter(|d| d.fits[r] >= sh).map(|d| d.at).min_by(|p, q| dist(p.0, p.1, c.x, c.y).total_cmp(&dist(q.0, q.1, c.x, c.y)))
    }

    /// Whether `c` could walk to (x, y), as far as doors go.
    pub fn can_get_to(&self, c: &Creature, x: f32, y: f32) -> bool {
        let w = self.width_to(x, y);
        let sh = shoulder(c);
        if w == f32::MAX {
            // (ground shut in between buildings)
            let Some(s) = self.site(x, y) else { return true };
            return s.reach_by(x, y) >= sh || s.reach_by(c.x, c.y) < sh;
        }
        w >= sh || (w < f32::MAX && self.room_at(x, y) == self.room_at(c.x, c.y))
    }

    /// The nearest place to (gx, gy), on the way back from it to (x, y), where a body this wide could stand.
    fn standing(&self, s: &Site, x: f32, y: f32, gx: f32, gy: f32, sh: f32) -> (f32, f32) {
        let d = dist(x, y, gx, gy);
        let own = self.room_at(x, y);
        let shut_in = s.reach_by(x, y) < sh;
        let fits = |px: f32, py: f32| s.clear_at(px, py) >= sh && (shut_in || s.reach_at(px, py) >= sh || own.is_some() && self.room_at(px, py) == own);
        let mut t = 0.0;
        let mut straight = (x, y);
        while t < d {
            let (px, py) = (gx + (x - gx) * t / d, gy + (y - gy) * t / d);
            if fits(px, py) {
                straight = (px, py);
                break;
            }
            t += CELL;
        }
        // (up to the last unit of the way: a door it means to break down lies in the wall itself)
        let walled = |px: f32, py: f32| {
            let l = dist(px, py, gx, gy).max(1.0);
            s.wall_across(px, py, gx + (px - gx) / l, gy + (py - gy) / l)
        };
        if t < 30.0 && !walled(straight.0, straight.1) {
            return straight;
        }
        // (something close up against a wall is come at from its own side of the wall, not from behind it; and on this side of
        // the door, if it can: not in some house, or outside one it is shut in)
        let ring = (1..=8).flat_map(|k| (0..16).map(move |i| (k as f32 * 6.0, i as f32 * std::f32::consts::TAU / 16.0)));
        let cost = |p: &(f32, f32, f32)| p.0 * 100.0 + dist(p.1, p.2, x, y) * 0.1 + if self.room_at(p.1, p.2) != own { 10_000.0 } else { 0.0 };
        let spots = ring.map(|(r, a)| (r, gx + a.cos() * r, gy + a.sin() * r)).filter(|p| fits(p.1, p.2) && !walled(p.1, p.2));
        spots.min_by(|p, q| cost(p).total_cmp(&cost(q))).map_or(straight, |p| (p.1, p.2))
    }

    /// The way from (x, y) to (gx, gy), out by the best door of the building it is in and in by the best door of the one
    /// it is going to. Unless `whole`, only the first part of a long way.
    fn plan_way(&self, rt: &mut Routes, s: &Site, x: f32, y: f32, gx: f32, gy: f32, sh: f32, whole: bool) -> (Vec<(f32, f32)>, f32, bool) {
        rt.plans += 1;
        let (from, to) = (self.room_at(x, y), self.room_at(gx, gy));
        let mut stops = Vec::new();
        if from.map(|r| r.0) != to.map(|r| r.0) {
            // (indoors as the rooms lie, outdoors as the crow flies)
            let inside = |b: usize, r: usize, d: &Door, px: f32, py: f32| {
                let h = &self.ruins.buildings[b];
                let (u, v) = h.to_local(px, py);
                h.openings.iter().zip(&d.far).filter(|(o, _)| o.a == r || o.b == Some(r)).map(|(o, f)| f + dist(o.x, o.y, u, v)).fold(f32::MAX, f32::min)
            };
            let mut at = (x, y);
            if let Some((b, r)) = from {
                let way = |d: &Door| inside(b, r, d, x, y) + dist(d.at.0, d.at.1, gx, gy);
                if let Some(d) = self.doors[b].iter().filter(|d| d.fits[r] >= sh).min_by(|p, q| way(p).total_cmp(&way(q))) {
                    at = d.at;
                    stops.push(at);
                }
            }
            if let Some((b, r)) = to {
                let way = |d: &Door| dist(at.0, at.1, d.at.0, d.at.1) + inside(b, r, d, gx, gy);
                if let Some(d) = self.doors[b].iter().filter(|d| d.fits[r] >= sh).min_by(|p, q| way(p).total_cmp(&way(q))) {
                    if dist(d.gate.0, d.gate.1, x, y) > dist(d.gate.0, d.gate.1, d.at.0, d.at.1) + 6.0 {
                        stops.push(d.at);
                    }
                }
            }
        }
        stops.push((gx, gy));
        let (mut pts, mut len, mut at) = (Vec::new(), 0.0, (x, y));
        for (qx, qy) in stops {
            let (leg, l, there) = self.plan(rt, s, at.0, at.1, qx, qy, sh, whole);
            at = leg.last().copied().unwrap_or(at);
            pts.extend(leg);
            len += l;
            if !there {
                // (no way by those doors, or not the right ones: whatever way there is)
                let other = self.plan(rt, s, x, y, gx, gy, sh, whole);
                return if other.2 || pts.is_empty() { other } else { (pts, len, false) };
            }
            if !whole && len > 380.0 {
                break;
            }
        }
        // (by a door it can't get on from after all, the first part of the way may lead round and back to where it stands, and
        // from there it would set out again and again: then whatever way there is)
        if from != to && dist(at.0, at.1, x, y) < 80.0 && dist(at.0, at.1, gx, gy) > (dist(x, y, gx, gy) - 10.0).max(12.0) {
            return self.plan(rt, s, x, y, gx, gy, sh, whole);
        }
        (pts, len, true)
    }

    /// The way from (x, y) to (gx, gy) for a body this wide, as a few straight legs, and its length; or as near as it
    /// found in PLAN_MAX cells.
    fn plan(&self, rt: &mut Routes, s: &Site, x: f32, y: f32, gx: f32, gy: f32, sh: f32, whole: bool) -> (Vec<(f32, f32)>, f32, bool) {
        let n = s.w * s.h;
        if rt.mark.len() < n {
            rt.mark.resize(n, 0);
            rt.cost.resize(n, 0.0);
            rt.from.resize(n, 0);
        }
        rt.turn = rt.turn.wrapping_add(1);
        if rt.turn == 0 {
            rt.mark.iter_mut().for_each(|m| *m = 0);
            rt.turn = 1;
        }
        let turn = rt.turn;
        let (start, goal) = (s.cell(x, y), s.cell(gx, gy));
        let far = |i: usize| {
            let (a, b) = s.centre(i);
            dist(a, b, gx, gy)
        };
        let mut heap = BinaryHeap::new();
        rt.cost[start] = 0.0;
        rt.mark[start] = turn;
        heap.push((Reverse(0u32), start as u32, 0.0f32.to_bits()));
        let (mut best, mut best_d) = (start, far(start));
        let start_d = best_d;
        let goal_room = self.room_at(gx, gy);
        let inside = s.holds(gx, gy);
        let (mut looked, mut clear_run, mut partway) = (0, false, false);
        while let Some((_, i, g)) = heap.pop() {
            let i = i as usize;
            let g = f32::from_bits(g);
            if g > rt.cost[i] + 0.01 {
                continue;
            }
            let d = far(i);
            if d < best_d {
                (best, best_d) = (i, d);
            }
            looked += 1;
            if i == goal || looked > PLAN_MAX {
                break;
            }
            // (far enough to be going on with: it will look again on the way; but not in some other building, which may
            // be a dead end)
            if !whole && g > 380.0 && d < start_d - 200.0 && self.room_at(s.centre(i).0, s.centre(i).1).map_or(true, |r| goal_room.map_or(false, |q| q.0 == r.0)) {
                (best, partway) = (i, true);
                break;
            }
            // (out of the built-up area, bound for somewhere beyond it: with the buildings behind it, or it would stand at the
            // edge for ever, sent back to where it is)
            if !inside && s.clear[i] as f32 * 0.25 >= sh && (i % s.w < EDGE || i / s.w < EDGE || i % s.w + EDGE >= s.w || i / s.w + EDGE >= s.h) && !s.walls_in_way(s.centre(i), (gx, gy), sh) {
                (best, partway) = (i, true);
                break;
            }
            // (round the corner, with nothing more in the way: no need to look further)
            let room = s.clear[i] as f32 * 0.25 - sh;
            if room >= 0.0 && (looked % 6 == 0 || d < room) {
                let (a, b) = s.centre(i);
                if s.open(a, b, gx, gy, sh) {
                    (best, clear_run) = (i, true);
                    break;
                }
            }
            let (cx, cy) = ((i % s.w) as i32, (i / s.w) as i32);
            // (big strides over open ground, on a coarser grid; cell by cell among the walls)
            let k = if room >= CELL * 6.0 { 4 } else if room >= CELL * 3.0 { 2 } else { 1 };
            let (ox, oy) = (cx % k, cy % k);
            let on_grid = ox == 0 && oy == 0;
            let strides = [(k, 0), (-k, 0), (0, k), (0, -k), (k, k), (k, -k), (-k, k), (-k, -k)];
            let to_grid = [(-ox, -oy)];
            // (along the water's edge, where the ground gives out all at once, a stride may be too long: then a step)
            let steps = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
            let shut = |dx: i32, dy: i32| {
                let (nx, ny) = (cx + dx, cy + dy);
                nx < 0 || ny < 0 || nx >= s.w as i32 || ny >= s.h as i32 || (s.clear[ny as usize * s.w + nx as usize] as f32) * 0.25 < sh
            };
            let long = if on_grid { &strides[..] } else { &to_grid[..] };
            let short = k > 1 && long.iter().any(|&(dx, dy)| shut(dx, dy));
            for &(dx, dy) in long.iter().chain(if short { &steps[..] } else { &[] }) {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= s.w as i32 || ny >= s.h as i32 {
                    continue;
                }
                let j = ny as usize * s.w + nx as usize;
                let clear = s.clear[j] as f32 * 0.25;
                // (one jammed against a wall may step along it until it is clear)
                if clear < sh && !(g < 10.0 && clear > 0.0 && s.clear[j] >= s.clear[i]) {
                    continue;
                }
                // (it keeps off the walls where there is room to)
                let tight = 1.0 + 0.6 * (1.0 - (clear - sh) / 10.0).clamp(0.0, 1.0);
                let c = g + CELL * ((dx * dx + dy * dy) as f32).sqrt() * tight;
                if rt.mark[j] != turn || c < rt.cost[j] - 0.01 {
                    rt.mark[j] = turn;
                    rt.cost[j] = c;
                    rt.from[j] = i as u32;
                    heap.push((Reverse(((c + far(j) * 1.5) * 16.0) as u32), j as u32, c.to_bits()));
                }
            }
        }
        let mut cells = vec![(gx, gy)];
        if clear_run {
            cells.push(s.centre(best));
        } else if best != goal {
            cells[0] = s.centre(best);
        }
        let there = clear_run || partway || best_d < CELL * 1.5 || best == goal;
        let mut i = best;
        while i != start {
            cells.push(s.centre(i));
            i = rt.from[i] as usize;
        }
        cells.reverse();
        // straighten it into legs
        let (mut pts, mut len) = (Vec::new(), 0.0);
        let (mut px, mut py) = (x, y);
        let mut k = 0;
        while k < cells.len() {
            let mut to = k;
            let mut hop = 16;
            while hop > 0 {
                while to + hop < cells.len() && s.open(px, py, cells[to + hop].0, cells[to + hop].1, sh) {
                    to += hop;
                }
                hop /= 2;
            }
            len += dist(px, py, cells[to].0, cells[to].1);
            (px, py) = cells[to];
            pts.push((px, py));
            k = to + 1;
        }
        (pts, len, there)
    }

    /// The next point of the way it is following; None at the end of it, or when it has to think again.
    fn follow(&self, rt: &mut Routes, s: &Site, c: &Creature, r: &mut Route, sh: f32, now: f32) -> Option<(f32, f32)> {
        if now < r.clear_t {
            return Some(r.clear_to);
        }
        let last = r.pts.len().checked_sub(1);
        let Some(last) = last else { return Some((c.x, c.y)) };
        while r.k < last && s.open(c.x, c.y, r.pts[r.k + 1].0, r.pts[r.k + 1].1, sh) {
            r.k += 1;
        }
        let near = dist(c.x, c.y, r.pts[r.k].0, r.pts[r.k].1);
        if r.k == last && near < 12.0 {
            return if r.good { None } else { Some(r.pts[r.k]) };
        }
        // (at a corner it can't quite see round from where it stands)
        if r.k < last && near < 3.0 {
            r.k += 1;
        }
        // (wedged: it backs off to where there is more room)
        if now - r.was_at > 1.0 {
            let stuck = dist(c.x, c.y, r.was.0, r.was.1) < 3.0 && now - r.was_at < 2.0;
            (r.was, r.was_at) = ((c.x, c.y), now);
            if stuck {
                r.jams += 1;
                // (still wedged though it backed off, and nearly there: the others are in its way, and it waits its turn)
                if r.jams % 2 == 0 && dist(c.x, c.y, r.goal.0, r.goal.1) < 90.0 && matches!(c.state, State::Sheltering | State::Sentry | State::Migrating | State::CalmGrazing | State::Wandering | State::SeekingShelter) {
                    (r.clear_to, r.clear_t) = ((c.x, c.y), now + 4.0);
                    return Some(r.clear_to);
                }
                let a0 = (c.id % 8) as f32;
                r.clear_to = (0..8).map(|k| (a0 + k as f32) * std::f32::consts::FRAC_PI_4).map(|a| (c.x + a.cos() * 12.0, c.y + a.sin() * 12.0)).filter(|p| !s.wall_across(c.x, c.y, p.0, p.1)).max_by(|p, q| s.clear_at(p.0, p.1).total_cmp(&s.clear_at(q.0, q.1)))?;
                r.clear_t = now + 0.8;
                return Some(r.clear_to);
            }
        }
        let p = r.pts[r.k];
        if s.open(c.x, c.y, p.0, p.1, sh) || now - r.at < 0.4 {
            return Some(p);
        }
        // (pushed off its line: back to it by the shortest way)
        let (mut pts, _, there) = self.plan(rt, s, c.x, c.y, p.0, p.1, sh, true);
        if !there || pts.is_empty() {
            return None;
        }
        rt.plans += 1;
        pts.extend_from_slice(&r.pts[r.k + 1..]);
        (r.pts, r.k) = (pts, 0);
        Some(r.pts[0])
    }

    /// Where `c` should head right now to get to (gx, gy), if anything built is in its way.
    fn next_step(&self, rt: &mut Routes, c: &Creature, gx: f32, gy: f32, now: f32) -> Option<(f32, f32)> {
        let s = self.site(c.x, c.y)?;
        let sh = self.squeeze(c);
        // (one keeping out of a hunter's way looks for the best line anew every moment, now a little to this side, now to that.
        // In the open that evens out, but round a building each line has a way of its own: it holds to one for a while)
        if matches!(c.state, State::Fleeing | State::Wary) {
            if let Some(mut r) = rt.held.remove(&c.id) {
                let next = r.pts.get(r.k).copied().unwrap_or((c.x, c.y));
                let at_foe = (next.0 - c.x) * (c.fx - c.x) + (next.1 - c.y) * (c.fy - c.y) > 0.5 * dist(next.0, next.1, c.x, c.y) * dist(c.fx, c.fy, c.x, c.y);
                if r.good && r.state == c.state && (0.0..HOLDS_LINE).contains(&(now - r.at)) && !at_foe && dist(r.goal.0, r.goal.1, gx, gy) < dist(c.x, c.y, gx, gy) * 0.8 {
                    if let Some(to) = self.follow(rt, s, c, &mut r, sh, now) {
                        rt.held.insert(c.id, r);
                        return Some(to);
                    }
                } else {
                    rt.held.insert(c.id, r);
                }
            }
        }
        if s.open(c.x, c.y, gx, gy, sh) {
            return None;
        }
        // (boulders and water in the way are for its ordinary steering: only walls need a way worked out, and piers)
        let pier = self.on_pier(c.x, c.y) != self.on_pier(gx, gy) || self.on_pier(c.x, c.y) && s.holds(gx, gy);
        if !pier && !s.walls_in_way((c.x, c.y), (gx, gy), sh) {
            return None;
        }
        let far = dist(c.x, c.y, gx, gy);
        if let Some(mut r) = rt.held.remove(&c.id) {
            // (it keeps to the way it chose, or it would dither between two doors; one that led nowhere it soon gives up)
            let age = now - r.at;
            if age >= 0.0 && age < if r.good { 40.0 } else { 5.0 } && dist(r.goal.0, r.goal.1, gx, gy) < (far * 0.15).max(12.0) {
                let to = self.follow(rt, s, c, &mut r, sh, now);
                if to.is_some() {
                    rt.held.insert(c.id, r);
                    return to;
                }
            }
        }
        let (tx, ty) = if s.holds(gx, gy) { self.standing(s, c.x, c.y, gx, gy, sh) } else { (gx, gy) };
        // (no way to get any nearer: rather than stand there it goes on as it would in open country, and one jammed in too narrow
        // a gap first backs out to where there is room)
        if dist(tx, ty, c.x, c.y) < CELL && dist(gx, gy, c.x, c.y) > 12.0 {
            if s.clear_at(c.x, c.y) >= sh {
                // (unless nothing presses it: then it stops where it is, or it would go on bumping into the wall)
                let idle = matches!(c.state, State::Wandering | State::Migrating | State::CalmGrazing | State::Sentry | State::GuardingNest | State::Resting | State::Answering | State::Sheltering | State::Irate);
                return (idle && s.wall_across(c.x, c.y, gx, gy)).then_some((c.x, c.y));
            }
            let ring = (1..=6).flat_map(|k| (0..12).map(move |i| (k as f32 * 8.0, i as f32 * std::f32::consts::TAU / 12.0)));
            return ring.map(|(d, a)| (c.x + a.cos() * d, c.y + a.sin() * d)).find(|p| s.clear_at(p.0, p.1) >= sh + 1.0 && !s.wall_across(c.x, c.y, p.0, p.1));
        }
        // (at the edge of a pier, bound for somewhere out at sea: this is as near as it gets)
        if pier && dist(c.x, c.y, tx, ty) < 12.0 {
            return None;
        }
        let (pts, _, good) = self.plan_way(rt, s, c.x, c.y, tx, ty, sh, false);
        if !good && self.room_at(gx, gy).is_none() && self.room_at(c.x, c.y).map_or(true, |(b, r)| self.fits[b][r] < SLIM) {
            return None;
        }
        let first = pts.first().copied();
        if rt.held.len() > 3000 {
            rt.held.retain(|_, r| now - r.at < 20.0);
        }
        rt.held.insert(c.id, Route { goal: (gx, gy), state: c.state, at: now, k: 0, pts, good, was: (c.x, c.y), was_at: now, clear_to: (0.0, 0.0), clear_t: 0.0, jams: 0 });
        Some(first.unwrap_or((c.x, c.y)))
    }

    /// Walls are solid: where a body moving from (x, y) to (nx, ny) really ends up.
    fn stop(&self, c: &Creature, x: f32, y: f32, mut nx: f32, mut ny: f32) -> (f32, f32) {
        // (a doorway a hair too narrow is still too narrow)
        if self.width_to(nx, ny) < shoulder(c) && self.room_at(nx, ny) != self.room_at(x, y) && self.width_to(nx, ny) < self.width_to(x, y) {
            return (x, y);
        }
        let Some(s) = self.site(nx, ny).or_else(|| self.site(x, y)) else { return (nx, ny) };
        let sh = shoulder(c).min(self.width_to(x, y)).max(2.0);
        let near = &s.wall_at[s.bucket(nx, ny)];
        if s.clear_at(nx, ny) < sh + 4.0 {
            let min = sh + WALL;
            for _ in 0..4 {
                let mut hit = false;
                for &i in near {
                    let w = s.walls[i as usize];
                    let (dx, dy) = (w.2 - w.0, w.3 - w.1);
                    let t = (((nx - w.0) * dx + (ny - w.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
                    let (px, py) = (w.0 + dx * t, w.1 + dy * t);
                    let d = dist(nx, ny, px, py);
                    if d < min && d > 0.001 {
                        nx = px + (nx - px) / d * min;
                        ny = py + (ny - py) / d * min;
                        hit = true;
                    }
                }
                if !hit {
                    break;
                }
            }
            // (a gap too narrow for it)
            let gap = |x: f32, y: f32| near.iter().map(|&i| { let w = s.walls[i as usize]; seg_dist(w.0, w.1, w.2, w.3, x, y) }).fold(200.0, f32::min) - WALL;
            let g = gap(nx, ny);
            if g < sh - 0.6 && g < gap(x, y) {
                return (x, y);
            }
        }
        if s.wall_across(x, y, nx, ny) {
            return (x, y);
        }
        (nx, ny)
    }

    /// Where a round body `sh` across each way, stepping from (x, y) to (nx, ny), comes to rest against the walls: it slides along
    /// them and round their ends. (`stop` is the animals' own way, which halts at a tight corner.)
    fn slide(&self, x: f32, y: f32, mut nx: f32, mut ny: f32, sh: f32) -> (f32, f32) {
        let Some(s) = self.site(nx, ny).or_else(|| self.site(x, y)) else { return (nx, ny) };
        let min = sh + WALL;
        for _ in 0..8 {
            // (the nearest wall first)
            let hit = s.wall_at[s.bucket(nx, ny)].iter().filter_map(|&i| {
                let w = s.walls[i as usize];
                let (dx, dy) = (w.2 - w.0, w.3 - w.1);
                let t = (((nx - w.0) * dx + (ny - w.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
                let (px, py) = (w.0 + dx * t, w.1 + dy * t);
                let d = dist(nx, ny, px, py);
                (d < min - 0.01 && d > 0.001).then_some((d, px, py))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((d, px, py)) = hit else { break };
            nx = px + (nx - px) / d * min;
            ny = py + (ny - py) / d * min;
        }
        if s.wall_across(x, y, nx, ny) { (x, y) } else { (nx, ny) }
    }

    /// What a place is called: "a hospital ward".
    pub fn place_name(&self, x: f32, y: f32) -> Option<String> {
        let Some((b, r)) = self.room_at(x, y) else { return self.on_pier(x, y).then(|| "pier".to_string()) };
        let b = &self.ruins.buildings[b];
        let house = b.kind.name();
        Some(match b.rooms[r].kind {
            _ if b.rooms.len() == 1 => house.to_string(),
            Use::Room => format!("{} room", house),
            Use::Hall => format!("{} hall", house),
            Use::Corridor => format!("{} corridor", house),
            Use::Ward => format!("{} ward", house),
            Use::Class => format!("{} classroom", house),
            Use::Office => format!("{} office", house),
            Use::Store => format!("{} storeroom", house),
            Use::Basin => format!("{} basin", house),
        })
    }
}

/// The ground just outside a street door.
fn front(b: &ruins::Building, o: &ruins::Opening) -> (f32, f32) {
    let r = b.rooms[o.a];
    let k = o.width * 0.5 + WALL + 2.0;
    let (u, v) = if o.vertical { (o.x + if o.x > r.mid().0 { k } else { -k }, o.y) } else { (o.x, o.y + if o.y > r.mid().1 { k } else { -k }) };
    b.to_world(u, v)
}

/// The widest shoulder that can get from outdoors to each room, going by its doors and rooms.
/// (with `only`, coming in by that one opening).
fn widest(b: &ruins::Building, nav: &Nav, only: Option<usize>) -> Vec<f32> {
    let mut fits = vec![0.0f32; b.rooms.len()];
    let room = |i: usize| b.rooms[i].w().min(b.rooms[i].h()) * 0.5 - WALL - 1.0;
    // (a door onto the street is no wider than the ground in front of it: the house next door may be close)
    let ahead = |o: &ruins::Opening| {
        let (x, y) = front(b, o);
        nav.room_to_stand(x, y) - 1.0
    };
    loop {
        let mut grew = false;
        for (_, o) in b.openings.iter().enumerate().filter(|(k, o)| (o.open || o.breach) && (o.b.is_some() || only.map_or(true, |n| n == *k))) {
            // (2 less than half the gap: nothing walks through a door by the skin of its teeth)
            let gap = o.width * 0.5 - 2.0;
            let from = o.b.map_or_else(|| ahead(o), |k| fits[k]);
            let to = from.min(gap).min(room(o.a));
            if to > fits[o.a] {
                fits[o.a] = to;
                grew = true;
            }
            if let Some(k) = o.b {
                let to = fits[o.a].min(gap).min(room(k));
                if to > fits[k] {
                    fits[k] = to;
                    grew = true;
                }
            }
        }
        if !grew {
            return fits;
        }
    }
}

/// The share of the hunting kinds whose grown members are too broad for a way this wide.
fn keeps_out(width: f32) -> f32 {
    const HUNTERS: [usize; 6] = [VELO, DEINO, UTAH, BARY, CARN, TREX];
    HUNTERS.iter().filter(|&&h| SPECIES[h].base_radius * SHOULDER > width).count() as f32 / HUNTERS.len() as f32
}

impl World {
    // ------------------------------------------------------------ setting the buildings out

    /// Set abandoned settlements out on a new island, before any animal arrives: nothing grows through the floors, and
    /// gardens and parks have run wild round them.
    pub(super) fn settle(&mut self) {
        // ISLA_BUILDINGS=off starts an island without them (for comparisons)
        if matches!(std::env::var("ISLA_BUILDINGS").ok().as_deref(), Some("off" | "0" | "no")) {
            return;
        }
        let r = ruins::generate(&self.terrain);
        self.trees.retain(|t| !r.built_on(t.x, t.y, 20.0) && !r.portal.is_some_and(|p| p.under(t)));
        self.plants.retain(|t| t.kind >= FISH || !r.built_on(t.x, t.y, 8.0));
        self.cover.retain(|t| !r.built_on(t.x, t.y, 20.0));
        self.rocks.retain(|t| !r.built_on(t.x, t.y, t.r + 45.0));
        self.rocks.extend(r.planes.iter().flat_map(|p| p.body().map(|(x, y, r)| Rock { x, y, r, kind: ruins::PLANE }).collect::<Vec<_>>()));
        self.rocks.extend(r.portal.iter().flat_map(|p| p.body()).map(|(x, y, r)| Rock { x, y, r, kind: ruins::PORTAL }));
        let mut rng = Rng::new(self.terrain.seed as u64 + 77);
        for &(x, y, g) in &r.greens {
            match g {
                Green::Tree | Green::Fruit => {
                    let r = if g == Green::Tree { rng.range(20.0, 32.0) } else { rng.range(12.0, 16.0) };
                    let kind = if g == Green::Tree { rng.below(2) as u8 } else { 3 };
                    self.trees.push(Tree { x, y, r, kind, foliage: r * 1.6, max: r * 1.6 });
                }
                Green::Shrub => self.plants.push(Plant { x, y, food: 26.0, max: 30.0, kind: if rng.chance(0.5) { P_FRUIT } else { P_FERN }, vigor: 1.0 }),
            }
        }
        self.plant_grid.clear();
        self.tree_grid.clear();
        self.cover_grid.clear();
        self.rock_grid.clear();
        for (i, p) in self.plants.iter().enumerate() {
            self.plant_grid.insert(i as u32, p.x, p.y);
        }
        for (i, p) in self.trees.iter().enumerate() {
            self.tree_grid.insert(i as u32, p.x, p.y);
        }
        for (i, p) in self.cover.iter().enumerate() {
            self.cover_grid.insert(i as u32, p.x, p.y);
        }
        for (i, p) in self.rocks.iter().enumerate() {
            self.rock_grid.insert(i as u32, p.x, p.y);
        }
        self.build(r);
    }

    /// Put these buildings on the island as it stands (a new one, or one just loaded).
    pub fn build(&mut self, r: Ruins) {
        self.terrain.decks = r.piers.iter().flat_map(|p| p.decks()).collect();
        self.nav = Some(std::sync::Arc::new(Nav::new(r, &self.terrain, &self.rocks)));
        self.routes = Routes::default();
    }

    /// Small animals make their homes indoors too: a den in about one building in three that a hunter of small game
    /// can get into.
    pub(super) fn indoor_dens(&mut self) {
        let Some(nav) = self.nav.clone() else { return };
        self.colonies.retain(|c| !nav.ruins.built_on(c.x, c.y, 10.0));
        let mut rng = Rng::new(self.terrain.seed as u64 * 7 + 191);
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            let rooms: Vec<usize> = (0..h.rooms.len()).filter(|&r| nav.fits[b][r] >= 6.0 && h.rooms[r].kind != Use::Basin && h.rooms[r].kind != Use::Corridor).collect();
            if rooms.is_empty() || !rng.chance(0.35) {
                continue;
            }
            // (the darker corners: storerooms first)
            let r = rooms.iter().copied().find(|&r| h.rooms[r].kind == Use::Store).unwrap_or(rooms[rng.below(rooms.len())]);
            let q = h.rooms[r];
            let side = |rng: &mut Rng, a: f32, b: f32| if rng.chance(0.5) { a + 16.0f32.min((b - a) * 0.5) } else { b - 16.0f32.min((b - a) * 0.5) };
            let (u, v) = (side(&mut rng, q.x0, q.x1), side(&mut rng, q.y0, q.y1));
            let (x, y) = h.to_world(u, v);
            self.den_at(x, y, &mut rng);
        }
    }

    /// Any animal set down inside a building that it couldn't have walked into is moved outside.
    pub(super) fn turn_out(&mut self) {
        let Some(nav) = self.nav.clone() else { return };
        for c in self.creatures.iter_mut() {
            let Some(s) = nav.site(c.x, c.y) else { continue };
            let sh = shoulder(c).max(SLIM);
            if nav.width_to(c.x, c.y) >= sh && s.clear_at(c.x, c.y) >= sh {
                continue;
            }
            'out: for ring in 1..60 {
                for k in 0..12 {
                    let a = k as f32 * std::f32::consts::TAU / 12.0;
                    let (x, y) = (c.x + a.cos() * ring as f32 * 12.0, c.y + a.sin() * ring as f32 * 12.0);
                    if nav.room_at(x, y).is_none() && s.clear_at(x, y) >= sh && self.terrain.is_land(x, y) {
                        (c.x, c.y) = (x, y);
                        break 'out;
                    }
                }
            }
        }
    }

    /// Favourite sleeping places, for the save.
    pub fn dens_out(&self) -> Dens {
        self.creatures.iter().filter(|c| c.den_n > 0).map(|c| (c.id, c.den, c.den_n)).collect()
    }
    pub fn dens_in(&mut self, all: Dens) {
        let all: HashMap<u32, ((f32, f32), u8)> = all.into_iter().map(|d| (d.0, (d.1, d.2))).collect();
        for c in self.creatures.iter_mut() {
            if let Some(d) = all.get(&c.id) {
                (c.den, c.den_n) = *d;
            }
        }
    }

    // ------------------------------------------------------------ walls and ways

    /// Opens or shuts a door (only the spy has hands for it, or something breaking it down to get at him).
    pub(super) fn set_door(&mut self, b: usize, k: usize, open: bool, breach: bool) {
        self.set_doors(&[(b, k)], open, breach);
    }

    pub(super) fn set_doors(&mut self, which: &[(usize, usize)], open: bool, breach: bool) {
        let Some(mut nav) = self.nav.take() else { return };
        std::sync::Arc::make_mut(&mut nav).change(which, open, breach, &self.terrain, &self.rocks);
        self.nav = Some(nav);
        self.routes = Routes::default();
    }

    pub fn wall_between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.nav.as_ref().map_or(false, |n| n.wall_between(ax, ay, bx, by))
    }
    /// How far one can see from a to b past the buildings, as a share of one's sight (see `Nav::view_share`). It
    /// asks nothing about who is looking, so it serves the animals and a player alike.
    pub fn view_share(&self, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        self.nav.as_ref().map_or(1.0, |n| n.view_share(ax, ay, bx, by))
    }
    /// The same for `c` looking at `o`: a small animal lying down is hidden below a window's sill.
    pub(super) fn view_of(&self, c: &Creature, o: &Creature) -> f32 {
        let k = self.view_share(c.x, c.y, o.x, o.y);
        let low = o.radius() < SILL && matches!(o.state, State::Sleeping | State::Resting | State::Freezing | State::LyingInWait);
        if k < 1.0 && low { 0.0 } else { k }
    }
    /// Whether doors let `c` walk to (x, y).
    pub fn can_get_to(&self, c: &Creature, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(true, |n| n.can_get_to(c, x, y))
    }
    /// Whether a foot put down here falls on paving or a floor, not earth.
    pub fn hard_ground(&self, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(false, |n| n.on_paving(x, y) || n.room_at(x, y).is_some())
    }
    pub fn indoors(&self, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(false, |n| n.room_at(x, y).is_some())
    }
    /// Where `c` must head now to reach its goal, when walls are in the way.
    pub(super) fn way_round(&mut self, c: &Creature) -> Option<(f32, f32)> {
        let nav = self.nav.as_ref()?;
        nav.next_step(&mut self.routes, c, c.tx, c.ty, self.time)
    }
    pub(super) fn walls_stop(&self, c: &Creature, nx: f32, ny: f32) -> (f32, f32) {
        self.nav.as_ref().map_or((nx, ny), |n| n.stop(c, c.x, c.y, nx, ny))
    }
    pub(super) fn slide_along(&self, x: f32, y: f32, nx: f32, ny: f32, sh: f32) -> (f32, f32) {
        self.nav.as_ref().map_or((nx, ny), |n| n.slide(x, y, nx, ny, sh))
    }
    pub(super) fn paving(&self, c: &Creature) -> f32 {
        if self.nav.as_ref().map_or(false, |n| n.on_paving(c.x, c.y)) { PAVED } else { 1.0 }
    }
    /// The nearest place to drink from a settlement's ponds, fountains and troughs.
    pub(super) fn town_water(&self, x: f32, y: f32, ok: impl Fn(f32, f32) -> bool) -> Option<(f32, f32, f32)> {
        let nav = self.nav.as_ref()?;
        nav.ruins
            .pools
            .iter()
            .map(|p| {
                let d = dist(x, y, p.x, p.y);
                let edge = p.r * if p.kind == Drink::Pond { 0.85 } else { 1.0 };
                if d <= edge { (x, y, 0.0) } else { (p.x + (x - p.x) / d * edge, p.y + (y - p.y) / d * edge, d - edge) }
            })
            .filter(|w| ok(w.0, w.1))
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }
    /// Whether the broadest animal could get to the water's edge here: not in a room, or shut in between walls.
    pub(super) fn can_drink_at(&self, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(true, |n| n.way_in(x, y) >= 18.0 && n.room_at(x, y).is_none())
    }
    pub(super) fn in_town_water(&self, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(false, |n| n.ruins.pools.iter().any(|p| dist(x, y, p.x, p.y) < p.r))
    }

    // ------------------------------------------------------------ out of a hunter's reach

    /// The shoulders of the hunters `c` is running from: those it can see, or the one that raised the alarm.
    fn pursuers(&self, c: &Creature) -> Vec<(f32, f32, f32, f32)> {
        let mut out: Vec<(f32, f32, f32, f32)> = self.seen_predators(c, c.vision()).iter().filter(|h| h.girth > 0.0).map(|h| (h.x, h.y, h.girth, h.pace)).collect();
        if out.is_empty() {
            if let Some(o) = self.sight_of(c).and_then(|s| s.danger).and_then(|d| d.3).and_then(|id| self.get(id)) {
                out.push((o.x, o.y, shoulder(o), o.def().max_speed * o.speed_mult() * 1.15));
            }
        }
        out
    }

    /// Whether `c` stands in a room none of these hunters can squeeze into.
    fn out_of_reach(&self, c: &Creature, hunters: &[(f32, f32, f32, f32)]) -> bool {
        let Some(nav) = &self.nav else { return false };
        let w = nav.width_to(c.x, c.y);
        w < f32::MAX && hunters.iter().all(|h| h.2 > w)
    }

    /// A place indoors to run to. An animal judges the doorways it can see, and any it has slept behind, against the
    /// breadth of the hunter: the cleverer it is, the more often it thinks of it. It goes only if it would get to
    /// every point of the way before the hunter could. Caught in a room the hunter can follow it into, it makes for
    /// the way out that the hunter is not on.
    pub(super) fn bolt_hole(&mut self, c: &mut Creature) -> Option<(f32, f32)> {
        let nav = self.nav.clone()?;
        if aquatic(c.sp) || desperate_need(c) {
            return None;
        }
        if c.hole_t > 0.0 {
            return if c.hole.0 >= 0.0 { Some(c.hole) } else { None };
        }
        let here = nav.room_at(c.x, c.y);
        let int = c.stat(INT);
        let reach = (180.0 + 45.0 * int).min(c.vision());
        let Some(s) = nav.site(c.x, c.y).or_else(|| nav.site(c.x + (c.x - c.fx).signum() * reach * 0.6, c.y + (c.y - c.fy).signum() * reach * 0.6)) else { return None };
        // (decided once in a while, not every moment)
        // (once on its way to a doorway it doesn't think better of it)
        let set = c.hole.0 >= 0.0 && self.indoors(c.hole.0, c.hole.1) && dist(c.x, c.y, c.hole.0, c.hole.1) < reach;
        c.hole = (-1.0, -1.0);
        c.hole_t = 1.5;
        if here.is_none() && !set && !self.rng.chance(0.25 + 0.075 * int) {
            c.hole_t = 5.0;
            return None;
        }
        let hunters = self.pursuers(c);
        if hunters.is_empty() {
            return None;
        }
        let sh = shoulder(c).max(SLIM);
        let mut spots: Vec<(f32, f32, f32)> = Vec::new();
        let mut seen = Vec::new();
        for k in s.buckets(c.x - reach, c.y - reach, c.x + reach, c.y + reach) {
            for &b in &s.house_at[k] {
                if !seen.contains(&b) {
                    seen.push(b);
                }
            }
        }
        for &b in &seen {
            let h = &nav.ruins.buildings[b as usize];
            for (r, q) in h.rooms.iter().enumerate() {
                let w = nav.fits[b as usize][r];
                if w < sh || here == Some((b as usize, r)) || hunters.iter().any(|p| p.2 <= w) {
                    continue;
                }
                let (mx, my) = q.mid();
                let (x, y) = h.to_world(mx, my);
                let d = dist(x, y, c.x, c.y);
                if d < reach * 1.2 {
                    spots.push((x, y, d));
                }
            }
        }
        // (a room it has slept in, it knows without seeing)
        if c.den_n > 0 && nav.can_get_to(c, c.den.0, c.den.1) && hunters.iter().all(|p| p.2 > nav.width_to(c.den.0, c.den.1)) {
            let d = dist(c.den.0, c.den.1, c.x, c.y);
            if d < 700.0 && nav.site(c.den.0, c.den.1).map_or(false, |q| std::ptr::eq(q, s)) {
                spots.push((c.den.0, c.den.1, d * 0.8));
            }
        }
        spots.sort_by(|a, b| a.2.total_cmp(&b.2));
        spots.truncate(5);
        let safe = spots.len();
        if here.is_some() {
            // the ways out, whichever side
            let b = &nav.ruins.buildings[here.unwrap().0];
            let out = (b.w + b.h) * 0.5 + 60.0;
            for k in 0..5 {
                let a = (c.y - c.fy).atan2(c.x - c.fx) + k as f32 * std::f32::consts::TAU / 5.0;
                spots.push((b.x + a.cos() * out, b.y + a.sin() * out, 0.0));
            }
        }
        let pace = c.def().max_speed * c.speed_mult() * (0.6 + 0.4 * c.growth());
        let mut best: Option<((f32, f32), f32)> = None;
        for (i, &(x, y, _)) in spots.iter().enumerate() {
            if i >= safe && best.is_some() {
                break;
            }
            let (pts, len, there) = nav.plan_way(&mut self.routes, s, c.x, c.y, x, y, sh, true);
            if i < safe && !there {
                continue;
            }
            // would any hunter be there first?
            let (mut px, mut py, mut run, mut cut) = (c.x, c.y, 0.0, false);
            for &(qx, qy) in &pts {
                let l = dist(px, py, qx, qy);
                let n = (l / 40.0).ceil().max(1.0);
                for j in 1..=n as usize {
                    let t = j as f32 / n;
                    let (ax, ay) = (px + (qx - px) * t, py + (qy - py) * t);
                    let mine = (run + l * t) / pace;
                    cut |= hunters.iter().any(|h| (dist(h.0, h.1, ax, ay) - h.2).max(0.0) / h.3.max(20.0) < mine * 0.95 && nav.width_to(ax, ay) >= h.2);
                }
                run += l;
                (px, py) = (qx, qy);
            }
            let score = len + if cut { 3000.0 } else { 0.0 };
            if (i < safe && cut) || best.map_or(false, |b| b.1 <= score) {
                continue;
            }
            best = Some(((x, y), score));
        }
        let ((x, y), _) = best?;
        c.hole = (x, y);
        c.hole_t = if self.out_of_reach_at(x, y, &hunters) { 6.0 } else { 2.5 };
        if self.out_of_reach_at(x, y, &hunters) {
            self.probe.bolted[c.sp] += 1;
        }
        Some(c.hole)
    }
    fn out_of_reach_at(&self, x: f32, y: f32, hunters: &[(f32, f32, f32, f32)]) -> bool {
        self.nav.as_ref().map_or(false, |n| { let w = n.width_to(x, y); w < f32::MAX && hunters.iter().all(|h| h.2 > w) })
    }

    /// Whether it has reached the room it ran for, its hunter lost from sight on the way: it stops there too.
    pub(super) fn made_it(&self, c: &mut Creature) -> bool {
        let Some(nav) = &self.nav else { return false };
        if c.hole.0 < 0.0 || nav.width_to(c.x, c.y) == f32::MAX || nav.room_at(c.x, c.y) != nav.room_at(c.hole.0, c.hole.1) {
            return false;
        }
        c.hide_t = c.hide_t.max(10.0 + 2.0 * c.stat(INT));
        true
    }

    /// In a room the hunter can't get into, an animal stops running: it keeps away from the door and waits until the
    /// hunter has been gone a while (longer for a clever one), or hunger or thirst drives it out.
    pub(super) fn hold_out(&mut self, c: &mut Creature, danger: bool, dt: f32, frac: &mut f32) -> bool {
        if self.nav.is_none() || (!danger && c.hide_t <= 0.0) || desperate_need(c) {
            return false;
        }
        // (still in the doorway, with the hunter out of sight round the jamb: it goes on in)
        if !danger && c.hole.0 >= 0.0 && !self.indoors(c.x, c.y) && dist(c.x, c.y, c.hole.0, c.hole.1) < 150.0 && self.indoors(c.hole.0, c.hole.1) {
            c.hide_t -= dt;
            c.state = State::HoldingOut;
            (c.tx, c.ty) = c.hole;
            *frac = 1.0;
            return true;
        }
        let hunters = self.pursuers(c);
        // (it knows a hunter is about but can't see it from in here: it waits)
        let danger = danger && !(hunters.is_empty() && c.hide_t > 0.0);
        if (danger && hunters.is_empty()) || !self.indoors(c.x, c.y) || !self.out_of_reach(c, &hunters) {
            return false;
        }
        if danger {
            if c.state != State::HoldingOut {
                self.probe.held_out[c.sp] += 1;
            }
            c.hide_t = 10.0 + 2.0 * c.stat(INT);
        } else {
            c.hide_t -= dt;
        }
        c.flee_t = 0.0;
        c.has_bed = false;
        c.state = State::HoldingOut;
        // (just inside the door is no place to stop)
        let nav = self.nav.clone().unwrap();
        let (b, r) = nav.room_at(c.x, c.y).unwrap();
        let h = &nav.ruins.buildings[b];
        let door = h.openings.iter().filter(|o| (o.open || o.breach) && (o.a == r || o.b == Some(r))).map(|o| h.to_world(o.x, o.y)).min_by(|p, q| dist(p.0, p.1, c.x, c.y).total_cmp(&dist(q.0, q.1, c.x, c.y)));
        (c.tx, c.ty) = (c.x, c.y);
        if door.map_or(false, |d| dist(d.0, d.1, c.x, c.y) < 38.0) {
            let (mx, my) = h.rooms[r].mid();
            let m = h.to_world(mx, my);
            c.hole = m;
            c.hole_t = 3.0;
            if dist(m.0, m.1, c.x, c.y) > 12.0 {
                (c.tx, c.ty) = m;
                *frac = 1.0;
            }
        }
        true
    }

    // ------------------------------------------------------------ outside the door

    /// The hunter's side of it: its quarry has got into a room it is too big for. It roars and circles the building, or,
    /// the cleverer it is the more often, slips out of sight near the door and waits for the quarry to come out. One too
    /// hungry to stay looks for something else. A pack does what the first of it does.
    /// None: nothing of the sort, the hunt goes on. Some(false): it has given this one up.
    pub(super) fn besiege(&mut self, c: &mut Creature, prey: &Creature, vision: f32, group: Option<usize>, dt: f32, frac: &mut f32) -> Option<bool> {
        let nav = self.nav.clone()?;
        let shut_out = !nav.can_get_to(c, prey.x, prey.y);
        if c.siege.left <= 0.0 {
            // (it has to be near enough to hear and smell it in there)
            if !shut_out || c.sp == DSUC || dist(c.x, c.y, prey.x, prey.y) > 300.0 {
                return None;
            }
            let (b, r) = nav.room_at(prey.x, prey.y)?;
            if c.hunger < TOO_HUNGRY {
                self.probe.sieges[2] += 1;
                return Some(self.lift_siege(c, group, 2.0));
            }
            let int = c.stat(INT);
            // (after the spy, whose doors give way, even most of the cunning ones try the door)
            let mate = self.creatures.iter().find(|o| o.id != c.id && o.alive && c.group.is_some() && o.group == c.group && o.siege.left > 0.0 && o.target_id == c.target_id).map(|o| o.siege.hidden);
            let hidden = mate.unwrap_or_else(|| self.rng.chance(((int - 3.0) * 0.16).clamp(0.0, 0.95) * if self.is_spy(prey.id) { 0.4 } else { 1.0 }));
            let (door, out) = nav.door_to(b, r, c);
            // (a very clever one that isn't hungry has all the time in the world for him*)
            let patient = if self.is_spy(prey.id) && int >= PATIENT.0 { 1.0 + PATIENT.1 * ((c.hunger - TOO_HUNGRY) / PATIENT.2).clamp(0.0, 1.0) } else { 1.0 };
            c.siege = Siege { left: if hidden { (8.0 + 6.5 * int) * patient } else { 12.0 + 1.5 * c.stat(AGG) }, hidden, b, door, turn: if c.id % 2 == 0 { 1.0 } else { -1.0 }, ..Siege::default() };
            self.probe.sieges[hidden as usize] += 1;
            if hidden {
                c.siege.at = self.hiding_place(c, &nav, door, out);
                c.siege.pause = 12.0;
            } else {
                c.vocal_cd = c.vocal_cd.min(0.5);
                c.siege.at = (c.x, c.y);
            }
        }
        if !shut_out && self.can_see(c, prey, vision * 1.3) {
            // out it comes
            self.probe.sieges[3 + c.siege.hidden as usize] += 1;
            c.siege.left = 0.0;
            return None;
        }
        c.siege.left -= dt;
        if c.siege.left <= 0.0 || (c.hunger < TOO_HUNGRY - 3.0 && !c.siege.vigil) {
            return Some(self.lift_siege(c, group, 8.0));
        }
        let door = c.siege.door;
        c.siege.pause -= dt;
        (c.tx, c.ty) = (c.x, c.y);
        if c.siege.hidden {
            if c.siege.pause > 0.0 && dist(c.x, c.y, c.siege.at.0, c.siege.at.1) > 14.0 {
                c.state = State::Sneaking;
                (c.tx, c.ty) = c.siege.at;
                *frac = 0.5;
            } else {
                c.siege.pause = 0.0;
                c.state = State::LyingInWait;
                c.heading = (door.1 - c.y).atan2(door.0 - c.x);
                *frac = 0.0;
            }
            return Some(true);
        }
        c.state = State::Besieging;
        if c.vocal_cd <= 0.0 {
            c.vocal_cd = self.rng.range(4.5, 8.0);
            c.siege.pause = 1.4;
            self.fx_as(Fx::Roar, c.x, c.y, c.sp, (door.1 - c.y).atan2(door.0 - c.x), c.radius() * 4.0, Some(heard::SHUT_OUT));
        }
        if c.siege.pause > 0.0 {
            c.heading = (door.1 - c.y).atan2(door.0 - c.x);
            *frac = 0.0;
            return Some(true);
        }
        if let Some(at) = self.batters_at(c.id) {
            // (the door between it and the spy)
            c.siege.at = at;
        } else if dist(c.x, c.y, c.siege.at.0, c.siege.at.1) < 35.0 || c.siege.pause < -3.5 {
            c.siege.pause = 0.0;
            c.siege.at = self.next_round(c, &nav);
        }
        (c.tx, c.ty) = c.siege.at;
        *frac = 0.6;
        Some(true)
    }

    fn lift_siege(&mut self, c: &mut Creature, group: Option<usize>, rest: f32) -> bool {
        if let Some(gi) = group {
            if self.groups[gi].hunt_target == c.target_id {
                self.groups[gi].hunt_target = None;
            }
        }
        c.siege.left = 0.0;
        c.target_id = None;
        c.committed_to = None;
        c.hunt_rest = rest;
        false
    }

    /// Somewhere `c` could stand, outdoors or in the building it is in.
    fn standing_room(&self, c: &Creature, nav: &Nav, x: f32, y: f32) -> bool {
        nav.room_at(x, y).map(|k| k.0) == nav.room_at(c.x, c.y).map(|k| k.0) && nav.room_to_stand(x, y) >= shoulder(c) && nav.can_get_to(c, x, y) && self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) < 0.3
    }

    /// The next point on its way round the building (or, inside it, to and fro before the door).
    fn next_round(&self, c: &mut Creature, nav: &Nav) -> (f32, f32) {
        let h = &nav.ruins.buildings[c.siege.b];
        if c.siege.vigil || nav.room_at(c.x, c.y).map(|k| k.0) == Some(c.siege.b) {
            c.siege.turn = -c.siege.turn;
            let (dx, dy) = c.siege.door;
            let a = (c.y - dy).atan2(c.x - dx);
            return [1.0, 0.6, 0.3].iter().map(|k| a + c.siege.turn * k).map(|a| (dx + a.cos() * 80.0, dy + a.sin() * 80.0)).find(|p| self.standing_room(c, nav, p.0, p.1)).unwrap_or((c.x, c.y));
        }
        // (an oval that just clears the corners)
        let pad = shoulder(c) + 14.0;
        let (rx, ry) = (h.w * 0.707 + pad, h.h * 0.707 + pad);
        let (lx, ly) = h.to_local(c.x, c.y);
        let a = (ly / ry).atan2(lx / rx);
        for turn in [c.siege.turn, -c.siege.turn] {
            for k in [0.5, 0.8, 1.1] {
                let a = a + turn * k;
                let (x, y) = h.to_world(a.cos() * rx, a.sin() * ry);
                if self.standing_room(c, nav, x, y) {
                    c.siege.turn = turn;
                    return (x, y);
                }
            }
        }
        (c.x, c.y)
    }

    /// Undergrowth in sight of the door, or else close against the wall beside it, where it can't be seen from inside.
    fn hiding_place(&self, c: &Creature, nav: &Nav, door: (f32, f32), out: f32) -> (f32, f32) {
        let front = (door.0 + out.cos() * 22.0, door.1 + out.sin() * 22.0);
        let mut near = Vec::new();
        self.cover_grid.query(door.0, door.1, 220.0, &mut near);
        let mut spots: Vec<(f32, f32, f32)> = near.iter().map(|&i| self.cover[i as usize]).map(|v| (v.x, v.y, dist(v.x, v.y, door.0, door.1))).filter(|v| v.2 > 50.0 && v.2 < 220.0 && self.standing_room(c, nav, v.0, v.1) && !nav.wall_between(front.0, front.1, v.0, v.1)).collect();
        spots.sort_by(|a, b| a.2.total_cmp(&b.2));
        if !spots.is_empty() {
            let s = spots[c.id as usize % spots.len().min(3)];
            return (s.0, s.1);
        }
        let (r, side) = (c.radius(), if c.id % 2 == 0 { 1.0 } else { -1.0 });
        for (s, k) in [(side, 1.0), (-side, 1.0), (side, 2.2), (-side, 2.2)] {
            let (along, off) = (s * (r * 1.4 * k + 24.0), shoulder(c) + 8.0);
            let (x, y) = (door.0 + out.cos() * off - out.sin() * along, door.1 + out.sin() * off + out.cos() * along);
            // (not under a window)
            let (ix, iy) = (door.0 - out.cos() * 40.0 - out.sin() * along, door.1 - out.sin() * 40.0 + out.cos() * along);
            if self.standing_room(c, nav, x, y) && nav.view_share(ix, iy, x, y) == 0.0 {
                return (x, y);
            }
        }
        (c.x, c.y)
    }

    // ------------------------------------------------------------ roofs

    /// What a roof overhead adds to a place to sleep or sit out the rain (0 in the open).
    pub(super) fn roof_score(&self, c: &Creature, x: f32, y: f32) -> f32 {
        let Some(nav) = &self.nav else { return 0.0 };
        let Some((b, r)) = nav.room_at(x, y) else { return 0.0 };
        let sh = shoulder(c);
        if !nav.can_get_to(c, x, y) || nav.site(x, y).map_or(true, |s| s.clear_at(x, y) < sh.min(nav.fits[b][r])) {
            return -10.0;
        }
        // (an animal no hunter troubles gains nothing from a narrow door)
        let safe = keeps_out(nav.fits[b][r]);
        let ways = nav.ruins.buildings[b].openings.iter().filter(|o| (o.open || o.breach) && (o.a == r || o.b == Some(r))).count();
        ROOF + ROOF_SAFE * safe + if self.weather == Weather::Monsoon { ROOF_WET } else { 0.0 } - if ways < 2 { 0.3 * (1.0 - safe) } else { 0.0 }
    }

    /// Up to six places under a roof within `reach` of (ox, oy) that `c` can walk to, one to a room.
    pub(super) fn roofed_spots(&mut self, c: &Creature, ox: f32, oy: f32, reach: f32) -> Vec<(f32, f32)> {
        let Some(nav) = self.nav.clone() else { return Vec::new() };
        let sh = shoulder(c);
        let mut out = Vec::new();
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            if dist(h.x, h.y, ox, oy) > reach + (h.w + h.h) * 0.5 {
                continue;
            }
            for (r, q) in h.rooms.iter().enumerate() {
                if nav.fits[b][r] < sh || q.kind == Use::Basin {
                    continue;
                }
                let (hx, hy) = ((q.w() * 0.5 - sh - 8.0).max(0.0), (q.h() * 0.5 - sh - 8.0).max(0.0));
                let (mx, my) = q.mid();
                let (x, y) = h.to_world(mx + self.rng.range(-hx, hx), my + self.rng.range(-hy, hy));
                if dist(x, y, ox, oy) < reach {
                    out.push((x, y));
                }
            }
        }
        while out.len() > 6 {
            let k = self.rng.below(out.len());
            out.swap_remove(k);
        }
        out
    }

    /// Rain: an animal with nothing pressing to do makes for the best roof near by and waits there until it stops.
    pub(super) fn out_of_the_rain(&mut self, c: &mut Creature, dt: f32, frac: &mut f32, group: Option<usize>) -> bool {
        if self.nav.is_none() || self.weather != Weather::Monsoon || aquatic(c.sp) || c.hunger < 45.0 || c.thirst < 45.0 || c.target_id.is_some() || c.state == State::Wary || c.flee_t > 0.0 {
            c.dry = (-1.0, -1.0);
            return false;
        }
        if c.dry.0 < 0.0 {
            // (looks about for one every few seconds, not every moment)
            c.dry_t -= dt;
            if c.dry_t > 0.0 {
                return false;
            }
            c.dry_t = 8.0;
            if self.indoors(c.x, c.y) {
                c.dry = (c.x, c.y);
            } else {
                let (ox, oy, reach) = match group {
                    Some(gi) => (self.groups[gi].cx, self.groups[gi].cy, self.leash(gi)),
                    None => (c.x, c.y, 450.0),
                };
                let best = self.roofed_spots(c, ox, oy, reach).into_iter().map(|p| (p, self.shelter_score(c, p.0, p.1) - 0.8 * dist(p.0, p.1, c.x, c.y) / 450.0)).max_by(|a, b| a.1.total_cmp(&b.1));
                match best {
                    Some((p, s)) if s > 0.5 => {
                        c.dry = p;
                        c.dry_t = 40.0;
                    }
                    _ => return false,
                }
            }
        }
        c.state = State::Sheltering;
        (c.tx, c.ty) = c.dry;
        if dist(c.x, c.y, c.tx, c.ty) > 12.0 + c.radius() * 0.5 {
            c.dry_t -= dt;
            if c.dry_t <= 0.0 {
                c.dry = (-1.0, -1.0);
                c.dry_t = 15.0;
                return false;
            }
            *frac = 0.5;
        } else {
            (c.tx, c.ty) = (c.x, c.y);
        }
        true
    }

    /// How much more food an animal burns for being out in the rain: small ones chill quickest.
    pub(super) fn chill(&self, c: &Creature) -> f32 {
        if self.nav.is_none() || self.weather != Weather::Monsoon || aquatic(c.sp) || self.indoors(c.x, c.y) {
            return 1.0;
        }
        1.0 + CHILL * ((15.0 - c.radius()) / 9.0).clamp(0.0, 1.0)
    }

    // ------------------------------------------------------------ favourite places

    /// How a favourite sleeping place draws an animal choosing where to bed down: only from within DEN_REACH.
    pub(super) fn den_pull(&self, c: &Creature) -> Option<f32> {
        (c.den_n > 0 && dist(c.den.0, c.den.1, c.x, c.y) < DEN_REACH && self.can_get_to(c, c.den.0, c.den.1)).then(|| DEN_PULL * c.den_n.min(DEN_MAX) as f32)
    }
}

/// Hungry or thirsty enough to come out whatever is waiting.
fn desperate_need(c: &Creature) -> bool {
    c.hunger < 15.0 || c.thirst < 15.0
}

/// It slept well here: a place slept in again grows dearer, and a new one has to be better several times over
/// before it takes a favourite's place.
pub fn slept_well(c: &mut Creature) {
    if c.den_n > 0 && dist(c.den.0, c.den.1, c.bed.0, c.bed.1) < 60.0 {
        c.den_n = (c.den_n + 1).min(DEN_MAX);
        c.den = (c.den.0 * 0.7 + c.bed.0 * 0.3, c.den.1 * 0.7 + c.bed.1 * 0.3);
    } else if c.den_n <= 1 {
        c.den = c.bed;
        c.den_n = 1;
    } else {
        c.den_n -= 1;
    }
}

/// Frightened out of its bed: a favourite place loses half its hold.
pub fn slept_badly(c: &mut Creature) {
    if dist(c.den.0, c.den.1, c.x, c.y) < 80.0 {
        c.den_n /= 2;
    }
}
