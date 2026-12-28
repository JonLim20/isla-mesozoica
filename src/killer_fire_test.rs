// How hunter killers take a wildfire: whether they heed it, and whether they go there. (The rule is in killer_fire.rs.)

use super::*;

impl World {
    /// `n` hunters with nothing to go on yet, one at a time, somewhere on a dry island, and a fire lit far from him, that has a shard
    /// of his taken `known` seconds before to go by, or not. Gives how far the fire was, how it took it, and how near it came to the
    /// fire within `secs`.
    fn fire_trials(base: &World, n: usize, known: Option<f32>, secs: f32) -> Vec<(f32, &'static str, f32)> {
        let mut dice = Rng::new(base.terrain.seed as u64 * 31 + 5);
        let mut out = Vec::new();
        let land = |w: &World, r: &mut Rng| loop {
            let p = (r.range(500.0, WORLD_W - 500.0), r.range(500.0, WORLD_H - 500.0));
            if w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) <= 0.0 && !w.indoors(p.0, p.1) {
                return p;
            }
        };
        while out.len() < n {
            let mut w = base.clone();
            // (he keeps still, far from it all)
            let (him, its, spot) = (land(&w, &mut dice), land(&w, &mut dice), land(&w, &mut dice));
            if dist(him.0, him.1, spot.0, spot.1) < 3000.0 || dist(him.0, him.1, its.0, its.1) < 3000.0 || !w.clone().start_fire(spot.0, spot.1, 60.0) {
                continue;
            }
            w.set_down(him.0, him.1);
            let id = w.one_hunter((its.1 - him.1).atan2(its.0 - him.0), dist(him.0, him.1, its.0, its.1));
            if let Some(t) = known {
                let mut h = w.hunt.take().unwrap();
                w.learn(&mut h, 0, Clue { what: Sign::Shard, x: him.0, y: him.1, err: 15.0, at: w.time, head: None });
                w.hunt = Some(h);
                w.ticks(t, Default::default());
            }
            w.wild.wet = 0.1;
            let Some(c) = w.get(id).copied() else { continue };
            let far = dist(c.x, c.y, spot.0, spot.1);
            if !w.start_fire(spot.0, spot.1, 60.0) {
                continue;
            }
            w.ticks(2.0, Default::default());
            let q = &w.hunt.as_ref().unwrap().killers[0];
            let heeds = if q.lead.map_or(false, |l| l.what == Sign::Wildfire) {
                "heeded"
            } else if q.plan == Plan::Sleep && q.nap > 0.0 {
                "slept"
            } else if w.sure_elsewhere(q, spot.0, spot.1, w.time) {
                "was sure"
            } else {
                "had newer word"
            };
            let mut near = far;
            for _ in 0..secs as usize {
                w.ticks(1.0, Default::default());
                let Some(c) = w.get(id) else { break };
                near = near.min(dist(c.x, c.y, spot.0, spot.1));
            }
            out.push((far, heeds, near));
        }
        out
    }

    /// `--spy-test hunt-fires`: how often a hunter heeds a fire, and goes there. (ISLA_TRIES of each, 12.)
    pub(super) fn fire_clues(seed: u32) {
        let n = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
        let mut base = World::alone(seed);
        base.wild.stormy = 0.0;
        (base.weather, base.weather_timer, base.wild.wet) = (Weather::Dry, 1e9, 0.1);
        if base.hunt.is_none() {
            base.begin_hunt();
        }
        for known in [None, Some(5.0), Some(60.0), Some(120.0), Some(240.0), Some(480.0)] {
            let got = World::fire_trials(&base, n, known, if known.is_none() { 420.0 } else { 1.0 });
            let count = |s: &str| got.iter().filter(|g| g.1 == s).count();
            print!("FIRES island {seed}: {}, of {n} {} heeded it, {} were sure he was elsewhere, {} slept, {} had newer word", known.map_or("knew nothing".into(), |t| format!("a shard far off {t:.0} s before")), count("heeded"), count("was sure"), count("slept"), count("had newer word"));
            if known.is_none() {
                print!(", came within 700 of it {}; {}", got.iter().filter(|g| g.2 < 700.0).count(), got.iter().map(|g| format!("{:.0}>{:.0}", g.0, g.2)).collect::<Vec<_>>().join(" "));
            }
            println!();
        }
    }

    /// The rule, for `--spy-test fire`: `base` is dry, and burns at `spot`.
    pub(in crate::sim) fn fire_clue_checks(base: &World, spot: (f32, f32)) -> Vec<(&'static str, bool, String)> {
        let none = Orders::default;
        let mut w = base.clone();
        w.begin_hunt();
        // (he and it are in opposite far corners of the land from the fire, or nearly)
        let far = |w: &World, p: (f32, f32), q: (f32, f32)| {
            let mut r = Rng::new(11);
            (0..4000).map(|_| (r.range(500.0, WORLD_W - 500.0), r.range(500.0, WORLD_H - 500.0))).filter(|a| w.terrain.is_land(a.0, a.1) && w.terrain.depth_at(a.0, a.1) <= 0.0 && !w.indoors(a.0, a.1))
                .max_by(|a, b| { let f = |a: &(f32, f32)| dist(a.0, a.1, p.0, p.1).min(dist(a.0, a.1, q.0, q.1)); f(a).total_cmp(&f(b)) }).unwrap()
        };
        let him = far(&w, spot, spot);
        let its = far(&w, spot, him);
        w.set_down(him.0, him.1);
        let id = w.one_hunter((its.1 - him.1).atan2(its.0 - him.0), dist(him.0, him.1, its.0, its.1));
        let off = w.get(id).map_or(0.0, |c| dist(c.x, c.y, spot.0, spot.1));
        let light = |w: &mut World, secs: f32| { w.start_fire(spot.0, spot.1, 60.0); w.ticks(secs, none()); };
        let shard = |w: &mut World, at: (f32, f32)| {
            let mut h = w.hunt.take().unwrap();
            w.learn(&mut h, 0, Clue { what: Sign::Shard, x: at.0, y: at.1, err: 15.0, at: w.time, head: None });
            w.hunt = Some(h);
        };
        let took = |w: &mut World| { let q = w.hunter(id); (q.lead.map(|l| l.what), q.guesses.iter().filter(|g| dist(g.x, g.y, spot.0, spot.1) < 600.0).count()) };
        let mut out = Vec::new();
        let mut a = w.clone();
        light(&mut a, 3.0);
        let (lead, n) = took(&mut a);
        out.push(("a hunter sees a wildfire from across the island", off > 5000.0 && lead == Some(Sign::Wildfire) && (w.hunter(id).guesses.len() * 3 / 10..w.hunter(id).guesses.len() * 7 / 10).contains(&n), format!("from {off:.0} away, led by {lead:?}, {n} of 240 guesses there")));
        let mut b = w.clone();
        shard(&mut b, him);
        b.ticks(20.0, none());
        light(&mut b, 3.0);
        let (lead, n) = took(&mut b);
        out.push(("and ignores it when it is sure he is elsewhere", lead == Some(Sign::Shard) && n < 5, format!("20 s after a shard {:.0} from the fire: led by {lead:?}, {n} guesses at the fire", dist(him.0, him.1, spot.0, spot.1))));
        let mut c = w.clone();
        shard(&mut c, (spot.0 + 300.0, spot.1));
        c.ticks(20.0, none());
        light(&mut c, 3.0);
        let (lead, n) = took(&mut c);
        out.push(("but not where it thinks he is anyway", lead == Some(Sign::Wildfire), format!("20 s after a shard 300 from the fire: led by {lead:?}, {n} guesses there")));
        let mut d = w.clone();
        (d.hunter(id).plan, d.hunter(id).nap) = (Plan::Sleep, 1e3);
        light(&mut d, 4.0);
        let asleep = took(&mut d).0;
        d.hunter(id).nap = 0.0;
        d.ticks(3.0, none());
        let woken = took(&mut d).0;
        out.push(("asleep it sees it only when it wakes", asleep.is_none() && woken == Some(Sign::Wildfire) && !d.wild.quiet(), format!("asleep {asleep:?}, awake {woken:?}")));
        out
    }
}
