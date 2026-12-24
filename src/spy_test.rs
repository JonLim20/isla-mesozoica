// Checks of The Spy's Tale on a real island (ISLA_SEED), without a window: `--spy-test walk|run|guns|rules`.
// (guns takes a quarter of the species at a time: ISLA_PART=0-3.)
//   walk   he goes on foot from the landing to the shard, scans room after room, radios, and boards the boat; nothing can kill him
//   run    the same with the island as dangerous as it is, played by a simple-minded stand-in (what became of him, and when)
//   guns   what shots do to the animals around, and which way each kind goes
//   rules  dodging, bleeding, bandages, stances, getting up, ammunition, a missed boat, and death
use super::spy::*;
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const STEP: f32 = 1.0 / 30.0;

impl World {
    fn tick(&mut self, o: Orders) {
        self.move_spy(&o, STEP);
        self.step(STEP);
        self.after_spy_step();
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
                let c = cost[k(p)] + (dx as f32).hypot(dy as f32) * (1.0 + 2.5 * self.terrain.depth_at(x, y));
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
        let (mut k, mut stuck, mut last) = (0, 0.0, here);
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
            }
            self.tick(o);
            // (ISLA_SHOW=1: where he is every minute, and what is after him)
            if show && (self.time / 60.0) as i32 != ((self.time - STEP) / 60.0) as i32 {
                let s = self.spy.as_ref().unwrap();
                let after: Vec<_> = self.creatures.iter().filter(|q| q.target_id == Some(s.id) || q.irate_at == Some(s.id)).map(|q| (q.id, q.def().name, dist(q.x, q.y, s.x, s.y) as i32, q.state, q.committed_to == Some(s.id), q.health as i32)).collect();
                println!("    {:.0} min at {:.0},{:.0} rounds {:?} {after:?}", self.time / 60.0, s.x, s.y, (s.ammo_for(0), s.ammo_for(1)));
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

    fn whole_run(&mut self, safe: bool) -> &'static str {
        let t0 = self.time;
        let shard = self.spy.as_ref().unwrap().shard;
        let nav = self.nav.clone().unwrap();
        let house = &nav.ruins.buildings[shard.room.0];
        let start = (self.spy.as_ref().unwrap().x, self.spy.as_ref().unwrap().y);
        println!("  landed {} at {:.0},{:.0}; shard {:.0} away in a {:?} with {} rooms", square(start.0, start.1), start.0, start.1, dist(start.0, start.1, shard.x, shard.y), house.kind, house.rooms.len());
        // he tries the building's other rooms first, then the right one
        let mut rooms: Vec<usize> = (0..house.rooms.len()).filter(|&r| r != shard.room.1 && nav.fits[shard.room.0][r] >= 7.0).take(2).collect();
        rooms.push(shard.room.1);
        for r in rooms {
            let q = house.rooms[r];
            let at = house.to_world((q.x0 + q.x1) * 0.5, (q.y0 + q.y1) * 0.5);
            if !self.walk_spy(at, 12.0, !safe) {
                return "walk";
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
            return "scan";
        }
        if !self.walk_spy((shard.x, shard.y), 20.0, !safe) {
            return "shard";
        }
        self.tick(Orders { interact: true, ..Default::default() });
        if !self.spy.as_ref().unwrap().shard.taken {
            return "pick up";
        }
        println!("  shard taken after {:.1} min", (self.time - t0) / 60.0);
        for k in 0..40 {
            self.tick(Orders { tool: Some(Tool::Scanner), fire: k == 20, ..Default::default() });
        }
        if self.spy.as_ref().unwrap().boat.is_none() {
            return "radio";
        }
        let berth = self.berth().unwrap().0;
        println!("  boat to {} in {:.1} min; dock {:.0} away", self.dock_square(), (self.spy.as_ref().unwrap().boat.unwrap().comes - self.time) / 60.0, dist(shard.x, shard.y, berth.0, berth.1));
        if !self.walk_spy(berth, 20.0, !safe) {
            return "dock";
        }
        println!("  at the dock after {:.1} min", (self.time - t0) / 60.0);
        for _ in 0..(BOARD_WAIT / STEP) as usize {
            if self.spy.as_ref().unwrap().end.is_some() {
                break;
            }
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
            _ => println!("walk, run, guns or rules"),
        }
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
            let s = w.spy.as_ref().unwrap();
            let a = (s.x, s.y);
            for _ in 0..60 {
                w.tick(o);
            }
            let s = w.spy.as_ref().unwrap();
            dist(a.0, a.1, s.x, s.y) / 2.0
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
        // a hungry T. rex: with and without a dodge
        for dodge in [false, true] {
            let (mut deaths, mut saved, mut n) = (0, 0, 0);
            for k in 0..12 {
                let mut w = World::alone(seed + k % 2);
                let Some(q) = w.put_near(TREX, k as f32 * 0.52, 120.0) else { continue };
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
                                        w.tick(Orders { dodge: dodge && !w.spy.as_ref().unwrap().strikes.is_empty(), ..none });
                    let s = w.spy.as_ref().unwrap();
                    if s.dodged < 0.05 {
                        saved += 1;
                        break;
                    }
                    if s.end == Some(End::Dead) {
                        deaths += 1;
                        break;
                    }
                }
            }
            let ok = if dodge { saved * 2 >= n } else { deaths * 4 >= n * 3 };
            check(if dodge { "T. rex, dodging" } else { "T. rex, standing still" }, ok, format!("of {n}: {deaths} killed, {saved} blows dodged"));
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
        check("bleeding and a bandage", (43.0..47.0).contains(&bled) && s.health > bled + 20.0 && s.bandages == 2 && s.bleeding <= 0.0, format!("50, then {bled:.1} after 10 s, then {:.1}, {} bandages left", s.health, s.bandages));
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
        w.time += BOAT_COMES + BOAT_STAYS + 1.0;
        w.tick(none);
        let gone = w.spy.as_ref().unwrap().boat.is_none();
        for _ in 0..30 {
            w.tick(call);
        }
        let again = w.spy.as_ref().unwrap().boat.map(|b| b.comes - w.time);
        check("missed boat", gone && again > first, format!("first in {first:?} s, then {again:?} s"));
        // rooms searched: a sixth or so give a few rounds, a twentieth a bandage, and each only once
        let mut w = World::alone(seed);
        let nav = w.nav.clone().unwrap();
        let (mut rooms, mut rounds, mut wraps) = (0, 0, 0);
        for (b, h) in nav.ruins.buildings.iter().enumerate().filter(|b| nav.fits[b.0][0] > 8.0).take(150) {
            let at = h.to_world((h.rooms[0].x0 + h.rooms[0].x1) * 0.5, (h.rooms[0].y0 + h.rooms[0].y1) * 0.5);
            if nav.room_at(at.0, at.1) != Some((b, 0)) {
                continue;
            }
            let i = w.index[&w.spy.as_ref().unwrap().id];
            (w.creatures[i].x, w.creatures[i].y) = at;
            let s = w.spy.as_mut().unwrap();
            (s.spare, s.bandages) = ([0, 0], 0);
            for _ in 0..(SEARCH_SECS / STEP) as usize + 10 {
                w.tick(Orders { interact: true, ..none });
            }
            let s = w.spy.as_ref().unwrap();
            rooms += 1;
            rounds += (s.spare != [0, 0]) as i32;
            wraps += s.bandages as i32;
        }
        let once = w.spy.as_ref().unwrap().searched.len() as i32 == rooms;
        check("searching rooms", once && rooms > 60 && (rooms / 12..rooms / 3).contains(&rounds) && (1..rooms / 7).contains(&wraps), format!("{rooms} rooms: rounds in {rounds}, a bandage in {wraps}"));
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
        check("aimed rifle shot", aimed >= 8 && early == 0 && hits * 10 >= aimed * 8, format!("{aimed} fired on letting go, none before two seconds; {hits} critical hits"));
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
        check("fanning the revolver", shots > 150 && first >= 0.95 && (0.3..0.55).contains(&hit) && (0.18..0.42).contains(&crit), format!("{shots} shots, the first after {first:.2} s; {:.0}% hit, {:.0}% of those critical", hit * 100.0, crit * 100.0));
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
            w.crit_injury(&mut q);
            n[if q.eyes_lost > 0 { 3 } else if q.broken_leg > 0.0 { 2 } else if q.wound_serious > 0.0 { 1 } else { 0 }] += 1;
        }
        check("critical injuries", (2900..3100).contains(&n[0]) && n[3] > 100 && n[2] > 180, format!("of 4000: {} minor, {} serious, {} broken legs, {} lost eyes", n[0], n[1], n[2], n[3]));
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
        check("rounds lying about", (8..60).contains(&s.ammo.len()) && s.ammo.iter().all(|a| w.terrain.is_land(a.x, a.y)), format!("{} finds round {towns} settlements and the lone shacks", s.ammo.len()));
        // unseen from behind, and by what lies in cover less than by what stands
        let mut w = World::alone(seed);
        let (x, y) = { let s = w.spy.as_ref().unwrap(); (s.x, s.y) };
        w.tick(Orders { look: Some((x + 100.0, y)), ..none });
        check("sight cone", w.spy_sees(x + 60.0, y, 8.0) && !w.spy_sees(x - 120.0, y, 8.0) && !w.spy_sees(x + 5000.0, y, 8.0), "ahead yes, behind no, far off no".into());
        println!("{}", if bad == 0 { "ALL RULES HOLD".to_string() } else { format!("{bad} FAILED") });
    }
}

/// How long he waits on the pier for the boat, at most.
const BOARD_WAIT: f32 = BOAT_COMES + BOAT_COMES_AGAIN;
