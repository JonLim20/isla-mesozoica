// EXPERIMENT (23 Dec 2026), not part of the live game: a yard of three plain buildings on a real island, to see how
// the dinosaurs handle walls, doors and rooms, and whether they would shelter in them. Nothing here runs unless a
// world is given `ruins`, which only the --ruins-* options do.
use super::*;

/// Half a wall's thickness.
pub const WALL: f32 = 3.0;
/// An animal is narrower across the shoulders than its body circle: what has to fit through a door.
pub const SHOULDER: f32 = 0.75;
const CELL: f32 = 4.0;

#[derive(Clone, Copy)]
pub struct Room {
    pub building: usize,
    pub name: &'static str,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub exits: u8,
}
impl Room {
    pub fn mid(&self) -> (f32, f32) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        x > self.x0 && x < self.x1 && y > self.y0 && y < self.y1
    }
}
pub const BUILDINGS: [&str; 3] = ["shack", "clinic", "factory"];
/// The room each building's errand goes to.
pub const INNER: [&str; 3] = ["shack", "ward 2", "office 3"];

#[derive(Clone, Default)]
pub struct Ruins {
    pub walls: Vec<(f32, f32, f32, f32)>,
    pub rooms: Vec<Room>,
    /// Animals plan their way through doors (off: they steer as they do in the live game).
    pub routing: bool,
    /// Rooms count when an animal weighs up a place to sleep, and rain sends animals looking for a roof.
    pub shelter: bool,
    /// How much a roof is worth at bedtime, on the scale where thick undergrowth is worth 1.4 to a small animal.
    pub roof: f32,
    ox: f32,
    oy: f32,
    w: usize,
    h: usize,
    /// Room to either side at each cell of the yard.
    clear: Vec<f32>,
    paths: HashMap<u32, (f32, f32, f32, Vec<(f32, f32)>)>,
}

impl Ruins {
    /// Lay out the yard round (cx, cy).
    pub fn yard(cx: f32, cy: f32) -> Ruins {
        let mut r = Ruins { routing: true, roof: 1.0, ..Default::default() };
        r.ox = cx - 700.0;
        r.oy = cy - 480.0;
        r.w = (1400.0 / CELL) as usize;
        r.h = (960.0 / CELL) as usize;
        // a wall along x or y with doors (centre, clear width) left out of it
        fn wall(r: &mut Ruins, ax: f32, ay: f32, bx: f32, by: f32, doors: &[(f32, f32)]) {
            let across = ay == by;
            let (mut from, to) = if across { (ax, bx) } else { (ay, by) };
            let mut put = |a: f32, b: f32| r.walls.push(if across { (a, ay, b, ay) } else { (ax, a, ax, b) });
            for &(c, w) in doors {
                put(from, c - w * 0.5 - WALL);
                from = c + w * 0.5 + WALL;
            }
            put(from, to);
        }
        // ---- the shack: one room, one narrow door
        let (x, y) = (cx - 520.0, cy - 60.0);
        wall(&mut r, x, y, x + 120.0, y, &[]);
        wall(&mut r, x, y, x, y + 100.0, &[]);
        wall(&mut r, x + 120.0, y, x + 120.0, y + 100.0, &[]);
        wall(&mut r, x, y + 100.0, x + 120.0, y + 100.0, &[(x + 60.0, 18.0)]);
        r.rooms.push(Room { building: 0, name: "shack", x0: x, y0: y, x1: x + 120.0, y1: y + 100.0, exits: 1 });
        // ---- the clinic: a corridor with a door at each end, three rooms on either side; ward 2 has a hole in its wall
        let (x, y) = (cx - 300.0, cy - 120.0);
        let (w, rw) = (342.0, 114.0);
        wall(&mut r, x, y, x + w, y, &[(x + rw * 1.5, 26.0)]);
        wall(&mut r, x, y + 236.0, x + w, y + 236.0, &[]);
        wall(&mut r, x, y, x, y + 236.0, &[(y + 118.0, 28.0)]);
        wall(&mut r, x + w, y, x + w, y + 236.0, &[(y + 118.0, 28.0)]);
        let doors: Vec<(f32, f32)> = (0..3).map(|k| (x + rw * (k as f32 + 0.5), 22.0)).collect();
        wall(&mut r, x, y + 94.0, x + w, y + 94.0, &doors);
        wall(&mut r, x, y + 142.0, x + w, y + 142.0, &doors);
        for k in 1..3 {
            let wx = x + rw * k as f32;
            wall(&mut r, wx, y, wx, y + 94.0, &[]);
            wall(&mut r, wx, y + 142.0, wx, y + 236.0, &[]);
        }
        r.rooms.push(Room { building: 1, name: "corridor", x0: x, y0: y + 94.0, x1: x + w, y1: y + 142.0, exits: 2 });
        for (k, name) in ["ward 1", "ward 2", "ward 3"].into_iter().enumerate() {
            r.rooms.push(Room { building: 1, name, x0: x + rw * k as f32, y0: y, x1: x + rw * (k + 1) as f32, y1: y + 94.0, exits: if k == 1 { 2 } else { 1 } });
        }
        for (k, name) in ["surgery", "store", "kitchen"].into_iter().enumerate() {
            r.rooms.push(Room { building: 1, name, x0: x + rw * k as f32, y0: y + 142.0, x1: x + rw * (k + 1) as f32, y1: y + 236.0, exits: 1 });
        }
        // ---- the factory: a great hall with a loading door at each end, and three offices down one side
        let (x, y) = (cx + 130.0, cy - 160.0);
        wall(&mut r, x, y, x + 440.0, y, &[(x + 160.0, 70.0)]);
        wall(&mut r, x, y + 300.0, x + 440.0, y + 300.0, &[(x + 160.0, 100.0)]);
        wall(&mut r, x, y, x, y + 300.0, &[]);
        wall(&mut r, x + 440.0, y, x + 440.0, y + 300.0, &[]);
        wall(&mut r, x + 320.0, y, x + 320.0, y + 300.0, &[(y + 50.0, 24.0), (y + 150.0, 24.0)]);
        wall(&mut r, x + 320.0, y + 100.0, x + 440.0, y + 100.0, &[]);
        wall(&mut r, x + 320.0, y + 200.0, x + 440.0, y + 200.0, &[(x + 380.0, 24.0)]);
        r.rooms.push(Room { building: 2, name: "hall", x0: x, y0: y, x1: x + 320.0, y1: y + 300.0, exits: 2 });
        for (k, name) in ["office 1", "office 2", "office 3"].into_iter().enumerate() {
            r.rooms.push(Room { building: 2, name, x0: x + 320.0, y0: y + 100.0 * k as f32, x1: x + 440.0, y1: y + 100.0 * (k + 1) as f32, exits: if k == 1 { 2 } else { 1 } });
        }
        let mut clear = vec![0.0; r.w * r.h];
        for j in 0..r.h {
            for i in 0..r.w {
                let (px, py) = r.centre(j * r.w + i);
                let mut best = 0.0f32;
                for (sx, sy) in [(0.0, 0.0), (1.4, 0.0), (-1.4, 0.0), (0.0, 1.4), (0.0, -1.4)] {
                    best = best.max(r.gap(px + sx, py + sy));
                }
                clear[j * r.w + i] = best;
            }
        }
        r.clear = clear;
        r
    }
    fn centre(&self, i: usize) -> (f32, f32) {
        (self.ox + ((i % self.w) as f32 + 0.5) * CELL, self.oy + ((i / self.w) as f32 + 0.5) * CELL)
    }
    fn cell(&self, x: f32, y: f32) -> usize {
        let i = ((x - self.ox) / CELL).clamp(0.0, self.w as f32 - 1.0) as usize;
        let j = ((y - self.oy) / CELL).clamp(0.0, self.h as f32 - 1.0) as usize;
        j * self.w + i
    }
    /// Clear ground from (x, y) to the nearest wall face.
    pub fn gap(&self, x: f32, y: f32) -> f32 {
        self.walls.iter().map(|w| seg_dist(w.0, w.1, w.2, w.3, x, y)).fold(200.0, f32::min) - WALL
    }
    /// Whether a wall crosses the line between two points.
    pub fn between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        let side = |px: f32, py: f32, qx: f32, qy: f32, x: f32, y: f32| (qx - px) * (y - py) - (qy - py) * (x - px);
        self.walls.iter().any(|w| {
            side(w.0, w.1, w.2, w.3, ax, ay) * side(w.0, w.1, w.2, w.3, bx, by) < 0.0 && side(ax, ay, bx, by, w.0, w.1) * side(ax, ay, bx, by, w.2, w.3) < 0.0
        })
    }
    /// Whether a body with this much shoulder can walk the straight line.
    fn open(&self, ax: f32, ay: f32, bx: f32, by: f32, sh: f32) -> bool {
        let n = (dist(ax, ay, bx, by) / 3.0).ceil().max(1.0) as usize;
        (1..=n).all(|k| {
            let t = k as f32 / n as f32;
            self.clear[self.cell(ax + (bx - ax) * t, ay + (by - ay) * t)] >= sh
        }) && !self.between(ax, ay, bx, by)
    }
    pub fn room_at(&self, x: f32, y: f32) -> Option<usize> {
        self.rooms.iter().position(|r| r.has(x, y))
    }
    /// The way from one place to another for a body this wide, or to the nearest place to it that it can get to.
    pub fn plan(&self, x: f32, y: f32, gx: f32, gy: f32, sh: f32) -> (Vec<(f32, f32)>, bool) {
        let (s, g) = (self.cell(x, y), self.cell(gx, gy));
        let far = |i: usize| { let (a, b) = self.centre(i); dist(a, b, gx, gy) };
        let mut cost = vec![f32::MAX; self.w * self.h];
        let mut from = vec![u32::MAX; self.w * self.h];
        let mut heap = std::collections::BinaryHeap::new();
        cost[s] = 0.0;
        heap.push((std::cmp::Reverse((far(s) * 16.0) as u32), s));
        let (mut best, mut best_d) = (s, far(s));
        while let Some((std::cmp::Reverse(f), i)) = heap.pop() {
            if f as f32 > (cost[i] + far(i)) * 16.0 + 16.0 {
                continue;
            }
            if far(i) < best_d {
                (best, best_d) = (i, far(i));
            }
            if i == g {
                break;
            }
            let (cx, cy) = ((i % self.w) as i32, (i / self.w) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                    continue;
                }
                let j = ny as usize * self.w + nx as usize;
                if self.clear[j] < sh {
                    continue;
                }
                // (it keeps off the walls where there is room to)
                let tight = 1.0 + 0.6 * (1.0 - (self.clear[j] - sh) / 10.0).clamp(0.0, 1.0);
                let c = cost[i] + CELL * if dx != 0 && dy != 0 { 1.414 } else { 1.0 } * tight;
                if c < cost[j] - 0.01 {
                    cost[j] = c;
                    from[j] = i as u32;
                    heap.push((std::cmp::Reverse(((c + far(j)) * 16.0) as u32), j));
                }
            }
        }
        let mut path = Vec::new();
        let mut i = best;
        while i != s {
            path.push(self.centre(i));
            i = from[i] as usize;
        }
        path.reverse();
        (path, best == g || best_d < CELL * 1.5)
    }
    /// Where to head right now to get to (gx, gy): the furthest point of the way there it can walk straight to.
    pub fn waypoint(&mut self, id: u32, x: f32, y: f32, gx: f32, gy: f32, sh: f32, now: f32) -> (f32, f32) {
        let in_yard = |x: f32, y: f32| x > self.ox && y > self.oy && x < self.ox + self.w as f32 * CELL && y < self.oy + self.h as f32 * CELL;
        if !in_yard(x, y) || self.open(x, y, gx, gy, sh) {
            return (gx, gy);
        }
        let stale = self.paths.get(&id).map_or(true, |p| now - p.2 > 1.0 || dist(p.0, p.1, gx, gy) > 15.0);
        if stale {
            let (path, _) = self.plan(x, y, gx, gy, sh);
            self.paths.insert(id, (gx, gy, now, path));
        }
        let path = &self.paths[&id].3;
        let near = path.iter().enumerate().min_by(|a, b| dist(a.1 .0, a.1 .1, x, y).total_cmp(&dist(b.1 .0, b.1 .1, x, y))).map_or(0, |p| p.0);
        for p in path[near.min(path.len())..].iter().take(60).step_by(2).collect::<Vec<_>>().into_iter().rev() {
            if self.open(x, y, p.0, p.1, sh) {
                return *p;
            }
        }
        path.get(near + 1).or(path.last()).copied().unwrap_or((x, y))
    }
    /// Walls are solid: the place a body moving from (x, y) to (nx, ny) really ends up.
    pub fn stop(&self, x: f32, y: f32, mut nx: f32, mut ny: f32, sh: f32) -> (f32, f32) {
        let min = sh + WALL;
        for _ in 0..4 {
            for w in &self.walls {
                let (dx, dy) = (w.2 - w.0, w.3 - w.1);
                let t = (((nx - w.0) * dx + (ny - w.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
                let (px, py) = (w.0 + dx * t, w.1 + dy * t);
                let d = dist(nx, ny, px, py);
                if d < min && d > 0.001 {
                    nx = px + (nx - px) / d * min;
                    ny = py + (ny - py) / d * min;
                }
            }
        }
        // (a gap too narrow for it, or a wall it would have to pass through)
        if self.gap(nx, ny) < sh - 0.4 && self.gap(nx, ny) < self.gap(x, y) || self.between(x, y, nx, ny) {
            return (x, y);
        }
        (nx, ny)
    }
}

pub fn shoulder(c: &Creature) -> f32 {
    c.radius() * SHOULDER
}

fn sec(t: Option<f32>) -> String {
    t.map_or("-".into(), |t| format!("{:.0}", t))
}

/// ISLA_PART=k/n runs every n-th case, so a test can be shared out over the cores.
fn mine(case: usize) -> bool {
    let v = std::env::var("ISLA_PART").unwrap_or("0/1".into());
    let (a, b) = v.split_once('/').unwrap();
    case % b.parse::<usize>().unwrap() == a.parse::<usize>().unwrap()
}

impl World {
    pub fn wall_between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.ruins.as_ref().map_or(false, |r| r.between(ax, ay, bx, by))
    }
    /// What a roof overhead adds to a place to sleep or sit out the rain (0 in the open).
    pub(super) fn roof_score(&self, c: &Creature, x: f32, y: f32) -> f32 {
        let Some(r) = self.ruins.as_ref().filter(|r| r.shelter) else { return 0.0 };
        let Some(k) = r.room_at(x, y) else { return 0.0 };
        if r.gap(x, y) < shoulder(c) {
            return -10.0;
        }
        let wet = if self.weather == Weather::Monsoon { 0.8 } else { 0.0 };
        // (a room with one way in is a trap)
        r.roof + wet - if r.rooms[k].exits < 2 { 0.3 } else { 0.0 }
    }
    /// Places under a roof within `reach` that `c` can really get to.
    pub(super) fn roofed_spots(&mut self, c: &Creature, reach: f32) -> Vec<(f32, f32)> {
        let Some(r) = self.ruins.take() else { return Vec::new() };
        let mut out = Vec::new();
        if r.shelter {
            let sh = shoulder(c);
            for k in &r.rooms {
                let (mx, my) = k.mid();
                if dist(mx, my, c.x, c.y) > reach {
                    continue;
                }
                let (hx, hy) = (((k.x1 - k.x0) * 0.5 - sh - 8.0).max(0.0), ((k.y1 - k.y0) * 0.5 - sh - 8.0).max(0.0));
                let p = (mx + self.rng.range(-hx, hx), my + self.rng.range(-hy, hy));
                if r.plan(c.x, c.y, p.0, p.1, sh).1 {
                    out.push(p);
                }
            }
        }
        self.ruins = Some(r);
        out
    }
    /// Rain (new in this test; in the live game no animal minds it): one with nothing pressing to do makes for the
    /// best roof within reach and waits there until it stops.
    pub(super) fn out_of_the_rain(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        if self.weather != Weather::Monsoon || !self.ruins.as_ref().map_or(false, |r| r.shelter) || aquatic(c.sp) {
            return false;
        }
        if c.hunger < 45.0 || c.thirst < 45.0 || c.target_id.is_some() || c.state == State::Wary || c.flee_t > 0.0 {
            return false;
        }
        if !c.has_bed {
            // (looks about for one every few seconds, not every moment)
            c.bed_t -= dt;
            if c.bed_t > 0.0 {
                return false;
            }
            c.bed_t = 8.0;
            let best = self.roofed_spots(c, 700.0).into_iter().map(|p| (p, self.shelter_score(c, p.0, p.1) - 0.8 * dist(p.0, p.1, c.x, c.y) / 700.0)).max_by(|a, b| a.1.total_cmp(&b.1));
            match best {
                Some((p, s)) if s > 0.3 => {
                    c.bed = p;
                    c.has_bed = true;
                    c.bed_t = 60.0;
                }
                _ => return false,
            }
        }
        (c.tx, c.ty) = c.bed;
        if dist(c.x, c.y, c.tx, c.ty) > 12.0 + c.radius() * 0.5 && c.bed_t > 0.0 {
            c.bed_t -= dt;
            c.state = State::Wandering; // (SeekingShelter belongs to the sleep code, which forgets the place if it isn't sleepy)
            *frac = 0.5;
        } else {
            if self.ruins.as_ref().unwrap().room_at(c.x, c.y).is_none() {
                c.has_bed = false;
                c.bed_t = 8.0;
                return false;
            }
            c.state = State::Resting;
            c.bed_t = 1.0;
            (c.tx, c.ty) = (c.x, c.y);
        }
        true
    }

    // ------------------------------------------------------------------ the tests

    /// An island emptied of animals, with the yard on a flat, dry stretch of its plains.
    pub fn ruins_world(seed: u32) -> (World, f32, f32) {
        let mut w = World::new(seed);
        w.immigration = false;
        w.creatures.clear();
        w.groups.clear();
        w.nests.clear();
        w.carcasses.clear();
        w.colonies.clear();
        let mut best = (f32::MAX, 0.0, 0.0);
        for j in 8..(WORLD_H / 200.0) as i32 - 8 {
            for i in 8..(WORLD_W / 200.0) as i32 - 8 {
                let (x, y) = (i as f32 * 200.0, j as f32 * 200.0);
                if w.terrain.biome_at(x, y) != Biome::Plains {
                    continue;
                }
                let h = w.terrain.height_at(x, y);
                let mut s = 0.0;
                for b in -4i32..=4 {
                    for a in -5i32..=5 {
                        let (px, py) = (x + a as f32 * 200.0, y + b as f32 * 200.0);
                        s += (w.terrain.height_at(px, py) - h).abs();
                        if !w.terrain.is_land(px, py) {
                            s += 500.0;
                        }
                        if w.terrain.water_at(px, py) != Water::None {
                            s += if a.abs() < 5 && b.abs() < 4 { 400.0 } else { 0.0 };
                        }
                    }
                }
                if s < best.0 {
                    best = (s, x, y);
                }
            }
        }
        let (_, cx, cy) = best;
        let r = Ruins::yard(cx, cy);
        // nothing grows through the floors or against the walls
        let clear = |x: f32, y: f32, pad: f32| r.room_at(x, y).is_none() && r.gap(x, y) > pad;
        w.plants.retain(|p| clear(p.x, p.y, 25.0) && dist(p.x, p.y, cx, cy) < 2600.0);
        w.trees.retain(|t| clear(t.x, t.y, t.r + 30.0) && dist(t.x, t.y, cx, cy) < 2600.0);
        w.cover.retain(|k| clear(k.x, k.y, k.r + 20.0) && dist(k.x, k.y, cx, cy) < 2600.0);
        w.rocks.retain(|k| clear(k.x, k.y, k.r + 45.0) && dist(k.x, k.y, cx, cy) < 2600.0);
        w.plant_grid.clear();
        w.tree_grid.clear();
        w.cover_grid.clear();
        w.rock_grid.clear();
        for i in 0..w.plants.len() { w.plant_grid.insert(i as u32, w.plants[i].x, w.plants[i].y); }
        for i in 0..w.trees.len() { w.tree_grid.insert(i as u32, w.trees[i].x, w.trees[i].y); }
        for i in 0..w.cover.len() { w.cover_grid.insert(i as u32, w.cover[i].x, w.cover[i].y); }
        for i in 0..w.rocks.len() { w.rock_grid.insert(i as u32, w.rocks[i].x, w.rocks[i].y); }
        w.weather_timer = 1e9;
        w.ruins = Some(r);
        w.rebuild_index();
        (w, cx, cy)
    }
    pub fn ruins_reset(&mut self, tod: f32, weather: Weather) {
        self.creatures.clear();
        self.groups.clear();
        self.carcasses.clear();
        self.nests.clear();
        self.effects.clear();
        self.blood.clear();
        self.pools.clear();
        self.weather = weather;
        self.weather_timer = 1e9;
        self.time = DAY_SECONDS * (2.0 + tod);
        self.last_beat = (self.time / BEAT) as u32;
        self.last_hour = self.hour();
        self.ruins.as_mut().unwrap().paths.clear();
        self.rebuild_index();
    }
    pub fn ruins_put(&mut self, sp: usize, x: f32, y: f32) -> u32 {
        let k = self.rng.range(0.86, 1.0);
        let male = self.rng.chance(0.5);
        let id = self.spawn(sp, x, y, k, male, None);
        let c = self.creatures.last_mut().unwrap();
        c.age = SPECIES[sp].growth_s() + (SPECIES[sp].lifespan_s() - SPECIES[sp].growth_s()) * 0.3;
        c.health = c.max_health();
        c.breed_cd = 1e6;
        self.rebuild_index();
        id
    }
    pub fn ruins_put_pack(&mut self, sp: usize, x: f32, y: f32, n: usize) {
        self.spawn_group(sp, x, y, n);
        for c in self.creatures.iter_mut().filter(|c| c.sp == sp) {
            c.age = SPECIES[sp].growth_s() + (SPECIES[sp].lifespan_s() - SPECIES[sp].growth_s()) * 0.3;
            c.breed_cd = 1e6;
        }
        self.rebuild_index();
    }
    /// A place in the open round the yard, at this bearing from a building's middle.
    fn outside(&self, b: usize, a: f32, d: f32) -> (f32, f32) {
        let r = self.ruins.as_ref().unwrap();
        let rs: Vec<&Room> = r.rooms.iter().filter(|k| k.building == b).collect();
        let (x0, x1) = (rs.iter().map(|k| k.x0).fold(f32::MAX, f32::min), rs.iter().map(|k| k.x1).fold(f32::MIN, f32::max));
        let (y0, y1) = (rs.iter().map(|k| k.y0).fold(f32::MAX, f32::min), rs.iter().map(|k| k.y1).fold(f32::MIN, f32::max));
        ((x0 + x1) * 0.5 + a.cos() * ((x1 - x0) * 0.5 + d), (y0 + y1) * 0.5 + a.sin() * ((y1 - y0) * 0.5 + d))
    }
    /// Walk animal 0 straight to a place with the game's own movement; how long it took, or None if it never got there.
    fn walk(&mut self, gx: f32, gy: f32, near: f32, limit: f32) -> Option<f32> {
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while t < limit {
            let mut c = self.creatures[0];
            c.state = State::Migrating;
            (c.tx, c.ty) = (gx, gy);
            self.move_creature(&mut c, 0.7, dt);
            self.creatures[0] = c;
            self.time += dt;
            t += dt;
            if dist(c.x, c.y, gx, gy) < near {
                return Some(t);
            }
        }
        None
    }
    pub fn ruins_movement(&mut self) {
        println!("errand,routing,species,building,shoulder,start,in_time,out_time");
        for routing in [false, true] {
            for sp in (0..NSP).filter(|&s| mine(s)) {
                for b in 0..3 {
                    for k in 0..8 {
                        self.ruins_reset(0.3, Weather::Mild);
                        let r = self.ruins.as_mut().unwrap();
                        r.routing = routing;
                        let goal = r.rooms.iter().find(|m| m.name == INNER[b]).unwrap().mid();
                        let hall = r.rooms.iter().find(|m| m.name == "hall").unwrap().mid();
                        let a = (k as f32 + 0.5) * std::f32::consts::TAU / 8.0;
                        let (x, y) = self.outside(b, a, 90.0);
                        self.ruins_put(sp, x, y);
                        let t_in = self.walk(goal.0, goal.1, 14.0, 90.0);
                        // (out again on the far side from where it came in)
                        let (ox, oy) = self.outside(b, a + std::f32::consts::PI, 90.0);
                        let t_out = t_in.and_then(|_| self.walk(ox, oy, 25.0, 90.0));
                        let sh = shoulder(&self.creatures[0]);
                        let f = |t: Option<f32>| t.map_or("-".to_string(), |t| format!("{:.1}", t));
                        println!("errand,{},{},{},{:.1},{},{},{}", routing as u8, SPECIES[sp].name, BUILDINGS[b], sh, k, f(t_in), f(t_out));
                        if b == 2 {
                            self.creatures.clear();
                            self.rebuild_index();
                            self.ruins_put(sp, x, y);
                            let t_in = self.walk(hall.0, hall.1, 14.0, 90.0);
                            let t_out = t_in.and_then(|_| self.walk(ox, oy, 25.0, 90.0));
                            println!("errand,{},{},factory hall,{:.1},{},{},{}", routing as u8, SPECIES[sp].name, sh, k, f(t_in), f(t_out));
                        }
                    }
                }
            }
        }
    }
    /// Set up a chase: a hungry hunter (or pack) outside a building's door, and prey in its inner room (or, with no
    /// building, the same distance apart on open ground).
    pub fn ruins_chase_setup(&mut self, hunter: usize, pack: usize, prey: usize, b: Option<usize>, k: usize, room: &str) -> u32 {
        self.ruins_reset(0.35, Weather::Mild);
        let a = k as f32 * 2.399;
        let r = self.ruins.as_ref().unwrap();
        let (px, py, hx, hy) = match b {
            Some(b) => {
                let (px, py) = r.rooms.iter().find(|m| m.name == room).unwrap().mid();
                let (hx, hy) = self.outside(b, a, 60.0);
                (px, py, hx, hy)
            }
            None => {
                let (x, y) = (r.ox + 700.0, r.oy + 900.0);
                (x, y, x + a.cos() * 190.0, y + a.sin().abs() * 190.0)
            }
        };
        let id = self.ruins_put(prey, px, py);
        if pack > 1 { self.ruins_put_pack(hunter, hx, hy, pack) } else { self.ruins_put(hunter, hx, hy); }
        for c in self.creatures.iter_mut() {
            c.sleep_need = 5.0;
            c.fatigue = 5.0;
            c.hunger = if c.id == id { 95.0 } else { 18.0 };
            c.thirst = 95.0;
            if c.id != id {
                // (it knows the prey is there)
                c.target_id = Some(id);
                (c.last_seen_x, c.last_seen_y) = (px, py);
            }
        }
        id
    }
    pub fn ruins_chases(&mut self, seed: u32) {
        let pairs: [(usize, usize, usize); 6] = [(VELO, 3, DRYO), (DEINO, 1, DRYO), (UTAH, 1, PROTO), (CARN, 1, STRU), (TREX, 1, DRYO), (TREX, 1, PARA)];
        for (h, n, p) in pairs.into_iter().enumerate().filter(|p| mine(p.0)).map(|p| p.1) {
            for (b, room) in [(None, "open"), (Some(0), "shack"), (Some(1), "ward 2"), (Some(1), "store"), (Some(2), "hall"), (Some(2), "office 3")] {
                for k in 0..12 {
                    let id = self.ruins_chase_setup(h, n, p, b, k, room);
                    // (prey that couldn't have got into the room itself is no test)
                    let fits = b.map_or(true, |_| { let c = self.get(id).unwrap(); let r = self.ruins.as_ref().unwrap(); r.plan(c.x, c.y, r.ox + 10.0, r.oy + 10.0, shoulder(c)).1 });
                    if !fits { continue; }
                    let (mut t, mut hunt_in, mut noticed, mut out) = (0.0f32, 0.0f32, false, "neither");
                    let (mut left, mut last_in) = (false, true);
                    while t < 120.0 {
                        self.step(0.05);
                        t += 0.05;
                        let r = self.ruins.as_ref().unwrap();
                        let Some(v) = self.get(id).filter(|c| c.alive) else { out = "caught"; break };
                        noticed |= v.state == State::Fleeing;
                        last_in = r.room_at(v.x, v.y).is_some();
                        left |= !last_in;
                        if self.creatures.iter().any(|c| c.sp == h && r.room_at(c.x, c.y).is_some()) { hunt_in += 0.05; }
                        let near = self.creatures.iter().filter(|c| c.sp == h).map(|c| dist(c.x, c.y, v.x, v.y)).fold(f32::MAX, f32::min);
                        if near > 900.0 { out = "escaped"; break; }
                    }
                    let still = self.get(id).map_or(false, |v| self.ruins.as_ref().unwrap().room_at(v.x, v.y).is_some());
                    if out == "neither" && still { out = "safe inside"; }
                    println!("chase,{},{},{},{},{},{},{:.0},{:.0},{},{},{}", seed, SPECIES[h].name, SPECIES[p].name, room, k, out, t, hunt_in, noticed as u8, left as u8, last_in as u8);
                }
            }
        }
    }
    pub fn ruins_shelter(&mut self, seed: u32) {
        for (name, from, secs, weather) in [("clear day", 0.10, 540.0, Weather::Mild), ("rainy day", 0.10, 540.0, Weather::Monsoon), ("clear night", 0.62, 600.0, Weather::Mild), ("rainy night", 0.62, 600.0, Weather::Monsoon)] {
            for roof in [-1.0f32, 1.0, 2.0] {
                for sp in (0..NSP).filter(|&s| mine(s)) {
                    for k in 0..if roof < 0.0 { 2 } else { 5 } {
                        self.ruins_reset(from, weather);
                        {
                            let r = self.ruins.as_mut().unwrap();
                            r.shelter = roof > 0.0;
                            r.roof = roof;
                        }
                        // (starting in the open, 40 to 260 out from one building or another)
                        let (x, y) = loop {
                            let (b, a, d) = (self.rng.below(3), self.rng.range(0.0, 6.28), self.rng.range(40.0, 260.0));
                            let p = self.outside(b, a, d);
                            let r = self.ruins.as_ref().unwrap();
                            if r.room_at(p.0, p.1).is_none() && r.gap(p.0, p.1) > 25.0 { break p; }
                        };
                        self.ruins_put(sp, x, y);
                        let mut t = 0.0;
                        // time asleep, asleep indoors, indoors at all, and where it slept
                        let (mut asleep, mut asleep_in, mut inside) = (0.0f32, 0.0f32, 0.0f32);
                        let mut rooms: HashMap<&str, f32> = HashMap::new();
                        // how far from the nearest building it was when it first bedded down
                        let (mut bed_far, mut bed_in) = (-1.0f32, 0u8);
                        while t < secs {
                            self.step(0.1);
                            t += 0.1;
                            let Some(c) = self.creatures.first() else { break };
                            let room = self.ruins.as_ref().unwrap().room_at(c.x, c.y);
                            let sl = c.state == State::Sleeping;
                            if sl { asleep += 0.1; }
                            if sl && bed_far < 0.0 {
                                bed_far = self.ruins.as_ref().unwrap().rooms.iter().map(|m| dist(m.mid().0, m.mid().1, c.x, c.y)).fold(f32::MAX, f32::min);
                                bed_in = room.is_some() as u8;
                            }
                            if let Some(m) = room {
                                inside += 0.1;
                                if sl { asleep_in += 0.1; }
                                *rooms.entry(self.ruins.as_ref().unwrap().rooms[m].name).or_insert(0.0) += 0.1;
                            }
                        }
                        let top = rooms.iter().max_by(|a, b| a.1.total_cmp(b.1)).map_or("-", |r| r.0);
                        println!("shelter,{},{},{},{},{},{:.0},{:.0},{:.0},{:.0},{},{:.0},{}", seed, name, roof, SPECIES[sp].name, k, t, asleep, asleep_in, inside, top, bed_far, bed_in);
                    }
                }
            }
        }
    }

    // ---- the memory tests

    /// Nights on end by the buildings: does an animal keep a favourite room? `keep` false wipes its memory of the last bed.
    fn memory_shelter(&mut self, seed: u32) {
        for sp in [DRYO, PSIT, PACH, CARN, TREX, STRU].into_iter().enumerate().filter(|p| mine(p.0)).map(|p| p.1) {
            // roams free; brought back beside the buildings each dusk; the same, but it forgets last night's bed
            for (mode, runs) in [("dusk", 4), ("dusk-forgets", 4)] {
                for k in 0..runs {
                    self.ruins_reset(0.55, Weather::Monsoon);
                    {
                        let r = self.ruins.as_mut().unwrap();
                        r.shelter = true;
                        r.roof = 1.0;
                    }
                    let (x, y) = self.outside(k % 3, 1.5, 80.0);
                    self.ruins_put(sp, x, y);
                    let age = self.creatures[0].age;
                    let mut beds: Vec<String> = Vec::new();
                    let mut nights = Vec::new();
                    let mut far = 0.0f32;
                    for night in 0..6 {
                        self.weather = Weather::Monsoon;
                        self.weather_timer = 1e9;
                        if mode != "free" && night > 0 {
                            let (b, a) = (self.rng.below(3), self.rng.range(0.0, 6.28));
                            let (x, y) = self.outside(b, a, 100.0);
                            let c = &mut self.creatures[0];
                            (c.x, c.y, c.vx, c.vy, c.has_bed) = (x, y, 0.0, 0.0, false);
                            c.state = State::Wandering;
                            c.sleep_need = 60.0;
                            if mode == "dusk-forgets" { c.good_nights = 0; }
                            self.time = DAY_SECONDS * (3.0 + night as f32 + 0.62);
                        }
                        let end = self.time + DAY_SECONDS * if mode == "free" { 1.0 } else { 0.50 };
                        let mut tally: HashMap<&str, f32> = HashMap::new();
                        while self.time < end {
                            self.step(0.1);
                            let Some(c) = self.creatures.first_mut() else { return };
                            // (fed, watered and ageless, so it is only the bed that is being tested)
                            (c.hunger, c.thirst, c.age) = (c.hunger.max(70.0), c.thirst.max(70.0), age);
                            let c = *c;
                            let r = self.ruins.as_ref().unwrap();
                            far = far.max(dist(c.x, c.y, r.ox + 700.0, r.oy + 480.0));
                            if c.state == State::Sleeping {
                                *tally.entry(r.room_at(c.x, c.y).map_or("outside", |m| r.rooms[m].name)).or_insert(0.0) += 0.1;
                            }
                        }
                        beds.push(tally.iter().max_by(|a, b| a.1.total_cmp(b.1)).map_or("none".into(), |b| b.0.to_string()));
                        nights.push(self.creatures[0].good_nights);
                    }
                    println!("mem-bed,{},{},{},{},{:.0},{},{:?}", seed, SPECIES[sp].name, mode, k, far, beds.join("|"), nights);
                }
            }
        }
    }
    /// Move animal 0 this far off, hungry, and see whether it comes back into the building within ten minutes.
    fn comes_back(&mut self, b: usize, k: usize) -> (Option<f32>, Option<f32>) {
        let a = k as f32 * 2.399;
        let far = if self.colonies.is_empty() { 1300.0 } else { 2600.0 };
        let (mut x, mut y) = self.outside(b, a, far);
        for j in 0..12 {
            if self.terrain.is_land(x, y) && self.terrain.water_at(x, y) == Water::None { break; }
            (x, y) = self.outside(b, a + j as f32 * 0.5, far);
        }
        let c = &mut self.creatures[0];
        (c.x, c.y, c.vx, c.vy, c.tx, c.ty) = (x, y, 0.0, 0.0, x, y);
        c.state = State::Wandering;
        (c.target_id, c.committed_to) = (None, None);
        (c.hunger, c.thirst, c.sleep_need, c.fatigue, c.hunt_rest, c.search_t) = (45.0, 95.0, 5.0, 5.0, 0.0, 0.0);
        self.carcasses.clear();
        self.blood.clear();
        self.runners.clear();
        self.rebuild_index();
        let mut t = 0.0;
        let mut close = None;
        while t < 600.0 {
            self.step(0.1);
            t += 0.1;
            let Some(c) = self.creatures.first_mut() else { return (close, None) };
            (c.thirst, c.hunger) = (95.0, c.hunger.clamp(35.0, 50.0));
            let c = *c;
            let r = self.ruins.as_ref().unwrap();
            if r.room_at(c.x, c.y).map_or(false, |m| r.rooms[m].building == b) { return (close.or(Some(t)), Some(t)); }
            // (within a stone's throw of the building's walls)
            if close.is_none() && r.gap(c.x, c.y) < 60.0 && r.rooms.iter().any(|m| m.building == b && dist(m.mid().0, m.mid().1, c.x, c.y) < 260.0) { close = Some(t); }
        }
        (close, None)
    }
    /// Vermin nesting in ward 2. After three catches there, does a hunter moved away come back?
    fn memory_vermin(&mut self, seed: u32) {
        // (the little omnivores turn to vermin only when no plants are in reach)
        self.plants.clear();
        self.plant_grid.clear();
        for sp in [TROO, OVI, VELO, STRU].into_iter().enumerate().filter(|p| mine(p.0)).map(|p| p.1) {
            for learns in [false, true] {
                for k in 0..6 {
                    self.ruins_reset(if sp == STRU { 0.2 } else { 0.75 }, Weather::Mild);
                    let (x, y) = self.ruins.as_ref().unwrap().rooms.iter().find(|m| m.name == "ward 2").unwrap().mid();
                    self.colonies = vec![crate::smallgame::Colony { x, y, home: 0, animal: 2, count: 12.0, cap: 12.0, rest_t: 0.0 }];
                    self.runners.clear();
                    let (sx, sy) = self.outside(1, k as f32, 60.0);
                    self.ruins_put(sp, sx, sy);
                    let (mut t, mut got) = (0.0, 0);
                    let mut left = self.colonies[0].count;
                    while t < 400.0 && got < 3 {
                        self.step(0.05);
                        t += 0.05;
                        let now = self.colonies[0].count;
                        let Some(c) = self.creatures.first_mut() else { break };
                        if now < left - 0.5 {
                            got += 1;
                            if learns { let (cx, cy) = (c.x, c.y); remember(c, cx, cy, 3); }
                        }
                        left = now;
                        (c.hunger, c.thirst, c.sleep_need) = (30.0, 95.0, 5.0);
                    }
                    let knows = self.creatures.first().map_or(0, |c| c.spots.iter().filter(|s| s.uses > 0 && s.kind == 3).count());
                    let back = if got > 0 { self.comes_back(1, k) } else { (None, None) };
                    println!("mem-vermin,{},{},{},{},{},{:.0},{},{},{}", seed, SPECIES[sp].name, learns as u8, k, got, t, knows, sec(back.0), sec(back.1));
                }
            }
        }
        self.colonies.clear();
    }
    /// Small dinosaurs keep turning up in a building. After the hunter has killed there, does it come back?
    fn memory_ground(&mut self, seed: u32) {
        for (sp, b, room) in [(DEINO, 1, "ward 2"), (UTAH, 1, "ward 2"), (CARN, 2, "hall"), (TREX, 2, "hall")].into_iter().enumerate().filter(|p| mine(p.0)).map(|p| p.1) {
            for keep in [true, false] {
                for k in 0..12 {
                    self.ruins_reset(0.3, Weather::Mild);
                    let (px, py) = self.ruins.as_ref().unwrap().rooms.iter().find(|m| m.name == room).unwrap().mid();
                    // (it starts just inside, having found the place: from outside it can't see what is in there)
                    self.ruins_put(sp, px, py + 28.0);
                    let (mut t, mut kills) = (0.0, 0);
                    while t < 600.0 && kills < 3 {
                        // (a hurt Dryosaurus, holed up: an easy kill, so that the test is of memory and not of hunting)
                        if self.creatures.len() < 2 {
                            self.ruins_put(DRYO, px, py);
                            let v = self.creatures.last_mut().unwrap();
                            v.health *= 0.3;
                            v.broken_leg = 900.0;
                        }
                        let had = self.creatures[0].total_kills();
                        self.step(0.05);
                        t += 0.05;
                        if self.creatures.first().map_or(true, |c| c.sp != sp) { break; }
                        let c = &mut self.creatures[0];
                        (c.hunger, c.thirst, c.sleep_need, c.fatigue, c.hunt_rest) = (20.0, 95.0, 5.0, 5.0, 0.0);
                        if c.total_kills() > had { kills += 1; }
                    }
                    if self.creatures.first().map_or(true, |c| c.sp != sp) { continue; }
                    self.creatures.truncate(1);
                    let c = &mut self.creatures[0];
                    if !keep { c.spots = [Spot::default(); 4]; }
                    let spot = best_spot(c, 3);
                    let off = spot.map_or(-1.0, |s| dist(s.x, s.y, px, py));
                    let back = if kills > 0 { self.comes_back(b, k) } else { (None, None) };
                    println!("mem-ground,{},{},{},{},{},{:.0},{:.0},{},{}", seed, SPECIES[sp].name, keep as u8, k, kills, t, off, sec(back.0), sec(back.1));
                }
            }
        }
    }
    pub fn ruins_memory(&mut self, seed: u32, which: &str) {
        match which {
            "bed" => self.memory_shelter(seed),
            "vermin" => self.memory_vermin(seed),
            _ => self.memory_ground(seed),
        }
    }

    // ---- scenes to film
    pub fn ruins_scene(&mut self, name: &str) -> Vec<(u32, f32, f32)> {
        let room = |w: &World, n: &str| w.ruins.as_ref().unwrap().rooms.iter().find(|m| m.name == n).unwrap().mid();
        match name {
            "errand-now" | "errand-doors" => {
                self.ruins_reset(0.3, Weather::Mild);
                self.ruins.as_mut().unwrap().routing = name == "errand-doors";
                let g = room(self, "ward 2");
                [(VELO, 3.0), (DRYO, 2.55), (UTAH, 3.5), (PARA, 0.2), (TREX, 1.9), (ANKY, 5.9), (TRIC, 1.2)].iter().map(|&(sp, a)| {
                    let (x, y) = self.outside(1, a, 70.0);
                    (self.ruins_put(sp, x, y), g.0, g.1)
                }).collect()
            }
            "chase-rex" | "chase-pack" => {
                let k: usize = std::env::var("ISLA_K").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                if name == "chase-rex" { self.ruins_chase_setup(TREX, 1, DRYO, Some(0), k, "shack"); } else { self.ruins_chase_setup(VELO, 3, DRYO, Some(1), k, "store"); }
                Vec::new()
            }
            _ => {
                self.ruins_reset(0.62, Weather::Monsoon);
                let r = self.ruins.as_mut().unwrap();
                r.shelter = true;
                r.roof = 1.0;
                for (i, sp) in [DRYO, PSIT, PACH, STRU, TRIC, ANKY, PARA, STEG, TREX, PROTO].into_iter().enumerate() {
                    let (x, y) = self.outside(i % 3, i as f32 * 2.1, 110.0);
                    self.ruins_put(sp, x, y);
                }
                Vec::new()
            }
        }
    }
    /// One step of a scene: animals on an errand walk it and do nothing else.
    pub fn ruins_scene_step(&mut self, errands: &[(u32, f32, f32)], dt: f32) {
        if errands.is_empty() {
            self.step(dt);
            return;
        }
        self.time += dt;
        self.rebuild_index();
        for i in 0..self.creatures.len() {
            let mut c = self.creatures[i];
            let e = errands.iter().find(|e| e.0 == c.id).unwrap();
            c.state = State::Migrating;
            let there = dist(c.x, c.y, e.1, e.2) < 30.0;
            (c.tx, c.ty) = if there { (c.x, c.y) } else { (e.1, e.2) };
            self.move_creature(&mut c, if there { 0.0 } else { 0.6 }, dt);
            self.creatures[i] = c;
        }
    }
}
