// Checks of The Spy's Tale on a real island (ISLA_SEED), without a window: `--spy-test walk|run|guns|rules|kit|smoke|tree`.
// (guns takes a quarter of the species at a time: ISLA_PART=0-3.)
//   walk   he goes on foot from the landing to the shard, scans room after room, radios, and boards the boat; nothing can kill him
//   run    the same with the island as dangerous as it is, played by a simple-minded stand-in (what became of him, and when)
//   guns   what shots do to the animals around, and which way each kind goes
//   kit    bow, machete, smoke, panic, crafting, fires, food, water, sleep, lamp, crank, windows' view, doors, nests, trees, stars, helicopter, scent, saving
//   arrow  whether an arrow landing startles small game and draws hunters (kit runs it too)
//   smoke  windows, smoke in rooms small and large, what it does to him and to animals, and what smells get out
//   tree   what hunters too small to reach him do under his tree: rage, watch, leave or hide, jump him, and run when shot
//   rules  dodging, bleeding, bandages, stances, getting up, ammunition, a missed boat, and death
use super::spy::kit::Craft;
use super::spy::*;
use super::*;
#[path = "killer_test.rs"]
mod killer_test;
#[path = "poach_test.rs"]
mod poach_test;

use std::cmp::Reverse;
use std::collections::BinaryHeap;

const STEP: f32 = 1.0 / 30.0;
/// Steps aside the stand-in has taken on this leg.
static SIDESTEPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl World {
    fn tick(&mut self, o: Orders) {
        self.move_spy(&o, STEP);
        self.step(STEP);
        self.after_spy_step();
        crate::track::stand_in(self, STEP, o.go != (0.0, 0.0));
        killer_test::listens(self);
        self.spy.as_mut().unwrap().cues.clear();
    }

    /// A way on foot from a to b, over a grid of `cell`, no more than `room` out of the straight way.
    fn footpath(&self, a: (f32, f32), b: (f32, f32), cell: f32, room: f32) -> Option<Vec<(f32, f32)>> {
        let (x0, y0) = ((a.0.min(b.0) - room).max(10.0), (a.1.min(b.1) - room).max(10.0));
        let (x1, y1) = ((a.0.max(b.0) + room).min(WORLD_W - 10.0), (a.1.max(b.1) + room).min(WORLD_H - 10.0));
        let (w, h) = (((x1 - x0) / cell) as i32 + 1, ((y1 - y0) / cell) as i32 + 1);
        let at = |i: i32, j: i32| (x0 + i as f32 * cell, y0 + j as f32 * cell);
        let sq = |p: (f32, f32)| ((((p.0 - x0) / cell).round() as i32).clamp(0, w - 1), (((p.1 - y0) / cell).round() as i32).clamp(0, h - 1));
        let (s, g) = (sq(a), sq(b));
        let mut cost = vec![f32::MAX; (w * h) as usize];
        let mut from = vec![-1i32; (w * h) as usize];
        let mut open = BinaryHeap::new();
        let k = |p: (i32, i32)| (p.1 * w + p.0) as usize;
        cost[k(s)] = 0.0;
        open.push((Reverse(0i64), s));
        while let Some((_, p)) = open.pop() {
            if p == g {
                let mut way = vec![b];
                let mut q = k(g) as i32;
                while from[q as usize] >= 0 {
                    way.push(at(q % w, q / w));
                    q = from[q as usize];
                }
                way.reverse();
                return Some(way);
            }
            let (px, py) = at(p.0, p.1);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (p.0 + dx, p.1 + dy);
                if n.0 < 0 || n.1 < 0 || n.0 >= w || n.1 >= h {
                    continue;
                }
                let (x, y) = at(n.0, n.1);
                if !self.footing(x, y) || !self.footing((px + x) * 0.5, (py + y) * 0.5) || self.wall_between(px, py, x, y) || self.rock_grid.any(x, y, 80.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 8.0) {
                    continue;
                }
                // (his shoulders keep off the walls)
                if cell < 20.0 && [(6.5, 0.0), (-6.5, 0.0), (0.0, 6.5), (0.0, -6.5)].iter().any(|q| self.wall_between(x, y, x + q.0, y + q.1)) {
                    continue;
                }
                let c = cost[k(p)] + (dx as f32).hypot(dy as f32) * (1.0 + 2.5 * self.terrain.depth_at(x, y)) * killer_test::prefers(self, x, y);
                if c < cost[k(n)] {
                    cost[k(n)] = c;
                    from[k(n)] = k(p) as i32;
                    let left = ((n.0 - g.0) as f32).hypot((n.1 - g.1) as f32);
                    open.push((Reverse(((c + left) * 100.0) as i64), n));
                }
            }
        }
        None
    }

    fn after_him(&self) -> Option<(f32, f32, f32)> {
        let s = self.spy.as_ref()?;
        self.creatures.iter().filter(|q| q.alive && (q.target_id == Some(s.id) || (q.state == State::Vendetta && q.irate_at == Some(s.id)))).map(|q| (q.x, q.y, dist(q.x, q.y, s.x, s.y) - q.radius())).min_by(|a, b| a.2.total_cmp(&b.2))
    }

    fn near_a_house(&self, p: (f32, f32)) -> bool {
        self.indoors(p.0, p.1) || (0..8).any(|k| { let a = k as f32 * std::f32::consts::FRAC_PI_4; self.wall_between(p.0, p.1, p.0 + a.cos() * 40.0, p.1 + a.sin() * 40.0) })
    }

    /// Walks there. False if he gets stuck or dies.
    fn walk_spy(&mut self, to: (f32, f32), near: f32, brave: bool) -> bool {
        let s = self.spy.as_ref().unwrap();
        let here = (s.x, s.y);
        let far = dist(here.0, here.1, to.0, to.1) > 900.0;
        // across country in long strides, and the last of it, among the walls, in short ones
        let Some(way) = (if far { self.footpath(here, to, 40.0, 2500.0) } else { None }).or_else(|| self.footpath(here, to, 7.0, 500.0)) else {
            println!("  no way from {:.0},{:.0} to {:.0},{:.0}", here.0, here.1, to.0, to.1);
            return false;
        };
        // (from indoors, or up against a wall, the first of it in short strides too)
        if far && dist(here.0, here.1, way[0].0, way[0].1) < 40.0 {
            if let Some(j) = (0..way.len().min(12)).find(|&j| dist(here.0, here.1, way[j].0, way[j].1) > 160.0 && !self.indoors(way[j].0, way[j].1)).filter(|_| self.near_a_house(here)) {
                let on = way[j];
                return self.walk_spy(on, 15.0, brave) && self.walk_spy(to, near, brave);
            }
        }
        let (mut k, mut stuck, mut last) = (0, 0.0, here);
        let mut mark = (here, self.time);
        let show = std::env::var("ISLA_SHOW").is_ok();
        while k < way.len() {
            let s = self.spy.as_ref().unwrap();
            if s.end.is_some() {
                return false;
            }
            let at = (s.x, s.y);
            if dist(at.0, at.1, to.0, to.1) < near {
                return true;
            }
            if far && dist(at.0, at.1, to.0, to.1) < 700.0 {
                return self.walk_spy(to, near, brave);
            }
            let p = way[k];
            if dist(at.0, at.1, p.0, p.1) < if far { 20.0 } else { 9.0 } {
                k += 1;
                continue;
            }
            let mut o = Orders { go: (p.0 - at.0, p.1 - at.1), look: Some(p), ..Default::default() };
            if stuck > 1.0 {
                // (something big in the way: round it)
                let side = if (stuck as i32) % 2 == 1 { 1.5 } else { -1.5 };
                o.go = (o.go.0 - o.go.1 * side, o.go.1 + o.go.0 * side);
            }
            if brave {
                self.spy_reflexes(&mut o);
                if killer_test::overdue(self) {
                    return false;
                }
            }
            self.tick(o);
            // (ISLA_SHOW=1: where he is every minute, and what is after him)
            if show && (self.time / 60.0) as i32 != ((self.time - STEP) / 60.0) as i32 {
                let s = self.spy.as_ref().unwrap();
                let after: Vec<_> = self.creatures.iter().filter(|q| q.target_id == Some(s.id) || q.irate_at == Some(s.id)).map(|q| (q.id, q.def().name, dist(q.x, q.y, s.x, s.y) as i32, q.state, q.committed_to == Some(s.id), q.health as i32)).collect();
                println!("    {:.0} min at {:.0},{:.0} rounds {:?} {after:?}", self.time / 60.0, s.x, s.y, (s.ammo_for(0), s.ammo_for(1)));
            }
            let s = self.spy.as_ref().unwrap();
            if self.time - mark.1 > 12.0 {
                // (to and fro at a corner, with nothing after him: planned afresh in short strides, to a point further on)
                let still = dist(mark.0 .0, mark.0 .1, s.x, s.y) < 60.0 && self.after_him().is_none();
                mark = ((s.x, s.y), self.time);
                if still && far {
                    let on = way[(k + 10).min(way.len() - 1)];
                    return self.walk_spy(on, 15.0, brave) && self.walk_spy(to, near, brave);
                } else if still && SIDESTEPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 {
                    // (caught on a corner: a step aside, and planned afresh)
                    let a = self.rng.range(0.0, std::f32::consts::TAU);
                    self.ticks(0.6, Orders { go: (a.cos(), a.sin()), ..Default::default() });
                    return self.walk_spy(to, near, brave);
                } else if still {
                    println!("  to and fro at {:.0},{:.0} on the way to {:.0},{:.0}", s.x, s.y, to.0, to.1);
                    return false;
                }
            }
            let s = self.spy.as_ref().unwrap();
            if dist(last.0, last.1, s.x, s.y) > 12.0 {
                last = (s.x, s.y);
                stuck = 0.0;
            } else {
                stuck += STEP;
                if stuck > 3.0 && far {
                    // (caught on something the long strides didn't see: round it in short ones, to a point further on)
                    let on = way[(k + 6).min(way.len() - 1)];
                    if self.walk_spy(on, 15.0, brave) {
                        return self.walk_spy(to, near, brave);
                    }
                    return false;
                }
                if stuck > 8.0 {
                    let me = self.creatures[self.index[&s.id]];
                    let rock = self.rocks.iter().map(|r| dist(r.x, r.y, me.x, me.y) - r.r).fold(f32::MAX, f32::min);
                    let ways: Vec<f32> = (0..8).map(|k| { let a = k as f32 * std::f32::consts::FRAC_PI_4; let q = self.walls_stop(&me, me.x + a.cos() * 2.0, me.y + a.sin() * 2.0); dist(q.0, q.1, me.x, me.y) }).collect();
                    let mut near: Vec<_> = self.creatures.iter().filter(|q| q.id != me.id && dist(q.x, q.y, me.x, me.y) < 80.0).map(|q| (q.def().name, dist(q.x, q.y, me.x, me.y) as i32, q.radius() as i32, q.state)).collect();
                    near.truncate(4);
                    println!("  on deck {}, near {near:?}, held {:.1}, bandaging {:.1}", self.terrain.on_deck(me.x, me.y), me.fracture_t, s.bandage_t);
                    println!("  radius {:.1}, land west {:?}, speed {:.1}, nearest rock {rock:.0}, room {:?}, walls let him go {ways:.1?}, next {:?}", me.radius(), (0..14).map(|k| self.terrain.is_land(me.x - k as f32, me.y) as u8).collect::<Vec<_>>(), me.speed_now, self.nav.as_ref().unwrap().room_at(me.x, me.y), way[k]);
                    println!("  stuck at {:.0},{:.0} on the way to {:.0},{:.0}", s.x, s.y, to.0, to.1);
                    return false;
                }
            }
        }
        dist(self.spy.as_ref().unwrap().x, self.spy.as_ref().unwrap().y, to.0, to.1) < near + 8.0
    }

    /// What a beginner does about something with teeth: shoots it while it comes, dodges at the last moment, bandages after.
    fn spy_reflexes(&mut self, o: &mut Orders) {
        if killer_test::minds_killers(self, o) {
            return;
        }
        let threat = self.after_him();
        let s = self.spy.as_ref().unwrap();
        match threat.filter(|t| t.2 < 420.0) {
            Some((x, y, d)) => {
                let coming = !s.strikes.is_empty();
                o.look = Some((x, y));
                let best = if s.ammo_for(0) > 0 && d < 200.0 { Tool::Revolver } else { Tool::Rifle };
                o.tool = Some(best);
                o.fire = d < 380.0;
                o.go = (s.x - x, s.y - y);
                o.dodge = coming;
            }
            None => {
                o.bandage = s.bleeding > 0.0 && s.bandages > 0;
                o.reload = s.gun().map_or(false, |g| s.loaded[g] < GUNS[g].holds / 2 && s.spare[g] > 0);
            }
        }
    }

    /// The stand-in doesn't eat, drink or sleep: over two days it is spared that.
    fn spare_him(&mut self) {
        let k = &mut self.spy.as_mut().unwrap().kit;
        (k.food, k.wet, k.owed) = (1.0, 1.0, 0.0);
    }

    /// Walks to the shard he is after, and picks it up.
    fn fetch_shard(&mut self, safe: bool, t0: f32) -> Result<(), &'static str> {
        self.spare_him();
        SIDESTEPS.store(0, std::sync::atomic::Ordering::Relaxed);
        let had = self.spy.as_ref().unwrap().secured.len();
        let shard = self.spy.as_ref().unwrap().shard;
        let nav = self.nav.clone().unwrap();
        let house = &nav.ruins.buildings[shard.room.0];
        let start = (self.spy.as_ref().unwrap().x, self.spy.as_ref().unwrap().y);
        println!("  {} at {:.0},{:.0}; shard {} is {:.0} away in a {:?} with {} rooms", square(start.0, start.1), start.0, start.1, had + 1, dist(start.0, start.1, shard.x, shard.y), house.kind, house.rooms.len());
        // he tries the building's other rooms first, then the right one
        let mut rooms: Vec<usize> = (0..house.rooms.len()).filter(|&r| r != shard.room.1 && nav.fits[shard.room.0][r] >= 7.0).take(2).collect();
        rooms.push(shard.room.1);
        for r in rooms {
            let q = house.rooms[r];
            let at = house.to_world((q.x0 + q.x1) * 0.5, (q.y0 + q.y1) * 0.5);
            if !self.walk_spy(at, 12.0, !safe) {
                return Err("walk");
            }
            for k in 0..200 {
                let mut o = Orders { tool: Some(Tool::Scanner), fire: k == 20, ..Default::default() };
                if !safe && self.after_him().map_or(false, |t| t.2 < 300.0) {
                    o = Orders::default();
                    self.spy_reflexes(&mut o);
                }
                self.tick(o);
            }
        }
        if !self.spy.as_ref().unwrap().shard.found && !safe {
            // (interrupted: once more)
            for k in 0..100 {
                self.tick(Orders { tool: Some(Tool::Scanner), fire: k == 20, ..Default::default() });
            }
        }
        if !self.spy.as_ref().unwrap().shard.found {
            return Err("scan");
        }
        if !self.walk_spy((shard.x, shard.y), 20.0, !safe) {
            return Err("shard");
        }
        self.tick(Orders { interact: true, ..Default::default() });
        if self.spy.as_ref().unwrap().secured.len() != had + 1 {
            return Err("pick up");
        }
        println!("  shard {} taken after {:.1} min, health {:.0}", had + 1, (self.time - t0) / 60.0, self.spy.as_ref().unwrap().health);
        Ok(())
    }

    fn whole_run(&mut self, safe: bool) -> &'static str {
        let t0 = self.time;
        while !self.spy.as_ref().unwrap().shard.taken {
            if let Err(why) = self.fetch_shard(safe, t0) {
                return why;
            }
        }
        let shard = self.spy.as_ref().unwrap().shard;
        self.spare_him();
        for k in 0..40 {
            self.tick(Orders { tool: Some(Tool::Scanner), fire: k == 20, ..Default::default() });
        }
        if self.spy.as_ref().unwrap().boat.is_none() {
            return "radio";
        }
        let air = self.spy.as_ref().unwrap().boat.unwrap().air;
        let berth = self.pickup_at(self.spy.as_ref().unwrap(), air).unwrap();
        println!("  {} to {} in {:.1} min; {:.0} away", if air { "helicopter" } else { "boat" }, self.pickup_square(self.spy.as_ref().unwrap(), air), (self.spy.as_ref().unwrap().boat.unwrap().comes - self.time) / 60.0, dist(shard.x, shard.y, berth.0, berth.1));
        if !self.walk_spy(berth, 20.0, !safe) {
            return "dock";
        }
        println!("  at the dock after {:.1} min", (self.time - t0) / 60.0);
        for _ in 0..(BOARD_WAIT / STEP) as usize {
            if self.spy.as_ref().unwrap().end.is_some() || self.spy.as_ref().unwrap().boat.map_or(true, |b| b.air != air) {
                break;
            }
            self.spare_him();
            let s = self.spy.as_ref().unwrap();
            let mut o = Orders { interact: true, ..Default::default() };
            if s.boat.is_none() {
                o = Orders { tool: Some(Tool::Scanner), fire: true, ..Default::default() };
            }
            if !safe {
                self.spy_reflexes(&mut o);
                o.go = (berth.0 - self.spy.as_ref().unwrap().x, berth.1 - self.spy.as_ref().unwrap().y);
            }
            self.tick(o);
        }
        "end"
    }

    pub fn spy_test(seed: u32, what: &str) {
        if what.starts_with("hunt") || what == "commando" || what == "battle" {
            return killer_test::main(seed, what);
        }
        let mut w = World::new(seed);
        assert!(w.land_spy(), "no landing");
        match what {
            "walk" | "run" => {
                let safe = what == "walk";
                if safe {
                    // an island without teeth
                    let id = w.spy.as_ref().unwrap().id;
                    w.creatures.retain(|c| c.id == id);
                    w.groups.clear();
                    w.immigration = false;
                    w.rebuild_index();
                }
                println!("{what}, island {seed}");
                let t0 = w.time;
                let left = w.whole_run(safe);
                let s = w.spy.as_ref().unwrap();
                let ok = s.end == Some(End::Extracted);
                println!("{} island {seed}: stopped at '{left}', {:?} ({}) after {:.1} min, health {:.0}, {} shots, {} killed, {} bandages left", if ok { "EXTRACTED" } else { "NOT EXTRACTED" }, s.end, s.fate, (w.time - t0) / 60.0, s.health, s.shots, s.kills, s.bandages);
            }
            "guns" => w.guns_test(std::env::var("ISLA_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(0)),
            "rules" => World::rules_test(seed),
            "standoff" => World::standoff_test(seed),
            "kit" => World::kit_test(seed),
            "poacher" => World::poacher_test(seed),
            "eggs" => World::eggs_test(seed),
            "manhunt" => World::manhunt_test(seed),
            "betrayal" => World::betrayal_test(seed),
            "egg-days" => World::egg_days(seed),
            "fire" => World::torch_test(seed),
            "arrow" => println!("{:?}", World::arrow_lands(seed)),
            "smoke" => World::smoke_test(seed),
            "stir" => World::stir_test(seed),
            "tree" => World::tree_test(seed),
            _ => println!("walk, run, guns, rules, kit, smoke, stir or tree"),
        }
    }

    /// He is up a tree with `n` hunters of a kind under it, that were chasing him.
    fn treed_by(&mut self, sp: usize, n: usize, k: u64) -> Vec<u32> {
        self.rng = Rng::new(k * 977 + 13);
        self.time = (self.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.25;
        let open = |w: &World, t: &Tree| t.r >= kit::CLIMBABLE && (0..8).all(|a| (1..6).all(|d| { let (a, d) = (a as f32 * std::f32::consts::FRAC_PI_4, d as f32 * 90.0); w.terrain.is_land(t.x + a.cos() * d, t.y + a.sin() * d) && !w.indoors(t.x + a.cos() * d, t.y + a.sin() * d) }));
        let trees: Vec<usize> = (0..self.trees.len()).filter(|&i| open(self, &self.trees[i])).collect();
        let i = trees[(k as usize * 7919) % trees.len()];
        let (x, y) = (self.trees[i].x, self.trees[i].y);
        self.set_down(x, y);
        self.me().kit.up = Some(kit::Climb { tree: i, t: 0.5, down: false });
        let me = self.me().id;
        let g = (n > 1).then(|| {
            let id = self.new_group(sp, x, y);
            let g = self.groups.last_mut().unwrap();
            (g.hunt_target, g.count) = (Some(me), n);
            id
        });
        let ids: Vec<u32> = (0..n).map(|j| {
            let a = j as f32 * 0.5;
            let id = self.spawn(sp, x + a.cos() * 130.0, y + a.sin() * 130.0, 1.0, true, g);
            let c = self.creatures.last_mut().unwrap();
            c.age = c.def().growth_s() * 1.5;
            c.health = c.max_health();
            (c.hunger, c.thirst, c.fatigue, c.target_id, c.state) = (55.0, 80.0, 20.0, Some(me), State::Hunting);
            id
        }).collect();
        self.rebuild_index();
        ids
    }

    fn tree_test(seed: u32) {
        use rayon::prelude::*;
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as u32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let base = World::alone(seed);
        let show = std::env::var("ISLA_SHOW").is_ok();
        let tries: u64 = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(16);
        // left alone up there: what they do, and for how long
        for (sp, n) in [(UTAH, 1), (UTAH, 2), (DEINO, 1), (DEINO, 4), (VELO, 4), (BARY, 1), (CARN, 1), (TREX, 1)] {
            let runs: Vec<_> = (0..tries).into_par_iter().map(|k| {
                let mut w = base.clone();
                let ids = w.treed_by(sp, n, k);
                let (mut was, mut t0, mut t, mut log) = (None, 0.0, 0.0, Vec::new());
                let (mut far, mut guards, mut lairs, mut hurt, mut found) = (0.0f32, std::collections::BTreeSet::new(), 0, false, 0);
                while t < 420.0 {
                    w.tick(Orders::default());
                    t += STEP;
                    let s = w.me();
                    hurt |= s.health < 99.0;
                    let now = s.watches.first().map(|q| (q.phase, q.feint));
                    if now.map(|q| q.0) != was.map(|q: (tree::Phase, bool)| q.0) {
                        if let Some(p) = was {
                            log.push((p.0, p.1, t - t0));
                        }
                        (was, t0) = (now, t);
                        if now.is_none() {
                            break;
                        }
                    }
                    let at = (w.me().x, w.me().y);
                    let near = ids.iter().filter_map(|id| w.get(*id)).map(|c| (dist(c.x, c.y, at.0, at.1), c.id)).min_by(|a, b| a.0.total_cmp(&b.0));
                    match now.map(|q| q.0) {
                        Some(tree::Phase::Watch) if t - t0 > 8.0 => {
                            guards.extend(near.map(|q| q.1));
                        }
                        Some(tree::Phase::Leave) => far = far.max(near.map_or(0.0, |q| q.0)),
                        Some(tree::Phase::Hidden) => {
                            lairs = ids.iter().filter_map(|id| w.get(*id)).filter(|c| w.in_cover(c.x, c.y)).count();
                            // (through the binoculars, turned on it)
                            if found == 0 {
                                let q = *w.get(near.unwrap().1).unwrap();
                                let blind = w.lies_hidden(&q);
                                let (tool, aim, has) = (w.me().tool, w.me().aim, w.me().kit.glasses);
                                (w.me().tool, w.me().aim, w.me().kit.glasses) = (Tool::Binoculars, (q.y - at.1).atan2(q.x - at.0), true);
                                found = if blind && !w.lies_hidden(&q) { 2 } else { 1 };
                                (w.me().tool, w.me().aim, w.me().kit.glasses) = (tool, aim, has);
                            }
                        }
                        _ => {}
                    }
                }
                (log, far, guards.len(), lairs, hurt, found, t)
            }).collect();
            if show {
                for r in &runs {
                    println!("     {}", r.0.iter().map(|q| format!("{:?}{} {:.0}", q.0, if q.1 { "*" } else { "" }, q.2)).collect::<Vec<_>>().join(", "));
                }
            }
            let mean = |p: tree::Phase| { let v: Vec<f32> = runs.iter().flat_map(|r| r.0.iter().filter(|q| q.0 == p).map(|q| q.2)).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 };
            let hid = runs.iter().filter(|r| r.0.iter().any(|q| q.0 == tree::Phase::Hidden)).count();
            println!("     {} x{n}: rages {:.0} s, watches {:.0} s, walks off {:.0} s to {:.0}; {hid} of {tries} came back ({:.0} s) and hid ({:.0} s), {} in undergrowth, {} out of his eye but found with binoculars; guards {:.1}; over after {:.0} s", SPECIES[sp].name, mean(tree::Phase::Rage), mean(tree::Phase::Watch), mean(tree::Phase::Leave), runs.iter().map(|r| r.1).sum::<f32>() / tries as f32, mean(tree::Phase::Back), mean(tree::Phase::Hidden), runs.iter().filter(|r| r.3 > 0).count(), runs.iter().filter(|r| r.5 == 2).count(), runs.iter().map(|r| r.2 as f32).sum::<f32>() / tries as f32, runs.iter().map(|r| r.6).sum::<f32>() / tries as f32);
            check(&format!("a siege under the tree, {} x{n}", SPECIES[sp].name), runs.iter().all(|r| !r.4 && (r.0.len() >= 3 || matches!(sp, BARY | CARN | TREX)) && r.6 < 419.0) && (hid > 0 && hid < tries as usize || matches!(sp, BARY | CARN | TREX)), String::new());
        }
        // he comes down: while it is under the tree, after it has gone, and while it hides
        for (what, phase) in [("under the tree", tree::Phase::Watch), ("in hiding", tree::Phase::Hidden)] {
            let runs: Vec<_> = (0..tries * 4).into_par_iter().filter_map(|k| {
                let mut w = base.clone();
                let ids = w.treed_by(UTAH, 1, k);
                let mut t = 0.0;
                while w.me().watches.first().map(|q| q.phase) != Some(phase) {
                    w.tick(Orders::default());
                    t += STEP;
                    if t > 420.0 || (t > 1.0 && w.me().watches.is_empty()) {
                        return None;
                    }
                }
                w.ticks(8.0, Orders::default());
                // down, and away on foot, unsuspecting
                let a = k as f32;
                let go = Orders { go: (a.cos(), a.sin()), look: Some((w.me().x + a.cos() * 3000.0, w.me().y + a.sin() * 3000.0)), ..Default::default() };
                let (x, y) = (w.me().x, w.me().y);
                let (mut t, mut first) = (0.0, None);
                while t < 60.0 && w.me().end.is_none() {
                    w.tick(go);
                    t += STEP;
                    let s = w.me();
                    if s.health < 99.0 && first.is_none() {
                        first = Some((t, dist(s.x, s.y, x, y)));
                    }
                }
                let q = w.get(ids[0]).map(|c| c.state);
                Some((first, q, w.me().end.is_some()))
            }).collect();
            let hit: Vec<_> = runs.iter().filter_map(|r| r.0).collect();
            check(&format!("coming down with it {what}"), hit.len() * 2 > runs.len(), format!("caught in {} of {}, after {:.0} s and {:.0} from the trunk (middle); killed {}", hit.len(), runs.len(), { let mut v: Vec<f32> = hit.iter().map(|q| q.0).collect(); v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) }, { let mut v: Vec<f32> = hit.iter().map(|q| q.1).collect(); v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) }, runs.iter().filter(|r| r.2).count()));
        }
        // arrows and bullets from up there: it runs out of range, and doesn't stand under the tree to be shot again
        for (sp, n, how, arrows) in [(UTAH, 1, Hit::Arrow, 99), (DEINO, 4, Hit::Arrow, 99), (UTAH, 1, Hit::Bullet, 99), (UTAH, 1, Hit::Arrow, 1)] {
            let runs: Vec<_> = (0..tries).into_par_iter().map(|k| {
                let mut w = base.clone();
                let ids = w.treed_by(sp, n, k);
                w.ticks(8.0, Orders::default());
                let (mut hits, mut t, mut gone, mut hid, mut crippled) = (0, 0.0, None, false, false);
                let mut next = 0.0;
                while t < 240.0 {
                    let at = (w.me().x, w.me().y);
                    // (he shoots whatever he sees within range as fast as he can)
                    let mark = ids.iter().filter_map(|id| w.get(*id)).filter(|c| c.alive && dist(c.x, c.y, at.0, at.1) < kit::BOW_RANGE && !w.lies_hidden(c)).map(|c| c.id).next();
                    if let Some(id) = mark.filter(|_| t >= next && hits < arrows) {
                        next = t + 1.1;
                        // (one on the run he mostly misses)
                        if w.get(id).map_or(true, |c| c.speed_now > 15.0) && !w.rng.chance(0.3) {
                            continue;
                        }
                        let j = w.index[&id];
                        let mut s = w.spy.take().unwrap();
                        let c = w.creatures[w.index[&s.id]];
                        w.shoot(&mut s, &c, j, 9.0, 0.0, false, how);
                        w.spy = Some(s);
                        hits += 1;
                    }
                    w.tick(Orders::default());
                    t += STEP;
                    let far = ids.iter().filter_map(|id| w.get(*id)).all(|c| dist(c.x, c.y, at.0, at.1) > kit::BOW_RANGE);
                    if far && gone.is_none() {
                        gone = Some(t);
                    }
                    // (with a broken leg it can't get away, try as it may)
                    crippled |= ids.iter().filter_map(|id| w.get(*id)).any(|c| c.broken_leg > 0.0 || c.lost_limb);
                    hid |= w.me().watches.iter().any(|q| q.phase == tree::Phase::Hidden);
                }
                (hits, gone, hid, ids.iter().filter(|id| w.get(**id).map_or(true, |c| !c.alive)).count(), crippled)
            }).collect();
            let most = runs.iter().filter(|r| !r.4).map(|r| r.0).max().unwrap_or(0);
            check(&format!("{} x{n} {} from the tree ({how:?})", SPECIES[sp].name, if arrows == 1 { "hit once" } else { "shot at" }), runs.iter().filter(|r| r.1.map_or(true, |t| t > 14.0)).count() * 5 <= runs.len() && runs.iter().filter(|r| !r.4).map(|r| r.3).sum::<usize>() * 8 <= runs.len() * n && most <= 14 && (arrows > 1 || runs.iter().any(|r| r.2)), format!("out of range after {:.1} s, hit {:.1} times in 4 minutes (at most {most}, but for {} with a broken leg), {} of {tries} came back to hide, {} dead ({} of them where no leg was broken)", runs.iter().map(|r| r.1.unwrap_or(99.0)).sum::<f32>() / tries as f32, runs.iter().map(|r| r.0 as f32).sum::<f32>() / tries as f32, runs.iter().filter(|r| r.4).count(), runs.iter().filter(|r| r.2).count(), runs.iter().map(|r| r.3).sum::<usize>(), runs.iter().filter(|r| !r.4).map(|r| r.3).sum::<usize>()));
        }
        // nothing but a Brachiosaurus reaches him: every kind, grown and a third grown, after him to the death (hunters: hunting him too)
        for sp in 0..SPECIES.len() {
            let runs: Vec<_> = (0..12u64).into_par_iter().map(|k| {
                let mut w = base.clone();
                let ids = w.treed_by(sp, 1, k);
                let (me, small, raging) = (w.me().id, k % 3 == 0, !w.get(ids[0]).unwrap().is_carn() || k % 2 == 0);
                w.me().kit.up.as_mut().unwrap().t = 1.0;
                let i = w.index[&ids[0]];
                let c = &mut w.creatures[i];
                if small {
                    (c.born, c.age) = (true, c.def().growth_s() * 0.07);
                    c.health = c.max_health();
                }
                if raging {
                    (c.target_id, c.state, c.irate_at, c.irate) = (None, State::Vendetta, Some(me), 10.0);
                }
                let mut hurt = false;
                for _ in 0..(40.0 / STEP) as usize {
                    w.tick(Orders::default());
                    hurt |= w.me().health < 99.0;
                }
                (small, hurt, w.get(ids[0]).map_or(false, |c| c.state == State::Vendetta))
            }).collect();
            let hurt = |small: bool| runs.iter().filter(|r| r.0 == small && r.1).count();
            let of = |small: bool| runs.iter().filter(|r| r.0 == small).count();
            let still = runs.iter().filter(|r| r.2).count();
            let ok = hurt(true) == 0 && if sp == BRACH { hurt(false) * 4 >= of(false) * 3 } else { hurt(false) == 0 && still == 0 };
            check(&format!("up a tree from {}", SPECIES[sp].name), ok, format!("hurt by {} of {} grown and {} of {} a third grown; {still} still raging after 40 s", hurt(false), of(false), hurt(true), of(true)));
        }
        // a Brachiosaurus feeding on his tree: it starts, knocks him out of it and goes for him; one feeding on another tree doesn't
        for his in [true, false] {
            let runs: Vec<_> = (0..tries).into_par_iter().map(|k| {
                let mut w = base.clone();
                let ids = w.treed_by(BRACH, 1, k);
                let i = w.index[&ids[0]];
                (w.creatures[i].target_id, w.creatures[i].state, w.creatures[i].hunger) = (None, State::Wandering, 50.0);
                let me = w.me().id;
                let u = w.me().kit.up.as_mut().unwrap();
                u.t = 1.0;
                let t = u.tree;
                for (j, q) in w.trees.iter_mut().enumerate() {
                    q.foliage = if (j == t) == his { q.max } else { 0.0 };
                }
                let (mut fell, mut left, mut mad, mut hit, mut t) = (None, 100.0, false, false, 0.0);
                while t < 40.0 && fell.map_or(true, |f| t < f + 8.0) {
                    w.tick(Orders::default());
                    t += STEP;
                    if fell.is_none() && w.me().kit.up.is_none() {
                        (fell, left) = (Some(t), w.get(me).map_or(0.0, |c| c.health));
                        mad = w.get(ids[0]).map_or(false, |c| c.state == State::Vendetta);
                    }
                    hit |= fell.is_some() && w.get(me).map_or(true, |c| c.health < left - 1.0);
                }
                (fell, left, mad, hit)
            }).collect();
            let fell = runs.iter().filter(|r| r.0.is_some()).count();
            let what = if his { "a Brachiosaurus feeds on his tree" } else { "a Brachiosaurus feeds on another tree" };
            let ok = if his { fell * 8 >= runs.len() * 7 && runs.iter().all(|r| r.0.is_none() || r.2 && (80.0..90.0).contains(&r.1)) && runs.iter().any(|r| r.3) } else { fell == 0 };
            check(what, ok, format!("knocked out {fell} of {} times, health then {:.0}, it turned on him {} times and hit him where he stood {} times", runs.len(), runs.iter().map(|r| r.1).fold(100.0, f32::min), runs.iter().filter(|r| r.2).count(), runs.iter().filter(|r| r.3).count()));
        }
        println!("{}", if bad == 0 { "ALL OF IT HOLDS".to_string() } else { format!("{bad} FAILED") });
    }

    /// Clears the island but for him, on open level ground.
    fn alone(seed: u32) -> World {
        let mut w = World::new(seed);
        w.land_spy();
        let id = w.spy.as_ref().unwrap().id;
        w.creatures.retain(|c| c.id == id);
        w.groups.clear();
        w.carcasses.clear();
        w.nests.clear();
        w.immigration = false;
        w.rebuild_index();
        w
    }

    /// `n` steps of the same orders.
    fn ticks(&mut self, secs: f32, o: Orders) {
        for _ in 0..(secs / STEP) as usize {
            self.tick(o);
        }
    }

    fn me(&mut self) -> &mut Spy {
        self.spy.as_mut().unwrap()
    }

    fn set_down(&mut self, x: f32, y: f32) {
        let id = self.me().id;
        let i = self.index[&id];
        (self.creatures[i].x, self.creatures[i].y) = (x, y);
        self.creatures[i].depth = self.terrain.depth_at(x, y);
        let s = self.me();
        (s.x, s.y) = (x, y);
        self.rebuild_index();
    }

    /// Rooms with a window on the street that he can stand at: building, room, window, floor space.
    fn window_rooms(&self) -> Vec<(usize, usize, usize, f32)> {
        let nav = self.nav.clone().unwrap();
        let mut out: Vec<(usize, usize, usize, f32)> = Vec::new();
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            for (k, o) in nav.windows[b].iter().enumerate().filter(|(_, o)| o.out != 0) {
                let (u, v) = if o.vertical { (o.x - 6.0 * o.out as f32, o.y) } else { (o.x, o.y - 6.0 * o.out as f32) };
                let p = h.to_world(u, v);
                if let Some((_, r)) = nav.room_at(p.0, p.1).filter(|q| q.0 == b && !out.iter().any(|p| (p.0, p.1) == *q)) {
                    out.push((b, r, k, h.rooms[r].w() * h.rooms[r].h()));
                }
            }
        }
        out.sort_by(|a, b| a.3.total_cmp(&b.3));
        out
    }

    /// Puts him at window `k` of room `r`, facing it, with a fire in the room and every opening of the room open or shut.
    fn by_window(&mut self, (b, r, k): (usize, usize, usize), open: bool, lit: bool) {
        let nav = self.nav.clone().unwrap();
        let h = &nav.ruins.buildings[b];
        let ways: Vec<(usize, usize)> = h.openings.iter().enumerate().filter(|(_, o)| o.a == r || o.b == Some(r)).map(|(j, _)| (b, j)).collect();
        self.set_doors(&ways, open, false);
        let (o, m) = (nav.windows[b][k], h.rooms[r].mid());
        let (u, v) = if o.vertical { (o.x - 16.0 * o.out as f32, o.y) } else { (o.x, o.y - 16.0 * o.out as f32) };
        let (p, w, f) = (h.to_world(u, v), h.to_world(o.x, o.y), h.to_world(m.0, m.1));
        self.set_down(p.0, p.1);
        let s = self.me();
        s.aim = (w.1 - p.1).atan2(w.0 - p.0);
        s.kit.loot.clear();
        s.ammo.clear();
        if lit {
            s.kit.fires.push(kit::Fire::lit(f.0, f.1));
        }
    }

    /// Half woken by noises outside his window (spy_stir.rs): by what, for how long, and how often in ordinary nights.
    fn stir_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as i32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let none = Orders::default();
        let bag = Orders { bag: true, ..none };
        let mut base = World::alone(seed);
        let rooms: Vec<_> = base.window_rooms().into_iter().filter(|q| base.nav.as_ref().unwrap().windows[q.0][q.2].out != 0).collect();
        let frame = |w: &mut World, o: &Orders| {
            w.sound_events.clear();
            let t0 = w.time;
            w.spy_frame(o, STEP, || true);
            ((w.time - t0) / STEP).round() as usize
        };
        // out of the window of the room he sleeps in, `d` away and in the open
        let asleep = |base: &World, q: &(usize, usize, usize)| {
            let mut w = base.clone();
            w.by_window(*q, false, false);
            (w.me().kit.asleep, w.me().kit.owed) = (true, 7.0);
            w
        };
        let outside = |w: &World, q: &(usize, usize, usize), d: f32| {
            let nav = w.nav.as_ref().unwrap();
            let (h, o) = (&nav.ruins.buildings[q.0], &nav.windows[q.0][q.2]);
            let p = |d: f32| if o.vertical { h.to_world(o.x + d * o.out as f32, o.y) } else { h.to_world(o.x, o.y + d * o.out as f32) };
            let (a, b) = (p(8.0), p(d));
            (!w.wall_between(a.0, a.1, b.0, b.1) && !w.indoors(b.0, b.1) && w.terrain.is_land(b.0, b.1)).then_some(b)
        };
        let rooms: Vec<(usize, usize, usize)> = rooms.iter().map(|q| (q.0, q.1, q.2)).filter(|q| outside(&base, q, 200.0).is_some() && outside(&base, q, 700.0).is_some()).collect();
        base.sound_events.clear();
        let q = rooms[rooms.len() / 2];
        let roar = |w: &mut World, sp: usize, d: f32| {
            let p = outside(w, &q, d).unwrap();
            w.sound_events.clear();
            let n = w.sound_events.len();
            w.hear(heard::CALL, p.0, p.1, sp);
            w.stirs(n, STEP);
        };
        let mut w = asleep(&base, &q);
        let fast = frame(&mut w, &none);
        check("the hours fly", fast == kit::SLEEP_SPEED, format!("{fast} steps a frame"));
        roar(&mut w, TREX, 700.0);
        check("a roar far off", !w.me().kit.stir.on(), "he sleeps on".into());
        roar(&mut w, TREX, 200.0);
        let (on, n) = (w.me().kit.stir.on(), frame(&mut w, &none));
        check("a roar by the window", on && n == 1 && w.me().kit.asleep, format!("{n} step a frame, still asleep"));
        let mut secs = 0.0;
        while w.me().kit.stir.on() && secs < 60.0 {
            frame(&mut w, &none);
            secs += STEP;
        }
        check("quiet again", (4.5..6.0).contains(&secs) && frame(&mut w, &none) > 1, format!("the hours fly again after {secs:.1} s"));
        roar(&mut w, TREX, 200.0);
        check("the same again", !w.me().kit.stir.on(), "he sleeps on".into());
        roar(&mut w, TRIC, 200.0);
        check("another kind", w.me().kit.stir.on(), "he stirs".into());
        let n = frame(&mut w, &bag);
        check("B sleeps on", n > 1 && w.me().kit.asleep && !w.me().kit.stir.on(), format!("{n} steps a frame"));
        frame(&mut w, &bag);
        check("B twice", w.me().kit.asleep, "still asleep".into());
        for _ in 0..90 {
            frame(&mut w, &none);
        }
        frame(&mut w, &bag);
        frame(&mut w, &none);
        check("B later", !w.me().kit.asleep, "gets him up, as before".into());
        let mut w = asleep(&base, &q);
        roar(&mut w, TREX, 200.0);
        frame(&mut w, &Orders { go: (1.0, 0.0), ..none });
        frame(&mut w, &none);
        check("moving", !w.me().kit.asleep && !w.me().kit.stir.on(), "gets him up".into());
        let mut w = asleep(&base, &q);
        let mut secs = 0.0;
        roar(&mut w, TREX, 200.0);
        while w.me().kit.stir.on() && secs < 60.0 {
            roar(&mut w, TREX, 200.0);
            secs += STEP;
        }
        check("one that stays", (24.0..26.0).contains(&secs), format!("the hours fly again after {secs:.1} s"));
        // going by on foot
        for (sp, pace, d, want) in [(TREX, 0.35, 150.0, true), (TRIC, 0.9, 120.0, true), (DRYO, 0.35, 100.0, false), (TREX, 0.35, 700.0, false)] {
            let mut w = asleep(&base, &q);
            let p = outside(&w, &q, d).unwrap();
            let id = w.spawn(sp, p.0, p.1, 1.0, true, None);
            let c = w.creatures.last_mut().unwrap();
            c.age = c.def().growth_s() * 1.5;
            c.speed_now = c.def().max_speed * pace;
            c.state = State::Wandering;
            w.rebuild_index();
            w.stirs(w.sound_events.len(), STEP);
            let on = w.me().kit.stir.on();
            let i = w.index[&id];
            w.creatures[i].state = State::Sneaking;
            w.me().kit.stir = Default::default();
            w.stirs(w.sound_events.len(), STEP);
            check(&format!("{} at {pace} of its speed, {d} away", SPECIES[sp].name), on == want && !w.me().kit.stir.on(), format!("stirs him: {on}; stealing along: {}", w.me().kit.stir.on()));
        }
        // ordinary nights on a full island. It changes nothing but the pace: the same steps, one a frame, give the same island.
        let (mut nights, mut stirs, mut held, mut most) = (0, 0, 0.0f32, 0);
        let mut full = World::new(seed);
        full.land_spy();
        for k in 0..6 {
            let q = rooms[(rooms.len() - 1) * k / 5];
            let mut w = asleep(&full, &q);
            w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 22.0 / 24.0;
            let mut twin = w.clone();
            let (mut n, mut was, mut steps) = (0, false, 0);
            while w.me().kit.asleep && w.me().end.is_none() && steps < 40000 {
                steps += frame(&mut w, &none);
                let on = w.me().kit.stir.on();
                n += (on && !was) as i32;
                held += on as i32 as f32 * STEP;
                was = on;
            }
            if k == 0 {
                for _ in 0..steps {
                    twin.sound_events.clear();
                    twin.move_spy(&none, STEP);
                    twin.step(STEP);
                    twin.after_spy_step();
                }
                let same = w.creatures.len() == twin.creatures.len() && w.creatures.iter().zip(&twin.creatures).all(|(a, b)| a.id == b.id && a.x == b.x && a.y == b.y);
                check("the island is none the wiser", same, format!("{} animals in the same places after {steps} steps", w.creatures.len()));
            }
            nights += 1;
            stirs += n;
            most = most.max(n);
            println!("     night {k}: {:.1} h, stirred {n} times", steps as f32 * STEP / 75.0);
        }
        println!("     {stirs} times in {nights} nights (most {most}), {:.0} s held in all", held);
        println!("{}", if bad == 0 { "ALL OF IT HOLDS".to_string() } else { format!("{bad} FAILED") });
    }

    fn smoke_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as i32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let none = Orders::default();
        let tap = Orders { interact: true, ..none };
        let base = World::alone(seed);
        let rooms = base.window_rooms();
        let part = |f: f32| rooms[((rooms.len() - 1) as f32 * f) as usize];
        println!("{} rooms with a window on the street; floor {:.0} / {:.0} / {:.0} / {:.0} / {:.0} (least, quarter, middle, three quarters, most)", rooms.len(), part(0.0).3, part(0.25).3, part(0.5).3, part(0.75).3, part(1.0).3);
        // shut in with a fire: the bigger the room, the longer he has
        let mut lasted = Vec::new();
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let q = part(f);
            let mut w = base.clone();
            w.by_window((q.0, q.1, q.2), false, true);
            let (mut haze, mut choke, mut dead) = (999.0f32, 999.0f32, 999.0f32);
            for t in 0..(240.0 / STEP) as usize {
                w.tick(none);
                let (t, s) = (t as f32 * STEP, w.me());
                if s.kit.air.here > smoke::HAZE { haze = haze.min(t) }
                if s.kit.air.here >= smoke::CHOKES { choke = choke.min(t) }
                if s.end.is_some() { dead = t; break }
            }
            println!("     floor {:>6.0}: noticed after {haze:.0} s, choking {choke:.0} s, dead {dead:.0} s ({})", q.3, w.me().fate);
            lasted.push((dead, w.me().fate.clone()));
        }
        check("a shut room suffocates him, a small one sooner", lasted.windows(2).all(|p| p[0].0 <= p[1].0 + 0.1) && lasted[2].0 < 60.0 && lasted[0].1 == "Suffocated by smoke", format!("{:?}", lasted.iter().map(|l| l.0.round()).collect::<Vec<_>>()));
        // a window opened in time, in many rooms; and one opened when he is choking
        let (mut safe, mut late, mut n, mut thick, mut said) = (0, 0, 0, 0.0f32, 0);
        for q in rooms.iter().step_by((rooms.len() / 14).max(1)) {
            let mut w = base.clone();
            w.by_window((q.0, q.1, q.2), false, true);
            w.ticks(1.0, none);
            said += (w.spy_prompt().map_or(false, |p| p.contains("Crack the window")) && w.spy_focus().map_or(false, |f| f.1 == "Window")) as i32;
            w.tick(tap);
            w.ticks(60.0, none);
            n += 1;
            thick = thick.max(w.me().kit.air.here);
            safe += (w.me().health > 99.0 && w.me().kit.air.open.len() == 1) as i32;
            let mut w = base.clone();
            w.by_window((q.0, q.1, q.2), false, true);
            for _ in 0..(300.0 / STEP) as usize {
                w.tick(none);
                if w.me().kit.air.here >= 0.6 { break }
            }
            w.tick(tap);
            w.ticks(15.0, none);
            late += (w.me().end.is_none() && w.me().kit.air.here < smoke::CHOKES) as i32;
        }
        check("an open window keeps the air fit", safe == n && said == n && late + 1 >= n, format!("of {n} rooms: E offered it in {said}, unhurt in {safe} (thickest {thick:.2}); opened late, he lived in {late}"));
        // the fire in one room and the window open in the next, or the one after that, the doorways between them clear
        let nav = base.nav.clone().unwrap();
        for steps in 1..=2 {
            let (mut n, mut fit, mut thick) = (0, 0, 0.0f32);
            for q in rooms.iter().step_by(3) {
                let h = &nav.ruins.buildings[q.0];
                let next = |r: usize| h.openings.iter().filter_map(move |o| match (o.a, o.b) { (a, Some(b)) if a == r => Some(b), (a, Some(b)) if b == r => Some(a), _ => None });
                let from = if steps == 1 { next(q.1).next() } else { next(q.1).find_map(|m| next(m).find(|&e| e != q.1 && !next(q.1).any(|o| o == e))) };
                let Some(r) = from.filter(|_| n < 14) else { continue };
                let mut w = base.clone();
                w.by_window((q.0, q.1, q.2), false, false);
                for (inner, open) in [(false, false), (true, true)] {
                    let ways: Vec<(usize, usize)> = h.openings.iter().enumerate().filter(|(_, o)| o.b.is_some() == inner).map(|(j, _)| (q.0, j)).collect();
                    w.set_doors(&ways, open, false);
                }
                w.tick(tap);
                let m = h.to_world(h.rooms[r].mid().0, h.rooms[r].mid().1);
                w.me().kit.fires.push(kit::Fire::lit(m.0, m.1));
                w.set_down(m.0, m.1);
                let mut most = 0.0f32;
                for _ in 0..(120.0 / STEP) as usize {
                    w.tick(none);
                    most = most.max(w.me().kit.air.here);
                }
                n += 1;
                thick = thick.max(most);
                fit += (most < smoke::CHOKES && w.me().kit.air.open.len() == 1) as i32;
            }
            check(&format!("a window {steps} room(s) away airs it"), n > 3 && fit == n, format!("fit to breathe in {fit} of {n}, thickest {thick:.2}"));
        }
        // a fire lit facing any way, anywhere in a room, is clear of the walls and can be put out from where he lit it
        let (mut n, mut clear, mut offered, mut out) = (0, 0, 0, 0);
        for q in rooms.iter().step_by((rooms.len() / 12).max(1)) {
            let h = &nav.ruins.buildings[q.0];
            let r = h.rooms[q.1];
            for k in 0..8 {
                let mut w = base.clone();
                let inset = |a: f32, b: f32, f: f32| a + 9.0 + (b - a - 18.0) * f;
                let p = h.to_world(inset(r.x0, r.x1, [0.0, 0.5, 1.0][k % 3]), inset(r.y0, r.y1, [0.0, 0.5, 1.0][k / 3]));
                w.set_down(p.0, p.1);
                let s = w.me();
                s.kit.loot.clear();
                s.ammo.clear();
                (s.kit.twigs, s.kit.stones, s.aim) = (3, 3, k as f32 * 0.785);
                w.tick(Orders { craft: Some(Craft::Fire), ..none });
                w.ticks(2.3, none);
                n += 1;
                let Some(f) = w.me().kit.fires.first().copied() else { continue };
                let (u, v) = h.to_local(f.x, f.y);
                clear += (u - r.x0).min(r.x1 - u).min(v - r.y0).min(r.y1 - v).ge(&15.0) as i32;
                offered += w.spy_prompt().map_or(false, |p| p.contains(kit::DOUSES)) as i32;
                w.me().aim = (f.y - p.1).atan2(f.x - p.0);
                w.tick(Orders { take_apart: true, ..none });
                out += (w.me().kit.fires[0].left == 0.0) as i32;
            }
        }
        // (one from an older run, burning inside a wall)
        let q = part(0.5);
        let h = &nav.ruins.buildings[q.0];
        let r = h.rooms[q.1];
        let mut w = base.clone();
        let (f, p) = (h.to_world(r.x0 + 1.0, r.mid().1), h.to_world(r.x0 + 30.0, r.mid().1));
        w.set_down(p.0, p.1);
        w.me().kit.fires.push(kit::Fire::lit(f.0, f.1));
        w.me().aim = (f.1 - p.1).atan2(f.0 - p.0);
        w.tick(none);
        w.tick(Orders { take_apart: true, ..none });
        check("a fire in a wall", w.me().kit.fires[0].left == 0.0, "moved out of it and put out".into());
        check("a fire by a wall", clear == n && offered * 10 >= n * 9 && out == n, format!("of {n}: clear of the walls {clear}, F offered at once {offered}, put out {out}"));
        // shut again it fills up; the fire out, it clears through the window
        let q = part(0.4);
        let mut w = base.clone();
        w.by_window((q.0, q.1, q.2), false, true);
        w.tick(tap);
        w.ticks(10.0, none);
        let clear = w.me().kit.air.here;
        w.tick(tap);
        let mut full = 0.0;
        for _ in 0..(120.0 / STEP) as usize {
            w.tick(none);
            full = w.me().kit.air.here;
            if full > 0.6 { break }
        }
        w.tick(tap);
        w.me().kit.fires.clear();
        w.ticks(40.0, none);
        check("shut again, and aired", clear < 0.3 && full > 0.6 && w.me().kit.air.here < 0.05, format!("open {clear:.2}, shut {full:.2}, open with the fire out {:.2}", w.me().kit.air.here));
        // asleep by a fire, the smoke wakes him
        let mut w = base.clone();
        w.by_window((q.0, q.1, q.2), false, true);
        w.me().kit.owed = 5.0;
        w.me().kit.asleep = true;
        w.ticks(30.0, none);
        check("smoke wakes him", !w.me().kit.asleep, format!("asleep {}", w.me().kit.asleep));
        // animals in there with the fire, doors shut and doors open (he watches from far off)
        for (sp, name) in [(DRYO, "Dryosaurus"), (DEINO, "Deinonychus"), (VELO, "Velociraptor")] {
            let (mut broke, mut out, mut n) = (0, 0, 0);
            for q in rooms.iter().filter(|q| (3000.0..12000.0).contains(&q.3)).step_by(24).take(10) {
                n += 1;
                for open in [false, true] {
                    let mut w = base.clone();
                    let home = (w.me().x, w.me().y);
                    w.by_window((q.0, q.1, q.2), open, true);
                    let (x, y) = (w.me().x, w.me().y);
                    let nav = w.nav.clone().unwrap();
                    // (a way out all the way to the street, or none)
                    let all: Vec<(usize, usize)> = (0..nav.ruins.buildings[q.0].openings.len()).map(|k| (q.0, k)).collect();
                    w.set_doors(&all, open, false);
                    w.set_down(home.0, home.1);
                    let id = w.spawn(sp, x, y, 1.0, true, None);
                    let c = w.creatures.last_mut().unwrap();
                    c.age = c.def().growth_s() * 1.5;
                    c.health = c.max_health();
                    (c.hunger, c.thirst, c.fatigue) = (90.0, 90.0, 0.0);
                    w.rebuild_index();
                    if open {
                        // (the smoke already there: it has to run for it)
                        w.me().kit.air.rooms.push(smoke::Smoky { room: (q.0, q.1), fill: 0.7 });
                    }
                    w.ticks(60.0, none);
                    let left = w.get(id).map(|c| (c.x, c.y));
                    let clear = left.map_or(false, |p| w.nav.as_ref().unwrap().room_at(p.0, p.1).map_or(true, |r| w.spy.as_ref().unwrap().kit.air.fill(r) < smoke::CHOKES));
                    if open { out += clear as i32 } else { broke += clear as i32 }
                }
            }
            check(name, n > 2 && broke * 10 >= n * 4 && out * 10 >= n * 8, format!("of {n} rooms: shut in, broke out in time {broke}, got away with the doors open {out}"));
        }
        // what a hungry hunter outside the window smells in 12 s, 130 off and 300 off, with the wind towards it
        let mut came = [0; 5];
        let mut n = 0;
        // (nothing built or wet where the hunter stands, and no other house in between)
        let nav = base.nav.clone().unwrap();
        let clear = |q: &&(usize, usize, usize, f32)| {
            let (o, h) = (nav.windows[q.0][q.2], &nav.ruins.buildings[q.0]);
            let off = |d: f32| { let d = d * o.out as f32; if o.vertical { h.to_world(o.x + d, o.y) } else { h.to_world(o.x, o.y + d) } };
            let (a, z) = (off(8.0), off(130.0));
            !base.wall_between(a.0, a.1, z.0, z.1) && base.footing(z.0, z.1) && base.terrain.depth_at(z.0, z.1) < 0.1
        };
        let some: Vec<_> = rooms.iter().filter(clear).collect();
        for q in some.iter().step_by((some.len() / 12).max(1)) {
            n += 1;
            for (k, (window, reek, hours)) in [(false, 1.0, 0), (true, 1.0, 0), (false, 0.0, 0), (true, 0.0, 0), (true, 0.0, 1)].into_iter().enumerate() {
                let mut w = base.clone();
                w.rng = Rng::new(n as u64 * 77 + 5);
                w.by_window((q.0, q.1, q.2), false, false);
                w.me().stance = Stance::Prone;
                if window {
                    w.tick(tap);
                }
                let nav = w.nav.clone().unwrap();
                let (o, h) = (nav.windows[q.0][q.2], &nav.ruins.buildings[q.0]);
                let d = if hours == 0 { 130.0 } else { 300.0 } * o.out as f32;
                let (x, y) = if o.vertical { h.to_world(o.x + d, o.y) } else { h.to_world(o.x, o.y + d) };
                let at = h.to_world(o.x, o.y);
                let id = w.spawn(CARN, x, y, 1.0, true, None);
                let c = w.creatures.last_mut().unwrap();
                c.age = c.def().growth_s() * 1.5;
                c.health = c.max_health();
                (c.hunger, c.thirst, c.fatigue) = (50.0, 90.0, 0.0);
                w.rebuild_index();
                let mut hit = false;
                for _ in 0..(12.0 / STEP) as usize {
                    w.me().kit.reek = reek * 40.0;
                    let l = dist(x, y, at.0, at.1);
                    w.wind_now = ((x - at.0) / l, (y - at.1) / l);
                    w.tick(none);
                    hit |= w.get(id).map_or(false, |c| c.heed == Heed::Meal || c.target_id.is_some());
                }
                came[k] += hit as i32;
            }
        }
        check("smells get out by an open window only", came[1] * 10 >= n * 8 && came[0] * 5 <= n && came[3] * 10 >= n * 5 && came[2] * 5 <= n, format!("of {n} Carnotaurus: cooking, window shut {}, open {}; only himself, shut {}, open {}, and from 300 off {}", came[0], came[1], came[2], came[3], came[4]));
        println!("{}", if bad == 0 { "all well".into() } else { format!("{bad} FAILED") });
    }

    /// Asleep in the open with a fire coming: he is asked, with the hours held, before it gets to him.
    fn smoke_in_his_sleep(base: &World, spot: (f32, f32), check: &mut impl FnMut(&str, bool, String)) {
        let none = Orders::default();
        let frame = |w: &mut World, o: &Orders| {
            w.sound_events.clear();
            let t0 = w.time;
            w.spy_frame(o, STEP, || true);
            ((w.time - t0) / STEP).round() as usize
        };
        // (upwind of him, as far off as something burns there)
        let wind = base.wind_dir();
        let far = [1300.0f32, 1200.0, 1100.0, 1000.0, 900.0, 800.0, 700.0, 600.0, 500.0];
        let lit = far.iter().find_map(|d| {
            let mut w = base.clone();
            w.me().kit.fires.clear();
            (w.me().kit.asleep, w.me().kit.owed) = (true, 7.0);
            w.start_fire(spot.0 - wind.0 * d, spot.1 - wind.1 * d, 60.0).then_some((w, *d))
        });
        let Some((mut w, d)) = lit else { return check("a fire upwind of him", false, "none would light".into()) };
        let mut n = 0;
        while !w.me().kit.stir.smoke() && w.me().kit.asleep && n < 20000 {
            frame(&mut w, &none);
            n += 1;
        }
        let near = |w: &World| w.wild.nearest(spot.0, spot.1, 1400.0).map_or(f32::MAX, |f| f.2);
        let off = near(&w);
        let hp = w.me().health;
        check("smoke half wakes him", w.me().kit.stir.smoke() && w.me().kit.asleep && w.me().hurt > 1.0, format!("lit {d} away, smelled {off:.0} away, health {hp:.0}"));
        let steps = frame(&mut w, &none);
        check("the hours wait for him", steps == 1 && w.me().kit.asleep, format!("{steps} step a frame"));
        let mut up = w.clone();
        frame(&mut up, &Orders { interact: true, ..none });
        frame(&mut up, &none);
        check("he can wake fully", !up.me().kit.asleep && !up.me().kit.stir.on(), String::new());
        let steps = frame(&mut w, &Orders { bag: true, ..none });
        check("or sleep on", steps > 1 && w.me().kit.asleep && !w.me().kit.stir.on(), format!("{steps} steps a frame"));
        // asked again nearer, and woken for good if it gets to him
        let (mut asked, mut at) = (0, Vec::new());
        let mut n = 0;
        while w.me().kit.asleep && !w.wild.quiet() && n < 20000 {
            let smells = w.me().kit.stir.smoke();
            if smells {
                asked += 1;
                at.push(near(&w).round());
            }
            frame(&mut w, &Orders { bag: smells, ..none });
            n += 1;
        }
        let again = at.windows(2).all(|p| p[1] < p[0]) && at.first().map_or(true, |a| *a <= off * 0.5 + 1.0);
        check("asked again as it comes nearer", again && asked < 8, format!("{asked} more times, at {at:?}; awake at the end: {}", !w.me().kit.asleep));
        // one that burns out, or is rained out, lets the hours fly again
        let mut out = base.clone();
        (out.me().kit.asleep, out.me().kit.owed) = (true, 7.0);
        let now = out.time;
        out.me().kit.stir.smells(Some(300.0), now);
        let held = out.me().kit.stir.on();
        frame(&mut out, &none);
        let steps = frame(&mut out, &none);
        check("the smoke gone", held && steps > 1 && out.me().kit.asleep, format!("{steps} steps a frame"));
    }

    /// Animals that run from a fire call out all the way.
    fn cries_of_fire(seed: u32, check: &mut impl FnMut(&str, bool, String)) {
        let mut w = World::new(seed);
        w.stage_fire(10.0, false, false);
        w.quiet = false;
        // (seconds each has run from flames, and its calls; one safe in the water stands there quietly)
        let mut ran: std::collections::HashMap<u32, (f32, u32)> = Default::default();
        let (mut full, mut steps, mut heard_all) = (0, 0, 0);
        for _ in 0..(40.0 / STEP) as usize {
            let cds: std::collections::HashMap<u32, f32> = w.creatures.iter().map(|c| (c.id, c.vocal_cd)).collect();
            w.sound_events.clear();
            w.wild.wet = 0.08;
            w.step(STEP);
            steps += 1;
            full += (w.sound_events.len() >= 32) as i32;
            heard_all += w.sound_events.iter().filter(|e| e.0 == heard::ALARM).count();
            for c in &w.creatures {
                if c.alive && c.depth <= 0.3 && c.state == State::Fleeing && w.wild.nearest(c.fx, c.fy, 60.0).is_some() {
                    let r = ran.entry(c.id).or_default();
                    r.0 += STEP;
                    r.1 += (c.vocal_cd > cds.get(&c.id).copied().unwrap_or(0.0) + 0.5) as u32;
                }
            }
        }
        let long: Vec<_> = ran.values().filter(|r| r.0 > 6.0).collect();
        let (secs, calls) = long.iter().fold((0.0, 0), |a, r| (a.0 + r.0, a.1 + r.1));
        let gap = secs / calls.max(1) as f32;
        let fewest = long.iter().map(|r| r.0 / r.1.max(1) as f32).fold(0.0, f32::max);
        check("they call out all the way", !long.is_empty() && gap < 3.0 && fewest < 6.0, format!("{} ran for over 6 s, a call every {gap:.1} s each (the quietest {fewest:.1}); {heard_all} calls in {steps} steps, {full} too full", long.len()));
    }

    /// Setting the brush alight from a campfire, and what fire does to him and to those about.
    fn torch_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as i32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let none = Orders::default();
        let held = Orders { torch: true, ..none };
        // a campfire where the brush will carry fire, in a dry spell
        let mut base = World::alone(seed);
        base.wild.stormy = 0.0;
        (base.weather, base.weather_timer, base.wild.wet) = (Weather::Dry, 1e9, 0.1);
        let spot = (0..4000).map(|k| (WORLD_W * (0.1 + 0.8 * ((k * 37) % 101) as f32 / 101.0), WORLD_H * (0.1 + 0.8 * ((k * 53) % 97) as f32 / 97.0)))
            .find(|p| base.terrain.biome_at(p.0, p.1) == Biome::Plains && !base.indoors(p.0, p.1) && base.clone().start_fire(p.0, p.1, 60.0)).unwrap();
        base.set_down(spot.0, spot.1);
        base.me().kit.fires.push(kit::Fire::lit(spot.0 + 20.0, spot.1));
        let says = base.spy_prompt().unwrap_or_default();
        check("the prompt offers it", says.contains("Hold [F]"), says);
        let mut w = base.clone();
        w.ticks(1.0, held);
        let early = !w.wild.quiet();
        w.ticks(1.3, held);
        check("held for 2 seconds", !early && !w.wild.quiet(), format!("alight after 1.0 s: {early}, after 2.3 s: {}", !w.wild.quiet()));
        let mut w2 = base.clone();
        w2.ticks(1.5, held);
        w2.ticks(0.2, none);
        w2.ticks(1.5, held);
        check("letting go begins again", w2.wild.quiet(), String::new());
        let mut w3 = base.clone();
        w3.tick(Orders { take_apart: true, ..none });
        check("a tap only puts the campfire out", w3.wild.quiet() && w3.me().kit.fires[0].left <= 0.0, String::new());
        World::smoke_in_his_sleep(&base, spot, &mut check);
        World::cries_of_fire(seed, &mut check);
        let mut w4 = base.clone();
        w4.weather = Weather::Monsoon;
        w4.wild.wet = 0.9;
        w4.ticks(2.5, held);
        check("not in the rain", w4.wild.quiet(), String::new());
        // his trail: what the flames reach is gone, and the rest stays
        let mut w5 = base.clone();
        if w5.hunt.is_none() {
            w5.begin_hunt();
        }
        let lay = |k: usize| (spot.0 - 600.0 + 40.0 * (k % 31) as f32, spot.1 - 600.0 + 40.0 * (k / 31) as f32);
        let now = w5.time;
        w5.hunt.as_mut().unwrap().prints = (0..961).map(|k| spy::killer::Print { n: k as u32 + 1, x: lay(k).0, y: lay(k).1, t: now, age: 0.0, life: 1e6, a: 0.0, blood: k % 2 == 0 }).collect();
        w5.start_fire(spot.0, spot.1, 60.0);
        for _ in 0..(40.0 / STEP) as usize {
            w5.tick(none);
        }
        let burnt = |x: f32, y: f32| w5.wild.scar_at(x, y, w5.time) > 0.0;
        // (his own steps since are not counted)
        let left: Vec<(f32, f32)> = w5.hunt.as_ref().unwrap().prints.iter().filter(|p| p.life == 1e6).map(|p| (p.x, p.y)).collect();
        let gone = (0..961).filter(|&k| burnt(lay(k).0, lay(k).1)).count();
        check("fire wipes out footprints", gone > 0 && left.len() == 961 - gone && left.iter().all(|p| !burnt(p.0, p.1)), format!("961 laid, {gone} on ground that burnt, {} left, all of them off it", left.len()));
        // a body the flames reach is charred, and its meat is ready to eat; one beyond them is as it was
        let mut w6 = base.clone();
        let body = |x: f32, y: f32| Carcass { x, y, meat: 90.0, max: 90.0, sp: PSIT, age: 0.0, heading: 0.0, scale: 1.0, charred: false };
        w6.carcasses = vec![body(spot.0, spot.1), body(spot.0 + 6000.0, spot.1)];
        w6.start_fire(spot.0, spot.1, 60.0);
        w6.set_down(spot.0 + 3000.0, spot.1);
        for _ in 0..(400.0 / STEP) as usize {
            if w6.wild.scar_at(spot.0, spot.1, w6.time) > 0.0 && !w6.wild.flames_at(spot.0, spot.1) {
                break;
            }
            w6.tick(none);
        }
        let black: Vec<bool> = w6.carcasses.iter().map(|k| k.charred).collect();
        w6.wild.burning.clear();
        w6.weather = Weather::Mild;
        let food = |w: &mut World| (w.me().kit.raw, w.me().kit.rations);
        let mut cuts = Vec::new();
        for x in [spot.0, spot.0 + 6000.0] {
            let mut w = w6.clone();
            w.carcasses.iter_mut().for_each(|k| if k.x == x { (k.x, k.y) = spot } else { k.x = -9e5 });
            w.set_down(spot.0 - 20.0, spot.1);
            w.me().kit.rations = 0;
            w.me().kit.raw = 0;
            w.ticks(1.0, none);
            w.tick(Orders { machete: true, ..none });
            w.ticks(3.3, none);
            cuts.push(food(&mut w));
        }
        check("fire chars a body and cooks its meat", black == [true, false] && cuts == [(0, 1), (1, 0)], format!("charred {black:?}, (raw, cooked) cut {cuts:?}"));
        // storms: an hour of dry thunder, the rain, an hour after it, and no lightning at any other time
        let mut w7 = base.clone();
        (w7.weather_timer, w7.wild.stormy, w7.wild.strikes_an_hour) = (1.0, 1.0, 10.0);
        w7.time = 0.0;
        let (mut stray, mut wetfire, mut before, mut after, mut waits, mut seen) = (0, 0, 0, 0, Vec::new(), (w7.wild.flash.map(|f| f.2), w7.wild.strikes.1));
        let mut since = 0.0;
        for _ in 0..(3000.0 / 0.05) as usize {
            let was = w7.wild.storm;
            w7.step(0.05);
            let is = w7.wild.storm;
            use wildfire::Storm::*;
            match (was, is) {
                (None | Passes(_), Gathers(_)) => since = w7.time,
                (Gathers(_), Rains) => waits.push(w7.time - since),
                _ => {}
            }
            let now = (w7.wild.flash.map(|f| f.2), w7.wild.strikes.1);
            if now.0 != seen.0 {
                match is {
                    Gathers(_) => before += 1,
                    Passes(_) => after += 1,
                    Rains => wetfire += (now.1 != seen.1) as i32,
                    None => stray += 1,
                }
            }
            seen = now;
        }
        let (least, most) = waits.iter().fold((f32::MAX, 0.0f32), |m, t| (m.0.min(*t), m.1.max(*t)));
        check("storms", w7.wild.storms > 2 && stray == 0 && wetfire == 0 && before > 0 && after > 0 && least > 73.0 && most < 77.0, format!("{} storms, rain {least:.0} to {most:.0} s after the first sign; {before} strikes before, {after} after, {stray} at other times; fires lit in the rain {wetfire}", w7.wild.storms));
        // his burn: it slows him until he bandages it, and doesn't bleed
        let mut w8 = base.clone();
        w8.me().bandages = 1;
        w8.start_fire(spot.0, spot.1, 60.0);
        let mut n = 0;
        while w8.me().kit.burn < 0.4 && n < 4000 {
            w8.tick(none);
            n += 1;
            if let Some(q) = w8.wild.burning.first().map(|q| wildfire::Wildfire::mid(q.cell)) {
                w8.set_down(q.0, q.1);
            }
        }
        let (burn, legs, bled) = (w8.me().kit.burn, w8.me().kit.legs(), w8.me().bleeding);
        w8.wild.burning.clear();
        w8.wild.stormy = 0.0;
        w8.set_down(spot.0 - 3000.0, spot.1);
        w8.tick(Orders { bandage: true, ..none });
        w8.ticks(4.0, none);
        let cured = w8.me().kit.legs();
        check("his burn, and a bandage for it", burn >= 0.4 && legs < 0.9 && bled <= 0.0 && w8.me().kit.burn == 0.0 && cured > legs + 0.1 && w8.me().bandages == 0, format!("burnt {burn:.2}, legs {legs:.2} then {cured:.2}, bleeding {bled:.0}"));
        // a save keeps the fire, the burnt ground, the storm, the burns and the charred bodies
        let mut w9 = base.clone();
        w9.immigration = true;
        w9.carcasses.push(body(spot.0, spot.1));
        w9.start_fire(spot.0, spot.1, 60.0);
        w9.set_down(spot.0 + 3000.0, spot.1);
        w9.ticks(20.0, none);
        w9.wild.storm = wildfire::Storm::Passes(40.0);
        let me = w9.me().id;
        let j = w9.index[&me];
        w9.creatures[j].burn = 0.5;
        let meta = crate::SaveMeta { version: crate::SAVE_VERSION, cam: (0.0, 0.0, 1.0), selected: None, speed: 0 };
        let bytes = crate::island_bytes(&meta, &w9).unwrap();
        let mut back = crate::island_from(&bytes).unwrap().1;
        let same = back.fires_out();
        let same = bincode::serialize(&same).unwrap() == bincode::serialize(&w9.fires_out()).unwrap();
        let (cells, before) = (back.wild.burning.len(), back.wild.now.cells);
        back.wild.stormy = 0.0;
        (0..200).for_each(|_| back.step(0.1));
        let old = crate::island_from(&bytes[..bytes.len() - bincode::serialize(&w9.fires_out()).unwrap().len()]).unwrap().1;
        check("a save keeps the fire", same && cells > 0 && back.wild.now.cells > before && back.carcasses.iter().any(|k| k.charred) && old.wild.quiet(), format!("{cells} cells burning, {} more lit after it was loaded; an older save opens without fire: {}", back.wild.now.cells - before, old.wild.quiet()));
        // hunter killers keep out of the flames, and burn in them
        let mut wk = base.clone();
        wk.begin_hunt();
        let id = wk.one_hunter(0.0, 500.0);
        let mut hot = wk.clone();
        let him = hot.me().id;
        if !hot.start_fire(spot.0 + 400.0, spot.1, 200.0) {
            hot.start_fire(spot.0, spot.1, 60.0);
        }
        let (mut near, mut cooked, mut steps) = (f32::MAX, 0.0f32, 0);
        hot.me().health = HEALTH;
        for _ in 0..(60.0 / STEP) as usize {
            let i = hot.index[&him];
            hot.creatures[i].health = HEALTH;
            hot.me().health = HEALTH;
            hot.me().kit.burn = 0.0;
            hot.tick(none);
            let Some(q) = hot.get(id).copied() else { break };
            if !hot.wild.quiet() {
                near = near.min(killer::fire::fire_from(&hot.wild, q.x, q.y));
                cooked += hot.wild.flames_at(q.x, q.y) as i32 as f32 * STEP;
                steps += 1;
            }
        }
        check("hunters keep out of the flames", steps > 100 && cooked < 0.5, format!("over {:.0} s of fire, {near:.0} from the flames at the nearest, {cooked:.1} s in them", steps as f32 * STEP));
        let had = wk.get(id).unwrap().health;
        let i = wk.index[&id];
        for _ in 0..8 {
            wk.sear_killer(i, 0.17 * 0.25);
        }
        let q = *wk.get(id).unwrap();
        check("hunters burn", q.health < had * 0.9 && q.alive && q.injury_speed() < 1.0, format!("2 s in it takes {:.0} of {had:.0}, and leaves it at {:.0}% of its speed", had - q.health, q.injury_speed() * 100.0));
        for _ in 0..80 {
            wk.sear_killer(i, 0.17 * 0.25);
        }
        wk.tick(none);
        for (what, ok, detail) in World::fire_clue_checks(&base, spot) {
            check(what, ok, detail);
        }
        check("and can die of it", wk.get(id).is_none() && wk.killer_ids.is_empty(), String::new());
        // he stands in it
        let mut took = 0.0;
        for t in 0..(60.0 / STEP) as usize {
            let at = w.wild.burning.first().map(|q| wildfire::Wildfire::mid(q.cell));
            let Some((x, y)) = at.filter(|_| w.me().end.is_none()) else { break };
            let id = w.me().id;
            if let Some(&i) = w.index.get(&id) {
                (w.creatures[i].x, w.creatures[i].y) = (x, y);
            }
            w.tick(none);
            took = t as f32 * STEP;
        }
        check("the flames kill him", w.me().end.is_some() && w.me().fate == "Burnt to death" && (2.0..12.0).contains(&took), format!("{:?} after {took:.1} s", w.me().fate));
        println!("{}", if bad == 0 { "all fire checks passed".to_string() } else { format!("{bad} failed") });
    }

    /// The Poacher in the testing room: what he begins with, his three strokes, and his kata.
    fn poacher_test(seed: u32) {
        let mut good = true;
        let mut check = |what: &str, ok: bool, told: String| {
            println!("{} {what}: {told}", if ok { "ok  " } else { "FAIL" });
            good &= ok;
        };
        let none = Orders::default();
        super::spy::test_room::plays_poacher(true);
        let mut w = World::alone(seed);
        let opened = w.open_room();
        check("he begins with the bow", opened && w.me().tool == Tool::Bow && w.me().kit.bow && w.me().kit.arrows > 0 && w.me().kit.blades.is_some(), { let s = w.me(); format!("{:?}, {} arrows", s.tool, s.kit.arrows) });
        super::spy::test_room::plays_poacher(false);
        let mut w = World::alone(seed);
        w.open_room();
        check("the spy is as he was", w.me().tool == Tool::Revolver && w.me().kit.blades.is_none(), format!("{:?}", w.me().tool));
        let poacher = || {
            let mut w = World::alone(seed);
            w.me().kit.blades = Some(Default::default());
            w
        };
        // no smoke from him
        let mut w = poacher();
        w.ticks(0.5, Orders { dodge: true, ..none });
        check("no smoke", w.me().kit.clouds.is_empty(), format!("{} clouds", w.me().kit.clouds.len()));
        // down, up and the heavy blow: enough for a Deinonychus
        let (mut n, mut dead, mut harm) = (0, 0, Vec::new());
        for k in 0..12 {
            let mut w = poacher();
            let Some(q) = w.put_near(DEINO, k as f32 * 0.52, 20.0) else { continue };
            n += 1;
            let most = w.get(q).unwrap().health;
            for _ in 0..3 {
                let look = w.get(q).map(|c| (c.x, c.y));
                w.tick(Orders { look, machete: true, ..none });
                w.ticks(0.36, Orders { look, ..none });
            }
            let left = w.get(q).filter(|c| c.alive).map_or(0.0, |c| c.health);
            dead += (left <= 0.0) as i32;
            harm.push((most - left).round());
        }
        check("three strokes against a Deinonychus", n > 6 && dead * 2 >= n, format!("{dead} of {n} dead; harm {harm:?}"));
        // the heavy blow notes whom it threw and how far, for the picture
        let mut w = poacher();
        let foes: Vec<u32> = (0..8).filter_map(|k| w.put_near(DEINO, k as f32 * 0.785, 26.0)).collect();
        let look = foes.first().and_then(|i| w.get(*i)).map(|c| (c.x, c.y));
        w.me().kit.blades = Some(super::spy::poacher::Blades { stroke: 1, ..Default::default() });
        w.me().kit.swung = 0.5;
        w.tick(Orders { look, machete: true, ..none });
        let b = w.me().kit.blades.unwrap();
        let far: Vec<f32> = b.struck.iter().flatten().map(|k| dist(k.0, k.1, k.2, k.3)).collect();
        check("the heavy blow's picture", b.stroke == 2 && !far.is_empty() && far.iter().all(|d| *d <= 16.01) && far.iter().any(|d| *d > 1.0), format!("thrown {far:.1?}"));
        // the kata: all round him, some way forward, for a share of his breath
        let (mut struck, mut all, mut far, mut cost) = (0, 0, 0.0f32, 0.0f32);
        for k in 0..8 {
            let mut w = poacher();
            w.me().stamina = STAMINA;
            let ids: Vec<u32> = (0..4).filter_map(|i| w.put_near(VELO, i as f32 * 1.57 + k as f32 * 0.2, 28.0)).collect();
            let (x, y) = (w.me().x, w.me().y);
            let way = k as f32 * 0.785;
            // (round the place where he will be when he spins)
            for id in &ids {
                let j = w.index[id];
                (w.creatures[j].x, w.creatures[j].y) = (w.creatures[j].x + way.cos() * 45.0, w.creatures[j].y + way.sin() * 45.0);
            }
            w.rebuild_index();
            w.tick(Orders { look: Some((x + way.cos() * 90.0, y + way.sin() * 90.0)), kata: true, ..none });
            cost = cost.max(STAMINA - w.me().stamina);
            w.ticks(1.4, none);
            far = far.max(dist(x, y, w.me().x, w.me().y));
            all += ids.len();
            struck += ids.iter().filter(|&&i| w.get(i).map_or(true, |c| !c.alive || c.health < c.max_health() - 20.0)).count();
        }
        check("kata", struck * 2 > all && (60.0..130.0).contains(&far) && (1.2..1.6).contains(&cost) , format!("{struck} of {all} raptors round him struck, {far:.0} forward, {cost:.2} of {STAMINA} breath"));
        println!("{}", if good { "all well" } else { "SOMETHING IS WRONG" });
    }

    fn kit_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as i32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let none = Orders::default();
        let tap = Orders { interact: true, ..none };
        let clock = std::time::Instant::now();
        let mut w = World::alone(seed);
        println!("     (landing took {:.2} s)", clock.elapsed().as_secs_f32());
        let (x0, y0) = (w.me().x, w.me().y);
        // what lies about, and where
        let k = w.me().kit.clone();
        let n = |f: kit::Find| k.loot.iter().filter(|l| l.what == f).count();
        let wet = k.loot.iter().filter(|l| !w.terrain.is_land(l.x, l.y) || w.indoors(l.x, l.y)).count();
        check("things to gather", n(kit::Find::Twig) > 1500 && n(kit::Find::Stone) > 700 && n(kit::Find::Herb) > 500 && wet == 0, format!("{} twigs, {} stones, {} herbs", n(kit::Find::Twig), n(kit::Find::Stone), n(kit::Find::Herb)));
        // picking up, and no more than he can carry
        w.me().kit.loot = (0..20).map(|i| kit::Loot { x: x0 + (i % 5) as f32, y: y0 + 10.0, what: kit::Find::Twig }).collect();
        w.me().ammo = [0, 1, WRAP, CELL].map(|gun| Ammo { x: x0, y: y0 + 12.0, gun }).to_vec();
        w.me().spare[1] = GUNS[1].most;
        w.tick(none);
        w.ticks(0.5, none);
        // (another may have fallen somewhere else meanwhile)
        let left = w.me().kit.loot.iter().filter(|l| dist(l.x, l.y, x0, y0) < 20.0).count();
        check("gathering as he passes, no key", w.me().kit.twigs == kit::MOST_TWIGS && left == 8, format!("{} twigs of 20", w.me().kit.twigs));
        let s = w.me();
        check("rounds, bandage and battery too, not what he has no room for", s.ammo.len() == 1 && s.ammo[0].gun == 1 && s.bandages == 3 && s.kit.spare == 1, format!("left {:?}, {} bandages, {} spare battery", s.ammo.iter().map(|a| a.gun).collect::<Vec<_>>(), s.bandages, s.kit.spare));
        (s.bandages, s.kit.spare, s.spare) = (3, 0, [5, 0]);
        // crafting: not without the makings
        w.me().kit.loot.clear();
        w.tick(Orders { craft: Some(Craft::Bow), ..none });
        let without = w.me().kit.job.is_none();
        (w.me().kit.herbs, w.me().kit.stones) = (9, 8);
        for c in [Craft::Bow, Craft::Arrow, Craft::Bandage] {
            w.tick(Orders { craft: Some(c), ..none });
            w.ticks(4.5, none);
        }
        let s = w.me();
        check("crafting", without && s.kit.bow && s.kit.arrows == 1 && s.bandages == 4 && s.kit.twigs == 5 && s.kit.herbs == 4 && s.kit.stones == 7, format!("bow {}, arrows {}, bandages {}, left {} twigs {} stones {} herbs", s.kit.bow, s.kit.arrows, s.bandages, s.kit.twigs, s.kit.stones, s.kit.herbs));
        // a fire: cooks and boils only beside it, and pauses if he walks off
        w.weather = Weather::Mild;
        w.tick(Orders { craft: Some(Craft::Fire), ..none });
        w.ticks(2.5, none);
        let s = w.me();
        (s.kit.raw, s.kit.rations, s.kit.dirty, s.kit.flask) = (2, 1, true, 3);
        let lit = s.kit.fires.len();
        w.tick(tap);
        w.ticks(5.0, none);
        let half = w.me().kit.raw;
        w.ticks(4.0, Orders { go: (-1.0, 0.0), ..none });
        w.ticks(8.0, none);
        let away = w.me().kit.raw;
        w.set_down(x0, y0);
        w.ticks(6.5, none);
        let s = w.me();
        check("cooking by the fire", lit == 1 && half == 2 && away == 2 && s.kit.raw == 0 && s.kit.rations == 3 && !s.kit.dirty, format!("fires {lit}; raw at half time {half}, away {away}, then {} raw, {} meals, dirty {}", s.kit.raw, s.kit.rations, s.kit.dirty));
        w.set_down(x0 + 300.0, y0);
        (w.me().kit.raw, w.me().kit.twigs) = (1, 0);
        w.tick(tap);
        w.ticks(12.0, none);
        check("no cooking away from one", w.me().kit.raw == 1, format!("{} raw", w.me().kit.raw));
        // rain puts it out; F leaves the stones
        w.set_down(x0, y0);
        let before = w.me().kit.fires[0].left;
        w.weather = Weather::Monsoon;
        w.ticks(before / 25.0 + 1.0, none);
        let out = w.me().kit.fires[0].left == 0.0;
        w.weather = Weather::Mild;
        w.me().kit.twigs = 3;
        w.me().kit.raw = 0;
        w.tick(tap);
        let again = w.me().kit.fires[0].left > 400.0;
        w.tick(Orders { take_apart: true, ..none });
        let doused = w.me().kit.fires.first().map_or(false, |f| f.left == 0.0);
        check("rain, relighting, putting out", out && again && doused && w.me().kit.twigs == 0, format!("out in the rain {out}, relit {again}, put out {doused}"));
        // three hours at rest by a fire, and three more after he leaves it
        let mut w = World::alone(seed);
        w.me().kit.fires.push(kit::Fire::lit(x0 + 20.0, y0));
        let hour = kit::SNUG_AFTER / 3.0;
        // (dry all the while)
        let wait = |w: &mut World, hours: f32| for _ in 0..(hours * hour / STEP) as usize {
            w.weather = Weather::Mild;
            w.tick(none);
        };
        let plain = (w.me().kit.legs(), w.me().kit.wind());
        wait(&mut w, 2.9);
        let early = w.me().kit.snug.left > 0.0;
        wait(&mut w, 0.2);
        let k = w.me().kit.clone();
        let (legs, wind) = (k.legs() / plain.0, k.wind() / plain.1);
        wait(&mut w, 0.5);
        let kept = w.me().kit.snug.left == kit::SNUG_LASTS;
        w.me().kit.fires.clear();
        wait(&mut w, 2.9);
        let late = w.me().kit.snug.left > 0.0;
        wait(&mut w, 0.2);
        check("well rested", !early && kept && late && w.me().kit.snug.left <= 0.0 && (1.09..1.11).contains(&legs) && wind > 1.2, format!("before 3 h {early}; pace x{legs:.2}, stamina x{wind:.2}; full while by the fire {kept}, 2.9 h after {late}, 3.1 h after {}", w.me().kit.snug.left > 0.0));
        // small plant-eaters keep off a fire
        let mut w = World::alone(seed);
        w.me().kit.fires.push(kit::Fire::lit(x0, y0));
        let ids: Vec<u32> = (0..12).filter_map(|k| w.put_near(DRYO, k as f32 * 0.52, 100.0)).collect();
        w.ticks(25.0, none);
        let far = ids.iter().filter(|&&q| w.get(q).map_or(false, |c| dist(c.x, c.y, x0, y0) > 150.0)).count();
        check("a fire keeps Dryosaurus off", far * 10 >= ids.len() * 8, format!("{far} of {} moved off", ids.len()));
        // food, water and sleep
        let mut w = World::alone(seed);
        let s = w.me();
        (s.kit.food, s.kit.wet, s.kit.rations, s.kit.flask) = (0.2, 0.2, 3, 4);
        w.tick(Orders { eat: true, ..none });
        w.ticks(3.2, none);
        w.tick(Orders { drink: true, ..none });
        w.ticks(2.0, none);
        let s = w.me();
        check("eating and drinking", s.kit.rations == 2 && s.kit.flask == 3 && s.kit.food > 1.1 && (0.6..0.75).contains(&s.kit.wet), format!("food {:.2}, water {:.2}", s.kit.food, s.kit.wet));
        (s.kit.food, s.kit.wet, s.stamina) = (-1.0, -0.9, STAMINA);
        s.kit.owed = 0.0;
        let (legs, wind, shake) = (s.kit.legs(), s.kit.wind(), s.kit.shake());
        check("going without", wind < 0.5 && shake > 2.5 && (0.7..0.8).contains(&legs), format!("sprint x{wind:.2}, shake x{shake:.2}"));
        let mut w = World::alone(seed);
        w.me().kit.owed = 7.0;
        w.tick(Orders { bag: true, ..none });
        let t0 = w.time;
        let slept = w.me().kit.asleep;
        while w.me().kit.asleep && w.time - t0 < 900.0 {
            w.tick(none);
        }
        let hours = (w.time - t0) / 75.0;
        w.me().kit.owed = 5.0;
        w.tick(Orders { bag: true, ..none });
        w.ticks(1.0, none);
        let id = w.me().id;
        let i = w.index[&id];
        w.creatures[i].health -= 5.0;
        w.ticks(0.2, none);
        check("sleep", slept && (6.8..7.2).contains(&hours) && !w.me().kit.asleep, format!("{hours:.1} h until rested; a wound wakes him"));
        // the same in the game's own frames, where the press of B is there for the whole frame
        let mut w = World::alone(seed);
        w.me().kit.owed = 7.0;
        w.spy_frame(&Orders { bag: true, ..none }, STEP, || true);
        let (slept, t0) = (w.me().kit.asleep, w.time);
        let mut frames = 1;
        while w.me().kit.asleep && frames < 20000 {
            w.spy_frame(&none, STEP, || true);
            frames += 1;
        }
        check("sleep, frame by frame", slept && w.time - t0 > 500.0, format!("{:.1} h in {:.0} s of play", (w.time - t0) / 75.0, frames as f32 * STEP));
        // walking wears him out faster than creeping, and that faster than standing
        let mut wore = [0.0; 3];
        for (j, stance) in [Stance::Standing, Stance::Crouched, Stance::Standing].into_iter().enumerate() {
            let mut w = World::alone(seed);
            w.me().stance = stance;
            for t in 0..900 {
                let a = t as f32 * 0.03;
                w.tick(if j < 2 { Orders { go: (a.cos(), a.sin()), ..none } } else { none });
            }
            let k = &w.me().kit;
            wore[j] = (1.0 - k.food) + (1.0 - k.wet) + k.owed;
        }
        check("taking it easy", (0.75..0.85).contains(&(wore[1] / wore[0])) && (0.55..0.65).contains(&(wore[2] / wore[0])), format!("crouched x{:.2}, standing still x{:.2}", wore[1] / wore[0], wore[2] / wore[0]));
        // how long he lasts on nothing
        let mut w = World::alone(seed);
        let (mut dry, mut hungry) = (0.0, 0.0);
        for only_food in [false, true] {
            w.me().kit.food = 1.0;
            w.me().kit.wet = 1.0;
            let id = w.me().id;
            let i = w.index[&id];
            w.creatures[i].health = 100.0;
            let t0 = w.time;
            while w.creatures[w.index[&id]].health > 99.0 && w.time - t0 < 9000.0 {
                if only_food {
                    w.me().kit.wet = 1.0;
                } else {
                    w.me().kit.food = 1.0;
                }
                w.me().kit.owed = 0.0;
                w.tick(none);
            }
            *(if only_food { &mut hungry } else { &mut dry }) = (w.time - t0) / 75.0;
        }
        check("lasting on nothing", (19.0..22.0).contains(&dry) && (19.0..22.0).contains(&hungry), format!("health goes after {dry:.0} h without water, {hungry:.0} h without food"));
        let base_rooms = World::alone(seed);
        // the lamp: its crank, its last half hour, a battery he has found
        let mut w = World::alone(seed);
        let (tap_l, wind) = (Orders { lamp: true, ..none }, Orders { wind: true, ..none });
        w.tick(tap_l);
        let on = w.me().kit.lamp_on;
        let lasts = { let t0 = w.time; while w.me().kit.lamp_on && w.time - t0 < 400.0 { w.tick(none); } (w.time - t0) / 75.0 };
        w.tick(tap_l);
        let stays_off = !w.me().kit.lamp_on;
        w.ticks(10.0, wind);
        let hour = w.me().kit.lamp * kit::LAMP_HOURS;
        w.ticks(3.0, Orders { go: (1.0, 0.0), ..wind });
        let walking = w.me().kit.lamp * kit::LAMP_HOURS;
        w.ticks(30.0, wind);
        let full = w.me().kit.lamp >= 1.0 && !w.me().kit.winding;
        (w.me().kit.lamp, w.me().kit.spare) = (0.0, 1);
        w.tick(tap_l);
        let fresh = w.me().kit.lamp > 0.99 && w.me().kit.lamp_on && w.me().kit.spare == 0;
        check("headlamp and crank", on && stays_off && fresh && full && (2.9..3.1).contains(&lasts) && (0.95..1.05).contains(&hour) && (walking - hour).abs() < 0.02, format!("a full lamp lasts {lasts:.2} h, 10 s of winding give {hour:.2} h, walking {:.2} more, fills up {full}, fresh battery {fresh}", walking - hour));
        // (midnight, in the open: less and less of the light in the last half hour, never more than before it)
        w.time = ((w.time / DAY_SECONDS).ceil() + 0.8) * DAY_SECONDS;
        let mut reach = |lamp: f32| { let mut v: Vec<f32> = Vec::new(); for _ in 0..200 { w.me().kit.lamp = lamp; w.me().kit.lamp_on = true; w.time += 0.05; v.push(w.spy_sight()); } (v.iter().copied().fold(1e9, f32::min), v.iter().copied().fold(0.0, f32::max)) };
        let (whole, half, last) = (reach(0.5), reach(kit::FADES * 0.5), reach(kit::FADES * 0.05));
        check("the lamp fades", whole.1 - whole.0 < 8.0 && half.1 < whole.0 && last.1 < half.1 && last.0 < last.1 - 10.0, format!("sight {:.0} to {:.0}, with a quarter of an hour left {:.0} to {:.0}, at the very end {:.0} to {:.0}", whole.0, whole.1, half.0, half.1, last.0, last.1));
        // the crank's noise: a hungry Carnotaurus 200 off that can't see him, him in the open, in a room with a way out, and shut in
        let rooms = base_rooms.window_rooms();
        let picks: Vec<_> = rooms.iter().step_by((rooms.len() / 24).max(1)).copied().collect();
        let (mut came, mut tries) = ([0; 3], [0; 3]);
        for (i, &(b, r, k, _)) in picks.iter().enumerate() {
            for how in 0..3 {
                let mut w = World::alone(seed);
                w.by_window((b, r, k), how == 1, false);
                if how == 0 {
                    let g = w.creatures[0];
                    let Some(p) = (0..200).map(|j| (j as f32 * 2.4, 150.0 + j as f32 * 6.0)).map(|(a, d)| (g.x + a.cos() * d, g.y + a.sin() * d)).find(|p| !w.indoors(p.0, p.1) && w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) < 0.02) else { continue };
                    w.set_down(p.0, p.1);
                }
                w.rng = Rng::new(i as u64 * 91 + 5);
                let Some(q) = (0..16).find_map(|j| w.put_near(CARN, j as f32 * 0.7, 200.0)) else { continue };
                let at = w.get(q).map(|c| (c.x, c.y)).unwrap();
                tries[how] += 1;
                for _ in 0..(10.0 / STEP) as usize {
                    // (kept where it is, with nothing on its mind and its back to him)
                    let j = w.index[&q];
                    let me = w.creatures[w.index[&w.spy.as_ref().unwrap().id]];
                    let c = &mut w.creatures[j];
                    (c.x, c.y, c.hunger, c.target_id, c.committed_to, c.state) = (at.0, at.1, 50.0, None, None, State::Wandering);
                    c.heading = (at.1 - me.y).atan2(at.0 - me.x);
                    c.heed = Heed::None;
                    let mut s = w.spy.take().unwrap();
                    w.crank(&mut s, &me, &wind, STEP);
                    w.spy = Some(s);
                    w.me().kit.lamp = 0.2;
                    if w.creatures[j].heed == Heed::Meal {
                        came[how] += 1;
                        break;
                    }
                }
            }
        }
        let part = |k: usize| came[k] as f32 / tries[k].max(1) as f32;
        check("the crank is heard", tries.iter().all(|n| *n > 10) && part(0) > 0.75 && part(1) < part(0) && part(2) < 0.1 && part(1) > part(2), format!("winding for 10 s, a hungry Carnotaurus 200 off came: in the open {} of {}, in a room with its doors open {} of {}, shut in {} of {}", came[0], tries[0], came[1], tries[1], came[2], tries[2]));
        // out of a window he sees further than across the room, further still with binoculars, and animals see in no better
        let mut out: Vec<[f32; 2]> = Vec::new();
        for &(b, r, k, _) in &picks {
            let mut w = World::alone(seed);
            w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.25;
            w.by_window((b, r, k), false, false);
            let a = w.me().aim;
            let mut far = |glasses: bool| {
                w.me().tool = if glasses { Tool::Binoculars } else { Tool::Revolver };
                w.me().kit.glasses = glasses;
                w.spy_ray(a, w.spy_sight())
            };
            out.push([far(false), far(true)]);
        }
        let most = |k: usize| out.iter().map(|o| o[k]).fold(0.0, f32::max);
        let clear = |k: usize, d: f32| out.iter().filter(|o| o[k] > d).count();
        check("the view out of a window", (215.0..225.0).contains(&most(0)) && (480.0..492.0).contains(&most(1)) && clear(0, 171.0) * 2 > out.len(), format!("{:.0} at most, {:.0} through binoculars (across a room 170 and 374); further than 170 at {} of {} windows", most(0), most(1), clear(0, 171.0), out.len()));
        // the bow and the machete
        let (mut shot, mut lost, mut giant) = (0, 0.0, 0.0);
        for k in 0..12 {
            let mut w = World::alone(seed);
            let Some(q) = w.put_near(if k % 2 == 0 { DRYO } else { TREX }, k as f32 * 0.52, 120.0) else { continue };
            (w.me().kit.bow, w.me().kit.arrows) = (true, 5);
            let at = w.get(q).map(|c| (c.x, c.y));
            w.ticks(0.6, Orders { tool: Some(Tool::Bow), look: at, ..none });
            let at = w.get(q).map(|c| (c.x, c.y));
            w.tick(Orders { look: at, fire: true, ..none });
            w.ticks(0.3, none);
            shot += (w.me().kit.arrows == 4) as i32;
            let d = w.get(q).map_or(50.0, |c| c.max_health() - c.health);
            if k % 2 == 0 { lost += d } else { giant += d }
        }
        check("bow", shot >= 6 && lost > 60.0 && giant < lost * 0.6 && giant > 0.0, format!("{shot} arrows; {lost:.0} lost by Dryosaurus, {giant:.0} by T. rex"));
        // held back for two seconds and let go it is critical, at twice the damage; let go sooner nothing flies
        let (mut keen, mut plain, mut early, mut n) = (Vec::new(), Vec::new(), 0, 0);
        for k in 0..16 {
            let mut w = World::alone(seed);
            w.rng = Rng::new(k as u64 * 91 + 7);
            let Some(q) = w.put_near(BRACH, k as f32 * 0.4, 90.0) else { continue };
            (w.me().kit.bow, w.me().kit.arrows) = (true, 5);
            n += 1;
            for t in 0..160 {
                let look = w.get(q).map(|c| (c.x, c.y));
                let was = w.get(q).unwrap().health;
                // (one full draw, one let go too soon, one plain shot)
                w.tick(Orders { tool: (t == 0).then_some(Tool::Bow), look, aim: (15..80).contains(&t) || (110..125).contains(&t), fire: t == 145, ..none });
                early += (t == 140 && w.me().kit.arrows != 4) as i32;
                let lost = was - w.get(q).unwrap().health;
                if lost > 5.0 {
                    if t < 105 { keen.push(lost) } else { plain.push(lost) }
                }
            }
        }
        let mid = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) };
        let (hits, a, b) = (keen.len(), mid(&mut keen), mid(&mut plain));
        check("bow drawn and held", early == 0 && hits * 10 >= n * 8 && (1.8..2.2).contains(&(a / b.max(0.1))), format!("{hits} of {n} hit, for {a:.0} against {b:.0}"));
        let mut w = World::alone(seed);
        let q = (0..24).find_map(|a| w.put_near(PSIT, a as f32 * 0.26, 18.0)).unwrap();
        let at = w.get(q).map(|c| (c.x, c.y));
        w.tick(Orders { look: at, machete: true, ..none });
        let cut = w.get(q).map_or(true, |c| c.health < c.max_health() - 30.0);
        w.creatures.retain(|c| c.id != q);
        w.rebuild_index();
        w.carcasses.push(Carcass { x: x0 + 20.0, y: y0, meat: 60.0, max: 60.0, sp: PSIT, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
        w.ticks(1.0, none);
        w.tick(Orders { machete: true, ..none });
        w.ticks(3.3, none);
        check("machete", cut && w.me().kit.raw == 1, format!("wounds {cut}, {} raw meat", w.me().kit.raw));
        // a stroke that lands breaks off a bite on its way, but not one of anything bigger than a Utahraptor
        let mut told = Vec::new();
        let mut right = true;
        for (sp, stops) in [(VELO, true), (DEINO, true), (UTAH, true), (CARN, false), (BARY, false), (TREX, false)] {
            // (how many bites were broken off, and how many of those not struck at landed)
            let (mut n, mut broke, mut bitten, mut unstruck) = (0, 0, 0, 0);
            for k in 0..32 {
                let struck = k % 2 == 0;
                let mut w = World::alone(seed);
                w.rng = Rng::new(k as u64 / 2 * 57 + 11);
                let Some(q) = w.put_near(sp, (k / 2) as f32 * 0.39, 60.0) else { continue };
                let id = w.me().id;
                let i = w.index[&q];
                let c = &mut w.creatures[i];
                (c.hunger, c.target_id, c.committed_to, c.state) = (10.0, Some(id), Some(id), State::Hunting);
                // (only the blow counts here, not what it costs: a Velociraptor would die of it)
                c.health = 1e4;
                let mut begun = None;
                for t in 0..600 {
                    let look = w.get(q).map(|c| (c.x, c.y));
                    if begun.is_none() && w.me().strikes.iter().any(|b| b.0 == q && b.1 > 0.2) {
                        begun = Some(t);
                    }
                    w.tick(Orders { look, machete: struck && begun == Some(t), ..none });
                    if begun.map_or(false, |b| t > b + 24) {
                        break;
                    }
                }
                if begun.is_none() {
                    continue;
                }
                let hurt = w.me().hurt < 1.0;
                if struck {
                    n += 1;
                    broke += w.me().jolted.is_some() as i32;
                    bitten += hurt as i32;
                } else {
                    unstruck += hurt as i32;
                }
            }
            right &= n >= 8 && if stops { broke == n && bitten == 0 && unstruck * 10 >= n * 7 } else { broke == 0 && bitten * 10 >= n * 7 };
            told.push(format!("{} {broke} of {n} broken off, {bitten} landed ({unstruck} when not struck)", SPECIES[sp].name));
        }
        check("a stroke breaks off a bite", right, told.join("; "));
        let (ok, found) = World::arrow_lands(seed);
        check("an arrow landing", ok, found);
        // the noise meter: what each gait and the crank come to, and nothing standing still
        let mut w = World::alone(seed);
        // (the way with the most room to walk)
        let at = (w.me().x, w.me().y);
        let go = (0..8).map(|a| a as f32 * std::f32::consts::FRAC_PI_4).map(|a| (a.cos(), a.sin())).max_by(|a, b| {
            let mut far = |g: (f32, f32)| { w.set_down(at.0, at.1); w.ticks(6.0, Orders { go: g, ..none }); dist(w.me().x, w.me().y, at.0, at.1) };
            far(*a).total_cmp(&far(*b))
        }).map(|g| Orders { go: g, ..none }).unwrap();
        w.set_down(at.0, at.1);
        w.ticks(3.0, none);
        let mut meter = |o: Orders, stance: Stance| { w.me().stance = stance; w.me().stamina = 10.0; w.set_down(at.0, at.1); w.ticks(3.0, o); let loud = w.me().kit.heard(); w.ticks(3.0, none); (loud, w.me().kit.heard()) };
        let said = [meter(Orders { sprint: true, ..go }, Stance::Standing), meter(go, Stance::Standing), meter(go, Stance::Crouched), meter(go, Stance::Prone)];
        w.me().kit.lamp = 0.1;
        w.ticks(1.0, Orders { wind: true, ..none });
        let crank = w.me().kit.heard();
        check("the noise meter", said.iter().zip([380.0, 190.0, 76.0, 28.5]).all(|(q, want)| (q.0 - want).abs() < 1.0 && q.1 == 0.0) && crank == 400.0, format!("running {:.0}, walking {:.0}, crouched {:.0}, crawling {:.0}, winding {crank:.0}; still after each {:?}", said[0].0, said[1].0, said[2].0, said[3].0, said.map(|q| q.1)));
        // the visibility meter: what stance, the dark, the lamp, a thicket and smoke make of it
        let mut w = World::alone(seed);
        let day = (w.time / DAY_SECONDS).floor() * DAY_SECONDS;
        let mut shown = |hour: f32, stance: Stance, lamp: bool| {
            w.time = day + DAY_SECONDS * ((hour - 6.0) / 24.0).rem_euclid(1.0);
            w.weather = Weather::Mild;
            (w.me().stance, w.me().kit.lamp, w.me().kit.lamp_on) = (stance, 1.0, lamp);
            w.ticks(0.5, none);
            // (as he has only just stopped)
            w.me().kit.still = 0.0;
            w.meter_sight();
            w.me().kit.shown
        };
        let (noon, low, flat) = (shown(12.0, Stance::Standing, false), shown(12.0, Stance::Crouched, false), shown(12.0, Stance::Prone, false));
        let (dark, lit) = (shown(1.0, Stance::Standing, false), shown(1.0, Stance::Standing, true));
        // (a real one at 0.8 and 1.3 of that distance, all round)
        let far = { shown(12.0, Stance::Standing, false); w.ticks(2.0, none); w.me().kit.shown };
        let sees = |w: &World, d: f32| {
            let me = *w.get(w.spy.as_ref().unwrap().id).unwrap();
            (0..24).filter(|a| { let a = *a as f32 * 0.2618; let mut q = me; (q.id, q.sp, q.x, q.y) = (u32::MAX, CARN, me.x + a.cos() * d, me.y + a.sin() * d); w.can_see(&q, &me, w.plain_to_see()) }).count()
        };
        let (near_by, beyond) = (sees(&w, far * 0.8), sees(&w, far * 1.3));
        check("a hunter sees as far as the meter says", near_by > 0 && beyond == 0, format!("from {near_by} of 24 sides at 0.8 of it, {beyond} at 1.3"));
        // (rolling, he leaves the cloud's middle: put back there)
        w.tick(Orders { dodge: true, ..none });
        let puffs = w.me().kit.clouds.len();
        w.ticks(0.6, none);
        let s = w.me();
        let rolled = s.kit.clouds.first().map_or(0.0, |q| dist(q.x, q.y, s.x, s.y));
        if let Some((x, y)) = w.me().kit.clouds.first().map(|q| (q.x, q.y)) {
            w.set_down(x, y);
        }
        w.ticks(0.3, none);
        let smoked = w.me().kit.shown;
        check("the visibility meter", (low / noon - 0.6).abs() < 0.02 && (flat / noon - 0.3).abs() < 0.02 && dark < noon * 0.8 && lit > dark * 1.8 && smoked < 1.0, format!("noon {noon:.0}, crouched {low:.0}, lying {flat:.0}, at night {dark:.0}, with the lamp {lit:.0}, in smoke {smoked:.0} ({puffs} cloud, rolled {rolled:.0} from it)"));
        // in rooms with a window: nothing through shut doors and boards, further with the window's glass
        let rooms = w.window_rooms();
        let (mut n, mut less) = (0, 0);
        for q in rooms.iter().take(12) {
            w.by_window((q.0, q.1, q.2), false, false);
            w.me().kit.clouds.clear();
            w.me().stance = Stance::Standing;
            w.ticks(0.3, none);
            let plain = w.plain_to_see() * w.me().seen_still();
            n += 1;
            less += (w.me().kit.shown < plain - 1.0) as i32;
        }
        check("less to see of him indoors", n > 0 && less == n, format!("{less} of {n} rooms"));
        // keeping still*: less far, the more the lower he is, after a second and a half; gone at once when he stirs, and nothing to one after him
        let mut w = World::alone(seed);
        w.at_the_hour(12.0);
        w.weather = Weather::Mild;
        let mut kept = [(0.0f32, 0.0f32, 0.0f32); 3];
        for (k, stance) in [Stance::Standing, Stance::Crouched, Stance::Prone].into_iter().enumerate() {
            w.me().stance = stance;
            w.ticks(0.5, Orders { go: (1.0, 0.0), ..none });
            let at_first = w.me().kit.shown;
            w.ticks(0.7, none);
            let soon = w.me().kit.shown;
            w.ticks(1.5, none);
            kept[k] = (at_first, soon, w.me().kit.shown);
        }
        let as_said = kept.iter().zip([0.85, 0.75, 0.6]).all(|(q, want)| (q.2 / q.0 - want).abs() < 0.02 && q.1 < q.0 && q.1 > q.2 && q.2 >= super::spy::CLOSE);
        let mut ends = Vec::new();
        for (what, o) in [("a step", Orders { go: (1.0, 0.0), ..none }), ("a shot", Orders { fire: true, ..none }), ("a swap", Orders { tool: Some(Tool::Rifle), ..none }), ("getting up", Orders { crouch: true, ..none })] {
            w.me().stance = Stance::Standing;
            w.me().tool = Tool::Revolver;
            w.me().loaded[0] = 5;
            w.ticks(3.0, none);
            let before = w.me().kit.still;
            let looked = { let l = w.me().aim + 1.5; let (x, y) = (w.me().x, w.me().y); w.tick(Orders { look: Some((x + l.cos() * 90.0, y + l.sin() * 90.0)), ..none }); w.me().kit.still > before };
            w.tick(o);
            if before < super::spy::SETTLES || !looked || w.me().kit.still > 0.0 {
                ends.push(what);
            }
        }
        // (a hunter just past where it makes out one keeping still, and the same one once it is after him)
        w.me().stance = Stance::Crouched;
        w.ticks(3.0, none);
        let (id, reach) = (w.me().id, w.plain_to_see() * w.me().seen_still() * 1.15);
        let me = *w.get(id).unwrap();
        let spots = |w: &World, target: Option<u32>| (0..48).filter(|a| { let a = *a as f32 * 0.1309; let mut q = me; (q.id, q.sp, q.x, q.y, q.target_id) = (u32::MAX, CARN, me.x + a.cos() * reach, me.y + a.sin() * reach, target); w.can_see(&q, &me, w.plain_to_see()) }).count();
        let (passing, hunting) = (spots(&w, None), spots(&w, Some(id)));
        check("keeping still", as_said && ends.is_empty() && passing * 4 < hunting && hunting > 0, format!("seen from (moving, after 0.7 s, after 2.2 s) {kept:.0?}; not ended by {ends:?}; at 1.15 of the distance, crouched, it sees him from {passing} of 48 sides, and from {hunting} when it is after him"));
        // smoke stuns for two seconds, giants too, and hides him from all but a nose downwind
        let mut w = World::alone(seed);
        w.wind_now = (1.0, 0.0);
        let q = (0..24).find_map(|a| w.put_near(TREX, a as f32 * 0.26, 90.0)).unwrap();
        w.tick(Orders { dodge: true, ..none });
        let mut stun = 0.0;
        for _ in 0..120 {
            w.tick(none);
            stun += w.is_dazed(q) as i32 as f32 * STEP;
        }
        // (a dodge while it isn't ready is only a dodge; four hours later it goes off again)
        let mut dodge = |w: &mut World| { w.ticks(5.0, none); let (n, t) = (w.me().kit.clouds.len(), w.me().kit.smoke_t); w.tick(Orders { dodge: true, ..none }); (w.me().dodge_t > 0.0, w.me().kit.clouds.len() > n, t / 75.0) };
        let early = dodge(&mut w);
        w.me().kit.smoke_t -= early.2 * 75.0 - 5.5;
        let nearly = dodge(&mut w);
        let again = dodge(&mut w);
        let me = w.creatures[w.index[&w.spy.as_ref().unwrap().id]];
        let (mut up, mut down) = (me, me);
        up.x -= 200.0;
        down.x += 200.0;
        w.me().kit.clouds = vec![kit::Cloud { x: me.x, y: me.y, age: 0.0 }];
        w.wind_now = (1.0, 0.0);
        let hid = (w.smoke_hides(&up, &me), w.smoke_hides(&down, &me));
        check("smoke", (1.8..2.2).contains(&stun) && hid == (true, false) && (early.0, early.1) == (true, false) && (nearly.0, nearly.1) == (true, false) && (again.0, again.1) == (true, true) && (3.4..4.0).contains(&early.2), format!("a T. rex stunned {stun:.1} s; dodged and smoked {early:?}, {nearly:?}, {again:?} (hours to go); hides him upwind {}, downwind {}", hid.0, hid.1));
        // a T. rex's own roar for him: not as it creeps, at once as it charges, and again every 6.5 s for as long as it does
        let mut w = World::alone(seed);
        let q = (0..24).find_map(|a| w.put_near(TREX, a as f32 * 0.26, 260.0)).unwrap();
        let me = w.me().id;
        let mut heard = Vec::new();
        for (state, secs) in [(State::Sneaking, 5.0), (State::Hunting, 5.0), (State::Sneaking, 30.0), (State::Hunting, 5.0), (State::Resting, 70.0), (State::Hunting, 20.0)] {
            for _ in 0..secs as usize {
                let j = w.index[&q];
                (w.creatures[j].state, w.creatures[j].target_id) = (state, Some(me));
                w.time += 1.0;
                w.rex_roars();
            }
            heard.push(w.me().cues.iter().filter(|c| c.name == "trex_roar").count());
        }
        // (and as the game itself runs a hunt)
        let mut w = World::alone(seed);
        let q = (0..24).find_map(|a| w.put_near(TREX, a as f32 * 0.26, 260.0)).unwrap();
        let (me, j) = (w.me().id, w.index[&q]);
        let c = &mut w.creatures[j];
        (c.hunger, c.target_id, c.committed_to, c.state) = (30.0, Some(me), Some(me), State::Hunting);
        let mut live = 0;
        for _ in 0..(6.0 / STEP) as usize {
            w.move_spy(&none, STEP);
            w.step(STEP);
            live += w.me().cues.drain(..).filter(|c| c.name == "trex_roar").count();
        }
        check("the T. rex's roar", heard == [0, 1, 1, 2, 2, 5] && live == 1, format!("heard by then {heard:?}; in a real charge {live}"));
        // panic: how many shots turn a T. rex
        for (g, name) in [(0, "revolver"), (1, "rifle")] {
            let mut turned = Vec::new();
            for k in 0..10 {
                let mut w = World::alone(seed);
                w.rng = Rng::new(k as u64 * 57 + 3);
                let Some(q) = w.put_near(TREX, k as f32 * 0.6, 200.0) else { continue };
                w.me().loaded = [5, 30];
                let i = w.index[&q];
                w.creatures[i].hunger = 20.0;
                let mut shots = 99;
                for t in 0..150 {
                    let look = w.get(q).map(|c| (c.x, c.y));
                    w.tick(Orders { tool: Some([Tool::Revolver, Tool::Rifle][g]), look, fire: t > 14, ..none });
                    if w.get(q).map_or(true, |c| c.state == State::Fleeing) {
                        shots = w.me().shots;
                        break;
                    }
                }
                turned.push(shots);
            }
            turned.sort();
            let mid = turned[turned.len() / 2];
            check(&format!("gunfire shakes a T. rex, {name}"), if g == 0 { (1..=3).contains(&mid) } else { (2..=8).contains(&mid) }, format!("turned after {turned:?} shots"));
        }
        // up a tree and down
        let mut w = World::alone(seed);
        let t = *w.trees.iter().filter(|t| t.r >= kit::CLIMBABLE && !w.indoors(t.x, t.y) && w.terrain.is_land(t.x, t.y)).next().unwrap();
        w.set_down(t.x + 12.0, t.y);
        w.me().kit.loot.clear();
        w.me().aim = 0.0;
        let behind = w.spy_prompt();
        w.me().aim = std::f32::consts::PI;
        check("trees to climb", behind.is_none() && w.spy_prompt().map_or(false, |p| p.contains("Climb")) && w.spy_focus().map_or(false, |f| f.1 == "Climb") && w.trees.iter().any(|t| t.r < kit::CLIMBABLE), format!("with his back to it {behind:?}"));
        let low = w.spy_sight();
        let before = (w.me().kit.food, w.me().kit.wet);
        w.tick(tap);
        w.ticks(4.5, none);
        let up = w.me().kit.aloft();
        let top = (w.me().kit.food, w.me().kit.wet);
        let high = w.spy_sight();
        w.tick(Orders { go: (1.0, 0.0), ..none });
        w.ticks(4.5, none);
        check("climbing a tree", up && high > low * 1.4 && w.me().kit.up.is_none(), format!("sight {low:.0}, up there {high:.0}"));
        let (took, down) = ((before.0 - top.0, before.1 - top.1), (top.0 - w.me().kit.food, top.1 - w.me().kit.wet));
        check("a climb tires", (0.14..0.17).contains(&took.0) && (0.24..0.27).contains(&took.1) && down.0 < 0.01 && down.1 < 0.01, format!("food {:.3}, water {:.3}; coming down {:.3}, {:.3}", took.0, took.1, down.0, down.1));
        // a river: the flask, and the scent washed off
        let mut w = World::alone(seed);
        let deep = w.terrain.water_points.iter().filter(|p| p.permanent && w.terrain.is_land(p.x, p.y)).map(|p| (p.x, p.y)).find(|p| w.drinkable_at(p.0, p.1));
        if let Some(p) = deep {
            w.set_down(p.0, p.1);
            w.me().kit.loot.clear();
            (w.me().kit.flask, w.me().kit.reek) = (1, 200.0);
            w.tick(tap);
            w.ticks(2.3, none);
            let s = w.me();
            check("filling the flask", s.kit.flask == 4 && s.kit.dirty, format!("{} drinks, dirty {}", s.kit.flask, s.kit.dirty));
        }
        let swim = (0..4000).map(|i| ((i % 80) as f32 * 330.0, (i / 80) as f32 * 370.0)).find(|p| w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) > 0.6);
        match swim {
            Some(p) => {
                w.set_down(p.0, p.1);
                w.me().kit.reek = 200.0;
                w.ticks(11.0, none);
                let clean = w.me().kit.reek == 0.0;
                check("machete swimming", w.me().swimming && {
                    let b = (0..16).map(|k| k as f32 * 0.4).find(|b| w.terrain.is_land(p.0 + b.cos() * 14.0, p.1 + b.sin() * 14.0)).unwrap_or(0.0);
                    let q = w.spawn(DEINO, p.0 + b.cos() * 14.0, p.1 + b.sin() * 14.0, 1.0, true, None);
                    w.rebuild_index();
                    let was = w.get(q).unwrap().health;
                    let look = w.get(q).map(|c| (c.x, c.y));
                    w.tick(Orders { look, machete: true, fire: true, ..none });
                    let cut = w.get(q).map_or(true, |c| c.health < was - 20.0);
                    let shots = w.me().shots;
                    w.creatures.retain(|c| c.id != q);
                    w.rebuild_index();
                    cut && shots == 0 && w.me().notes.iter().any(|n| n.0.contains("swimming"))
                }, "a cut, no shot, and told why".into());
                check("swimming washes him", clean, format!("scent gone {clean}"));
            }
            None => println!("     (no deep water to swim in)"),
        }
        // the scent draws hunters down the wind (he lies flat, so that few see him)
        let (mut smelt, mut clean, mut n) = (0, 0, 0);
        for k in 0..40 {
            let mut w = World::alone(seed);
            w.rng = Rng::new(k as u64 * 91 + 3);
            let a = (k / 2) as f32 * 0.31;
            let Some(q) = w.put_near(CARN, a, 240.0) else { continue };
            let i = w.index[&q];
            w.creatures[i].hunger = 60.0;
            w.me().stance = Stance::Prone;
            n += (k % 2 == 0) as i32;
            w.me().kit.raw = (k % 2 == 0) as u32;
            let mut seen = false;
            for _ in 0..240 {
                w.wind_now = (a.cos(), a.sin());
                w.tick(none);
                seen |= w.get(q).map_or(false, |c| c.heed == Heed::Meal);
            }
            if k % 2 == 0 { smelt += seen as i32 } else { clean += seen as i32 }
        }
        check("the smell of raw meat", smelt > clean * 2 && smelt * 2 >= n, format!("{smelt} of {n} came for it, {clean} without"));
        // doors
        let mut w = World::alone(seed);
        let nav = w.nav.clone().unwrap();
        let (mut open, mut shut, mut gone) = (0, 0, 0);
        for o in nav.ruins.buildings.iter().flat_map(|b| &b.openings) {
            if o.breach { gone += 1 } else if o.open { open += 1 } else { shut += 1 }
        }
        let all = (open + shut + gone) as f32;
        check("doors", (0.35..0.62).contains(&(open as f32 / all)) && (0.12..0.35).contains(&(shut as f32 / all)), format!("{:.0}% open, {:.0}% shut, {:.0}% missing", open as f32 / all * 100.0, shut as f32 / all * 100.0, gone as f32 / all * 100.0));
        // a one-roomed house with one way in
        let house = nav.ruins.buildings.iter().enumerate().find(|(_, b)| b.rooms.len() == 1 && b.openings.iter().filter(|o| o.open || o.breach).count() == 1 && b.openings.iter().any(|o| o.breach && o.width <= crate::ruins::DOOR_M) && b.rooms[0].w() > 60.0 && b.rooms[0].h() > 60.0).map(|(b, h)| (b, h.clone()));
        drop(nav);
        let Some((b, h)) = house else {
            println!("     (no such house on this island)");
            println!("{}", if bad == 0 { "ALL OF IT HOLDS".to_string() } else { format!("{bad} FAILED") });
            return;
        };
        let k = h.openings.iter().position(|o| o.breach).unwrap();
        let gate = h.to_world(h.openings[k].x, h.openings[k].y);
        let mid = h.to_world(h.rooms[0].mid().0, h.rooms[0].mid().1);
        let l = dist(gate.0, gate.1, mid.0, mid.1);
        let inside = (gate.0 + (mid.0 - gate.0) / l * 24.0, gate.1 + (mid.1 - gate.1) / l * 24.0);
        let outside = (gate.0 - (mid.0 - gate.0) / l * 26.0, gate.1 - (mid.1 - gate.1) / l * 26.0);
        w.set_down(inside.0, inside.1);
        let face = Orders { look: Some(gate), ..none };
        w.me().kit.twigs = 12;
        w.me().kit.loot.clear();
        w.me().ammo.clear();
        let clear = !w.wall_between(inside.0, inside.1, outside.0, outside.1);
        w.tick(face);
        w.tick(Orders { interact: true, ..face });
        w.ticks(10.3, face);
        let walled = w.wall_between(inside.0, inside.1, outside.0, outside.1);
        w.tick(Orders { hold: true, ..face });
        w.ticks(5.3, face);
        let s = w.me();
        let d = s.kit.doors.last().copied();
        check("barricade", clear && walled && s.kit.twigs == 7 && d.map_or(false, |d| d.strong && d.barricade), format!("open before {clear}, shut after {walled}, {} twigs left, {d:?}", s.kit.twigs));
        // at a window: standing he is noticed, the more so with a small hunter's bigger cousins; low down he isn't
        let nav = w.nav.clone().unwrap();
        let mut found = None;
        'all: for (hb, h) in nav.ruins.buildings.iter().enumerate() {
            for r in 0..h.rooms.len() {
                let m = h.to_world(h.rooms[r].mid().0, h.rooms[r].mid().1);
                for a in 0..48 {
                    let a = a as f32 * 0.131;
                    let p = (m.0 + a.cos() * 130.0, m.1 + a.sin() * 130.0);
                    let v = nav.view_share(p.0, p.1, m.0, m.1);
                    if v > 0.0 && v < 1.0 && nav.room_at(p.0, p.1).is_none() && w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) < 0.1 {
                        found = Some((hb, m, p));
                        break 'all;
                    }
                }
            }
        }
        if let Some((hb, m, p)) = found {
            let mut seen = [0; 4];
            for (j, (sp, stance)) in [(DEINO, Stance::Standing), (DEINO, Stance::Crouched), (DEINO, Stance::Prone), (VELO, Stance::Standing)].into_iter().enumerate() {
                for i in 0..20 {
                    let mut w2 = World::alone(seed);
                    w2.rng = Rng::new(i * 77 + 9);
                    let shut: Vec<(usize, usize)> = nav.ruins.buildings[hb].openings.iter().enumerate().filter(|(_, o)| o.b.is_none()).map(|(k, _)| (hb, k)).collect();
                    w2.set_doors(&shut, false, false);
                    w2.set_down(m.0, m.1);
                    w2.time = (w2.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.25;
                    w2.me().stance = stance;
                    let q = w2.spawn(sp, p.0, p.1, 1.0, true, None);
                    let me = w2.me().id;
                    w2.rebuild_index();
                    for _ in 0..(20.0 / STEP) as usize {
                        // (it stands and looks about)
                        let i = w2.index[&q];
                        (w2.creatures[i].x, w2.creatures[i].y, w2.creatures[i].hunger) = (p.0, p.1, 50.0);
                        w2.tick(none);
                        if w2.get(q).map_or(false, |c| c.target_id == Some(me)) {
                            seen[j] += 1;
                            break;
                        }
                    }
                }
            }
            check("noticed through a window", seen[0] >= 8 && seen[1] < seen[0] && seen[2] == 0 && seen[3] == 0, format!("of 20 in 20 s: standing {}, crouched {}, lying {}, by a Velociraptor {}", seen[0], seen[1], seen[2], seen[3]));
        } else {
            println!("     (no window to stand at)");
        }
        // hunters shut out batter it: a plain one takes four blows, a reinforced one eight
        for strong in [false, true] {
            let mut w2 = World::alone(seed);
            w2.set_down(mid.0, mid.1);
            w2.me().kit.doors = vec![doors::Door { b, k, hits: 0, strong, barricade: true }];
            w2.set_doors(&[(b, k)], false, false);
            let mut ids = Vec::new();
            for j in 0..2 {
                let id = w2.spawn(DEINO, outside.0 + (outside.0 - mid.0) / l * (60.0 + 25.0 * j as f32), outside.1 + (outside.1 - mid.1) / l * (60.0 + 25.0 * j as f32), 1.0, true, None);
                let me = w2.me().id;
                let c = w2.creatures.last_mut().unwrap();
                c.age = c.def().growth_s() * 1.5;
                c.health = c.max_health();
                (c.hunger, c.target_id, c.committed_to, c.state) = (45.0, Some(me), Some(me), State::Hunting);
                c.stats[INT] = 2.0;
                ids.push(id);
            }
            w2.rebuild_index();
            let (mut t, mut worst) = (0.0, 0);
            while t < 60.0 && w2.me().end.is_none() && !w2.nav.as_ref().unwrap().ruins.buildings[b].openings[k].breach {
                w2.tick(none);
                worst = worst.max(w2.me().kit.doors.first().map_or(0, |d| d.hits));
                if std::env::var("ISLA_SHOW").is_ok() && (t * 30.0) as i32 % 90 == 0 {
                    for id in &ids {
                        if let Some(c) = w2.get(*id) {
                            println!("       {t:.0} s {:?} at {:.0} from the door, siege {:.0} hidden {}, target {:?}, batters {:?}", c.state, dist(c.x, c.y, gate.0, gate.1), c.siege.left, c.siege.hidden, c.target_id, w2.batters_at(c.id));
                        }
                    }
                }
                t += STEP;
            }
            let down = w2.nav.as_ref().unwrap().ruins.buildings[b].openings[k].breach;
            println!("     {} barricade, two hungry Deinonychus outside: {} blows, broken {down} after {t:.0} s", if strong { "reinforced" } else { "plain" }, worst + down as u32);
            if !strong {
                check("battering", worst > 0, format!("{worst} blows seen before it gave"));
            }
        }
        // a T. rex breaks it down, can't fit through, and stands over the doorway, even a hungry one
        for hunger in [45.0, 20.0] {
            let mut w2 = World::alone(seed);
            w2.set_down(mid.0, mid.1);
            w2.me().kit.doors = vec![doors::Door { b, k, hits: 0, strong: false, barricade: true }];
            w2.set_doors(&[(b, k)], false, false);
            let id = w2.spawn(TREX, outside.0 + (outside.0 - mid.0) / l * 60.0, outside.1 + (outside.1 - mid.1) / l * 60.0, 1.0, true, None);
            let me = w2.me().id;
            let c = w2.creatures.last_mut().unwrap();
            c.age = c.def().growth_s() * 1.5;
            c.health = c.max_health();
            (c.hunger, c.target_id, c.committed_to, c.state) = (45.0, Some(me), Some(me), State::Hunting);
            (c.stats[INT], c.stats[AGG]) = (2.0, 7.0);
            w2.rebuild_index();
            let (mut t, mut broke, mut stayed, mut far, mut roars, mut cd) = (0.0, None, 0.0, 0.0f32, 0, 0.0f32);
            while t < 120.0 && w2.me().end.is_none() {
                w2.tick(none);
                t += STEP;
                let down = w2.nav.as_ref().unwrap().ruins.buildings[b].openings[k].breach;
                if down && broke.is_none() {
                    broke = Some(t);
                    let j = w2.index[&id];
                    w2.creatures[j].hunger = hunger;
                }
                let Some(c) = w2.get(id) else { break };
                if broke.is_some() {
                    if c.state != State::Besieging {
                        if t - broke.unwrap() > 1.0 {
                            break;
                        }
                        continue;
                    }
                    stayed += STEP;
                    far = far.max(dist(c.x, c.y, gate.0, gate.1));
                    roars += (c.vocal_cd > cd + 1.0) as u32;
                    cd = c.vocal_cd;
                }
            }
            check("standing over a broken door", broke.is_some() && stayed > 30.0 && stayed < 60.0 && far < 160.0 && roars >= 3 && w2.me().end.is_none(), format!("broken after {broke:.0?} s; at hunger {hunger:.0} it stayed {stayed:.0} s, within {far:.0} of the door, and roared {roars} times"));
        }
        let base = World::alone(seed);
        // shut in: one with somewhere to be breaks out, one asleep or at rest stays
        for (what, sp) in [("thirsty", DRYO), ("off somewhere", DRYO), ("running", DRYO), ("hunting outside", DEINO), ("resting", DRYO)] {
            let (mut out, mut doors_down, mut slowest) = (0, 0, 0.0f32);
            for i in 0..10 {
                let mut w2 = base.clone();
                w2.rng = Rng::new(i * 91 + 5);
                w2.set_down(outside.0 + (outside.0 - mid.0) / l * 250.0, outside.1 + (outside.1 - mid.1) / l * 250.0);
                let shut: Vec<(usize, usize)> = w2.nav.as_ref().unwrap().ruins.buildings[b].openings.iter().enumerate().filter(|(_, o)| o.b.is_none()).map(|(k, _)| (b, k)).collect();
                w2.set_doors(&shut, false, false);
                let id = w2.spawn(sp, mid.0, mid.1, 1.0, true, None);
                let me = w2.me().id;
                let c = w2.creatures.last_mut().unwrap();
                c.age = c.def().growth_s() * 1.5;
                c.health = c.max_health();
                (c.hunger, c.thirst, c.fatigue) = (90.0, 90.0, 0.0);
                w2.rebuild_index();
                let mut t = 0.0;
                while t < 60.0 && w2.nav.as_ref().unwrap().room_at(w2.get(id).unwrap().x, w2.get(id).unwrap().y).is_some() {
                    let me_at = (w2.me().x, w2.me().y);
                    let j = w2.index[&id];
                    let c = &mut w2.creatures[j];
                    match what {
                        "thirsty" => c.thirst = c.thirst.min(35.0),
                        "off somewhere" if t == 0.0 => (c.state, c.tx, c.ty) = (State::Wandering, me_at.0, me_at.1),
                        "running" => (c.state, c.flee_t, c.fx, c.fy) = (State::Fleeing, 4.0, mid.0, mid.1),
                        "hunting outside" => (c.hunger, c.target_id, c.committed_to, c.state) = (30.0, Some(me), Some(me), State::Hunting),
                        "resting" => (c.state, c.fatigue) = (State::Resting, 60.0),
                        _ => {}
                    }
                    w2.tick(none);
                    t += STEP;
                    if w2.get(id).is_none() {
                        break;
                    }
                }
                let down = w2.nav.as_ref().unwrap().ruins.buildings[b].openings.iter().zip(&w.nav.as_ref().unwrap().ruins.buildings[b].openings).any(|(n, o)| n.breach && !o.breach);
                doors_down += down as u32;
                if t < 60.0 {
                    out += 1;
                    slowest = slowest.max(t);
                }
            }
            let ok = match what { "resting" => doors_down == 0, "off somewhere" => true, /* (some doors take it longer than others) */ "hunting outside" => doors_down >= 9 && out >= 6, _ => out >= 9 };
            check(&format!("shut in, {what}"), ok, format!("of 10: {doors_down} broke a door, {out} got out in a minute, the slowest in {slowest:.0} s"));
        }
        // opening and shutting
        let nav = w.nav.clone().unwrap();
        let far = nav.ruins.buildings.iter().enumerate().find_map(|(b, h)| h.openings.iter().position(|o| o.open && o.b.is_none() && o.width <= 32.0).map(|k| (b, k)));
        drop(nav);
        if let Some((b, k)) = far {
            let h = w.nav.as_ref().unwrap().ruins.buildings[b].clone();
            let o = h.openings[k];
            let (gate, room) = (h.to_world(o.x, o.y), h.rooms[o.a].mid());
            let m = if o.vertical { h.to_world(o.x + (room.0 - o.x).signum() * 24.0, o.y) } else { h.to_world(o.x, o.y + (room.1 - o.y).signum() * 24.0) };
            w.set_down(m.0, m.1);
            let face = Orders { look: Some(gate), ..none };
            w.tick(face);
            let clock = std::time::Instant::now();
            w.tick(Orders { interact: true, ..face });
            let took = clock.elapsed().as_secs_f32() * 1000.0;
            let shut = !w.nav.as_ref().unwrap().ruins.buildings[b].openings[k].open;
            w.tick(Orders { interact: true, ..face });
            let open = w.nav.as_ref().unwrap().ruins.buildings[b].openings[k].open;
            check("shutting and opening a door", shut && open, format!("shut {shut}, open again {open}; {took:.0} ms"));
        }
        // a dinosaur's nest: food and twigs, and a mother who sees it goes for him
        let mut angry = [0; 2];
        for (j, far) in [80.0, 900.0].into_iter().enumerate() {
            for i in 0..10 {
                let mut w2 = base.clone();
                w2.rng = Rng::new(i * 13 + 3);
                let (x, y) = (w2.me().x, w2.me().y);
                let mother = w2.spawn(PROTO, x + far, y, 1.0, false, None);
                let c = w2.creatures.last_mut().unwrap();
                (c.age, c.heading) = (c.def().growth_s() * 1.5, std::f32::consts::PI);
                let (stats, temper, look) = (c.stats, c.temper, c.look);
                w2.nests.push(Nest { id: 9999, sp: PROTO, x: x + 12.0, y, eggs: 4, timer: 9000.0, mother, father_group: None, m_stats: stats, f_stats: stats, m_temper: temper, f_temper: temper, m_look: look, f_look: look, generation: 1 });
                w2.rebuild_index();
                let me = w2.me().id;
                let (food, twigs) = { let k = &mut w2.me().kit; (k.raw, k.rations, k.twigs) = (0, 0, 0); (k.rations, k.twigs) };
                w2.tick(Orders { take_apart: true, ..none });
                let mut cross = false;
                for _ in 0..(5.3 / STEP) as usize {
                    w2.tick(none);
                    cross |= w2.get(mother).map_or(false, |c| c.irate_at == Some(me));
                }
                angry[j] += cross as u32;
                if i == 0 && j == 1 {
                    let k = w2.spy.as_ref().unwrap().kit.clone();
                    check("a nest with eggs", w2.nests.is_empty() && k.rations == food + 1 && k.twigs == twigs + 3, format!("{} nests left, {} food, {} twigs", w2.nests.len(), k.rations, k.twigs));
                }
            }
        }
        check("the mother", angry[0] >= 7 && angry[1] == 0, format!("angry {} of 10 times beside it, {} far away", angry[0], angry[1]));
        // how animals take his coming close
        let mut said = Vec::new();
        // (on open ground)
        let mut rng = Rng::new(seed as u64 + 5);
        let open = (0..20000).map(|_| (rng.range(1000.0, WORLD_W - 1000.0), rng.range(1000.0, WORLD_H - 1000.0))).find(|p| {
            (0..80).all(|k| {
                let (a, r) = (k as f32 * 0.79, 50.0 + 5.0 * k as f32);
                let q = (p.0 + a.cos() * r, p.1 + a.sin() * r);
                w.terrain.is_land(q.0, q.1) && w.terrain.depth_at(q.0, q.1) <= 0.0 && !w.indoors(q.0, q.1)
            })
        }).unwrap_or((x0, y0));
        let (mut backed, mut turned, mut stood) = (0, 0, 0);
        for sp in [DRYO, PARA, STEG, TRIC, VELO] {
            let (mut off, mut mad) = (0, 0);
            for i in 0..40 {
                let mut w2 = base.clone();
                w2.rng = Rng::new(i * 31 + 7);
                let (x, y) = open;
                w2.set_down(x, y);
                let r = SPECIES[sp].base_radius;
                let id = w2.spawn(sp, x + 45.0 + r, y, 1.0, true, None);
                let c = w2.creatures.last_mut().unwrap();
                (c.age, c.heading, c.hunger, c.thirst) = (c.def().growth_s() * 1.5, std::f32::consts::PI, 85.0, 90.0);
                let me = w2.me().id;
                w2.rebuild_index();
                let mut worst = false;
                for _ in 0..(10.0 / STEP) as usize {
                    w2.tick(none);
                    worst |= w2.get(id).map_or(false, |c| c.irate_at == Some(me) && c.state == State::Vendetta);
                }
                mad += worst as u32;
                off += w2.get(id).map_or(false, |c| dist(c.x, c.y, x, y) > 90.0 + r) as u32;
            }
            said.push(format!("{} {off} drew off, {mad} turned on him", SPECIES[sp].name));
            // (the two that stand their ground are to turn on him, the others to draw off: Jon, 1 Jan 2027)
            if matches!(sp, TRIC | STEG) { stood += mad } else { (backed, turned) = (backed + off, turned + mad) }
        }
        check("standoffish", backed >= 80 && turned <= 24 && stood >= 72, format!("of 40 each, 10 s close by: {}", said.join("; ")));
        // a nest taken apart
        let den = w.colonies.iter().position(|q| q.count > 0.0).unwrap();
        let q = w.colonies[den];
        w.set_down(q.x + 15.0, q.y);
        { let k = &mut w.me().kit; (k.raw, k.rations, k.twigs) = (0, 0, 0); }
        w.tick(Orders { take_apart: true, ..none });
        w.ticks(5.3, none);
        let (food, twigs) = { let k = &w.me().kit; (k.raw + k.rations, k.twigs) };
        check("taking a lair apart", w.colonies[den].count == 0.0 && w.colonies[den].cap == 0.0 && food == 0 && twigs == 3, format!("{:.0} animals left, {food} food, {twigs} twigs", w.colonies[den].count));
        // the stars: a perfect sighting is near, a poor one says so
        w.set_down(x0, y0);
        w.ticks(0.1, none);
        w.weather = Weather::Mild;
        let mut dark = 0;
        for h in 0..24 {
            w.time = ((w.time / DAY_SECONDS).floor() + h as f32 / 24.0) * DAY_SECONDS;
            dark += w.stars_out().is_ok() as i32;
        }
        w.take_fix((0.0, 0.0), 0.0);
        w.take_fix((0.5, 0.2), 0.1);
        let f = w.me().kit.fixes.clone();
        check("stars", (6..14).contains(&dark) && dist(f[0].x, f[0].y, x0, y0) < 1.0 && dist(f[1].x, f[1].y, x0, y0) <= f[1].r, format!("{dark} hours of stars; circles of {:.0} and {:.0}", f[0].r, f[1].r));
        // the helicopter
        let mut air = 0;
        for k in 0..6 {
            let mut w = World::alone(seed * 10 + k);
            w.me().shard.taken = true;
            for _ in 0..30 {
                w.tick(Orders { tool: Some(Tool::Scanner), fire: true, ..none });
            }
            let b = w.me().boat.unwrap();
            let p = w.pickup_at(w.spy.as_ref().unwrap(), b.air).unwrap();
            w.set_down(p.0, p.1);
            w.time = b.comes + 1.0;
            w.ticks(0.2, tap);
            let s = w.spy.as_ref().unwrap();
            if s.end != Some(End::Extracted) {
                check("extraction", false, format!("not taken off by {}", b.name()));
            }
            if b.air {
                air += 1;
                println!("     hilltop {} at height {:.0} (highest {:.0}), {:?}", square(p.0, p.1), w.terrain.height_at(p.0, p.1), (0..4000).map(|i| w.terrain.height_at((i % 80) as f32 * 330.0, (i / 80) as f32 * 370.0)).fold(0.0, f32::max), s.fate);
            }
        }
        check("boat or helicopter", (1..6).contains(&air), format!("{air} of 6 by air"));
        println!("{}", if bad == 0 { "ALL OF IT HOLDS".to_string() } else { format!("{bad} FAILED") });
    }

    /// An arrow landing startles the small and draws the hungry. Each try is also run without the shot, and an animal that does the
    /// same then (it may have noticed the man) doesn't count.
    fn arrow_lands(seed: u32) -> (bool, String) {
        let none = Orders::default();
        let base = World::alone(seed);
        let (mut fled, mut small, mut came, mut big) = (0, 0, 0, 0);
        for k in 0..48 {
            let mut w = base.clone();
            w.rng = Rng::new(k as u64 * 31 + 5);
            let a = k as f32 * 0.131;
            let (Some(p), Some(h)) = (w.put_near(DRYO, a, 240.0), w.put_near(CARN, a + 0.15, 330.0)) else { continue };
            // (it comes down a little short of the Dryosaurus)
            let (x0, y0) = (w.me().x, w.me().y);
            let at = (x0 + a.cos() * 205.0, y0 + a.sin() * 205.0);
            let i = w.index[&h];
            w.creatures[i].hunger = 40.0;
            w.creatures[i].heading = a;
            // (lying flat, or the Carnotaurus sees him and thinks of nothing else)
            (w.me().tool, w.me().kit.bow, w.me().kit.arrows, w.me().stance) = (Tool::Bow, true, 1, Stance::Prone);
            // (`other` is taken off the island first: the one would hunt the other)
            let go = |shoot: bool, other: u32| {
                let mut w = w.clone();
                w.creatures.retain(|c| c.id != other);
                w.rebuild_index();
                w.tick(Orders { look: Some(at), fire: shoot, ..none });
                // (a rock, a wall or an animal in the way stops it short)
                let there = w.me().kit.flights.last().map(|f| dist(f.to.0, f.to.1, at.0, at.1) < 30.0);
                let (mut bolted, mut heeds, mut busy) = (false, false, false);
                for _ in 0..60 {
                    w.tick(none);
                    bolted |= w.get(p).map_or(false, |c| c.state == State::Fleeing);
                    heeds |= w.get(h).map_or(false, |c| c.heed == Heed::Meal && dist(c.heed_at.0, c.heed_at.1, at.0, at.1) < 120.0);
                    busy |= w.get(h).map_or(false, |c| c.target_id.is_some());
                }
                (there, bolted, heeds, busy)
            };
            let (bolts, looks) = (go(true, h), go(true, p));
            if bolts.0 == Some(true) && !go(false, h).1 {
                small += 1;
                fled += bolts.1 as i32;
            }
            let still = go(false, p);
            if looks.0 == Some(true) && !still.2 && !still.3 {
                big += 1;
                came += looks.2 as i32;
            }
        }
        let ok = small > 2 && big > 2 && fled * 4 >= small * 3 && came * 2 >= big;
        (ok, format!("{fled} of {small} Dryosaurus bolted, {came} of {big} Carnotaurus came to look"))
    }

    /// For a picture: three Deinonychus before him.
    pub fn stand_prey(&mut self, way: f32) {
        for (a, d) in [(0.0, 30.0), (-0.75, 28.0), (0.75, 28.0)] {
            self.put_near(DEINO, way + a, d);
        }
    }

    fn put_near(&mut self, sp: usize, a: f32, d: f32) -> Option<u32> {
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x + a.cos() * d, s.y + a.sin() * d);
        if !self.terrain.is_land(x, y) || self.indoors(x, y) {
            return None;
        }
        let id = self.spawn(sp, x, y, 1.0, true, None);
        let c = self.creatures.last_mut().unwrap();
        c.age = c.def().growth_s() * 1.5;
        c.health = c.max_health();
        c.hunger = 90.0;
        c.thirst = 90.0;
        c.fatigue = 0.0;
        self.rebuild_index();
        Some(id)
    }

    fn guns_test(&mut self, part: usize) {
        let seed = self.terrain.seed;
        println!("one rifle shot into the air, an animal 300 away; share that went closer / further by over 60 in 8 s, or turned irate");
        for sp in (0..NSP).filter(|sp| sp % 4 == part) {
            let (mut n, mut nearer, mut further, mut irate) = (0, 0, 0, 0);
            let mut w = World::alone(seed);
            for k in 0..12 {
                let id = w.spy.as_ref().unwrap().id;
                w.creatures.retain(|c| c.id == id);
                w.rebuild_index();
                w.spy.as_mut().unwrap().loaded[1] = 30;
                let a = k as f32 * 0.52;
                let Some(q) = w.put_near(sp, a, 300.0) else { continue };
                n += 1;
                let (sx, sy) = (w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y);
                let mut mad = false;
                for t in 0..240 {
                    w.tick(Orders { tool: Some(Tool::Rifle), look: Some((sx - a.cos() * 100.0, sy - a.sin() * 100.0)), fire: t == 15, ..Default::default() });
                    mad |= w.get(q).map_or(false, |c| c.state == State::Vendetta);
                    let Some(&i) = w.index.get(&id) else { break };
                    w.creatures[i].health = HEALTH;
                    w.spy.as_mut().unwrap().health = HEALTH;
                }
                let d = w.get(q).map_or(300.0, |c| dist(c.x, c.y, sx, sy));
                irate += mad as i32;
                nearer += (d < 240.0) as i32;
                further += (d > 360.0) as i32;
                if w.spy.as_ref().unwrap().end.is_some() {
                    w = World::alone(seed);
                }
            }
            println!("  {:<20} n {n:2}  nearer {nearer:2}  further {further:2}  irate {irate:2}", SPECIES[sp].name);
        }
        if part > 0 {
            return;
        }
        println!("one bullet in the body at 150: what it does next (12 each)");
        for (sp, g) in [(TREX, 0), (TREX, 1), (CARN, 0), (DEINO, 1), (DEINO, 0), (TRIC, 1), (PARA, 1), (ANKY, 0), (BRACH, 1)] {
            let mut tally: std::collections::BTreeMap<String, i32> = Default::default();
            let mut w = World::alone(seed);
            for k in 0..12 {
                let id = w.spy.as_ref().unwrap().id;
                w.creatures.retain(|c| c.id == id);
                w.rebuild_index();
                w.spy.as_mut().unwrap().loaded = [5, 30];
                let Some(q) = w.put_near(sp, k as f32 * 0.52, 150.0) else { continue };
                for t in 0..25 {
                    let look = w.get(q).map(|c| (c.x, c.y));
                    let before = w.spy.as_ref().unwrap().shots;
                    let fire = t > 12 && before == w.spy.as_ref().unwrap().shots && t == 14;
                    w.tick(Orders { tool: Some([Tool::Revolver, Tool::Rifle][g]), look, fire, ..Default::default() });
                }
                let what = w.get(q).map_or("dead".into(), |c| format!("{:?}{}", c.state, if c.health < c.max_health() - 5.0 { "" } else { " (missed)" }));
                *tally.entry(what).or_default() += 1;
                if w.spy.as_ref().unwrap().end.is_some() {
                    w = World::alone(seed);
                }
            }
            println!("  {} at {}: {:?}", GUNS[g].name, SPECIES[sp].name, tally);
        }
    }

    /// Animals other than Triceratops and Stegosaurus that he comes too near (Jon, 2 Jan 2027): the touchy ones warn him, make a mock
    /// charge and then a real one; the peaceful don't, and a hungry hunter hunts him without warning.
    fn standoff_test(seed: u32) {
        let none = Orders::default();
        let mut bad = 0;
        for (sp, agg, hunger, stays, want) in [(ANKY, 7.0, 90.0, 25.0, 3), (TREX, 7.0, 90.0, 25.0, 3), (CARN, 8.0, 90.0, 25.0, 3), (ANKY, 7.0, 90.0, 3.0, 1), (PARA, 2.0, 90.0, 25.0, 0), (BRACH, 9.0, 90.0, 12.0, 0), (TREX, 7.0, 25.0, 6.0, 9)] {
            let mut w = World::alone(seed);
            w.at_the_hour(10.0);
            let (him, x, y) = (w.me().id, w.me().x, w.me().y);
            let (ux, uy) = (0..24).map(|k| (k as f32 * 0.2618).sin_cos()).find(|u| (0..12).all(|i| [-1.0, 1.0].iter().all(|e| { let q = (x + e * u.0 * i as f32 * 60.0, y + e * u.1 * i as f32 * 60.0); w.terrain.is_land(q.0, q.1) && w.terrain.depth_at(q.0, q.1) < 0.1 && !w.view_blocked(x, y, q.0, q.1, 10.0) }))).unwrap_or((1.0, 0.0));
            let mut c = w.new_creature(sp, x, y, 1.0, true, false);
            c.age = c.def().growth_s() * 1.3;
            c.stats = [5.5; 6];
            c.stats[AGG] = agg;
            (c.hunger, c.thirst, c.fatigue, c.sleep_need, c.health) = (hunger, 90.0, 0.0, 0.0, c.max_health());
            (c.x, c.y) = (x + ux * (80.0 + c.radius()), y + uy * (80.0 + c.radius()));
            let (id, at) = (c.id, (c.x, c.y));
            w.creatures.push(c);
            w.rebuild_index();
            let (mut warned, mut mocked, mut charged, mut hunts, mut t) = (None, None, None, None, 0.0);
            while t < stays + 8.0 && charged.is_none() {
                w.tick(if t < stays { none } else { Orders { go: (-ux, -uy), sprint: true, ..none } });
                t += STEP;
                let j = match w.index.get(&id) { Some(&j) => j, None => break };
                let q = w.creatures[j];
                let said = |what: &str| w.spy.as_ref().unwrap().notes.iter().any(|n| n.0.contains(what));
                if said("warns you off") { warned = warned.or(Some(t)) }
                if said("mock charge") { mocked = mocked.or(Some(t)) }
                if q.target_id == Some(him) { hunts = hunts.or(Some(t)) }
                if q.state == State::Vendetta { charged = Some(t) }
                if mocked.is_none() && hunts.is_none() && charged.is_none() {
                    // (held where it was put until then)
                    (w.creatures[j].x, w.creatures[j].y) = at;
                }
            }
            let ok = match want {
                3 => warned.is_some() && mocked > warned && charged > mocked && hunts.is_none(),
                1 => warned.is_some() && mocked.is_none() && charged.is_none(),
                0 => warned.is_none() && mocked.is_none() && charged.is_none(),
                _ => hunts.is_some() && warned.is_none(),
            };
            bad += !ok as u32;
            println!("{} {} (Aggression {agg}, hunger {hunger}), he stays {stays} s: warns at {warned:.1?}, mock charge at {mocked:.1?}, charges at {charged:.1?}, hunts him at {hunts:.1?}; {:.0} health left", if ok { "ok  " } else { "FAIL" }, SPECIES[sp].name, w.me().health);
        }
        println!("{}", if bad == 0 { "ALL RULES HOLD".to_string() } else { format!("{bad} FAILED") });
    }

    fn rules_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, detail: String| {
            bad += !ok as i32;
            println!("{} {what}: {detail}", if ok { "ok  " } else { "FAIL" });
        };
        let none = Orders::default();
        let go = Orders { go: (1.0, 0.0), ..none };
        // how fast each way of moving is, and how far it is seen
        let mut w = World::alone(seed);
        let pace = |w: &mut World, o: Orders| {
            // (the best of three ways, as something may stand in one of them)
            let from = w.spy.as_ref().unwrap().stamina;
            (0..3).fold(0.0f32, |best, k| {
                w.spy.as_mut().unwrap().stamina = from;
                let s = w.spy.as_ref().unwrap();
                let a = (s.x, s.y);
                let (dy, dx) = (k as f32 * 2.1).sin_cos();
                for _ in 0..60 {
                    w.tick(Orders { go: (dx, dy), ..o });
                }
                let s = w.spy.as_ref().unwrap();
                best.max(dist(a.0, a.1, s.x, s.y) / 2.0)
            })
        };
        let walk = pace(&mut w, go);
        let run = pace(&mut w, Orders { sprint: true, ..go });
        w.tick(Orders { crouch: true, ..none });
        let crouch = pace(&mut w, go);
        w.tick(Orders { prone: true, ..none });
        let prone = pace(&mut w, go);
        check("paces", run > walk * 1.5 && walk > crouch * 1.6 && crouch > prone * 1.8, format!("sprint {run:.0}, walk {walk:.0}, crouch {crouch:.0}, prone {prone:.0}"));
        w.tick(Orders { prone: true, ..none });
        let s = w.spy.as_ref().unwrap();
        let a = (s.x, s.y);
        for _ in 0..20 {
            w.tick(go);
        }
        let s = w.spy.as_ref().unwrap();
        check("getting up takes a second", dist(a.0, a.1, s.x, s.y) < 6.0 && s.stance == Stance::Standing, format!("moved {:.1} in 0.7 s", dist(a.0, a.1, s.x, s.y)));
        // sprinting tires him
        let mut w = World::alone(seed);
        let mut t = 0.0;
        while { w.tick(Orders { sprint: true, ..go }); w.spy.as_ref().unwrap().sprinting } && t < 30.0 {
            t += STEP;
        }
        check("sprint", (8.0..11.5).contains(&t), format!("{t:.1} s"));
        // the revolver holds five, and then clicks
        let mut w = World::alone(seed);
        for _ in 0..300 {
            w.tick(Orders { tool: Some(Tool::Revolver), fire: true, look: Some((0.0, 0.0)), ..none });
        }
        let s = w.spy.as_ref().unwrap();
        check("revolver", s.shots == 10 || s.shots == 5 + s.loaded[0].min(5), format!("{} shots in 10 s, {:?} left", s.shots, (s.loaded[0], s.spare[0])));
        // the revolver and the scanner go together: each button puts its own one away again
        let (r, z) = (Tool::Revolver, Tool::Scanner);
        let presses = [(r, z, Tool::Both), (z, r, Tool::Both), (Tool::Both, r, z), (Tool::Both, z, r), (r, r, r), (Tool::Both, Tool::Rifle, Tool::Rifle), (Tool::Rifle, z, z)];
        // and both work: he scans and fires at once, and firing scans nothing
        let mut w = World::alone(seed);
        let (x, y) = { let s = w.spy.as_ref().unwrap(); (s.shard.x, s.shard.y) };
        w.set_down(x, y);
        w.tick(Orders { tool: Some(Tool::Both), ..none });
        for _ in 0..30 {
            w.tick(none);
        }
        w.tick(Orders { fire: true, look: Some((0.0, 0.0)), ..none });
        let (fired, idle) = { let s = w.spy.as_ref().unwrap(); (s.shots, s.scan_t <= 0.0) };
        for _ in 0..30 {
            w.tick(none);
        }
        w.tick(Orders { scan: true, ..none });
        w.tick(Orders { tool: Some(z), ..none }); // (putting the gun away doesn't stop the scan)
        for _ in 0..60 {
            w.tick(none);
        }
        let s = w.spy.as_ref().unwrap();
        check("revolver and scanner together", presses.iter().all(|p| p.0.press(p.1) == p.2) && fired == 1 && idle && s.shard.found, format!("{fired} shot, no scan with it: {idle}, the shard found: {}", s.shard.found));
        // the sea: he wades a little way out from a beach, slower the deeper it gets, and no further; a hunter comes in after him, and out again
        let mut w = World::alone(seed);
        match w.beach() {
            Some(p) => {
                let land = (0..64).map(|k| k as f32 * 0.0982).flat_map(|a| (1..13).map(move |d| (a, d as f32 * 10.0))).filter(|q| w.terrain.is_land(p.0 + q.0.cos() * q.1, p.1 + q.0.sin() * q.1)).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
                let way = (land.cos(), land.sin());
                let inland = (0..60).map(|k| (p.0 + way.0 * k as f32 * 10.0, p.1 + way.1 * k as f32 * 10.0)).find(|q| w.terrain.is_land(q.0, q.1) && w.terrain.sea_depth(q.0, q.1) <= 0.0).unwrap();
                w.set_down(inland.0, inland.1);
                let (mut deepest, mut slowest, mut furthest) = (0.0f32, f32::MAX, 0.0f32);
                for _ in 0..(12.0 / STEP) as usize {
                    let before = (w.me().x, w.me().y);
                    w.tick(Orders { go: (-way.0, -way.1), ..none });
                    let s = (w.me().x, w.me().y);
                    let c = w.creatures[w.index[&w.spy.as_ref().unwrap().id]];
                    deepest = deepest.max(c.depth);
                    if c.depth > 0.2 && dist(before.0, before.1, s.0, s.1) > 0.3 {
                        slowest = slowest.min(c.speed_now);
                    }
                    furthest = furthest.max(dist(s.0, s.1, inland.0, inland.1));
                }
                let dry = !w.me().swimming && w.me().end.is_none();
                check("wading in the sea", deepest > 0.2 && deepest <= 0.41 && slowest < 40.0 && furthest > 50.0 && furthest < 260.0 && dry, format!("{furthest:.0} out, {deepest:.2} deep, down to {slowest:.0} a second"));
                w.set_down(p.0, p.1);
                let id = w.spawn(TREX, p.0 + way.0 * 220.0, p.1 + way.1 * 220.0, 1.0, true, None);
                w.rebuild_index();
                let (mut nearest, mut wet) = (f32::MAX, 0);
                for k in 0..(20.0 / STEP) as usize {
                    if let Some(&j) = w.index.get(&id) {
                        let me = w.me().id;
                        let c = &mut w.creatures[j];
                        c.age = c.def().growth_s() * 1.5;
                        if k % 100 == 0 {
                            (c.hunger, c.thirst, c.fatigue, c.target_id, c.committed_to, c.state) = (45.0, 80.0, 10.0, Some(me), Some(me), State::Hunting);
                        }
                    }
                    if nearest < 45.0 {
                        break;
                    }
                    // (kept whole: a hunter only shadows one who bleeds)
                    w.me().bleeding = 0.0;
                    w.tick(none);
                    let me = (w.me().x, w.me().y);
                    if let Some(c) = w.get(id) {
                        nearest = nearest.min(dist(c.x, c.y, me.0, me.1));
                        wet += !w.terrain.is_land(c.x, c.y) as usize;
                    }
                }
                w.set_down(inland.0 + way.0 * 1500.0, inland.1 + way.1 * 1500.0);
                if let Some(&j) = w.index.get(&id) {
                    (w.creatures[j].target_id, w.creatures[j].irate_at, w.creatures[j].state, w.creatures[j].hunger) = (None, None, State::Wandering, 95.0);
                }
                w.ticks(20.0, none);
                let back = w.get(id).map_or(false, |c| w.terrain.is_land(c.x, c.y));
                check("a hunter wades in after him", nearest < 60.0 && wet > 0 && back, format!("came to {nearest:.0}, {wet} steps in the sea, ashore again {back}"));
            }
            None => println!("     no gentle beach on this island"),
        }
        // the call for the lift: known beforehand, so that he can be asked, and only when it would really go out
        let mut w = World::alone(seed);
        let press = Orders { scan: true, ..none };
        w.me().tool = Tool::Scanner;
        let early = w.would_radio(&press);
        w.me().shard.taken = true;
        let ready = (w.would_radio(&press), w.would_radio(&Orders { fire: true, ..none }), w.would_radio(&none));
        w.me().tool = Tool::Both;
        let both = (w.would_radio(&press), w.would_radio(&Orders { fire: true, ..none }));
        w.tick(press);
        let called = w.me().boat.is_some();
        w.ticks(1.0, none);
        check("asked before the radio call", !early && ready == (true, true, false) && both == (true, false) && called && !w.would_radio(&press), format!("too early {early}, scanner {ready:?}, with the revolver {both:?}, called {called}"));
        // an Ankylosaurus: one bullet in five does nothing, the rest a fifth less
        let mut w = World::alone(seed);
        let q = (0..24).find_map(|a| w.put_near(ANKY, a as f32 * 0.26, 150.0)).unwrap();
        let (mut s, j) = (w.spy.take().unwrap(), w.index[&q]);
        let c = w.creatures[w.index[&s.id]];
        let (mut none_done, mut least, mut most) = (0, f32::MAX, 0.0f32);
        for _ in 0..1000 {
            let full = w.creatures[j].max_health();
            w.creatures[j].health = full;
            w.shoot(&mut s, &c, j, 45.0, 0.0, false, Hit::Bullet);
            let lost = full - w.creatures[j].health;
            if lost == 0.0 {
                none_done += 1;
            } else {
                (least, most) = (least.min(lost), most.max(lost));
            }
        }
        check("bullets on an Ankylosaurus", (160..240).contains(&none_done) && least > 35.9 && most < 36.1, format!("{none_done} of 1000 turned, the rest took {least:.1} to {most:.1} of 45"));
        // a hungry T. rex and a Deinonychus: standing still, a dodge the moment the blow starts, and one as late as a person's
        // (in Jon's first eight recordings his first key came 0.1 to 0.5 s after a blow began)
        for (sp, dodge) in [(TREX, None), (TREX, Some(0.0)), (TREX, Some(0.3)), (TREX, Some(0.45)), (DEINO, Some(0.0)), (DEINO, Some(0.3)), (DEINO, Some(0.45))] {
            let (mut deaths, mut saved, mut hurt, mut n) = (0, 0, 0, 0);
            for k in 0..48 {
                let mut w = World::alone(seed + k % 2);
                w.rng = Rng::new(k as u64 * 57 + 11);
                let Some(q) = w.put_near(sp, k as f32 * 0.52, 120.0) else { continue };
                let id = w.spy.as_ref().unwrap().id;
                {
                    let i = w.index[&q];
                    let c = &mut w.creatures[i];
                    c.hunger = 10.0;
                    c.target_id = Some(id);
                    c.committed_to = Some(id);
                    c.state = State::Hunting;
                }
                n += 1;
                for _ in 0..600 {
                    let now = dodge.map_or(false, |late| w.spy.as_ref().unwrap().strikes.iter().any(|s| s.1 >= late));
                    w.tick(Orders { dodge: now, ..none });
                    let s = w.spy.as_ref().unwrap();
                    if s.dodged < 0.05 {
                        saved += 1;
                        break;
                    }
                    if s.end == Some(End::Dead) {
                        deaths += 1;
                        break;
                    }
                    if dodge.is_some() && s.hurt < 0.05 {
                        hurt += 1;
                        break;
                    }
                }
            }
            let ok = if dodge.is_some() { saved * 2 >= n } else { deaths * 4 >= n * 3 };
            let how = dodge.map_or("standing still".into(), |late| format!("dodging after {late} s"));
            check(&format!("{}, {how}", SPECIES[sp].name), ok, format!("of {n}: {deaths} killed, {hurt} hurt, {saved} blows dodged"));
        }
        // a wound bleeds until bandaged, then heals a little
        let mut w = World::alone(seed);
        let i = w.index[&w.spy.as_ref().unwrap().id];
        w.creatures[i].health = 50.0;
        for _ in 0..300 {
            w.tick(none);
        }
        let bled = w.spy.as_ref().unwrap().health;
        w.tick(Orders { bandage: true, ..none });
        for _ in 0..600 {
            w.tick(none);
        }
        let s = w.spy.as_ref().unwrap();
        check("bleeding and a bandage", (43.0..47.0).contains(&bled) && s.health > bled + 20.0 && s.bandages == 1 && s.bleeding <= 0.0, format!("50, then {bled:.1} after 10 s, then {:.1}, {} bandages left", s.health, s.bandages));
        // nothing done about it, a wound can kill, and it isn't counted among the animals
        let i = w.index[&w.spy.as_ref().unwrap().id];
        w.creatures[i].health = 4.0;
        for _ in 0..400 {
            w.tick(none);
        }
        let s = w.spy.as_ref().unwrap();
        check("bleeding to death", s.end == Some(End::Dead) && w.carcasses.is_empty() && w.creatures.is_empty(), format!("{:?}, {}, {} carcasses", s.end, s.fate, w.carcasses.len()));
        // the boat is missed, and called again
        let mut w = World::alone(seed);
        w.spy.as_mut().unwrap().shard.taken = true;
        let call = Orders { tool: Some(Tool::Scanner), fire: true, ..none };
        for _ in 0..30 {
            w.tick(call);
        }
        let first = w.spy.as_ref().unwrap().boat.map(|b| b.comes - w.time);
        w.time = w.spy.as_ref().unwrap().boat.unwrap().leaves + 1.0;
        w.tick(none);
        let gone = w.spy.as_ref().unwrap().boat.is_none();
        for _ in 0..30 {
            w.tick(call);
        }
        let again = w.spy.as_ref().unwrap().boat.map(|b| b.comes - w.time);
        let near = |a: Option<f32>, b: f32| a.map_or(false, |a| (a - b).abs() < 5.0);
        check("missed boat", gone && near(first, FIRST_LIFT) && near(again, BOAT_COMES_AGAIN), format!("first in {first:?} s, then {again:?} s"));
        // called after the two days, it comes in six hours
        let mut w = World::alone(seed);
        w.spy.as_mut().unwrap().shard.taken = true;
        w.time += FIRST_LIFT + 60.0;
        w.ticks(1.0, call);
        let late = w.spy.as_ref().unwrap().boat.map(|b| b.comes - w.time);
        check("a late call", near(late, BOAT_COMES), format!("in {late:?} s"));
        // five shards, one after another: each in another building, in a room he can get to, with more rooms as they go, and
        // not next door; no lift before he has them all, and what he knew of the last is forgotten
        let (mut fine, mut rooms, mut gaps) = (true, vec![0.0; SHARDS], Vec::new());
        const TRIES: u32 = 8;
        for k in 0..TRIES {
            let mut w = World::alone(seed + k);
            let nav = w.nav.clone().unwrap();
            for j in 0..SHARDS {
                let s = w.spy.as_mut().unwrap();
                let q = s.shard;
                fine &= !q.taken && !q.found && !s.secured.contains(&q.room.0) && nav.room_at(q.x, q.y) == Some(q.room) && nav.fits[q.room.0][q.room.1] >= 7.0 && s.scanned.is_empty();
                rooms[j] += nav.ruins.buildings[q.room.0].rooms.len() as f32 / TRIES as f32;
                s.shard.found = true;
                s.scanned.push((0, 0));
                let i = w.index[&w.spy.as_ref().unwrap().id];
                (w.creatures[i].x, w.creatures[i].y) = (q.x, q.y);
                w.tick(Orders { interact: true, ..none });
                let s = w.spy.as_ref().unwrap();
                fine &= s.secured.len() == j + 1 && s.shard.taken == (j + 1 == SHARDS);
                if j + 1 < SHARDS {
                    gaps.push(dist(q.x, q.y, s.shard.x, s.shard.y) as i32);
                }
            }
            w.ticks(1.0, call);
            fine &= w.spy.as_ref().unwrap().boat.is_some();
        }
        // most journeys go onward: few of the later shards lie by one of the earlier ones
        let (mut backs, mut legs, mut size) = (0, 0, [0.0; SHARDS]);
        for k in 0..12 {
            let mut w = World::alone(seed + k % 6);
            for j in 0..20 {
                w.rng = Rng::new(k as u64 * 977 + j * 31 + 5);
                let q = w.me().shard;
                let (mut had, mut path) = (vec![q.room.0], vec![(q.x, q.y)]);
                while had.len() < SHARDS {
                    let n = w.next_shard(&had, 8.0, path.last().copied()).unwrap();
                    size[had.len()] += w.nav.as_ref().unwrap().ruins.buildings[n.room.0].rooms.len() as f32 / 240.0;
                    if had.len() >= 2 {
                        legs += 1;
                        backs += path[..path.len() - 1].iter().any(|p| dist(p.0, p.1, n.x, n.y) < 2500.0) as i32;
                    }
                    had.push(n.room.0);
                    path.push((n.x, n.y));
                }
            }
        }
        check("a journey onward", backs * 5 < legs && backs > 0, format!("{backs} of {legs} later shards back by an earlier one; rooms {size:.1?}"));
        gaps.sort();
        check("five shards", fine && rooms.windows(2).all(|r| r[1] > r[0] - 0.6) && gaps[gaps.len() / 2] > 3000, format!("rooms in their buildings {rooms:.1?}; next one {} to {} away, {} in the middle", gaps[0], gaps[gaps.len() - 1], gaps[gaps.len() / 2]));
        // rooms have rounds (a sixth or so) and bandages (a twelfth) lying on the floor, where he can pick them up
        let mut w = World::alone(seed);
        let nav = w.nav.clone().unwrap();
        let rooms: usize = nav.fits.iter().map(|f| f.iter().filter(|r| **r >= 9.0).count()).sum();
        let finds: Vec<Ammo> = w.me().ammo.iter().copied().filter(|a| nav.room_at(a.x, a.y).is_some()).collect();
        let of = |g: usize| finds.iter().filter(|a| a.gun == g).count();
        let (wraps, cells) = (of(WRAP), of(CELL));
        let rounds = finds.len() - wraps - cells;
        let mut took = 0;
        for a in finds.iter().take(30) {
            w.set_down(a.x, a.y);
            let s = w.me();
            (s.spare, s.bandages, s.kit.spare) = ([0, 0], 0, 0);
            w.tick(Orders { interact: true, ..none });
            let s = w.me();
            took += (s.spare != [0, 0] || s.bandages == 1 || s.kit.spare == 1) as usize;
        }
        check("finds in rooms", rooms > 60 && (rooms / 10..rooms / 3).contains(&rounds) && (rooms / 25..rooms / 6).contains(&wraps) && (rooms / 70..rooms / 12).contains(&cells) && took == finds.len().min(30), format!("{rooms} rooms: rounds in {rounds}, a bandage in {wraps}, a battery in {cells}; {took} of {} picked up", finds.len().min(30)));
        // indoors: he slides along walls without catching on them, and goes through a door he doesn't meet square
        let mut w = World::alone(seed);
        // (at a fast screen's pace, as short steps catch where long ones don't)
        const FINE: f32 = 1.0 / 120.0;
        let tick = |w: &mut World, o: Orders| { w.move_spy(&o, FINE); w.step(FINE); w.after_spy_step(); };
        let nav = w.nav.clone().unwrap();
        let (mut slid, mut stuck, mut through, mut doors) = (0, 0, 0, 0);
        for h in nav.ruins.buildings.iter().step_by(2).take(40) {
            let put = |w: &mut World, x: f32, y: f32| {
                let i = w.index[&w.spy.as_ref().unwrap().id];
                (w.creatures[i].x, w.creatures[i].y, w.creatures[i].vx, w.creatures[i].vy) = (x, y, 0.0, 0.0);
                // (hunger and want of sleep would slow him)
                let k = &mut w.spy.as_mut().unwrap().kit;
                (k.food, k.wet, k.owed) = (1.0, 1.0, 0.0);
            };
            let r = &h.rooms[0];
            for k in 0..8 {
                let m = h.to_world((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5);
                put(&mut w, m.0, m.1);
                tick(&mut w, none);
                // (slantwise at a wall, 35 degrees off it)
                let a = h.angle + (k / 2) as f32 * std::f32::consts::FRAC_PI_2 + if k % 2 == 0 { 0.61 } else { -0.61 };
                let o = Orders { go: (a.cos(), a.sin()), ..none };
                let mut last = (m.0, m.1);
                for t in 0..360 {
                    tick(&mut w, o);
                    let s = w.spy.as_ref().unwrap();
                    let v = dist(last.0, last.1, s.x, s.y) / FINE;
                    last = (s.x, s.y);
                    let (u, q) = h.to_local(s.x, s.y);
                    let corner = [r.x0, r.x1].iter().any(|x| (u - x).abs() < 14.0) && [r.y0, r.y1].iter().any(|y| (q - y).abs() < 14.0);
                    if t > 40 && corner {
                        break;
                    }
                    if t > 40 {
                        slid += 1;
                        stuck += (v < 24.0) as i32;
                    }
                }
            }
            for o in h.openings.iter().filter(|o| (o.open || o.breach) && o.width < 40.0) {
                for (side, off) in [(-1.0f32, -0.35f32), (1.0, 0.35)] {
                    let at = |d: f32, u: f32| if o.vertical { h.to_world(o.x + d, o.y + u) } else { h.to_world(o.x + u, o.y + d) };
                    let (p, q) = (at(side * 20.0, off * o.width), at(-side * 20.0, off * o.width));
                    put(&mut w, p.0, p.1);
                    tick(&mut w, none);
                    let l = dist(p.0, p.1, q.0, q.1);
                    for _ in 0..180 {
                        tick(&mut w, Orders { go: ((q.0 - p.0) / l, (q.1 - p.1) / l), ..none });
                    }
                    let s = w.spy.as_ref().unwrap();
                    let d = h.to_local(s.x, s.y);
                    doors += 1;
                    through += (if o.vertical { (d.0 - o.x) * -side } else { (d.1 - o.y) * -side } > 8.0) as i32;
                }
            }
        }
        check("moving indoors", stuck * 20 < slid && through * 20 > doors * 18, format!("caught on a wall {stuck} of {slid} steps; through {through} of {doors} doors met off centre"));
        // an animal he has seen stays in his mind for five seconds after he turns away
        let mut w = World::alone(seed);
        if let Some(q) = w.put_near(BRACH, 0.0, 200.0) {
            let at = w.get(q).map(|c| (c.x, c.y));
            let me = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let away = at.map(|a| (me.0 * 2.0 - a.0, me.1 * 2.0 - a.1));
            let knows = |w: &World| w.spy.as_ref().unwrap().recalls(q, w.time);
            let before = knows(&w);
            w.ticks(0.5, Orders { look: at, ..none });
            let sees = knows(&w);
            w.ticks(4.5, Orders { look: away, ..none });
            let still = knows(&w);
            w.ticks(1.0, Orders { look: away, ..none });
            check("seen a moment ago", !before && sees && still && !knows(&w), format!("before {before}, looking {sees}, 4.5 s after {still}, 5.5 s after {}", knows(&w)));
        }
        let mut w = World::alone(seed);
        // a door shut and opened again leaves the ground plan as it was, and shutting it costs no more than a moment
        let was = w.nav.as_ref().unwrap().plan_sum();
        let which: Vec<(usize, usize, bool, bool)> = nav.ruins.buildings.iter().enumerate().flat_map(|(b, h)| h.openings.iter().enumerate().map(move |(k, o)| (b, k, o.open, o.breach))).step_by(37).take(12).collect();
        drop(nav);
        let (mut same, mut ms) = (true, 0.0f32);
        for &(b, k, open, breach) in &which {
            let t = std::time::Instant::now();
            w.set_door(b, k, false, false);
            ms = ms.max(t.elapsed().as_secs_f32() * 1000.0);
            let quick = w.nav.as_ref().unwrap().plan_sum();
            w.set_doors(&[(b, k), (b, k)], false, false);
            same &= quick == w.nav.as_ref().unwrap().plan_sum();
            w.set_door(b, k, open, breach);
            same &= w.nav.as_ref().unwrap().plan_sum() == was;
        }
        check("ground plan at a door", same, format!("{} doors, {ms:.1} ms at most", which.len()));
        // the second ways of firing: an aimed rifle shot is sure to be critical, and takes two seconds each time; fanning
        // the revolver takes one, empties it, and hits with about two in five
        let (mut aimed, mut hits, mut early) = (0, 0, 0);
        for k in 0..12 {
            let mut w = World::alone(seed);
            let Some(q) = w.put_near(BRACH, k as f32 * 0.52, 200.0) else { continue };
            for t in 0..90 {
                let look = w.get(q).map(|c| (c.x, c.y));
                w.tick(Orders { tool: Some(Tool::Rifle), look, aim: t > 15 && t < 80, ..none });
                early += (t < 70 && w.spy.as_ref().unwrap().shots > 0) as i32;
            }
            let s = w.spy.as_ref().unwrap();
            let lost = w.get(q).map_or(1e9, |c| c.max_health() - c.health);
            aimed += (s.shots == 1) as i32;
            hits += (lost > 120.0) as i32;
        }
        check("aimed rifle shot", aimed >= 6 && early == 0 && hits * 10 >= aimed * 8, format!("{aimed} fired on letting go, none before two seconds; {hits} critical hits"));
        // changing weapon, a bandage or lowering the gun gives a ready shot up: nothing goes off then or when the button is let go
        let mut quiet = true;
        let mut rang = 0;
        for how in 0..5 {
            let mut w = World::alone(seed);
            for t in 0..100 {
                let mut o = Orders { tool: (t == 0).then_some(Tool::Rifle), aim: t < 85, ..none };
                if t == 80 {
                    quiet &= w.spy.as_ref().unwrap().aimed >= STEADY;
                    w.spy.as_mut().unwrap().bleeding = 5.0;
                    match how {
                        0 => o.tool = Some(Tool::Scanner),
                        1 => o.tool = Some(Tool::Revolver),
                        2 => o.tool = Some(Tool::Bow),
                        3 => o.bandage = true,
                        _ => o.lower = true,
                    }
                }
                w.move_spy(&o, STEP); // (tick would throw the sounds away)
                w.step(STEP);
                w.after_spy_step();
                let s = w.spy.as_mut().unwrap();
                rang += s.cues.iter().filter(|c| c.name == "rifle_ready").count();
                s.cues.clear();
                quiet &= t != 80 || s.aimed < 0.1;
            }
            w.ticks(4.0, none);
            quiet &= w.spy.as_mut().unwrap().shots == 0;
        }
        check("cancelled aimed shot", quiet && rang == 5, format!("no shot in 5 ways of cancelling; the ready sound {rang} times"));
        let (mut shots, mut struck, mut crits, mut first) = (0, 0, 0, 1e9f32);
        for k in 0..60 {
            let mut w = World::alone(seed + k % 2);
            let Some(q) = w.put_near(BRACH, k as f32 * 0.31, 90.0) else { continue };
            let mut was = w.get(q).unwrap().health;
            for t in 0..75 {
                let look = w.get(q).map(|c| (c.x, c.y));
                if t == 40 {
                    // (each try with luck of its own: the island's first steps bring the generators of like islands together)
                    w.rng = Rng::new(k as u64 * 77 + 9);
                }
                w.tick(Orders { tool: Some(Tool::Revolver), look, aim: t > 15, ..none });
                let now = w.get(q).map_or(was, |c| c.health);
                let i = w.index.get(&q).copied();
                struck += (was - now > 60.0) as i32;
                crits += (was - now > 250.0) as i32;
                if let Some(i) = i {
                    let m = w.creatures[i].max_health();
                    w.creatures[i].health = m;
                    was = m;
                }
                if w.spy.as_ref().unwrap().shots > 0 {
                    first = first.min((t - 16) as f32 * STEP);
                }
            }
            let s = w.spy.as_ref().unwrap();
            shots += s.shots as i32;
        }
        let (hit, crit) = (struck as f32 / shots.max(1) as f32, crits as f32 / struck.max(1) as f32);
        check("fanning the revolver", shots > 150 && (0.75..0.9).contains(&first) && (0.3..0.55).contains(&hit) && (0.18..0.42).contains(&crit), format!("{shots} shots, the first after {first:.2} s; {:.0}% hit, {:.0}% of those critical", hit * 100.0, crit * 100.0));
        // three shots or more daze what is near, a giant too, and two don't
        let mut stood = [0.0f32; 2];
        for (k, load) in [(0, 2), (1, 3)] {
            let mut w = World::alone(seed);
            let q = (0..24).find_map(|a| w.put_near(TREX, a as f32 * 0.26, 180.0)).unwrap();
            w.spy.as_mut().unwrap().loaded[0] = load;
            for t in 0..120 {
                let look = w.get(q).map(|c| (2.0 * w.spy.as_ref().unwrap().x - c.x, 2.0 * w.spy.as_ref().unwrap().y - c.y));
                w.tick(Orders { tool: Some(Tool::Revolver), look, aim: t > 15 && t < 60, ..none });
                stood[k] += w.is_dazed(q) as i32 as f32 * STEP;
            }
        }
        check("dazed by a burst", stood[0] == 0.0 && (0.7..0.9).contains(&stood[1]), format!("after 2 shots {:.2} s, after 3 {:.2} s", stood[0], stood[1]));
        // the injuries a critical hit leaves
        let mut w = World::alone(seed);
        let q0 = w.new_creature(TREX, 0.0, 0.0, 1.0, true, false);
        let mut n = [0; 4];
        for _ in 0..4000 {
            let mut q = q0;
            (q.wound_minor, q.wound_serious, q.broken_leg, q.eyes_lost) = (0.0, 0.0, 0.0, 0);
            w.crit_injury(&mut q, By::Bullet);
            n[if q.eyes_lost > 0 { 3 } else if q.broken_leg > 0.0 { 2 } else if q.wound_serious > 0.0 { 1 } else { 0 }] += 1;
        }
        check("critical injuries", (2900..3100).contains(&n[0]) && n[3] > 100 && n[2] > 180, format!("of 4000: {} minor, {} serious, {} broken legs, {} lost eyes", n[0], n[1], n[2], n[3]));
        // a pack after him calls in those near him, and not one far across the island
        let mut w = World::alone(seed);
        let me = w.me().id;
        let (x, y) = (w.me().x, w.me().y);
        let near = (0..400).map(|k| { let (a, d) = (k as f32 * 0.7, 200.0 + k as f32 * 0.5); (x + a.cos() * d, y + a.sin() * d) }).find(|p| w.terrain.is_land(p.0, p.1) && !w.indoors(p.0, p.1) && !w.wall_between(p.0, p.1, x, y)).unwrap();
        let far = (0..400).map(|k| { let (a, d) = (k as f32 * 0.7, 2000.0 + k as f32 * 2.0); (x + a.cos() * d, y + a.sin() * d) }).find(|p| w.terrain.is_land(p.0, p.1)).unwrap();
        let g = w.new_group(VELO, x, y);
        w.groups.last_mut().unwrap().count = 4;
        // (three near him, so that the middle of the pack is not far off)
        let pack = [near, near, near, far].map(|(x, y)| {
            let id = w.spawn(VELO, x, y, 1.0, true, Some(g));
            let c = w.creatures.last_mut().unwrap();
            c.age = c.def().growth_s() * 1.5;
            (c.hunger, c.thirst, c.fatigue, c.sleep_need) = (50.0, 80.0, 10.0, 0.0);
            id
        });
        w.rebuild_index();
        let mut came = [0; 4];
        for _ in 0..120 {
            if let Some(q) = w.groups.iter_mut().find(|q| q.id == g) {
                q.hunt_target = Some(me);
            }
            w.tick(none);
            for (n, id) in came.iter_mut().zip(pack) {
                *n += w.get(id).map_or(false, |q| q.target_id == Some(me)) as u32;
            }
        }
        check("a pack's call", came[0] > 0 && came[3] == 0, format!("a near one after him for {} steps of 120, the far one for {}", came[0], came[3]));
        // knocked into deep water, he gets out
        let mut w = World::alone(seed);
        let berth = w.berth().unwrap();
        let i = w.index[&w.spy.as_ref().unwrap().id];
        (w.creatures[i].x, w.creatures[i].y) = berth.1;
        for _ in 0..30 {
            w.tick(none);
        }
        let s = w.spy.as_ref().unwrap();
        check("off the pier", w.footing(s.x, s.y), format!("{:.0} from where he went in", dist(s.x, s.y, berth.1 .0, berth.1 .1)));
        // rounds lie about sparsely, and not where he can't get at them
        let mut w = World::new(seed);
        w.land_spy();
        let s = w.spy.as_ref().unwrap();
        let towns = w.nav.as_ref().unwrap().ruins.settlements.len();
        check("rounds lying about", (8..60).contains(&s.ammo.iter().filter(|a| w.nav.as_ref().unwrap().room_at(a.x, a.y).is_none()).count()) && s.ammo.iter().all(|a| w.terrain.is_land(a.x, a.y)), format!("{} finds round {towns} settlements and the lone shacks", s.ammo.len()));
        // a Triceratops or a Stegosaurus he comes too near warns him off, and charges if he stays (Jon, 1 Jan 2027)
        for sp in [TRIC, STEG] {
            for (what, off, agg, young, stays) in [("far off", 190.0, 5.5, false, 20.0), ("passing by", 110.0, 5.5, false, 1.5), ("near", 110.0, 5.5, false, 20.0), ("crowding it", 40.0, 5.5, false, 20.0), ("a placid one", 110.0, 2.0, false, 20.0), ("a fierce one", 110.0, 9.0, false, 20.0), ("with young", 160.0, 5.5, true, 20.0)] {
                let mut w = World::alone(seed);
                w.at_the_hour(10.0);
                let him = w.me().id;
                let (x, y) = (w.me().x, w.me().y);
                let (ux, uy) = (0..24).map(|k| (k as f32 * 0.2618).sin_cos()).find(|u| (0..12).all(|i| [-1.0, 1.0].iter().all(|e| { let q = (x + e * u.0 * i as f32 * 60.0, y + e * u.1 * i as f32 * 60.0); w.terrain.is_land(q.0, q.1) && w.terrain.depth_at(q.0, q.1) < 0.1 && !w.view_blocked(x, y, q.0, q.1, 10.0) }))).unwrap_or((1.0, 0.0));
                let mut c = w.new_creature(sp, x, y, 1.0, true, false);
                c.age = c.def().growth_s() * 1.3;
                c.stats = [5.5; 6];
                c.stats[AGG] = agg;
                (c.hunger, c.thirst, c.fatigue, c.health) = (90.0, 90.0, 0.0, c.max_health());
                (c.x, c.y) = (x + ux * (off + c.radius()), y + uy * (off + c.radius()));
                let (id, at) = (c.id, (c.x, c.y));
                w.creatures.push(c);
                if young {
                    let mut k = w.new_creature(sp, at.0 + ux * 60.0, at.1 + uy * 60.0, 0.3, true, false);
                    (k.born, k.age) = (true, k.def().growth_s() * 0.2);
                    (k.hunger, k.thirst) = (90.0, 90.0);
                    w.creatures.push(k);
                }
                w.rebuild_index();
                let (mut warned, mut charged, mut hurt, mut ends, mut t) = (None, None, 0.0, None, 0.0);
                let health = w.me().health;
                while t < if charged.is_some() && ends.is_none() { 40.0 } else { stays + 1.0 } {
                    // (he stays so long, or until it comes at him, and then walks straight away from it, running at first)
                    let away = t >= stays || charged.is_some();
                    let run = charged.map_or(false, |a: f32| t - a < 4.0);
                    w.tick(if away { Orders { go: (-ux, -uy), sprint: run, ..none } } else { none });
                    t += STEP;
                    let Some(q) = w.get(id).copied() else { break };
                    if !away && charged.is_none() && warned.is_none() {
                        // (it is held where it was put: what it does of its own accord meanwhile isn't asked here)
                        let j = w.index[&id];
                        (w.creatures[j].x, w.creatures[j].y) = at;
                    }
                    if q.state == State::Defending && warned.is_none() { warned = Some(t) }
                    if q.state == State::Vendetta && q.irate_at == Some(him) && charged.is_none() { charged = Some(t) }
                    if charged.is_some() && q.state != State::Vendetta && ends.is_none() { ends = Some(t) }
                    hurt = health - w.me().health;
                }
                let ok = match what {
                    "far off" => warned.is_none() && charged.is_none(),
                    "passing by" => warned.is_some() && charged.is_none(),
                    _ => warned.is_some() && charged.is_some() && charged > warned && ends.is_some(),
                };
                check("warned off", ok, format!("{} {what} ({off} off): warns at {warned:.1?} s, charges at {charged:.1?}, lets him be at {ends:.1?}; running and then walking away he loses {hurt:.0} health", SPECIES[sp].name));
            }
        }
        // unseen from behind, and by what lies in cover less than by what stands
        let mut w = World::alone(seed);
        let (x, y) = { let s = w.spy.as_ref().unwrap(); (s.x, s.y) };
        w.tick(Orders { look: Some((x + 100.0, y)), ..none });
        check("sight cone", w.spy_sees(x + 60.0, y, 8.0) && !w.spy_sees(x - 120.0, y, 8.0) && !w.spy_sees(x + 5000.0, y, 8.0), "ahead yes, behind no, far off no".into());
        println!("{}", if bad == 0 { "ALL RULES HOLD".to_string() } else { format!("{bad} FAILED") });
    }
}

/// How long he waits on the pier for the boat, at most.
const BOARD_WAIT: f32 = FIRST_LIFT + BOAT_COMES_AGAIN;
