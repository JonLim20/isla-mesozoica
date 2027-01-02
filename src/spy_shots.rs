// Scenes for the pictures in Dr Yang's info pad (src/spy_pad.rs), taken by tools/pad_shots.py: what the game itself looks like as he does
// what the card beside it tells of. They only set an island up, and are not in the browser's build.

use super::*;
use crate::sim::*;
use std::f32::consts::PI;

impl World {
    /// The scene `what`; `place` picks where on the island it is.
    pub fn stage_shot(&mut self, what: &str, place: u64) -> Shot {
        let still = Orders::default();
        let mut shot = Shot { view: (0.0, 0.0), zoom: 1.7, sights: None, does: None };
        self.time = (self.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.2;
        self.weather = Weather::Mild;
        let mut rng = Rng::new(place * 977 + 5);
        let (_, me) = self.spy.as_ref().map(|s| (0, s.id)).unwrap();
        let goes = |w: &mut World, secs: f32, o: Orders| (0..(secs * 60.0).round() as usize).for_each(|_| w.spy_frame(&o, 1.0 / 60.0, || false));
        // where: open level ground, or a room
        let wild = match what { "tree" => 2, "find" | "cook" | "window" | "shard" => 0, _ => 1 };
        if wild > 0 {
            let want = if wild == 2 { Biome::Jungle } else { Biome::Plains };
            let clear = |w: &World, x: f32, y: f32| w.terrain.biome_at(x, y) == want && (0..12).all(|k| {
                let a = k as f32 * PI / 6.0;
                [70.0, 140.0, 210.0].iter().all(|r| {
                    let p = (x + a.cos() * r, y + a.sin() * r);
                    w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) <= 0.0 && !w.indoors(p.0, p.1) && (wild == 2 || !w.view_blocked(x, y, p.0, p.1, 10.0)) && w.line_of_sight(x, y, p.0, p.1)
                })
            });
            let at = (0..90000).map(|_| (rng.range(1500.0, WORLD_W - 1500.0), rng.range(1500.0, WORLD_H - 1500.0))).find(|p| clear(self, p.0, p.1)).expect("open ground");
            self.puts_him(at.0, at.1);
        }
        let at = { let s = self.spy.as_ref().unwrap(); (s.x, s.y) };
        self.creatures.retain(|c| c.id == me || dist(c.x, c.y, at.0, at.1) > 900.0);
        self.rebuild_index();
        let look = |dx: f32, dy: f32| Some((at.0 + dx, at.1 + dy));
        match what {
            "run" => {
                // past a few plant-eaters, which take to their heels too
                for (k, (dx, dy)) in [(150.0, -62.0), (205.0, -30.0), (190.0, 62.0), (250.0, 20.0)].into_iter().enumerate() {
                    self.beside_him(if k < 2 { STRU } else { DRYO }, dx, dy, 0.3 * k as f32);
                }
                shot.view = (55.0, 0.0);
                shot.does = Some(Orders { go: (1.0, 0.0), sprint: true, look: look(4000.0, 0.0), ..still });
            }
            "smoke" => {
                let id = self.beside_him(CARN, 62.0, -4.0, PI);
                self.hunts(id, me);
                self.spy.as_mut().unwrap().aware = true;
                goes(self, 1.0 / 60.0, Orders { go: (-1.0, 0.25), dodge: true, look: look(200.0, 0.0), ..still });
                goes(self, 0.9, Orders { go: (-1.0, 0.25), look: look(200.0, 0.0), ..still });
                shot.view = (60.0, 0.0);
            }
            "low" => {
                // in the undergrowth, ISLA_LOW standing, crouched or lying down
                let cv = self.cover.iter().filter(|c| self.terrain.depth_at(c.x, c.y) <= 0.0 && !self.trees.iter().any(|t| dist(t.x, t.y, c.x, c.y) < t.r + 70.0)).min_by(|a, b| dist(a.x, a.y, at.0, at.1).total_cmp(&dist(b.x, b.y, at.0, at.1))).map(|c| (c.x, c.y)).unwrap_or(at);
                self.puts_him(cv.0 + 4.0, cv.1 + 6.0);
                let o = Orders { look: Some((cv.0 + 300.0, cv.1)), ..still };
                let low = std::env::var("ISLA_LOW").unwrap_or_default();
                goes(self, 1.0 / 60.0, Orders { crouch: low == "1", prone: low == "2", ..o });
                goes(self, 4.0, o);
                shot.zoom = 2.3;
            }
            "warn" => {
                let id = self.beside_him(TRIC, 118.0, -12.0, PI);
                // (until it has called at him a moment ago)
                for _ in 0..600 {
                    goes(self, 1.0 / 60.0, Orders { look: look(200.0, -20.0), ..still });
                    self.keeps_at(id, at.0 + 118.0, at.1 - 12.0);
                    if self.spy.as_ref().unwrap().notes.iter().any(|n| n.0.contains("warns") && n.1 > 0.35) {
                        break;
                    }
                }
                shot.view = (55.0, -5.0);
            }
            "hunted" => {
                let id = self.beside_him(DEINO, 75.0, -28.0, 2.8);
                self.hunts(id, me);
                for _ in 0..900 {
                    goes(self, 1.0 / 60.0, Orders { look: look(200.0, -60.0), ..still });
                    let s = self.spy.as_mut().unwrap();
                    if s.strikes.iter().any(|k| k.1 > 0.3) {
                        // (and something else, out of his sight)
                        s.sensed.push((2.9, 0.9));
                        break;
                    }
                }
                shot.zoom = 2.2;
            }
            "tree" => {
                let t = (0..self.trees.len()).filter(|&i| self.trees[i].r >= kit::CLIMBABLE).min_by(|&a, &b| dist(self.trees[a].x, self.trees[a].y, at.0, at.1).total_cmp(&dist(self.trees[b].x, self.trees[b].y, at.0, at.1))).unwrap();
                let (x, y) = (self.trees[t].x, self.trees[t].y);
                self.puts_him(x, y);
                self.spy.as_mut().unwrap().kit.up = Some(kit::Climb { tree: t, t: 1.0, down: false });
                for (k, (dx, dy)) in [(-72.0, 30.0), (66.0, 44.0), (80.0, -34.0)].into_iter().enumerate() {
                    let id = self.beside_him(DEINO, dx, dy, (-dy as f32).atan2(-dx) + k as f32 * 0.2);
                    self.hunts(id, me);
                }
                goes(self, 0.3, Orders { look: Some((x + 200.0, y + 90.0)), ..still });
            }
            "glass" => {
                // (towards evening, when the cone he sees in is plainer)
                self.time += DAY_SECONDS * 0.43;
                for (k, (dx, dy)) in [(430.0, -50.0), (520.0, 40.0), (600.0, -45.0), (480.0, -5.0), (590.0, 25.0)].into_iter().enumerate() {
                    self.beside_him([TRIC, TRIC, PARA, PARA, PARA][k], dx, dy, 2.6 + k as f32 * 0.5);
                }
                goes(self, 0.5, Orders { look: look(600.0, 0.0), ..still });
                self.spy.as_mut().unwrap().tool = Tool::Binoculars;
                goes(self, 1.0, Orders { aim: true, look: look(600.0, 0.0), ..still });
                shot.view = (310.0, 0.0);
                shot.zoom = 0.9;
            }
            "rifle" | "rifle-aim" | "revolver" | "fan" => {
                let (gun, sp, d) = match what { "rifle" => (Tool::Rifle, CARN, 190.0), "rifle-aim" => (Tool::Rifle, TRIC, 205.0), "revolver" => (Tool::Revolver, UTAH, 125.0), _ => (Tool::Revolver, TREX, 120.0) };
                let id = self.beside_him(sp, d, -14.0, if what == "rifle-aim" { 2.2 } else { PI });
                if what != "rifle-aim" {
                    self.hunts(id, me);
                }
                self.spy.as_mut().unwrap().tool = gun;
                let q = self.get(id).map(|c| (c.x, c.y)).unwrap();
                let o = Orders { look: Some(q), ..still };
                goes(self, 0.2, o);
                self.keeps_at(id, q.0, q.1);
                match what {
                    "rifle-aim" => {
                        for _ in 0..(2.75 * 60.0) as usize {
                            goes(self, 1.0 / 60.0, Orders { aim: true, ..o });
                            self.keeps_at(id, q.0, q.1);
                        }
                    }
                    "fan" => {
                        for _ in 0..300 {
                            goes(self, 1.0 / 60.0, Orders { aim: true, ..o });
                            self.keeps_at(id, q.0, q.1);
                            if self.spy.as_ref().unwrap().shots >= 4 {
                                break;
                            }
                        }
                    }
                    _ => goes(self, 2.0 / 60.0, Orders { fire: true, ..o }),
                }
                shot.sights = Some(q);
                shot.zoom = if d > 150.0 { 1.8 } else { 2.0 };
                // (room for the words under the sights)
                shot.view = if what == "rifle-aim" { (d - 155.0 / 1.8, 5.0) } else { (d * 0.5, -5.0) };
            }
            "bow" => {
                let id = self.beside_him(DRYO, 165.0, -20.0, 0.6);
                let q = self.get(id).map(|c| (c.x, c.y)).unwrap();
                {
                    let s = self.spy.as_mut().unwrap();
                    (s.tool, s.kit.bow, s.kit.arrows, s.stance) = (Tool::Bow, true, 6, Stance::Crouched);
                }
                for _ in 0..(2.7 * 60.0) as usize {
                    goes(self, 1.0 / 60.0, Orders { aim: true, look: Some(q), ..still });
                    self.keeps_at(id, q.0, q.1);
                }
                shot.sights = Some(q);
                shot.view = (165.0 - 155.0 / 2.1, 0.0);
                shot.zoom = 2.1;
            }
            "find" | "cook" | "window" => {
                // a room with a window on the outside
                let nav = self.nav.clone().unwrap();
                let rooms: Vec<(usize, usize, usize)> = nav.ruins.buildings.iter().enumerate().flat_map(|(b, h)| nav.windows[b].iter().enumerate().map(move |(k, o)| (b, h, k, o))).filter_map(|(b, h, k, o)| {
                    let r = h.rooms.iter().position(|r| o.out != 0 && o.x > r.x0 - 1.0 && o.x < r.x1 + 1.0 && o.y > r.y0 - 1.0 && o.y < r.y1 + 1.0)?;
                    let q = &h.rooms[r];
                    (q.w().min(q.h()) > 80.0 && q.w().max(q.h()) < 150.0).then_some((b, r, k))
                }).collect();
                let (b, r, k) = rooms[rng.below(rooms.len())];
                let h = &nav.ruins.buildings[b];
                let (o, m) = (nav.windows[b][k], h.rooms[r].mid());
                let (wx, wy) = h.to_world(o.x, o.y);
                let mid = h.to_world(m.0, m.1);
                let l = dist(wx, wy, mid.0, mid.1).max(1.0);
                let (ux, uy) = ((mid.0 - wx) / l, (mid.1 - wy) / l);
                let fire = (mid.0 + ux * 12.0, mid.1 + uy * 12.0);
                shot.zoom = 2.4;
                if what == "find" {
                    self.puts_him(mid.0 - 26.0, mid.1 + 4.0);
                    let s = self.spy.as_mut().unwrap();
                    s.aim = 0.0;
                    for (i, gun) in [0, 1, WRAP].into_iter().enumerate() {
                        s.ammo.push(Ammo { x: mid.0 + 14.0 + i as f32 * 4.0, y: mid.1 - 22.0 + i as f32 * 23.0, gun });
                    }
                    shot.view = (26.0, 0.0);
                    return shot;
                }
                {
                    let s = self.spy.as_mut().unwrap();
                    s.kit.fires.push(kit::Fire::lit(fire.0, fire.1));
                    (s.kit.raw, s.kit.dirty, s.kit.flask) = (1, true, 3);
                    s.kit.air.open.push((b, k));
                }
                if what == "cook" {
                    let p = (fire.0 - uy * 24.0, fire.1 + ux * 24.0);
                    self.puts_him(p.0, p.1);
                    let o = Orders { look: Some(fire), ..still };
                    goes(self, 0.2, o);
                    goes(self, 1.0 / 60.0, Orders { interact: true, ..o });
                    goes(self, 3.0, o);
                } else {
                    self.puts_him(wx + ux * 24.0, wy + uy * 24.0);
                    self.spy.as_mut().unwrap().kit.air.rooms.push(smoke::Smoky { room: (b, r), fill: 0.17 });
                    goes(self, 0.2, Orders { look: Some((wx, wy)), ..still });
                }
                let s = self.spy.as_ref().unwrap();
                shot.view = (mid.0 - s.x, mid.1 - s.y);
            }
            "cut" => {
                let c = &SPECIES[PARA];
                self.carcasses.push(Carcass { x: at.0 + 34.0, y: at.1, meat: c.max_health * 0.6, max: c.max_health * 0.8, sp: PARA, age: 2.0, heading: 0.7, scale: 1.0, charred: false });
                goes(self, 0.1, Orders { look: look(100.0, 0.0), ..still });
                goes(self, 1.0 / 60.0, Orders { look: look(100.0, 0.0), machete: true, ..still });
                goes(self, 0.1, Orders { look: look(100.0, 0.0), ..still });
                shot.view = (22.0, 0.0);
                shot.zoom = 2.3;
            }
            "signal" | "shard" => {
                let (sx, sy, b) = { let s = self.spy.as_ref().unwrap(); (s.shard.x, s.shard.y, s.shard.room.0) };
                if what == "shard" {
                    self.puts_him(sx - 22.0, sy + 8.0);
                    let s = self.spy.as_mut().unwrap();
                    (s.shard.found, s.tool) = (true, Tool::Scanner);
                    // (not the first, which has words of its own)
                    s.secured = vec![b];
                    s.aim = -0.3;
                    shot.view = (18.0, -6.0);
                    shot.zoom = 2.4;
                } else {
                    // on his way to the building it is in
                    let p = (0..48).map(|k| (k as f32 * PI / 24.0 + place as f32).sin_cos()).map(|(y, x)| (sx + x * 300.0, sy + y * 210.0)).find(|p| p.0 < sx - 240.0 && self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) <= 0.0 && !self.indoors(p.0, p.1) && self.line_of_sight(p.0, p.1, sx, sy)).unwrap_or((sx + 300.0, sy));
                    self.puts_him(p.0, p.1);
                    let s = self.spy.as_mut().unwrap();
                    (s.tool, s.pinged) = (Tool::Scanner, 0.05);
                    s.aim = (sy - p.1).atan2(sx - p.0);
                    shot.view = ((sx - p.0) * 0.5, (sy - p.1) * 0.5);
                    shot.zoom = 1.25;
                }
                self.creatures.retain(|c| c.id == me || dist(c.x, c.y, sx, sy) > 700.0);
                self.rebuild_index();
            }
            _ => panic!("no such scene: {what}"),
        }
        self.meter_sight();
        shot
    }

    fn puts_him(&mut self, x: f32, y: f32) {
        let s = self.spy.as_mut().unwrap();
        (s.x, s.y) = (x, y);
        let i = self.index[&s.id];
        (self.creatures[i].x, self.creatures[i].y, self.creatures[i].depth) = (x, y, self.terrain.depth_at(x, y));
        self.rebuild_index();
    }

    /// A grown one beside him.
    fn beside_him(&mut self, sp: usize, dx: f32, dy: f32, heading: f32) -> u32 {
        let (x, y) = { let s = self.spy.as_ref().unwrap(); (s.x + dx, s.y + dy) };
        let mut c = self.new_creature(sp, x, y, 1.0, true, false);
        c.age = c.def().growth_s() * 1.3;
        c.stats = [5.5; 6];
        c.heading = heading;
        (c.hunger, c.thirst, c.fatigue, c.sleep_need, c.health) = (90.0, 90.0, 0.0, 0.0, c.max_health());
        let id = c.id;
        self.creatures.push(c);
        self.rebuild_index();
        id
    }

    fn keeps_at(&mut self, id: u32, x: f32, y: f32) {
        if let Some(&j) = self.index.get(&id) {
            (self.creatures[j].x, self.creatures[j].y) = (x, y);
        }
    }

    fn hunts(&mut self, id: u32, me: u32) {
        let at = self.get(me).map(|m| (m.x, m.y)).unwrap();
        let j = self.index[&id];
        let q = &mut self.creatures[j];
        (q.target_id, q.committed_to, q.state) = (Some(me), Some(me), State::Hunting);
        (q.last_seen_x, q.last_seen_y, q.search_t, q.hunt_rest, q.hunger) = (at.0, at.1, 15.0, 0.0, 25.0);
        let now = self.time;
        self.spy.as_mut().unwrap().spotted.push((id, now));
    }
}
