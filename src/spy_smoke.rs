// Windows the spy can crack open, and the smoke of his fires indoors. With every way out shut, a fire fills its room with smoke
// that suffocates him and any animal in there, a small room soonest. An open window or doorway lets it out, and with it the smell
// of his cooking and of himself.
//
// The numbers at the top are starting values, there to be changed. Without a spy no window ever moves and no room fills.

use super::kit::Fire;
use super::*;

/// What a fire gives off a second, as the floor it would fill to the full. (A room 60 by 60 is full in 9 s.)
const GIVES_OFF: f32 = 400.0;
/// How fast smoke goes through an opening, for each unit of its width; and what gets out through the cracks of a shut room, a second.
const DRAWS: f32 = 85.0;
/// The same between two rooms through an open doorway: rooms joined by one soon share their air, so that a window open in one airs
/// the other too.
const SHARES: f32 = 425.0;
/// The flow is worked out in this many parts a tick, or small rooms would slosh.
const PARTS: usize = 5;
const SEEPS: f32 = 1.0 / 90.0;
/// How thick it must be to be noticed, to choke (0-1), and to hide things.
pub const HAZE: f32 = 0.3;
pub const CHOKES: f32 = 0.5;
const HIDES: f32 = 0.6;
/// The share of its health anything loses a second where it only just chokes, and where the smoke is thickest.
const COSTS: (f32, f32) = (0.04, 0.14);
/// How far off smoke that comes out of a house is seen, by day and by night, at its thickest; how clever an animal must be to know what
/// it means* (every hunter killer does*), and how often it looks.
const SMOKE_SEEN: (f32, f32) = (900.0, 450.0);
const CLEVER: f32 = 8.0;
const LOOKS: f32 = 4.0;
/// Seconds between one coughing fit and the next, and between one look at the air and the next.
const COUGHS: f32 = 1.4;
const TICK: f32 = 0.2;
/// How much smell is left for every room it drifts through, and how strongly his own drifts out of an open window (blood and
/// cooking are 1).
const DRIFTS: f32 = 0.7;
const BODY: f32 = 0.4;

/// Smoke in a room.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Smoky {
    pub room: (usize, usize),
    /// 0 clear to 1.
    pub fill: f32,
}

/// The air indoors. (Not saved among his things but after them, so that runs from before there was any can still be read.)
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Air {
    pub rooms: Vec<Smoky>,
    /// The windows he has cracked open: building, and number there.
    pub open: Vec<(usize, usize)>,
    t: f32,
    cough_t: f32,
    /// How thick it is where he stands.
    pub here: f32,
    /// Until the animals next look up at the smoke.
    #[serde(skip)]
    look_t: f32,
}

impl Air {
    pub fn fill(&self, room: (usize, usize)) -> f32 {
        self.rooms.iter().find(|q| q.room == room).map_or(0.0, |q| q.fill)
    }
}

/// Where the air of a building leaves it: the place just outside, how much of a smell is left by then, and whether it is by a window.
pub struct Outlet {
    pub at: (f32, f32),
    pub share: f32,
    pub window: bool,
}

/// An opening the air goes through: its middle and which way its wall runs, its width, the rooms either side (None: outdoors), and whether it is a window.
type Gap = ((f32, f32), bool, f32, [Option<usize>; 2], bool);

impl World {
    /// The rooms on the two sides of a window.
    fn beside_window(h: &crate::ruins::Building, o: &crate::ruins::Window) -> [Option<usize>; 2] {
        [-4.0, 4.0].map(|d| {
            let (x, y) = if o.vertical { (o.x + d, o.y) } else { (o.x, o.y + d) };
            h.rooms.iter().position(|r| x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1)
        })
    }

    /// Everything in building `b` that air goes through as it stands.
    fn gaps(&self, open: &[(usize, usize)], b: usize) -> Vec<Gap> {
        let Some(nav) = &self.nav else { return Vec::new() };
        let h = &nav.ruins.buildings[b];
        let mut out: Vec<Gap> = h.openings.iter().filter(|o| o.open || o.breach).map(|o| ((o.x, o.y), o.vertical, o.width, [Some(o.a), o.b], false)).collect();
        out.extend(open.iter().filter(|w| w.0 == b).filter_map(|w| nav.windows[b].get(w.1)).map(|o| ((o.x, o.y), o.vertical, o.width, Self::beside_window(h, o), true)));
        out
    }

    /// Where the air of a room gets out of doors, through however many rooms.
    pub(super) fn outlets(&self, open: &[(usize, usize)], (b, r): (usize, usize)) -> Vec<Outlet> {
        let Some(nav) = &self.nav else { return Vec::new() };
        let h = &nav.ruins.buildings[b];
        let gaps = self.gaps(open, b);
        let mut left = vec![0.0f32; h.rooms.len()];
        left[r] = 1.0;
        let mut next = vec![r];
        while let Some(q) = next.pop() {
            for g in &gaps {
                for (from, to) in [(g.3[0], g.3[1]), (g.3[1], g.3[0])] {
                    if let (Some(from), Some(to)) = (from, to) {
                        if from == q && left[to] < left[q] * DRIFTS - 0.001 {
                            left[to] = left[q] * DRIFTS;
                            next.push(to);
                        }
                    }
                }
            }
        }
        gaps.iter().filter_map(|&((x, y), vertical, _, sides, window)| {
            let room = match sides {
                [Some(q), None] | [None, Some(q)] => q,
                _ => return None,
            };
            let (mx, my) = h.rooms[room].mid();
            let (u, v) = if vertical { (x + 8.0 * (x - mx).signum(), y) } else { (x, y + 8.0 * (y - my).signum()) };
            (left[room] > 0.0).then(|| Outlet { at: h.to_world(u, v), share: left[room], window })
        }).collect()
    }

    /// Where smoke comes out of doors, and how thick it is there, for drawing.
    pub fn smoke_vents(&self) -> Vec<((f32, f32), f32)> {
        self.spy.as_ref().map_or(Vec::new(), |s| self.vents_of(&s.kit.air))
    }

    /// Whether an animal outdoors sees smoke that comes out there: it hangs over the roofs, so only a hill hides it.
    pub(in crate::sim) fn sees_smoke(&self, q: &Creature, v: &((f32, f32), f32)) -> bool {
        let night = sleep::night_depth(self.time_of_day());
        let far = (SMOKE_SEEN.0 + (SMOKE_SEEN.1 - SMOKE_SEEN.0) * night) * (v.1 / HAZE).clamp(0.3, 1.0) * self.vision_mult();
        dist(q.x, q.y, v.0 .0, v.0 .1) < far && self.line_of_sight(q.x, q.y, v.0 .0, v.0 .1)
    }

    /// The clever ones among the hungry hunters know what smoke from a house means*, and come to see.
    fn smoke_draws(&mut self, air: &Air) {
        for v in self.vents_of(air) {
            let mut near = Vec::new();
            self.creature_grid.query(v.0 .0, v.0 .1, SMOKE_SEEN.0, &mut near);
            for j in near {
                let q = self.creatures[j as usize];
                if q.stat(INT) < CLEVER || !self.looks_for_food(&q, 70.0) || q.sp == DSUC || self.indoors(q.x, q.y) || !self.sees_smoke(&q, &v) || !self.rng.chance(0.25) {
                    continue;
                }
                let at = self.near_point_land(v.0 .0, v.0 .1, 40.0);
                let q = &mut self.creatures[j as usize];
                (q.heed, q.heed_id, q.heed_at) = (Heed::Meal, 0, at);
                q.heed_t = 15.0 + dist(q.x, q.y, at.0, at.1) / (q.def().max_speed * q.speed_mult() * 0.4).max(5.0);
                q.hunt_rest = 0.0;
            }
        }
    }

    fn vents_of(&self, air: &Air) -> Vec<((f32, f32), f32)> {
        let mut out = Vec::new();
        for q in air.rooms.iter().filter(|q| q.fill > 0.04) {
            // (each room's own openings only)
            out.extend(self.outlets(&air.open, q.room).into_iter().filter(|o| o.share >= 1.0).map(|o| (o.at, q.fill)));
        }
        out
    }

    /// The window he faces, within reach and with nothing in between, and how far off it is.
    pub(super) fn window_faced(&self, s: &Spy, x: f32, y: f32) -> Option<(usize, usize, f32)> {
        let nav = self.nav.as_ref()?;
        let mut best: Option<(usize, usize, f32)> = None;
        for (b, h) in nav.ruins.buildings.iter().enumerate().filter(|(_, h)| dist(h.x, h.y, x, y) < (h.w + h.h) * 0.6 + 60.0) {
            let (u, v) = h.to_local(x, y);
            for (k, o) in nav.windows[b].iter().enumerate() {
                let d = dist(o.x, o.y, u, v);
                if d > REACH + 6.0 || best.map_or(false, |q| d >= q.2) {
                    continue;
                }
                let at = h.to_world(o.x, o.y);
                // (the sill on his side)
                let near = if o.vertical { h.to_world(o.x + 5.0 * (u - o.x).signum(), o.y) } else { h.to_world(o.x, o.y + 5.0 * (v - o.y).signum()) };
                if (d < 10.0 || turn_between((at.1 - y).atan2(at.0 - x), s.aim).abs() < 0.75) && !self.wall_between(x, y, near.0, near.1) {
                    best = Some((b, k, d));
                }
            }
        }
        best
    }

    /// The window E would open or shut: the one he faces, unless he faces a fire he can do something with more squarely.
    pub(super) fn window_at_hand(&self, s: &Spy, x: f32, y: f32) -> Option<(usize, usize)> {
        if s.kit.job.is_some() || s.kit.asleep || s.kit.up.is_some() || s.swimming || s.search_t > 0.0 {
            return None;
        }
        let (b, k, _) = self.window_faced(s, x, y)?;
        let at = self.window_place(b, k)?;
        if self.faces_fire(s, x, y, at) {
            return None;
        }
        let off = |p: (f32, f32)| turn_between((p.1 - y).atan2(p.0 - x), s.aim).abs();
        match self.at_hand_place(s, x, y) {
            Some(p) if off(p) < off(at) => None,
            _ => Some((b, k)),
        }
    }

    pub fn window_place(&self, b: usize, k: usize) -> Option<(f32, f32)> {
        let nav = self.nav.as_ref()?;
        let o = nav.windows.get(b)?.get(k)?;
        Some(nav.ruins.buildings[b].to_world(o.x, o.y))
    }

    pub(super) fn window_prompt(&self, s: &Spy) -> Option<String> {
        let w = self.window_at_hand(s, s.x, s.y)?;
        Some(if s.kit.air.open.contains(&w) { "[E] Shut the window" } else { "[E] Crack the window open" }.into())
    }

    /// E at a window.
    pub(super) fn spy_windows(&mut self, s: &mut Spy, c: &Creature, o: &mut Orders) {
        if !o.interact || s.bandage_t > 0.0 {
            return;
        }
        let Some(w) = self.window_at_hand(s, c.x, c.y) else { return };
        let Some((x, y)) = self.window_place(w.0, w.1) else { return };
        o.interact = false;
        if let Some(i) = s.kit.air.open.iter().position(|q| *q == w) {
            s.kit.air.open.swap_remove(i);
            s.cue_at("door_close", 0.4, x, y, 400.0);
        } else {
            s.kit.air.open.push(w);
            s.cue_at("door_open", 0.4, x, y, 400.0);
            let street = self.nav.as_ref().map_or(false, |n| n.windows[w.0][w.1].out != 0);
            s.note(if street { "Window open. Smoke gets out, where clever hunters see it, and so do smells." } else { "Window open, into the next room." });
        }
    }

    /// Smoke goes round the rooms, and chokes what is in them.
    pub(super) fn spy_air(&mut self, s: &mut Spy, c: &mut Creature, dt: f32) {
        let burning = s.kit.fires.iter().any(|f| f.left > 0.0);
        if !burning && s.kit.air.rooms.is_empty() {
            s.kit.air.here = 0.0;
            return;
        }
        let Some(nav) = self.nav.clone() else { return };
        s.kit.air.t += dt;
        while s.kit.air.t >= TICK {
            s.kit.air.t -= TICK;
            self.drift(s, &nav);
            self.choke_animals(s, &nav);
            s.kit.air.look_t -= TICK;
            if s.kit.air.look_t <= 0.0 {
                s.kit.air.look_t = LOOKS;
                self.smoke_draws(&s.kit.air);
            }
        }
        // and him
        let was = s.kit.air.here;
        let here = if s.kit.aloft() { 0.0 } else { nav.room_at(c.x, c.y).map_or(0.0, |r| s.kit.air.fill(r)) };
        s.kit.air.here = here;
        s.kit.alarm |= s.kit.asleep && here > HAZE;
        if here >= CHOKES {
            c.health -= HEALTH * costs(here) * dt;
            s.kit.air.cough_t -= dt;
            if s.kit.air.cough_t <= 0.0 {
                s.kit.air.cough_t = COUGHS;
                s.cue("spy_tired", 0.8);
            }
            if was < CHOKES {
                s.note("You are suffocating! Open a window or get out.");
            }
        } else {
            s.kit.air.cough_t = 0.0;
            if here > HAZE && was <= HAZE {
                s.note("Smoke is filling the room. Open a window, or put the fire out.");
            }
        }
    }

    fn drift(&self, s: &mut Spy, nav: &indoors::Nav) {
        let area = |(b, r): (usize, usize)| { let q = &nav.ruins.buildings[b].rooms[r]; (q.w() * q.h()).max(400.0) };
        let smoking = |f: &&Fire| f.left > 0.0;
        let mut rooms = std::mem::take(&mut s.kit.air.rooms);
        let mut add = |room: (usize, usize), what: f32| match rooms.iter_mut().find(|q| q.room == room) {
            Some(q) => q.fill += what,
            None => rooms.push(Smoky { room, fill: what }),
        };
        for f in s.kit.fires.iter().filter(smoking) {
            if let Some(r) = nav.room_at(f.x, f.y) {
                add(r, GIVES_OFF * TICK / area(r));
            }
        }
        let mut houses: Vec<usize> = rooms.iter().map(|q| q.room.0).collect();
        houses.sort_unstable();
        houses.dedup();
        let mut moved: Vec<((usize, usize), f32)> = Vec::new();
        for &b in &houses {
            let was: Vec<f32> = (0..nav.ruins.buildings[b].rooms.len()).map(|r| rooms.iter().find(|q| q.room == (b, r)).map_or(0.0, |q| q.fill)).collect();
            let mut fill = was.clone();
            let gaps = self.gaps(&s.kit.air.open, b);
            for _ in 0..PARTS {
                let mut go = vec![0.0f32; fill.len()];
                for &(_, _, width, sides, window) in &gaps {
                    let part = width * TICK / PARTS as f32;
                    match sides {
                        [Some(p), Some(q)] if p != q => {
                            // (no more than would level the two)
                            let (a, z) = (area((b, p)), area((b, q)));
                            let n = (fill[p] - fill[q]) * (part * if window { DRAWS } else { SHARES }).min(0.2 * a * z / (a + z));
                            go[p] -= n / a;
                            go[q] += n / z;
                        }
                        [Some(p), None] | [None, Some(p)] => go[p] -= fill[p] * (part * DRAWS / area((b, p))).min(0.2),
                        _ => {}
                    }
                }
                for (f, g) in fill.iter_mut().zip(go) {
                    *f = (*f + g).max(0.0);
                }
            }
            moved.extend((0..fill.len()).filter(|&r| fill[r] != was[r]).map(|r| ((b, r), fill[r] - was[r])));
        }
        for (room, what) in moved {
            match rooms.iter_mut().find(|q| q.room == room) {
                Some(q) => q.fill += what,
                None => rooms.push(Smoky { room, fill: what }),
            }
        }
        for q in &mut rooms {
            q.fill = (q.fill * (1.0 - SEEPS * TICK)).clamp(0.0, 1.0);
        }
        let lit = |r: (usize, usize)| s.kit.fires.iter().any(|f| f.left > 0.0 && nav.room_at(f.x, f.y) == Some(r));
        rooms.retain(|q| q.fill > 0.004 || lit(q.room));
        s.kit.air.rooms = rooms;
    }

    /// Every animal in thick smoke loses health and makes for the way out, if there is one it fits through.
    fn choke_animals(&mut self, s: &mut Spy, nav: &indoors::Nav) {
        let mut near = Vec::new();
        for q in s.kit.air.rooms.iter().filter(|q| q.fill >= CHOKES) {
            let (b, r) = q.room;
            let (h, room) = (&nav.ruins.buildings[b], &nav.ruins.buildings[b].rooms[r]);
            let (x, y) = h.to_world(room.mid().0, room.mid().1);
            let mut some = Vec::new();
            self.creature_grid.query(x, y, room.w().hypot(room.h()) * 0.5 + 20.0, &mut some);
            near.extend(some.into_iter().map(|j| (j as usize, q.room, q.fill, (x, y))));
        }
        for (j, room, fill, mid) in near {
            let mut q = self.creatures[j];
            if !q.alive || q.id == s.id || nav.room_at(q.x, q.y) != Some(room) {
                continue;
            }
            q.health -= q.max_health() * costs(fill) * TICK;
            let blow = Slain { id: q.id, sp: q.sp, how: "smoke", x: q.x, y: q.y, d: dist(q.x, q.y, s.x, s.y), t: self.time, lost: costs(fill) * TICK };
            q.hurt_t = q.hurt_t.max(0.2);
            if q.health <= 0.0 {
                q.alive = false;
                q.cause = "smoke";
                s.kills += 1;
                s.slain.push(blow);
                self.creatures[j] = q;
                continue;
            }
            s.struck.push(blow);
            if q.state != State::Fleeing {
                self.startled(&mut q);
            }
            q.state = State::Fleeing;
            q.flee_t = q.flee_t.max(4.0);
            q.wander_t = 2.0;
            (q.fx, q.fy) = mid;
            (q.target_id, q.committed_to, q.irate_at) = (None, None, None);
            q.irate = 0.0;
            q.siege.left = 0.0;
            // (no hiding in here)
            (q.hide_t, q.hole) = (0.0, (-1.0, -1.0));
            q.hunt_rest = q.hunt_rest.max(20.0);
            if let Some(out) = nav.way_out(&q) {
                (q.tx, q.ty) = out;
            }
            self.creatures[j] = q;
        }
    }

    /// Whether an animal stands in smoke thick enough to cost it health.
    pub(in crate::sim) fn choking(&self, q: &Creature) -> bool {
        let Some(s) = self.spy.as_ref().filter(|s| !s.kit.air.rooms.is_empty()) else { return false };
        self.nav.as_ref().and_then(|n| n.room_at(q.x, q.y)).map_or(false, |r| s.kit.air.fill(r) >= CHOKES)
    }

    /// Whether the smoke in a room hides one of these places from the other. (Up close it doesn't.)
    pub(super) fn thick_between(&self, s: &Spy, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        if !s.kit.air.rooms.iter().any(|q| q.fill > HIDES) || dist(ax, ay, bx, by) < 45.0 {
            return false;
        }
        let Some(nav) = &self.nav else { return false };
        [(ax, ay), (bx, by)].iter().any(|p| nav.room_at(p.0, p.1).map_or(false, |r| s.kit.air.fill(r) > HIDES))
    }

    /// Where his smell comes from for noses out of doors, and how strong it is there, when he is in a room and `strong` is what
    /// he smells of blood, raw meat and cooking. Nothing gets through walls or shut windows.
    pub(super) fn smell_from(&self, s: &Spy, room: (usize, usize), strong: f32) -> Vec<((f32, f32), f32)> {
        self.outlets(&s.kit.air.open, room).into_iter().map(|o| (o.at, o.share * if o.window { strong.max(BODY) } else { strong })).filter(|q| q.1 > 0.0).collect()
    }
}

fn costs(fill: f32) -> f32 {
    COSTS.0 + (COSTS.1 - COSTS.0) * ((fill - CHOKES) / (1.0 - CHOKES)).clamp(0.0, 1.0)
}
