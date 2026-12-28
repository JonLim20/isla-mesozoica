// Checks of how the animals manage in buildings, on a real island (ISLA_SEED), printed as one line a case:
// `--indoor-test move|herd|chase|siege|night|rain|den|vermin|temper|windows|pier|airport|dither|waver`. ISLA_DT sets the step (the game's own 1/60 s, or up to the soak's 0.25 s).
use super::indoors::*;
use super::*;

impl World {
    fn lab(seed: u32) -> World {
        let mut w = World::new(seed);
        w.immigration = false;
        w.wipe(0.3, Weather::Mild);
        w
    }
    /// Take every animal off the island and set the clock and the weather.
    fn wipe(&mut self, tod: f32, weather: Weather) {
        self.creatures.clear();
        self.groups.clear();
        self.carcasses.clear();
        self.nests.clear();
        self.weather = weather;
        self.weather_timer = 1e9;
        self.time = DAY_SECONDS * (2.0 + tod);
        self.last_beat = (self.time / BEAT) as u32;
        self.last_hour = self.hour();
        self.routes = Routes::default();
        self.rebuild_index();
    }
    fn put(&mut self, sp: usize, x: f32, y: f32) -> u32 {
        let k = self.rng.range(0.86, 1.0);
        let male = self.rng.chance(0.5);
        let id = self.spawn(sp, x, y, k, male, None);
        let c = self.creatures.last_mut().unwrap();
        prime(c);
        self.rebuild_index();
        id
    }
    /// Clear ground outdoors, `d` beyond a building's walls at about this bearing.
    fn outside(&self, b: usize, a: f32, d: f32, sh: f32) -> Option<(f32, f32)> {
        let nav = self.nav.as_ref().unwrap();
        let h = &nav.ruins.buildings[b];
        (0..12).find_map(|k| {
            let a = a + k as f32 * 0.52;
            let (x, y) = h.to_world(a.cos() * (h.w * 0.5 + d), a.sin() * (h.h * 0.5 + d));
            (nav.room_at(x, y).is_none() && nav.way_in(x, y) >= sh && self.terrain.is_land(x, y) && self.terrain.water_at(x, y) == Water::None).then_some((x, y))
        })
    }
    fn walk(&mut self, gx: f32, gy: f32, near: f32, limit: f32, dt: f32) -> Option<f32> {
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

    pub fn indoor_test(seed: u32, what: &str) {
        let dt = std::env::var("ISLA_DT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0 / 30.0);
        let mut w = World::lab(seed);
        let nav = w.nav.clone().unwrap();
        let houses = &nav.ruins.buildings;
        match what {
            // every kind into the innermost room it fits of each of 40 buildings, and out again on the far side
            "move" => {
                let step = (houses.len() / 40).max(1);
                for sp in 0..NSP {
                    let (mut tries, mut ins, mut outs, mut secs) = (0, 0, 0, 0.0);
                    for b in (0..houses.len()).step_by(step) {
                        w.wipe(0.3, Weather::Mild);
                        let sh = SPECIES[sp].base_radius * SHOULDER * 1.05;
                        let rooms: Vec<usize> = (0..houses[b].rooms.len()).filter(|&r| nav.fits[b][r] >= sh && houses[b].rooms[r].kind != crate::ruins::Use::Basin).collect();
                        let Some(&r) = rooms.last() else { continue };
                        let Some((x, y)) = w.outside(b, b as f32, 70.0, sh) else { continue };
                        let m = houses[b].rooms[r].mid();
                        let (gx, gy) = houses[b].to_world(m.0, m.1);
                        w.put(sp, x, y);
                        tries += 1;
                        let limit = 4000.0 / SPECIES[sp].max_speed + 30.0;
                        if let Some(t) = w.walk(gx, gy, 16.0, limit, dt) {
                            ins += 1;
                            secs += t;
                            if let Some((x, y)) = w.outside(b, b as f32 + 3.1, 70.0, sh) {
                                let ok = w.walk(x, y, 25.0, limit, dt).is_some();
                                outs += ok as u32;
                                if !ok { println!("stuck-out {} {} {} at {:.0},{:.0} for {:.0},{:.0}", SPECIES[sp].name, houses[b].kind.name(), b, w.creatures[0].x, w.creatures[0].y, x, y); }
                            }
                        } else {
                            println!("stuck-in {} {} {} at {:.0},{:.0} for {:.0},{:.0}", SPECIES[sp].name, houses[b].kind.name(), b, w.creatures[0].x, w.creatures[0].y, gx, gy);
                        }
                    }
                    println!("move {:<18} tried {:3} in {:3} out {:3} mean {:.0}s", SPECIES[sp].name, tries, ins, outs, secs / ins.max(1) as f32);
                }
            }
            // every kind along the pier to the end of its head and back to the town, one at a time; then animals of every kind left
            // out there with their needs running low, to see that they come ashore for food and water by themselves
            "pier" => {
                let Some(p) = nav.ruins.piers.first() else { return println!("no pier on this island") };
                let far = p.x0 + p.x1;
                let end = p.to_world(far * 0.5 + far.signum() * 40.0, p.len + p.depth * 0.5);
                for sp in 0..NSP {
                    let (mut tries, mut outs, mut backs, mut secs) = (0, 0, 0, 0.0);
                    for k in 0..6 {
                        w.wipe(0.3, Weather::Mild);
                        let sh = SPECIES[sp].base_radius * SHOULDER * 1.05;
                        let start = (0..200).map(|i| { let a = (k * 37 + i) as f32 * 2.4; let q = p.to_world(0.0, -260.0); (q.0 + a.cos() * i as f32 * 3.0, q.1 + a.sin() * i as f32 * 3.0) }).find(|q| {
                            w.terrain.is_land(q.0, q.1) && !w.terrain.on_deck(q.0, q.1) && nav.room_at(q.0, q.1).is_none() && nav.way_in(q.0, q.1) >= sh && nav.room_to_stand(q.0, q.1) >= sh && w.terrain.water_at(q.0, q.1) == Water::None
                        });
                        let Some((x, y)) = start else { continue };
                        w.put(sp, x, y);
                        tries += 1;
                        let limit = 4000.0 / SPECIES[sp].max_speed + 30.0;
                        if let Some(t) = w.walk(end.0, end.1, 16.0, limit, dt) {
                            outs += 1;
                            secs += t;
                            // (to well inland, so that the straight line back is over the sea)
                            let ok = w.walk(x, y, 25.0, limit, dt).is_some();
                            backs += ok as u32;
                            if !ok { println!("stuck-out {} at {:.0},{:.0} for {:.0},{:.0}", SPECIES[sp].name, w.creatures[0].x, w.creatures[0].y, x, y); }
                        } else {
                            println!("stuck-in {} from {:.0},{:.0} at {:.0},{:.0}", SPECIES[sp].name, x, y, w.creatures[0].x, w.creatures[0].y);
                        }
                    }
                    println!("pier {:<18} tried {:3} to the end {:3} back {:3} mean {:.0}s", SPECIES[sp].name, tries, outs, backs, secs / outs.max(1) as f32);
                }
                let (mut all, mut ashore, mut fed, mut secs, mut fell) = (0, 0, 0, 0.0, 0);
                for sp in 0..NSP {
                    for k in 0..4 {
                        w.wipe(0.35, Weather::Mild);
                        let id = w.put(sp, end.0, end.1);
                        let c = w.creatures.last_mut().unwrap();
                        (c.thirst, c.hunger) = if k % 2 == 0 { (28.0, 80.0) } else { (80.0, 28.0) };
                        all += 1;
                        let (mut t, mut off) = (0.0, None);
                        while t < 240.0 {
                            w.step(dt.max(0.05));
                            t += dt.max(0.05);
                            let Some(c) = w.get(id) else { break };
                            fell += !w.terrain.is_land(c.x, c.y) as u32;
                            if off.is_none() && !w.terrain.on_deck(c.x, c.y) { off = Some(t); }
                            if (if k % 2 == 0 { c.thirst } else { c.hunger }) > 60.0 { fed += 1; break; }
                        }
                        if let Some(t) = off { ashore += 1; secs += t; } else { println!("stayed out {} {} {:?}", SPECIES[sp].name, if k % 2 == 0 { "thirsty" } else { "hungry" }, w.get(id).map(|c| c.state)); }
                    }
                }
                println!("left at the end of the pier, thirsty or hungry: {} of {} ashore (mean {:.0}s), {} had drunk or eaten within 240s, steps in the sea {}", ashore, all, secs / ashore.max(1) as f32, fed, fell);
            }
            // every kind from side to side of each aeroplane at the airport, straight through where it lies, and past it lengthways; then
            // whether its body hides what is behind it
            "airport" => {
                if nav.ruins.planes.is_empty() {
                    return println!("no aeroplanes on this island");
                }
                for sp in 0..NSP {
                    let (mut tries, mut past, mut inside, mut secs) = (0, 0, 0, 0.0);
                    for p in &nav.ruins.planes {
                        for k in 0..6 {
                            let a = p.angle + k as f32 * std::f32::consts::FRAC_PI_3;
                            let (from, to) = ((p.x + a.cos() * 170.0, p.y + a.sin() * 170.0), (p.x - a.cos() * 170.0, p.y - a.sin() * 170.0));
                            let r = SPECIES[sp].base_radius;
                            let clear = |q: (f32, f32)| {
                                w.terrain.is_land(q.0, q.1) && nav.room_at(q.0, q.1).is_none() && nav.way_in(q.0, q.1) >= r * SHOULDER * 1.05
                                    && !w.rocks.iter().any(|k| dist(k.x, k.y, q.0, q.1) < k.r + r)
                            };
                            if !clear(from) || !clear(to) {
                                continue;
                            }
                            w.wipe(0.3, Weather::Mild);
                            w.put(sp, from.0, from.1);
                            tries += 1;
                            if let Some(t) = w.walk(to.0, to.1, 20.0, 1500.0 / SPECIES[sp].max_speed + 20.0, dt) {
                                past += 1;
                                secs += t;
                            } else {
                                println!("stuck {} at {:.0},{:.0} for {:.0},{:.0}, aeroplane at {:.0},{:.0}", SPECIES[sp].name, w.creatures[0].x, w.creatures[0].y, to.0, to.1, p.x, p.y);
                            }
                            inside += p.body().any(|q| dist(q.0, q.1, w.creatures[0].x, w.creatures[0].y) < q.2) as u32;
                        }
                    }
                    println!("airport {:<18} tried {:3} past {:3} mean {:.0}s, ended in an aeroplane {}", SPECIES[sp].name, tries, past, secs / past.max(1) as f32, inside);
                }
                let hides = nav.ruins.planes.iter().filter(|p| {
                    let (dx, dy) = crate::ruins::turn(0.0, 60.0, p.angle);
                    w.view_blocked(p.x + dx, p.y + dy, p.x - dx, p.y - dy, 8.0)
                }).count();
                println!("aeroplanes that hide what is right behind them: {} of {}", hides, nav.ruins.planes.len());
            }
            // every kind from side to side of the broken portal, from all round it: through the arch, or past the whole of it
            "portal" => {
                let Some(p) = nav.ruins.portal else { return println!("no portal on this island") };
                for sp in 0..NSP {
                    let (mut tries, mut past, mut through, mut secs) = (0, 0, 0, 0.0);
                    let r = SPECIES[sp].base_radius;
                    for k in 0..24 {
                        let a = k as f32 * std::f32::consts::TAU / 24.0;
                        let (from, to) = ((p.x + a.cos() * 170.0, p.y + a.sin() * 170.0), (p.x - a.cos() * 170.0, p.y - a.sin() * 170.0));
                        if [from, to].iter().any(|q| !w.terrain.is_land(q.0, q.1) || w.rocks.iter().any(|k| dist(k.x, k.y, q.0, q.1) < k.r + r)) {
                            continue;
                        }
                        w.wipe(0.3, Weather::Mild);
                        w.put(sp, from.0, from.1);
                        tries += 1;
                        let (mut t, mut under) = (0.0, false);
                        while t < 1500.0 / SPECIES[sp].max_speed + 20.0 {
                            let gone = w.walk(to.0, to.1, 20.0, dt * 0.5, dt).is_some();
                            t += dt;
                            under |= dist(w.creatures[0].x, w.creatures[0].y, p.x, p.y) < 14.0;
                            if gone {
                                past += 1;
                                through += under as u32;
                                secs += t;
                                break;
                            }
                        }
                        if t >= 1500.0 / SPECIES[sp].max_speed + 20.0 {
                            println!("stuck {} at {:+.0},{:+.0} from it, for {:+.0},{:+.0}", SPECIES[sp].name, w.creatures[0].x - p.x, w.creatures[0].y - p.y, to.0 - p.x, to.1 - p.y);
                        }
                    }
                    println!("portal {:<18} tried {:3} past {:3} (through the arch {:2}) mean {:.0}s", SPECIES[sp].name, tries, past, through, secs / past.max(1) as f32);
                }
            }
            // a herd sent through a building's rooms, all at once: how many are in by the time limit, and out again
            "herd" => {
                for sp in [DRYO, PSIT, PROTO, STRU, VELO, PARA] {
                    let n = 8;
                    let (mut all, mut ins, mut outs, mut last) = (0, 0, 0, 0.0f32);
                    let sh = SPECIES[sp].base_radius * SHOULDER * 1.05;
                    let fit: Vec<(usize, usize)> = (0..houses.len()).filter_map(|b| (0..houses[b].rooms.len()).filter(|&r| nav.fits[b][r] >= sh && houses[b].rooms[r].w() * houses[b].rooms[r].h() > 60.0 * sh * sh).last().map(|r| (b, r))).collect();
                    for &(b, r) in fit.iter().step_by((fit.len() / 10).max(1)) {
                        w.wipe(0.3, Weather::Mild);
                        let Some((x, y)) = w.outside(b, b as f32, 90.0, sh) else { continue };
                        for k in 0..n {
                            let (a, d) = (k as f32 * 2.4, 10.0 * (k as f32).sqrt());
                            w.put(sp, x + a.cos() * d, y + a.sin() * d);
                            w.creatures.last_mut().unwrap().group = Some(1);
                        }
                        let m = houses[b].rooms[r].mid();
                        let inner = houses[b].to_world(m.0, m.1);
                        let away = w.outside(b, b as f32 + 3.1, 110.0, sh).unwrap_or((x, y));
                        all += n;
                        for (leg, goal) in [(0, inner), (1, away)] {
                            let mut done = vec![false; n];
                            let mut t = 0.0;
                            while t < 60.0 && done.iter().any(|d| !d) {
                                for i in 0..n {
                                    let mut c = w.creatures[i];
                                    c.state = State::Migrating;
                                    let q = (goal.0 + (i as f32 * 2.4).cos() * 14.0, goal.1 + (i as f32 * 2.4).sin() * 14.0);
                                    (c.tx, c.ty) = q;
                                    w.move_creature(&mut c, 0.7, dt);
                                    done[i] |= if leg == 0 { nav.room_at(c.x, c.y) == Some((b, r)) } else { nav.room_at(c.x, c.y).map(|k| k.0) != Some(b) && dist(c.x, c.y, q.0, q.1) < 60.0 };
                                    w.creatures[i] = c;
                                }
                                w.time += dt;
                                t += dt;
                                w.rebuild_index();
                            }
                            let k = done.iter().filter(|d| **d).count();
                            if leg == 0 { ins += k; last = last.max(t); } else { outs += k; }
                        }
                    }
                    println!("herd {:<18} sent {} in {} out {} slowest herd in {:.0}s", SPECIES[sp].name, all, ins, outs, last);
                }
            }
            // a hunter comes upon prey 60-160 from a building with a room it can't follow it into
            "chase" => {
                // (ISLA_GAP: how far off the hunter starts)
                let gap = std::env::var("ISLA_GAP").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(280.0);
                for (h, n, p) in [(TREX, 1, DRYO), (TREX, 1, PARA), (CARN, 1, DRYO), (CARN, 1, PROTO), (UTAH, 1, PROTO), (UTAH, 1, STRU), (DEINO, 3, DRYO), (VELO, 3, PSIT)] {
                    let mut tally = [[0u32; 3]; 2];
                    for near in [0, 1] {
                        let sh = SPECIES[p].base_radius * SHOULDER * 1.05;
                        let hs = SPECIES[h].base_radius * SHOULDER * 0.86;
                        let fit: Vec<usize> = (0..houses.len()).filter(|&b| nav.fits[b].iter().any(|&f| f >= sh && f < hs || (hs <= sh && f >= sh))).collect();
                        for k in 0..if fit.is_empty() { 0 } else { 30 } {
                            w.wipe(0.35, Weather::Mild);
                            let b = fit[(k * 7) % fit.len()];
                            // (the same distance apart, by the building or far out of sight of any)
                            let Some((mut x, mut y)) = w.outside(b, k as f32 * 1.7, 60.0 + (k % 6) as f32 * 20.0, sh) else { continue };
                            if near == 0 {
                                for j in 0..400 {
                                    let a = j as f32 * 2.4;
                                    let (u, v) = (x + a.cos() * (900.0 + j as f32 * 6.0), y + a.sin() * (900.0 + j as f32 * 6.0));
                                    if nav.far_from_all(u, v) && w.terrain.is_land(u, v) && w.terrain.biome_at(u, v) == Biome::Plains && w.terrain.water_at(u, v) == Water::None { (x, y) = (u, v); break; }
                                }
                            }
                            let id = w.put(p, x, y);
                            let a = (y - houses[b].y).atan2(x - houses[b].x) + (k % 5) as f32 * 0.5 - 1.0;
                            let (hx, hy) = (x + a.cos() * gap, y + a.sin() * gap);
                            if n > 1 { w.spawn_group(h, hx, hy, n) } else { w.put(h, hx, hy); }
                            for c in w.creatures.iter_mut() {
                                prime(c);
                                c.hunger = if c.id == id { 95.0 } else { 18.0 };
                                if c.id != id {
                                    c.target_id = Some(id);
                                    (c.last_seen_x, c.last_seen_y) = (x, y);
                                }
                            }
                            w.turn_out();
                            w.rebuild_index();
                            let mut t = 0.0;
                            let mut end = 2;
                            while t < 90.0 {
                                w.step(dt.max(0.05));
                                t += dt.max(0.05);
                                let Some(v) = w.get(id) else { end = 0; break };
                                if v.state == State::HoldingOut { end = 1; }
                            }
                            tally[near][end] += 1;
                        }
                    }
                    println!("chase {:<14} x{} after {:<16} in the open: caught {:2} of {:2} | by a building: caught {:2} of {:2}, held out indoors {:2}", SPECIES[h].name, n, SPECIES[p].name, tally[0][0], tally[0].iter().sum::<u32>(), tally[1][0], tally[1].iter().sum::<u32>(), tally[1][1]);
                }
            }
            // prey in a room, its hunter 90 from the building and too big for the door: dull, clever, and clever but very hungry
            "siege" => {
                for (h, n, p) in [(TREX, 1, DRYO), (CARN, 1, PROTO), (UTAH, 1, PROTO), (UTAH, 3, STRU), (VELO, 3, PSIT)] {
                    for (tag, int, hunger) in [("dull", 2.0, 45.0), ("clever", 9.0, 45.0), ("very hungry", 9.0, 20.0)] {
                        let sh = SPECIES[p].base_radius * SHOULDER * 1.05;
                        let hs = SPECIES[h].base_radius * SHOULDER * 0.86;
                        let fit: Vec<(usize, usize)> = (0..houses.len()).filter_map(|b| (0..houses[b].rooms.len()).find(|&r| nav.fits[b][r] >= sh && nav.fits[b][r] < hs && houses[b].rooms[r].kind != crate::ruins::Use::Basin).map(|r| (b, r))).collect();
                        let (mut all, mut caught, mut out, mut stay, mut round, mut moved) = (0, 0, 0, 0.0, 0.0, 0.0f32);
                        let before = w.probe.sieges;
                        for k in 0..if fit.is_empty() { 0 } else { 24 } {
                            w.wipe(0.35, Weather::Mild);
                            let (b, r) = fit[(k * 7) % fit.len()];
                            let Some((hx, hy)) = w.outside(b, k as f32 * 1.7, 90.0, hs) else { continue };
                            let m = houses[b].rooms[r].mid();
                            let (x, y) = houses[b].to_world(m.0, m.1);
                            let id = w.put(p, x, y);
                            if n > 1 { w.spawn_group(h, hx, hy, n) } else { w.put(h, hx, hy); }
                            for c in w.creatures.iter_mut() {
                                prime(c);
                                c.hunger = if c.id == id { 95.0 } else { hunger };
                                if c.id != id {
                                    c.stats[INT] = int;
                                    c.target_id = Some(id);
                                    (c.last_seen_x, c.last_seen_y) = (x, y);
                                } else {
                                    c.hide_t = 20.0;
                                    c.hole = (x, y);
                                }
                            }
                            w.turn_out();
                            w.rebuild_index();
                            let (mut t, mut left, mut last) = (0.0, false, None::<f32>);
                            all += 1;
                            while t < 150.0 {
                                w.step(dt.max(0.05));
                                t += dt.max(0.05);
                                let Some(v) = w.get(id) else { caught += 1; break };
                                left |= !w.indoors(v.x, v.y);
                                if let Some(c) = w.creatures.iter().find(|c| c.sp == h) {
                                    if c.siege.left > 0.0 {
                                        stay += dt.max(0.05);
                                        moved += c.speed_now * dt.max(0.05);
                                        let a = (c.y - houses[b].y).atan2(c.x - houses[b].x);
                                        if let Some(l) = last { let d = (a - l + 9.42478).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; round += d.abs(); }
                                        last = Some(a);
                                    }
                                }
                            }
                            out += left as u32;
                        }
                        let s = w.probe.sieges;
                        let d: Vec<u32> = (0..5).map(|i| s[i] - before[i]).collect();
                        let a = all.max(1) as f32;
                        println!("siege {:<18} x{} {:<16} {:<12} of {:2}: roared {:2} hid {:2} left hungry {:2} | came out in sight {:2} | stayed {:3.0}s, walked {:4.0}, {:.1} times round | prey left {:2}, caught {:2}", SPECIES[h].name, n, SPECIES[p].name, tag, all, d[0], d[1], d[2], d[3] + d[4], stay / a, moved / a, round / a / std::f32::consts::TAU, out, caught);
                    }
                }
            }
            // where animals starting 40-260 from a building sleep, or wait out the rain
            "night" | "rain" => {
                for wet in [false, true] {
                    let mut sum = [0u32; 3];
                    let mut row = String::new();
                    for sp in (0..NSP).filter(|&s| !aquatic(s)) {
                        let mut got = [0u32; 3];
                        for k in 0..6 {
                            w.wipe(if what == "night" { 0.64 } else { 0.2 }, if wet { Weather::Monsoon } else { Weather::Mild });
                            let fit: Vec<usize> = (0..houses.len()).filter(|&b| nav.fits[b].iter().any(|&f| f >= SPECIES[sp].base_radius * SHOULDER)).collect();
                            if fit.is_empty() { continue }
                            let b = fit[(k * 11 + sp) % fit.len()];
                            let Some((x, y)) = w.outside(b, k as f32, 40.0 + k as f32 * 40.0, 10.0) else { continue };
                            w.put(sp, x, y);
                            let mut t = 0.0;
                            let (mut seen, mut inside) = (false, false);
                            while t < if what == "night" { 500.0 } else { 60.0 } && !seen {
                                w.step(0.1);
                                t += 0.1;
                                let Some(c) = w.creatures.first() else { break };
                                seen = if what == "night" { c.state == State::Sleeping } else { t > 58.0 };
                                inside = w.indoors(c.x, c.y);
                            }
                            got[0] += 1;
                            got[1] += seen as u32;
                            got[2] += (seen && inside) as u32;
                        }
                        for i in 0..3 { sum[i] += got[i]; }
                        row += &format!(" {} {}/{}", &SPECIES[sp].name[..4], got[2], got[1]);
                    }
                    println!("{} {}: indoors {} of {} ({} put out):{}", what, if wet { "wet" } else { "dry" }, sum[2], sum[1], sum[0], row);
                }
            }
            // a hungry hunter of small game, put 600 from a stocked den indoors where it has made 0 or 5 catches
            "vermin" => {
                for uses in [0u8, 5] {
                    let (mut back, mut all) = (0, 0);
                    for sp in [VELO] {
                        let sh = SPECIES[sp].base_radius * SHOULDER * 1.05;
                        let dens: Vec<usize> = (0..w.colonies.len()).filter(|&i| w.indoors(w.colonies[i].x, w.colonies[i].y) && nav.width_to(w.colonies[i].x, w.colonies[i].y) >= sh).collect();
                        for k in 0..20.min(dens.len()) {
                            w.wipe(if sp == VELO { 0.78 } else { 0.4 }, Weather::Mild);
                            let i = dens[k * dens.len() / 20.min(dens.len())];
                            w.colonies[i].count = w.colonies[i].cap * 0.7;
                            w.colonies[i].rest_t = 0.0;
                            let (dx, dy) = (w.colonies[i].x, w.colonies[i].y);
                            let Some((b, _)) = nav.room_at(dx, dy) else { continue };
                            let Some((x, y)) = w.outside(b, k as f32, 600.0, 10.0) else { continue };
                            w.put(sp, x, y);
                            let c = &mut w.creatures[0];
                            c.hunger = 45.0;
                            c.spots[0] = Spot { x: dx, y: dy, kind: VERMIN, uses };
                            let mut t = 0.0;
                            let mut there = false;
                            while t < 90.0 && !there && !w.creatures.is_empty() {
                                w.step(0.1);
                                t += 0.1;
                                there = w.creatures.first().map_or(false, |c| dist(c.x, c.y, dx, dy) < 110.0);
                            }
                            all += 1;
                            back += there as u32;
                        }
                    }
                    println!("vermin den after {} catches: went there {} of {}", uses, back, all);
                }
            }
            // every window: seen through straight on from both sides, not at a slant along the wall, and nothing seen
            // through the blank wall beside it; and how many rooms have one
            "windows" => {
                let (mut n, mut street, mut wrong, mut lit, mut rooms) = (0, 0, 0, 0, 0);
                for (b, h) in houses.iter().enumerate() {
                    let look = |a: (f32, f32), b: (f32, f32)| {
                        let (p, q) = (h.to_world(a.0, a.1), h.to_world(b.0, b.1));
                        (nav.view_share(p.0, p.1, q.0, q.1), nav.wall_between(p.0, p.1, q.0, q.1))
                    };
                    for o in &nav.windows[b] {
                        n += 1;
                        street += (o.out != 0) as u32;
                        let at = |along: f32, off: f32| if o.vertical { (o.x + off, o.y + along) } else { (o.x + along, o.y + off) };
                        let k = if o.out < 0 { -10.0 } else { 10.0 };
                        let (inwards, out) = if o.out == 0 { (LOOK_ACROSS, LOOK_ACROSS) } else { (LOOK_IN, LOOK_OUT) };
                        let beside = o.width * 0.5 + 3.0;
                        let taken = |u: f32| h.openings.iter().any(|q| { let (l, p, w) = if q.vertical { (q.x, q.y, q.width) } else { (q.y, q.x, q.width) }; let (ol, op) = if o.vertical { (o.x, o.y) } else { (o.y, o.x) }; q.vertical == o.vertical && (l - ol).abs() < 1.0 && (p - op - u).abs() < w * 0.5 + 4.0 });
                        let ok = look(at(0.0, k), at(0.0, -k)) == (inwards, true) && look(at(0.0, -k), at(0.0, k)) == (out, true)
                            && look(at(-60.0, 1.5), at(60.0, -1.5)).0 == 0.0
                            && (taken(beside) || look(at(beside, k), at(beside, -k)) == (0.0, true));
                        wrong += !ok as u32;
                    }
                    for r in &h.rooms {
                        rooms += 1;
                        lit += nav.windows[b].iter().any(|o| o.x > r.x0 - 1.0 && o.x < r.x1 + 1.0 && o.y > r.y0 - 1.0 && o.y < r.y1 + 1.0) as u32;
                    }
                }
                println!("windows {} ({} to the street) in {} buildings, {} of {} rooms have one, {} wrong", n, street, houses.len(), lit, rooms, wrong);
            }
            // an Ankylosaurus outside a building with a neighbour just inside the wall, or the same two as far apart in
            // the open: how long it is worked up, and how many blows it lands
            "temper" => {
                for (o, calm) in [(PACH, true), (STRU, true), (CARN, true), (CARN, false), (TREX, true)] {
                    for near in ["wall", "window", "open"] {
                        let (mut all, mut irate, mut stood, mut secs, mut wary, mut hits, mut hurt) = (0, 0, 0, 0.0, 0.0, 0, 0);
                        for k in 0..80 {
                            if all >= 24 { break; }
                            w.wipe(0.3, Weather::Mild);
                            let b = (k * 13) % houses.len();
                            let sh = SPECIES[ANKY].base_radius * SHOULDER * 1.05;
                            let Some((mut x, mut y)) = w.outside(b, k as f32 * 1.7, sh + 8.0, sh) else { continue };
                            let spot = (0..240).map(|j| (j as f32 * 2.4, 20.0 + j as f32 * 0.3)).map(|(a, d)| (x + a.cos() * d, y + a.sin() * d)).find(|p| nav.room_at(p.0, p.1).is_some() && nav.room_to_stand(p.0, p.1) >= 9.0 && w.wall_between(x, y, p.0, p.1) && (near == "open" || (w.view_share(x, y, p.0, p.1) > 0.0) == (near == "window")));
                            let Some((mut u, mut v)) = spot else { continue };
                            if near == "open" {
                                let Some((nx, ny)) = (0..400).map(|j| (j as f32 * 2.4, 900.0 + j as f32 * 6.0)).map(|(a, d)| (x + a.cos() * d, y + a.sin() * d)).find(|p| nav.far_from_all(p.0, p.1) && w.terrain.is_land(p.0, p.1) && w.terrain.biome_at(p.0, p.1) == Biome::Plains && w.terrain.water_at(p.0, p.1) == Water::None) else { continue };
                                (u, v) = (nx + u - x, ny + v - y);
                                (x, y) = (nx, ny);
                            }
                            let id = w.put(ANKY, x, y);
                            let other = w.put(o, u, v);
                            for c in w.creatures.iter_mut() {
                                prime(c);
                                if c.id == other && !calm { c.hunger = 30.0; }
                            }
                            let shoves = w.stats.shoves;
                            let full = w.get(other).unwrap().health;
                            all += 1;
                            let (mut i, mut s, mut t) = (false, false, 0.0);
                            while t < 40.0 {
                                // (both held to their places, so that only what they make of each other counts)
                                for c in w.creatures.iter_mut() {
                                    (c.x, c.y) = if c.id == id { (x, y) } else { (u, v) };
                                    if c.id == other { c.state = State::Wandering; c.target_id = None; c.flee_t = 0.0; c.hunt_rest = 9.0; }
                                }
                                w.rebuild_index();
                                w.step(dt.max(0.05));
                                t += dt.max(0.05);
                                let Some(c) = w.get(id) else { break };
                                i |= c.state == State::Irate;
                                s |= matches!(c.state, State::Defending | State::Mobbing | State::Vendetta);
                                if matches!(c.state, State::Irate | State::Defending | State::Mobbing | State::Vendetta) { secs += dt.max(0.05); }
                                if c.state == State::Wary { wary += dt.max(0.05); }
                            }
                            irate += i as u32;
                            stood += s as u32;
                            hits += w.stats.shoves - shoves;
                            hurt += w.get(other).map_or(true, |c| c.health < full * 0.98) as u32;
                        }
                        println!("temper Ankylosaurus and {:<18}{:<8} {:<6} of {:2}: irate {:2}, stood its ground {:2}, worked up {:4.1}s, wary {:4.1}s of 40, shoves {}, neighbour hurt {}", SPECIES[o].name, if calm { "" } else { "hungry" }, near, all, irate, stood, secs / all.max(1) as f32, wary / all.max(1) as f32, hits, hurt);
                    }
                }
            }
            // an ordinary island left to itself: how often animals in a settlement, and out in the country, go to and fro without
            // getting anywhere, or stand trying to walk (ISLA_SECS=<seconds watched>, ISLA_WHO=<how many of them to describe>)
            "dither" => w.dither(seed, dt),
            // the big hunters of an ordinary island, hungry: how often each turns to and fro or flicks between two things, and
            // between which (ISLA_SECS, ISLA_WHO as for dither)
            "waver" => w.waver(seed, dt),
            // the pull of a favourite bed: moved 900 away after 0 or 4 good nights in a room, does it go back?
            _ => {
                for nights in [0u8, 4] {
                    let (mut back, mut all) = (0, 0);
                    for sp in [DRYO, OVI, TROO, PROTO, PACH, CARN] {
                        for k in 0..8 {
                            w.wipe(0.64, Weather::Mild);
                            let sh = SPECIES[sp].base_radius * SHOULDER * 1.05;
                            let fit: Vec<(usize, usize)> = (0..houses.len()).flat_map(|b| (0..houses[b].rooms.len()).map(move |r| (b, r))).filter(|&(b, r)| nav.fits[b][r] >= sh).collect();
                            let (b, r) = fit[(k * 37 + sp) % fit.len()];
                            let m = houses[b].rooms[r].mid();
                            let den = houses[b].to_world(m.0, m.1);
                            let Some((x, y)) = w.outside(b, k as f32, 700.0, 10.0) else { continue };
                            w.put(sp, x, y);
                            let c = &mut w.creatures[0];
                            (c.den, c.den_n) = (den, nights);
                            if matches!(sleep::habit(sp), sleep::Habit::Night) { w.time += DAY_SECONDS * 0.4; }
                            let mut t = 0.0;
                            while t < 700.0 && w.creatures.first().map_or(false, |c| c.state != State::Sleeping) {
                                w.step(0.1);
                                t += 0.1;
                            }
                            let Some(c) = w.creatures.first() else { continue };
                            all += 1;
                            back += (nav.room_at(c.x, c.y).map(|q| q.0) == Some(b)) as u32;
                        }
                    }
                    println!("den after {} good nights: back in the same building {} of {}", nights, back, all);
                }
            }
        }
        println!("ways planned {}", w.routes.plans);
    }
}

/// Six seconds of an animal's walk.
#[derive(Clone, Copy, Default)]
struct Pace {
    from: (f32, f32),
    last: (f32, f32),
    goal: (f32, f32),
    state: Option<State>,
    t: f32,
    walked: f32,
    /// Times it turned about, set itself another goal, and changed what it was doing.
    turns: u32,
    goals: u32,
    changes: u32,
    way: Option<f32>,
    way_t: f32,
}

impl World {
    fn dither(&mut self, seed: u32, dt: f32) {
        const SPAN: f32 = 6.0;
        let num = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
        let (secs, mut who) = (num("ISLA_SECS", 300.0), num("ISLA_WHO", 0.0) as u32);
        *self = World::new(seed);
        // (first some time to spread out and get about its business)
        for _ in 0..1600 {
            self.step(0.25);
        }
        let nav = self.nav.clone().unwrap();
        let mut paces: std::collections::HashMap<u32, Pace> = Default::default();
        // by place and state: spells watched, to and fro, of those with one goal all along, held up
        let mut sums: std::collections::BTreeMap<(bool, &'static str), [u32; 4]> = Default::default();
        for _ in 0..(secs / dt) as u32 {
            self.step(dt);
            for c in self.creatures.iter().filter(|c| c.alive) {
                let p = paces.entry(c.id).or_insert_with(|| Pace { from: (c.x, c.y), last: (c.x, c.y), goal: (c.tx, c.ty), ..Default::default() });
                p.walked += dist(c.x, c.y, p.last.0, p.last.1);
                p.goals += (dist(c.tx, c.ty, p.goal.0, p.goal.1) > 40.0) as u32;
                p.changes += p.state.map_or(false, |s| s != c.state) as u32;
                (p.last, p.goal, p.state) = ((c.x, c.y), (c.tx, c.ty), Some(c.state));
                p.t += dt;
                p.way_t += dt;
                if p.way_t >= 0.25 && c.speed_now > 3.0 {
                    let a = c.vy.atan2(c.vx);
                    p.turns += p.way.map_or(false, |b| (a - b).cos() < -0.2) as u32;
                    (p.way, p.way_t) = (Some(a), 0.0);
                }
                if p.t < SPAN {
                    continue;
                }
                let p = paces.remove(&c.id).unwrap();
                let town = nav.built_up(c.x, c.y);
                let net = dist(c.x, c.y, p.from.0, p.from.1);
                let one = p.changes + p.goals == 0;
                let fro = p.turns >= 3 && net < p.walked * 0.4;
                let going = matches!(c.state, State::Wandering | State::Migrating | State::Foraging | State::SeekingWater | State::Hunting | State::Stalking | State::Fleeing | State::SeekingMate | State::TrackingHerd | State::SeekingShelter | State::Sheltering | State::Investigating | State::Answering | State::TrackingBlood);
                let held = !fro && going && one && net < 5.0 && dist(c.x, c.y, c.tx, c.ty) > c.radius() + 40.0;
                let e = sums.entry((town, c.state.name())).or_default();
                for (k, yes) in [true, fro, fro && one, held].into_iter().enumerate() {
                    e[k] += yes as u32;
                }
                if town && (fro || held) && who > 0 {
                    who -= 1;
                    println!("{} {:.0}s #{} {} {} at {:.0},{:.0} ({}) for {:.0},{:.0}: walked {:.0}, got {:.0}, turned {}, new goals {}, changes of mind {}, shoulder {:.1}, room {:.1}", if fro { "to and fro" } else { "held up" }, self.time, c.id, SPECIES[c.sp].name, c.state.name(), c.x, c.y, nav.place_name(c.x, c.y).unwrap_or_default(), c.tx, c.ty, p.walked, net, p.turns, p.goals, p.changes, shoulder(c), nav.room_to_stand(c.x, c.y));
                }
            }
        }
        let line = |place: &str, what: &str, e: [u32; 4]| {
            let share = |k: usize| 100.0 * e[k] as f32 / e[0].max(1) as f32;
            println!("dither {:<7} {:<32} spells {:6} to and fro {:5.2}% (one goal {:5.2}%) held up {:5.2}%", place, what, e[0], share(1), share(2), share(3));
        };
        for town in [true, false] {
            let place = if town { "town" } else { "country" };
            let mut all = [0u32; 4];
            for (k, e) in sums.iter().filter(|(k, _)| k.0 == town) {
                line(place, k.1, *e);
                (0..4).for_each(|i| all[i] += e[i]);
            }
            line(place, "ALL", all);
        }
    }
}

/// A large hunter's last few moments: where it was, what it was at, what it was after.
#[derive(Clone, Copy)]
struct Moment {
    t: f32,
    at: (f32, f32),
    way: Option<f32>,
    state: State,
    target: Option<u32>,
    goal: (f32, f32),
    hunger: f32,
}

impl World {
    /// Hungry large hunters by themselves: how often they turn about, and between which two things they waver.
    fn waver(&mut self, seed: u32, dt: f32) {
        const SPAN: f32 = 8.0;
        let num = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
        let (secs, mut who) = (num("ISLA_SECS", 600.0), num("ISLA_WHO", 0.0) as u32);
        *self = World::new(seed);
        for _ in 0..1600 {
            self.step(0.25);
        }
        let nav = self.nav.clone().unwrap();
        let big = |c: &Creature| matches!(c.sp, TREX | CARN | BARY | UTAH) && c.growth() > 0.7;
        for c in self.creatures.iter_mut().filter(|c| c.alive && big(c)) {
            c.hunger = c.hunger.min(58.0);
        }
        let mut lives: std::collections::HashMap<u32, Vec<Moment>> = Default::default();
        let mut sums: std::collections::BTreeMap<(&'static str, bool), [u32; 4]> = Default::default();
        let mut why: std::collections::HashMap<String, u32> = Default::default();
        for _ in 0..(secs / dt) as u32 {
            self.step(dt);
            for c in self.creatures.iter().filter(|c| c.alive && big(c)) {
                let l = lives.entry(c.id).or_default();
                let way = (c.speed_now > 3.0).then(|| c.vy.atan2(c.vx));
                l.push(Moment { t: self.time, at: (c.x, c.y), way, state: c.state, target: c.target_id, goal: (c.tx, c.ty), hunger: c.hunger });
                if self.time - l[0].t < SPAN {
                    continue;
                }
                let l = lives.remove(&c.id).unwrap();
                if l[0].hunger > 70.0 || matches!(c.state, State::Sleeping | State::Resting) {
                    continue;
                }
                let net = dist(c.x, c.y, l[0].at.0, l[0].at.1);
                let walked: f32 = l.windows(2).map(|w| dist(w[0].at.0, w[0].at.1, w[1].at.0, w[1].at.1)).sum();
                let every = ((0.25 / dt) as usize).max(1);
                let ways: Vec<f32> = l.iter().step_by(every).filter_map(|m| m.way).collect();
                // (each time it is over 100 degrees off the way it last settled on)
                let (mut turns, mut held) = (0, ways.first().copied());
                for &a in &ways {
                    if held.map_or(false, |b| (a - b).cos() < -0.17) {
                        turns += 1;
                        held = Some(a);
                    }
                }
                let changes = l.windows(2).filter(|w| w[0].state != w[1].state || w[0].target != w[1].target).count();
                let fro = turns >= 2 && net < walked * 0.5;
                let flick = changes >= 4;
                let e = sums.entry((SPECIES[c.sp].name, nav.built_up(c.x, c.y))).or_default();
                for (k, yes) in [true, fro, flick, fro || flick].into_iter().enumerate() {
                    e[k] += yes as u32;
                }
                if fro || flick {
                    let mut said: Vec<&str> = l.iter().map(|m| m.state.name()).collect();
                    said.sort();
                    said.dedup();
                    *why.entry(format!("{}: {}", SPECIES[c.sp].name, said.join(" / "))).or_default() += 1;
                    if who > 0 {
                        who -= 1;
                        println!("#{} {} hunger {:.0} thirst {:.0} turns {} changes {} walked {:.0} net {:.0}", c.id, SPECIES[c.sp].name, c.hunger, c.thirst, turns, changes, walked, net);
                        let mut last: Option<Moment> = None;
                        for m in &l {
                            if last.map_or(true, |p| p.state != m.state || p.target != m.target || dist(p.goal.0, p.goal.1, m.goal.0, m.goal.1) > 60.0) {
                                let prey = m.target.and_then(|t| self.get(t)).map_or("-", |p| SPECIES[p.sp].name);
                                println!("    {:6.2} {:<16} {:?} {} at {:.0},{:.0} for {:.0},{:.0} way {:.1}", m.t - l[0].t, m.state.name(), m.target, prey, m.at.0, m.at.1, m.goal.0, m.goal.1, m.way.unwrap_or(9.0));
                                last = Some(*m);
                            }
                        }
                    }
                }
            }
        }
        for (k, e) in &sums {
            let share = |k: usize| 100.0 * e[k] as f32 / e[0].max(1) as f32;
            println!("waver {:<20} {:<7} spells {:5} to and fro {:5.2}% flicking {:5.2}% either {:5.2}%", k.0, if k.1 { "town" } else { "country" }, e[0], share(1), share(2), share(3));
        }
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by_key(|w| std::cmp::Reverse(w.1));
        why.iter().take(14).for_each(|(w, n)| println!("why {n:4} {w}"));
    }
}

/// Grown, whole, fed and rested, with no thought of breeding.
fn prime(c: &mut Creature) {
    let def = c.def();
    c.age = def.growth_s() + (def.lifespan_s() - def.growth_s()) * 0.3;
    c.health = c.max_health();
    c.breed_cd = 1e6;
    c.sleep_need = c.sleep_need.min(if c.is_carn() { 40.0 } else { 60.0 });
    c.hunger = 95.0;
    c.thirst = 95.0;
}
