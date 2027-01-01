// How fair the hunter killers are to a man on foot, measured without a window:
//   --spy-test hunt-sneak     can he get past one? A hunter goes about an area where it heard something a while ago; he has to cross that
//                             area. Three ways: upright and straight on, creeping straight on, and with his wits about him.
//                             ISLA_TRIES=<places>, ISLA_HOUR=<0-24>, ISLA_SHOW=on
//   --spy-test hunt-trail     a hunter comes on his tracks 40 seconds behind him as he walks a long way over the island: does it catch up
//                             with him in five minutes, and how near does it get? ISLA_PRINTS=many for a print at every step.
//   --spy-test hunt-nights    he sleeps in a house, and a hunter that thinks he is somewhere in that settlement comes within 300 to 500 of
//                             it: how often does it find him in two minutes, with his doors shut, reinforced or open, or with a fire lit?
//                             (ISLA_FURIOUS=1: one that has lost its temper; ISLA_HOW=<shut, reinforced, open or fire>)
//   --spy-test hunt-pier      he lies on the pier, or isn't there, while a hunter searches the port for seven minutes: does it go up it?
//                             And does it when it has heard him there?
//   --spy-test hunt-doors     a house shut fast, with nobody in it, and clues round it, few or many: does a hunter in that settlement come to
//                             it, and does it break in? And how often does it try such a door on a hunch? (ISLA_TRIES=<houses>)
//   --spy-test hunt-still     no hunter killers: he keeps still for 90 seconds, standing, crouched and lying, 250 to 520 from a hungry
//                             hunter (ISLA_TRIES=<places>): how often does an animal come for him?
//   --spy-test hunt-after     he goes after a hurt one that has got away, running and creeping: does it stand and wait for him?
//   --spy-test hunt-duel      fights at close quarters: does it look after its own skin? ISLA_NEAR=<how far off it begins>,
//                             ISLA_FROM=<its health at the start>, ISLA_TRIES=<fights>
//
// The man with his wits about him knows no more of a hunter than the game shows a player: where it is while it is in his sight (and for
// a few seconds after), which way it looks, and the sign over it that says how nearly it has noticed him.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Upright,
    Creeping,
    Wits,
}

/// What came of one try.
#[derive(Clone, Copy, Debug, Default)]
struct Crossing {
    seen: bool,
    through: bool,
    nearly: bool,
    secs: f32,
    close: f32,
}

/// What he knows of a hunter: where, which way it looks, how nearly it has noticed him, and when he last saw it.
#[derive(Clone, Copy)]
struct Known {
    x: f32,
    y: f32,
    gaze: f32,
    notice: f32,
    at: f32,
}

/// Squares he plans his way over, about 28 across: which can be walked, and from which of them walls and water part him.
struct Ground {
    x0: f32,
    y0: f32,
    w: i32,
    h: i32,
    free: Vec<bool>,
}

const CELL: f32 = 28.0;
/// Steps it takes him to act on what he sees: about 0.4 s.
const REACTS: usize = 12;

impl Ground {
    fn survey(world: &World, a: (f32, f32), b: (f32, f32), room: f32) -> Ground {
        let (x0, y0) = ((a.0.min(b.0) - room).max(20.0), (a.1.min(b.1) - room).max(20.0));
        let (x1, y1) = ((a.0.max(b.0) + room).min(WORLD_W - 20.0), (a.1.max(b.1) + room).min(WORLD_H - 20.0));
        let (w, h) = (((x1 - x0) / CELL) as i32 + 1, ((y1 - y0) / CELL) as i32 + 1);
        let free = (0..w * h).map(|k| {
            let (x, y) = (x0 + (k % w) as f32 * CELL, y0 + (k / w) as f32 * CELL);
            world.footing(x, y) && world.terrain.depth_at(x, y) < 0.3 && !world.indoors(x, y) && !world.rock_grid.any(x, y, 80.0, |i| dist(x, y, world.rocks[i].x, world.rocks[i].y) < world.rocks[i].r + 10.0)
        }).collect();
        Ground { x0, y0, w, h, free }
    }

    fn at(&self, p: (i32, i32)) -> (f32, f32) {
        (self.x0 + p.0 as f32 * CELL, self.y0 + p.1 as f32 * CELL)
    }

    fn near(&self, p: (f32, f32)) -> (i32, i32) {
        let q = ((((p.0 - self.x0) / CELL).round() as i32).clamp(0, self.w - 1), (((p.1 - self.y0) / CELL).round() as i32).clamp(0, self.h - 1));
        (0..5i32).flat_map(|r| (-r..=r).flat_map(move |i| (-r..=r).map(move |j| (q.0 + i, q.1 + j)))).find(|q| self.is_free(*q)).unwrap_or(q)
    }

    fn is_free(&self, p: (i32, i32)) -> bool {
        p.0 >= 0 && p.1 >= 0 && p.0 < self.w && p.1 < self.h && self.free[(p.1 * self.w + p.0) as usize]
    }

    /// The cheapest way, where `dear` says what a square costs over and above its breadth.
    fn way(&self, world: &World, a: (f32, f32), b: (f32, f32), dear: impl Fn(f32, f32) -> f32) -> Option<Vec<(f32, f32)>> {
        let (s, g) = (self.near(a), self.near(b));
        let k = |p: (i32, i32)| (p.1 * self.w + p.0) as usize;
        let mut cost = vec![f32::MAX; self.free.len()];
        let mut from = vec![-1i32; self.free.len()];
        let mut worth: Vec<f32> = vec![-1.0; self.free.len()];
        let mut open = BinaryHeap::new();
        cost[k(s)] = 0.0;
        open.push((Reverse(0i64), s));
        while let Some((_, p)) = open.pop() {
            if p == g {
                let mut way = vec![b];
                let mut q = k(g) as i32;
                while from[q as usize] >= 0 {
                    way.push(self.at((q % self.w, q / self.w)));
                    q = from[q as usize];
                }
                way.reverse();
                return Some(way);
            }
            let (px, py) = self.at(p);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (p.0 + dx, p.1 + dy);
                if !self.is_free(n) {
                    continue;
                }
                let (x, y) = self.at(n);
                if world.wall_between(px, py, x, y) {
                    continue;
                }
                let i = k(n);
                if worth[i] < 0.0 {
                    worth[i] = 1.0 + dear(x, y);
                }
                let c = cost[k(p)] + (dx as f32).hypot(dy as f32) * worth[i];
                if c < cost[i] {
                    cost[i] = c;
                    from[i] = k(p) as i32;
                    let left = ((n.0 - g.0) as f32).hypot((n.1 - g.1) as f32);
                    open.push((Reverse(((c + left) * 100.0) as i64), n));
                }
            }
        }
        None
    }
}

fn turn(a: f32, b: f32) -> f32 {
    (a - b).sin().atan2((a - b).cos())
}

impl World {
    /// Whether anything stands between the two that hides one from the other: a wall, a hill, a rock, a thicket.
    fn hidden(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.view_share(ax, ay, bx, by) <= 0.0 || !self.line_of_sight(ax, ay, bx, by) || self.view_blocked(ax, ay, bx, by, 5.0)
    }

    pub(in crate::sim) fn at_the_hour(&mut self, h: f32) {
        self.time = DAY_SECONDS * (1.0 + (h - 6.0).rem_euclid(24.0) / 24.0);
    }

    /// Places to cross: the middle, where he starts and where he is going. Half of them by a settlement.
    fn crossings(&self, n: usize, rng: &mut Rng) -> Vec<((f32, f32), (f32, f32), (f32, f32))> {
        let mut out = Vec::new();
        let nav = self.nav.clone().unwrap();
        for k in 0..20000 {
            if out.len() >= n {
                break;
            }
            let m = if out.len() % 2 == 0 && !nav.ruins.settlements.is_empty() {
                let s = &nav.ruins.settlements[rng.below(nav.ruins.settlements.len())];
                let (a, r) = (rng.range(0.0, std::f32::consts::TAU), s.hw.max(s.hh) + rng.range(-200.0, 300.0));
                (s.x + a.cos() * r, s.y + a.sin() * r)
            } else {
                (rng.range(1500.0, WORLD_W - 1500.0), rng.range(1500.0, WORLD_H - 1500.0))
            };
            let a = k as f32 * 0.77;
            let (p, q) = ((m.0 + a.cos() * 650.0, m.1 + a.sin() * 650.0), (m.0 - a.cos() * 650.0, m.1 - a.sin() * 650.0));
            let good = |p: (f32, f32)| p.0 > 100.0 && p.1 > 100.0 && p.0 < WORLD_W - 100.0 && p.1 < WORLD_H - 100.0 && self.footing(p.0, p.1) && self.terrain.depth_at(p.0, p.1) <= 0.0 && !self.indoors(p.0, p.1);
            if !good(m) || !good(p) || !good(q) {
                continue;
            }
            let g = Ground::survey(self, p, q, 350.0);
            let len = |w: &Vec<(f32, f32)>| w.windows(2).map(|q| dist(q[0].0, q[0].1, q[1].0, q[1].1)).sum::<f32>();
            if g.way(self, p, q, |_, _| 0.0).map_or(false, |w| len(&w) < 1800.0) {
                out.push((m, p, q));
            }
        }
        out
    }

    /// What he can tell of it by looking.
    fn makes_out(&self, id: u32, had: Option<Known>) -> Option<Known> {
        let c = self.get(id)?;
        if self.spy_sees(c.x, c.y, c.radius() * c.draw_scale()) {
            let k = self.hunt.as_ref()?.killers.iter().find(|k| k.id == id)?;
            return Some(Known { x: c.x, y: c.y, gaze: k.wits.gaze, notice: k.sign(self.time), at: self.time });
        }
        // (one he can't see that is noticing him: an arc by him shows from where, but not how far)
        let k = self.hunt.as_ref()?.killers.iter().find(|k| k.id == id)?;
        if let Some(a) = self.arc_of(k) {
            let s = self.spy.as_ref()?;
            return Some(Known { x: s.x + a.cos() * 240.0, y: s.y + a.sin() * 240.0, gaze: a + std::f32::consts::PI, notice: k.sign(self.time), at: self.time });
        }
        had
    }

    /// One moment of a man with his wits about him on his way to `to`.
    fn wary(&self, g: &Ground, to: (f32, f32), known: Option<Known>, m: &mut Wary) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        let night = sleep::night_depth(self.time_of_day());
        let mut o = Orders::default();
        let fresh = known.filter(|k| self.time - k.at < 25.0);
        // (how far one makes out a man creeping, as he has learned to judge it)
        let far = killer::EYES + (killer::EYES_NIGHT - killer::EYES) * night;
        m.plan_t -= STEP;
        if m.plan_t <= 0.0 || m.way.is_empty() {
            m.plan_t = 1.0;
            m.way = match fresh {
                None => g.way(self, (x, y), to, |_, _| 0.0),
                Some(k) => {
                    let old = self.time - k.at;
                    g.way(self, (x, y), to, |px, py| {
                        let d = dist(px, py, k.x, k.y);
                        if d > far * 1.1 {
                            return 0.0;
                        }
                        let near = if d < 130.0 + old * 10.0 { 14.0 * (1.4 - d / (130.0 + old * 10.0)) } else { 0.0 };
                        if self.hidden(k.x, k.y, px, py) {
                            return near * 0.5;
                        }
                        let off = turn((py - k.y).atan2(px - k.x), k.gaze).abs();
                        let looks = if off < 0.9 { 1.0 } else if off < 1.7 { 0.45 } else { 0.12 };
                        near + 9.0 * looks * (1.15 - d / (far * 1.1))
                    })
                }
            }.unwrap_or_default();
        }
        while m.way.len() > 1 && dist(m.way[0].0, m.way[0].1, x, y) < 22.0 {
            m.way.remove(0);
        }
        let on = m.way.first().copied().unwrap_or(to);
        o.go = (on.0 - x, on.1 - y);
        o.look = Some(on);
        let mut want = Stance::Standing;
        if let Some(k) = fresh {
            let d = dist(k.x, k.y, x, y);
            let old = self.time - k.at;
            let hid = self.hidden(k.x, k.y, x, y);
            let off = turn((y - k.y).atan2(x - k.x), k.gaze).abs();
            // (he keeps an eye on it)
            if d < 500.0 && (self.time * 0.5).fract() < 0.55 {
                o.look = Some((k.x, k.y));
            }
            if d < far * 1.12 && !(hid && d > 220.0) {
                want = Stance::Crouched;
                let facing = off < 1.0 && old < 2.0 && !hid;
                if k.notice > 0.3 && !hid || (facing && d < far * 0.66) {
                    // looked at: flat on the ground and not a finger stirred, till it looks elsewhere. (Too near for that: away, behind it)
                    want = Stance::Prone;
                    if d > 95.0 || off < 0.5 {
                        o.go = (0.0, 0.0);
                    }
                    m.still += STEP;
                } else {
                    m.still = 0.0;
                }
            }
        }
        if s.up_t <= 0.0 && s.stance != want {
            match want {
                Stance::Prone => o.prone = true,
                Stance::Crouched => o.crouch = true,
                Stance::Standing => (o.crouch, o.prone) = (s.stance == Stance::Crouched, s.stance == Stance::Prone),
            }
        }
        o
    }

    fn crosses(base: &World, place: ((f32, f32), (f32, f32), (f32, f32)), how: Way, n: u64) -> Crossing {
        let (mid, a, b) = place;
        let mut w = base.clone();
        w.set_down(a.0, a.1);
        let id = w.one_hunter(0.0, 100.0);
        let mut rng = Rng::new(n * 101 + 17);
        let at = (0..60).map(|_| (mid.0 + rng.range(-170.0, 170.0), mid.1 + rng.range(-170.0, 170.0))).find(|p| w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) < 0.2 && !w.indoors(p.0, p.1)).unwrap_or(mid);
        w.put_killer(id, at);
        let i = w.index[&id];
        w.creatures[i].heading = rng.range(0.0, 6.2);
        w.hunter(id).wits.gaze = w.creatures[i].heading;
        let now = w.time;
        let mut h = w.hunt.take().unwrap();
        h.reroll(n);
        w.learn(&mut h, 0, Clue { what: Sign::Noise, x: mid.0, y: mid.1, err: 260.0, at: now - 45.0, head: None });
        w.hunt = Some(h);
        {
            let k = w.hunter(id);
            (k.hunger, k.cam_t) = (100.0, f32::MAX);
        }
        let g = Ground::survey(&w, a, b, 420.0);
        let straight = g.way(&w, a, b, |_, _| 0.0).unwrap_or_default();
        let mut m = Wary::default();
        let mut known = None;
        let mut late = VecDeque::new();
        let mut out = Crossing { close: 1e9, ..Default::default() };
        let mut k = 0;
        let t0 = w.time;
        while w.time - t0 < 300.0 {
            let s = w.spy.as_ref().unwrap();
            let (x, y) = (s.x, s.y);
            if dist(x, y, b.0, b.1) < 45.0 {
                out.through = true;
                break;
            }
            let o = if how == Way::Wits {
                known = w.makes_out(id, known);
                // (and he takes a moment to act on what he sees)
                late.push_back(known);
                let known = if late.len() > REACTS { late.pop_front().unwrap() } else { None };
                w.wary(&g, b, known, &mut m)
            } else {
                while k + 1 < straight.len() && dist(straight[k].0, straight[k].1, x, y) < 22.0 {
                    k += 1;
                }
                let p = straight.get(k).copied().unwrap_or(b);
                Orders { go: (p.0 - x, p.1 - y), look: Some(p), crouch: how == Way::Creeping && s.stance == Stance::Standing && s.up_t <= 0.0, ..Default::default() }
            };
            w.weather = Weather::Mild;
            w.tick(o);
            w.spare_him();
            let c = *w.get(id).unwrap();
            let q = w.hunter(id);
            let (sees, notice) = (q.sees, q.notice);
            out.nearly |= notice > 0.35;
            let s = w.spy.as_ref().unwrap();
            out.close = out.close.min(dist(c.x, c.y, s.x, s.y));
            if sees {
                out.seen = true;
                break;
            }
        }
        out.secs = w.time - t0;
        out
    }

    pub(super) fn trailed(seed: u32) {
        let tries: usize = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
        let mut base = World::alone(seed);
        base.at_the_hour(10.0);
        let mut rng = Rng::new(seed as u64 * 13 + 5);
        let (mut n, mut found, mut near, mut kept, mut soft, mut steps, mut long) = (0, 0, 0.0, 0.0, 0, 0, 0.0);
        let on = |v: &str| std::env::var(v).as_deref() == Ok("on");
        // (ISLA_COLD=on: after 20 s on the trail he and his prints are gone, and what it does about it is watched for so long)
        let (needs, cold, mut idle, mut rests) = (on("ISLA_NEEDS"), on("ISLA_COLD"), 0.0, Vec::new());
        while n < tries {
            let mut p = || (rng.range(1500.0, WORLD_W - 1500.0), rng.range(1500.0, WORLD_H - 1500.0));
            let (a, b) = (p(), p());
            if !(15000.0..19000.0).contains(&dist(a.0, a.1, b.0, b.1)) || !base.terrain.is_land(a.0, a.1) || base.indoors(a.0, a.1) || base.takes_prints(a.0, a.1) <= 0.0 {
                continue;
            }
            let mut w = base.clone();
            let Some(way) = w.long_way(a, b) else { continue };
            n += 1;
            w.set_down(a.0, a.1);
            let id = w.one_hunter(0.0, 3500.0);
            w.hunter(id).pause = 1e6;
            let (mut k, mut t, mut out, mut trail, mut close, mut first) = (0, 0.0, 0.0, 0.0, 1e9f32, None);
            let mut rest = None;
            while t < if cold { 660.0 } else { 340.0 } {
                let s = w.spy.as_ref().unwrap();
                let (x, y) = (s.x, s.y);
                while k + 1 < way.len() && dist(way[k].0, way[k].1, x, y) < 70.0 {
                    k += 1;
                }
                // (round what stands in his way, as anyone would)
                let Some(me) = w.get(s.id) else { break };
                let me = Creature { tx: way[k].0, ty: way[k].1, ..*me };
                let q = w.way_round(&me).unwrap_or(way[k]);
                w.weather = Weather::Mild;
                w.tick(Orders { go: (q.0 - x, q.1 - y), look: Some(q), ..Default::default() });
                w.spare_him();
                t += STEP;
                if first.is_none() {
                    first = w.hunt.as_ref().unwrap().prints.first().copied();
                }
                if t >= 40.0 && out == 0.0 {
                    // (it comes upon the first of them)
                    let p = first.map_or(a, |p| (p.x, p.y));
                    w.put_killer(id, (p.0 + 25.0, p.1 + 25.0));
                    let k = w.hunter(id);
                    (k.pause, k.hunger, k.cam_t, k.lead) = (0.0, 100.0, f32::MAX, None);
                    // (ISLA_NEEDS=on: it is peckish and short of sleep, as they mostly are)
                    if needs {
                        (k.hunger, k.owed) = (50.0, 1.2 * DAY_SECONDS / 24.0);
                    }
                }
                if t >= 40.0 {
                    out += STEP;
                    if matches!(w.hunter(id).plan, Plan::Feed | Plan::Prey(_) | Plan::Sleep) {
                        idle += STEP;
                        rest = rest.or(Some(out));
                    }
                    if cold && out >= 20.0 {
                        if out < 20.0 + STEP {
                            w.set_down(b.0, b.1);
                        }
                        w.hunt.as_mut().unwrap().prints.clear();
                        continue;
                    }
                    let c = *w.get(id).unwrap();
                    let s = w.spy.as_ref().unwrap();
                    close = close.min(dist(c.x, c.y, s.x, s.y));
                    let k = w.hunter(id);
                    trail += if matches!(k.plan, Plan::Trail(..)) { STEP } else { 0.0 };
                    if k.sees {
                        found += 1;
                        break;
                    }
                }
            }
            for q in way.iter().take(k + 1) {
                steps += 1;
                soft += matches!(w.terrain.biome_at(q.0, q.1), Biome::Coast | Biome::River) as i32;
            }
            rests.push(rest.map_or(-1, |r: f32| r as i32));
            near += close;
            kept += trail;
            long += out;
        }
        println!("eating, hunting or asleep for {:.0} s of a try, first after {rests:?} s (-1: never)", idle / n as f32);
        println!("TRAIL {seed} {} {n} {found} {:.0} {:.0} {:.0} {soft} {steps}", if base.many_prints { "many" } else { "few" }, near / n as f32, kept, long);
    }

    /// What a hunter thinks who has word that he was hereabouts some minutes ago.
    fn somewhere_in(&mut self, x: f32, y: f32, err: f32, n: u64, what: Sign, ago: f32) {
        let at = self.time - ago;
        let mut h = self.hunt.take().unwrap();
        h.reroll(n);
        self.learn(&mut h, 0, Clue { what, x, y, err, at, head: None });
        self.hunt = Some(h);
        let k = &mut self.hunt.as_mut().unwrap().killers[0];
        (k.arms.grenades, k.hunger, k.owed) = (0, 100.0, 0.0);
    }

    fn keeps_well(&mut self, id: u32) {
        let i = self.index[&self.spy.as_ref().unwrap().id];
        self.creatures[i].health = 100.0;
        self.me().health = 100.0;
        let k = self.hunter(id);
        (k.hunger, k.owed) = (100.0, 0.0);
    }

    pub(super) fn nights(seed: u32) {
        let tries: u64 = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
        let furious = std::env::var("ISLA_FURIOUS").is_ok();
        let mut base = World::alone(seed);
        base.killers_wanted = 2;
        let nav = base.nav.clone().unwrap();
        let homes: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
            let p = &nav.ruins.buildings[b];
            let street = p.openings.iter().filter(|o| o.b.is_none());
            base.town_at(p.x, p.y).is_some() && p.rooms.len() >= 2 && (1..=3).contains(&street.clone().count()) && street.clone().all(|o| !o.breach && o.width < 40.0) && nav.fits[b].iter().any(|f| *f >= SQUEEZES)
        }).collect();
        let only = std::env::var("ISLA_HOW").unwrap_or_default();
        for how in ["shut", "reinforced", "open", "fire"].into_iter().filter(|h| only.is_empty() || only == *h) {
            let (mut n, mut found) = (0, 0);
            let mut by: Vec<(String, u32)> = Vec::new();
            for t in 0..tries {
                let mut r = Rng::new(t * 91 + 5);
                let b = homes[r.below(homes.len())];
                let p = &nav.ruins.buildings[b];
                let bed = p.to_world(p.rooms[0].mid().0, p.rooms[0].mid().1);
                let town = &nav.ruins.settlements[base.town_at(p.x, p.y).unwrap()];
                let from = (0..200).map(|_| { let (a, d) = (r.range(0.0, 6.283), r.range(300.0, 500.0)); (p.x + a.cos() * d, p.y + a.sin() * d) }).find(|q| base.terrain.is_land(q.0, q.1) && base.terrain.depth_at(q.0, q.1) < 0.05 && nav.room_at(q.0, q.1).is_none());
                let Some(from) = from else { continue };
                let mut w = base.clone();
                w.set_down(bed.0, bed.1);
                let id = w.one_hunter(0.0, 0.0);
                w.put_killer(id, from);
                let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                w.set_doors(&doors, how == "open", false);
                if how == "reinforced" {
                    w.me().kit.doors = doors.iter().map(|d| doors::Door { b, k: d.1, hits: 0, strong: true, barricade: false }).collect();
                }
                if how == "fire" {
                    w.me().kit.fires.push(kit::Fire::lit(bed.0 + 25.0, bed.1));
                }
                w.somewhere_in(town.x, town.y, town.hw.max(town.hh) * 0.6, t * 17 + 3, Sign::Deino, 200.0);
                (w.me().kit.owed, w.me().kit.asleep) = (6.8, true);
                let t0 = w.time;
                if furious {
                    // (it has been after him for 25 minutes without a sight of him: see killer_mood.rs)
                    let h = w.hunt.as_mut().unwrap();
                    h.first = Some(t0 - 1500.0);
                    h.killers[0].wits.whim_t = t0 + r.range(0.0, 45.0);
                }
                n += 1;
                while w.time - t0 < 120.0 {
                    w.keeps_well(id);
                    w.tick(Orders::default());
                    let c = *w.get(id).unwrap();
                    let k = &w.hunt.as_ref().unwrap().killers[0];
                    if k.arms.door_cd > 1.0 || k.sees || nav.room_at(c.x, c.y).map(|r| r.0) == Some(b) {
                        found += 1;
                        let what = k.lead.map_or("nothing".to_string(), |l| l.what.words().to_string());
                        match by.iter_mut().find(|q| q.0 == what) { Some(q) => q.1 += 1, None => by.push((what, 1)) }
                        break;
                    }
                }
            }
            println!("NIGHT {seed} {}doors {how}: found {found} of {n}, led by {by:?}", if furious { "(furious) " } else { "" });
        }
    }

    /// Doors that are shut fast: what it takes for a hunter to try one, and to break it down. He is far away all the while.
    pub(super) fn fast_doors(seed: u32) {
        let tries: usize = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
        let mut base = World::alone(seed);
        base.killers_wanted = 2;
        let nav = base.nav.clone().unwrap();
        let homes: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
            let p = &nav.ruins.buildings[b];
            let street = p.openings.iter().filter(|o| o.b.is_none());
            base.town_at(p.x, p.y).is_some() && p.rooms.len() >= 2 && (1..=3).contains(&street.clone().count()) && street.clone().all(|o| !o.breach && o.width < 40.0) && nav.fits[b].iter().any(|f| *f >= SQUEEZES)
        }).collect();
        // (each clue: what, how far from the middle of the house, how long ago)
        let sets: [(&str, &[(Sign, f32, f32)]); 7] = [
            ("nothing but a rumour of him in the settlement", &[]),
            ("a noise there", &[(Sign::Noise, 0.0, 2.0)]),
            ("his trail to its door", &[(Sign::Print, 300.0, 40.0), (Sign::Print, 0.0, 5.0)]),
            ("his trail to its door, and a body near by", &[(Sign::Body, 350.0, 90.0), (Sign::Print, 0.0, 5.0)]),
            ("his trail to its door, a shot and a body", &[(Sign::Shot, 300.0, 90.0), (Sign::Body, 350.0, 80.0), (Sign::Print, 0.0, 5.0)]),
            ("his trail to its door, and smoke from it", &[(Sign::Print, 0.0, 20.0), (Sign::Smoke, 0.0, 2.0)]),
            ("a shot and five bodies about it", &[(Sign::Body, 350.0, 90.0), (Sign::Body, 400.0, 80.0), (Sign::Body, 450.0, 70.0), (Sign::Body, 300.0, 60.0), (Sign::Body, 500.0, 50.0), (Sign::Shot, 150.0, 40.0)]),
        ];
        for (what, clues) in sets.into_iter().filter(|_| std::env::var("ISLA_HUNCH").is_err()) {
            let (mut n, mut tried, mut left, mut began, mut broke, mut sums) = (0, 0, 0, 0, 0, 0.0);
            for t in 0..tries {
                let mut r = Rng::new(t as u64 * 91 + 5);
                let b = homes[r.below(homes.len())];
                let p = &nav.ruins.buildings[b];
                let town = &nav.ruins.settlements[base.town_at(p.x, p.y).unwrap()];
                let from = (0..200).map(|_| { let (a, d) = (r.range(0.0, 6.283), r.range(300.0, 500.0)); (p.x + a.cos() * d, p.y + a.sin() * d) }).find(|q| base.terrain.is_land(q.0, q.1) && base.terrain.depth_at(q.0, q.1) < 0.05 && nav.room_at(q.0, q.1).is_none());
                let far = homes.iter().map(|&q| &nav.ruins.buildings[q]).find(|q| dist(q.x, q.y, p.x, p.y) > 2500.0);
                let (Some(from), Some(far)) = (from, far) else { continue };
                let mut w = base.clone();
                let bed = far.to_world(far.rooms[0].mid().0, far.rooms[0].mid().1);
                w.set_down(bed.0, bed.1);
                let id = w.one_hunter(0.0, 0.0);
                w.put_killer(id, from);
                let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                w.set_doors(&doors, false, false);
                w.me().kit.doors = doors.iter().map(|d| doors::Door { b, k: d.1, hits: 0, strong: true, barricade: false }).collect();
                w.somewhere_in(town.x, town.y, town.hw.max(town.hh) * 0.6, t as u64 * 17 + 3, Sign::Deino, 200.0);
                (w.me().kit.owed, w.me().kit.asleep) = (6.8, true);
                let (t0, mut h) = (w.time, w.hunt.take().unwrap());
                let a = r.range(0.0, 6.283);
                for &(what, off, ago) in clues {
                    w.learn(&mut h, 0, Clue { what, x: p.x + a.cos() * off, y: p.y + a.sin() * off, err: 40.0, at: t0 - ago, head: None });
                }
                sums += h.clues_about(id, (p.x, p.y), p.w.max(p.h) * 0.5, t0);
                let from = h.diary.count();
                w.hunt = Some(h);
                while w.time - t0 < 180.0 {
                    w.keeps_well(id);
                    w.tick(Orders::default());
                }
                n += 1;
                let mine = |e: &&file::Entry| e.what == "door" && dist(e.at.0, e.at.1, p.x, p.y) < p.w.max(p.h);
                let said: Vec<&str> = w.hunt.as_ref().unwrap().diary.since(from).iter().filter(mine).map(|e| e.say.as_str()).collect();
                left += said.iter().any(|s| s.contains("left")) as u32;
                began += said.iter().any(|s| s.contains("begins")) as u32;
                broke += said.iter().any(|s| s.contains("breaks it")) as u32;
                tried += !said.is_empty() as u32;
            }
            println!("DOORS {seed} {what}: clues {:.2}, of {n} houses tried the door of {tried}, left it at that {left}, began to break in {began}, broke in {broke}", sums / n.max(1) as f32);
        }
        let show = std::env::var("ISLA_SHOW").is_ok();
        // on a hunch: hunters that have looked for him in vain, for half an hour each
        let (mut hours, mut whims, mut tried, mut left, mut broke) = (0.0, 0, 0, 0, 0);
        for t in 0..(tries / 6).max(2) {
            let mut w = base.clone();
            let mut r = Rng::new(t as u64 * 31 + 9);
            let town = &nav.ruins.settlements[r.below(nav.ruins.settlements.len())];
            let far = homes.iter().map(|&q| &nav.ruins.buildings[q]).max_by(|p, q| dist(p.x, p.y, town.x, town.y).total_cmp(&dist(q.x, q.y, town.x, town.y))).unwrap();
            let bed = far.to_world(far.rooms[0].mid().0, far.rooms[0].mid().1);
            w.set_down(bed.0, bed.1);
            let id = w.one_hunter(0.0, 0.0);
            w.put_killer(id, (town.x, town.y));
            (w.me().kit.owed, w.me().kit.asleep) = (6.8, true);
            w.hunt.as_mut().unwrap().first = Some(w.time - 1500.0);
            let (t0, mut at) = (w.time, w.hunt.as_ref().unwrap().diary.count());
            while w.time - t0 < 1800.0 {
                w.keeps_well(id);
                (w.me().kit.owed, w.me().kit.asleep) = (6.8, true);
                w.tick(Orders::default());
                let h = w.hunt.as_ref().unwrap();
                for e in h.diary.since(at) {
                    whims += (e.what == "whim" && e.say.contains("house")) as u32;
                    left += (e.what == "door" && e.say.contains("left")) as u32;
                    broke += (e.what == "door" && e.say.contains("breaks it")) as u32;
                    tried += (e.what == "door" && !e.say.contains("breaks it")) as u32;
                }
                if show {
                    for e in h.diary.since(at) {
                        println!("  {:.0} {} {} at {:.0},{:.0}", e.t - t0, e.what, e.say, e.at.0, e.at.1);
                    }
                }
                at = h.diary.count();
            }
            hours += (w.time - t0) / 3600.0;
        }
        println!("DOORS {seed} on a hunch, furious, {hours:.1} hours: houses picked {whims}, doors tried {tried}, shut fast and left {left}, shut fast and broken {broke}");
    }

    /// He keeps still for a minute and a half in many places near a hungry animal: how often does one come for him?
    pub(super) fn lies(seed: u32) {
        let tries: usize = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let mut base = World::new(seed);
        base.land_spy();
        base.killers_wanted = 0;
        base.at_the_hour(9.0);
        for _ in 0..(60.0 / STEP) as usize {
            base.weather = Weather::Mild;
            base.tick(Orders::default());
            base.spare_him();
        }
        let mut rng = Rng::new(seed as u64 * 13 + 5);
        let (mut n, mut found) = (0, [0; 3]);
        while n < tries {
            // (a grown hunter that is awake, and a spot it could walk to in half a minute)
            let j = rng.below(base.creatures.len());
            let c = base.creatures[j];
            if !c.alive || !c.is_carn() || c.sp == DSUC || c.growth() < 0.8 || c.state == State::Sleeping || c.sp == DEINO && rng.chance(0.5) {
                continue;
            }
            let (a, d) = (rng.range(0.0, 6.28), rng.range(250.0, 520.0));
            let (x, y) = (c.x + a.cos() * d, c.y + a.sin() * d);
            if !base.terrain.is_land(x, y) || base.terrain.depth_at(x, y) > 0.0 || base.indoors(x, y) || !base.footing(x, y) {
                continue;
            }
            n += 1;
            for (k, stance) in [Stance::Standing, Stance::Crouched, Stance::Prone].into_iter().enumerate() {
                let mut w = base.clone();
                w.set_down(x, y);
                w.creatures[j].hunger = w.creatures[j].hunger.min(45.0);
                w.creatures[j].target_id = None;
                w.me().stance = stance;
                let id = w.me().id;
                let t0 = w.time;
                let mut hit = false;
                while w.time - t0 < 90.0 && !hit {
                    w.weather = Weather::Mild;
                    w.tick(Orders::default());
                    hit = w.spy.as_ref().unwrap().health < 99.0;
                    w.spare_him();
                    let mut near = Vec::new();
                    w.creature_grid.query(x, y, 700.0, &mut near);
                    hit |= near.iter().map(|&q| &w.creatures[q as usize]).any(|q| {
                        q.id != id && q.alive && q.is_carn() && q.sp != DSUC && q.target_id == Some(id) && matches!(q.state, State::Hunting | State::Stalking | State::Sneaking)
                    });
                }
                found[k] += hit as u32;
            }
        }
        println!("STILL seed {seed}: of {n} places one came for him in {} standing, {} crouched, {} lying down", found[0], found[1], found[2]);
    }

    /// Fights at close quarters, to see whether a hunter looks after its own skin: it has just come upon him `ISLA_NEAR` units off in a
    /// settlement, he is unhurt, knows how to shoot and has both guns loaded. With ISLA_FROM=<health> it begins hurt.
    pub(super) fn duels(seed: u32) {
        let set = |name: &str, or: f32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
        let (tries, near, from) = (set("ISLA_TRIES", 40.0) as u64, set("ISLA_NEAR", 90.0), set("ISLA_FROM", VIGOUR));
        let mut base = World::alone(seed);
        base.killers_wanted = 2;
        let nav = base.nav.clone().unwrap();
        let (mut greens, mut green_hits) = (0, 0);
        let (mut n, mut dead, mut slain, mut back, mut open_s, mut harm, mut lost, mut offs, mut pulses, mut bites, mut trades) = (0, 0, 0, 0, 0.0f32, 0.0f32, 0.0f32, 0, 0, 0, 0);
        for t in 0..tries {
            let mut r = Rng::new(t * 131 + 7);
            let mut w = base.clone();
            // (by a house, out of doors, both on dry land and in each other's sight)
            let spot = (0..4000).find_map(|_| {
                let b = &nav.ruins.buildings[r.below(nav.ruins.buildings.len())];
                let (a, d) = (r.range(0.0, 6.28), r.range(60.0, 260.0));
                let p = (b.x + a.cos() * d, b.y + a.sin() * d);
                let a = r.range(0.0, 6.28);
                let q = (p.0 + a.cos() * near, p.1 + a.sin() * near);
                let fine = |q: (f32, f32)| base.terrain.is_land(q.0, q.1) && base.terrain.depth_at(q.0, q.1) <= 0.0 && nav.room_at(q.0, q.1).is_none() && !base.wall_between(q.0 - 14.0, q.1, q.0 + 14.0, q.1) && !base.wall_between(q.0, q.1 - 14.0, q.0, q.1 + 14.0);
                (fine(p) && fine(q) && base.view_share(p.0, p.1, q.0, q.1) >= 1.0 && base.line_of_sight(p.0, p.1, q.0, q.1)).then_some((p, q, a))
            });
            let Some((p, q, a)) = spot else { continue };
            w.set_down(p.0, p.1);
            let id = w.one_hunter(0.0, 0.0);
            w.put_killer(id, q);
            w.hunt.as_mut().unwrap().reroll(t * 7 + 1);
            w.rng = Rng::new(t * 977 + 3);
            let i = w.index[&id];
            w.creatures[i].health = from;
            let now = w.time;
            let k = w.hunter(id);
            k.arms.last = from;
            k.seen = Some(Glimpse { x: p.0, y: p.1, vx: 0.0, vy: 0.0, aim: a, at: now, open: false, weak: false });
            (k.notice, k.plan) = (1.0, Plan::Fight);
            w.me().aim = a;
            super::pilot(match std::env::var("ISLA_PLAYER").as_deref() { Ok("ordinary") => super::Style::Ordinary, Ok("careful") => super::Style::Careful, _ => super::Style::Fighter }, t as u32, f32::MAX);
            let (t0, mut apart, mut was, mut broke) = (w.time, 0.0, Plan::Fight, None::<f32>);
            // (over when one of them is dead, or they have been out of each other's sight for 20 seconds)
            while w.time - t0 < 90.0 && apart < 20.0 && w.spy.as_ref().unwrap().end.is_none() && w.get(id).map_or(false, |c| c.alive) {
                let mut o = Orders::default();
                super::minds_killers(&mut w, &mut o);
                w.tick(o);
                let now = w.time;
                let Some((plan, sees)) = w.hunt.as_ref().unwrap().killers.iter().find(|k| k.id == id).map(|k| (k.plan, k.sees)) else { break };
                if plan == Plan::Break {
                    if was != Plan::Break {
                        broke = Some(now);
                        offs += 1;
                    }
                    open_s += if sees { STEP } else { 0.0 };
                } else if plan == Plan::Fight && was == Plan::Break {
                    back += broke.map_or(false, |b| now - b < 6.0) as u32;
                }
                if std::env::var("ISLA_SHOW").is_ok() && ((now - t0) / STEP) as u32 % 6 == 0 {
                    let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().unwrap());
                    let goal = w.hunt.as_ref().unwrap().killers[0].goal;
                    let clear = |x: f32, y: f32| w.view_share(s.x, s.y, x, y) > 0.0 && w.line_of_sight(s.x, s.y, x, y) && !w.view_blocked(s.x, s.y, x, y, c.radius());
                    println!("  {:.1} {plan:?} sees {sees} health {:.0}, {:.0} off, going {:.0} dazed {} pause {:.1} aside {:?} pace {:.0}, in his view {}, goal {:.0} on and in his view {}, he fired {} with {:?}", now - t0, c.health, dist(c.x, c.y, s.x, s.y), c.speed_now, w.is_dazed(id), w.hunt.as_ref().unwrap().killers[0].pause, w.hunt.as_ref().unwrap().killers[0].aside, w.hunt.as_ref().unwrap().killers[0].pace, clear(c.x, c.y), dist(c.x, c.y, goal.0, goal.1), clear(goal.0, goal.1), s.shots, s.tool);
                }
                was = plan;
                apart = if sees { 0.0 } else { apart + STEP };
            }
            n += 1;
            let left = w.get(id).filter(|c| c.alive).map_or(0.0, |c| c.health);
            dead += (left <= 0.0) as u32;
            slain += w.spy.as_ref().unwrap().end.is_some() as u32;
            lost += from - left;
            let y = &w.hunt.as_ref().unwrap().tally;
            harm += y.harm;
            (greens, green_hits) = (greens + y.greens, green_hits + y.green_hits);
            (pulses, bites) = (pulses + y.pulses, bites + y.bites);
            trades += (y.harm > 0.0) as u32;
        }
        let m = n.max(1) as f32;
        println!("DUEL seed {seed} near {near:.0} from {from:.0}: {n} fights, hunter killed {dead}, he killed {slain}, it lost {:.0} and he {:.0} a fight (hurt in {trades}), it broke off {:.2} times and turned back within 6 s {:.2} times, {:.1} s a fight running in his sight, {:.1} pulses, {:.1} bites, {:.1} green pulses of which {:.2} hit", lost / m, harm / m, offs as f32 / m, back as f32 / m, open_s / m, pulses as f32 / m, bites as f32 / m, greens as f32 / m, green_hits as f32 / m);
    }

    /// He goes after one that he has shot up and that has got away, as Jon did on 27 Dec 2026: does it stand and let him come, or walk
    /// into him on its way to a meal? Running and creeping, by night, with a body to eat beyond him.
    /// For each: tries, how often he got to within 140 of it, how long it stood at a time, how often it went for the food.
    pub(super) fn goes_after(seed: u32, tries: u64) -> [(u32, u32, f32, u32); 2] {
        let mut out = [(0, 0, 0.0, 0); 2];
        let mut base = World::alone(seed);
        base.killers_wanted = 2;
        base.at_the_hour(23.0);
        for (j, (how, stance)) in [("running", Stance::Standing), ("creeping", Stance::Crouched)].into_iter().enumerate() {
            let (mut n, mut stood, mut longest, mut beside, mut ate) = (0, 0.0f32, 0.0f32, 0, 0);
            for t in 0..tries {
                let mut r = Rng::new(t * 57 + 11);
                let mut w = base.clone();
                let fine = |q: (f32, f32)| base.terrain.is_land(q.0, q.1) && base.terrain.depth_at(q.0, q.1) <= 0.0 && !base.indoors(q.0, q.1) && base.footing(q.0, q.1);
                let spot = (0..4000).find_map(|_| {
                    let (p, a) = ((r.range(2000.0, WORLD_W - 2000.0), r.range(2000.0, WORLD_H - 2000.0)), r.range(0.0, 6.28));
                    let at = |d: f32| (p.0 + a.cos() * d, p.1 + a.sin() * d);
                    (0..=14).all(|i| fine(at(i as f32 * 100.0 - 700.0))).then_some((p, at(650.0), at(-600.0)))
                });
                let Some((p, q, food)) = spot else { continue };
                w.set_down(p.0, p.1);
                let id = w.one_hunter(0.0, 0.0);
                w.put_killer(id, q);
                w.hunt.as_mut().unwrap().reroll(t * 3 + 1);
                w.carcasses.push(Carcass { x: food.0, y: food.1, meat: 300.0, max: 300.0, sp: PARA, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
                let i = w.index[&id];
                w.creatures[i].health = 95.0;
                let now = w.time;
                let k = w.hunter(id);
                (k.arms.last, k.plan, k.goal, k.pace, k.lull, k.arms.grim, k.arms.truce) = (95.0, Plan::Break, q, 94.0, now + 90.0, 9.0, 5.0);
                k.seen = Some(Glimpse { x: p.0, y: p.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                w.me().stance = stance;
                let (mut still, mut most, mut near, mut fed) = (0.0f32, 0.0f32, f32::MAX, false);
                for _ in 0..(40.0 / STEP) as usize {
                    let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().unwrap());
                    let d = dist(c.x, c.y, s.x, s.y);
                    let go = (c.x - s.x, c.y - s.y);
                    w.tick(Orders { tool: Some(Tool::Revolver), look: Some((c.x, c.y)), go, sprint: stance == Stance::Standing, ..Default::default() });
                    w.spare_him();
                    w.weather = Weather::Mild;
                    let plan = w.hunt.as_ref().unwrap().killers[0].plan;
                    fed |= plan == Plan::Feed;
                    near = near.min(d);
                    still = if c.speed_now < 5.0 && d < 500.0 { still + STEP } else { 0.0 };
                    most = most.max(still);
                    if std::env::var("ISLA_SHOW").is_ok() && ((w.time - now) / STEP) as u32 % 20 == 0 {
                        let k = &w.hunt.as_ref().unwrap().killers[0];
                        println!("  {t} {:.0} s: {plan:?} {d:.0} off, going {:.0} for {:.0} on, sees {}, knows {}, he goes {:.0}", w.time - now, c.speed_now, dist(c.x, c.y, k.goal.0, k.goal.1), k.sees, k.lead.map_or(String::new(), |l| format!("{} {:.0} s ago", l.what.words(), w.time - l.at)), w.get(w.spy.as_ref().unwrap().id).map_or(0.0, |q| q.speed_now));
                    }
                }
                n += 1;
                stood += most;
                longest = longest.max(most);
                beside += (near < 140.0) as u32;
                ate += fed as u32;
            }
            out[j] = (n, beside, stood / n.max(1) as f32, ate);
            println!("AFTER seed {seed} {how}: of {n}, it let him come to within 140 in {beside}; it stood still with him within 500 for {:.1} s at a time (longest {longest:.1}); it went for the food in {ate}", stood / n.max(1) as f32);
        }
        out
    }

    pub(super) fn piers(seed: u32) {
        let tries: u64 = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        let mut base = World::alone(seed);
        base.killers_wanted = 2;
        let nav = base.nav.clone().unwrap();
        let (Some(p), Some((berth, _, _))) = (nav.ruins.piers.first(), base.berth()) else { return };
        let port = nav.ruins.settlements.iter().find(|s| s.site == crate::ruins::Site::Port).unwrap();
        let root = p.to_world(0.0, 0.0);
        let away = (if port.x > WORLD_W * 0.5 { 2500.0 } else { WORLD_W - 2500.0 }, WORLD_H * 0.5);
        for (how, at) in [("nobody there", away), ("he lies halfway", p.to_world(0.0, p.len * 0.5)), ("he lies at the end", berth), ("heard at the end", berth)] {
            let (mut on, mut found, mut far, mut ends) = (0, 0, 0.0f32, 0);
            for t in 0..tries {
                let mut r = Rng::new(t * 91 + 5);
                let mut w = base.clone();
                w.set_down(at.0, at.1);
                w.me().stance = Stance::Prone;
                let id = w.one_hunter(0.0, 0.0);
                let from = (0..400).map(|_| (port.x + r.range(-port.hw, port.hw), port.y + r.range(-port.hh, port.hh))).find(|q| base.terrain.is_land(q.0, q.1) && nav.room_at(q.0, q.1).is_none() && !nav.on_pier(q.0, q.1));
                w.put_killer(id, from.unwrap_or(root));
                if how.starts_with("heard") {
                    w.somewhere_in(berth.0, berth.1, 40.0, t * 17 + 3, Sign::Noise, 1.0);
                } else {
                    w.somewhere_in(port.x, port.y, port.hw.max(port.hh) * 0.6, t * 17 + 3, Sign::Deino, 200.0);
                }
                let (t0, mut up, mut end) = (w.time, false, false);
                while w.time - t0 < 420.0 {
                    w.keeps_well(id);
                    w.tick(Orders::default());
                    let c = *w.get(id).unwrap();
                    // (on the planks over the water, not where they begin on the shore)
                    if nav.on_pier(c.x, c.y) && dist(c.x, c.y, root.0, root.1) > 60.0 {
                        up = true;
                        far = far.max(dist(c.x, c.y, root.0, root.1));
                        end |= dist(c.x, c.y, berth.0, berth.1) < 130.0;
                    }
                    if at != away && w.hunt.as_ref().unwrap().killers[0].sees {
                        found += 1;
                        break;
                    }
                }
                on += up as u32;
                ends += end as u32;
            }
            println!("PIER {seed} {how}: went up it in {on} of {tries}, to the end in {ends}, furthest {far:.0} of {:.0}, found him {found}", dist(berth.0, berth.1, root.0, root.1));
        }
    }

    pub(super) fn sneaks(seed: u32) {
        let tries: usize = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(16);
        let hour: f32 = std::env::var("ISLA_HOUR").ok().and_then(|v| v.parse().ok()).unwrap_or(13.0);
        let mut base = World::alone(seed);
        base.at_the_hour(hour);
        let mut rng = Rng::new(seed as u64 * 7 + 3);
        let places = base.crossings(tries, &mut rng);
        for how in [Way::Upright, Way::Creeping, Way::Wits] {
            let got: Vec<Crossing> = places.iter().enumerate().map(|(n, p)| World::crosses(&base, *p, how, n as u64)).collect();
            let n = got.len();
            let c = |f: &dyn Fn(&Crossing) -> bool| got.iter().filter(|q| f(q)).count();
            println!("SNEAK {seed} {hour} {how:?} {n} {} {} {} {:.0}", c(&|q| q.through), c(&|q| q.seen), c(&|q| q.nearly), got.iter().filter(|q| q.through).map(|q| q.secs).sum::<f32>() / c(&|q| q.through).max(1) as f32);
            if std::env::var("ISLA_SHOW").is_ok() {
                for (q, p) in got.iter().zip(&places) {
                    println!("   {:?} {q:?}", (p.0 .0 as i32, p.0 .1 as i32));
                }
            }
        }
    }
}

/// What he keeps in mind on the way.
#[derive(Default)]
struct Wary {
    way: Vec<(f32, f32)>,
    plan_t: f32,
    still: f32,
}
