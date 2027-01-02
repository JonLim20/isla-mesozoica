// How a run of the Poacher's Tale is kept. It can last for hours over many evenings, so unlike the other saves it must stay readable when the
// game is updated (Jon, 31 Dec 2026). So everything is written with its name: a thing that is new since is given its usual value, and one that
// is no more is passed over. Each part stands by itself, so that one that can't be read (the end screen's notes, say) doesn't take the run
// with it; only the island and the Poacher have to be there.
//
// THE RULE: whatever is added to anything saved (World, Creature, Spy, Kit, Tale ...) gets `#[serde(default)]`, and nothing saved is renamed or
// changes its type (give it a new name instead). `an_old_run_still_opens` below reads a run written on 31 Dec 2026 and fails if that is
// forgotten. Never write that file anew to make the test pass: that is what players' runs look like.
// What this can't bridge: a change to the size of the map, or to the number of species.

use super::*;
use crate::sim::spy::commando::squad::betrayal::Manhunt;
use crate::sim::spy::{poach, smoke, Spy};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const MAGIC: &[u8; 8] = b"POACHER1";

/// What isn't written with the Spy himself (it would have upset his older runs).
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Rest {
    snug: crate::sim::spy::kit::Snug,
    air: smoke::Air,
    before: Vec<(usize, usize)>,
    burn: f32,
}

pub struct Run {
    pub spy: Spy,
    pub marks: Vec<(f32, f32)>,
    pub journey: spy_ui::ending::Journey,
    /// Who is after him, at the end of the tale: `World::manhunt_in` once he is on the island.
    pub manhunt: Option<Manhunt>,
    pub island: (SaveMeta, World),
}

pub fn is_one(b: &[u8]) -> bool {
    b.starts_with(MAGIC)
}

fn part<T: Serialize + ?Sized>(out: &mut Vec<u8>, name: &str, what: &T) -> Option<()> {
    let b = rmp_serde::to_vec_named(what).ok()?;
    out.push(name.len() as u8);
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(&(b.len() as u64).to_le_bytes());
    out.extend_from_slice(&b);
    Some(())
}

/// The run as it is written down.
pub fn write(w: &World, s: &Spy, marks: &[(f32, f32)], journey: &spy_ui::ending::Journey, cam: (f32, f32, f32)) -> Option<Vec<u8>> {
    let mut out = MAGIC.to_vec();
    let o = &mut out;
    part(o, "world", w)?;
    part(o, "spy", s)?;
    part(o, "satchel", s.kit.bag.as_deref()?)?;
    let k = &s.kit;
    part(o, "rest", &Rest { snug: k.snug, air: k.air.clone(), before: k.before.clone(), burn: k.burn })?;
    part(o, "cam", &cam)?;
    part(o, "marks", marks)?;
    part(o, "journey", journey)?;
    part(o, "hurt", &journey.hurt)?;
    part(o, "spite", &journey.spite)?;
    // the rest of the island, as in its own save (`island_bytes`)
    part(o, "history", &w.history)?;
    part(o, "pools", &w.pools)?;
    part(o, "ties", &w.ties_out())?;
    let (animals, nests) = w.tempers_out();
    part(o, "tempers", &animals)?;
    part(o, "nest_tempers", &nests)?;
    part(o, "dens", &w.dens_out())?;
    part(o, "stories", &w.stories)?;
    part(o, "fires", &w.fires_out())?;
    part(o, "harms", &w.harms_out())?;
    if let Some(m) = w.manhunt_out() {
        part(o, "manhunt", &m)?;
    }
    if let Some(n) = &w.nav {
        part(o, "ruins", &n.ruins)?;
        part(o, "piers", &n.ruins.piers)?;
        part(o, "planes", &n.ruins.planes)?;
        part(o, "portal", &n.ruins.portal)?;
    }
    Some(out)
}

struct Parts<'a>(std::collections::HashMap<&'a [u8], &'a [u8]>);

impl<'a> Parts<'a> {
    fn of(b: &'a [u8]) -> Option<Parts<'a>> {
        let mut b = b.strip_prefix(MAGIC)?;
        let mut all = std::collections::HashMap::new();
        while let Some((&n, rest)) = b.split_first() {
            let name = rest.get(..n as usize)?;
            let rest = &rest[n as usize..];
            let len = u64::from_le_bytes(rest.get(..8)?.try_into().ok()?) as usize;
            let end = 8usize.checked_add(len)?;
            all.insert(name, rest.get(8..end)?);
            b = &rest[end..];
        }
        Some(Parts(all))
    }

    fn get<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        match rmp_serde::from_slice(self.0.get(name.as_bytes())?) {
            Ok(v) => Some(v),
            Err(e) => {
                eprintln!("{name}: {e}");
                None
            }
        }
    }
}

pub fn read(b: &[u8]) -> Option<Run> {
    let p = Parts::of(b)?;
    let mut w: World = p.get("world")?;
    let mut spy: Spy = p.get("spy")?;
    let satchel: poach::Satchel = p.get("satchel")?;
    spy.kit.blades = Some(Default::default());
    spy.kit.bag = Some(Box::new(satchel));
    let rest: Rest = p.get("rest").unwrap_or_default();
    (spy.kit.snug, spy.kit.air, spy.kit.before, spy.kit.burn) = (rest.snug, rest.air, rest.before, rest.burn);
    if let Some(h) = p.get("history") {
        w.history = h;
    }
    w.pools = p.get("pools").unwrap_or_default();
    w.ties_in(p.get("ties").unwrap_or_default());
    if let Some(s) = p.get("stories") {
        w.stories = s;
    }
    if let Some(mut r) = p.get::<ruins::Ruins>("ruins") {
        (r.piers, r.planes, r.portal) = (p.get("piers").unwrap_or_default(), p.get("planes").unwrap_or_default(), p.get("portal").unwrap_or_default());
        w.build(r);
        w.dens_in(p.get("dens").unwrap_or_default());
    }
    w.tempers_in(p.get("tempers").unwrap_or_default(), p.get("nest_tempers").unwrap_or_default());
    if let Some(f) = p.get("fires") {
        w.fires_in(f);
    }
    w.harms_in(p.get("harms").unwrap_or_default());
    let mut journey: spy_ui::ending::Journey = p.get("journey").unwrap_or_default();
    journey.hurt = p.get("hurt").unwrap_or_default();
    journey.spite = p.get("spite").unwrap_or_default();
    let cam = p.get("cam").unwrap_or((spy.x, spy.y, 1.0));
    let meta = SaveMeta { version: SAVE_VERSION, cam, selected: None, speed: 0 };
    Some(Run { spy, marks: p.get("marks").unwrap_or_default(), journey, manhunt: p.get("manhunt"), island: (meta, w) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::dist;
    use crate::sim::spy::Orders;

    fn step(w: &mut World, o: Orders, n: usize) {
        for _ in 0..n {
            w.move_spy(&o, 0.05);
            w.step(0.05);
            w.after_spy_step();
        }
    }

    fn run() -> World {
        let mut w = World::new(3);
        assert!(w.land_poacher(12));
        let s = w.spy.as_mut().unwrap();
        s.kit.twigs = 17;
        s.kit.raw = 3;
        s.kit.burn = 0.25;
        let (x, y, id) = (s.x, s.y, s.id);
        let g = s.kit.bag.as_mut().unwrap();
        g.snares = 1;
        g.laid.push(poach::Snare { x: x + 300.0, y, age: 5.0 });
        g.bait.push(poach::Bait { x, y: y + 5000.0, raw: true, eaten: 0.0 });
        g.quarry = Some(crate::sim::spy::quarry::Quarry { id, sp: 12, r: 20.0, at: (x, y), tracks: vec![crate::sim::spy::quarry::Track { x, y, a: 0.0, age: 1.0, blood: true }] });
        let t = g.tale.as_mut().unwrap();
        t.got = 4;
        t.taken.push(poach::Taken { sp: 7, t: 3.0, x, y });
        t.eggs.push(poach::Glow { id: 4_000_000, sp: 10, x: x + 400.0, y, mother: id, until: w.time + 1000.0 });
        w
    }

    #[test]
    fn a_run_comes_back() {
        let mut w = run();
        step(&mut w, Orders { go: (1.0, 0.0), ..Default::default() }, 40);
        let s = w.spy.as_ref().unwrap();
        let t = std::time::Instant::now();
        let b = write(&w, s, &[(5.0, 6.0)], &Default::default(), (1.0, 2.0, 1.5)).unwrap();
        let wrote = t.elapsed();
        let back = read(&b).unwrap();
        println!("{} KB, written in {wrote:.0?}, read in {:.0?}", b.len() / 1024, t.elapsed() - wrote);
        for (n, p) in Parts::of(&b).unwrap().0 {
            println!("  {} {} KB", String::from_utf8_lossy(n), p.len() / 1024);
        }
        let (r, k) = (&back.spy, &back.spy.kit);
        assert_eq!((r.x, r.y, r.health, k.twigs, k.raw, k.burn, k.loot.len()), (s.x, s.y, s.health, 17, 3, s.kit.burn, s.kit.loot.len()));
        let (g, was) = (r.bag().unwrap(), s.bag().unwrap());
        assert!(g.quarry.as_ref().map_or(false, |q| q.sp == 12 && q.tracks[0].blood));
        assert_eq!((g.snares, g.laid.len(), g.bait.len(), k.blades.is_some()), (1, 1, 1, true));
        let (t, was) = (g.tale.as_ref().unwrap(), was.tale.as_ref().unwrap());
        assert_eq!((t.contract, t.got, t.taken.len(), t.eggs.len()), (12, 4, 1, was.eggs.len()));
        assert_eq!(back.marks, vec![(5.0, 6.0)]);
        let mut v = back.island.1;
        assert_eq!((v.time, v.creatures.len(), v.nests.len(), v.plants.len()), (w.time, w.creatures.len(), w.nests.len(), w.plants.len()));
        assert!(v.berth() == w.berth() && v.berth().is_some());
        // and it goes on just as it would have
        v.spy = Some(Box::new(back.spy));
        step(&mut v, Orders::default(), 40);
        assert!(v.spy.as_ref().unwrap().end.is_none());
        // (a spoilt one is refused, and so is one of the Spy's)
        assert!(read(&b[..b.len() / 2]).is_none() && read(b"SPYTALE2").is_none());
    }

    /// What is unknown is passed over, and what is missing is given its usual value.
    #[test]
    fn runs_of_other_versions_open() {
        let w = run();
        let mut b = write(&w, w.spy.as_ref().unwrap(), &[], &Default::default(), (1.0, 2.0, 1.5)).unwrap();
        part(&mut b, "patrols", &vec![1, 2, 3]).unwrap();
        // (a part that has become something else)
        part(&mut b, "journey", &"nonsense").unwrap();
        #[derive(Serialize)]
        struct Later {
            snares: u32,
            traps: Vec<u8>,
        }
        part(&mut b, "satchel", &Later { snares: 2, traps: vec![1] }).unwrap();
        let r = read(&b).unwrap();
        assert!(r.spy.bag().unwrap().snares == 2 && r.spy.bag().unwrap().laid.is_empty());
    }

    /// A run as players had them on 31 Dec 2026, but for most of its animals, left out to make it smaller.
    const OLD: &str = "assets/test/poacher_run_2026_12_31.gz";

    /// Every part of it must still be understood, not only what it takes to open it.
    #[test]
    fn an_old_run_still_opens() {
        use std::io::Read;
        let mut b = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(OLD).expect(OLD)).read_to_end(&mut b).unwrap();
        let p = Parts::of(&b).unwrap();
        fn sound<T: DeserializeOwned>(p: &Parts, name: &str) {
            if let Err(e) = rmp_serde::from_slice::<T>(p.0[name.as_bytes()]) {
                panic!("players' runs can no longer be opened: {name}: {e}. Does something new lack #[serde(default)], or has something been renamed?");
            }
        }
        sound::<World>(&p, "world");
        sound::<Spy>(&p, "spy");
        sound::<poach::Satchel>(&p, "satchel");
        sound::<Rest>(&p, "rest");
        sound::<spy_ui::ending::Journey>(&p, "journey");
        sound::<Vec<spy_ui::ending::Hurt>>(&p, "hurt");
        sound::<Vec<spy_ui::ending::Hurt>>(&p, "spite");
        sound::<ruins::Ruins>(&p, "ruins");
        // (the rest, whose types are only named where they are used, by what comes of them)
        let r = read(&b).unwrap();
        let w = r.island.1;
        assert!(!w.pools.is_empty() && !w.history.points.is_empty());
        assert!(w.nav.as_ref().map_or(false, |n| !n.ruins.piers.is_empty() && n.ruins.portal.is_some()));
        let t = r.spy.tale().unwrap();
        assert_eq!((t.contract, t.got, r.spy.kit.twigs, r.spy.kit.raw, r.marks.len()), (12, 4, 17, 3, 2));
        // (it is from before the blood samples, so it asks for none)
        assert_eq!(t.blood_count(), (0, 0));
        let mut w = w;
        w.spy = Some(Box::new(r.spy));
        step(&mut w, Orders::default(), 40);
        assert!(w.spy.is_some());
    }

    /// Wrote that run. It won't write over it, and it mustn't be made to: see THE RULE above.
    #[test]
    #[ignore]
    fn write_the_old_run() {
        use std::io::Write;
        assert!(!std::path::Path::new(OLD).exists(), "there is one, and players' runs look like it: leave it");
        let mut w = run();
        step(&mut w, Orders { go: (1.0, 0.0), ..Default::default() }, 2400);
        let mut j = spy_ui::ending::Journey::made_up(&mut w);
        let s = w.spy.as_ref().unwrap();
        let (id, x, y) = (s.id, s.x, s.y);
        (j.hurt.truncate(6), j.spite.truncate(6));
        // (the nearest hundred animals, and what they belong to)
        w.creatures.sort_by(|a, b| dist(a.x, a.y, x, y).total_cmp(&dist(b.x, b.y, x, y)));
        w.creatures.truncate(100);
        w.rebuild_index();
        assert!(w.creatures.iter().any(|c| c.id == id));
        w.pools.push(crate::sim::Pool { x: x + 900.0, y, r: 60.0, age: 0.4, life: 3.0, born: w.time });
        w.history.begin(w.hour(), [3; NSP]);
        for v in [&mut w.terrain.elev, &mut w.terrain.moisture, &mut w.terrain.flow, &mut w.terrain.depth] {
            v.iter_mut().for_each(|f| *f = (*f * 64.0).round() / 64.0);
        }
        let s = w.spy.as_mut().unwrap();
        (s.kit.twigs, s.kit.raw) = (17, 3);
        s.kit.bag.as_mut().unwrap().tale.as_mut().unwrap().got = 4;
        let b = write(&w, w.spy.as_ref().unwrap(), &[(5.0, 6.0), (7.0, 8.0)], &j, (x, y, 1.5)).unwrap();
        std::fs::create_dir_all("assets/test").unwrap();
        let mut z = flate2::write::GzEncoder::new(std::fs::File::create(OLD).unwrap(), flate2::Compression::best());
        z.write_all(&b).unwrap();
        z.finish().unwrap();
    }
}
