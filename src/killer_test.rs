// Checks of the hunter killers (killer.rs, killer_fight.rs), without a window:
//   --spy-test hunters        what each part of them must and must not do (ISLA_SEED)
//   --spy-test hunt-sim       a whole mission played by a stand-in (ISLA_PLAYER=careful|ordinary|fighter|oblivious, ISLA_KILLERS=off
//                             to leave them out); one line of JSON at the end. tools/hunt_sims.py plays many and sums them up.
//   --spy-test hunt-replay    a player's recorded steps (ISLA_PATH=file of `t x y` lines) with the hunters after him
//
// The stand-in knows of a hunter only what the game shows a player: whether it is in his sight (`Spy::recalls`), and the sound of
// the rifle charging. He reacts after a moment, and not always rightly; how quickly and how well is the style's.
#[path = "killer_fire_test.rs"]
mod fire_test;

use super::*;
use crate::sim::spy::killer::fight::*;
use crate::sim::spy::killer::*;
use std::cell::RefCell;
#[path = "killer_sneak.rs"]
mod killer_sneak;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    /// Keeps to roads, creeps when one is about, runs from a fight and shoots only when he must.
    Careful,
    /// Goes straight for the shards; shoots back, dodges now and then.
    Ordinary,
    /// Goes for them.
    Fighter,
    /// Does nothing about them at all.
    Oblivious,
}

struct Pilot {
    style: Style,
    rng: Rng,
    /// When he will roll: worked out as he hears the rifle charge.
    roll_at: f32,
    heard: f32,
    seen_at: f32,
    blow_at: f32,
    side: f32,
    side_t: f32,
    hide: Option<(f32, f32)>,
    until: f32,
    fights: u32,
    shots0: u32,
    near: f32,
    hp: f32,
    told: f32,
    /// Whether he minds the green pulses in the air, and from when.
    green: Option<(bool, f32)>,
    /// The health of each hunter, to tell when something harms it.
    hunters: std::collections::HashMap<u32, f32>,
}

thread_local!(static PILOT: RefCell<Option<Pilot>> = RefCell::new(None));

fn pilot(style: Style, seed: u32, until: f32) {
    PILOT.with(|p| *p.borrow_mut() = Some(Pilot { style, rng: Rng::new(seed as u64 * 77 + 5), roll_at: -1.0, heard: -1e9, seen_at: -1e9, blow_at: -1.0, side: 1.0, side_t: 0.0, hide: None, until, fights: 0, shots0: 0, near: 1e9, hp: 100.0, told: 0.0, green: None, hunters: Default::default() }));
}

pub(super) fn overdue(w: &World) -> bool {
    PILOT.with(|p| p.borrow().as_ref().map_or(false, |p| w.time > p.until))
}

/// How dear a step here is to him: a careful man takes the road.
pub(super) fn prefers(w: &World, x: f32, y: f32) -> f32 {
    PILOT.with(|p| match p.borrow().as_ref() {
        Some(p) if p.style == Style::Careful && w.takes_prints(x, y) > 0.0 => 1.6,
        _ => 1.0,
    })
}

/// How far round from straight away from the nearest animal after it a hunter's goal lies.
fn by_angle(c: &Creature, goal: (f32, f32), w: &World) -> String {
    let q = w.creatures.iter().filter(|q| q.alive && (q.target_id == Some(c.id) || q.irate_at == Some(c.id))).min_by(|a, b| dist(a.x, a.y, c.x, c.y).total_cmp(&dist(b.x, b.y, c.x, c.y)));
    let Some(q) = q else {
        let near: Vec<String> = w.creatures.iter().filter(|q| q.alive && q.id != c.id && dist(q.x, q.y, c.x, c.y) < 160.0).map(|q| format!("{} {:.0} {:?}", q.def().name, dist(q.x, q.y, c.x, c.y), q.state)).collect();
        return format!("nothing after it, near it {near:?}");
    };
    let turn = (goal.1 - c.y).atan2(goal.0 - c.x) - (c.y - q.y).atan2(c.x - q.x);
    let turn = turn.sin().atan2(turn.cos()).abs();
    format!("its goal {:.0} degrees from straight away", turn.to_degrees())
}

/// After each step, before the sounds are cleared: did he hear the rifle charge?
pub(super) fn listens(w: &mut World) {
    PILOT.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return };
        let Some(s) = w.spy.as_ref() else { return };
        if std::env::var("ISLA_SHOW").is_ok() {
            let i = w.index.get(&s.id).map_or(0.0, |&i| w.creatures[i].health);
            if (i - p.hp).abs() > 1.0 || p.told + 5.0 < w.time {
                let near: Vec<String> = w.creatures.iter().filter(|q| q.target_id == Some(s.id) || q.irate_at == Some(s.id)).map(|q| format!("{} {:.0}{}", q.def().name, dist(q.x, q.y, s.x, s.y), if w.is_killer(q.id) { " KILLER" } else { "" })).collect();
                println!("T {:.0} hp {i:.0} (was {:.0}) by '{}' bleed {:.2} bandages {} ({:.1}) ammo {} speed {:.0} stamina {:.1} hunters {:?} after him: {}", w.time, p.hp, s.by, s.bleeding, s.bandages, s.bandage_t, s.ammo_for(0) + s.ammo_for(1), w.index.get(&s.id).map_or(0.0, |&i| w.creatures[i].vx.hypot(w.creatures[i].vy)), s.stamina, w.hunt.as_ref().map(|h| h.killers.iter().filter_map(|k| w.get(k.id).map(|c| (format!("{:?}", k.plan), dist(c.x, c.y, s.x, s.y) as i32))).collect::<Vec<_>>()), near.join(", "));
                p.told = w.time;
            }
            p.hp = i;
            // (and what other animals do to the hunters)
            for k in w.hunt.iter().flat_map(|h| h.killers.iter()) {
                let Some(c) = w.get(k.id) else { continue };
                let had = p.hunters.insert(k.id, c.health).unwrap_or(c.health);
                if had - c.health > 4.0 {
                    let by: Vec<String> = w.creatures.iter().filter(|q| q.alive && (q.target_id == Some(c.id) || q.irate_at == Some(c.id))).map(|q| format!("{} {:.0} off, {:?}, hp {:.0}{}", q.def().name, dist(q.x, q.y, c.x, c.y), q.state, q.health, if w.is_dazed(q.id) { ", held" } else { "" })).collect();
                    let to = by_angle(c, k.goal, w);
                    println!("H {:.0} hunter {} {:?} hp {had:.0} to {:.0}, goes {:.0}, {to}: {} | beam {:?} stunned {} threat {:?}", w.time, k.id, k.plan, c.health, c.speed_now, by.join("; "), k.arms.beam.map(|b| (b.at, (b.t * 100.0) as i32)), w.is_dazed(k.id), k.arms.threat);
                }
            }
        }
        for c in &s.cues {
            if let ("killer_charge", Some((x, y, reach))) = (c.name, c.at) {
                if dist(x, y, s.x, s.y) < reach * 0.8 {
                    p.heard = w.time;
                    // (when to roll is a matter of practice; one who is new to it often doesn't)
                    let (does, sd) = match p.style {
                        Style::Careful => (0.8, 0.2),
                        Style::Ordinary => (if p.fights < 2 { 0.45 } else { 0.7 }, 0.26),
                        Style::Fighter => (0.85, 0.17),
                        Style::Oblivious => (0.0, 1.0),
                    };
                    p.fights += 1;
                    p.roll_at = if p.rng.chance(does) { w.time + normal(&mut p.rng, 1.28, sd) } else { -1.0 };
                }
            }
        }
        if let Some(h) = &w.hunt {
            for k in &h.killers {
                if let Some(c) = w.get(k.id) {
                    p.near = p.near.min(dist(c.x, c.y, s.x, s.y));
                }
            }
        }
    });
}

/// Someone who opens by fanning the revolver, empties the rifle after it, and goes after it with what he has left.
fn opener(w: &World, id: u32, t: f32, n: u32) -> Orders {
    let (Some(s), Some(c)) = (w.spy.as_ref(), w.get(id)) else { return Orders::default() };
    let (d, to) = (dist(c.x, c.y, s.x, s.y), (c.y - s.y).atan2(c.x - s.x));
    let sees = d < 620.0 && w.view_share(s.x, s.y, c.x, c.y) > 0.0 && w.line_of_sight(s.x, s.y, c.x, c.y);
    // (his hand isn't quite steady: about six in ten hit)
    let miss = ((t * 7.0 + n as f32).sin() + (t * 17.0 + n as f32 * 2.0).sin()) * 0.045;
    let a = to + miss;
    let gun = if s.loaded[0] == GUNS[0].holds || (s.fanning && s.loaded[0] > 0) { 0 } else if s.ammo_for(1) > 0 { 1 } else { 0 };
    let go = if !sees || d > 160.0 { (to.cos(), to.sin()) } else { ((to + 1.57).cos(), (to + 1.57).sin()) };
    Orders {
        go,
        look: Some((s.x + a.cos() * d, s.y + a.sin() * d)),
        tool: Some(if gun == 0 { Tool::Revolver } else { Tool::Rifle }),
        aim: gun == 0 && sees && d < 170.0 && s.loaded[0] == GUNS[0].holds,
        fire: sees && (gun == 1 || s.loaded[0] < GUNS[0].holds),
        reload: s.loaded[gun] == 0,
        dodge: s.strikes.iter().any(|_| (t * 3.0) as u32 % 2 == 0),
        bandage: !sees && s.bleeding > 0.0 && s.bandage_t <= 0.0,
        ..Default::default()
    }
}

/// Jon's trick, by his recordings of 28 Dec 2026: he lets it come near, fans the revolver, has smoke ready for its charge and the rifle for it
/// as it stands stunned.
fn combo(w: &World, id: u32, t: f32, n: u32) -> Orders {
    let (Some(s), Some(c)) = (w.spy.as_ref(), w.get(id)) else { return Orders::default() };
    let d = dist(c.x, c.y, s.x, s.y);
    let full = s.loaded[0] == GUNS[0].holds;
    let mut o = opener(w, id, t, n);
    if full && s.shots == 0 && t < 20.0 {
        (o.go, o.aim, o.fire) = ((0.0, 0.0), o.aim && d < 100.0, false);
    }
    // (its teeth, or the smoke as it comes at him)
    o.dodge |= s.shots >= GUNS[0].holds as u32 && s.kit.smoke_ready() && d < 72.0;
    o
}

/// What he does about a hunter he knows of. True if it takes up his hands and feet.
pub(super) fn minds_killers(w: &mut World, o: &mut Orders) -> bool {
    PILOT.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return false };
        if p.style == Style::Oblivious {
            return false;
        }
        let now = w.time;
        let seen = w.killer_seen();
        let s = w.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        let teeth = s.strikes.iter().any(|k| w.is_killer(k.0));
        // the roll out of a pulse he has heard coming
        if p.roll_at > 0.0 && now >= p.roll_at {
            p.roll_at = -1.0;
            if let Some((id, _)) = seen {
                let c = w.get(id).unwrap();
                let a = (c.y - y).atan2(c.x - x) + std::f32::consts::FRAC_PI_2 * p.side;
                o.go = (a.cos(), a.sin());
            }
            o.dodge = true;
            return true;
        }
        // green pulses: he steps out of the way of those that fly straight, once he has seen that they do
        let greens = w.hunt.as_ref().map_or(Vec::new(), |h| h.show.greens.clone());
        if greens.is_empty() {
            p.green = None;
        }
        if greens.iter().any(|g| g.set) {
            let (does, late) = match p.style { Style::Careful => (0.85, 0.12), Style::Ordinary => (0.6, 0.2), _ => (0.85, 0.12) };
            let (does, from) = *p.green.get_or_insert_with(|| (p.rng.chance(does), now + p.rng.range(late, late + 0.2)));
            if does && now >= from {
                if let Some((a, off)) = greens.iter().filter(|g| g.set).filter_map(|g| {
                    let (dx, dy) = (x - g.x, y - g.y);
                    let (on, off) = (dx * g.a.cos() + dy * g.a.sin(), dy * g.a.cos() - dx * g.a.sin());
                    (on > 0.0 && on < 130.0 && off.abs() < 24.0).then_some((g.a, off, on))
                }).min_by(|a, b| a.2.total_cmp(&b.2)).map(|v| (v.0, v.1)) {
                    let side = a + std::f32::consts::FRAC_PI_2 * if off >= 0.0 { 1.0 } else { -1.0 };
                    o.go = (side.cos(), side.sin());
                    o.sprint = true;
                    o.dodge = off.abs() < 12.0;
                    return true;
                }
            }
        }
        if teeth && p.blow_at < 0.0 {
            p.blow_at = now + normal(&mut p.rng, 0.27, 0.07).max(0.12);
        }
        if p.blow_at > 0.0 && now >= p.blow_at {
            p.blow_at = -1.0;
            if p.rng.chance(match p.style { Style::Careful => 0.7, Style::Ordinary => 0.6, _ => 0.8 }) {
                o.dodge = true;
            }
        }
        // (another animal at his throat comes first)
        if s.strikes.iter().any(|q| !w.is_killer(q.0)) {
            o.dodge = true;
        }
        if let Some(t) = w.after_him() {
            if t.2 < 160.0 && seen.map_or(true, |q| q.1 > t.2) && !w.killer_ids.iter().any(|i| w.get(*i).map_or(false, |c| dist(c.x, c.y, t.0, t.1) < 2.0)) {
                return false;
            }
        }
        let Some((id, d)) = seen else {
            // out of sight: hands to the wound, then on with it
            if s.bleeding > 0.0 && s.bandages > 0 && s.bandage_t <= 0.0 && now - p.heard > 2.0 {
                o.bandage = true;
                o.go = (0.0, 0.0);
                return true;
            }
            if s.bandage_t > 0.0 {
                o.go = (0.0, 0.0);
                return true;
            }
            if now - p.seen_at < 9.0 && p.style != Style::Fighter {
                // (he keeps moving away from where it was)
                o.sprint = true;
                if let Some(h) = p.hide {
                    if dist(h.0, h.1, x, y) > 20.0 {
                        o.go = (h.0 - x, h.1 - y);
                        return true;
                    }
                }
            }
            return false;
        };
        if now - p.seen_at > 8.0 {
            p.hide = None;
        }
        p.seen_at = now;
        let c = *w.get(id).unwrap();
        if now > p.side_t {
            p.side_t = now + p.rng.range(0.7, 1.8);
            p.side = if p.rng.chance(0.5) { 1.0 } else { -1.0 };
        }
        let charging = now - p.heard < 1.5;
        // (a wound kills as surely: he sees to it between two pulses, if it keeps off)
        if (s.bandage_t > 0.0 || (s.bleeding > 0.0 && s.bandages > 0 && s.health < 70.0)) && !teeth && !charging && d > 130.0 {
            o.bandage = s.bandage_t <= 0.0;
            o.go = (0.0, 0.0);
            return true;
        }
        let has = s.ammo_for(0) + s.ammo_for(1) > 0;
        let bold = match p.style {
            Style::Careful => d < 160.0,
            Style::Ordinary => d < 420.0,
            _ => d < 560.0,
        };
        let toward = (c.y - y).atan2(c.x - x);
        // aim: a hand's breadth or more off, the more the less practised
        let miss = normal(&mut p.rng, 0.0, match p.style { Style::Fighter => 0.03, Style::Ordinary => 0.055, _ => 0.05 });
        o.look = Some((x + (toward + miss).cos() * d, y + (toward + miss).sin() * d));
        let gun = if s.ammo_for(0) > 0 && d < 220.0 && std::env::var("ISLA_GUN").as_deref() != Ok("rifle") { 0 } else if s.ammo_for(1) > 0 { 1 } else { 0 };
        o.tool = Some(if gun == 0 { Tool::Revolver } else { Tool::Rifle });
        // (after a few that rang off its plates he keeps the rest for when it is open, or close)
        let open = charging || ((y - c.y).atan2(x - c.x) - c.heading).cos() < 0.36;
        // (and some he keeps for the beasts)
        let has = has && (p.style == Style::Fighter || s.ammo_for(0) + s.ammo_for(1) > 15 || d < 70.0);
        if has && bold && (p.style == Style::Fighter || open || d < 150.0) {
            o.fire = true;
            o.reload = s.loaded[gun] == 0;
        }
        let strafe = toward + std::f32::consts::FRAC_PI_2 * p.side;
        o.go = match p.style {
            Style::Fighter if d > 200.0 && !charging => (toward.cos() + strafe.cos() * 0.6, toward.sin() + strafe.sin() * 0.6),
            Style::Careful => {
                // behind the nearest wall or rock, away from it
                if p.hide.map_or(true, |h| dist(h.0, h.1, x, y) < 15.0) {
                    let mut best = (f32::MAX, None);
                    for k in 0..24 {
                        for r in [70.0f32, 140.0, 240.0, 360.0] {
                            let a = k as f32 * 0.2618;
                            let q = (x + a.cos() * r, y + a.sin() * r);
                            if w.terrain.is_land(q.0, q.1) && !w.wall_between(x, y, q.0, q.1) && (w.view_share(c.x, c.y, q.0, q.1) <= 0.0 || !w.line_of_sight(c.x, c.y, q.0, q.1)) {
                                let v = r + if dist(q.0, q.1, c.x, c.y) < d { 200.0 } else { 0.0 };
                                if v < best.0 {
                                    best = (v, Some(q));
                                }
                            }
                        }
                    }
                    p.hide = best.1.or(Some((x - toward.cos() * 200.0, y - toward.sin() * 200.0)));
                }
                o.sprint = !o.fire;
                let h = p.hide.unwrap();
                (h.0 - x, h.1 - y)
            }
            _ => (strafe.cos() - toward.cos() * 0.3, strafe.sin() - toward.sin() * 0.3),
        };
        true
    })
}

/// A fight for the film (`--spy-test hunt-film` looks for one, ISLA_FILM films it): which roll of the dice (ISLA_TRY), at what hour
/// (ISLA_HOUR), when he makes for a house (ISLA_HOUSE, seconds), and for how long it goes on (ISLA_SECS).
struct Clip {
    t: f32,
    secs: f32,
    house: Option<f32>,
    way: Vec<(f32, f32)>,
    left: f32,
}

thread_local!(static CLIP: RefCell<Option<Clip>> = RefCell::new(None));

fn env_num(name: &str) -> Option<f32> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

impl World {
    pub fn film_begins(&mut self) -> bool {
        self.film_of(env_num("ISLA_TRY").unwrap_or(0.0) as u32, env_num("ISLA_HOUR"), env_num("ISLA_HOUSE"), env_num("ISLA_SECS").unwrap_or(40.0))
    }

    fn film_of(&mut self, n: u32, hour: Option<f32>, house: Option<f32>, secs: f32) -> bool {
        self.rng = Rng::new(n as u64 * 977 + 3);
        if !self.open_room() {
            return false;
        }
        if let Some(h) = hour {
            self.room_hour(h);
        }
        self.hunt.as_mut().unwrap().reroll(n as u64 * 7 + 1);
        // (each from another side)
        self.me().aim = n as f32 * 1.7;
        self.room_hunter();
        self.weather = Weather::Mild;
        pilot(if std::env::var("ISLA_PLAYER").as_deref() == Ok("careful") { Style::Careful } else { Style::Ordinary }, n, f32::MAX);
        CLIP.with(|c| *c.borrow_mut() = Some(Clip { t: 0.0, secs, house, way: Vec::new(), left: 16.0 }));
        true
    }

    /// A step of it. False when it is over.
    pub fn film_goes_on(&mut self) -> bool {
        let Some(mut q) = CLIP.with(|c| c.borrow_mut().take()) else { return false };
        q.t += STEP;
        let (x, y) = self.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
        let mut o = Orders::default();
        // into a house, and out again after a while
        let hides = q.house.map_or(false, |t| q.t > t) && q.left > 0.0;
        if hides && q.way.is_empty() {
            let nav = self.nav.clone().unwrap();
            let mut near: Vec<(f32, (f32, f32))> = nav.ruins.buildings.iter().flat_map(|b| b.rooms.iter().map(move |r| { let m = r.mid(); b.to_world(m.0, m.1) })).map(|p| (dist(p.0, p.1, x, y), p)).filter(|p| p.0 < 420.0).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            q.way = near.iter().take(8).find_map(|p| self.footpath((x, y), p.1, 7.0, 200.0)).unwrap_or_default();
            if q.way.is_empty() {
                q.house = None;
            }
        }
        if hides && !q.way.is_empty() {
            q.left -= if self.indoors(x, y) { STEP } else { 0.0 };
            while q.way.len() > 1 && dist(q.way[0].0, q.way[0].1, x, y) < 9.0 {
                q.way.remove(0);
            }
            let p = q.way[0];
            if dist(p.0, p.1, x, y) > 8.0 {
                (o.go, o.sprint) = ((p.0 - x, p.1 - y), !self.indoors(x, y));
            }
        } else if !minds_killers(self, &mut o) {
            // (he looks about for it)
            let a = q.t * 1.3;
            o.look = Some((x + a.cos() * 200.0, y + a.sin() * 200.0));
        }
        // (ISLA_HOLD: he holds his fire for so long)
        o.fire &= q.t > env_num("ISLA_HOLD").unwrap_or(0.0);
        self.tick(o);
        let on = q.t < q.secs && self.spy.as_ref().map_or(false, |s| s.end.is_none()) && !self.killer_ids.is_empty();
        if std::env::var("ISLA_SHOW").is_ok() && (q.t / STEP).round() as i32 % 90 == 0 {
            println!("CLIP {:.0} s, him at {x:.1} {y:.1}, the hunter at {:?}", q.t, self.killer_ids.first().and_then(|i| self.get(*i)).map(|c| (c.x, c.y)));
        }
        CLIP.with(|c| *c.borrow_mut() = Some(q));
        on
    }

    /// Many fights in the testing room, begun as the player finds it: when it first makes off and how hurt, what it dies of, what it gets
    /// to use. ISLA_TRIES, ISLA_PLAYER=ordinary (else one who hardly misses), ISLA_GUN=rifle, ISLA_SECS, ISLA_SHOW.
    fn rooms(seed: u32) {
        super::spy::test_room::pulses(std::env::var("ISLA_STRONGER").map_or(true, |v| v != "off"));
        let mut base = World::new(seed);
        if !base.open_room() {
            println!("no room on island {seed}");
            return;
        }
        let (tries, secs) = (env_num("ISLA_TRIES").unwrap_or(40.0) as u32, env_num("ISLA_SECS").unwrap_or(120.0));
        let style = if std::env::var("ISLA_PLAYER").as_deref() == Ok("ordinary") { Style::Ordinary } else { Style::Fighter };
        let show = std::env::var("ISLA_SHOW").is_ok();
        // (Jon's way, by his recordings of 27 Dec 2026: he opens by fanning the revolver, empties the rifle after it, and goes after it as it runs)
        let tricks = std::env::var("ISLA_PLAYER").as_deref() == Ok("combo");
        let opens = tricks || std::env::var("ISLA_PLAYER").as_deref() == Ok("opener");
        // (its health 5 s after his first shot, fights in which it did nothing to him before it first made off, and what he took off it at its meals)
        let (mut after5, mut opened, mut idle, mut at_meals, mut meals_hit) = (0.0, 0, 0, 0.0, 0);
        // (sums: first making off and its health then, seconds in its fights, its deaths and those as it fled, his, his harm, and its weapons)
        let (mut off, mut off_hp, mut offs, mut fought, mut died, mut fled, mut unarmed, mut his, mut harm, mut lasted) = (0.0, 0.0, 0, 0.0, 0, 0, 0, 0, 0.0, 0.0);
        let mut used = [0u32; 11];
        let (mut cuts, mut gone, mut played) = (0, 0.0f32, 0.0f32);
        let mut roars = 0;
        // (seconds in which he sees it run from him with its back to him; times it is off for good; seconds from giving ground to its next blow or shot)
        let (mut backs, mut offs_n, mut gaps, mut gap_n) = (0.0f32, 0, 0.0f32, 0);
        let (mut tried, mut dropped) = ([0u32; plays::ALL.len()], 0);
        let (mut chose, mut turned) = ([0u32; 2], 0u32);
        for n in 0..tries {
            let mut w = base.clone();
            w.rng = Rng::new(n as u64 * 977 + 3);
            w.hunt.as_mut().unwrap().reroll(n as u64 * 7 + 1);
            w.me().aim = n as f32 * 1.7;
            // (so many bursts of his it has met already: killer_plays.rs)
            w.hunt.as_mut().unwrap().book.bursts = env_num("ISLA_BURSTS").unwrap_or(0.0) as u32;
            w.hunt.as_mut().unwrap().book.smokes = env_num("ISLA_SMOKES").unwrap_or(0.0) as u32;
            w.room_hunter();
            pilot(style, n, f32::MAX);
            let id = w.killer_ids[0];
            if tricks {
                // (it has come as near as he lets it, in his sight, as in each of those fights)
                let (x, y) = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let at = (0..40).map(|i| { let a = n as f32 + i as f32 * 0.7; (x + a.cos() * 90.0, y + a.sin() * 90.0) }).find(|p| w.terrain.is_land(p.0, p.1) && !w.indoors(p.0, p.1) && w.view_share(x, y, p.0, p.1) > 0.0 && w.line_of_sight(x, y, p.0, p.1));
                if let (Some(p), Some(&j)) = (at, w.index.get(&id)) {
                    (w.creatures[j].x, w.creatures[j].y) = p;
                    w.me().aim = (p.1 - y).atan2(p.0 - x);
                }
            }
            let (mut t, mut first, mut plan) = (0.0, None, Plan::Fight);
            let mut began = None::<f32>;
            let (mut gave, mut did) = (None::<f32>, 0);
            // (how often the music of the fight left off and began again, and for how long it was away)
            let (mut score, mut away) = (crate::killer_music::Score::new(), None::<f32>);
            while t < secs && w.spy.as_ref().unwrap().end.is_none() && w.get(id).map_or(false, |c| c.alive) {
                let mut o = Orders::default();
                let (x, y) = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                if !minds_killers(&mut w, &mut o) {
                    let a = t * 1.3;
                    o.look = Some((x + a.cos() * 200.0, y + a.sin() * 200.0));
                }
                if opens {
                    o = if tricks { combo(&w, id, t, n) } else { opener(&w, id, t, n) };
                }
                w.weather = Weather::Mild;
                let (was, fed) = (w.get(id).map_or(0.0, |c| c.health), w.hunter(id).plan == Plan::Feed);
                w.tick(o);
                t += STEP;
                let is = w.get(id).map_or(0.0, |c| c.health.max(0.0));
                if fed && is < was - 0.5 {
                    at_meals += was - is;
                    meals_hit += 1;
                }
                if began.is_none() && w.spy.as_ref().map_or(false, |s| s.shots > 0) {
                    began = Some(t);
                }
                if began.map_or(false, |b| t >= b + 5.0 && t < b + 5.0 + STEP * 0.99) {
                    (after5, opened) = (after5 + is, opened + 1);
                }
                let on = score.follow(&w, STEP, STEP, false).map_or(false, |p| p.name == "music_hunter_fight_loop");
                match (on, away) {
                    (true, Some(s)) if s > 0.0 => (cuts, gone, away) = (cuts + 1, gone + s, Some(0.0)),
                    (true, _) => away = Some(0.0),
                    (false, Some(s)) => away = Some(s + STEP),
                    _ => {}
                }
                played += on as u32 as f32 * STEP;
                let Some(k) = w.hunt.as_ref().unwrap().killers.iter().find(|k| k.id == id) else { break };
                if show && (t / STEP) as u32 % 15 == 0 {
                    let (c, s) = (w.get(id).unwrap(), w.spy.as_ref().unwrap());
                    println!("  {n}: {t:.1} {:?} sees {} health {:.0}, {:.0} off, going {:.0}, smart {:.0}; he has {:.0}, fired {}", k.plan, k.sees, c.health, dist(c.x, c.y, s.x, s.y), c.speed_now, k.arms.smart, s.health, s.shots);
                }
                if let (Some(c), Some(s)) = (w.get(id), w.spy.as_ref()) {
                    let to = (s.y - c.y).atan2(s.x - c.x);
                    let back = crate::sim::spy::turn_between(c.heading, to).abs() > 1.9 && crate::sim::spy::turn_between(c.vy.atan2(c.vx), to).abs() > 1.9 && c.speed_now > 50.0;
                    if back && dist(c.x, c.y, s.x, s.y) < 600.0 && w.view_share(s.x, s.y, c.x, c.y) > 0.0 && w.line_of_sight(s.x, s.y, c.x, c.y) {
                        backs += STEP;
                    }
                    let y = &w.hunt.as_ref().unwrap().tally;
                    let n = y.pulses + y.greens + y.bites + y.strikes + y.grenades;
                    if (k.plan == Plan::Break || k.arms.stalk.is_some()) && gave.is_none() {
                        gave = Some(t);
                    } else if let Some(t0) = gave.filter(|_| n > did && k.arms.stalk.is_none() && k.plan == Plan::Fight) {
                        (gaps, gap_n, gave) = (gaps + t - t0, gap_n + 1, None);
                    }
                    offs_n += (k.plan == Plan::Break && plan != Plan::Break) as u32;
                    did = n;
                }
                plan = k.plan;
                fought += if plan == Plan::Fight { STEP } else { 0.0 };
                if plan == Plan::Break && first.is_none() {
                    first = Some(t);
                    let y = &w.hunt.as_ref().unwrap().tally;
                    idle += (y.pulses + y.greens + y.bites + y.grenades == 0) as u32;
                    (off, off_hp, offs) = (off + t, off_hp + w.get(id).map_or(0.0, |c| c.health), offs + 1);
                }
            }
            if std::env::var("ISLA_JOTS").is_ok() {
                for j in &w.hunt.as_ref().unwrap().diary.all {
                    println!("  JOT {n}: {:.1} {} {} ({:.0} off)", j.t - w.time + t, j.what, j.say, j.d);
                }
            }
            let dead = w.get(id).map_or(true, |c| !c.alive);
            let y = &w.hunt.as_ref().unwrap().tally;
            died += dead as u32;
            fled += (dead && plan == Plan::Break) as u32;
            unarmed += (y.pulses + y.greens + y.bites + y.grenades == 0) as u32;
            lasted += if dead { t } else { 0.0 };
            his += w.spy.as_ref().unwrap().end.is_some() as u32;
            harm += y.harm;
            roars += y.roars;
            let b = &w.hunt.as_ref().unwrap().book;
            tried.iter_mut().zip(b.tried).for_each(|(a, b)| *a += b);
            dropped += b.dropped;
            (chose[0], chose[1], turned) = (chose[0] + b.chose[0], chose[1] + b.chose[1], turned + b.turned);
            for (u, m) in used.iter_mut().zip([y.pulses, y.greens / 3, y.bites, y.grenades, y.traps, y.thunder, y.leaps, y.ducks, y.vanished, y.strikes, y.frenzies]) {
                *u += m;
            }
        }
        let m = tries as f32;
        println!("MUSIC seed {seed}: that of the fight plays {:.0} s of a run, leaves off and begins again {:.2} times, away {:.0} s each time; {:.1} roars a run", played / m, cuts as f32 / m, gone / cuts.max(1) as f32, roars as f32 / m);
        println!("FLEES seed {seed}: its back to him in his sight {:.1} s a fight, off for good {:.2} times; at him again {:.1} s after giving ground ({:.2} times a fight)", backs / m, offs_n as f32 / m, gaps / gap_n.max(1) as f32, gap_n as f32 / m);
        println!("PLAYS seed {seed}: {} a fight; {:.2} dropped as losing; skirmishes/hunts {chose:?}, turns {turned}", plays::ALL.iter().map(|p| format!("{} {:.2}", p.words(), tried[*p as usize] as f32 / m)).collect::<Vec<_>>().join(", "), dropped as f32 / m);
        println!("OPENING seed {seed}: 5 s after his first shot it has {:.0} health; it had used no weapon when it first made off in {idle} of {offs}; shot at its meal {:.2} times a fight, {:.0} lost", after5 / opened.max(1) as f32, meals_hit as f32 / m, at_meals / m);
        println!("ROOM seed {seed}: {tries} fights of up to {secs:.0} s: it first makes off after {:.1} s with {:.0} health ({offs} fights), fights {:.0} s a time, dies in {died} ({fled} as it fled; after {:.0} s), never used a weapon in {unarmed}; he dies in {his}, harm {:.0}; a fight: {:.1} pulses, {:.1} salvos of green, {:.1} bites, {:.1} grenades, {:.1} traps, {:.1} thunderblasts, {:.1} leaps, {:.1} ducks, vanished {:.1}, struck {:.1}, last charges {:.1}", off / offs.max(1) as f32, off_hp / offs.max(1) as f32, fought / m, lasted / died.max(1) as f32, harm / m, used[0] as f32 / m, used[1] as f32 / m, used[2] as f32 / m, used[3] as f32 / m, used[4] as f32 / m, used[5] as f32 / m, used[6] as f32 / m, used[7] as f32 / m, used[8] as f32 / m, used[9] as f32 / m, used[10] as f32 / m);
    }

    /// Looks for a fight in which it uses all it has: what it used in each, and when first (ISLA_FROM and ISLA_TO: which rolls).
    fn films(seed: u32) {
        let base = World::new(seed);
        for n in env_num("ISLA_FROM").unwrap_or(0.0) as u32..env_num("ISLA_TO").unwrap_or(40.0) as u32 {
            let mut w = base.clone();
            if !w.film_of(n, env_num("ISLA_HOUR"), env_num("ISLA_HOUSE"), env_num("ISLA_SECS").unwrap_or(40.0)) {
                println!("no room on island {seed}");
                return;
            }
            let mut first: Vec<(&str, i32)> = Vec::new();
            loop {
                let on = w.film_goes_on();
                let t = CLIP.with(|c| c.borrow().as_ref().map_or(0.0, |c| c.t));
                if let Some(h) = &w.hunt {
                    let y = &h.tally;
                    for (name, many) in [("green", y.greens), ("rifle", y.pulses), ("bite", y.bites), ("grenade", y.grenades), ("flare", y.flares), ("trap", y.traps), ("zap", y.zapped), ("thunder", y.thunder)] {
                        if many > 0 && first.iter().all(|f| f.0 != name) {
                            first.push((name, t as i32));
                        }
                    }
                }
                if !on {
                    break;
                }
            }
            let s = w.spy.as_ref().unwrap();
            println!("FILM {seed} {n} {} {first:?} his health {:.0} hunter {:?}", first.len(), s.health, w.killer_ids.first().and_then(|i| w.get(*i)).map(|c| c.health as i32));
        }
    }
}

impl World {
    /// He hits it with a bullet, wherever he stands.
    fn killer_struck(&mut self, id: u32, dmg: f32) {
        let Some(mut s) = self.spy.take() else { return };
        let (c, j) = (*self.get(s.id).unwrap(), self.index[&id]);
        self.killer_shot(&mut s, &c, j, dmg, false, crate::sim::spy::Hit::Bullet);
        self.spy = Some(s);
    }

    /// A stand-in lingers as Jon does: looks through a few rooms round about.
    fn lingers(&mut self, secs: f32) {
        let t1 = self.time + secs;
        let nav = self.nav.clone().unwrap();
        while self.time < t1 && self.spy.as_ref().unwrap().end.is_none() && !overdue(self) {
            let s = self.spy.as_ref().unwrap();
            let at = (s.x, s.y);
            let near: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| dist(nav.ruins.buildings[b].x, nav.ruins.buildings[b].y, at.0, at.1) < 800.0).collect();
            let mut went = false;
            if !near.is_empty() {
                let b = near[self.rng.below(near.len())];
                let h = &nav.ruins.buildings[b];
                let r = self.rng.below(h.rooms.len());
                if nav.fits[b][r] >= 7.0 {
                    let m = h.rooms[r].mid();
                    let to = h.to_world(m.0, m.1);
                    if self.footpath(at, to, 7.0, 300.0).is_some() {
                        went = self.walk_spy(to, 14.0, true);
                    }
                }
            }
            for _ in 0..((if went { 22.0 } else { 2.0 }) / STEP) as usize {
                let mut o = Orders { tool: Some(Tool::Scanner), ..Default::default() };
                self.spy_reflexes(&mut o);
                self.tick(o);
                if self.spy.as_ref().unwrap().end.is_some() {
                    return;
                }
            }
        }
    }

    fn sim(seed: u32) {
        let style = match std::env::var("ISLA_PLAYER").as_deref() {
            Ok("careful") => Style::Careful,
            Ok("fighter") => Style::Fighter,
            Ok("oblivious") => Style::Oblivious,
            _ => Style::Ordinary,
        };
        let linger: f32 = std::env::var("ISLA_LINGER").ok().and_then(|v| v.parse().ok()).unwrap_or(300.0);
        let clock = std::time::Instant::now();
        let mut w = World::new(seed);
        if !w.land_spy() {
            return;
        }
        w.begin_hunt();
        // ISLA_SPARED=on: other animals leave him alone, to measure the hunters by themselves
        w.spared = std::env::var("ISLA_SPARED").is_ok();
        let t0 = w.time;
        pilot(style, seed, t0 + 95.0 * 60.0);
        let mut left = "";
        let mut at = Vec::new();
        while !w.spy.as_ref().unwrap().shard.taken && w.spy.as_ref().unwrap().end.is_none() {
            w.lingers(linger);
            // (an attack may have broken his search off: he tries again)
            let mut why = None;
            for _ in 0..5 {
                let had = w.spy.as_ref().unwrap().secured.len();
                why = w.fetch_shard(false, t0).err();
                if why.is_none() || w.spy.as_ref().unwrap().secured.len() > had || w.spy.as_ref().unwrap().end.is_some() || overdue(&w) {
                    why = None.or(why.filter(|_| w.spy.as_ref().unwrap().secured.len() == had));
                    break;
                }
            }
            if let Some(q) = why {
                left = q;
                break;
            }
            at.push(((w.time - t0) / 60.0 * 10.0).round() / 10.0);
        }
        if left.is_empty() && w.spy.as_ref().unwrap().end.is_none() {
            left = w.whole_run(false);
        }
        w.report(seed, &format!("{style:?}"), t0, left, &at, clock.elapsed().as_secs_f32());
    }

    fn report(&self, seed: u32, style: &str, t0: f32, left: &str, at: &[f32], secs: f32) {
        let s = self.spy.as_ref().unwrap();
        let t = self.hunt.as_ref().map(|h| h.tally.clone()).unwrap_or_default();
        let near = PILOT.with(|p| p.borrow().as_ref().map_or(0.0, |p| p.near));
        let time: Vec<i32> = t.time.iter().map(|v| *v as i32).collect();
        let clues: Vec<String> = t.clues.iter().map(|c| format!("\"{:?}\": {}", c.0, c.1)).collect();
        println!(
            "JSON {{\"seed\": {seed}, \"style\": \"{style}\", \"killers\": {}, \"end\": \"{:?}\", \"fate\": \"{}\", \"left\": \"{left}\", \"min\": {:.1}, \"shards\": {}, \"at\": {at:?}, \"hp\": {:.0}, \"shots\": {}, \"ammo\": {}, \"first\": {}, \"met\": {}, \"watched\": {:.0}, \"pulses\": {}, \"hits\": {}, \"greens\": {}, \"green_hits\": {}, \"bites\": {}, \"harm\": {:.0}, \"broke\": {}, \"fed\": {:.0}, \"prey\": {}, \"yells\": {}, \"grenades\": {}, \"flares\": {}, \"cams\": {}, \"traps\": {}, \"zapped\": {}, \"told\": {}, \"lost\": {}, \"doors\": {}, \"stuck\": {}, \"food\": {}, \"both\": {:.0}, \"apart\": {:.0}, \"died\": {:?}, \"led\": \"{}\", \"rivals\": {}, \"grudges\": {}, \"caught_up\": {}, \"scenes\": {:?}, \"near\": {near:.0}, \"time\": {time:?}, \"clues\": {{{}}}, \"secs\": {secs:.0}}}",
            std::env::var("ISLA_KILLERS").map_or(2, |v| v.parse().unwrap_or(0)),
            s.end,
            s.fate,
            (self.time - t0) / 60.0,
            s.secured.len(),
            s.health,
            s.shots,
            s.ammo_for(0) + s.ammo_for(1),
            t.first.map_or("null".into(), |f| format!("{:.1}", (f - t0) / 60.0)),
            t.met, t.watched, t.pulses, t.pulse_hits, t.greens, t.green_hits, t.bites, t.harm, t.broke_off, t.fed, t.kills, t.yells, t.grenades, t.flares, t.cams, t.traps, t.zapped, t.told, t.lost, t.doors, t.stuck, t.for_food, t.both, t.apart,
            t.died.iter().map(|d| format!("{:.0} min: {}", (d.0 - t0) / 60.0, d.1)).collect::<Vec<_>>(),
            t.led,
            t.rivals,
            t.grudges,
            t.caught_up,
            t.scenes.iter().map(|d| format!("{:.1} min: {}", (d.0 - t0) / 60.0, d.1)).collect::<Vec<_>>(),
            clues.join(", "),
        );
    }

    /// A player's own steps, with the hunters after him.
    fn replay(seed: u32) {
        let path = std::env::var("ISLA_PATH").expect("ISLA_PATH");
        let pts: Vec<(f32, f32, f32)> = std::fs::read_to_string(path).unwrap().lines().filter_map(|l| {
            let v: Vec<f32> = l.split_whitespace().filter_map(|q| q.parse().ok()).collect();
            (v.len() >= 3).then(|| (v[0], v[1], v[2]))
        }).collect();
        let clock = std::time::Instant::now();
        let mut w = World::new(seed);
        assert!(w.land_spy());
        w.set_down(pts[0].1, pts[0].2);
        w.begin_hunt();
        // (which hunters, and what they roll, differ from try to try)
        let tries: u64 = std::env::var("ISLA_TRY").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        w.rng = Rng::new(seed as u64 * 1000 + tries);
        if let Some(h) = w.hunt.as_mut() {
            h.reroll(tries);
        }
        let style = match std::env::var("ISLA_PLAYER").as_deref() { Ok("ordinary") => Style::Ordinary, Ok("fighter") => Style::Fighter, Ok("careful") => Style::Careful, _ => Style::Oblivious };
        pilot(style, seed + tries as u32 * 100, f32::MAX);
        let t0 = w.time;
        let shards: Vec<f32> = std::env::var("ISLA_SHARDS").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
        let mut taken = 0;
        // (time stands still for his path while he is busy with a hunter)
        let (mut k, mut t) = (0, pts[0].0);
        while k + 1 < pts.len() && w.spy.as_ref().unwrap().end.is_none() {
            w.spare_him();
            while k + 1 < pts.len() && pts[k + 1].0 <= t {
                k += 1;
            }
            let s = w.spy.as_ref().unwrap();
            let p = pts[k];
            let d = dist(s.x, s.y, p.1, p.2);
            let mut o = Orders { go: if d > 6.0 { (p.1 - s.x, p.2 - s.y) } else { (0.0, 0.0) }, sprint: d > 60.0, ..Default::default() };
            let busy = minds_killers(&mut w, &mut o);
            if !busy {
                t += STEP;
                // (walls and beasts he met then aren't quite where they are now)
                if d > 140.0 {
                    w.set_down(p.1, p.2);
                }
            }
            w.tick(o);
            // (he got through these animals in his own way that day: here only the hunters can harm him)
            let me = w.spy.as_ref().unwrap().id;
            let ids = w.killer_ids.clone();
            for q in w.creatures.iter_mut().filter(|q| (q.target_id == Some(me) || q.irate_at == Some(me)) && !ids.contains(&q.id)) {
                (q.target_id, q.committed_to, q.irate_at, q.irate) = (None, None, None, 0.0);
                q.state = State::Wandering;
            }
            let harm = w.hunt.as_ref().map_or(0.0, |h| h.tally.harm);
            if let Some(&i) = w.index.get(&me).filter(|_| harm < 100.0) {
                w.creatures[i].health = 100.0 - harm;
                let s = w.spy.as_mut().unwrap();
                (s.health, s.bleeding) = (100.0 - harm, 0.0);
            }
            while taken < shards.len() && t >= shards[taken] {
                taken += 1;
                let s = w.spy.as_ref().unwrap();
                let at = (s.x, s.y);
                w.hunt_shard(at.0, at.1);
            }
        }
        w.report(seed, &format!("Replay-{style:?}"), t0, if w.spy.as_ref().unwrap().end.is_none() { "path done" } else { "" }, &[], clock.elapsed().as_secs_f32());
    }

    // ---------------------------------------------------------------- the rules

    /// One hunter `d` away at angle `a` from him on open ground, the other out of the way.
    pub(super) fn one_hunter(&mut self, a: f32, d: f32) -> u32 {
        self.land_killers();
        let s = self.spy.as_ref().unwrap();
        let at = (s.x + a.cos() * d, s.y + a.sin() * d);
        let ids = self.killer_ids.clone();
        let h = self.hunt.as_mut().unwrap();
        h.killers.truncate(1);
        self.killer_ids.truncate(1);
        self.creatures.retain(|c| c.id != ids[1]);
        self.rebuild_index();
        self.put_killer(ids[0], at);
        ids[0]
    }

    fn put_killer(&mut self, id: u32, at: (f32, f32)) {
        let i = self.index[&id];
        (self.creatures[i].x, self.creatures[i].y) = at;
        let s = self.spy.as_ref().map(|s| (s.x, s.y)).unwrap_or(at);
        let to = (s.1 - at.1).atan2(s.0 - at.0);
        self.creatures[i].heading = to;
        self.rebuild_index();
        let k = self.hunter(id);
        k.goal = at;
        (k.owed, k.nap, k.plan) = (0.0, 0.0, Plan::Search);
        k.wits.gaze = to;
    }

    fn hunter(&mut self, id: u32) -> &mut Killer {
        self.hunt.as_mut().unwrap().killers.iter_mut().find(|k| k.id == id).unwrap()
    }

    /// A way over mud or sand, `far` long: where it begins and which way it goes.
    fn sands(&self, far: f32) -> ((f32, f32), f32) {
        let mut rng = Rng::new(7);
        for _ in 0..400_000 {
            let (p, a) = ((rng.range(500.0, WORLD_W - 500.0), rng.range(500.0, WORLD_H - 500.0)), rng.range(0.0, 6.28));
            if !matches!(self.terrain.biome_at(p.0, p.1), Biome::Coast | Biome::River) {
                continue;
            }
            let ok = (0..=20).all(|i| {
                let q = (p.0 + a.cos() * far * i as f32 / 20.0, p.1 + a.sin() * far * i as f32 / 20.0);
                self.terrain.is_land(q.0, q.1) && self.terrain.depth_at(q.0, q.1) <= 0.0 && self.takes_prints(q.0, q.1) >= 600.0 && !self.rock_grid.any(q.0, q.1, 60.0, |i| dist(self.rocks[i].x, self.rocks[i].y, q.0, q.1) < self.rocks[i].r + 20.0)
            });
            if ok {
                return (p, a);
            }
        }
        panic!("no way over soft ground on island {}", self.terrain.seed)
    }

    /// Open level ground, `r` clear all round, for a test.
    fn clearing(&self, r: f32) -> (f32, f32) {
        let mut rng = Rng::new(99);
        for _ in 0..40000 {
            let (x, y) = (rng.range(2000.0, WORLD_W - 2000.0), rng.range(2000.0, WORLD_H - 2000.0));
            let ok = (0..12).all(|k| (1..=5).all(|q| { let (a, d) = (k as f32 * 0.5236, r * q as f32 / 5.0); let p = (x + a.cos() * d, y + a.sin() * d); self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) <= 0.0 && self.takes_prints(p.0, p.1) > 0.0 && self.line_of_sight(x, y, p.0, p.1) && !self.view_blocked(x, y, p.0, p.1, 8.0) && !self.wall_between(x, y, p.0, p.1) }))
                && !self.rock_grid.any(x, y, r, |i| dist(self.rocks[i].x, self.rocks[i].y, x, y) < r);
            if ok {
                return (x, y);
            }
        }
        panic!("no clearing");
    }

    fn arena(seed: u32) -> World {
        let mut w = World::alone(seed);
        let p = w.clearing(420.0);
        w.set_down(p.0, p.1);
        w
    }

    /// An animal of kind `sp` at a place, grown, awake and hungry.
    fn beast(&mut self, sp: usize, at: (f32, f32)) -> u32 {
        let mut c = self.new_creature(sp, at.0, at.1, 1.0, true, false);
        c.age = c.def().growth_s() * 1.3;
        c.health = c.max_health();
        c.hunger = 30.0;
        c.stats = [6.0; 6];
        c.health = c.max_health();
        let id = c.id;
        self.creatures.push(c);
        self.rebuild_index();
        id
    }

    fn hunters_test(seed: u32) {
        let mut bad = 0;
        let mut check = |ok: bool, what: String| {
            println!("{} {what}", if ok { "ok  " } else { bad += 1; "FAIL" });
        };
        let part: usize = std::env::var("ISLA_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(9);
        let on = |n: usize| part == 9 || part == n;
        if on(0) {
            // where they start
            let mut w = World::alone(seed);
            w.land_killers();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let at: Vec<(f32, f32)> = w.killer_ids.iter().map(|i| w.get(*i).map(|c| (c.x, c.y)).unwrap()).collect();
            let (a, b, c) = (dist(at[0].0, at[0].1, s.0, s.1), dist(at[1].0, at[1].1, s.0, s.1), dist(at[0].0, at[0].1, at[1].0, at[1].1));
            check(at.len() == 2 && a > 5000.0 && b > 5000.0 && c > 3000.0, format!("two of them start far off: {a:.0} and {b:.0} from him, {c:.0} apart"));
            check(w.count(DEINO) == 2 && w.head_counts()[DEINO] == 0, "they aren't counted among the island's animals".into());

            // they know nothing of him they haven't been told: until there is a clue, his being somewhere else changes nothing
            // (hungry too: a man is no prey that they sense)
            for hungry in [false, true] {
                let go = |move_him: bool| {
                    let mut w = World::alone(seed);
                    w.land_killers();
                    if move_him {
                        let p = w.clearing(150.0);
                        w.set_down(p.0, p.1);
                    }
                    if hungry {
                        w.hunt.as_mut().unwrap().killers.iter_mut().for_each(|k| k.hunger = 8.0);
                    }
                    let mut way = Vec::new();
                    for _ in 0..(240.0 / STEP) as usize {
                        // (the weather is rolled with the dice of the whole island, which fall differently when he is elsewhere)
                        w.weather = Weather::Mild;
                        w.tick(Orders::default());
                        if !w.hunt.as_ref().unwrap().tally.clues.is_empty() {
                            break;
                        }
                        way.push(w.killer_ids.iter().map(|i| w.get(*i).map(|c| (c.x, c.y)).unwrap()).collect::<Vec<_>>());
                    }
                    way
                };
                let (p, q) = (go(false), go(true));
                let n = p.len().min(q.len());
                check(n > 400 && p[..n - 1] == q[..n - 1], format!("{}without a clue they go the same way wherever he is ({:.0} s of it)", if hungry { "hungry, and " } else { "" }, n as f32 * STEP));
            }

            // tracks
            let mut w = World::arena(seed);
            w.many_prints = true;
            w.land_killers();
            let start = (w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y);
            w.ticks(8.0, Orders { go: (1.0, 0.0), ..Default::default() });
            let n = w.hunt.as_ref().unwrap().prints.len();
            let life = w.hunt.as_ref().unwrap().prints[0].life;
            w.tick(Orders { crouch: true, ..Default::default() });
            w.ticks(8.0, Orders { go: (-1.0, 0.0), ..Default::default() });
            let low = w.hunt.as_ref().unwrap().prints.last().unwrap().life;
            check(n >= 5 && low < life, format!("he leaves prints on soft ground: {n} in 8 s, which last {life:.0} s, or {low:.0} s if he creeps"));
            let _ = start;
            let nav = w.nav.clone().unwrap();
            let mut kinds = (0, 0);
            for r in nav.ruins.roads.iter().filter(|r| !r.bridge) {
                for q in r.pts.windows(2) {
                    let m = ((q[0].0 + q[1].0) * 0.5, (q[0].1 + q[1].1) * 0.5);
                    if w.terrain.is_land(m.0, m.1) {
                        kinds.0 += 1;
                        kinds.1 += (w.takes_prints(m.0, m.1) > 0.0) as i32;
                    }
                }
            }
            check(kinds.0 > 10 && kinds.1 == 0, format!("none on roads ({} places on them tried)", kinds.0));
        }
        if on(1) {
            // a trail without gaps is followed to its end: on mud and sand it has none, on grass there are only odd prints
            let mut got = Vec::new();
            let mut left = [(0, 0.0f32); 2];
            for k in 0..8u32 {
                let soft = k >= 4;
                let mut w = World::alone(seed + k % 4);
                let (p, a) = if soft { w.sands(620.0) } else { (w.clearing(420.0), 0.0) };
                w.set_down(p.0, p.1);
                w.land_killers();
                w.ticks(0.5, Orders::default());
                w.ticks(14.0, Orders { go: (a.cos(), a.sin()), ..Default::default() });
                let q = &mut left[soft as usize];
                *q = (q.0 + w.hunt.as_ref().unwrap().prints.len(), q.1 + w.spy.as_ref().map_or(0.0, |s| dist(s.x, s.y, p.0, p.1)));
                if !soft {
                    continue;
                }
                let end = (w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y);
                let len = dist(end.0, end.1, p.0, p.1);
                let away = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                w.spy.as_mut().unwrap().kit.up = None;
                let _ = away;
                let far = (0..16).map(|q| { let a = q as f32 * 0.3927; (p.0 + a.cos() * 4000.0, p.1 + a.sin() * 4000.0) }).find(|q| q.0 > 500.0 && q.1 > 500.0 && q.0 < WORLD_W - 500.0 && q.1 < WORLD_H - 500.0 && w.terrain.is_land(q.0, q.1)).unwrap();
                // (him gone from its end, so that only the tracks can lead there)
                w.set_down(far.0, far.1);
                let id = w.killer_ids[0];
                w.put_killer(id, (p.0 + a.cos() * 70.0 - a.sin() * 20.0, p.1 + a.sin() * 70.0 + a.cos() * 20.0));
                let t0 = w.time;
                let mut near = 1e9f32;
                while w.time - t0 < 60.0 {
                    w.ticks(0.5, Orders::default());
                    let c = *w.get(id).unwrap();
                    near = near.min(dist(c.x, c.y, end.0, end.1));
                }
                if near > 130.0 && std::env::var("ISLA_SHOW").is_ok() {
                    let h = w.hunt.as_ref().unwrap();
                    println!("  prints {:?} plan {:?} goal {:?} lead {:?} at {:?} end {end:?} from {p:?}", h.prints.iter().map(|p| (p.n, p.x as i32, p.y as i32)).collect::<Vec<_>>(), h.killers[0].plan, h.killers[0].goal, h.killers[0].lead, w.get(id).map(|c| (c.x, c.y)));
                }
                got.push((len as i32, near as i32));
            }
            check(got.iter().filter(|g| g.1 < 130).count() >= 3, format!("a trail on mud or sand leads one to its end (length, nearest it came): {got:?}"));
            let gap = left.map(|q| q.1 / q.0.max(1) as f32);
            check(gap[0] > 150.0 && gap[1] < 60.0, format!("a print every {:.0} on grass, every {:.0} on mud and sand", gap[0], gap[1]));

            // a shard taken, and a shot fired far off, bring them
            let mut w = World::arena(seed);
            w.land_killers();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let ds = |w: &World| w.killer_ids.iter().map(|i| w.get(*i).map_or(0.0, |c| dist(c.x, c.y, s.0, s.1))).collect::<Vec<_>>();
            let d0 = ds(&w);
            w.hunt_shard(s.0, s.1);
            w.ticks(40.0, Orders::default());
            let d1 = ds(&w);
            check(d1.iter().zip(&d0).all(|q| *q.0 < q.1 - 1000.0), format!("a shard taken brings both: {:.0} and {:.0} away, 40 s later {:.0} and {:.0}", d0[0], d0[1], d1[0], d1[1]));
        }
        if on(2) {
            // the pulse
            for (how, name) in [(0, "stands still"), (1, "walks straight on"), (2, "turns about as it locks"), (3, "rolls as it locks")] {
                let (mut hits, mut shots) = (0, 0);
                for k in 0..30u32 {
                    let mut w = World::alone(seed);
                    let p = w.clearing(420.0);
                    w.set_down(p.0, p.1);
                    let a = k as f32 * 0.9;
                    // (standing still in the half light of the start he isn't noticed from much further)
                    let id = w.one_hunter(a, if how == 0 { 170.0 } else { 260.0 });
                    w.hunt.as_mut().unwrap().reroll(k as u64);
                    w.hunter(id).arms.grenades = 0;
                    let mut charge = None;
                    for _ in 0..(12.0 / STEP) as usize {
                        w.hunter(id).arms.bite_t = 5.0;
                        let b = w.hunt.as_ref().unwrap().killers[0].arms.beam;
                        if let Some(b) = b {
                            charge = Some(b.t);
                        }
                        let u = a + 1.57;
                        let mut o = Orders::default();
                        let t = charge.unwrap_or(0.0);
                        match how {
                            1 => o.go = (u.cos(), u.sin()),
                            2 => o.go = if t > LOCKED { (-u.cos(), -u.sin()) } else { (u.cos(), u.sin()) },
                            3 => { o.go = (u.cos(), u.sin()); o.dodge = t > LOCKED + 0.05; }
                            _ => {}
                        }
                        w.tick(o);
                        if w.hunt.as_ref().unwrap().tally.pulses > 0 {
                            break;
                        }
                    }
                    if std::env::var("ISLA_SHOW").is_ok() && w.hunt.as_ref().unwrap().tally.pulses == 0 {
                        let k = &w.hunt.as_ref().unwrap().killers[0];
                        println!("  no pulse: plan {:?} notice {} sees {} shoot {} spot {} goal {:?} seen {:?} at {:?}", k.plan, k.notice, k.sees, k.arms.shoot_t, k.arms.spot_t, k.goal, k.seen, w.get(id).map(|c| (c.x, c.y, c.heading)));
                    }
                    let t = &w.hunt.as_ref().unwrap().tally;
                    shots += t.pulses;
                    hits += t.pulse_hits;
                }
                let share = hits as f32 / shots.max(1) as f32;
                let right = match how { 0 => share > 0.75, 1 => share > 0.5, 2 => share < 0.4, _ => share < 0.12 };
                check(shots > 10 && right, format!("pulse on one who {name}: {hits} of {shots} hit"));
            }
            // T. rex: held for good
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.one_hunter(0.0, 100.0);
            w.set_down(s.0 - 3000.0, s.1);
            let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
            let rex = w.beast(TREX, (at.0 + 330.0, at.1));
            w.hunter(id).plan = Plan::Prey(rex);
            let hp = w.get(rex).unwrap().health;
            let (mut stood, mut all, mut first) = (0.0, 0.0, false);
            let t0 = w.time;
            while w.get(rex).is_some() && w.get(id).is_some() && w.time - t0 < 90.0 {
                w.hunter(id).plan = Plan::Prey(rex);
                w.tick(Orders::default());
                first |= w.is_dazed(rex);
                if first {
                    all += STEP;
                    stood += w.is_dazed(rex) as i32 as f32 * STEP;
                }
            }
            check(w.get(rex).is_none() && w.get(id).map_or(false, |c| c.health > 250.0) && stood > all * 0.9, format!("the rifle holds a T. rex where it stands until it is dead ({hp:.0} health): {:.0} s, stunned {:.0}% of it, its own health {:.0}", w.time - t0, stood / all.max(0.1) * 100.0, w.get(id).map_or(0.0, |c| c.health)));
            // his burst of three stuns one as it does the great hunters, and its plates stand open while it lasts (Jon asked, 27 Dec 2026)
            let mut w = World::arena(seed);
            let id = w.one_hunter(0.0, 90.0);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            w.put_killer(id, (s.0 + 90.0, s.1));
            w.me().loaded[0] = 3;
            let (mut stood, mut moved, mut full, mut was, mut t) = (0.0f32, 0.0f32, 0.0f32, None::<(f32, f32)>, 0.0f32);
            while t < 6.0 && (stood == 0.0 || w.is_dazed(id)) {
                let at = w.get(id).map(|c| (c.x, c.y));
                w.tick(Orders { tool: Some(Tool::Revolver), look: at, aim: true, ..Default::default() });
                t += STEP;
                if w.is_dazed(id) {
                    if let (Some(a), Some(c)) = (was, w.get(id)) {
                        moved += dist(a.0, a.1, c.x, c.y);
                    }
                    if full == 0.0 {
                        let (j, me) = (w.index[&id], *w.get(w.spy.as_ref().unwrap().id).unwrap());
                        w.creatures[j].health = 300.0;
                        let mut s = w.spy.take().unwrap();
                        w.wing(&mut s, &me, j, 45.0);
                        w.spy = Some(s);
                        full = 300.0 - w.creatures[j].health;
                    }
                    was = w.get(id).map(|c| (c.x, c.y));
                    stood += STEP;
                }
            }
            let told = w.hunt.as_ref().unwrap().diary.all.iter().any(|e| e.what == "stunned" && e.say.contains("burst"));
            // (0.8 s until later that day: now it shakes it off sooner, `SHAKES_OFF`)
            check((0.25..0.45).contains(&stood) && moved < 1.0 && (44.0..46.0).contains(&full) && told, format!("a burst of three stuns it for {stood:.2} s, moved {moved:.1}; a rifle shot then does {full:.0}; in its diary {told}"));
        }
        if on(3) {
            // teeth alone
            for (sp, wins) in [(CARN, true), (UTAH, true), (TREX, false), (BRACH, false)] {
                let (mut won, mut left, mut long) = (0, 0.0, 0.0);
                let tries = 16;
                for k in 0..tries {
                    let mut w = World::arena(seed);
                    w.rng = Rng::new(k as u64 * 31 + 7);
                    let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                    let id = w.one_hunter(0.0, 100.0);
                    w.set_down(s.0 - 3000.0, s.1);
                    let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
                    let foe = w.beast(sp, (at.0 + 90.0, at.1));
                    let t0 = w.time;
                    while w.get(foe).is_some() && w.get(id).is_some() && w.time - t0 < 90.0 {
                        let c = *w.get(id).unwrap();
                        let q = w.index[&foe];
                        let mut f = w.creatures[q];
                        w.enrage(&mut f, &c);
                        w.creatures[q] = f;
                        let h = w.hunter(id);
                        h.plan = Plan::Prey(foe);
                        h.arms.shoot_t = 9.0;
                        h.arms.melee_only = true;
                        w.tick(Orders::default());
                    }
                    if w.get(foe).is_none() && w.get(id).is_some() {
                        won += 1;
                        left += w.get(id).unwrap().health;
                    }
                    long += w.time - t0;
                }
                // (with 450 health, since 27 Dec 2026, it now and then outlasts a sauropod: 3 of 16)
                let right = if wins { won * 10 >= tries * 9 } else if sp == BRACH { won * 4 <= tries } else { won * 10 <= tries };
                check(right, format!("teeth against a {}: won {won} of {tries}, {:.0} health left, {:.0} s each", SPECIES[sp].name, left / won.max(1) as f32, long / tries as f32));
            }
            // what it eats heals it
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.one_hunter(0.0, 100.0);
            w.set_down(s.0 - 3000.0, s.1);
            let c = *w.get(id).unwrap();
            let max = SPECIES[CARN].max_health * 0.8;
            w.carcasses.push(Carcass { x: c.x + 60.0, y: c.y, meat: max, max, sp: CARN, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
            let i = w.index[&id];
            w.creatures[i].health = 60.0;
            w.creatures[i].wound_serious = 200.0;
            w.creatures[i].broken_leg = 500.0;
            w.hunter(id).arms.last = 60.0;
            let t0 = w.time;
            while w.time - t0 < 60.0 && w.get(id).unwrap().health < VIGOUR {
                w.tick(Orders::default());
            }
            w.ticks(0.2, Orders::default());
            let c = w.get(id).unwrap();
            check(c.health >= VIGOUR - 1.0, format!("a Carnotaurus eaten heals it from 60 to {:.0} in {:.0} s ({:.0} of {max:.0} meat left)", c.health, w.time - t0, w.carcasses.last().map_or(0.0, |b| b.meat)));

            // half its meals heal one of its wounds, and only one
            let base = w;
            let (mut healed, mut more, tries) = (0, 0, 60);
            for t in 0..tries {
                let mut w = base.clone();
                w.hunt.as_mut().unwrap().reroll(500 + t as u64);
                w.carcasses.clear();
                w.creatures.retain(|q| q.id == id || q.id == base.spy.as_ref().unwrap().id);
                w.rebuild_index();
                let i = w.index[&id];
                let c = &mut w.creatures[i];
                (c.health, c.wound_serious, c.wound_minor, c.broken_leg, c.eyes_lost) = (VIGOUR * 0.9, 290.0, 0.0, 800.0, 1);
                let at = (c.x + 20.0, c.y);
                w.carcasses.push(Carcass { x: at.0, y: at.1, meat: 90.0, max: 90.0, sp: CARN, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
                let k = w.hunter(id);
                (k.arms.last, k.hunger, k.plan, k.goal) = (VIGOUR * 0.9, 20.0, Plan::Feed, at);
                w.ticks(14.0, Orders::default());
                let n = fight::hurts_of(w.get(id).unwrap());
                healed += (n < 3) as i32;
                more += (n < 2) as i32;
            }
            check((tries * 3 / 10..=tries * 7 / 10).contains(&healed) && more == 0, format!("{healed} of {tries} meals healed one of its three wounds, {more} healed more than one"));

            // full and well but for a broken leg, it stops to eat for that, unless it has word of him or thinks he may be about
            let mut ate = [0; 3];
            for (n, how) in ["far", "news", "near"].into_iter().enumerate() {
                for t in 0..6u64 {
                    let mut w = base.clone();
                    w.hunt.as_mut().unwrap().reroll(700 + t);
                    w.carcasses.clear();
                    let i = w.index[&id];
                    let c = &mut w.creatures[i];
                    (c.health, c.broken_leg) = (VIGOUR, 800.0);
                    let here = (c.x, c.y);
                    w.carcasses.push(Carcass { x: here.0 + 200.0, y: here.1, meat: 90.0, max: 90.0, sp: CARN, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
                    let now = w.time;
                    let mut h = w.hunt.take().unwrap();
                    if how == "news" {
                        w.learn(&mut h, 0, Clue { what: Sign::Shot, x: here.0 - 1500.0, y: here.1, err: 40.0, at: now - 5.0, head: None });
                    }
                    let k = &mut h.killers[0];
                    (k.arms.last, k.arms.mend_at, k.hunger, k.plan, k.lead) = (VIGOUR, 0.0, 95.0, Plan::Search, if how == "news" { k.lead } else { None });
                    let off = if how == "far" { 6000.0 } else { 500.0 };
                    if how != "news" {
                        k.guesses.iter_mut().for_each(|g| (g.x, g.y) = (here.0 - off, here.1));
                    }
                    w.hunt = Some(h);
                    let mut fed = false;
                    for _ in 0..(12.0 / STEP) as usize {
                        w.tick(Orders::default());
                        fed |= w.hunter(id).plan == Plan::Feed;
                    }
                    ate[n] += fed as i32;
                }
            }
            check(ate[0] >= 5 && ate[1] == 0 && ate[2] <= 1, format!("with a broken leg and a full belly it stops to eat {} times of 6 when it thinks him far off, {} on fresh news, {} when he may be near", ate[0], ate[1], ate[2]));
        }
        if on(3) {
            // word of him two minutes old or less comes before its supper, but not when it is starving
            let mut base = World::arena(seed);
            let id = base.one_hunter(0.0, 1200.0);
            let mut ate = [0; 3];
            for (n, (since, hunger)) in [(60.0, 40.0), (150.0, 40.0), (60.0, 8.0)].into_iter().enumerate() {
                for t in 0..6u64 {
                    let mut w = base.clone();
                    w.hunt.as_mut().unwrap().reroll(900 + t);
                    w.carcasses.clear();
                    let c = *w.get(id).unwrap();
                    w.carcasses.push(Carcass { x: c.x + 200.0, y: c.y, meat: 90.0, max: 90.0, sp: CARN, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
                    let now = w.time;
                    let mut h = w.hunt.take().unwrap();
                    w.learn(&mut h, 0, Clue { what: Sign::Shot, x: c.x - 700.0, y: c.y, err: 40.0, at: now - since, head: None });
                    let k = &mut h.killers[0];
                    (k.hunger, k.plan) = (hunger, Plan::Search);
                    w.hunt = Some(h);
                    let mut fed = false;
                    for _ in 0..(12.0 / STEP) as usize {
                        w.tick(Orders::default());
                        fed |= w.hunter(id).plan == Plan::Feed;
                    }
                    ate[n] += fed as i32;
                }
            }
            check(ate[0] == 0 && ate[1] >= 5 && ate[2] >= 5, format!("hungry, it goes to eat {} times of 6 with word of him a minute old, {} when that is two and a half, {} on fresh word but starving", ate[0], ate[1], ate[2]));
        }
        if on(4) {
            // driven off by a man who has a gun on it, it keeps going, however near he is
            let (mut back, mut off) = (0, 0.0f32);
            for t in 0..8u64 {
                let mut w = World::arena(seed);
                let a = t as f32 * 0.785;
                let id = w.one_hunter(a, 62.0);
                w.hunt.as_mut().unwrap().reroll(300 + t);
                let at = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let i = w.index[&id];
                w.creatures[i].health = 210.0;
                let now = w.time;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: a, at: now, open: false, weak: false });
                // (as after a burst that is more than its nerve stands)
                (k.arms.last, k.notice, k.plan, k.arms.smart, k.arms.traps) = (210.0, 1.0, Plan::Fight, 200.0, 0);
                let mut turned = false;
                for _ in 0..(6.0 / STEP) as usize {
                    let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().unwrap());
                    let go = (c.x - s.x, c.y - s.y);
                    w.tick(Orders { tool: Some(Tool::Revolver), look: Some((c.x, c.y)), go, sprint: true, ..Default::default() });
                    let k = w.hunter(id);
                    turned |= k.plan == Plan::Fight && k.lull > 0.0;
                }
                let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().unwrap());
                back += turned as i32;
                off += dist(c.x, c.y, s.x, s.y) / 8.0;
            }
            check(back == 0 && off > 90.0, format!("driven off with his gun on it, it turned back {back} times of 8 and was {off:.0} off after 6 s, with him running after it"));
            // (it would turn on him all the same if it saw that he can't fire, while it is fit, or if it can't get away)
            let mut w = World::arena(seed);
            let id = w.one_hunter(0.0, 62.0);
            let mut turns = |open: bool, stuck: f32, health: f32| {
                let mut c = *w.get(id).unwrap();
                c.health = health;
                let now = w.time;
                let k = w.hunter(id);
                (k.arms.grim, k.stuck) = (10.0, stuck);
                k.seen = Some(Glimpse { x: c.x - 62.0, y: c.y, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open, weak: false });
                let k = w.hunt.as_ref().unwrap().killers.iter().find(|k| k.id == id).unwrap();
                w.turns_on_him(k, &c)
            };
            let got = [turns(false, 0.0, 250.0), turns(true, 0.0, 250.0), turns(true, 0.0, 100.0), turns(false, 1.0, 100.0)];
            check(got == [false, true, false, true], format!("near him it turns after all: his gun ready {}, his hands busy {}, the same but badly hurt {}, with no way out {}", got[0], got[1], got[2], got[3]));

            // hurt and in its cover, it doesn't stand and wait for him to walk up to it, nor walk into him on its way to a meal
            let got = World::goes_after(seed, 6);
            check(got[0].0 == 6 && got[0].1 <= 1 && got[0].2 < 5.0 && got[0].3 <= 1, format!("he runs after a badly hurt one: he gets right up to it {} times of 6, it stands {:.1} s at a time with him near, and goes for food beyond him {} times", got[0].1, got[0].2, got[0].3));

            // the thunderblast as it flees: what it stuns, him too, and that it attacks nothing for ten seconds
            let (mut held, mut free, mut shots) = (0.0f32, 1e9f32, 0);
            let (mut stood, mut early, mut hurt, mut again) = ([0; 4], 0, 0.0f32, 0);
            for t in 0..6u64 {
                let mut w = World::arena(seed);
                w.spared = true;
                let id = w.one_hunter(0.0, 120.0);
                w.hunt.as_mut().unwrap().reroll(500 + t);
                let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                // (one well inside its reach, a giant, one of its own kin, and one outside)
                let beasts = [(DRYO, 100.0, 170.0), (TREX, 120.0, -230.0), (DEINO, 60.0, 120.0), (DRYO, 120.0, 340.0)].map(|(sp, x, y)| w.beast(sp, (s.0 + x, s.1 + y)));
                let now = w.time;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: s.0, y: s.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.arms.last, k.notice, k.plan, k.arms.smart) = (VIGOUR, 1.0, Plan::Fight, 60.0);
                let go = Orders { tool: Some(Tool::Revolver), go: (-1.0, 0.0), fire: true, ..Default::default() };
                let n = w.spy.as_ref().unwrap().shots;
                w.tick(go);
                for (k, q) in beasts.iter().enumerate() {
                    stood[k] += w.is_dazed(*q) as i32;
                }
                let p = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                w.ticks(THUNDER_STUNS - 0.1, go);
                let q = w.spy.as_ref().unwrap();
                held = held.max(dist(q.x, q.y, p.0, p.1));
                shots += q.shots - n;
                let p = (q.x, q.y);
                w.ticks(1.0, go);
                let q = w.spy.as_ref().unwrap();
                free = free.min(dist(q.x, q.y, p.0, p.1));
                // (the giant has shown what it was there for; since it got faster on 27 Dec 2026 it would kill the hunter in what follows)
                w.creatures.retain(|c| c.id != beasts[1]);
                w.rebuild_index();
                // (put beside him again and again, with his hands full, and with a small animal at its feet that it would eat)
                let t0 = w.hunt.as_ref().unwrap().tally.clone();
                let hp = w.spy.as_ref().unwrap().health;
                let mut left = TRUCE - THUNDER_STUNS - 1.2;
                while left > 0.0 {
                    let (s, now) = (w.spy.as_ref().map(|s| (s.x, s.y)).unwrap(), w.time);
                    if (left * 2.0).fract() < STEP * 2.0 {
                        w.put_killer(id, (s.0 + 70.0, s.1));
                        let k = w.hunter(id);
                        k.seen = Some(Glimpse { x: s.0, y: s.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: true, weak: true });
                        k.plan = if left > 4.0 { Plan::Fight } else { Plan::Prey(beasts[0]) };
                        k.notice = 1.0;
                    }
                    w.tick(Orders { reload: true, ..Default::default() });
                    early += w.hunt.as_ref().unwrap().killers.iter().any(|k| k.arms.beam.is_some()) as i32;
                    left -= STEP;
                }
                let a = &w.hunt.as_ref().unwrap().tally;
                early += (a.bites + a.pulses + a.grenades + a.traps + a.kills - t0.bites - t0.pulses - t0.grenades - t0.traps - t0.kills) as i32;
                hurt += hp - w.spy.as_ref().unwrap().health;
                // (and once that is over it is itself again)
                let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                w.ticks(1.0, Orders::default());
                w.put_killer(id, (s.0 + 200.0, s.1));
                let k = w.hunter(id);
                (k.lull, k.notice, k.arms.grim) = (0.0, 1.0, 0.0);
                let t0 = w.time;
                while w.time - t0 < 30.0 && w.hunt.as_ref().unwrap().tally.pulses + w.hunt.as_ref().unwrap().tally.bites == 0 {
                    w.tick(Orders::default());
                }
                again += (w.time - t0 < 30.0) as i32;
            }
            check(stood == [6, 6, 6, 0] && held < 2.0 && shots == 0 && free > 25.0, format!("its thunderblast stuns a Dryosaurus, a T. rex and a Deinonychus near it, not a Dryosaurus further off ({stood:?} of 6); he moves {held:.1} and fires {shots} shots in the second he is stunned, and {free:.0} in the next"));
            check(early == 0 && hurt <= 0.0 && again >= 5, format!("in the ten seconds after it, put beside him while he reloads, or beside its prey, it attacks {early} times and costs him {hurt:.0} health; after that it attacks again {again} times of 6"));

            // (it cuts short a fan he has begun)
            let (mut first, mut after) = (0, 0);
            for t in 0..4u64 {
                let mut w = World::arena(seed);
                w.ticks(2.0, Orders { tool: Some(Tool::Revolver), ..Default::default() });
                let id = w.one_hunter(0.0, 120.0);
                w.hunt.as_mut().unwrap().reroll(700 + t);
                let now = w.time;
                let s = w.spy.as_ref().map(|s| (s.x, s.y, s.shots)).unwrap();
                w.me().fanning = true;
                w.tick(Orders { tool: Some(Tool::Revolver), aim: true, ..Default::default() });
                first += w.spy.as_ref().unwrap().shots - s.2;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: s.0, y: s.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.notice, k.plan, k.arms.smart) = (1.0, Plan::Fight, 60.0);
                w.tick(Orders { tool: Some(Tool::Revolver), aim: true, ..Default::default() });
                let n = w.spy.as_ref().unwrap().shots;
                w.ticks(THUNDER_STUNS + 0.1, Orders { tool: Some(Tool::Revolver), ..Default::default() });
                after += w.spy.as_ref().unwrap().shots - n;
            }
            check(first == 4 && after == 0, format!("its thunderblast cuts short a fan he has begun: {first} shots before it, {after} after"));

            // what it takes to kill
            let mut out = Vec::new();
            for (gun, dmg) in [("revolver", 120.0), ("rifle", 45.0), ("arrow", 6.0)] {
                for (side, name) in [(0.0f32, "front"), (std::f32::consts::PI, "behind")] {
                    let mut w = World::arena(seed);
                    let id = w.one_hunter(0.0, 200.0);
                    let me = *w.get(w.spy.as_ref().unwrap().id).unwrap();
                    let mut n = 0;
                    while n < 200 && w.creatures[w.index[&id]].alive {
                        n += 1;
                        let j = w.index[&id];
                        w.creatures[j].heading = std::f32::consts::PI + side;
                        let mut s = w.spy.take().unwrap();
                        w.shoot(&mut s, &me, j, dmg, 0.0, false, Hit::Bullet);
                        w.spy = Some(s);
                    }
                    out.push(format!("{gun} {name} {n}"));
                }
            }
            check(true, format!("shots to kill one: {}", out.join(", ")));

            // the yell
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.one_hunter(0.0, 60.0);
            let near = |w: &World, r: f32, a: f32| { let mut r = r; loop { let p = (s.0 + a.cos() * r, s.1 + a.sin() * r); if w.terrain.is_land(p.0, p.1) { return p; } r -= 30.0; } };
            let ids: Vec<(usize, u32)> = [DRYO, PARA, UTAH, VELO, CARN, TREX, DEINO, TRIC].iter().enumerate().map(|(k, &sp)| { let p = near(&w, 1200.0, k as f32 * 0.78); (sp, w.beast(sp, p)) }).collect();
            let mut k = w.hunt.as_mut().unwrap().killers[0].clone();
            let mut h = w.hunt.take().unwrap();
            let c = *w.get(id).unwrap();
            w.yells(&mut h, &mut k, &c);
            w.hunt = Some(h);
            let ran: Vec<(&str, bool)> = ids.iter().map(|&(sp, i)| (SPECIES[sp].name, w.get(i).unwrap().state == State::Fleeing)).collect();
            check(ran.iter().map(|r| r.1).collect::<Vec<_>>() == [true, true, true, true, false, false, false, false], format!("the yell, heard to {:.0}, sends off: {:?}", yell_reach(), ran.iter().filter(|r| r.1).map(|r| r.0).collect::<Vec<_>>()));

            // peace with the Deinonychus, and what they tell
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let d = w.beast(DEINO, (s.0 + 150.0, s.1));
            let i = w.index[&d];
            w.creatures[i].hunger = 95.0;
            w.creatures[i].heading = std::f32::consts::PI;
            w.land_killers();
            w.ticks(3.0, Orders::default());
            w.set_down(s.0 - 3500.0, s.1);
            let id = w.killer_ids[0];
            let q = *w.get(d).unwrap();
            w.put_killer(id, (q.x + 200.0, q.y));
            let mut line = false;
            for _ in 0..600 {
                w.tick(Orders::default());
                line |= !w.hunt.as_ref().unwrap().show.lasers.is_empty();
            }
            let told = w.hunter(id).lead.map(|l| (l.what, dist(l.x, l.y, s.0, s.1)));
            check(line && w.hunt.as_ref().unwrap().tally.told == 1, format!("a Deinonychus that saw him tells it where (blue laser {line}): {told:?}"));
            for _ in 0..3 {
                w.beast(DEINO, (q.x + 60.0, q.y + 60.0));
            }
            w.ticks(90.0, Orders::default());
            check(w.creatures.iter().filter(|c| c.sp == DEINO && c.alive).count() == 6 && w.killer_ids.iter().all(|i| w.get(*i).unwrap().health >= VIGOUR), "and neither harms the other in a minute and a half together".into());
        }
        if on(5) {
            // trail cams
            let mut w = World::arena(seed);
            w.land_killers();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.killer_ids[0];
            let cam = TrailCam::new(s.0 + 120.0, s.1, 0.0, id);
            w.hunt.as_mut().unwrap().cams.push(cam);
            w.ticks(3.0, Orders::default());
            let early = w.hunt.as_ref().unwrap().tally.clues.len();
            w.ticks(18.0, Orders::default());
            check(early == 0 && w.hunter(id).lead.map(|l| l.what) == Some(Sign::Cam), "a trail cam reports him when it has turned his way, not before".into());
            let mut w = World::arena(seed);
            w.land_killers();
            let id = w.killer_ids[0];
            w.hunt.as_mut().unwrap().cams.push(TrailCam::new(s.0 + 18.0, s.1, 0.0, id));
            w.tick(Orders { interact: true, ..Default::default() });
            let busy = w.spy.as_ref().unwrap().kit.job.map(|j| (j.name(), j.total));
            w.ticks(1.8, Orders::default());
            let still = !w.hunt.as_ref().unwrap().cams[0].off;
            w.ticks(0.4, Orders::default());
            check(still && w.hunt.as_ref().unwrap().cams[0].off && w.hunter(id).lead.map(|l| l.what) == Some(Sign::CamOff), format!("E takes one out in 2 s ({busy:?}), and its hunter knows"));
            // (and his shots at one, 150 off, that looks the other way)
            for (tool, takes) in [(Tool::Revolver, 1), (Tool::Rifle, 1), (Tool::Bow, 2)] {
                let mut w = World::arena(seed);
                w.land_killers();
                let id = w.killer_ids[0];
                let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                w.hunt.as_mut().unwrap().cams = vec![TrailCam::new(s.0 + 150.0, s.1, 4.5, id)];
                let me = w.spy.as_mut().unwrap();
                (me.tool, me.kit.bow, me.kit.arrows) = (tool, true, 20);
                let at = Some((s.0 + 150.0, s.1));
                w.ticks(2.0, Orders { look: at, ..Default::default() });
                // (hits, whether it still watched after each, and whether its owner knew)
                let (mut hits, mut held, mut knew) = (0, 0, false);
                for _ in 0..12 {
                    let was = w.hunt.as_ref().unwrap().cams[0];
                    w.tick(Orders { look: at, fire: true, ..Default::default() });
                    w.ticks(1.6, Orders { look: at, ..Default::default() });
                    let q = w.hunt.as_ref().unwrap().cams[0];
                    if q.wrecked() {
                        hits += 1;
                        break;
                    } else if q.arrows > was.arrows {
                        (hits, held) = (hits + 1, held + !q.off as i32);
                        knew |= w.hunter(id).lead.map(|l| l.what) == Some(Sign::CamOff);
                    }
                }
                let h = w.hunt.as_ref().unwrap();
                let told = h.tally.clues.iter().any(|c| c.0 == Sign::CamOff);
                check(hits == takes && held == takes - 1 && !knew && h.cams[0].wrecked() && told, format!("{tool:?}: {hits} on target break a trail cam (still watching after {held}), and its hunter knows only then"));
                // (what is left of it stops nothing)
                let c = *w.get(w.spy.as_ref().unwrap().id).unwrap();
                check(w.cam_in_way(&c, 0.0, 600.0).is_none(), "and the wreck stops no shot".into());
            }

            // shock trap
            let mut w = World::arena(seed);
            w.land_killers();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            w.hunt.as_mut().unwrap().show.traps.push(Trap { x: s.0 + 60.0, y: s.1, t: 5.0 });
            let hp = w.spy.as_ref().unwrap().health;
            w.ticks(1.2, Orders { go: (1.0, 0.0), ..Default::default() });
            let a = w.spy.as_ref().map(|s| (s.x, s.shocked)).unwrap();
            w.ticks(0.6, Orders { go: (1.0, 0.0), ..Default::default() });
            let b = w.spy.as_ref().unwrap();
            check(a.1 > 0.0 && (b.x - a.0).abs() < 6.0 && b.health < hp - 5.0 && b.health > hp - 20.0, format!("a shock trap holds his legs ({:.1} s) and costs {:.0} health", TRAP_HOLDS, hp - b.health));
            w.hunt.as_mut().unwrap().show.traps = vec![Trap { x: s.0 + 200.0, y: s.1, t: 5.0 }];
            w.trap_struck(s.0 + 195.0, s.1);
            check(w.hunt.as_ref().unwrap().show.traps.is_empty(), "an arrow sets one off".into());

            // a grenade in a room
            let mut w = World::arena(seed);
            w.land_killers();
            let nav = w.nav.clone().unwrap();
            let (b, r) = (0..nav.ruins.buildings.len()).flat_map(|b| (0..nav.ruins.buildings[b].rooms.len()).map(move |r| (b, r))).find(|&(b, r)| nav.fits[b][r] > 12.0 && nav.ruins.buildings[b].rooms[r].w() > 80.0).unwrap();
            let h = &nav.ruins.buildings[b];
            let m = h.to_world(h.rooms[r].mid().0, h.rooms[r].mid().1);
            w.set_down(m.0, m.1);
            let mut q = w.hunt.take().unwrap();
            w.bursts(&mut q, m.0 + 10.0, m.1);
            w.hunt = Some(q);
            let hp = w.get(w.spy.as_ref().unwrap().id).map_or(0.0, |c| c.health);
            w.set_down(m.0 + 600.0, m.1);
            check(hp < 70.0 && hp > 40.0, format!("a grenade at his feet costs {:.0} of 100", 100.0 - hp));
            let mut k = w.hunt.as_mut().unwrap().killers[0].clone();
            k.arms.grenades = 0;
            let id = k.id;
            *w.hunter(id) = k;
            let mut w2 = World::alone(seed);
            w2.land_killers();
            let id2 = w2.killer_ids[0];
            w2.hunter(id2).arms.grenades = 0;
            w2.ticks(440.0, Orders::default());
            let early = w2.hunter(id2).arms.grenades;
            w2.ticks(20.0, Orders::default());
            let _ = id;
            check(early == 0 && w2.hunter(id2).arms.grenades == 1, "a used grenade is back after 6 hours".into());
        }
        if on(7) {
            // with everything it has, against one that comes for it
            for (sp, d) in [(TREX, 260.0), (TREX, 120.0), (CARN, 260.0), (CARN, 120.0), (TRIC, 150.0)] {
                let (mut lived, mut left, mut felled) = (0, 0.0, 0);
                let tries = 12;
                for k in 0..tries {
                    let mut w = World::arena(seed);
                    w.rng = Rng::new(k as u64 * 31 + 7);
                    let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                    let id = w.one_hunter(0.0, 100.0);
                    w.set_down(s.0 - 3000.0, s.1);
                    let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
                    let foe = w.beast(sp, (at.0 + d, at.1));
                    let q = w.index[&foe];
                    let mut f = w.creatures[q];
                    let c = *w.get(id).unwrap();
                    w.enrage(&mut f, &c);
                    w.creatures[q] = f;
                    let t0 = w.time;
                    let show = std::env::var("ISLA_SHOW").is_ok() && k < 2;
                    let mut last = 0.0;
                    while w.get(foe).is_some() && w.get(id).is_some() && w.time - t0 < 60.0 {
                        w.tick(Orders::default());
                        if show && w.time - last > 0.5 && w.time - t0 < 14.0 {
                            last = w.time;
                            if let (Some(c), Some(f)) = (w.get(id).copied(), w.get(foe).copied()) {
                                let now = w.time;
                                let k = w.hunter(id);
                                println!("   {:.1} plan {:?} hp {:.0} v {:.0} gap {:.0} beam {:?} shoot {:.1} threat {:?} aside {:?} | foe {:?} hp {:.0} v {:.0}", now - t0, k.plan, c.health, c.speed_now, dist(c.x, c.y, f.x, f.y) - c.radius() - f.radius(), k.arms.beam.map(|b| b.t), k.arms.shoot_t, k.arms.threat, k.aside.is_some(), f.state, f.health, f.speed_now);
                            }
                        }
                    }
                    felled += w.get(foe).is_none() as i32;
                    if let Some(c) = w.get(id) {
                        lived += 1;
                        left += c.health;
                    }
                }
                check(lived >= tries * 3 / 4, format!("a {} that comes for it from {d:.0}: it lives through {lived} of {tries}, {:.0} health left, kills {felled}", SPECIES[sp].name, left / lived.max(1) as f32));
            }
        }
        if on(8) {
            // they keep far apart while they look for him, whatever they both hear of him
            let (mut both, mut apart) = (0.0, 0.0);
            for k in 0..3u32 {
                let mut w = World::alone(seed + k);
                w.land_killers();
                let mut rng = Rng::new(k as u64 + 5);
                for _ in 0..6 {
                    w.ticks(100.0, Orders::default());
                    w.spare_him();
                    // (a shard's news now and then, from somewhere he isn't)
                    let p = loop { let p = (rng.range(2000.0, WORLD_W - 2000.0), rng.range(2000.0, WORLD_H - 2000.0)); if w.terrain.is_land(p.0, p.1) { break p; } };
                    w.hunt_shard(p.0, p.1);
                }
                let y = &w.hunt.as_ref().unwrap().tally;
                (both, apart) = (both + y.both, apart + y.apart);
            }
            check(apart > both * 0.75, format!("while both look for him they are over {:.0} apart {:.0}% of the time ({both:.0} s in all)", APART * 0.85, 100.0 * apart / both.max(1.0)));
            // one meets him and the other closes in; the one loses him, and so has the other
            let mut w = World::arena(seed);
            w.land_killers();
            let ids = w.killer_ids.clone();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let far = (0..32).map(|q| { let a = q as f32 * 0.196; (s.0 + a.cos() * 4000.0, s.1 + a.sin() * 4000.0) }).find(|q| q.0 > 500.0 && q.1 > 500.0 && q.0 < WORLD_W - 500.0 && q.1 < WORLD_H - 500.0 && w.terrain.is_land(q.0, q.1)).unwrap();
            w.put_killer(ids[1], far);
            w.put_killer(ids[0], (s.0 + 170.0, s.1));
            let off = |w: &World| w.get(ids[1]).map_or(0.0, |c| dist(c.x, c.y, s.0, s.1));
            let d0 = off(&w);
            for _ in 0..30 {
                // (it stays there and watches him, and can do him no harm)
                w.put_killer(ids[0], (s.0 + 170.0, s.1));
                w.hunter(ids[0]).arms.shoot_t = 9.0;
                w.hunter(ids[0]).arms.grenades = 0;
                w.hunter(ids[0]).since = 0.0;
                w.hunter(ids[0]).lull = 0.0;
                w.ticks(1.0, Orders::default());
                w.me().health = 100.0;
                w.spare_him();
                let i = w.index[&w.spy.as_ref().unwrap().id];
                w.creatures[i].health = 100.0;
            }
            let d1 = off(&w);
            check(d1 < d0 - 900.0, format!("one has him in sight, and the other closes in: {d0:.0} away, 30 s later {d1:.0}"));
            // he is gone from there: neither may know where to
            let away = w.clearing(300.0);
            w.set_down(away.0, away.1);
            let gone = w.time;
            w.ticks(20.0, Orders::default());
            let late = w.hunt.as_ref().unwrap().killers.iter().map(|k| k.lead.map_or(0.0, |l| l.at - gone)).fold(-1e9f32, f32::max);
            let near = w.hunt.as_ref().unwrap().killers.iter().any(|k| k.lead.map_or(false, |l| dist(l.x, l.y, away.0, away.1) < 400.0));
            check(late < 2.0 && !near, format!("it loses him, and so has the other: the last either heard of him is from {late:.1} s after"));
            // (one that comes upon him again by itself calls the other, and that is as it should be: so not in anyone's sight)
            let mut again = 0;
            for _ in 0..200 {
                w.ticks(1.0, Orders::default());
                again += w.hunt.as_ref().unwrap().killers.iter().any(|k| k.sees) as i32;
            }
            println!("     (they had him in sight again for {again} s of that)");
            // (their ways may cross just then: so within the next few minutes)
            let gap = |w: &World| {
                let p: Vec<_> = ids.iter().filter_map(|i| w.get(*i)).map(|c| (c.x, c.y)).collect();
                if p.len() == 2 { dist(p[0].0, p[0].1, p[1].0, p[1].1) } else { 0.0 }
            };
            let mut more = 0;
            while gap(&w) < APART * 0.75 && more < 180 {
                w.ticks(1.0, Orders::default());
                more += 1;
            }
            check(gap(&w) > APART * 0.75, format!("and {} s after he was gone they are far apart again: {:.0}", 220 + more, gap(&w)));
        }
        if on(16) {
            // it keeps out of the way of other animals, unless it can't or needs its meal
            for (sp, how) in [(TREX, "walks its way"), (CARN, "walks its way"), (TREX, "sleeps"), (TREX, "eats, and needs it"), (TREX, "eats, and doesn't need it")] {
                let (mut hurt, mut shots, mut far, mut lived) = (0.0, 0, 0.0f32, 0);
                let tries = 6;
                for n in 0..tries {
                    let mut w = World::arena(seed + n as u32);
                    let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                    let id = w.one_hunter(0.0, 100.0);
                    w.set_down(s.0 - 3000.0, s.1);
                    let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
                    let foe = w.beast(sp, (at.0 + 220.0, at.1));
                    let q = w.index[&foe];
                    // (it warns it off first, as they do)
                    (w.creatures[q].irate, w.creatures[q].irate_at, w.creatures[q].state) = (10.0, Some(id), State::Irate);
                    if how.starts_with("eats") {
                        let mut b = w.carcasses.first().cloned().unwrap_or(Carcass { x: 0.0, y: 0.0, meat: 0.0, max: 0.0, sp: PARA, age: 0.0, heading: 0.0, scale: 1.0, charred: false });
                        (b.x, b.y, b.meat, b.max, b.sp) = (at.0, at.1, 110.0, 110.0, PARA);
                        w.carcasses = vec![b];
                    }
                    let k = w.hunter(id);
                    (k.cam_t, k.owed, k.hunger) = (f32::MAX, 0.0, match how { "eats, and needs it" => 8.0, "eats, and doesn't need it" => 60.0, _ => 95.0 });
                    match how {
                        "sleeps" => (k.plan, k.nap, k.owed) = (Plan::Sleep, 60.0, 60.0),
                        "walks its way" => {}
                        _ => (k.plan, k.goal) = (Plan::Feed, at),
                    }
                    for i in 0..60 {
                        w.ticks(1.0 / 3.0, Orders::default());
                        if std::env::var("ISLA_SHOW").is_ok() && n < 2 && i < 34 {
                            if let (Some(c), Some(f)) = (w.get(id).copied(), w.get(foe).copied()) {
                                let k = w.hunter(id);
                                println!("  {how} {n} {i}: {:?} hunger {:.0} hp {:.0} v {:.0} beam {:?} threat {:?} aside {} run {:.1} stuck {:.1} | {:?} d {:.0} v {:.0} at it {} {}", k.plan, k.hunger, c.health, c.speed_now, k.arms.beam.map(|b| b.t), k.arms.threat, k.aside.is_some(), k.arms.run_t, k.stuck, f.state, dist(c.x, c.y, f.x, f.y), f.speed_now, f.target_id == Some(id), f.irate_at == Some(id));
                            }
                        }
                    }
                    let b = &w.hunt.as_ref().unwrap().tally.beasts;
                    (hurt, shots) = (hurt + b.hurt, shots + b.shots[1]);
                    if let (Some(c), Some(f)) = (w.get(id), w.get(foe)) {
                        far += dist(c.x, c.y, f.x, f.y) / tries as f32;
                    }
                    lived += w.get(id).is_some() as i32;
                }
                let stands = how == "eats, and needs it";
                check(lived == tries && if stands { shots > 0 } else { shots <= 4 && hurt < 130.0 * tries as f32 / 4.0 && far > 250.0 }, format!("a {} comes for one that {how}: {shots} pulses at it, {hurt:.0} health lost, {far:.0} apart after 20 s ({tries} tries)", SPECIES[sp].name));
            }
            // of two bodies it goes to the one that no big hunter stands by, though that is farther
            let (mut safe, mut dared) = (0, 0);
            for n in 0..6u32 {
                for hunger in [40.0, 8.0] {
                    let mut w = World::arena(seed + n);
                    let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                    let id = w.one_hunter(0.0, 10.0);
                    w.set_down(s.0 - 3000.0, s.1);
                    let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
                    let body = |x: f32| Carcass { x: at.0 + x, y: at.1, meat: 110.0, max: 110.0, sp: PARA, age: 0.0, heading: 0.0, scale: 1.0, charred: false };
                    w.carcasses = vec![body(330.0), body(-390.0)];
                    w.beast(TREX, (at.0 + 345.0, at.1 + 20.0));
                    w.hunter(id).hunger = hunger;
                    let c = *w.get(id).unwrap();
                    let k = w.hunter(id).clone();
                    let m = w.meat_for(&c, &k, false);
                    if hunger > 20.0 { safe += (m == Some((at.0 - 390.0, at.1))) as i32 } else { dared += (m == Some((at.0 + 330.0, at.1))) as i32 }
                }
            }
            check(safe >= 5 && dared >= 5, format!("a T. rex by the nearer of two bodies: hungry, it goes to the other ({safe} of 6); famished, to the nearer ({dared} of 6)"));

            // and its temper
            let mut w = World::alone(seed);
            let id = w.one_hunter(0.0, 4000.0);
            let (now, came) = (w.time, w.time);
            let k = w.hunter(id);
            let v: Vec<f32> = [0.0, 200.0, 600.0, 1000.0, 1800.0].iter().map(|t| k.vexed(now + t, came)).collect();
            check(v[0] == 0.0 && v.windows(2).all(|q| q[1] >= q[0]) && v[2] > 0.1 && v[4] == 1.0, format!("it loses its patience as time goes by without a sight of him: {v:.2?} after 0, 200, 600, 1000 and 1800 s"));
            let mut p = [[0u32; 4]; 3];
            let mut breaks = [0, 0, 0];
            for (n, late) in [(0, 0.0), (1, 1800.0), (2, 1800.0)] {
                let mut w = World::alone(seed);
                w.at_the_hour(12.0);
                let id = w.one_hunter(0.0, 4000.0);
                // (in a settlement, with ground behind it that it has been over)
                let t = { let q = &w.nav.as_ref().unwrap().ruins.settlements[0]; (q.x, q.y) };
                w.put_killer(id, t);
                w.time += late + 100.0;
                let (now, c) = (w.time, *w.get(id).unwrap());
                let mut h = w.hunt.take().unwrap();
                h.first = Some(now - late);
                for i in 0..2000 {
                    let mut k = h.killers[0].clone();
                    (k.wits.whim, k.wits.whim_t, k.pause, k.lead) = (None, 0.0, 0.0, None);
                    k.wits.looked = vec![(t.0 + 700.0, t.1, now - 100.0)];
                    if n == 2 {
                        k.lead = Some(Clue { what: Sign::Shot, x: t.0, y: t.1, err: 50.0, at: now - 10.0, head: None });
                    }
                    if w.on_a_whim(&mut h, &mut k, &c, None, if n == 2 { 10.0 } else { 1e9 }) {
                        let q = k.wits.whim.unwrap().what;
                        p[n][q.nth()] += 1;
                        breaks[n] += matches!(q, killer::mood::What::Door(_, true)) as i32;
                    }
                    let _ = i;
                }
            }
            let sum = |n: usize| p[n].iter().sum::<u32>();
            check(sum(0) > 40 && sum(0) < 130 && sum(1) > 560 && sum(1) < 800 && p[1].iter().all(|q| *q > 60) && breaks[0] < 8 && breaks[1] > 20, format!("asked 2000 times, it acts on a whim {} times while it is calm and {} when furious (a house, back, away, in wait: {:?}); it would batter a door down {} and {} times", sum(0), sum(1), p[1], breaks[0], breaks[1]));
            check(sum(2) == 0, format!("with fresh news of him it keeps to that: {} whims", sum(2)));

            // furious, it still knows nothing of him that it hasn't been told
            let go = |move_him: bool| {
                let mut w = World::alone(seed);
                w.land_killers();
                if move_him {
                    let p = w.clearing(150.0);
                    w.set_down(p.0, p.1);
                }
                let now = w.time;
                w.hunt.as_mut().unwrap().first = Some(now - 2000.0);
                let mut way = Vec::new();
                for _ in 0..(400.0 / STEP) as usize {
                    w.weather = Weather::Mild;
                    w.tick(Orders::default());
                    if !w.hunt.as_ref().unwrap().tally.clues.is_empty() {
                        break;
                    }
                    way.push(w.killer_ids.iter().map(|i| w.get(*i).map(|c| (c.x, c.y)).unwrap()).collect::<Vec<_>>());
                }
                (way, w.hunt.as_ref().unwrap().tally.whims)
            };
            let ((p, q), (r, _)) = (go(false), go(true));
            let n = p.len().min(r.len());
            check(n > 400 && p[..n - 1] == r[..n - 1] && q.iter().sum::<u32>() > 0, format!("furious, they still go the same way wherever he is ({:.0} s of it, {q:?} whims)", n as f32 * STEP));
        }
        if on(12) {
            // spiteful animals (spite.rs)
            let (mut many, mut some, mut kinds) = (0, 0, std::collections::BTreeMap::new());
            for s in 0..6 {
                for c in World::new(seed + s).creatures.iter().filter(|c| c.def().diet == Diet::Carn) {
                    many += 1;
                    if c.spiteful() {
                        some += 1;
                        *kinds.entry(c.def().name).or_insert(0) += 1;
                    }
                }
            }
            let share = some as f32 / many as f32;
            check((0.12..0.25).contains(&share), format!("spiteful by nature: {some} of {many} hunters on 6 islands ({:.0}%): {kinds:?}", share * 100.0));
            // it has lost him, and he walks on
            #[derive(Clone, Copy, PartialEq, Debug)]
            enum Case { Grass, Soft, Meek, Hungry, Hurt, Mightier }
            let (mut tell, mut told) = (Vec::new(), Vec::new());
            for case in [Case::Grass, Case::Soft, Case::Meek, Case::Hungry, Case::Hurt, Case::Mightier] {
                let (mut n, mut set_out, mut caught, mut far) = (0, 0, 0, 0.0f32);
                for k in 0..if matches!(case, Case::Grass | Case::Soft) { 12u32 } else { 4 } {
                    let mut w = World::alone(seed + k % 4);
                    w.at_the_hour(11.0);
                    w.killers_wanted = 0;
                    let soft = case != Case::Grass;
                    let (p, a) = if soft { w.sands(620.0) } else { (w.clearing(420.0), k as f32 * 0.7) };
                    w.set_down(p.0, p.1);
                    w.land_killers();
                    let mut c = w.new_creature(CARN, p.0 - a.cos() * 60.0, p.1 - a.sin() * 60.0, 1.0, true, false);
                    c.age = c.def().growth_s() * 1.3;
                    c.stats[AGG] = 9.0;
                    while c.spiteful() == (case == Case::Meek) {
                        c.id += 1;
                    }
                    (c.hunger, c.thirst, c.fatigue, c.health) = (55.0, 90.0, 5.0, c.max_health());
                    let id = c.id;
                    // (he has 30 s on it)
                    w.ticks(30.0, Orders { go: (a.cos(), a.sin()), ..Default::default() });
                    w.next_id = w.next_id.max(id + 1);
                    w.creatures.push(c);
                    w.rebuild_index();
                    w.stories.ashore(w.time, &c);
                    let him = w.spy.as_ref().unwrap().id;
                    let j = w.index[&id];
                    (w.creatures[j].last_seen_x, w.creatures[j].last_seen_y) = p;
                    let q = w.creatures[j];
                    let mut h = w.hunt.take().unwrap();
                    w.creatures[j].target_id = Some(him);
                    w.bears_grudges(&mut h, STEP);
                    w.creatures[j].target_id = None;
                    w.time += STEP * 2.0;
                    w.bears_grudges(&mut h, STEP);
                    w.hunt = Some(h);
                    n += 1;
                    set_out += w.tracks_him(&w.creatures[w.index[&id]]) as i32;
                    let mut t = 0.0;
                    while t < 100.0 && w.spy.as_ref().unwrap().end.is_none() {
                        w.weather = Weather::Mild;
                        // (his way ends where the beach does)
                        w.tick(Orders { go: if t < if soft { 0.0 } else { 60.0 } { (a.cos(), a.sin()) } else { (0.0, 0.0) }, ..Default::default() });
                        t += STEP;
                        let Some(&j) = w.index.get(&id) else { break };
                        far = far.max(dist(w.creatures[j].x, w.creatures[j].y, q.x, q.y));
                        if w.hunt.as_ref().unwrap().tally.caught_up > 0 {
                            caught += 1;
                            break;
                        }
                        if t > 4.0 && t < 4.0 + STEP * 1.5 {
                            match case {
                                Case::Hungry => w.creatures[j].hunger = 20.0,
                                Case::Hurt => w.creatures[j].health *= 0.4,
                                Case::Mightier => {
                                    let mut r = w.new_creature(TREX, w.creatures[j].x + 200.0, w.creatures[j].y, 1.0, true, false);
                                    r.age = r.def().growth_s() * 1.3;
                                    r.hunger = 100.0;
                                    w.creatures.push(r);
                                    w.rebuild_index();
                                }
                                _ => {}
                            }
                        }
                        if t > 5.5 && !w.tracks_him(&w.creatures[w.index[&id]]) {
                            break;
                        }
                    }
                    // how its story tells of it; and of the end, when it came up with him: it kills him, he shoots it, he gets off the
                    // island, or something else has him
                    let met = w.hunt.as_ref().unwrap().tally.caught_up > 0;
                    match if met { k % 4 } else { 9 } {
                        0 => while w.spy.as_ref().unwrap().end.is_none() && t < 160.0 {
                            t += STEP;
                            w.tick(Orders::default());
                        },
                        1 => {
                            let mut s = w.spy.take().unwrap();
                            let (c, i) = (*w.get(s.id).unwrap(), w.index[&id]);
                            w.fell(&mut s, &c, i);
                            w.spy = Some(s);
                        }
                        2 => w.spy.as_mut().unwrap().end = Some(End::Extracted),
                        3 => {
                            let i = w.index[&him];
                            (w.creatures[i].health, w.creatures[i].alive) = (0.0, false);
                            (w.spy.as_mut().unwrap().by, w.spy.as_mut().unwrap().by_id) = ("Utahraptor", 0);
                        }
                        _ => {}
                    }
                    for _ in 0..3 {
                        w.step(STEP);
                    }
                    if let Some(l) = w.stories.lives.get(&id) {
                        let lines: Vec<String> = l.moments.iter().skip(1).map(|m| w.moment_text(l, m)).collect();
                        let line = lines.join("; ");
                        if !told.iter().any(|q: &(Case, u32, String)| q.0 == case && q.2 == line) {
                            told.push((case, if met { k % 4 } else { 9 }, line));
                        }
                    }
                }
                tell.push((case, n, set_out, caught, far));
            }
            for (case, n, set_out, caught, far) in tell {
                let ok = match case {
                    Case::Soft => set_out == n && caught * 4 >= n * 3,
                    Case::Grass => set_out == n && caught < n,
                    Case::Meek => set_out == 0,
                    _ => set_out == n && caught == 0,
                };
                check(ok, format!("{case:?}: {set_out} of {n} set out on his track, {caught} came up with him, at most {far:.0} from where they lost him"));
            }
            for q in &told {
                println!("     story ({:?}): {}", q.0, q.2);
            }
            let tells = |c: Case, end: u32, part: &str| told.iter().filter(|q| q.0 == c && (q.1 == end || end == 9)).all(|q| q.2.contains(part)) && told.iter().any(|q| q.0 == c && (q.1 == end || end == 9));
            check(
                tells(Case::Hungry, 9, "hunger and thirst") && tells(Case::Hurt, 9, "too badly hurt") && tells(Case::Mightier, 9, "something mightier") && tells(Case::Meek, 9, "") && !told.iter().any(|q| q.0 == Case::Meek && q.2.contains("rage"))
                    && [(0, "caught and killed the spy"), (1, "was shot by the spy"), (2, "the spy got off the island"), (3, "something else had killed the spy")].iter().all(|e| tells(Case::Soft, e.0, e.1)),
                "its story tells of the rage, and how it ended: gave up, killed him, was shot, he got away, or something else had him".into(),
            );
        }
        if on(28) {
            // each kind that can be spiteful loses him as it does in play: he is out of its sight and walks on, and it first looks round
            // about where it last saw him, by its own hunting, before its rage begins
            // (ISLA_KIND=deinonychus and so on: only that one)
            let kind = std::env::var("ISLA_KIND").ok();
            for sp in [DEINO, UTAH, CARN, TREX, VELO, BARY].into_iter().filter(|&s| kind.as_deref().map_or(true, |k| k == SPECIES[s].id)) {
                for soft in [true, false] {
                    let (mut n, mut set_out, mut met, mut held) = (0, 0, 0, Vec::new());
                    let (mut calls, mut apart) = (0, f32::MAX);
                    let mut whys = std::collections::BTreeMap::new();
                    for k in 0..12u32 {
                        let mut w = World::alone(seed + k % 4);
                        w.at_the_hour(11.0);
                        w.killers_wanted = 0;
                        let (p, a) = if soft { w.sands(620.0) } else { (w.clearing(420.0), k as f32 * 0.7) };
                        w.set_down(p.0, p.1);
                        w.land_killers();
                        let mut c = w.new_creature(sp, p.0 - a.cos() * 60.0, p.1 - a.sin() * 60.0, 1.0, true, false);
                        c.age = c.def().growth_s() * 1.3;
                        c.stats = [6.0; 6];
                        c.stats[AGG] = 8.0;
                        while !c.spiteful() {
                            c.id += 1;
                        }
                        (c.hunger, c.thirst, c.fatigue, c.health) = (55.0, 90.0, 5.0, c.max_health());
                        let (id, him) = (c.id, w.spy.as_ref().unwrap().id);
                        // (which of his steps on grass leave a print goes by their number: another stretch each time)
                        w.hunt.as_mut().unwrap().next_print = 500 * k;
                        // (he has 15 s on it: it last had him in sight as he set out)
                        let saw = killer::spite::Sight { id, at: p, t: w.time, a };
                        w.hunt.as_mut().unwrap().sights.push(saw);
                        let go = Orders { go: (a.cos(), a.sin()), ..Default::default() };
                        w.ticks(15.0, go);
                        w.next_id = w.next_id.max(id + 1);
                        (c.target_id, c.last_seen_x, c.last_seen_y, c.search_t, c.state) = (Some(him), p.0, p.1, 22.0, State::Hunting);
                        w.creatures.push(c);
                        w.rebuild_index();
                        w.stories.ashore(w.time, &c);
                        n += 1;
                        let (mut t, mut on_it, mut out, mut called) = (0.0, 0.0f32, false, f32::MIN);
                        while t < 240.0 && w.spy.as_ref().unwrap().end.is_none() {
                            w.weather = Weather::Mild;
                            // (he stops where the beach does, or after a minute)
                            w.tick(if t < if soft { 0.0 } else { 45.0 } { go } else { Orders::default() });
                            t += STEP;
                            let Some(&j) = w.index.get(&id) else { break };
                            let on_track = w.tracks_him(&w.creatures[j]);
                            out |= on_track;
                            on_it += if on_track { STEP } else { 0.0 };
                            // (it is alone on the island with him: any voice of its kind is its own)
                            let spoke = w.sound_events.iter().any(|e| e.3 == sp && matches!(e.0, heard::CALL | heard::THREAT));
                            w.sound_events.clear();
                            if spoke && on_track {
                                calls += 1;
                                apart = apart.min(t - called);
                                called = t;
                            }
                            let h = w.hunt.as_ref().unwrap();
                            if h.tally.caught_up > 0 || out && !on_track || !out && t > 60.0 {
                                break;
                            }
                        }
                        let h = w.hunt.as_ref().unwrap();
                        set_out += out as u32;
                        met += (h.tally.caught_up > 0) as u32;
                        if out {
                            held.push(on_it);
                            *whys.entry(if h.tally.caught_up > 0 { "caught up" } else { h.let_go.last().map_or("still on it", |l| l.2) }).or_insert(0) += 1;
                        }
                    }
                    held.sort_by(f32::total_cmp);
                    let mid = held.get(held.len() / 2).copied().unwrap_or(0.0);
                    println!("     {} on {}: {set_out} of {n} set out, {met} caught up, on his track for {mid:.0} s (median; {:.0} to {:.0}); {whys:?}", SPECIES[sp].name, if soft { "sand and mud" } else { "grass" }, held.first().unwrap_or(&0.0), held.last().unwrap_or(&0.0));
                    if set_out > 0 {
                        let all: f32 = held.iter().sum();
                        check(calls >= set_out && apart >= 11.9, format!("it calls out on his track: {calls} times in {set_out} pursuits, every {:.0} s, never less than {:.0} s apart", all / calls.max(1) as f32, apart.min(999.0)));
                    }
                    if !soft {
                        check(set_out * 2 > n && mid > 30.0, format!("a spiteful {} keeps after him over grass for more than half a minute", SPECIES[sp].name));
                    }
                }
            }
        }
        if on(29) {
            // a spiteful Deinosuchus: along the bank it follows him and comes up with him; where he goes inland it stops at the end of its
            // reach and lies in wait in the water; and it goes for him when he comes back to it
            let inland = |w: &World, x: f32, y: f32| w.nearest_water(x, y, false).map_or(f32::MAX, |q| q.2);
            for case in ["bank", "inland", "back"] {
                let (mut n, mut set_out, mut met, mut lay, mut at_water, mut furthest, mut calls, mut hushed) = (0, 0, 0, 0, 0, 0.0f32, 0, true);
                for k in 0..8u32 {
                    let mut w = World::alone(seed + k % 4);
                    w.at_the_hour(11.0);
                    w.killers_wanted = 0;
                    // (a way from the water's edge: along it, or straight away from it)
                    let mut rng = Rng::new(11 + k as u64);
                    let way = (0..400_000).find_map(|_| {
                        let (x, y, a) = (rng.range(800.0, WORLD_W - 800.0), rng.range(800.0, WORLD_H - 800.0), rng.range(0.0, 6.28));
                        let far = if case == "bank" { 700.0 } else { 1000.0 };
                        ((40.0..110.0).contains(&inland(&w, x, y))
                            && (1..=14).all(|i| {
                                let q = (x + a.cos() * far * i as f32 / 14.0, y + a.sin() * far * i as f32 / 14.0);
                                w.terrain.is_land(q.0, q.1) && w.terrain.depth_at(q.0, q.1) <= 0.0 && !w.wall_between(x, y, q.0, q.1) && w.takes_prints(q.0, q.1) > 0.0
                                    && if case == "bank" { inland(&w, q.0, q.1) < 250.0 && w.takes_prints(q.0, q.1) >= 600.0 } else { i < 14 || inland(&w, q.0, q.1) > 700.0 }
                            }))
                        .then_some(((x, y), a))
                    });
                    let Some((p, a)) = way else { continue };
                    w.set_down(p.0, p.1);
                    w.land_killers();
                    let mut c = w.new_creature(DSUC, p.0 - a.cos() * 60.0, p.1 - a.sin() * 60.0, 1.0, true, false);
                    c.age = c.def().growth_s() * 1.3;
                    c.stats = [6.0; 6];
                    c.stats[AGG] = 8.0;
                    while !c.spiteful() {
                        c.id += 1;
                    }
                    (c.hunger, c.thirst, c.fatigue, c.health) = (45.0, 90.0, 5.0, c.max_health());
                    let (id, him) = (c.id, w.spy.as_ref().unwrap().id);
                    w.hunt.as_mut().unwrap().sights.push(killer::spite::Sight { id, at: p, t: w.time, a });
                    let out = Orders { go: (a.cos(), a.sin()), ..Default::default() };
                    let back = Orders { go: (-a.cos(), -a.sin()), ..Default::default() };
                    let lead = if case == "bank" { 14.0 } else { 22.0 };
                    w.ticks(lead, out);
                    w.next_id = w.next_id.max(id + 1);
                    (c.target_id, c.last_seen_x, c.last_seen_y, c.search_t, c.state) = (Some(him), p.0, p.1, 1.0, State::Hunting);
                    w.creatures.push(c);
                    w.rebuild_index();
                    w.stories.ashore(w.time, &c);
                    // (it has been after him until now)
                    let mut h = w.hunt.take().unwrap();
                    w.bears_grudges(&mut h, STEP);
                    w.hunt = Some(h);
                    n += 1;
                    let (mut t, mut on, mut lies) = (0.0, false, None);
                    while t < 230.0 && w.spy.as_ref().unwrap().end.is_none() {
                        w.weather = Weather::Mild;
                        // (he goes on till he is well inland; and back when it has lain for a while)
                        let s = (w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y);
                        let o = match lies {
                            Some(at) if case == "back" && t > at + 10.0 && dist(s.0, s.1, p.0, p.1) > 40.0 => back,
                            _ if case != "bank" && lies.is_none() && inland(&w, s.0, s.1) < 650.0 => out,
                            _ => Orders::default(),
                        };
                        w.tick(o);
                        t += STEP;
                        let Some(&j) = w.index.get(&id) else { break };
                        let q = w.creatures[j];
                        let spoke = w.sound_events.iter().any(|e| e.3 == DSUC && matches!(e.0, heard::CALL | heard::THREAT));
                        w.sound_events.clear();
                        let waits = w.lies_in_wait_for_him(&q);
                        if w.tracks_him(&q) {
                            on = true;
                            calls += spoke as u32;
                            hushed &= !(waits && spoke);
                            furthest = furthest.max(inland(&w, q.x, q.y));
                        }
                        if waits && lies.is_none() {
                            lies = Some(t);
                            at_water += (inland(&w, q.x, q.y) < 60.0) as u32;
                        }
                        if w.hunt.as_ref().unwrap().tally.caught_up > 0 || lies.map_or(false, |l| case == "inland" && t > l + 30.0) {
                            break;
                        }
                    }
                    if std::env::var("ISLA_SHOW").is_ok() {
                        let q = w.get(id).copied();
                        println!("     {case} {k}: {t:.0} s, on it {on}, lay {lies:?}, {:?}, {:?}", q.map(|q| (q.state as u32, q.hunger as i32, dist(q.x, q.y, p.0, p.1) as i32, inland(&w, q.x, q.y) as i32)), w.hunt.as_ref().map(|h| (h.tally.caught_up, h.tally.grudges, h.let_go.clone())));
                    }
                    set_out += on as u32;
                    lay += lies.is_some() as u32;
                    met += (w.hunt.as_ref().unwrap().tally.caught_up > 0) as u32;
                }
                let ok = n >= 4 && set_out == n && hushed && furthest < 500.0 && calls >= set_out && match case {
                    "bank" => met * 4 >= n * 3,
                    "inland" => met == 0 && lay == n && at_water == n,
                    _ => lay == n && met * 4 >= n * 3,
                };
                check(ok, format!("a spiteful Deinosuchus, {case}: {set_out} of {n} set out, {lay} lay in wait ({at_water} in or by the water), {met} came up with him; at most {furthest:.0} from water; {calls} calls, {} while it lay", if hushed { "none" } else { "some" }));
            }
        }
        if on(13) {
            // none of them until he takes his first shard: then they come from the far side
            let (mut got, mut held) = (Vec::new(), true);
            for k in 0..4 {
                let mut w = World::new(seed + k);
                if !w.land_spy() {
                    continue;
                }
                w.begin_hunt();
                let him = w.spy.as_ref().unwrap().id;
                let at = {
                    let s = w.spy.as_mut().unwrap();
                    s.shard.found = true;
                    (s.shard.x, s.shard.y)
                };
                w.ticks(5.0, Orders::default());
                held &= w.killer_ids.is_empty() && w.killers_to_come() && w.killers_warning().is_none() && w.creatures.iter().all(|c| !outsized(c));
                w.set_down(at.0, at.1);
                w.tick(Orders { interact: true, ..Default::default() });
                held &= w.spy.as_ref().unwrap().secured.len() == 1 && w.killer_ids.len() == 2 && !w.killers_to_come() && w.killers_warning() == Some(2) && w.killers_warning().is_none();
                // (how much of the island is nearer to him than they are)
                let mut land = Vec::new();
                for i in 0..60 {
                    for j in 0..40 {
                        let p = (WORLD_W * (i as f32 + 0.5) / 60.0, WORLD_H * (j as f32 + 0.5) / 40.0);
                        if w.terrain.is_land(p.0, p.1) {
                            land.push(dist(p.0, p.1, at.0, at.1));
                        }
                    }
                }
                let ds = |w: &World| w.killer_ids.iter().map(|i| w.get(*i).map_or(0.0, |c| dist(c.x, c.y, at.0, at.1))).collect::<Vec<_>>();
                let d0 = ds(&w);
                let share = d0.iter().map(|d| land.iter().filter(|q| *q < d).count() as f32 / land.len() as f32).fold(1.0, f32::min);
                let c: Vec<(f32, f32)> = w.killer_ids.iter().map(|i| w.get(*i).map(|c| (c.x, c.y)).unwrap()).collect();
                let apart = dist(c[0].0, c[0].1, c[1].0, c[1].1);
                // (they set out for him: the nearer one at once)
                for _ in 0..(40.0 / STEP) as usize {
                    if w.get(him).is_some() {
                        w.tick(Orders::default());
                    }
                }
                let came = d0.iter().zip(ds(&w)).map(|q| q.0 - q.1).fold(f32::MIN, f32::max);
                got.push((d0[0] as i32, d0[1] as i32, apart as i32, (share * 100.0) as i32, came as i32));
            }
            check(held, "no hunters before the first shard; with it there are two, and Mission Control has word of them once".into());
            check(got.iter().all(|g| g.3 >= 80 && g.2 > 1500 && g.4 > 1000), format!("they come from the far side (how far each is, how far apart, % of the island nearer to him, how much nearer after 40 s): {got:?}"));

            // the roar roots small animals near it for a moment, and then they run; not a T. rex, nor him
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.one_hunter(0.0, 300.0);
            let small = w.beast(DRYO, (s.0 + 300.0, s.1 + 160.0));
            let big = w.beast(TREX, (s.0 + 300.0, s.1 - 290.0));
            w.tick(Orders::default());
            let c = *w.get(id).unwrap();
            let mut h = w.hunt.take().unwrap();
            let mut k = h.killers.remove(0);
            w.roars(&mut h, &mut k, &c, FRIGHT_AFAR);
            h.killers.push(k);
            w.hunt = Some(h);
            let (froze, stood) = (w.is_dazed(small), w.is_dazed(big));
            let p0 = w.get(small).map(|q| (q.x, q.y)).unwrap();
            let him = (w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y);
            w.ticks(1.0, Orders { go: (-1.0, 0.0), ..Default::default() });
            let still = w.get(small).map_or(0.0, |q| dist(q.x, q.y, p0.0, p0.1));
            let went = dist(w.spy.as_ref().unwrap().x, w.spy.as_ref().unwrap().y, him.0, him.1);
            w.ticks(4.0, Orders::default());
            let ran = w.get(small).map_or(0.0, |q| dist(q.x, q.y, p0.0, p0.1));
            check(froze && !stood && still < 12.0 && ran > 100.0 && went > 30.0, format!("a roar roots a Dryosaurus {still:.0} from where it stood for a second, then it runs ({ran:.0}); a T. rex isn't rooted ({stood}), and he walks on ({went:.0})"));

            // a shard: they scream over his radio, once, and each really roars where it is, out of its sleep too; not one that is fleeing.
            // The first brings them, and there is no scream at that one
            let mut w = World::arena(seed);
            w.killers_wanted = 2;
            w.begin_hunt();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            w.hunt_shard(s.0, s.1);
            let first = (w.killer_ids.len(), w.killers_scream(), w.killers_warning());
            w.hunt_shard(s.0, s.1);
            let first = (first, w.killers_scream());
            check(first == ((2, false, Some(2)), true), format!("his first shard brings them, with Mission Control's word and no scream; the second has the scream: {first:?}"));
            let mut w = World::arena(seed);
            w.killers_wanted = 2;
            w.land_killers();
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            w.killers_scream();
            let ids = w.killer_ids.clone();
            let mut got = Vec::new();
            for plan in [Plan::Sleep, Plan::Break] {
                w.put_killer(ids[0], (s.0 + 700.0, s.1));
                let now = w.time;
                let k = w.hunter(ids[0]);
                (k.plan, k.nap, k.owed, k.arms.roar, k.lull) = (plan, 60.0, 80.0, None, now + 20.0);
                w.hunter(ids[1]).arms.roar = None;
                w.ticks(0.2, Orders::default());
                let quiet = w.killer_roars().is_empty();
                w.hunt_shard(s.0, s.1);
                let heard = (w.killers_scream(), w.killers_scream());
                w.ticks(0.2, Orders::default());
                let on = ids.iter().map(|i| w.hunter(*i).arms.roar.is_some()).collect::<Vec<_>>();
                got.push((quiet, heard, on, w.hunter(ids[0]).plan == Plan::Sleep));
            }
            check(got == [(true, (true, false), vec![true, true], false), (true, (true, false), vec![false, true], false)], format!("as he takes a shard they scream over his radio, once; each roars where it is: one asleep, which it wakes, and the other {:?}, one fleeing and the other {:?}", got[0].2, got[1].2));

            // it yells as it joins a fight, though he fired first from out of its sight and it had roared not long ago; not again at once
            let (mut yelled, mut twice) = (0, 0);
            for t in 0..6u64 {
                let mut w = World::arena(seed);
                let id = w.one_hunter(t as f32 * 1.05, 560.0);
                w.hunt.as_mut().unwrap().reroll(900 + t);
                // (he is to live through it)
                let i = w.index[&w.spy.as_ref().unwrap().id];
                for _ in 0..(20.0 / STEP) as usize {
                    w.creatures[i].health = 100.0;
                    w.me().health = HEALTH;
                    w.tick(Orders::default());
                }
                let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().map(|s| (s.x, s.y)).unwrap());
                let d = dist(c.x, c.y, s.0, s.1).max(1.0);
                w.put_killer(id, (s.0 + (c.x - s.0) / d * 560.0, s.1 + (c.y - s.1) / d * 560.0));
                let now = w.time;
                let k = w.hunter(id);
                // (nothing left of the last fight)
                k.arms = Default::default();
                (k.arms.roar_t, k.plan, k.sees, k.notice, k.seen, k.arms.joined, k.lull) = (200.0, Plan::Search, false, 0.0, None, now - 60.0, 0.0);
                let i = w.index[&w.spy.as_ref().unwrap().id];
                w.creatures[i].health = 100.0;
                w.me().health = HEALTH;
                w.killer_struck(id, 12.0);
                w.ticks(0.7, Orders::default());
                let k = w.hunter(id);
                yelled += (k.plan == Plan::Fight && k.arms.roar.is_some()) as i32;
                // (it loses him for a moment, and has him again)
                (k.plan, k.arms.roar, k.arms.roar_t) = (Plan::Search, None, 200.0);
                w.killer_struck(id, 1.0);
                w.ticks(0.7, Orders::default());
                twice += w.hunter(id).arms.roar.is_some() as i32;
            }
            check(yelled == 6 && twice == 0, format!("shot at from out of its sight, it comes for him with a yell {yelled} times of 6, though it had roared not long before; finding him again a moment later, {twice}"));

            // it roars in a fight, and breaks off when it draws off or dies, each with its own sound
            let (mut roars, mut secs, mut told) = (0, 0.0, 0);
            let mut cut = [(0, 0), (0, 0)];
            let mut said = [0, 0];
            for t in 0..12u32 {
                let mut w = World::arena(seed);
                w.at_the_hour(11.0);
                w.killers_wanted = 2;
                let id = w.one_hunter(t as f32 * 0.5, 260.0);
                w.spared = true;
                // (it knows he is there)
                let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                w.hunt_shard(s.0, s.1);
                w.hunter(id).arms.answers = false;
                let mut end = 90.0f32;
                let t0 = w.time;
                let mut done = false;
                while w.time - t0 < end && w.get(id).is_some() {
                    let i = w.index[&w.spy.as_ref().unwrap().id];
                    w.creatures[i].health = 100.0;
                    w.spy.as_mut().unwrap().health = 100.0;
                    w.tick(Orders::default());
                    let Some(k) = w.hunt.as_ref().unwrap().killers.first() else { break };
                    secs += if k.plan == Plan::Fight { STEP } else { 0.0 };
                    let on = !w.killer_roars().is_empty() && k.arms.roar.map_or(false, |r| r.left > 2.0);
                    // (some at the first, some at the second)
                    if on && !done && k.plan == Plan::Fight && k.arms.roars > (t / 2) % 2 {
                        done = true;
                        end = w.time - t0 + 1.0;
                        // (shot to within an inch of its life, or dead)
                        let j = w.index[&id];
                        let which = (t % 2) as usize;
                        if which == 0 {
                            // (its last charge behind it: before that it doesn't draw off)
                            w.hunter(id).arms.spent = true;
                            w.creatures[j].health = VIGOUR * 0.2;
                        } else {
                            w.creatures[j].health = -1.0;
                            w.creatures[j].alive = false;
                        }
                        // (as `tick` does it, but for listening)
                        for _ in 0..3 {
                            w.move_spy(&Orders::default(), STEP);
                            w.step(STEP);
                            w.after_spy_step();
                            for q in w.spy.as_mut().unwrap().cues.drain(..) {
                                said[0] += (q.name == "killer_retreat") as i32;
                                said[1] += (q.name == "killer_death") as i32;
                            }
                        }
                        cut[which].0 += 1;
                        told += (w.killer_fell() == Some(0) && w.killer_fell().is_none()) as i32;
                        cut[which].1 += w.killer_roars().is_empty() as i32;
                    }
                }
                roars += w.hunt.as_ref().unwrap().tally.roars;
            }
            check(roars >= 10 && cut.iter().all(|c| c.0 >= 3 && c.0 == c.1), format!("{roars} roars in {secs:.0} s of fights; broken off when it drew off {} of {} times, when it died {} of {}", cut[0].1, cut[0].0, cut[1].1, cut[1].0));
            // (it steals away from him without a sound since 28 Dec 2026, unless he still sees it when it is off)
            check(said[0] <= cut[0].0 && said[1] >= cut[1].0 && told == cut[1].0, format!("its retreat was heard {} times, its death {}, and he was told of that {told} times", said[0], said[1]));

            // the music of a fight: from its first blow on the door he is behind, and until it goes back to looking for him
            let (mut homes, mut early, mut late, mut on_for, mut fought, mut after) = (0, 0, 0, 0.0, 0.0, 0);
            for t in 0..6u32 {
                let mut w = World::alone(seed);
                let nav = w.nav.clone().unwrap();
                let homely: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
                    let p = &nav.ruins.buildings[b];
                    let street = p.openings.iter().filter(|o| o.b.is_none());
                    p.rooms.len() >= 2 && street.clone().count() <= 3 && street.clone().all(|o| !o.breach && o.width < 40.0) && nav.fits[b].iter().any(|f| *f >= SQUEEZES)
                }).collect();
                let Some(&b) = homely.get(homely.len() * t as usize / 6) else { continue };
                let p = &nav.ruins.buildings[b];
                let bed = p.to_world(p.rooms[0].mid().0, p.rooms[0].mid().1);
                w.set_down(bed.0, bed.1);
                let id = w.one_hunter(0.0, 0.0);
                let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                w.set_doors(&doors, false, false);
                w.me().kit.doors = doors.iter().map(|d| doors::Door { b, k: d.1, hits: 0, strong: true, barricade: false }).collect();
                let out = w.before_door(w.get(id).unwrap(), b);
                w.put_killer(id, out);
                w.hunter(id).arms.grenades = 0;
                let now = w.time;
                let mut h = w.hunt.take().unwrap();
                h.reroll(t as u64);
                // (his trail to the door and smoke from the house: one noise isn't enough for it to break a door)
                for (what, ago) in [(Sign::Print, 5.0), (Sign::Smoke, 5.0), (Sign::Noise, 1.0)] {
                    w.learn(&mut h, 0, Clue { what, x: p.x, y: p.y, err: 40.0, at: now - ago, head: None });
                }
                w.hunt = Some(h);
                let (mut first_blow, mut first_music, mut quit) = (None, None, 0.0);
                while w.time - now < 150.0 {
                    let i = w.index[&w.spy.as_ref().unwrap().id];
                    w.creatures[i].health = 100.0;
                    w.spy.as_mut().unwrap().health = 100.0;
                    w.tick(Orders::default());
                    let Some(k) = w.hunt.as_ref().unwrap().killers.first() else { break };
                    let struck = k.arms.door_cd > 1.0;
                    first_blow = first_blow.or(struck.then_some(w.time));
                    let on = w.killer_on_him();
                    first_music = first_music.or(on.then_some(w.time));
                    fought += if k.plan == Plan::Fight { STEP } else { 0.0 };
                    on_for += if on { STEP } else { 0.0 };
                    // (looking for him again, and not at his door)
                    quit = if struck || matches!(k.plan, Plan::Fight | Plan::Break) { 0.0 } else { quit + STEP };
                    late += (on && quit > PRESSES + 1.0) as i32;
                }
                homes += first_blow.is_some() as i32;
                early += first_blow.map_or(false, |f| first_music.map_or(false, |m| m <= f + 0.1)) as i32;
                after += (w.time - now > 149.0) as i32;
            }
            check(homes >= 3 && early == homes && late == 0 && on_for > fought && after > 0, format!("the music of a fight begins with the first blow on his door ({early} of {homes}), lasts {on_for:.0} s for {fought:.0} s of attacks, and stops when it looks for him again"));

            // its rifle is no noise of his, wherever it fires, and no plant-eater blames him for it; what it kills glows
            let mut w = World::arena(seed);
            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let id = w.one_hunter(0.0, 100.0);
            w.set_down(s.0 - 3000.0, s.1);
            let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
            let prey = w.beast(PARA, (at.0 + 330.0, at.1));
            let trikes: Vec<u32> = (0..6).map(|k| w.beast(TRIC, (at.0 - 120.0 + k as f32 * 50.0, at.1 + 260.0))).collect();
            let me = w.spy.as_ref().unwrap().id;
            let (mut din, mut blamed, t0) = (0.0f32, 0, w.time);
            while w.get(prey).is_some() && w.get(id).is_some() && w.time - t0 < 60.0 {
                w.hunter(id).plan = Plan::Prey(prey);
                w.tick(Orders::default());
                din = din.max(w.spy.as_ref().unwrap().kit.heard());
                blamed = blamed.max(trikes.iter().filter(|q| w.get(**q).map_or(false, |c| c.irate_at == Some(me))).count());
            }
            w.ticks(0.2, Orders::default());
            let (shots, h) = (w.hunt.as_ref().unwrap().tally.pulses, w.hunt.as_ref().unwrap());
            let lit = w.carcasses.iter().filter(|k| h.lit.contains(&(k.x, k.y))).count();
            // (his own footfall as he is set down is all there is on it: a shot would be 2600)
            check(shots == 0 && din < 800.0 && blamed == 0 && lit == 1 && w.carcasses.len() == 1, format!("its shots 3000 off don't sound on his meter ({din:.0}), {blamed} of 6 Triceratops beside it blame him, and the Parasaurolophus it killed glows ({lit})"));

            // the shards he carries are silent
            let mut w = World::arena(seed);
            w.me().secured = vec![0, 1, 2, 3, 4];
            w.me().stance = Stance::Prone;
            let mut din = 0.0f32;
            for _ in 0..(30.0 / STEP) as usize {
                w.tick(Orders::default());
                din = din.max(w.spy.as_ref().unwrap().kit.heard());
            }
            check(din == 0.0, format!("lying still for 30 s with five shards he is silent ({din:.0})"));

            // looking for him it roars now and then
            let (mut n, mut mins) = (0, 0.0);
            for k in 0..3 {
                let mut w = World::new(seed + k);
                w.land_spy();
                w.spared = true;
                w.land_killers();
                for _ in 0..(600.0 / STEP) as usize {
                    w.tick(Orders::default());
                    if w.spy.as_ref().unwrap().end.is_some() {
                        break;
                    }
                    mins += w.killer_ids.len() as f32 * STEP / 60.0;
                }
                n += w.hunt.as_ref().unwrap().tally.roars;
            }
            check((0.3..1.1).contains(&(n as f32 / mins)), format!("looking for him, one roars every {:.1} minutes ({n} in {mins:.0} min); it carries {:.0}, a ninth of the island", mins / n.max(1) as f32, yell_reach()));
        }
        if on(30) {
            // up a tree: seen as if he lay flat, shot at, and never bitten
            use rayon::prelude::*;
            let mut w = World::arena(seed);
            let id = w.one_hunter(0.0, 300.0);
            w.me().stance = Stance::Prone;
            let k = w.hunter(id).clone();
            let flat = w.killer_reach(&k);
            w.me().stance = Stance::Standing;
            let k = w.hunter(id).clone();
            let stands = w.killer_reach(&k);
            w.me().kit.up = Some(kit::Climb { tree: 0, t: 1.0, down: false });
            let k = w.hunter(id).clone();
            let up = w.killer_reach(&k);
            check((up - flat).abs() < 1.0 && up < stands * 0.5, format!("made out from {stands:.0} standing, {flat:.0} lying flat, {up:.0} up a tree"));
            let base = World::alone(seed);
            // (it has seen him on the ground and he gets up a tree; or it comes by with him up there, within and beyond where it makes him out)
            for (what, far, climbs) in [("he climbs with it after him", 200.0, true), ("it is near", 110.0, false), ("it is further off", 260.0, false)] {
                let runs: Vec<_> = (0..16u64).into_par_iter().map(|k| {
                    let mut w = base.clone();
                    let trees: Vec<usize> = (0..w.trees.len()).filter(|&i| w.trees[i].r >= kit::CLIMBABLE && !w.indoors(w.trees[i].x, w.trees[i].y) && w.terrain.biome_at(w.trees[i].x, w.trees[i].y) == Biome::Plains).collect();
                    let i = trees[(k as usize * 7919) % trees.len()];
                    let at = (w.trees[i].x, w.trees[i].y);
                    w.set_down(at.0, at.1);
                    w.at_the_hour(11.0);
                    let id = w.one_hunter(k as f32 * 0.8, far);
                    // (half of them close to death, when it would make its last charge)
                    if k % 2 == 0 {
                        let j = w.index[&id];
                        w.creatures[j].health = 60.0;
                    }
                    if climbs {
                        w.ticks(1.0, Orders::default());
                    }
                    w.me().kit.up = Some(kit::Climb { tree: i, t: 1.0, down: false });
                    let had = w.hunt.as_ref().unwrap().tally.bites;
                    let (mut t, mut saw) = (0.0, false);
                    while t < 40.0 && w.me().end.is_none() {
                        w.tick(Orders::default());
                        t += STEP;
                        saw |= w.hunter(id).sees;
                    }
                    let h = w.hunt.as_ref().unwrap();
                    (h.tally.pulses + h.tally.greens, h.tally.pulse_hits + h.tally.green_hits, h.tally.bites - had, saw)
                }).collect();
                let (shots, hits, bites) = runs.iter().fold((0, 0, 0), |a, r| (a.0 + r.0, a.1 + r.1, a.2 + r.2));
                let (hit, saw) = (runs.iter().filter(|r| r.1 > 0).count(), runs.iter().filter(|r| r.3).count());
                check(bites == 0 && (far > 250.0 || hits > 0), format!("up a tree, {what}: it sees him in {saw} of {} runs, {shots} shots, {hits} hits in {hit} runs, {bites} bites", runs.len()));
            }
        }
        if on(14) {
            // doors made fast before he came
            let mut w = World::new(seed);
            w.land_spy();
            let nav = w.nav.clone().unwrap();
            let street: usize = nav.ruins.buildings.iter().map(|p| p.openings.iter().filter(|o| o.b.is_none() && !o.breach).count()).sum();
            let doors = w.me().kit.doors.clone();
            let share = doors.len() as f32 / street as f32;
            let shut = doors.iter().all(|d| { let o = &nav.ruins.buildings[d.b].openings[d.k]; d.strong && !o.open && !o.breach && o.b.is_none() });
            check((0.06..=0.11).contains(&share) && shut, format!("{} of {street} street doors were made fast before he came ({:.0}%)", doors.len(), share * 100.0));

            // he can bash one of those in from outside, in two seconds, and it is heard; from inside he undoes it, as he does his own
            let (mut bashed, mut took, mut heard, mut own, mut tried) = (0, 0.0f32, 0, 0, 0);
            for d in doors.iter().step_by((doors.len() / 6).max(1)).take(6) {
                for his in [false, true] {
                    let mut w = w.clone();
                    let id = w.me().id;
                    w.creatures.retain(|c| c.id == id);
                    w.rebuild_index();
                    w.land_killers();
                    let at = w.before_that(d.b, d.k);
                    if !w.terrain.is_land(at.0, at.1) || w.terrain.depth_at(at.0, at.1) > 0.2 {
                        continue;
                    }
                    w.set_down(at.0, at.1);
                    if his {
                        w.me().kit.before.clear();
                    }
                    let o = &nav.ruins.buildings[d.b].openings[d.k];
                    let gate = nav.ruins.buildings[d.b].to_world(o.x, o.y);
                    w.me().aim = (gate.1 - at.1).atan2(gate.0 - at.0);
                    let k = w.killer_ids[0];
                    w.put_killer(k, (at.0 + (at.0 - gate.0) * 8.0, at.1 + (at.1 - gate.1) * 8.0));
                    let says = w.spy_prompt().unwrap_or_default();
                    if !says.contains(if his { "[F]" } else { "Bash" }) {
                        println!("     at a door: {says:?}");
                        continue;
                    }
                    let t0 = w.time;
                    w.tick(Orders { interact: true, ..Default::default() });
                    while w.time - t0 < 4.0 && !w.nav.as_ref().unwrap().ruins.buildings[d.b].openings[d.k].breach {
                        w.tick(Orders::default());
                    }
                    let down = w.nav.as_ref().unwrap().ruins.buildings[d.b].openings[d.k].breach;
                    if his {
                        own += down as i32;
                    } else {
                        tried += 1;
                        bashed += down as i32;
                        took = took.max(w.time - t0);
                        heard += w.hunt.as_ref().unwrap().files.iter().any(|f| f.lines.iter().any(|l| l.1.contains("noise"))) as i32;
                    }
                }
            }
            check(tried >= 3 && bashed == tried && own == 0 && (1.9..2.3).contains(&took) && heard * 2 >= tried, format!("he bashed in {bashed} of {tried} such doors in {took:.1} s at most, heard by a hunter killer near by {heard} times, and none of his own ({own})"));

            // what it takes for one of them to break such a door down, with nobody in there
            let homely: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
                let p = &nav.ruins.buildings[b];
                let street = p.openings.iter().filter(|o| o.b.is_none());
                p.rooms.len() >= 2 && street.clone().count() <= 3 && street.clone().all(|o| !o.breach && o.width < 40.0) && nav.fits[b].iter().any(|f| *f >= SQUEEZES)
            }).collect();
            let sets: [(&str, Vec<(Sign, f32, f32)>); 6] = [
                ("no clue but a noise", vec![(Sign::Noise, 0.0, 1.0)]),
                ("his trail to its door", vec![(Sign::Print, 0.0, 5.0), (Sign::Print, 250.0, 30.0), (Sign::Print, 500.0, 60.0)]),
                ("a shot and two bodies", vec![(Sign::Shot, 300.0, 60.0), (Sign::Body, 300.0, 60.0), (Sign::Body, 400.0, 60.0)]),
                ("a shot and five bodies", vec![(Sign::Shot, 300.0, 60.0), (Sign::Body, 350.0, 60.0), (Sign::Body, 300.0, 60.0), (Sign::Body, 400.0, 60.0), (Sign::Body, 450.0, 60.0), (Sign::Body, 500.0, 60.0)]),
                ("his trail to its door, a shot and a body", vec![(Sign::Print, 0.0, 5.0), (Sign::Shot, 300.0, 60.0), (Sign::Body, 300.0, 60.0), (Sign::Shard, 500.0, 60.0)]),
                ("his trail to its door and smoke from it", vec![(Sign::Print, 0.0, 5.0), (Sign::Smoke, 0.0, 5.0)]),
            ];
            let (mut broke, mut slept, mut woken) = (Vec::new(), 0, 0);
            for (what, clues) in &sets {
                let (mut tried, mut down) = (0, 0);
                for t in 0..4usize {
                    let Some(&b) = homely.get(homely.len() * t / 4) else { continue };
                    let mut w = World::alone(seed);
                    let p = &nav.ruins.buildings[b];
                    let id = w.one_hunter(0.0, 0.0);
                    let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                    w.set_doors(&doors, false, false);
                    w.me().kit.doors = doors.iter().map(|d| doors::Door { b, k: d.1, hits: 0, strong: true, barricade: false }).collect();
                    let out = w.before_door(w.get(id).unwrap(), b);
                    w.put_killer(id, out);
                    let (now, mut h) = (w.time, w.hunt.take().unwrap());
                    h.fast = doors.clone();
                    for &(what, off, ago) in clues {
                        w.learn(&mut h, 0, Clue { what, x: p.x + off, y: p.y, err: 40.0, at: now - ago, head: None });
                    }
                    let k = &mut h.killers[0];
                    (k.plan, k.goal, k.since) = (Plan::House(b), out, 0.0);
                    w.hunt = Some(h);
                    // (he sleeps meanwhile, in a house far away)
                    let far = homely.iter().map(|&q| &nav.ruins.buildings[q]).find(|q| dist(q.x, q.y, p.x, p.y) > 2500.0);
                    if let Some(q) = far {
                        let bed = q.to_world(q.rooms[0].mid().0, q.rooms[0].mid().1);
                        w.set_down(bed.0, bed.1);
                        (w.me().kit.owed, w.me().kit.asleep) = (6.8, true);
                    }
                    while w.time - now < 60.0 {
                        w.tick(Orders::default());
                    }
                    tried += 1;
                    let broken = w.hunt.as_ref().unwrap().files.iter().map(|f| f.doors).sum::<u32>() > 0;
                    down += broken as i32;
                    if broken && far.is_some() {
                        slept += 1;
                        woken += (!w.me().kit.asleep || w.me().notes.iter().any(|n| n.0.contains("door is down"))) as i32;
                    }
                }
                broke.push((*what, down, tried));
            }
            println!("     {broke:?}");
            let on = [0.0, 0.4, 0.92, 1.2, 1.5, 2.4].map(killer::file::breaks_in_on);
            check(on[1] < 0.1 && (0.25..0.45).contains(&on[2]) && on.windows(2).all(|q| q[0] <= q[1]) && on[4] > 0.85 && on[5] < 1.0, format!("how likely it is to break in where the clues come to 0, 0.4, 0.92, 1.2, 1.5 and 2.4: {on:.2?}"));
            check(broke[0].1 <= 1 && broke[3..].iter().map(|q| q.1).sum::<i32>() >= 9, "a door shut fast it leaves alone on next to nothing, and very likely breaks down when much points there, though he is far away".into());

            // on a hunch: one that has lost its temper goes now and then for a door that is shut fast, and the recording says so
            {
                let mut w = World::alone(seed);
                let far = homely.iter().map(|&q| &nav.ruins.buildings[q]).max_by(|p, q| (p.x + p.y).total_cmp(&(q.x + q.y))).unwrap();
                let id = w.one_hunter(0.0, 0.0);
                let bed = far.to_world(far.rooms[0].mid().0, far.rooms[0].mid().1);
                w.set_down(bed.0, bed.1);
                let (b, i) = { let fast: Vec<(usize, usize)> = w.me().kit.doors.iter().map(|d| (d.b, d.k)).collect(); fast.into_iter().find(|&(b, i)| { let p = &nav.ruins.buildings[b]; let o = w.before_that(b, i); p.openings[i].width > 26.0 && dist(p.x, p.y, bed.0, bed.1) > 2000.0 && nav.room_at(o.0, o.1).is_none() && w.footing(o.0, o.1) }).unwrap() };
                let mut said = Vec::new();
                for breaks in [false, true] {
                    let mut w = w.clone();
                    let out = w.before_that(b, i);
                    w.put_killer(id, out);
                    let (now, from) = (w.time, w.hunt.as_ref().unwrap().diary.count());
                    let mut h = w.hunt.take().unwrap();
                    h.killers[0].takes_up(b, i, breaks, now);
                    w.hunt = Some(h);
                    while w.time - now < 40.0 {
                        w.tick(Orders::default());
                    }
                    said.push(w.hunt.as_ref().unwrap().diary.since(from).iter().filter(|e| e.what == "door").map(|e| e.say.clone()).collect::<Vec<_>>());
                }
                println!("     {said:?}");
                check(said[0].iter().any(|s| s.contains("left alone") || s.contains("means to")) && said[1].iter().any(|s| s.contains("means to break in: on a hunch")) && said[1].iter().any(|s| s.contains("breaks it down")), "on a hunch it tries a door that is shut fast, and breaks it down or leaves it, and the recording says which".into());
            }
            check(slept >= 3 && woken == 0, format!("a door broken in a house far away woke him {woken} times of {slept}"));

            // smoke from a window: who comes to look
            let rooms = w.window_rooms();
            let mut came = [0; 5];
            let n = 8.min(rooms.len());
            for t in 0..n {
                for (kind, int) in [(0, 0.0), (1, 9.0), (2, 6.0), (3, 9.0)] {
                    let mut w = World::alone(seed);
                    let (b, r, k, _) = rooms[rooms.len() * t / n];
                    let p = nav.ruins.buildings[b].clone();
                    let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                    w.at_the_hour(12.0);
                    w.set_doors(&doors, false, false);
                    w.by_window((b, r, k), false, true);
                    w.me().kit.air.open.push((b, k));
                    w.spared = true;
                    let far = (p.w + p.h) * 0.5 + 280.0;
                    let q = {
                        let mut best = (0.0f32, (p.x, p.y));
                        for a in 0..24 {
                            let at = (p.x + (a as f32 * 0.2618).cos() * far, p.y + (a as f32 * 0.2618).sin() * far);
                            if w.terrain.is_land(at.0, at.1) && w.terrain.depth_at(at.0, at.1) <= 0.0 && !w.indoors(at.0, at.1) && w.line_of_sight(at.0, at.1, p.x, p.y) {
                                best = (1.0, at);
                                break;
                            }
                        }
                        if best.0 == 0.0 { continue } else { best.1 }
                    };
                    let id = if kind == 0 { let id = w.one_hunter(0.0, 0.0); w.put_killer(id, q); id } else {
                        let id = w.beast(UTAH, q);
                        let i = w.index[&id];
                        w.creatures[i].stats[INT] = int;
                        w.creatures[i].hunger = if kind == 3 { 95.0 } else { 30.0 };
                        id
                    };
                    let now = w.time;
                    let mut drawn = false;
                    while w.time - now < 45.0 {
                        w.me().health = 100.0;
                        w.tick(Orders::default());
                        if let Some(c) = w.get(id) {
                            drawn |= c.heed == Heed::Meal && dist(c.heed_at.0, c.heed_at.1, p.x, p.y) < 300.0;
                        }
                    }
                    came[4] += (kind == 0) as i32;
                    came[kind] += if kind == 0 { w.hunt.as_ref().unwrap().files.iter().any(|f| f.lines.iter().any(|l| l.1.contains("smoke"))) as i32 } else { drawn as i32 };
                }
            }
            println!("     smoke: of {} the hunter killer saw it {}, a hungry Utahraptor of Intelligence 9 came {}, one of 6 {}, a full one of 9 {}", came[4], came[0], came[1], came[2], came[3]);
            check(came[0] * 4 >= came[4] * 3 && came[1] * 2 >= came[4] && came[2] * 2 <= came[1] && came[3] == 0, "smoke from a window brings hunter killers and clever hungry hunters".into());

            // blows on a reinforced door, by Aggression, whoever strikes
            let mut blows = Vec::new();
            for sp in [CARN, ANKY] {
                for agg in [3.0, 6.0, 8.0, 10.0] {
                    let mut w = World::alone(seed);
                    let id = w.beast(sp, w.spy.as_ref().map(|s| (s.x + 60.0, s.y)).unwrap());
                    let i = w.index[&id];
                    w.creatures[i].stats[AGG] = agg;
                    blows.push(doors::blows_of(&w.creatures[i]));
                }
            }
            check(blows == [4, 6, 7, 8, 4, 6, 7, 8], format!("blows by Aggression 3, 6, 8 and 10: {blows:?}"));

            // none of his prints in the sea
            let mut wet = 0;
            let mut rng = Rng::new(5);
            for _ in 0..60_000 {
                let (x, y) = (rng.range(0.0, WORLD_W), rng.range(0.0, WORLD_H));
                wet += (!w.terrain.is_land(x, y) && w.takes_prints(x, y) > 0.0) as i32;
            }
            check(wet == 0, format!("no prints in the sea ({wet})"));

            // what is kept about each: something for the end screen, and a diary
            let mut w = World::arena(seed);
            w.at_the_hour(12.0);
            let id = w.one_hunter(0.0, 170.0);
            let at = w.get(id).map(|c| (c.x, c.y)).unwrap();
            w.put_killer(id, at);
            let (mut h, s, now) = (w.hunt.take().unwrap(), w.spy.as_ref().map(|s| (s.x, s.y)).unwrap(), w.time);
            w.learn(&mut h, 0, Clue { what: Sign::Shot, x: s.0, y: s.1, err: 20.0, at: now, head: None });
            w.hunt = Some(h);
            // (watched by the play tracker, which must write all of it down; ISLA_OUT=<file> keeps the recording, for tools/read_track.py)
            let (mut rec, mut spent) = (crate::track::Recorder::default(), 0.0);
            for t in 0..600 {
                w.tick(Orders::default());
                if t == 599 {
                    w.me().end = Some(End::Dead);
                }
                let clock = std::time::Instant::now();
                rec.watch(&w, &crate::track::Frame { dt: STEP, going: true, sounds: true, ..Default::default() });
                spent += clock.elapsed().as_secs_f32();
            }
            let text = rec.take();
            let lines = |e: &str| text.lines().filter(|l| l.contains(&format!("\"e\":\"{e}\""))).count();
            check(lines("hk") >= 3 && lines("hk_file") == 1 && lines("killers") >= 4, format!("the recording has {} lines of what it did, {} of where it was, and its file ({}); writing it took {:.3} ms a frame", lines("hk"), lines("killers"), lines("hk_file"), spent * 1000.0 / 600.0));
            if let Ok(p) = std::env::var("ISLA_OUT") {
                let _ = std::fs::write(p, &text);
            }
            let (sums, files, h) = (w.killer_sums(), w.killer_files(), w.hunt.as_ref().unwrap());
            check(h.diary.count() > 1 && files.len() == 1 && !files[0].3.is_empty() && sums.len() >= 2 && h.files[0].id == id && !h.files[0].found.is_empty(), format!("{} notes in the diary; {sums:?}; {:?}", h.diary.count(), files[0].2));
        }
        if on(15) {
            let nav = World::alone(seed).nav.clone().unwrap();
            let homely: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
                let p = &nav.ruins.buildings[b];
                let street = p.openings.iter().filter(|o| o.b.is_none());
                p.rooms.len() >= 2 && street.clone().count() <= 3 && street.clone().all(|o| !o.breach && o.width < 40.0) && nav.fits[b].iter().any(|f| *f >= SQUEEZES)
            }).collect();
            // how long they lie in wait
            let mut waits: Vec<(f32, f32, f32, u32)> = Vec::new();
            for (int, hunger) in [(5.0, 60.0), (8.0, 35.0), (8.0, 60.0), (10.0, 35.0), (10.0, 60.0)] {
                let (mut most, mut n) = (0.0f32, 0);
                for t in 0..14usize {
                    let Some(&b) = homely.get(homely.len() * (t % 4) / 4) else { continue };
                    let mut w = World::alone(seed);
                    w.at_the_hour(11.0);
                    w.rng = Rng::new(900 + t as u64);
                    let p = &nav.ruins.buildings[b];
                    let doors: Vec<(usize, usize)> = (0..p.openings.len()).filter(|&k| p.openings[k].b.is_none()).map(|k| (b, k)).collect();
                    w.set_doors(&doors, false, false);
                    let bed = p.to_world(p.rooms[0].mid().0, p.rooms[0].mid().1);
                    w.set_down(bed.0, bed.1);
                    let me = w.me().id;
                    let id = w.beast(CARN, (0.0, 0.0));
                    let out = w.before_door(w.get(id).unwrap(), b);
                    let i = w.index[&id];
                    let c = &mut w.creatures[i];
                    ((c.x, c.y), c.hunger, c.target_id, c.state) = (out, hunger, Some(me), State::Hunting);
                    c.stats[INT] = int;
                    w.rebuild_index();
                    let (mut lay, now) = (0.0, w.time);
                    while w.time - now < 480.0 {
                        w.me().health = 100.0;
                        let i = w.index[&me];
                        w.creatures[i].health = 100.0;
                        w.tick(Orders::default());
                        let Some(c) = w.get(id) else { break };
                        if std::env::var("ISLA_SHOW").is_ok() && ((w.time - now) / STEP) as i32 % 150 == 0 { println!("{int} {hunger} t{t} {:.0}: left {:.0} hunger {:.0} hid {} {:?} target {:?} thirst {:.0} search {:.0} tired {:.0} need {:.0} heed {:?}", w.time - now, c.siege.left, c.hunger, c.siege.hidden, c.state, c.target_id, c.thirst, c.search_t, c.fatigue, c.sleep_need, c.heed); }
                        if c.siege.left > 0.0 && c.siege.hidden { lay += STEP } else if lay > 0.0 || w.time - now > 20.0 { break }
                    }
                    if lay > 0.0 {
                        n += 1;
                        most = most.max(lay);
                    }
                }
                waits.push((int, hunger, most, n));
            }
            println!("     waits (Intelligence, hunger, seconds, times of 14): {waits:?}");
            check(waits[0].2 < 50.0 && waits[2].2 > 220.0 && waits[4].2 > 280.0 && waits[1].2 < waits[2].2 * 0.6 && waits[3].2 < waits[4].2 * 0.6, "very clever ones that aren't hungry lie in wait for minutes".into());
        }
        if on(10) {
            // bigger than a Utahraptor, and yet into every building
            let mut w = World::alone(seed);
            w.land_killers();
            let id = w.killer_ids[0];
            let c = *w.get(id).unwrap();
            check(c.radius() > SPECIES[UTAH].base_radius, format!("its body is {:.1} across the hips, the biggest Utahraptor's {:.1}", c.radius() * 2.0, SPECIES[UTAH].base_radius * 2.0));
            let nav = w.nav.clone().unwrap();
            let houses = &nav.ruins.buildings;
            let share = |sh: f32| {
                let open = |f: f32| f >= sh;
                (nav.fits.iter().filter(|f| f.iter().any(|&f| open(f))).count(), nav.fits.iter().flatten().filter(|&&f| open(f)).count())
            };
            // (what a man can get to with every door that stands open or is broken: the rest are shut to all until someone opens them)
            let (man, it, utah) = (share(5.0), share(indoors::shoulder(&c)), share(SPECIES[UTAH].base_radius * indoors::SHOULDER));
            // (on one island in eight a house next door leaves a gap of 10 before a door, and that is too tight)
            check(it.0 + 1 >= man.0, format!("it gets into {} of the {} buildings that stand open and {} of {} rooms (a big Utahraptor: {} and {})", it.0, man.0, it.1, man.1, utah.0, utah.1));
            for (b, f) in nav.fits.iter().enumerate() {
                let best = f.iter().fold(0.0f32, |m, &f| m.max(f));
                if best >= 5.0 && best < indoors::shoulder(&c) {
                    println!("     too narrow for it: {:?} {b}, {:.1} at its widest way in", houses[b].kind, best);
                }
            }
            // and it really walks in, the narrow doors first
            let mut ways: Vec<(usize, usize)> = (0..houses.len()).filter_map(|b| (0..houses[b].rooms.len()).filter(|&r| nav.fits[b][r] >= indoors::shoulder(&c)).min_by(|&p, &q| nav.fits[b][p].total_cmp(&nav.fits[b][q])).map(|r| (b, r))).collect();
            ways.sort_by(|p, q| nav.fits[p.0][p.1].total_cmp(&nav.fits[q.0][q.1]));
            let (mut tried, mut got, mut out) = (0, 0, Vec::new());
            for &(b, r) in ways.iter().take(60) {
                let h = &houses[b];
                let a = b as f32;
                let Some(at) = (0..24).map(|i| { let a = a + i as f32 * 0.26; h.to_world(a.cos() * (h.w * 0.5 + 90.0), a.sin() * (h.h * 0.5 + 90.0)) }).find(|p| nav.room_at(p.0, p.1).is_none() && nav.way_in(p.0, p.1) >= 10.0 && w.terrain.is_land(p.0, p.1) && w.terrain.depth_at(p.0, p.1) <= 0.0) else { continue };
                w.put_killer(id, at);
                let m = h.to_world(h.rooms[r].mid().0, h.rooms[r].mid().1);
                let mut q = w.hunt.take().unwrap();
                let mut k = q.killers[0].clone();
                (k.goal, k.pace, k.pause, k.aside, k.stuck) = (m, 68.0, 0.0, None, 0.0);
                let mut c = *w.get(id).unwrap();
                tried += 1;
                let mut inside = false;
                for _ in 0..(40.0 / STEP) as usize {
                    w.killer_walks(&mut q, &mut k, &mut c, STEP);
                    w.time += STEP;
                    inside = nav.room_at(c.x, c.y) == Some((b, r));
                    if inside {
                        break;
                    }
                }
                w.hunt = Some(q);
                if inside { got += 1 } else { out.push(format!("{:?} {b}/{r} fits {:.1}, left at {:.0} from it", h.kind, nav.fits[b][r], dist(c.x, c.y, m.0, m.1))) }
            }
            check(tried > 20 && got == tried, format!("it walks into the narrowest room of {got} of {tried} buildings {}", out.join("; ")));
        }
        if on(11) {
            // fair play
            let base = World::alone(seed);
            let at = base.clearing(500.0);
            let place = |a: f32, d: f32, face: f32| {
                let mut w = base.clone();
                w.at_the_hour(12.0);
                w.weather = Weather::Mild;
                w.set_down(at.0, at.1);
                let id = w.one_hunter(a, d);
                let i = w.index[&id];
                w.creatures[i].heading += face;
                let to = w.creatures[i].heading;
                let k = w.hunter(id);
                (k.wits.gaze, k.pause, k.hunger, k.cam_t) = (to, 3.0, 100.0, f32::MAX);
                k.arms.grenades = 0;
                (w, id)
            };
            // it sees only the way it looks
            let mut met = [0, 0];
            for (n, face) in [0.0f32, std::f32::consts::PI].iter().enumerate() {
                for k in 0..12 {
                    let (mut w, id) = place(k as f32 * 0.52, 150.0, *face);
                    for _ in 0..(1.6 / STEP) as usize {
                        w.tick(Orders::default());
                    }
                    met[n] += (w.hunter(id).notice > sense::SHOWS) as i32;
                }
            }
            check(met[0] >= 11 && met[1] <= 2, format!("150 away in the open for 1.6 s: noticed by {} of 12 that face him, and by {} of 12 with their backs to him", met[0], met[1]));
            // a warning before it is sure, and nothing done to him at once
            let (mut warned, mut struck, mut odd, mut n) = (f32::MAX, f32::MAX, 0, 0);
            for k in 0..16 {
                let (mut w, id) = place(k as f32 * 0.4, if k % 2 == 0 { 110.0 } else { 260.0 }, 0.0);
                let (mut first, mut sure) = (None, None);
                for _ in 0..(14.0 / STEP) as usize {
                    w.tick(Orders::default());
                    let now = w.time;
                    let k = w.hunter(id);
                    if k.sign(now) > sense::SHOWS && first.is_none() {
                        first = Some(now);
                    }
                    if k.sees && sure.is_none() {
                        sure = Some(now);
                        odd += (k.wits.odd.is_some() || first.map_or(false, |f| now - f > 0.3)) as i32;
                    }
                    let t = &w.hunt.as_ref().unwrap().tally;
                    if t.bites > 0 || t.pulses > 0 {
                        struck = struck.min(now - sure.unwrap_or(now));
                        break;
                    }
                }
                if let (Some(a), Some(b)) = (first, sure) {
                    warned = warned.min(b - a);
                    n += 1;
                }
            }
            check(n >= 12 && warned > 0.4 && odd == n && struck >= 1.45, format!("found {n} of 16 times: the sign over it is up at least {warned:.1} s before it is sure, and its first blow comes no sooner than {struck:.1} s after that"));
            // a noise to one side turns its head, and he can go by behind it
            let mut turned = 0;
            for k in 0..12 {
                let (mut w, id) = place(k as f32 * 0.52, 300.0, 1.5);
                let c = *w.get(id).unwrap();
                let a = c.heading + 1.4;
                let p = (c.x + a.cos() * 170.0, c.y + a.sin() * 170.0);
                w.hunt_hears(p.0, p.1, 420.0, Sign::Noise);
                w.ticks(1.2, Orders::default());
                let c = *w.get(id).unwrap();
                turned += (((p.1 - c.y).atan2(p.0 - c.x) - w.hunter(id).wits.gaze).cos() > 0.82) as i32;
            }
            check(turned >= 10, format!("a noise turns its head: {turned} of 12"));
            // but not for ever: it learns
            // (too far off to see him from there)
            let (mut w, id) = place(0.0, EYES * 1.6, std::f32::consts::PI);
            let now = w.time;
            let c = *w.get(id).unwrap();
            for k in 0..3 {
                w.hunt_hears(c.x + 10.0 * k as f32, c.y, 420.0, Sign::Noise);
                w.ticks(9.0, Orders::default());
                let i = w.index[&id];
                (w.creatures[i].x, w.creatures[i].y) = (c.x, c.y);
                w.rebuild_index();
            }
            let d = w.hunter(id).wits.doubt(Sign::Noise, now + 27.0);
            check(d > 0.4, format!("three noises with nothing there: it believes the next {:.0}% less", d * 100.0));
            // want of sleep
            let (mut w, id) = place(0.0, 300.0, 0.0);
            let fresh = (w.killer_reach(&w.hunt.as_ref().unwrap().killers[0]), w.hunter(id).legs(), w.hunter(id).strays());
            w.hunter(id).owed = 9.0 * sense::HOUR;
            let worn = (w.killer_reach(&w.hunt.as_ref().unwrap().killers[0]), w.hunter(id).legs(), w.hunter(id).strays());
            check(worn.0 < fresh.0 * 0.75 && worn.1 < 0.85 && worn.2 > 3.0, format!("kept awake too long: sees {:.0}% as far, walks at {:.0}%, its aim strays {:.1} times as much", 100.0 * worn.0 / fresh.0, 100.0 * worn.1, worn.2));
            // feints break off before the line sets, and every pulse has its full charge
            let (mut feints, mut late, mut short, mut pulses) = (0, 0, 0, 0);
            for k in 0..10 {
                let (mut w, id) = place(k as f32 * 0.63, 230.0, 0.0);
                w.hunter(id).wits.habits.rolls = 1.0;
                w.hunt.as_mut().unwrap().reroll(k);
                let mut last = 0.0;
                for _ in 0..(25.0 / STEP) as usize {
                    w.hunter(id).arms.bite_t = 5.0;
                    w.hunter(id).wits.habits.rolls = 1.0;
                    w.tick(Orders::default());
                    let was = w.hunt.as_ref().unwrap().tally.pulses;
                    let b = w.hunter(id).arms.beam;
                    if b.is_none() && last > 0.0 {
                        if was > pulses {
                            short += (last < CHARGING - 0.1) as i32;
                        } else if last < LOCKED {
                            feints += 1;
                        } else {
                            late += 1;
                        }
                    }
                    pulses = was;
                    last = b.map_or(0.0, |b| b.t);
                }
                pulses = 0;
            }
            check(feints > 0 && late == 0 && short == 0, format!("{feints} feints, {late} of them after the line had set; pulses fired early {short}"));
        }
        if on(20) {
            // his burst, its vanishing and its last charge (killer_stalk.rs), in the testing room, for there are houses
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let (mut answered, mut vanished, mut hidden, mut last, mut quiet) = (0, 0, 0, 0, 0);
            for t in 0..10u64 {
                // (the bang wears off: at him, or away)
                let mut w = World::arena(seed);
                let id = w.one_hunter(t as f32 * 0.6, 150.0);
                let at = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let now = w.time;
                w.hunt.as_mut().unwrap().reroll(50 + t);
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.plan, k.arms.reels) = (Plan::Fight, true);
                w.tick(Orders::default());
                let k = w.hunter(id);
                answered += (k.arms.rush > 0.0 || k.arms.stalk.is_some()) as i32;
                // (hurt badly at 200: out of his sight within some seconds, and silent there but for one roar)
                let mut w = base.clone();
                w.hunt.as_mut().unwrap().reroll(80 + t);
                w.me().aim = t as f32 * 1.7;
                w.room_hunter();
                let id = w.killer_ids[0];
                let mut o = Orders::default();
                for _ in 0..(4.0 / STEP) as usize {
                    w.me().health = HEALTH;
                    w.tick(o);
                }
                let (x, y) = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let now = w.time;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x, y, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.plan, k.arms.smart, k.arms.rush, k.arms.bold) = (Plan::Fight, 120.0, 0.0, 0.0);
                for _ in 0..15 {
                    if w.hunter(id).arms.stalk.is_none() {
                        w.hunter(id).arms.beam = None;
                        w.tick(o);
                    }
                }
                vanished += w.hunter(id).arms.stalk.is_some() as i32;
                let before = w.hunt.as_ref().unwrap().tally.roars;
                let (mut out, mut t2) = (false, 0.0);
                while t2 < 7.0 && w.hunter(id).arms.stalk.is_some() {
                    w.me().health = HEALTH;
                    w.tick(o);
                    t2 += STEP;
                    let c = *w.get(id).unwrap();
                    out |= w.view_share(x, y, c.x, c.y) <= 0.0 || !w.line_of_sight(x, y, c.x, c.y);
                }
                hidden += out as i32;
                quiet += (w.hunt.as_ref().unwrap().tally.roars - before <= 1) as i32;
                // (close to death by his shot: at him once more, and once only)
                let mut w = World::arena(seed);
                let id = w.one_hunter(t as f32 * 0.6, 150.0);
                let now = w.time;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.plan, k.arms.his) = (Plan::Fight, true);
                let i = w.index[&id];
                w.creatures[i].health = VIGOUR * 0.25;
                o.look = None;
                let mut n = 0;
                for _ in 0..(16.0 / STEP) as usize {
                    w.me().health = HEALTH;
                    w.tick(o);
                    n = w.hunt.as_ref().unwrap().tally.frenzies;
                }
                last += (n == 1) as i32;
            }
            check(answered == 10, format!("the bang of his burst worn off, it goes for him or vanishes {answered} times of 10"));
            check(vanished >= 9 && hidden >= 8 && quiet >= 8, format!("hurt badly it vanishes {vanished} times of 10 (not when it is indoors), is out of his sight within 7 s {hidden}, and roars once at most {quiet}"));
            check(last >= 9, format!("close to death it makes one last charge, and no more, {last} times of 10"));
        }
        if on(21) {
            // its patterns (killer_plays.rs), against one who only stands and looks at it: they vary, a losing one is dropped, and it knows his opening
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let mut kinds = [0; plays::ALL.len()];
            let (mut fights, mut kept, mut left, mut other, mut knows, mut rounds) = (0, 0, 0, 0, 0, 0);
            for t in 0..16u64 {
                for bursts in [0, 2] {
                    let mut w = base.clone();
                    w.hunt.as_mut().unwrap().reroll(300 + t);
                    w.hunt.as_mut().unwrap().book.bursts = bursts;
                    w.me().aim = t as f32 * 1.7;
                    w.room_hunter();
                    let id = w.killer_ids[0];
                    let o = Orders { tool: Some(if bursts > 0 { Tool::Revolver } else { Tool::Scanner }), ..Default::default() };
                    let tried = |w: &World| w.hunt.as_ref().unwrap().book.tried;
                    let mut n = 0;
                    while tried(&w).iter().sum::<u32>() == 0 && n < (12.0 / STEP) as usize {
                        w.me().health = HEALTH;
                        w.tick(o);
                        n += 1;
                    }
                    if tried(&w).iter().sum::<u32>() == 0 {
                        continue;
                    }
                    let first = w.hunter(id).arms.play;
                    if bursts > 0 {
                        rounds += 1;
                        knows += matches!(first, plays::Play::Corners | plays::Play::Rush) as i32;
                        continue;
                    }
                    fights += 1;
                    kinds[first as usize] += 1;
                    // (it has lost a good deal of health by it, and he none)
                    let (mut harm, mut n) = (0.0, 0);
                    let i = w.index[&id];
                    w.creatures[i].health = VIGOUR * 0.7;
                    while n < (14.0 / STEP) as usize && w.hunt.as_ref().unwrap().book.dropped == 0 {
                        w.me().health = HEALTH;
                        w.tick(o);
                        harm = w.hunt.as_ref().unwrap().tally.harm;
                        n += 1;
                        if n as f32 * STEP < 3.0 {
                            kept += (w.hunter(id).arms.play != first) as i32;
                        }
                    }
                    if w.hunt.as_ref().unwrap().book.dropped > 0 {
                        left += 1;
                        other += (w.hunter(id).arms.play != first) as i32;
                    } else if harm >= 20.0 {
                        // (it had its own back: no reason to change)
                        left += 1;
                        other += 1;
                    }
                }
            }
            let many = kinds.iter().filter(|n| **n > 0).count();
            check(fights >= 10 && many >= 3, format!("in {fights} fights it begins with {many} patterns: {}", plays::ALL.iter().map(|p| format!("{} {}", p.words(), kinds[*p as usize])).collect::<Vec<_>>().join(", ")));
            check(kept == 0 && left * 10 >= fights * 7 && other == left, format!("losing, it drops its pattern (or gets its own back) within 14 s in {left} of {fights}, for another in {other}, and never in its first 3 s ({kept})"));
            check(rounds >= 10 && knows == rounds, format!("having met two bursts it begins round a corner, or at him if he is near, in {knows} of {rounds} while he holds the revolver"));
        }
        if on(23) {
            // at its corners it steps out and fires, at one with a revolver whose bursts it knows
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let (mut fights, mut fired, mut first, mut shots) = (0, 0, 0.0, 0);
            for t in 0..24u64 {
                let mut w = base.clone();
                w.hunt.as_mut().unwrap().reroll(700 + t);
                w.hunt.as_mut().unwrap().book.bursts = 2;
                w.me().aim = t as f32 * 1.7;
                w.room_hunter();
                let id = w.killer_ids[0];
                let (mut at, mut on, mut n) = (0.0, 0.0f32, 0);
                for _ in 0..(40.0 / STEP) as usize {
                    w.me().health = HEALTH;
                    let i = w.index[&w.spy.as_ref().unwrap().id];
                    w.creatures[i].health = 100.0;
                    let look = w.get(id).map(|c| (c.x, c.y)).filter(|_| w.hunter(id).sees);
                    w.tick(Orders { tool: Some(Tool::Revolver), look, ..Default::default() });
                    let k = w.hunter(id);
                    if k.arms.play != plays::Play::Corners || k.plan != Plan::Fight {
                        continue;
                    }
                    on += STEP;
                    let y = &w.hunt.as_ref().unwrap().tally;
                    let m = y.pulses + y.greens / 3;
                    if m > n && at == 0.0 {
                        at = on;
                    }
                    shots += m.saturating_sub(n);
                    n = m;
                }
                if on > 12.0 {
                    fights += 1;
                    fired += (at > 0.0) as i32;
                    first += at;
                }
            }
            check(fights >= 8 && fired * 10 >= fights * 8, format!("fighting from corner to corner it fires in {fired} of {fights} fights, first after {:.0} s, {shots} times in all", first / fired.max(1) as f32));

            // a shot of his that lands sharpens it for two minutes, a miss or its own bite doesn't
            let mut w = World::arena(seed);
            let id = w.one_hunter(0.0, 300.0);
            w.spared = true;
            w.ticks(3.0, Orders::default());
            let before = w.hunter(id).arms.hit_t;
            w.killer_struck(id, 12.0);
            let mut keen = vec![];
            for secs in [1.0, 38.0, 41.0, 41.0] {
                for _ in 0..(secs / STEP) as usize {
                    w.me().health = HEALTH;
                    let i = w.index[&w.spy.as_ref().unwrap().id];
                    w.creatures[i].health = 100.0;
                    w.tick(Orders::default());
                }
                keen.push((w.hunter(id).arms.hit_t / 80.0).min(1.0));
            }
            check(before == 0.0 && keen[0] == 1.0 && keen[1] > 0.95 && (0.3..0.7).contains(&keen[2]) && keen[3] == 0.0, format!("a hit sharpens it at once and for two minutes: {before} before, {keen:.2?} after 1, 39, 80 and 121 s"));

            // he hits it once and makes off, round the houses: how much of the next 40 seconds is it on to him?
            let mut on_to = [[0.0f32; 2]; 2];
            let mut runs = 0;
            for t in 0..24u64 {
                let mut w0 = base.clone();
                w0.hunt.as_mut().unwrap().reroll(900 + t);
                w0.me().aim = t as f32 * 1.7;
                w0.room_hunter();
                let id = w0.killer_ids[0];
                let mut n = 0;
                while !w0.hunter(id).sees && n < (12.0 / STEP) as usize {
                    w0.tick(Orders::default());
                    n += 1;
                }
                let at = w0.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let c = *w0.get(id).unwrap();
                let away = (at.1 - c.y).atan2(at.0 - c.x);
                let Some(way) = (0..12).find_map(|i| {
                    let a = away + (i as f32 * 0.5).ceil() * 0.25 * if i % 2 == 0 { 1.0 } else { -1.0 };
                    let to = (at.0 + a.cos() * 450.0, at.1 + a.sin() * 450.0);
                    (!w0.indoors(to.0, to.1)).then(|| w0.footpath(at, to, 9.0, 700.0)).flatten()
                }) else { continue };
                if !w0.hunter(id).sees {
                    continue;
                }
                runs += 1;
                for (i, stance) in [Stance::Standing, Stance::Crouched].into_iter().enumerate() {
                    for hit in 0..2 {
                        let mut w = w0.clone();
                        w.killer_struck(id, 12.0);
                        let mut j = 0;
                        for _ in 0..(40.0 / STEP) as usize {
                            w.me().health = HEALTH;
                            let y = w.index[&w.spy.as_ref().unwrap().id];
                            w.creatures[y].health = 100.0;
                            if hit == 0 {
                                (w.hunter(id).arms.keen_t, w.hunter(id).arms.hit_t) = (0.0, 0.0);
                            }
                            w.me().stance = stance;
                            let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                            while j + 1 < way.len() && dist(s.0, s.1, way[j].0, way[j].1) < 12.0 {
                                j += 1;
                            }
                            w.tick(Orders { go: (way[j].0 - s.0, way[j].1 - s.1), ..Default::default() });
                            on_to[i][hit] += if w.hunter(id).sees || w.time - w.last_word(id) < 3.0 { STEP } else { 0.0 };
                        }
                    }
                }
            }
            let m = runs.max(1) as f32;
            check(runs >= 10 && on_to[0][1] > on_to[0][0] && on_to[1][1] < on_to[0][1], format!("he makes off for 40 s, {runs} times: on foot it is on to him for {:.1} s without its adrenaline, {:.1} s after a hit; crouched {:.1} and {:.1}", on_to[0][0] / m, on_to[0][1] / m, on_to[1][0] / m, on_to[1][1] / m));
        }
        if on(25) {
            // he rolls with smoke at the first and makes off without a shot: how often is he rid of it a minute later?
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let show = std::env::var("ISLA_SHOW").is_ok();
            let mut runs = 0;
            // walking, creeping, walking to hide in a house, and with skill, from cover to cover. Rid of it, seconds in its sight, how far off it is at the end
            let mut got = [(0, 0.0f32, 0.0f32); 4];
            for t in 0..20u64 {
                let mut w0 = base.clone();
                w0.hunt.as_mut().unwrap().reroll(1200 + t);
                w0.me().aim = t as f32 * 1.7;
                w0.room_hunter();
                let id = w0.killer_ids[0];
                let me = w0.spy.as_ref().unwrap().id;
                let at = w0.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let c = *w0.get(id).unwrap();
                let away = (at.1 - c.y).atan2(at.0 - c.x);
                let Some(far) = (0..16).find_map(|i| {
                    let a = away + (i as f32 * 0.5).ceil() * 0.25 * if i % 2 == 0 { 1.0 } else { -1.0 };
                    let to = (at.0 + a.cos() * 1900.0, at.1 + a.sin() * 1900.0);
                    (w0.terrain.is_land(to.0, to.1) && !w0.indoors(to.0, to.1)).then(|| w0.footpath(at, to, 40.0, 2500.0)).flatten()
                }) else { continue };
                // (a room in a house 250 to 700 off on that side)
                let nav = w0.nav.clone().unwrap();
                let hide = nav.ruins.buildings.iter().enumerate().filter(|(_, p)| p.rooms.len() >= 2 && (250.0..700.0).contains(&dist(p.x, p.y, at.0, at.1)) && turn_between((p.y - at.1).atan2(p.x - at.0), away).abs() < 1.3).find_map(|(b, p)| {
                    let r = (0..p.rooms.len()).find(|&r| nav.fits[b][r] >= 9.0)?;
                    let m = p.rooms[r].mid();
                    w0.footpath(at, p.to_world(m.0, m.1), 9.0, 900.0)
                });
                let Some(hide) = hide else { continue };
                runs += 1;
                for (i, way) in [&far, &far, &hide, &far].into_iter().enumerate() {
                    let mut w = w0.clone();
                    let (mut j, mut last, mut sight) = (0, 0.0, 0.0);
                    let (mut way, mut turned) = (way.clone(), 0.0f32);
                    for n in 0..(60.0 / STEP) as usize {
                        w.me().health = HEALTH;
                        w.me().stunned = 0.0;
                        let y = w.index[&me];
                        w.creatures[y].health = 100.0;
                        w.me().stance = if i == 1 && n as f32 * STEP > 2.0 { Stance::Crouched } else { Stance::Standing };
                        let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                        let mut run = false;
                        if i == 3 {
                            // from cover to cover: to somewhere it wouldn't see him from where it is now, further from it; running while it is
                            // near or has him in sight, else on foot, and creeping when it could hear him
                            let (t, c) = (n as f32 * STEP, *w.get(id).unwrap());
                            let hid = |w: &World, p: (f32, f32)| w.view_share(p.0, p.1, c.x, c.y) <= 0.0 || !w.line_of_sight(p.0, p.1, c.x, c.y);
                            let (d, hidden) = (dist(c.x, c.y, s.0, s.1), hid(&w, s));
                            run = !hidden || d < 150.0;
                            w.me().stance = if hidden && (150.0..300.0).contains(&d) { Stance::Crouched } else { Stance::Standing };
                            if t - turned > 5.0 || !hidden && t - turned > 1.5 {
                                turned = t;
                                let to = (0..32).map(|b| { let (a, r) = (b as f32 * 0.7, 90.0 + (b % 4) as f32 * 70.0); (s.0 + a.cos() * r, s.1 + a.sin() * r) }).filter(|p| w.terrain.is_land(p.0, p.1) && w.can_get_to(&c, p.0, p.1));
                                let mut to: Vec<(f32, (f32, f32))> = to.map(|p| (dist(p.0, p.1, c.x, c.y) + if hid(&w, p) { 400.0 } else { 0.0 } - 0.5 * dist(p.0, p.1, s.0, s.1), p)).collect();
                                to.sort_by(|a, b| b.0.total_cmp(&a.0));
                                if let Some(q) = to.iter().take(4).find_map(|q| w.footpath(s, q.1, 9.0, 500.0)) {
                                    (way, j) = (q, 0);
                                }
                            }
                        }
                        while j + 1 < way.len() && dist(s.0, s.1, way[j].0, way[j].1) < 14.0 {
                            j += 1;
                        }
                        let go = (way[j].0 - s.0, way[j].1 - s.1);
                        w.tick(Orders { go: if go.0.hypot(go.1) < 6.0 { (0.0, 0.0) } else { go }, dodge: n == 10, sprint: run, ..Default::default() });
                        let t = n as f32 * STEP;
                        if w.hunter(id).sees {
                            (last, sight) = (t, sight + STEP);
                        }
                        if show && n % 60 == 0 {
                            let c = *w.get(id).unwrap();
                            let k = w.hunter(id);
                            println!("  {i} {t:4.0} {:?} sees {} stalk {:?} press {:?} d {:.0} pace {:.0}", k.plan, k.sees, k.arms.stalk.map(|q| q.way), k.arms.press, dist(c.x, c.y, s.0, s.1), k.pace);
                        }
                    }
                    let (c, s) = (*w.get(id).unwrap(), w.spy.as_ref().map(|s| (s.x, s.y)).unwrap());
                    let d = dist(c.x, c.y, s.0, s.1);
                    got[i].0 += (last < 45.0 && d > 300.0) as i32;
                    got[i].1 += sight;
                    got[i].2 += d;
                }
            }
            let m = runs.max(1) as f32;
            for (i, what) in ["walks", "creeps straight on", "hides in a house", "goes from cover to cover"].iter().enumerate() {
                println!("     he {what}: rid of it a minute later {} of {runs} times, in its sight {:.0} s, {:.0} from it at the end", got[i].0, got[i].1 / m, got[i].2 / m);
            }
            check(runs >= 6 && got[0].0 * 4 <= runs && got[3].0 > got[0].0 && got[3].0 * 10 >= runs, format!("walking away is not enough to be rid of it ({} of {runs}), going from cover to cover still is ({})", got[0].0, got[3].0));
        }
        if on(27) {
            // his smoke has caught it before, and it is near him: it doesn't charge him for a burst, and gets out of the smoke's reach; new to
            // it, or once a cloud has gone up, it isn't wary of it
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let [mut charged, mut clear, mut near] = [[0; 3]; 3];
            for (n, spent) in [(0usize, false), (1, false), (2, true)] {
                for t in 0..12u64 {
                    let mut w = base.clone();
                    w.hunt.as_mut().unwrap().reroll(900 + t);
                    w.hunt.as_mut().unwrap().book.smokes = n.min(1) as u32;
                    w.room_hunter();
                    let id = w.killer_ids[0];
                    let (x, y) = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                    let Some(p) = (0..40).map(|i| { let a = t as f32 + i as f32 * 0.7; (x + a.cos() * 90.0, y + a.sin() * 90.0) }).find(|p| w.terrain.is_land(p.0, p.1) && !w.indoors(p.0, p.1) && w.view_share(x, y, p.0, p.1) > 0.0 && w.line_of_sight(x, y, p.0, p.1)) else { continue };
                    let j = w.index[&id];
                    (w.creatures[j].x, w.creatures[j].y) = p;
                    let now = w.time;
                    w.hunter(id).arms.smoked = spent.then_some(now);
                    w.me().aim = (p.1 - y).atan2(p.0 - x);
                    let look = Orders { look: Some(p), tool: Some(Tool::Revolver), ..Default::default() };
                    w.tick(look);
                    // (the bang of a burst)
                    w.me().dazed.push((id, SHAKES_OFF));
                    let mut far = 0.0f32;
                    for _ in 0..(3.0 / STEP) as usize {
                        w.tick(look);
                        far = far.max(w.get(id).map_or(0.0, |c| dist(c.x, c.y, x, y)));
                    }
                    near[n] += 1;
                    // (it may still strike because he stands in a doorway or looks away)
                    charged[n] += w.hunt.as_ref().unwrap().diary.all.iter().any(|j| j.what == "strikes" && j.say == "at your burst") as u32;
                    clear[n] += (far > crate::sim::spy::kit::SMOKE_R + 40.0) as u32;
                }
            }
            check(near[1] >= 8 && charged[0] * 3 >= near[0] && charged[1] == 0 && clear[1] * 10 >= near[1] * 8 && charged[2] * 3 >= near[2], format!("a burst from 90 away, charged for it: {} of {} new to his smoke, {} of {} that have been caught in it ({} got clear of it), {} of {} once it is spent", charged[0], near[0], charged[1], near[1], clear[1], charged[2], near[2]));
        }
        if on(26) {
            // prints that lead nowhere, and he far off: it follows them once, and not over and over (as in Jon's fight of 28 Dec 2026)
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let (mut runs, mut again, mut most) = (0, 0, 0);
            for t in 0..12u64 {
                let mut w = base.clone();
                w.hunt.as_mut().unwrap().reroll(700 + t);
                w.room_hunter();
                let id = w.killer_ids[0];
                let c = *w.get(id).unwrap();
                let Some(a) = (0..24).map(|i| i as f32 * 0.26 + t as f32).find(|a| (1..9).all(|n| { let q = (c.x + a.cos() * 50.0 * n as f32, c.y + a.sin() * 50.0 * n as f32); w.terrain.is_land(q.0, q.1) && !w.indoors(q.0, q.1) && w.can_get_to(&c, q.0, q.1) })) else { continue };
                let Some(far) = (0..60).map(|i| { let b = i as f32 * 0.7; (c.x + b.cos() * 3500.0, c.y + b.sin() * 3500.0) }).find(|q| w.terrain.is_land(q.0, q.1) && !w.indoors(q.0, q.1)) else { continue };
                let me = w.index[&w.spy.as_ref().unwrap().id];
                (w.creatures[me].x, w.creatures[me].y) = far;
                (w.me().x, w.me().y) = far;
                w.me().stance = Stance::Prone;
                let now = w.time;
                let h = w.hunt.as_mut().unwrap();
                h.prints = (1..9).map(|n| Print { n, x: c.x + a.cos() * 50.0 * n as f32, y: c.y + a.sin() * 50.0 * n as f32, t: now - 60.0 + n as f32, age: 0.0, life: 600.0, a, blood: false }).collect();
                let k = w.hunter(id);
                (k.plan, k.sees, k.seen, k.lead, k.lost_trail) = (Plan::Search, false, None, None, -1e9);
                (k.arms.hit_t, k.arms.saw_at, k.arms.saw_in) = (0.0, -1e9, -1e9);
                let (mut was, mut times) = (false, 0);
                for _ in 0..(120.0 / STEP) as usize {
                    w.tick(Orders::default());
                    let is = matches!(w.hunter(id).plan, Plan::Trail(..));
                    times += (is && !was) as u32;
                    was = is;
                }
                if times > 0 {
                    runs += 1;
                    again += (times > 1) as u32;
                    most = most.max(times);
                }
            }
            check(runs >= 6 && again * 4 <= runs, format!("prints that give out, {runs} trails: it goes back over the same ones in {again}, at most {most} times in two minutes"));
        }
        if on(24) {
            // he slips into a big building before its eyes, from a hit or without one, and stays in there or goes on through it: does it find him?
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let nav = base.nav.clone().unwrap();
            // [without a hit, hit] [stays, goes on] [without his steps, with them]: found, and how soon
            let show = std::env::var("ISLA_SHOW").is_ok();
            let word_at = |k: &Killer| k.seen.map_or(-1e9, |g| g.at).max(k.lead.map_or(-1e9, |l| l.at));
            let mut found = [[[(0, 0.0f32); 2]; 2]; 2]; // (and for how many seconds it hadn't him in sight)
            let mut runs = [0, 0];
            let big: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| nav.ruins.buildings[b].rooms.len() >= 4).collect();
            for &b in big.iter().cycle().take(big.len().min(14)) {
                let p = &nav.ruins.buildings[b];
                let doors: Vec<usize> = (0..p.openings.len()).filter(|&i| p.openings[i].b.is_none() && p.openings[i].width > 16.0).collect();
                let Some(&i) = doors.first() else { continue };
                let from = base.before_that(b, i);
                // (the room furthest in, and a way out on the other side)
                let ways: Vec<Vec<(f32, f32)>> = (0..p.rooms.len()).filter(|&r| nav.fits[b][r] >= 9.0).filter_map(|r| { let m = p.rooms[r].mid(); base.footpath(from, p.to_world(m.0, m.1), 7.0, 500.0) }).collect();
                let long = |w: &[(f32, f32)]| w.windows(2).map(|q| dist(q[0].0, q[0].1, q[1].0, q[1].1)).sum::<f32>();
                let Some(inside) = ways.into_iter().max_by(|a, b| long(a).total_cmp(&long(b))) else { continue };
                let end = *inside.last().unwrap();
                let out = doors.iter().skip(1).map(|&j| base.before_that(b, j)).max_by(|a, b| dist(a.0, a.1, from.0, from.1).total_cmp(&dist(b.0, b.1, from.0, from.1)));
                let on = out.and_then(|o| {
                    let l = dist(o.0, o.1, p.x, p.y).max(1.0);
                    let far = (o.0 + (o.0 - p.x) / l * 160.0, o.1 + (o.1 - p.y) / l * 160.0);
                    let mut w = inside.clone();
                    w.extend(base.footpath(end, o, 7.0, 500.0)?);
                    w.extend(base.footpath(o, far, 9.0, 500.0)?);
                    Some(w)
                });
                // (it stands in front of the door, off to one side, with him before it)
                let l = dist(from.0, from.1, p.x, p.y).max(1.0);
                let Some(at) = (0..40).map(|n| { let a = (from.1 - p.y).atan2(from.0 - p.x) + (n as f32 * 0.5).ceil() * 0.1 * if n % 2 == 0 { 1.0 } else { -1.0 }; (from.0 + a.cos() * 300.0, from.1 + a.sin() * 300.0) }).find(|q| l > 1.0 && !base.indoors(q.0, q.1) && base.terrain.is_land(q.0, q.1) && base.view_share(from.0, from.1, q.0, q.1) > 0.0 && base.line_of_sight(from.0, from.1, q.0, q.1)) else { continue };
                for hit in 0..2 {
                    for (go_on, way) in [Some(&inside), on.as_ref()].into_iter().enumerate() {
                        let Some(way) = way else { continue };
                        runs[go_on] += hit;
                        for steps in 0..2 {
                            let mut w = base.clone();
                            w.hunt.as_mut().unwrap().reroll(40 + b as u64);
                            let id = w.killer_ids[0];
                            let me = w.spy.as_ref().unwrap().id;
                            w.set_down(from.0, from.1);
                            w.put_killer(id, at);
                            let now = w.time;
                            let k = w.hunter(id);
                            k.arms = Default::default();
                            k.seen = Some(Glimpse { x: from.0, y: from.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                            (k.plan, k.lull, k.notice) = (Plan::Fight, 0.0, 1.0);
                            if hit > 0 {
                                w.killer_struck(id, 12.0);
                            }
                            let (mut j, mut lost, mut got) = (0, 0.0, None);
                            for n in 0..(45.0 / STEP) as usize {
                                let i = w.index[&me];
                                w.creatures[i].health = 100.0;
                                w.me().health = HEALTH;
                                w.me().stunned = 0.0;
                                let s = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                                while j + 1 < way.len() && dist(s.0, s.1, way[j].0, way[j].1) < 8.0 {
                                    j += 1;
                                }
                                let go = (way[j].0 - s.0, way[j].1 - s.1);
                                w.tick(Orders { go: if go.0.hypot(go.1) < 6.0 { (0.0, 0.0) } else { go }, sprint: true, ..Default::default() });
                                found[hit][go_on][steps].1 += if w.hunter(id).sees { 0.0 } else { STEP };
                                if steps == 0 {
                                    w.hunt.as_mut().unwrap().steps.clear();
                                }
                                if show && steps == 1 && n % 30 == 0 {
                                    let (c, t) = (*w.get(id).unwrap(), w.time);
                                    let inside = w.indoors(c.x, c.y) as u8;
                                    let k = w.hunter(id);
                                    println!("  {b} {hit}{go_on} {:4.1} {:?} sees {} stalk {:?} word {:.0} d {:.0} pace {:.0} in {}", n as f32 * STEP, k.plan, k.sees, k.arms.stalk.map(|q| q.way), t - word_at(k), dist(c.x, c.y, s.0, s.1), k.pace, inside);
                                }
                                let sees = w.hunter(id).sees;
                                lost = if sees { 0.0 } else { lost + STEP };
                                if got.is_none() && lost > 3.0 {
                                    got = Some(0.0);
                                } else if got == Some(0.0) && sees {
                                    got = Some(n as f32 * STEP);
                                }
                            }
                            // (never lost: found all along)
                            found[hit][go_on][steps].0 += (got != Some(0.0)) as i32;
                        }
                    }
                }
            }
            for (hit, what) in ["it only saw him go in", "he had hit it"].iter().enumerate() {
                let q = found[hit];
let m = |g: usize| runs[g].max(1) as f32;
                println!("     {what}: staying inside he is found {} of {} times and out of its sight {:.0} s of 45 ({}, {:.0} s without his steps to go by); going on through it {} of {}, {:.0} s ({}, {:.0} s)", q[0][1].0, runs[0], q[0][1].1 / m(0), q[0][0].0, q[0][0].1 / m(0), q[1][1].0, runs[1], q[1][1].1 / m(1), q[1][0].0, q[1][0].1 / m(1));
            }
            let out = |steps: usize| found.iter().flatten().map(|q| q[steps].1).sum::<f32>() / (2 * (runs[0] + runs[1])).max(1) as f32;
            check(runs[0] >= 4 && out(1) < out(0), format!("his steps on a floor help it find him: he is out of its sight for {:.1} s, {:.1} without them", out(1), out(0)));
        }
        if on(22) {
            // he gives it a burst from inside a house: it doesn't make off, but waits by a door out of his sight, and comes in
            let mut base = World::new(seed);
            check(base.open_room(), "the testing room opens".into());
            let nav = base.nav.clone().unwrap();
            let (x, y) = base.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
            let mut rooms: Vec<(f32, (f32, f32))> = Vec::new();
            for (b, p) in nav.ruins.buildings.iter().enumerate() {
                for (r, m) in p.rooms.iter().enumerate() {
                    let at = p.to_world(m.mid().0, m.mid().1);
                    if nav.fits[b][r] >= 9.0 && p.openings.iter().filter(|o| o.b.is_none() && o.width > 14.0).count() > 1 && nav.room_at(at.0, at.1) == Some((b, r)) {
                        rooms.push((dist(at.0, at.1, x, y), at));
                    }
                }
            }
            rooms.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut sits_n = 0;
            let (mut fights, mut fled, mut waited, mut shown, mut came, mut close, mut doors, mut secs) = (0, 0, 0, 0, 0, 0, 0, 0.0);
            for t in 0..12usize {
                let Some(&(_, at)) = rooms.get(t % rooms.len().max(1)) else { continue };
                let mut w = base.clone();
                w.hunt.as_mut().unwrap().reroll(700 + t as u64);
                let id = w.killer_ids[0];
                let me = w.spy.as_ref().unwrap().id;
                w.set_down(at.0, at.1);
                // (just outside, in sight of him if it can be)
                let near = (0..60).map(|n| { let (a, r) = (n as f32 * 2.4, 60.0 + n as f32 * 3.0); (at.0 + a.cos() * r, at.1 + a.sin() * r) }).filter(|p| !w.indoors(p.0, p.1) && w.terrain.is_land(p.0, p.1));
                let near: Vec<_> = near.collect();
                let Some(&p) = near.iter().find(|p| w.view_share(at.0, at.1, p.0, p.1) > 0.0).or(near.first()) else { continue };
                w.put_killer(id, p);
                let now = w.time;
                let i = w.index[&id];
                w.creatures[i].health = VIGOUR * 0.55;
                let k = w.hunter(id);
                k.arms = Default::default();
                k.arms.last = VIGOUR * 0.55;
                k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.plan, k.lull, k.arms.smart) = (Plan::Fight, 0.0, 120.0);
                fights += 1;
                let (mut sat, mut seen, mut near, mut ran, mut n) = (false, 0, 1e9f32, false, 0);
                while n < (45.0 / STEP) as usize && near > 60.0 {
                    let i = w.index[&me];
                    w.creatures[i].health = 100.0;
                    w.me().health = HEALTH;
                    w.tick(Orders::default());
                    n += 1;
                    let c = *w.get(id).unwrap();
                    let k = w.hunter(id);
                    ran |= matches!(k.plan, Plan::Break | Plan::Feed | Plan::Prey(_));
                    let sits = k.arms.stalk.map_or(false, |s| matches!(s.way, stalk::Way::Near(_)));
                    if sits {
                        sat = true;
                        seen += (w.view_share(at.0, at.1, c.x, c.y) > 0.0 && w.line_of_sight(at.0, at.1, c.x, c.y)) as i32;
                    }
                    // (it had given ground, and is back)
                    if !sits && n as f32 * STEP > 1.5 && w.hunt.as_ref().unwrap().tally.strikes > 0 {
                        near = near.min(dist(c.x, c.y, at.0, at.1));
                    }
                }
                if std::env::var("ISLA_JOTS").is_ok() {
                    for j in &w.hunt.as_ref().unwrap().diary.all {
                        println!("  JOT {t}: {:.1} {} {} ({:.0} off)", j.t - now, j.what, j.say, j.d);
                    }
                }
                let h = w.hunt.as_ref().unwrap();
                doors += h.diary.all.iter().filter(|j| j.what == "goes to a door").count();
                fled += ran as i32;
                waited += (sat || h.tally.strikes > 0) as i32;
                sits_n += sat as i32;
                shown += (seen > 10) as i32;
                came += (h.tally.strikes > 0) as i32;
                close += (near <= 60.0) as i32;
                secs += n as f32 * STEP;
            }
            // (and he is told when it has given up, once, and not while it only waits out of his sight)
            let mut w = base.clone();
            let (id, mut quiet, mut told) = (w.killer_ids[0], None, Vec::new());
            for plan in [Plan::Fight, Plan::Search, Plan::Fight, Plan::Break, Plan::Search] {
                w.hunter(id).plan = plan;
                w.me().notes.clear();
                for _ in 0..(3.0 / STEP) as usize {
                    w.room_tells(&mut quiet, STEP);
                }
                told.push(w.me().notes.len());
            }
            check(told == [0, 1, 0, 0, 1], format!("he is told when it searches again after a fight: {told:?}"));
            check(fights >= 8 && fled * 6 <= fights && waited * 10 >= fights * 8, format!("hurt from inside a house, it makes off {fled} times of {fights}, and waits by a door or is at him again {waited} times (waits {sits_n}, in his sight {shown}; {doors} doors in all)"));
            check(came * 10 >= fights * 7 && close * 10 >= fights * 6, format!("it comes in for him {came} times of {fights}, and to within 60 of him {close}, after {:.0} s", secs / fights.max(1) as f32));
        }
        if on(19) {
            // it closes in when it suspects that he is out of rounds and he isn't shooting back, and not otherwise
            let go = |t: u64, empty: bool, fires: bool| {
                let mut w = World::arena(seed);
                let id = w.one_hunter(t as f32 * 0.785, 260.0);
                w.hunt.as_mut().unwrap().reroll(900 + t);
                // (as it is when it doesn't choose to hunt him close, whatever he does: killer_choice.rs)
                w.hunt.as_mut().unwrap().stronger = false;
                let at = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let now = w.time;
                let k = w.hunter(id);
                k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                (k.notice, k.plan, k.arms.shoot_t, k.arms.green_t) = (1.0, Plan::Fight, 60.0, 60.0);
                let (mut t, mut near) = (0.0, None);
                while t < 9.0 && near.is_none() {
                    // (he looks at it but misses: it isn't to be driven off)
                    let c = *w.get(id).unwrap();
                    let s = w.me();
                    s.health = HEALTH;
                    s.loaded[0] = if empty { if t < 0.1 { 0 } else { s.loaded[0] } } else { GUNS[0].holds };
                    w.tick(Orders { tool: Some(Tool::Revolver), look: Some((2.0 * at.0 - c.x, 2.0 * at.1 - c.y)), fire: if empty { t < 1.0 } else { fires }, ..Default::default() });
                    t += STEP;
                    if w.hunter(id).arms.rush > 0.0 {
                        near = Some(t);
                    }
                }
                near
            };
            let n = |empty: bool, fires: bool| (0..8).filter(|t| go(*t, empty, fires).is_some()).count();
            let (dry, firing, waits) = (n(true, false), n(false, true), n(false, false));
            check(dry >= 6 && firing <= 1 && waits <= 2, format!("it goes for him with its teeth within 9 s, of 8 tries: {dry} when his gun clicked empty and he stopped, {firing} while he keeps firing, {waits} when he only stands there with a full one"));
        }
        if on(18) {
            // the testing room: how long he lasts if he only stands there, and what the hunter does when it has been driven off
            let base = World::new(seed);
            let (mut early, mut fled, mut back, mut healed, mut far) = (Vec::new(), 0, Vec::new(), Vec::new(), Vec::new());
            let tries = 6;
            for n in 0..tries {
                let mut w = base.clone();
                if !w.open_room() {
                    check(false, "no room on this island".into());
                    break;
                }
                w.hunt.as_mut().unwrap().reroll(n * 7 + 1);
                w.room_hunter();
                let mut t = 0.0;
                while t < 20.0 && w.spy.as_ref().map_or(false, |s| s.end.is_none() && s.health > HEALTH * 0.5) {
                    w.tick(Orders::default());
                    t += STEP;
                }
                early.push(t);
                // badly hurt, and left alone for four minutes
                w = base.clone();
                w.open_room();
                w.room_hunter();
                let id = w.killer_ids[0];
                let i = w.index[&id];
                w.creatures[i].health = VIGOUR * 0.35;
                let him = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let (mut t, mut ran, mut most, mut came) = (0.0, false, 0.0f32, None);
                while t < 240.0 && w.get(id).is_some() {
                    w.room_refill();
                    w.tick(Orders::default());
                    t += STEP;
                    let Some(c) = w.get(id) else { break };
                    let d = dist(c.x, c.y, him.0, him.1);
                    let plan = w.hunt.as_ref().unwrap().killers[0].plan;
                    ran |= matches!(plan, Plan::Break);
                    most = most.max(d);
                    if ran && most > 500.0 && d < 300.0 && came.is_none() {
                        came = Some(t);
                    }
                }
                fled += ran as u32;
                far.push(most);
                healed.push(w.get(id).map_or(0.0, |c| c.health / VIGOUR));
                back.push(came);
            }
            check(early.iter().filter(|t| **t > 3.0).count() * 3 >= early.len() * 2, format!("testing room: standing still he is down to half after {early:.1?} s"));
            check(fled as u64 == tries as u64, format!("testing room: hurt to a third it runs off {fled} times of {tries}, as far as {far:.0?}; after 4 minutes its health is {healed:.2?}; back at {back:.0?} s"));
        }
        if on(17) {
            // the green pulses (killer_green.rs)
            use super::killer::fight::green::*;
            let quiet = |w: &mut World, id: u32| {
                // (nothing but them)
                let k = w.hunter(id);
                (k.arms.shoot_t, k.arms.bite_t, k.arms.drop_t, k.arms.grenades, k.since) = (9.0, 9.0, 9.0, 0, k.since.min(10.0));
            };
            let base = World::arena(seed);
            for (how, name) in [(0, "stands still"), (1, "walks straight on"), (2, "runs straight on"), (3, "steps aside at a walk as they turn bright"), (7, "steps aside at a run as they turn bright"), (4, "rolls as they turn bright"), (5, "steps aside too soon, as they are fired"), (6, "turns back as they turn bright")] {
                let (mut hits, mut shots, mut salvos, mut struck, mut straight, mut early, mut share) = (0, 0, 0, 0, true, 0, (1.0f32, 0.0f32));
                for k in 0..24u32 {
                    let mut w = base.clone();
                    let a = k as f32 * 0.9;
                    let d = 180.0 + 8.0 * (k % 24) as f32;
                    let id = w.one_hunter(a, d);
                    w.hunt.as_mut().unwrap().reroll(k as u64);
                    let (p, now) = (w.spy.as_ref().map(|s| (s.x, s.y)).unwrap(), w.time);
                    let q = w.hunter(id);
                    q.seen = Some(Glimpse { x: p.0, y: p.1, vx: 0.0, vy: 0.0, aim: a, at: now, open: false, weak: false });
                    (q.notice, q.plan, q.since) = (1.0, Plan::Fight, 3.0);
                    let u = a + 1.57;
                    let mut was: Vec<Green> = Vec::new();
                    let (mut over, mut aside) = (false, 0.0);
                    for _ in 0..(11.0 / STEP) as usize {
                        quiet(&mut w, id);
                        let now = w.hunt.as_ref().unwrap().show.greens.clone();
                        for g in &now {
                            if let Some(o) = was.iter().find(|o| o.n == g.n && o.t < g.t) {
                                straight &= !o.set || o.a == g.a;
                                if g.set && !o.set {
                                    early += (o.went < o.far * 0.5) as i32;
                                    share = (share.0.min(g.went / g.far), share.1.max(g.went / g.far));
                                }
                            }
                        }
                        let (fired, set) = (!now.is_empty(), now.iter().any(|g| g.set));
                        aside += if set { STEP } else { 0.0 };
                        let along = (u.cos(), u.sin());
                        let mut o = Orders::default();
                        match how {
                            1 => o.go = along,
                            2 => (o.go, o.sprint) = (along, true),
                            // (a fifth of a second to see it)
                            3 if aside > 0.2 => o.go = along,
                            7 if aside > 0.2 => (o.go, o.sprint) = (along, true),
                            4 if aside > 0.2 => (o.go, o.dodge) = (along, true),
                            5 if fired && !set => o.go = along,
                            6 => o.go = if aside > 0.2 { (-along.0, -along.1) } else { along },
                            _ => {}
                        }
                        w.tick(o);
                        if over && now.is_empty() {
                            break;
                        }
                        over |= fired;
                        was = now;
                    }
                    let t = &w.hunt.as_ref().unwrap().tally;
                    (shots, hits) = (shots + t.greens, hits + t.green_hits);
                    salvos += (t.greens > 0) as u32;
                    struck += (t.green_hits > 0) as u32;
                }
                let part = hits as f32 / shots.max(1) as f32;
                let right = match how { 0 | 1 => part > 0.6, 3 => part < 0.45, 7 => part < 0.15, 4 => part < 0.12, 6 => part < 0.35, _ => true };
                check(salvos > 18 && straight && early == 0 && right, format!("green pulses on one who {name}: {hits} of {shots} hit, {struck} of {salvos} salvos did; straight once set {straight}, set after {:.2} to {:.2} of the way", share.0, share.1));
            }
            // never at one indoors, nor from indoors; and a house between stops them
            let mut w = World::alone(seed);
            let nav = w.nav.clone().unwrap();
            let rooms: Vec<(f32, f32)> = nav.ruins.buildings.iter().filter(|b| !b.rooms.is_empty()).map(|b| { let m = b.rooms[0].mid(); b.to_world(m.0, m.1) }).filter(|p| w.indoors(p.0, p.1)).step_by(5).take(24).collect();
            let (mut at_him, mut tried) = (0, 0);
            for (n, p) in rooms.iter().enumerate() {
                let mut v = w.clone();
                v.set_down(p.0, p.1);
                let id = v.one_hunter(n as f32, 230.0);
                for _ in 0..(8.0 / STEP) as usize {
                    quiet(&mut v, id);
                    let now = v.time;
                    let q = v.hunter(id);
                    q.seen = Some(Glimpse { x: p.0, y: p.1, vx: 0.0, vy: 0.0, aim: 0.0, at: now, open: false, weak: false });
                    (q.notice, q.plan) = (1.0, Plan::Fight);
                    v.tick(Orders::default());
                }
                tried += 1;
                at_him += v.hunt.as_ref().unwrap().tally.greens;
            }
            check(tried > 10 && at_him == 0, format!("at one in a room: {at_him} fired in {tried} rooms"));
            // (three fired at him by hand, from the other side of a house)
            let (mut through, mut stopped, mut n) = (0, 0, 0);
            for b in nav.ruins.buildings.iter().step_by(3) {
                for a in [0.4f32, 2.0, 3.6, 5.2] {
                    let (p, q) = ((b.x + a.cos() * 150.0, b.y + a.sin() * 150.0), (b.x - a.cos() * 150.0, b.y - a.sin() * 150.0));
                    if n >= 24 || w.indoors(p.0, p.1) || w.indoors(q.0, q.1) || w.view_share(p.0, p.1, q.0, q.1) > 0.0 || !w.terrain.is_land(p.0, p.1) {
                        continue;
                    }
                    n += 1;
                    w.set_down(p.0, p.1);
                    w.land_killers();
                    let mut h = w.hunt.take().unwrap();
                    (h.tally.greens, h.tally.green_hits) = (0, 0);
                    h.show.greens = vec![Green::at(q, (p.1 - q.1).atan2(p.0 - q.0), 300.0)];
                    for _ in 0..(5.0 / STEP) as usize {
                        let mut show = std::mem::take(&mut h.show);
                        let had = show.greens.len();
                        w.greens_for_test(&mut h, &mut show, STEP);
                        stopped += (had > show.greens.len() && h.tally.green_hits == 0) as i32;
                        h.show = show;
                    }
                    through += h.tally.green_hits;
                    w.hunt = Some(h);
                }
            }
            check(n > 10 && through == 0 && stopped == n, format!("a house between him and them stops {stopped} of {n}, {through} got through"));
            // none is left in the air, and none fired, once it lets its thunderblast go (since 31 Dec 2026 the rifle may charge while they fly, as in the testing room)
            let (mut late, mut both, mut fired) = (0, 0, 0);
            for k in 0..10u64 {
                let mut w = base.clone();
                let id = w.one_hunter(k as f32, 230.0);
                w.hunt.as_mut().unwrap().reroll(k);
                let mut had = 0;
                for _ in 0..(30.0 / STEP) as usize {
                    w.tick(Orders::default());
                    let Some(h) = w.hunt.as_ref().filter(|h| !h.killers.is_empty()) else { break };
                    let k = &h.killers[0];
                    late += (k.arms.truce > 0.0 && h.tally.greens > had) as i32;
                    both += (k.arms.beam.is_some() && !h.show.greens.is_empty()) as i32;
                    had = h.tally.greens;
                    if let Some(i) = w.index.get(&w.spy.as_ref().unwrap().id) {
                        w.creatures[*i].health = 100.0;
                    }
                }
                fired += had;
                let _ = id;
            }
            check(fired >= 9 && late == 0, format!("in 10 fights of 30 s: {fired} fired, {late} in its truce, {both} steps with one in the air while the rifle charged"));
        }
        if on(6) {
            // sleep: four hours in the day
            let mut w = World::alone(seed);
            w.land_killers();
            // (in fits: how many naps, and the longest)
            let (mut naps, mut long, mut now) = (0, 0.0f32, [0.0f32; 2]);
            for _ in 0..(DAY_SECONDS / STEP) as usize {
                w.tick(Orders::default());
                for (i, k) in w.hunt.as_ref().unwrap().killers.iter().enumerate() {
                    if k.plan == Plan::Sleep {
                        naps += (now[i] == 0.0) as u32;
                        now[i] += STEP;
                        long = long.max(now[i]);
                    } else {
                        now[i] = 0.0;
                    }
                }
            }
            w.spare_him();
            check(naps >= 8 && long < 1.7 * sense::HOUR, format!("in fits: {} naps each, none longer than {:.1} hours", naps as f32 / 2.0, long / sense::HOUR));
            let h = w.hunt.as_ref().unwrap();
            let hours = h.tally.time[7] / 2.0 / (DAY_SECONDS / 24.0);
            check((2.8..5.2).contains(&hours), format!("each sleeps {hours:.1} hours in a day; time at each plan {:?}, stuck {} times", h.tally.time.iter().map(|t| *t as i32).collect::<Vec<_>>(), h.tally.stuck));
            // saved and taken up again
            let bytes = bincode::serialize(&w.hunt).unwrap();
            let back: Option<Hunt> = bincode::deserialize(&bytes).unwrap();
            let same = back.as_ref().map(|b| b.killers.iter().map(|k| (k.id, k.guesses.len(), k.hunger)).collect::<Vec<_>>()) == Some(h.killers.iter().map(|k| (k.id, k.guesses.len(), k.hunger)).collect());
            w.resume_hunt(back);
            w.ticks(1.0, Orders::default());
            check(same && w.killer_ids.len() == 2, format!("the hunt is saved with the mission ({} KB)", bytes.len() / 1024));
        }
        println!("{}", if bad == 0 { "ALL HUNTER RULES HOLD".into() } else { format!("{bad} FAILED") });
    }
}

pub(super) fn main(seed: u32, what: &str) {
    match what {
        "hunters" => World::hunters_test(seed),
        "hunt-sim" => World::sim(seed),
        "hunt-replay" => World::replay(seed),
        "hunt-sneak" => World::sneaks(seed),
        "hunt-nights" => World::nights(seed),
        "hunt-pier" => World::piers(seed),
        "hunt-doors" => World::fast_doors(seed),
        "hunt-duel" => World::duels(seed),
        "hunt-film" => World::films(seed),
        "commando" => commando::main(seed),
        "battle" => commando::squad::main(seed),
        "hunt-room" => World::rooms(seed),
        "hunt-after" => { World::goes_after(seed, std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(24)); }
        "hunt-still" => World::lies(seed),
        "hunt-trail" => World::trailed(seed),
        "hunt-fires" => World::fire_clues(seed),
        "hunt-decoy" => {
            let mut w = World::new(seed);
            assert!(w.start_decoy());
            let t0 = w.time;
            let clock = std::time::Instant::now();
            let mins: f32 = std::env::var("ISLA_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
            let (mut near, mut others) = (0.0f32, 0);
            while w.time - t0 < mins * 60.0 {
                w.go_on(STEP);
                let me = w.spy.as_ref().unwrap().id;
                others += w.creatures.iter().filter(|q| q.target_id == Some(me) && !w.is_killer(q.id)).count();
                near = near.max(w.get(me).map_or(-1.0, |c| c.health));
            }
            let d = w.decoy.as_ref().unwrap();
            let h = w.hunt.as_ref().unwrap();
            println!("decoy on island {seed}: {mins} min in {:.0} s; walked {:.0}, caught {} times, last after {:?} s; other animals after him {others}; health {near}; alive {}", clock.elapsed().as_secs_f32(), d.walked, d.caught, d.took, w.get(w.spy.as_ref().unwrap().id).is_some());
            println!("{:?}", h.tally);
        }
        // (hunters among the animals, with a decoy who is never near them: what they have to do with the others)
        "hunt-beasts" => {
            let mut w = World::new(seed);
            assert!(w.start_decoy());
            w.land_killers();
            let (t0, clock) = (w.time, std::time::Instant::now());
            let mins: f32 = std::env::var("ISLA_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
            let (show, mut told) = (std::env::var("ISLA_SHOW").is_ok(), 0);
            while w.time - t0 < mins * 60.0 {
                w.go_on(STEP);
                let d = &w.hunt.as_ref().unwrap().diary;
                if show && d.count() > told {
                    d.since(told).iter().for_each(|e| println!("D {:.0} {} {}: {}", e.t - t0, e.id, e.what, e.say));
                    told = d.count();
                }
            }
            let h = w.hunt.as_ref().unwrap();
            let (t, b) = (&h.tally, &h.tally.beasts);
            let time: Vec<i32> = t.time.iter().map(|v| *v as i32).collect();
            let fled: u32 = h.files.iter().map(|f| f.fled[1]).sum();
            println!("BEASTS {seed} kills {} food {} rivals {} fled {fled} yells {} dodged {} shots_food {} shots_else {} hurt {:.0} after {:.0} near {:.0} hunts {} came {} fed {:.0} died {} met {} time {time:?} secs {:.0}", t.kills, t.for_food, t.rivals, t.yells, b.dodged, b.shots[0], b.shots[1], b.hurt, b.after, b.near, b.hunts, b.came, t.fed, t.died.len(), t.met, clock.elapsed().as_secs_f32());
            println!("WHIMS {seed} {:?} doors {}", t.whims, t.doors);
            for k in &b.killed {
                println!("KILLED {k}");
            }
        }
        "hunt-sites" => {
            for s in &World::new(seed).nav.unwrap().ruins.settlements {
                println!("SITE {} {}", s.x, s.y);
            }
        }
        _ => println!("hunters, hunt-sneak, hunt-trail, hunt-fires, hunt-nights, hunt-pier, hunt-doors, hunt-beasts, hunt-sim, hunt-decoy or hunt-replay"),
    }
}
