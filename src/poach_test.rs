// Checks of the Poacher's Tale (poach.rs, keep.rs): `--spy-test eggs` (the rules, a minute or so) and `--spy-test egg-days` (ISLA_DAYS days
// of an island with the tale on: how many glowing eggs there are, how long three aimless walkers take to fill a contract, and what becomes
// of the predators; ISLA_EGGS=off is the same island without the eggs).

use super::*;
use crate::sim::spy::poach::{self, CONTRACTS, LAYS};

impl World {
    /// Alone on an island, in the Poacher's Tale, on open ground at noon.
    fn poacher_alone(seed: u32) -> World {
        let mut w = World::new(seed);
        assert!(w.land_poacher(6));
        let id = w.me().id;
        w.creatures.retain(|c| c.id == id);
        w.groups.clear();
        w.carcasses.clear();
        w.nests.clear();
        w.immigration = false;
        w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().eggs.clear();
        w.rebuild_index();
        w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.25;
        w.weather = Weather::Mild;
        let mut rng = Rng::new(seed as u64 ^ 5);
        for _ in 0..20000 {
            let (x, y) = (rng.range(800.0, WORLD_W - 800.0), rng.range(800.0, WORLD_H - 800.0));
            if (0..12).all(|k| (0..4).all(|r| { let (a, d) = (k as f32 * 0.5236, r as f32 * 130.0); w.roomy_here(x + a.cos() * d, y + a.sin() * d) })) {
                w.set_down(x, y);
                break;
            }
        }
        w.me().kit.loot.clear();
        w.ticks(0.1, Orders::default());
        w
    }

    fn roomy_here(&self, x: f32, y: f32) -> bool {
        self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) <= 0.0 && !self.indoors(x, y) && !self.rock_grid.any(x, y, 60.0, |_| true) && !self.tree_grid.any(x, y, 40.0, |_| true)
    }

    fn quarry_at(&mut self, sp: usize, dx: f32, dy: f32) -> u32 {
        let (x, y) = (self.me().x + dx, self.me().y + dy);
        let id = self.spawn(sp, x, y, 1.0, true, None);
        let c = self.creatures.last_mut().unwrap();
        c.age = c.def().growth_s() * 1.5;
        c.health = c.max_health();
        (c.hunger, c.thirst, c.fatigue) = (60.0, 90.0, 0.0);
        self.rebuild_index();
        id
    }

    fn egg_here(&mut self, sp: usize, mother: u32) {
        let (x, y, until) = (self.me().x + 10.0, self.me().y, self.time + 900.0);
        self.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().eggs.push(poach::Glow { id: 4_000_000 + sp as u32, sp, x, y, mother, until });
    }

    pub(super) fn eggs_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, told: String| {
            println!("{} {what}: {told}", if ok { "ok  " } else { "FAIL" });
            bad += !ok as u32;
        };
        let none = Orders::default();
        let base = World::poacher_alone(seed);

        // the body
        let mut w = base.clone();
        let pace = |w: &mut World, sprint: bool| {
            w.ticks(1.0, Orders { go: (1.0, 0.0), sprint, ..none });
            let x = w.me().x;
            w.ticks(1.0, Orders { go: (1.0, 0.0), sprint, ..none });
            w.me().x - x
        };
        let (walk, run) = (pace(&mut w, false), pace(&mut w, true));
        check("walk and sprint", (42.0..56.0).contains(&walk) && (1.6..1.85).contains(&(run / walk)), format!("{walk:.0} and {run:.0} units a second"));
        let mut w = base.clone();
        let mut secs = 0.0;
        for k in 0..900 {
            w.tick(Orders { go: (if k / 90 % 2 == 0 { 1.0 } else { -1.0 }, 0.0), sprint: true, ..none });
            if !w.me().sprinting { break }
            secs += STEP;
        }
        check("breath", (12.0..14.0).contains(&secs), format!("{secs:.1} s of sprint"));
        let mut w = base.clone();
        let x = w.me().x;
        w.ticks(0.6, Orders { go: (1.0, 0.0), dodge: true, ..none });
        let far = w.me().x - x;
        check("dodge", (85.0..125.0).contains(&far), format!("{far:.0} units in 0.6 s, with the step out of it"));
        let s = w.me();
        let mut seen = Vec::new();
        for st in [Stance::Standing, Stance::Crouched, Stance::Prone] {
            s.stance = st;
            s.sprinting = false;
            seen.push(s.seen());
        }
        check("how well he is seen", seen == [0.85, 0.4, 0.2], format!("{seen:?}"));
        check("he lands with bow and blade", { let s = &*base.spy.as_ref().unwrap(); s.tool == Tool::Bow && s.loaded == [0, 0] && s.spare == [0, 0] && s.ammo.iter().all(|a| a.gun >= 2) }, String::new());

        // the pack
        let mut w = base.clone();
        let at = (w.me().x, w.me().y);
        for (what, n) in [(kit::Find::Twig, 30), (kit::Find::Stone, 30), (kit::Find::Herb, 30), (kit::Find::Arrow, 30)] {
            w.me().kit.loot.extend((0..n).map(|_| kit::Loot { x: at.0, y: at.1, what }));
        }
        w.tick(none);
        let k = &w.me().kit;
        check("carries", (k.twigs, k.stones, k.herbs, k.arrows) == (18, 12, 14, 16), format!("{:?}", (k.twigs, k.stones, k.herbs, k.arrows)));
        w.me().kit.loot.clear();
        w.me().kit.arrows = 3;
        w.tick(Orders { craft: Some(Craft::Arrow), ..none });
        w.ticks(1.3, none);
        let k = &w.me().kit;
        check("two arrows for a stick and a flint", (k.arrows, k.twigs, k.stones) == (5, 17, 11), format!("{} arrows in 1.3 s", k.arrows));
        for _ in 0..3 {
            w.tick(Orders { craft: Some(Craft::Snare), ..none });
            w.ticks(1.3, none);
        }
        let (n, herbs) = (w.me().bag().unwrap().snares, w.me().kit.herbs);
        check("snares", (n, herbs) == (2, 8), format!("{n} from {} reeds", 14 - herbs));
        // raw meat beside the rations, and what is cooked
        (w.me().kit.rations, w.me().kit.raw) = (3, 4);
        check("room for meat", w.me().kit.raw_room() == 0 && w.me().kit.food_room() == 2, String::new());
        w.me().kit.fires.push(kit::Fire::lit(at.0 + 20.0, at.1));
        w.tick(Orders { interact: true, ..none });
        w.ticks(kit::COOK_SECS + 0.5, none);
        check("cooking fills the rations and keeps the rest raw", (w.me().kit.rations, w.me().kit.raw) == (5, 2), { let k = &w.me().kit; format!("{} and {}", k.rations, k.raw) });

        // meat thrown
        let toss = |w: &mut World| {
            let look = Some((w.me().x + 200.0, w.me().y));
            w.tick(Orders { look, ..none });
            w.tick(Orders { look, throw: true, ..none });
        };
        for (what, hunger, raw, dy, eats) in [("a hungry one goes for it", 40.0, true, 330.0, true), ("so does one nearly full", 95.0, true, 330.0, true), ("a very full one doesn't", 99.0, true, 330.0, false), ("cooked draws too", 40.0, false, 120.0, true)] {
            let mut w = base.clone();
            w.spared = true;
            (w.me().kit.raw, w.me().kit.rations) = (raw as u32, !raw as u32);
            let id = w.quarry_at(DEINO, 200.0, dy);
            let i = w.index[&id];
            w.creatures[i].hunger = hunger;
            toss(&mut w);
            w.ticks(16.0, none);
            let left = w.me().bag().unwrap().bait.len();
            check(what, (left == 0) == eats && w.me().kit.raw + w.me().kit.rations == 0, format!("{left} left, hunger {hunger} -> {:.1}", w.get(id).unwrap().hunger));
        }
        {
            let mut w = base.clone();
            w.me().kit.raw = 1;
            let id = w.quarry_at(DEINO, 260.0, 60.0);
            let me = w.me().id;
            let i = w.index[&id];
            (w.creatures[i].target_id, w.creatures[i].state) = (Some(me), State::Hunting);
            toss(&mut w);
            w.ticks(1.0, none);
            check("one hunting him breaks off", w.get(id).map_or(false, |c| c.heed == Heed::Bait && c.target_id.is_none()), String::new());
            let mut w = base.clone();
            w.me().kit.raw = 1;
            let id = w.quarry_at(DEINO, 260.0, 60.0);
            let i = w.index[&id];
            let c = w.creatures[w.index[&me]];
            let mut q = w.creatures[i];
            w.enrage(&mut q, &c);
            q.heading = std::f32::consts::PI;
            w.creatures[i] = q;
            toss(&mut w);
            w.ticks(0.8, none);
            check("one in a rage doesn't", w.get(id).map_or(false, |c| c.heed != Heed::Bait), String::new());
        }

        // snares: laid across its way
        for (sp, holds) in [(VELO, true), (UTAH, true), (CARN, true), (TREX, false), (TRIC, false)] {
            let mut w = base.clone();
            w.spared = true;
            w.me().kit.bag.as_mut().unwrap().snares = 1;
            w.tick(Orders { snare: true, ..none });
            let (x, y) = (w.me().x, w.me().y);
            w.set_down(x - 200.0, y);
            w.ticks(0.5, none);
            let id = w.quarry_at(sp, 200.0, 0.0);
            w.tick(none);
            let c = w.get(id).copied();
            let held = w.is_dazed(id);
            let gone = w.me().bag().unwrap().laid.is_empty();
            let mut t = 0.0;
            while w.is_dazed(id) && t < 5.0 {
                w.tick(none);
                t += STEP;
            }
            check(&format!("snare and {}", SPECIES[sp].name), gone && held == holds && (!holds || ((1.8..2.2).contains(&t) && c.unwrap().wound_minor > 0.0)), format!("held {t:.1} s"));
        }
        {
            let mut w = base.clone();
            w.me().kit.bag.as_mut().unwrap().snares = 2;
            w.ticks(0.7, Orders { dodge: true, ..none });
            let none_wasted = w.me().bag().unwrap().snares == 2;
            w.ticks(2.0, none);
            w.quarry_at(VELO, 120.0, 0.0);
            w.tick(Orders { dodge: true, ..none });
            check("a dodge drops one only when something is near", none_wasted && w.me().bag().unwrap().snares == 1, format!("{none_wasted}"));
            let mut w = base.clone();
            w.me().kit.bag.as_mut().unwrap().snares = 1;
            w.tick(Orders { snare: true, ..none });
            w.tick(Orders { take_apart: true, ..none });
            check("and it can be taken up", w.me().bag().unwrap().snares == 1 && w.me().bag().unwrap().laid.is_empty(), String::new());
        }

        // eggs
        let mut w = base.clone();
        let far = w.quarry_at(DEINO, 230.0, 0.0);
        {
            let i = w.index[&far];
            (w.creatures[i].male, w.creatures[i].hunger, w.creatures[i].heading) = (false, 95.0, std::f32::consts::PI);
        }
        w.egg_here(DEINO, far);
        w.tick(Orders { interact: true, ..none });
        let mut raged = false;
        for _ in 0..(3.2 / STEP) as usize {
            w.tick(none);
            raged |= w.get(far).map_or(false, |c| c.irate_at.is_some());
        }
        check("its mother goes for him", raged, String::new());
        let mut w = base.clone();
        for sp in [VELO, TREX, CARN, UTAH] {
            w.egg_here(sp, 0);
            w.tick(Orders { interact: true, ..none });
            w.ticks(poach::EGG_SECS + 0.1, none);
        }
        let t = w.me().tale().unwrap().clone();
        check("a T. rex's and a Carnotaurus's count twice", t.got == 6 && t.taken.len() == 4 && t.eggs.is_empty(), format!("{} from {} eggs", t.got, t.taken.len()));
        let boat = w.me().boat;
        check("and the portal comes to life", w.portal_on().map_or(false, |t| (0.0..5.0).contains(&t)), format!("{:?}", w.portal_on()));
        w.portal_since = None;
        w.tick(none);
        check("as it does in a run carried on", w.portal_on().map_or(false, |t| (0.0..5.0).contains(&t)), format!("{:?}", w.portal_on()));
        check("that calls the boat", boat.map_or(false, |b| !b.air && b.comes > w.time), String::new());
        // missed, it comes again; met, he is off
        let b = boat.unwrap();
        w.time = b.leaves + 0.1;
        w.tick(none);
        let again = w.me().boat;
        check("missed, it comes again", again.map_or(false, |a| a.comes > w.time), String::new());
        w.time = again.unwrap().comes + 1.0;
        let at = w.berth().unwrap().0;
        w.set_down(at.0, at.1);
        w.tick(Orders { interact: true, ..none });
        check("and he boards it", w.me().end == Some(End::Extracted), w.me().fate.clone());

        // the Spy has none of it
        let mut w = World::alone(seed);
        w.me().kit.raw = 1;
        w.tick(Orders { throw: true, snare: true, ..none });
        check("the Spy is as he was", w.me().bag().is_none() && w.me().kit.raw == 1 && w.me().seen() == 1.0 && w.me().kit.crafts() == &kit::CRAFTS, String::new());
        println!("{}", if bad == 0 { "all egg checks passed".to_string() } else { format!("{bad} failed") });
    }

    pub(super) fn egg_days(seed: u32) {
        let days: f32 = std::env::var("ISLA_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(11.0);
        let off = std::env::var("ISLA_EGGS").as_deref() == Ok("off");
        let mut w = World::new(seed);
        assert!(w.land_poacher(1000));
        w.spared = true;
        let counts = |w: &World| LAYS.map(|sp| w.creatures.iter().filter(|c| c.alive && c.sp == sp).count());
        let began = counts(&w);
        if off {
            w.me().kit.bag.as_mut().unwrap().tale = None;
        } else {
            println!("island {seed}: {} glowing eggs to begin with", w.me().tale().unwrap().eggs.len());
        }
        let me = w.me().id;
        // three who wander from place to place by day and night with a night's sleep, and take what they come in sight of
        let mut rng = Rng::new(seed as u64 + 99);
        let place = |w: &World, rng: &mut Rng| loop { let p = (rng.range(500.0, WORLD_W - 500.0), rng.range(500.0, WORLD_H - 500.0)); if w.terrain.is_land(p.0, p.1) { break p } };
        let mut men: Vec<((f32, f32), (f32, f32), u32, Vec<u32>, Vec<f32>)> = (0..3).map(|_| (place(&w, &mut rng), place(&w, &mut rng), 0, Vec::new(), Vec::new())).collect();
        let t0 = w.time;
        let (mut line, mut day, mut by, mut dt) = (String::new(), 0, 0.0f32, 0.0f32);
        while w.time - t0 < days * DAY_SECONDS {
            // (in steps as long as a soak's)
            w.move_spy(&Orders::default(), DT);
            w.step(DT);
            w.after_spy_step();
            w.me().cues.clear();
            dt += DT;
            if dt < 1.0 { continue }
            if let Some(&i) = w.index.get(&me) {
                w.creatures[i].health = HEALTH;
            }
            w.me().health = HEALTH;
            w.me().bleeding = 0.0;
            w.spare_him();
            let now = (w.time - t0) / DAY_SECONDS;
            if let Some(t) = w.spy.as_ref().unwrap().tale() {
                let hour = w.time_of_day() * 24.0;
                for m in &mut men {
                    if hour < 6.0 { continue }
                    let sight = if hour > 19.0 { 700.0 } else { 450.0 };
                    let egg = t.eggs.iter().filter(|e| !m.3.contains(&e.id)).map(|e| (dist(e.x, e.y, m.0 .0, m.0 .1), e)).filter(|e| e.0 < sight).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((d, e)) = egg {
                        m.1 = (e.x, e.y);
                        if d < 40.0 {
                            m.3.push(e.id);
                            let was = m.2;
                            m.2 += poach::worth(e.sp);
                            for c in CONTRACTS { if was < c && m.2 >= c { m.4.push(now) } }
                        }
                    }
                    let d = dist(m.0 .0, m.0 .1, m.1 .0, m.1 .1);
                    if d < 45.0 {
                        if egg.is_none() { m.1 = place(&w, &mut rng) }
                    } else {
                        let v = 45.0 * dt;
                        m.0 = (m.0 .0 + (m.1 .0 - m.0 .0) / d * v, m.0 .1 + (m.1 .1 - m.0 .1) / d * v);
                    }
                }
                let back = t.eggs.iter().filter(|e| w.get(e.mother).map_or(false, |c| dist(c.x, c.y, e.x, e.y) < 90.0)).count();
                by += if t.eggs.is_empty() { 0.0 } else { back as f32 / t.eggs.len() as f32 * dt };
                if now as u32 > day {
                    day = now as u32;
                    line += &format!(" {}/{}", t.eggs.len(), t.laid);
                }
            }
            dt = 0.0;
        }
        println!("island {seed}, {days} days{}: lying/laid by day{line}; a parent beside it {:.0}% of the time", if off { ", no eggs" } else { "" }, by / (days * DAY_SECONDS) * 100.0);
        println!("  VELO DEINO UTAH BARY CARN TREX DSUC: {began:?} -> {:?}, clutches {:?}", counts(&w), LAYS.map(|sp| w.stats.clutches[sp]));
        for m in &men {
            println!("  a wanderer had {} in all; 6, 12 and 18 after {:.1?} days", m.2, m.4);
        }
    }
}
