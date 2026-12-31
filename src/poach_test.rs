// Checks of the Poacher's Tale (poach.rs, keep.rs): `--spy-test eggs` (the rules, a minute or so) and `--spy-test egg-days` (ISLA_DAYS days
// of an island with the tale on: how many glowing eggs there are, how long three aimless walkers take to fill a contract, and what becomes
// of the predators; ISLA_EGGS=off is the same island without the eggs).

use super::*;
use crate::sim::spy::commando::squad::betrayal::{self, Act, Does, Scene};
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
        // (the blood has a check of its own)
        w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().wants.clear();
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

        // the animal he marks (quarry.rs)
        let mut w = base.clone();
        let id = w.quarry_at(TRIC, 260.0, 0.0);
        w.me().aim = 0.0;
        let (sx, sy) = (w.me().x, w.me().y);
        let ahead = Orders { look: Some((sx + 260.0, sy)), ..none };
        w.tick(ahead);
        let q = *w.get(id).unwrap();
        check("he can mark what he points at", w.pointed_at(q.x + 12.0, q.y) == Some(id) && w.pointed_at(q.x, q.y + 200.0).is_none(), format!("a Triceratops {:.0} off", dist(sx, sy, q.x, q.y)));
        let mut away = w.clone();
        away.ticks(0.5, Orders { look: Some((sx - 260.0, sy)), ..none });
        check("but not what he can't see", away.pointed_at(q.x, q.y).is_none(), String::new());
        let mut plain = w.clone();
        w.tick(Orders { mark: Some(id), ..ahead });
        plain.tick(ahead);
        let quarry = |w: &World| w.spy.as_ref().unwrap().bag().unwrap().quarry.clone();
        for w in [&mut w, &mut plain] {
            for _ in 0..600 {
                let i = w.index[&id];
                (w.creatures[i].tx, w.creatures[i].ty) = (sx + 900.0, sy);
                w.tick(ahead);
            }
        }
        let t = quarry(&w).map_or(Vec::new(), |q| q.tracks);
        let went = t.windows(2).map(|p| dist(p[0].x, p[0].y, p[1].x, p[1].y)).sum::<f32>();
        let c = *w.get(id).unwrap();
        check("it leaves tracks", t.len() > 1 && went > 20.0 && t.last().map_or(false, |p| dist(p.x, p.y, c.x, c.y) < 90.0), format!("{} over {went:.0} units", t.len()));
        let p = *plain.get(id).unwrap();
        check("and doesn't know it is marked", (c.x, c.y, c.hunger, c.state) == (p.x, p.y, p.hunger, p.state), String::new());
        let mut other = w.clone();
        let second = other.quarry_at(PARA, 200.0, 60.0);
        other.tick(Orders { mark: Some(second), ..none });
        check("another takes its place", quarry(&other).map_or(false, |q| q.id == second && q.tracks.len() == 1), String::new());
        let mut dead = w.clone();
        let i = dead.index[&id];
        dead.creatures[i].health = -1.0;
        dead.creatures[i].alive = false;
        dead.ticks(1.0, none);
        let follows = quarry(&dead).is_some();
        dead.set_down(c.x + 20.0, c.y);
        dead.ticks(0.5, none);
        check("dead, he follows it to the body", follows && quarry(&dead).is_none(), String::new());
        w.weather = Weather::Mild;
        w.tick(Orders { unmark: true, ..none });
        check("and he can let it go", quarry(&w).is_none(), String::new());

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
        check("and the portal comes to life", w.portal_on().map_or(false, |t| (0.0..5.0).contains(&t)), format!("{:?}", w.portal_on()));
        w.portal_since = None;
        w.tick(none);
        check("as it does in a run carried on", w.portal_on().map_or(false, |t| (0.0..5.0).contains(&t)), format!("{:?}", w.portal_on()));
        check("and he is to show them there, with no boat yet", w.me().plot().unwrap().act == Act::Deliver && w.me().boat.is_none(), format!("{:?}", w.me().plot().unwrap().act));
        // (a run from before the betrayal was built had a boat on its way by now)
        w.me().boat = Some(Boat { air: false, comes: w.time + 100.0, leaves: w.time + 200.0, told: 0 });
        w.me().plot_mut().unwrap().act = Act::Eggs;
        w.tick(none);
        check("so has a run from before that", w.me().plot().unwrap().act == Act::Deliver && w.me().boat.is_none(), String::new());

        // blood
        let mut w = base.clone();
        {
            let carn: Vec<usize> = (0..NSP).filter(|&sp| SPECIES[sp].diet == Diet::Carn).collect();
            let two: Vec<usize> = poach::WANTS.iter().filter(|q| q.1 == 2).map(|q| q.0).collect();
            check("two of every carnivore are wanted, and one of four giants", carn.len() == two.len() && carn.iter().all(|sp| two.contains(sp)) && poach::WANTS.iter().filter(|q| q.1 == 1).count() == 4, format!("{carn:?}"));
        }
        let t = w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap();
        (t.wants, t.got) = (poach::WANTS.to_vec(), 5);
        let body = |w: &mut World, sp: usize| { let (x, y) = (w.me().x, w.me().y); w.carcasses.push(Carcass { x: x + 12.0, y, meat: 200.0, max: 200.0, sp, age: 0.0, heading: 0.0, scale: 1.0, charred: false }); };
        let cut = |w: &mut World| { w.tick(Orders { take_apart: true, ..none }); w.ticks(2.4, none); };
        let has = |w: &World| w.spy.as_ref().unwrap().tale().unwrap().blood.len();
        w.me().kit.raw = 4;
        body(&mut w, UTAH);
        let told = w.spy_prompt();
        cut(&mut w);
        check("F takes blood, and the prompt says so", has(&w) == 1 && w.me().kit.raw == 4 && told.as_ref().map_or(false, |p| p.contains("[F] Take a Utahraptor blood sample")), format!("{told:?}, {:?}", w.me().tale().unwrap().blood_count()));
        w.me().kit.raw = 0;
        let told = w.spy_prompt();
        cut(&mut w);
        let once = has(&w) == 1 && !told.as_ref().map_or(false, |p| p.contains("[F]"));
        w.tick(Orders { machete: true, ..none });
        w.ticks(3.4, none);
        check("a body gives it once, and still has its meat", once && w.me().kit.raw == 1, format!("{told:?}, {} samples, {} meat", has(&w), w.me().kit.raw));
        // by a campfire, F is for the blood first
        {
            let mut w = w.clone();
            w.carcasses.clear();
            body(&mut w, DEINO);
            let (x, y) = (w.me().x, w.me().y);
            w.me().kit.fires.push(kit::Fire::lit(x - 10.0, y));
            let told = w.spy_prompt().unwrap_or_default();
            cut(&mut w);
            let lit = w.me().kit.fires[0].left > 0.0;
            w.tick(Orders { take_apart: true, ..none });
            check("by a fire F takes the blood, and the next F puts it out", has(&w) == 2 && lit && w.me().kit.fires[0].left <= 0.0, told);
        }
        w.carcasses.clear();
        body(&mut w, UTAH);
        cut(&mut w);
        w.carcasses.clear();
        body(&mut w, UTAH);
        let told = w.spy_prompt().unwrap_or_default();
        cut(&mut w);
        check("another in the same place counts, and a third isn't wanted", has(&w) == 2 && !told.contains("[F]"), format!("{} samples", has(&w)));
        w.carcasses.clear();
        body(&mut w, PARA);
        cut(&mut w);
        check("nor is one that isn't on the list", has(&w) == 2, String::new());
        for (sp, n) in poach::WANTS.iter().filter(|q| q.0 != UTAH) {
            for _ in 0..*n {
                w.carcasses.clear();
                body(&mut w, *sp);
                cut(&mut w);
            }
        }
        // remains
        {
            let mut w = w.clone();
            w.carcasses.clear();
            w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().blood.clear();
            body(&mut w, UTAH);
            w.carcasses[0].meat = 0.4;
            w.ticks(0.2, none);
            let left = |w: &World| w.spy.as_ref().unwrap().tale().unwrap().remains.len();
            let told = w.spy_prompt().unwrap_or_default();
            check("a body eaten up leaves remains: blood, but no meat", w.carcasses.is_empty() && left(&w) == 1 && told.contains("[F]") && !told.contains("meat"), told);
            let mut aged = w.clone();
            aged.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().remains[0].age = poach::REMAINS_LAST - 0.5;
            let before = left(&aged);
            aged.ticks(1.0, none);
            check("which are gone in the end", before == 1 && left(&aged) == 0, String::new());
            let b = crate::keep::write(&w, w.spy.as_ref().unwrap(), &[], &Default::default(), (0.0, 0.0, 1.0)).unwrap();
            check("and are kept with the run", crate::keep::read(&b).unwrap().spy.tale().unwrap().remains.len() == 1, String::new());
            cut(&mut w);
            check("blood can be had from them, once", has(&w) == 1 && w.blood_at(w.spy.as_ref().unwrap()).is_none(), format!("{}", has(&w)));
            // blood from a body with meat on it doesn't come again from what is left of it
            w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().remains.clear();
            body(&mut w, DEINO);
            cut(&mut w);
            w.carcasses[0].meat = 0.4;
            w.ticks(0.2, none);
            check("nor again from the remains of one he has had", has(&w) == 2 && left(&w) == 1 && w.blood_at(w.spy.as_ref().unwrap()).is_none(), format!("{}", has(&w)));
        }
        let act = |w: &World| w.spy.as_ref().unwrap().plot().unwrap().act;
        check("with all the blood and an egg short, nothing happens yet", w.me().tale().unwrap().blood_count() == (18, 18) && act(&w) == Act::Eggs && w.portal_on().is_none(), format!("{:?}", w.me().tale().unwrap().blood_count()));
        {
            let b = crate::keep::write(&w, w.spy.as_ref().unwrap(), &[], &Default::default(), (0.0, 0.0, 1.0)).unwrap();
            let r = crate::keep::read(&b).unwrap();
            check("it is kept with the run", r.spy.tale().unwrap().blood_count() == (18, 18), String::new());
        }
        w.egg_here(VELO, 0);
        w.tick(Orders { interact: true, ..none });
        w.ticks(poach::EGG_SECS + 0.1, none);
        check("the last egg then opens the portal", act(&w) == Act::Deliver && w.portal_on().is_some(), format!("{:?}", act(&w)));

        // the Spy has none of it
        let mut w = World::alone(seed);
        w.me().kit.raw = 1;
        w.tick(Orders { throw: true, snare: true, ..none });
        check("the Spy is as he was", w.me().bag().is_none() && w.me().kit.raw == 1 && w.me().seen() == 1.0 && w.me().kit.crafts() == &kit::CRAFTS, String::new());
        println!("{}", if bad == 0 { "all egg checks passed".to_string() } else { format!("{bad} failed") });
    }

    /// Everybody he has to fear, by number: commandos and hunter killers.
    fn foes(&self) -> (usize, usize) {
        (self.squad.as_ref().map_or(0, |q| q.troops_all(self)), self.killer_ids.len())
    }

    /// Somewhere far from everyone, on dry land.
    fn hides_away(&mut self) {
        let me = self.me().id;
        let foes: Vec<(f32, f32)> = self.creatures.iter().filter(|c| c.alive && c.id != me).map(|c| (c.x, c.y)).collect();
        let mut rng = Rng::new(self.time.to_bits() as u64);
        let far = |p: &(f32, f32)| foes.iter().map(|f| dist(f.0, f.1, p.0, p.1)).fold(9000.0, f32::min);
        let at = (0..3000).map(|_| (rng.range(700.0, WORLD_W - 700.0), rng.range(700.0, WORLD_H - 700.0))).filter(|p| self.roomy_here(p.0, p.1)).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
        self.set_down(at.0, at.1);
        self.made_whole();
    }

    fn made_whole(&mut self) {
        let id = self.me().id;
        if let Some(&i) = self.index.get(&id) {
            self.creatures[i].health = HEALTH;
        }
        let s = self.me();
        (s.health, s.bleeding, s.hurt) = (HEALTH, 0.0, 100.0);
        (s.kit.food, s.kit.wet, s.kit.owed) = (1.0, 1.0, 0.0);
    }

    /// `--spy-test betrayal`: from the last egg to the boat, act by act.
    pub(super) fn betrayal_test(seed: u32) {
        let mut bad = 0;
        let mut check = |what: &str, ok: bool, told: String| {
            println!("{} {what}: {told}", if ok { "ok  " } else { "FAIL" });
            bad += !ok as u32;
        };
        let none = Orders::default();
        let e = Orders { interact: true, ..none };
        let mut w = World::poacher_alone(seed);
        let p = w.nav.as_ref().unwrap().ruins.portal.unwrap();
        let off = |w: &World| { let s = w.spy.as_ref().unwrap(); dist(s.x, s.y, p.x, p.y) };

        // the camp, before he has the eggs
        w.tick(none);
        let k = w.camp.clone().unwrap();
        let g = &k.men[k.guard];
        let a = (g.y - p.y).atan2(g.x - p.x);
        check("a dozen commandos in the camp, and five wrecks", k.men.len() == 12 && k.wrecks.iter().filter(|q| q.boat).count() == 2 && k.wrecks.len() == 5, format!("{} men, {} wrecks", k.men.len(), k.wrecks.len()));
        w.set_down(p.x + a.cos() * 330.0, p.y + a.sin() * 330.0);
        w.ticks(9.0, Orders { go: (-a.cos(), -a.sin()), ..none });
        check("the fence keeps him out", off(&w) >= betrayal::FENCE, format!("{:.0} from the portal", off(&w)));
        check("and he can speak to the one by it", w.tale_does(w.spy.as_ref().unwrap()) == Some(Does::Talk), format!("{:?}", w.spy_prompt()));
        w.tick(e);
        let first = w.me().plot().unwrap().scene;
        w.scene_over();
        w.tick(e);
        let then = w.me().plot().unwrap().scene;
        w.scene_over();
        check("who tells him to come back", (first, then) == (Some(Scene::Early), Some(Scene::Again)) && w.squad.is_none(), format!("{first:?}, {then:?}"));
        w.spared = true;
        let raptor = w.quarry_at(UTAH, 0.0, 0.0);
        let i = w.index[&raptor];
        (w.creatures[i].x, w.creatures[i].y) = (p.x + 130.0, p.y);
        w.ticks(20.0, none);
        let d = w.get(raptor).map_or(0.0, |c| dist(c.x, c.y, p.x, p.y));
        check("no dinosaur gets in", d >= betrayal::FENCE, format!("{d:.0} from the portal"));
        let shot = w.fence_stops(p.x + 500.0, p.y, std::f32::consts::PI).map_or(0.0, |d| d);
        check("nor an arrow", (shot - 285.0).abs() < 2.0, format!("stops after {shot:.0} of 500"));
        w.creatures.retain(|c| c.id != raptor);
        w.rebuild_index();
        w.spared = false;

        // the handover
        w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().got = 6;
        w.ticks(0.1, none);
        w.tick(e);
        check("with the eggs he can show them", w.me().plot().unwrap().scene == Some(Scene::Handover), format!("{:?}", w.me().plot().unwrap().act));
        w.scene_over();
        check("the fence falls, 12 men there and 8 patrols on the island", w.foes() == (60, 0) && !w.camp.as_ref().unwrap().up, format!("{:?}", w.foes()));
        let near = |w: &World| w.squad.as_ref().unwrap().men.iter().filter(|m| m.player.is_none()).filter_map(|m| w.get(m.id)).map(|c| { let s = w.spy.as_ref().unwrap(); dist(c.x, c.y, s.x, s.y) }).fold(f32::MAX, f32::min);
        w.ticks(betrayal::DRAWS - 0.3, none);
        check("they come at him, and don't shoot", w.me().health == HEALTH && w.squad.as_ref().unwrap().men.iter().filter_map(|m| m.body.as_ref()).all(|s| s.shots == 0), format!("the nearest {:.0} off", near(&w)));
        w.ticks(0.5, none);
        check("hunter killers come upon them", w.foes().1 == 8 && w.me().plot().unwrap().act == Act::Run, format!("{:?}", w.foes()));
        w.ticks(betrayal::TO_RUN - 0.6, none);
        let shots = |w: &World| w.squad.as_ref().unwrap().men.iter().filter_map(|m| m.body.as_ref()).map(|s| s.shots).sum::<u32>();
        check("for ten seconds he is unharmed even where he stands, and they fight each other", w.me().health == HEALTH && w.me().plot().unwrap().act == Act::Run && shots(&w) > 0, { let n = shots(&w); format!("health {:.0}, {n} shots", w.me().health) });
        {
            let mut v = w.clone();
            let mut t = 0.0;
            while v.me().end.is_none() && t < 60.0 {
                v.tick(none);
                t += STEP;
            }
            check("then he had better not stand there", v.me().end == Some(End::Dead), format!("{} after {t:.0} s", v.me().fate));
        }

        // saved in the thick of it
        {
            let b = crate::keep::write(&w, w.spy.as_ref().unwrap(), &[], &Default::default(), (0.0, 0.0, 1.0)).unwrap();
            let r = crate::keep::read(&b).unwrap();
            let mut v = r.island.1;
            v.spy = Some(Box::new(r.spy));
            v.manhunt_in(r.manhunt);
            let (was, now) = (w.foes(), v.foes());
            v.ticks(3.0, none);
            check("saved and opened again they are all still there", was == now && v.me().plot().unwrap().act == Act::Hunted, format!("{was:?}, then {now:?}, {} KB", b.len() / 1024));
        }

        // Sarah's first call
        w.hides_away();
        let mut t = 0.0;
        while w.me().plot().unwrap().scene.is_none() && t < 120.0 {
            w.made_whole();
            w.tick(none);
            t += STEP;
        }
        check("away from them, Sarah calls", w.me().plot().unwrap().scene == Some(Scene::First), format!("after {t:.0} s"));
        w.scene_over();

        // guns of the dead
        let one = w.squad.as_ref().unwrap().men.iter().find(|m| m.player.is_none() && w.get(m.id).map_or(false, |c| c.alive)).unwrap().id;
        let i = w.index[&one];
        (w.creatures[i].alive, w.creatures[i].cause) = (false, "gunshot");
        w.tick(none);
        let l: Vec<betrayal::Dropped> = w.dropped[w.dropped.len() - 2..].to_vec();
        w.hides_away();
        let at = (w.me().x, w.me().y);
        w.dropped = l.iter().map(|d| betrayal::Dropped { x: at.0, y: at.1, ..*d }).collect();
        w.ticks(0.1, none);
        let s = w.me();
        check("he picks up a dead man's guns", (1..=3).contains(&l[0].rounds) && (3..=10).contains(&l[1].rounds) && s.loaded == [l[0].rounds, l[1].rounds] && s.plot().unwrap().owns == [true; 2], format!("{:?} and {:?}", s.loaded, s.spare));
        w.dropped = l.iter().map(|d| betrayal::Dropped { x: at.0, y: at.1, ..*d }).collect();
        w.ticks(0.1, none);
        check("and of the next ones the rounds", w.me().spare == [l[0].rounds, l[1].rounds] && w.dropped.is_empty(), format!("{:?}", w.me().spare));
        let n = w.me().shots;
        w.tick(Orders { tool: Some(Tool::Rifle), ..none });
        w.ticks(0.6, none);
        w.tick(Orders { fire: true, ..none });
        check("and they shoot", w.me().shots == n + 1, String::new());

        // the second afternoon
        w.hides_away();
        w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * (1.0 + (14.5 - 6.0) / 24.0);
        w.ticks(1.0, none);
        let early = w.me().plot().unwrap().scene;
        w.time += DAY_SECONDS * 0.7 / 24.0;
        w.ticks(0.2, none);
        check("on the second afternoon she calls again", early.is_none() && w.me().plot().unwrap().scene == Some(Scene::Port), format!("at {}", crate::render::clock_text(w.time_of_day())));
        w.scene_over();
        w.ticks(1.0, none);
        check("and a patrol holds the port", w.squad.as_ref().unwrap().tale.as_ref().unwrap().holds.len() == 1, format!("{:?}", w.foes()));
        let dock = w.berth().unwrap().0;
        w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.45;
        w.set_down(dock.0, dock.1);
        w.made_whole();
        w.tick(e);
        check("by daylight there is no signalling", w.me().boat.is_none(), format!("{:?}", w.spy_prompt()));
        w.time = (w.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.7;
        w.tick(none);
        w.tick(e);
        let b = w.me().boat;
        check("after dark his light brings the boat", b.map_or(false, |b| (b.comes - w.time - betrayal::BOAT_TAKES).abs() < 0.1 && b.leaves - b.comes == betrayal::BOAT_WAITS), format!("{:?}", b.map(|b| (b.comes - w.time, b.leaves - w.time))));
        let night = w.clone();
        // aboard
        w.time = b.unwrap().comes + 1.0;
        w.made_whole();
        w.tick(e);
        check("he boards it with his eggs", w.me().end == Some(End::Extracted), w.me().fate.clone());
        // missed twice
        let mut w = night;
        w.hides_away();
        w.time = b.unwrap().leaves + 0.1;
        w.ticks(0.1, none);
        check("missed, it comes once more", w.me().plot().unwrap().scene == Some(Scene::Missed) && w.me().end.is_none(), format!("{:?}", w.foes()));
        w.scene_over();
        w.set_down(dock.0, dock.1);
        w.made_whole();
        w.tick(e);
        check("but not the same night", w.me().boat.is_none(), String::new());
        w.hides_away();
        w.ticks(0.5, none);
        w.time += DAY_SECONDS;
        w.set_down(dock.0, dock.1);
        w.made_whole();
        w.tick(none);
        w.tick(e);
        check("the next one", w.me().boat.is_some() && w.squad.as_ref().unwrap().tale.as_ref().unwrap().holds.len() >= 2, format!("{} groups at the port", w.squad.as_ref().unwrap().tale.as_ref().unwrap().holds.len()));
        w.hides_away();
        w.me().boat = None;
        w.time = w.me().plot().unwrap().closes + 1.0;
        w.ticks(0.1, none);
        check("and that is the end of it", w.me().end == Some(End::Left), w.me().fate.clone());
        println!("{}", if bad == 0 { "all checks of the betrayal passed".to_string() } else { format!("{bad} failed") });
    }

    /// `--spy-test manhunt`: from the betrayal to the second night, with a Poacher who hides, lying down, and moves on when he is found (ISLA_LUCKY=1:
    /// nothing hurts him, to see what goes on round him for all of the two days). How many are after him, and how he fares.
    pub(super) fn manhunt_test(seed: u32) {
        let lucky = std::env::var("ISLA_LUCKY").is_ok();
        let mut w = World::poacher_alone(seed);
        w.tick(Orders::default());
        let k = w.camp.clone().unwrap();
        let g = &k.men[k.guard];
        let a = (g.y - k.at.1).atan2(g.x - k.at.0);
        w.set_down(k.at.0 + a.cos() * 245.0, k.at.1 + a.sin() * 245.0);
        w.me().kit.bag.as_mut().unwrap().tale.as_mut().unwrap().got = 6;
        w.ticks(0.1, Orders::default());
        w.tick(Orders { interact: true, ..Default::default() });
        w.scene_over();
        let from = w.time;
        let mut marked = false;
        let mut rng = Rng::new(seed as u64);
        let (mut way, mut turn, mut told, mut lost) = (a, 0.0f32, from, 0.0);
        let began = crate::clock::Instant::now();
        while w.me().end.is_none() && w.time - from < DAY_SECONDS * 1.7 && began.elapsed().as_secs_f32() < 240.0 {
            let scene = w.me().plot().unwrap().scene;
            if let Some(q) = scene {
                println!("  {} day {}: {q:?}, {:.0} s after the betrayal", crate::render::clock_text(w.time_of_day()), w.day(), w.time - from);
                w.scene_over();
            }
            let s = w.spy.as_ref().unwrap();
            let me = (s.x, s.y);
            let near = w.creatures.iter().filter(|c| c.alive && c.id != s.id && (w.killer_ids.contains(&c.id) || w.muster.ids.contains(&c.id) || c.target_id == Some(s.id))).map(|c| (dist(c.x, c.y, me.0, me.1), (me.1 - c.y).atan2(me.0 - c.x))).min_by(|a, b| a.0.total_cmp(&b.0));
            // (from the portal he runs straight, for as long as his breath lasts)
            let bolts = w.time - from < 16.0;
            let flees = bolts || near.map_or(false, |n| n.0 < 520.0);
            if w.time - from >= 13.5 && !marked {
                marked = true;
                println!("  as the ten seconds end: {:.0} from the portal, the nearest of them {:.0} off", dist(me.0, me.1, k.at.0, k.at.1), near.map_or(0.0, |n| n.0));
            }
            turn -= STEP;
            if flees && turn < 0.0 {
                // (away from the nearest, round whatever is in the way)
                (way, turn) = (if bolts { (me.1 - k.at.1).atan2(me.0 - k.at.0) } else { near.unwrap().1 }, 0.8);
                for t in 0..12 {
                    let b = way + (t as f32 + 1.0) / 2.0 * 0.5 * if t % 2 == 0 { 1.0 } else { -1.0 } + rng.range(-0.1, 0.1);
                    if w.roomy_here(me.0 + b.cos() * 120.0, me.1 + b.sin() * 120.0) {
                        way = b;
                        break;
                    }
                }
            }
            let up = w.me().stance != Stance::Prone;
            let o = if flees { Orders { go: (way.cos(), way.sin()), sprint: true, prone: !up, dodge: !w.me().strikes.is_empty(), ..Default::default() } } else { Orders { prone: up, ..Default::default() } };
            w.tick(o);
            if lucky {
                lost += (HEALTH - w.me().health).max(0.0);
                w.made_whole();
            }
            let s = w.me();
            (s.kit.food, s.kit.wet, s.kit.owed) = (1.0, 1.0, 0.0);
            if w.time - told > DAY_SECONDS / 6.0 {
                told = w.time;
                let q = w.squad.as_ref().unwrap();
                println!("  {} day {}: {:?} alive, {} groups, {} guns lying about, health {:.0}{}", crate::render::clock_text(w.time_of_day()), w.day(), w.foes(), q.watch.groups.len(), w.dropped.len(), w.spy.as_ref().unwrap().health, if lucky { format!(", {lost:.0} lost so far") } else { String::new() });
            }
        }
        let s = w.spy.as_ref().unwrap();
        println!("island {seed}: {} after {:.0} min ({} s of computing)", if s.end.is_some() { s.fate.clone() } else { "still at large".into() }, (w.time - from) / 60.0, began.elapsed().as_secs());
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
        // three for each time remains might last (0: gone with the meat), who wander from place to place by day and night with a night's sleep, and take what they come in sight of
        const LASTS: [f32; 5] = [0.0, 450.0, 900.0, 1350.0, 1800.0];
        let mut rng = Rng::new(seed as u64 + 99);
        let place = |w: &World, rng: &mut Rng| loop { let p = (rng.range(500.0, WORLD_W - 500.0), rng.range(500.0, WORLD_H - 500.0)); if w.terrain.is_land(p.0, p.1) { break p } };
        let mut men: Vec<((f32, f32), (f32, f32), u32, Vec<u32>, Vec<f32>)> = (0..3 * LASTS.len()).map(|_| (place(&w, &mut rng), place(&w, &mut rng), 0, Vec::new(), Vec::new())).collect();
        // (every body there has been, when it died, and when there was last meat on it)
        let mut bodies: Vec<(Carcass, f32, f32)> = Vec::new();
        // (whose blood each has, from which body, and when he had it all)
        let mut blood: Vec<(Vec<(usize, f32, f32)>, Option<f32>)> = vec![Default::default(); men.len()];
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
            bodies.retain(|b| w.time - b.1 < LASTS[LASTS.len() - 1]);
            for k in &w.carcasses {
                match bodies.iter_mut().find(|b| (b.0.sp, b.0.x, b.0.y) == (k.sp, k.x, k.y)) {
                    Some(b) => b.2 = w.time,
                    None => bodies.push((*k, w.time - k.age, w.time)),
                }
            }
            if let Some(t) = w.spy.as_ref().unwrap().tale() {
                let hour = w.time_of_day() * 24.0;
                for (j, (m, b)) in men.iter_mut().zip(&mut blood).enumerate() {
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
                    let needs = |b: &[(usize, f32, f32)], k: &Carcass| poach::WANTS.iter().any(|q| q.0 == k.sp && (b.iter().filter(|f| f.0 == k.sp).count() as u32) < q.1) && !b.contains(&(k.sp, k.x, k.y));
                    let body = bodies.iter().filter(|q| q.2 >= w.time || w.time - q.1 < LASTS[j / 3]).map(|q| &q.0).filter(|k| needs(&b.0, k)).map(|k| (dist(k.x, k.y, m.0 .0, m.0 .1), k)).filter(|k| k.0 < sight).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((d, k)) = body {
                        // (bodies don't keep, so they come first)
                        m.1 = (k.x, k.y);
                        if d < 50.0 {
                            b.0.push((k.sp, k.x, k.y));
                            if b.0.len() == 18 { b.1 = Some(now) }
                        }
                    }
                    let d = dist(m.0 .0, m.0 .1, m.1 .0, m.1 .1);
                    if d < 45.0 {
                        if egg.is_none() && body.is_none() { m.1 = place(&w, &mut rng) }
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
        for (j, b) in blood.iter().enumerate() {
            let left: Vec<String> = poach::WANTS.iter().map(|q| (q, q.1 as usize - b.0.iter().filter(|f| f.0 == q.0).count())).filter(|q| q.1 > 0).map(|(q, n)| format!("{n} {}", SPECIES[q.0].name)).collect();
            println!("  remains for {:.0} s: blood from {} of 18, all after {:.1?} days; still short of {left:?}", LASTS[j / 3], b.0.len(), b.1);
        }
    }
}
