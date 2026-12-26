// Where a hunter killer thinks he may be. It keeps a few hundred guesses; each has somewhere to go, as a man would: along a road, to a
// settlement he hasn't been to, into a house to lie low, or simply on across country. What share of them does which is what it has
// learned of his ways. It goes where most of them will be by the time it can be there, looks from where it sees the most of
// them, and may stand and wait where he ought to pass.
//
// Nothing here may look at him: it is all worked out from the clues (killer.rs has him off the world meanwhile).
use super::*;

/// What a guess is about.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Aim {
    /// On across country, or about, or nowhere.
    Drift,
    /// Along a road: which, the point of it he makes for, and whether that is onward from its beginning.
    Road(u16, u16, bool),
    /// To a settlement.
    Town(u16),
    /// Into a building, to stay there a while.
    In(u16),
}

/// How far ahead it thinks (seconds), and how many of its guesses it thinks through.
const AHEAD: [f32; 5] = [0.0, 20.0, 50.0, 100.0, 170.0];
const EVERY: usize = 3;
/// It stands and waits for him if so great a share of them will come its way within `COMING` seconds; for so long.
const WORTH_WAITING: f32 = 0.10;
const COMING: f32 = 30.0;
const WAITS: (f32, f32) = (9.0, 17.0);
/// Ground it has looked over is not where it thinks of next, for so long.
const LOOKED_LASTS: f32 = 260.0;
const LOOKED_WIDE: f32 = 420.0;

impl World {
    /// The nearest road within `within` of a place: which, between which of its points, and how far off.
    pub(super) fn road_near(&self, x: f32, y: f32, within: f32) -> Option<(usize, usize, f32)> {
        let n = self.nav.as_ref()?;
        let mut best: Option<(usize, usize, f32)> = None;
        for (r, road) in n.ruins.roads.iter().enumerate().filter(|r| !r.1.street) {
            for (i, q) in road.pts.windows(2).enumerate() {
                let ((ax, ay), (bx, by)) = (q[0], q[1]);
                let w = best.map_or(within, |b| b.2);
                if x < ax.min(bx) - w || x > ax.max(bx) + w || y < ay.min(by) - w || y > ay.max(by) + w {
                    continue;
                }
                let (dx, dy) = (bx - ax, by - ay);
                let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                let d = dist(ax + dx * t, ay + dy * t, x, y);
                if d < w {
                    best = Some((r, i, d));
                }
            }
        }
        best
    }

    /// A settlement for him to go to from a place: the nearer the likelier, and seldom one he has already been through.
    fn town_for(&self, x: f32, y: f32, done: &[usize], rng: &mut Rng) -> Option<u16> {
        let n = self.nav.as_ref()?;
        let worth: Vec<f32> = n.ruins.settlements.iter().enumerate().map(|(i, s)| {
            let d = dist(s.x, s.y, x, y);
            if d < s.hw.max(s.hh) + 150.0 { 0.0 } else { (1.0 / (900.0 + d)).powi(2) * if done.contains(&i) { 0.15 } else { 1.0 } }
        }).collect();
        let mut u = rng.f() * worth.iter().sum::<f32>();
        worth.iter().position(|w| { u -= w; u < 0.0 }).map(|i| i as u16)
    }

    /// The settlement a place belongs to.
    pub(in crate::sim) fn town_at(&self, x: f32, y: f32) -> Option<usize> {
        self.nav.as_ref()?.ruins.settlements.iter().position(|s| dist(s.x, s.y, x, y) < s.hw.max(s.hh) + 200.0)
    }

    /// Gives its guesses somewhere to go, a moment after a clue: he won't stand there and wait for it.
    pub(super) fn sorts_guesses(&self, h: &mut Hunt, k: &mut Killer) {
        let Some(l) = k.lead.filter(|_| !k.wits.sorted) else { return };
        let age = self.time - l.at;
        if age < 1.0 {
            return;
        }
        k.wits.sorted = true;
        let Some(n) = self.nav.as_ref() else { return };
        let ways = k.wits.habits;
        let walked = age * HIS_WALK;
        let road = self.road_near(l.x, l.y, 260.0 + (walked * 0.5).min(500.0));
        let houses: Vec<u16> = (0..n.ruins.buildings.len()).filter(|&b| dist(n.ruins.buildings[b].x, n.ruins.buildings[b].y, l.x, l.y) < 340.0 + (walked * 0.5).min(400.0)).map(|b| b as u16).collect();
        // (he has just come out of the one with the shard in it)
        let hide = if houses.is_empty() { 0.0 } else { (0.10 + 0.40 * ways.rooms) * if l.what == Sign::Shard { 0.5 } else { 1.0 } };
        let by_road = road.map_or(0.0, |r| (0.15 + 0.65 * ways.roads) * (1.0 - r.2 / 900.0));
        let near = l.err + walked + 120.0;
        let rng = &mut h.rng;
        for g in k.guesses.iter_mut().filter(|g| dist(g.x, g.y, l.x, l.y) < near) {
            g.aim = Aim::Drift;
            let u = rng.f();
            if u < hide {
                (g.aim, g.pace) = (Aim::In(houses[rng.below(houses.len())]), rng.range(0.7, 1.2));
            } else if u < hide + (1.0 - hide) * by_road {
                let (r, i, _) = road.unwrap();
                let (a, b) = (n.ruins.roads[r].pts[i], n.ruins.roads[r].pts[i + 1]);
                let on = match l.head {
                    Some(q) => ((b.1 - a.1).atan2(b.0 - a.0) - q).cos() > 0.0,
                    None => rng.chance(0.5),
                };
                let on = if rng.chance(0.85) { on } else { !on };
                (g.aim, g.pace) = (Aim::Road(r as u16, if on { i + 1 } else { i } as u16, on), rng.range(0.75, 1.05));
            } else if rng.chance(0.4) {
                if let Some(t) = self.town_for(g.x, g.y, &k.wits.done, rng) {
                    (g.aim, g.pace) = (Aim::Town(t), rng.range(0.6, 1.05));
                }
            }
        }
    }

    /// Where a guess makes for just now.
    fn makes_for(&self, g: &Guess) -> Option<(f32, f32)> {
        let n = self.nav.as_ref()?;
        match g.aim {
            Aim::Drift => None,
            Aim::Road(r, i, _) => n.ruins.roads.get(r as usize)?.pts.get(i as usize).copied(),
            Aim::Town(t) => n.ruins.settlements.get(t as usize).map(|s| (s.x, s.y)),
            Aim::In(b) => n.ruins.buildings.get(b as usize).map(|b| (b.x, b.y)),
        }
    }

    /// Where he may be, `dt` seconds later.
    pub(super) fn guess_on(&self, h: &mut Hunt, k: &mut Killer, dt: f32) {
        self.sorts_guesses(h, k);
        let stale = k.lead.map_or(1e9, |l| self.time - l.at);
        k.wits.looked.retain(|q| self.time - q.2 < LOOKED_LASTS);
        for g in &mut k.guesses {
            if stale > 240.0 && h.rng.chance(0.002) {
                *g = self.elsewhere(&k.wits, &mut h.rng);
                continue;
            }
            let go = HIS_WALK * g.pace * dt;
            let Some(to) = self.makes_for(g) else {
                g.a += gauss(&mut h.rng) * 0.10;
                let (x, y) = (g.x + g.a.cos() * go, g.y + g.a.sin() * go);
                if self.terrain.is_land(x, y) {
                    (g.x, g.y) = (x, y);
                } else {
                    g.a += h.rng.range(1.0, 5.0);
                }
                continue;
            };
            let d = dist(g.x, g.y, to.0, to.1);
            if d > go + 6.0 {
                g.a = (to.1 - g.y).atan2(to.0 - g.x);
                // (round a bay or a lake as best it can)
                let step = [0.0f32, 0.7, -0.7, 1.4, -1.4].iter().map(|q| (g.x + (g.a + q).cos() * go, g.y + (g.a + q).sin() * go)).find(|p| self.terrain.is_land(p.0, p.1));
                match step {
                    Some(p) => (g.x, g.y) = p,
                    None => g.aim = Aim::Drift,
                }
                continue;
            }
            g.aim = match g.aim {
                Aim::Road(r, i, on) => {
                    let end = self.nav.as_ref().map_or(0, |n| n.ruins.roads[r as usize].pts.len());
                    let j = if on { i as usize + 1 } else { (i as usize).wrapping_sub(1) };
                    if j < end { Aim::Road(r, j as u16, on) } else { self.road_on(g, r, &mut h.rng) }
                }
                Aim::Town(t) => {
                    let n = self.nav.as_ref().unwrap();
                    let s = &n.ruins.settlements[t as usize];
                    let b = (0..12).map(|_| h.rng.below(n.ruins.buildings.len())).find(|&b| dist(n.ruins.buildings[b].x, n.ruins.buildings[b].y, s.x, s.y) < s.hw.max(s.hh) + 100.0);
                    b.map_or(Aim::Drift, |b| Aim::In(b as u16))
                }
                // (he stays indoors for some minutes, and then goes on)
                Aim::In(b) if !h.rng.chance(0.004) => Aim::In(b),
                Aim::In(_) => self.town_for(g.x, g.y, &k.wits.done, &mut h.rng).map_or(Aim::Drift, Aim::Town),
                a => a,
            };
        }
    }

    /// At the end of a road: on along another that begins there, or into the settlement.
    fn road_on(&self, g: &Guess, had: u16, rng: &mut Rng) -> Aim {
        let Some(n) = self.nav.as_ref() else { return Aim::Drift };
        let mut on: Vec<Aim> = Vec::new();
        for (r, q) in n.ruins.roads.iter().enumerate().filter(|(r, q)| *r != had as usize && !q.street && q.pts.len() > 1) {
            let last = q.pts.len() - 1;
            if dist(q.pts[0].0, q.pts[0].1, g.x, g.y) < 160.0 {
                on.push(Aim::Road(r as u16, 1, true));
            }
            if dist(q.pts[last].0, q.pts[last].1, g.x, g.y) < 160.0 {
                on.push(Aim::Road(r as u16, last as u16 - 1, false));
            }
        }
        if on.is_empty() || rng.chance(0.5) {
            if let Some(t) = self.town_at(g.x, g.y) {
                return Aim::Town(t as u16);
            }
        }
        if on.is_empty() { Aim::Drift } else { on[rng.below(on.len())] }
    }

    /// Where a guess will be in `t` seconds.
    fn later(&self, g: &Guess, t: f32) -> (f32, f32) {
        let mut go = HIS_WALK * g.pace * t;
        let (mut x, mut y) = (g.x, g.y);
        if let Aim::Road(r, i, on) = g.aim {
            let Some(q) = self.nav.as_ref().and_then(|n| n.ruins.roads.get(r as usize)) else { return (x, y) };
            let mut i = i as usize;
            while let Some(&p) = q.pts.get(i) {
                let d = dist(x, y, p.0, p.1);
                if d >= go {
                    break;
                }
                go -= d;
                (x, y) = p;
                let j = if on { i + 1 } else { i.wrapping_sub(1) };
                if j >= q.pts.len() {
                    return (x, y);
                }
                i = j;
            }
            let p = q.pts[i.min(q.pts.len() - 1)];
            let d = dist(x, y, p.0, p.1).max(1.0);
            return (x + (p.0 - x) / d * go.min(d), y + (p.1 - y) / d * go.min(d));
        }
        if let Some(p) = self.makes_for(g) {
            let d = dist(x, y, p.0, p.1).max(1.0);
            return (x + (p.0 - x) / d * go.min(d), y + (p.1 - y) / d * go.min(d));
        }
        (x + g.a.cos() * go, y + g.a.sin() * go)
    }

    /// A guess with nothing to go on, but not where it has just looked, nor where he has no more business.
    pub(super) fn elsewhere(&self, w: &Wits, rng: &mut Rng) -> Guess {
        let mut g = self.anywhere(rng);
        for _ in 0..4 {
            let been = w.looked.iter().any(|q| dist(q.0, q.1, g.x, g.y) < LOOKED_WIDE);
            let done = !w.done.is_empty() && self.town_at(g.x, g.y).map_or(false, |t| w.done.contains(&t)) && rng.chance(0.8);
            if !been && !done {
                break;
            }
            g = self.anywhere(rng);
        }
        g
    }

    /// It looks about, and he isn't there: those guesses go to join the others.
    pub(super) fn crosses_off(&self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        if k.sees || matches!(k.plan, Plan::Sleep | Plan::Feed) || self.is_dazed(c.id) || k.nods(self.time) {
            return;
        }
        if k.wits.looked.last().map_or(true, |q| dist(q.0, q.1, c.x, c.y) > 200.0) {
            k.wits.looked.push((c.x, c.y, self.time));
        }
        let far = self.killer_sight(sleep::night_depth(self.time_of_day()), false) * 0.75;
        let gaze = k.wits.gaze;
        let gone: Vec<bool> = k.guesses.iter().map(|g| {
            let d = dist(g.x, g.y, c.x, c.y);
            if d > far {
                return false;
            }
            let off = turn_between((g.y - c.y).atan2(g.x - c.x), gaze).abs();
            (d < 45.0 || off < FOCUS || off < EDGE && d < far * 0.55) && self.view_share(c.x, c.y, g.x, g.y) > 0.5 && self.line_of_sight(c.x, c.y, g.x, g.y) && !self.view_blocked(c.x, c.y, g.x, g.y, 8.0)
        }).collect();
        let left: Vec<Guess> = k.guesses.iter().zip(&gone).filter(|g| !g.1).map(|g| *g.0).collect();
        let age = k.lead.map_or(1e9, |l| self.time - l.at);
        for (g, _) in k.guesses.iter_mut().zip(&gone).filter(|g| *g.1) {
            if left.len() > 6 {
                *g = left[h.rng.below(left.len())];
                g.a += gauss(&mut h.rng) * 0.6;
                (g.x, g.y) = { let p = (g.x + gauss(&mut h.rng) * 12.0, g.y + gauss(&mut h.rng) * 12.0); if self.terrain.is_land(p.0, p.1) { p } else { (g.x, g.y) } };
            } else if let Some(l) = k.lead.filter(|_| age < 240.0) {
                // (nowhere it thought of: anywhere he can have got to by now)
                let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), h.rng.range(0.2, 1.0) * (age * HIS_WALK + 150.0));
                let (x, y) = (l.x + a.cos() * r, l.y + a.sin() * r);
                *g = if self.terrain.is_land(x, y) { Guess { x, y, a, pace: 0.8, aim: Aim::Drift } } else { self.elsewhere(&k.wits, &mut h.rng) };
            } else {
                *g = self.elsewhere(&k.wits, &mut h.rng);
            }
        }
    }

    /// On to where he is likeliest to be when it gets there.
    pub(super) fn picks_goal(&self, h: &mut Hunt, k: &mut Killer, c: &Creature, other: Option<Other>, news: f32) {
        // (where each of them will be: worked out once, and then asked often)
        let some: Vec<Guess> = k.guesses.iter().step_by(EVERY).copied().collect();
        let then: Vec<Vec<(f32, f32)>> = AHEAD.iter().map(|&t| some.iter().map(|g| self.later(g, t)).collect()).collect();
        let close = news < 90.0 && k.lead.map_or(false, |l| dist(l.x, l.y, c.x, c.y) < 900.0);
        let wide = if close { 190.0 } else { 320.0 };
        let worth = |p: (f32, f32)| {
            let t = dist(c.x, c.y, p.0, p.1) * 1.2 / k.pace.max(30.0);
            let i = (0..AHEAD.len()).min_by(|&a, &b| (AHEAD[a] - t).abs().total_cmp(&(AHEAD[b] - t).abs())).unwrap();
            let n = then[i].iter().filter(|q| dist(q.0, q.1, p.0, p.1) < wide).count() as f32;
            // (it leaves the ground round the other hunter to that one, unless it has fresh news*)
            let its = other.map_or(1.0, |o| {
                let d = dist(o.x, o.y, p.0, p.1);
                if o.first && d < APART {
                    0.01
                } else if news > 45.0 && d < APART && d < dist(c.x, c.y, p.0, p.1) {
                    0.3
                } else {
                    1.0
                }
            });
            (n + 0.05) / (if close { 14.0 } else { 35.0 } + t) * its
        };
        let there = dist(c.x, c.y, k.goal.0, k.goal.1) < 80.0;
        let mut best = (if there { 0.0 } else { worth(k.goal) * 1.35 }, k.goal);
        for _ in 0..26 {
            let p = then[h.rng.below(AHEAD.len())][h.rng.below(some.len())];
            if self.terrain.is_land(p.0, p.1) {
                let v = worth(p);
                if v > best.0 {
                    best = (v, p);
                }
            }
        }
        if best.1 != k.goal {
            k.goal = if close || dist(best.1 .0, best.1 .1, c.x, c.y) < 700.0 { self.overlooks(h, k, c, best.1) } else { best.1 };
        }
    }

    /// The place about `p` from which it would see the most of its guesses: round the corner, not in front of it.
    fn overlooks(&self, h: &mut Hunt, k: &Killer, c: &Creature, p: (f32, f32)) -> (f32, f32) {
        let near: Vec<(f32, f32)> = k.guesses.iter().filter(|g| dist(g.x, g.y, p.0, p.1) < 260.0).step_by(4).take(14).map(|g| (g.x, g.y)).collect();
        if near.len() < 4 {
            return p;
        }
        let far = self.killer_sight(sleep::night_depth(self.time_of_day()), false) * 0.75;
        let mut best = (f32::MIN, p);
        let turn = h.rng.range(0.0, 6.28);
        for i in 0..6 {
            let q = if i == 0 { p } else { let (a, r) = (turn + i as f32 * 1.257, h.rng.range(60.0, 170.0)); (p.0 + a.cos() * r, p.1 + a.sin() * r) };
            if !self.terrain.is_land(q.0, q.1) || (i > 0 && self.indoors(q.0, q.1)) {
                continue;
            }
            let sees = near.iter().filter(|g| dist(g.0, g.1, q.0, q.1) < far && self.view_share(q.0, q.1, g.0, g.1) > 0.5 && self.line_of_sight(q.0, q.1, g.0, g.1) && !self.view_blocked(q.0, q.1, g.0, g.1, 8.0)).count() as f32;
            let v = sees - dist(q.0, q.1, c.x, c.y) / 120.0;
            if v > best.0 {
                best = (v, q);
            }
        }
        best.1
    }

    /// Whether he ought to come by here soon: how long to wait for him, and from where he would come.
    pub(super) fn waits_for_him(&self, h: &mut Hunt, k: &Killer, c: &Creature) -> Option<(f32, (f32, f32))> {
        let (mut n, mut all, mut from) = (0, 0, (0.0, 0.0));
        for g in k.guesses.iter().step_by(EVERY) {
            all += 1;
            if g.pace < 0.3 || dist(g.x, g.y, c.x, c.y) < 260.0 {
                continue;
            }
            if [COMING * 0.5, COMING].iter().any(|&t| { let p = self.later(g, t); dist(p.0, p.1, c.x, c.y) < 200.0 }) {
                n += 1;
                from = (from.0 + g.x, from.1 + g.y);
            }
        }
        (n as f32 > all as f32 * WORTH_WAITING).then(|| (h.rng.range(WAITS.0, WAITS.1), (from.0 / n as f32, from.1 / n as f32)))
    }

    /// The trail has given out. On a road it thinks he has gone along it, most likely the way he was heading; at the water, that he has
    /// crossed it or kept along it.
    pub(super) fn trail_ends(&self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let Some(l) = k.lead.filter(|l| matches!(l.what, Sign::Print | Sign::Blood) && dist(l.x, l.y, c.x, c.y) < 260.0) else { return };
        let walked = ((self.time - l.at) * HIS_WALK).min(2500.0);
        let head = l.head.unwrap_or(c.heading);
        let share = 0.75;
        if let Some((r, i, _)) = self.road_near(l.x, l.y, 110.0) {
            let q = &self.nav.as_ref().unwrap().ruins.roads[r].pts;
            let onward = ((q[i + 1].1 - q[i].1).atan2(q[i + 1].0 - q[i].0) - head).cos() > 0.0;
            for g in &mut k.guesses {
                if h.rng.chance(share) {
                    let on = if h.rng.chance(0.72) { onward } else { !onward };
                    let at = Guess { x: l.x, y: l.y, a: head, pace: h.rng.range(0.75, 1.05), aim: Aim::Road(r as u16, if on { i + 1 } else { i } as u16, on) };
                    let p = self.later(&at, walked / HIS_WALK);
                    let j = if on { (i + 1..q.len()).find(|&j| dist(q[j].0, q[j].1, l.x, l.y) > dist(p.0, p.1, l.x, l.y)).unwrap_or(q.len() - 1) } else { (0..=i).rev().find(|&j| dist(q[j].0, q[j].1, l.x, l.y) > dist(p.0, p.1, l.x, l.y)).unwrap_or(0) };
                    *g = Guess { x: p.0, y: p.1, aim: Aim::Road(r as u16, j as u16, on), ..at };
                }
            }
            k.wits.habits.roads += 0.2 * (1.0 - k.wits.habits.roads);
            k.wits.sorted = true;
        } else if [60.0, 120.0].iter().any(|d| (0..5).any(|i| { let a = head + (i as f32 - 2.0) * 0.6; self.terrain.depth_at(l.x + a.cos() * d, l.y + a.sin() * d) > 0.08 || !self.terrain.is_land(l.x + a.cos() * d, l.y + a.sin() * d) })) {
            for g in &mut k.guesses {
                if h.rng.chance(share) {
                    for _ in 0..8 {
                        let (a, r) = (head + gauss(&mut h.rng) * 0.9, h.rng.range(0.3, 1.0) * walked + 90.0);
                        let p = (l.x + a.cos() * r, l.y + a.sin() * r);
                        if self.terrain.is_land(p.0, p.1) {
                            *g = Guess { x: p.0, y: p.1, a, pace: h.rng.range(0.5, 1.0), aim: Aim::Drift };
                            break;
                        }
                    }
                }
            }
            k.wits.sorted = true;
        }
    }
}
