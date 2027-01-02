// How a run ended, on screen: where the player went, what the run came to in numbers, and the lives of the animals he
// killed or hurt (Jon, 25 Dec 2026). The `Journey` that is kept for it while he plays only watches: it changes nothing on the
// island and draws no random numbers. It goes into his save, after everything else, so runs saved without one still open.

use super::*;
use crate::sim::stories::when;
use serde::{Deserialize, Serialize};

/// Units to the metre: he walks 43 a second, which for a man is 1.4 metres.
pub const METRE: f32 = 30.0;
/// Seconds between two looks at where he is and who is near, and how far he goes before it is a new point of the path.
const LOOK: f32 = 0.5;
const STEP: f32 = 45.0;
/// A hunter that leaves him alone for this long has given up, and how near a meat-eater passes to have passed close.
const GAVE_UP: f32 = 20.0;
const CLOSE: f32 = 300.0;
/// Seconds it takes the path to be drawn.
const DRAWS: f32 = 5.0;
/// Seconds between two looks at what has become of the animals he hurt, and how long the smoke of a room counts as one harm.
const FATES: f32 = 2.0;
const SMOKED: f32 = 20.0;
/// Seconds after the end when the run is written down, to be looked at again: by then the last kills have their stories.
const FILED: f32 = 4.0;
/// Where the end of the last run is kept, and the first bytes of it.
const LAST_SLOT: u32 = 7;
const LAST_MAGIC: &[u8; 8] = b"ISLALST1";

/// A place on his path. `hunted` and `swam`: on the way to it.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Place {
    x: f32,
    y: f32,
    hunted: bool,
    swam: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum What {
    Landed,
    Shard(u8),
    Kill,
    Wound,
    Slept,
    Called,
    Out,
    Died,
}

/// Something that happened on the way, after `at` points of the path.
#[derive(Clone, Serialize, Deserialize)]
struct Event {
    t: f32,
    x: f32,
    y: f32,
    at: usize,
    what: What,
    say: String,
}

/// An animal he killed, and its life.
#[derive(Clone, Serialize, Deserialize)]
struct Killed {
    sp: u8,
    name: String,
    sort: String,
    how: String,
    life: String,
    left: String,
    lines: Vec<(f32, String)>,
}

/// A harm he did to an animal that lived: when, with what, from how far, and the share of its health it took.
#[derive(Clone, Serialize, Deserialize)]
struct Blow {
    t: f32,
    how: String,
    d: f32,
    lost: f32,
}

impl Blow {
    fn say(&self) -> String {
        let far = if self.d / METRE < 3.0 || self.how == "smoke" { String::new() } else { format!(" from {:.0} metres", self.d / METRE) };
        let took = (self.lost * 100.0).round().max(1.0);
        match self.how.as_str() {
            "smoke" => format!("The smoke of your fire took {took:.0}% of its health."),
            how => format!("You hit it {}{far}: {took:.0}% of its health lost.", with(how)),
        }
    }
}

fn with(how: &str) -> &'static str {
    match how {
        "gunshot" => "with a bullet",
        "arrow" => "with an arrow",
        "smoke" => "with the smoke of your fire",
        _ => "with the machete",
    }
}

/// An animal he hurt and didn't kill: every harm he did it, and its life as far as it is known.
#[derive(Clone, Serialize, Deserialize)]
pub struct Hurt {
    id: u32,
    blows: Vec<Blow>,
    dead: bool,
    told: Killed,
}

#[derive(Clone, Serialize, Deserialize)]
struct Hunter {
    id: u32,
    sp: u8,
    near: f32,
    last: f32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Journey {
    path: Vec<Place>,
    events: Vec<Event>,
    killed: Vec<Killed>,
    /// Units gone in all, and seconds of play.
    went: f32,
    played: f32,
    /// Seconds by the island's clock: awake, and of those indoors, in trees and low down; hunted; and asleep.
    awake: f32,
    indoors: f32,
    aloft: f32,
    low: f32,
    hunted: f32,
    asleep: f32,
    wounds: u32,
    lost: f32,
    rolled: u32,
    /// Those after him now, how often he has been hunted, and the nearest one came that he got away from.
    after: Vec<Hunter>,
    hunts: u32,
    nearest: Option<(u8, f32)>,
    /// Every animal that has hunted him, and every meat-eater that has been near.
    hunters: Vec<u32>,
    passed: Vec<u32>,
    /// (kept in his save by itself, after everything else, so that older runs still open)
    #[serde(skip)]
    pub hurt: Vec<Hurt>,
    /// The spiteful animals that went into a rage at him and that he didn't kill (kept in the same way).
    #[serde(skip)]
    pub spite: Vec<Hurt>,
    /// The hunter killers, and what each did (from what is kept with the hunt: killer_file.rs).
    #[serde(skip)]
    metal: Vec<Hurt>,
    #[serde(skip)]
    fates_t: f32,
    #[serde(skip)]
    last: Option<Last>,
    #[serde(skip)]
    slain: Vec<(Slain, f32)>,
}

/// What was last seen of him.
#[derive(Clone)]
struct Last {
    t: f32,
    x: f32,
    y: f32,
    look_t: f32,
    health: f32,
    hurt: f32,
    dodged: f32,
    shards: usize,
    asleep: Option<f32>,
    called: bool,
    ended: bool,
}

impl Journey {
    fn event(&mut self, t: f32, x: f32, y: f32, what: What, say: String) {
        self.events.push(Event { t, x, y, at: self.path.len(), what, say });
    }

    /// Every frame of a run, after it was played; `slain` and `struck`: what he has killed and hurt since the last.
    pub fn watch(&mut self, w: &World, slain: Vec<Slain>, struck: Vec<Slain>, dt: f32) {
        let Some(s) = &w.spy else { return };
        let t = w.time;
        if self.path.is_empty() {
            self.path.push(Place { x: s.x, y: s.y, hunted: false, swam: false });
            self.event(t, s.x, s.y, What::Landed, if t - s.landed < 5.0 { "You landed here".into() } else { "Your path is known from here".into() });
        }
        for k in struck {
            self.harm(w, k);
        }
        for k in slain {
            let name = w.name_of(k.id, k.sp);
            self.event(t, k.x, k.y, What::Kill, format!("You killed {name}"));
            self.slain.push((k, 0.0));
        }
        self.bury(w, dt);
        self.fates_t += dt;
        if self.fates_t > FATES {
            self.follow(w);
        }
        let mut l = self.last.take().unwrap_or(Last { t, x: s.x, y: s.y, look_t: 0.0, health: s.health, hurt: s.hurt, dodged: s.dodged, shards: finds(s), asleep: s.kit.asleep.then_some(t), called: s.boat.is_some(), ended: false });
        if l.ended {
            self.last = Some(l);
            return;
        }
        self.played += dt;
        if s.health < l.health && s.hurt < l.hurt {
            self.wounds += 1;
            self.lost += l.health - s.health;
            if s.end.is_none() {
                let by = if s.by.is_empty() { "Hurt".into() } else { format!("Hurt by a {}", s.by) };
                self.event(t, s.x, s.y, What::Wound, format!("{by}: {:.0} health lost", l.health - s.health));
            }
        }
        self.rolled += (s.dodged < l.dodged) as u32;
        if let Some(e) = s.tale().and_then(|q| q.taken.last()).filter(|_| finds(s) > l.shards) {
            self.event(t, e.x, e.y, What::Shard(finds(s) as u8), format!("A glowing {} egg", SPECIES[e.sp].name));
        } else if s.secured.len() > l.shards {
            self.event(t, s.x, s.y, What::Shard(s.secured.len() as u8), format!("Shard {} of {SHARDS}", s.secured.len()));
        }
        if s.boat.is_some() && !l.called {
            self.event(t, s.x, s.y, What::Called, if s.tale().is_some() { "You signalled the boat" } else { "You called for extraction" }.into());
        }
        const BETRAYED: &str = "The Company turned on you";
        if s.plot().map_or(false, |p| p.betrayed > 0.0) && !self.events.iter().any(|e| e.say == BETRAYED) {
            self.event(t, s.x, s.y, What::Called, BETRAYED.into());
        }
        match (l.asleep, s.kit.asleep) {
            (None, true) => l.asleep = Some(t),
            (Some(from), false) => {
                l.asleep = None;
                self.event(t, s.x, s.y, What::Slept, format!("You slept for {}", hours(t - from)));
            }
            _ => {}
        }
        l.look_t += dt;
        if l.look_t >= LOOK || s.end.is_some() {
            l.look_t = 0.0;
            let gone = t - l.t;
            self.look(w, s, gone);
            if s.kit.asleep {
                self.asleep += gone;
            } else {
                self.awake += gone;
                self.indoors += if w.nav.as_ref().map_or(false, |n| n.room_at(s.x, s.y).is_some()) { gone } else { 0.0 };
                self.aloft += if s.kit.up.is_some() { gone } else { 0.0 };
                self.low += if s.stance != Stance::Standing { gone } else { 0.0 };
            }
            self.went += dist(l.x, l.y, s.x, s.y);
            (l.t, l.x, l.y) = (t, s.x, s.y);
            let p = *self.path.last().unwrap();
            let hunted = !self.after.is_empty() && self.after.iter().any(|h| h.last == t);
            if dist(p.x, p.y, s.x, s.y) > STEP || s.end.is_some() {
                self.path.push(Place { x: s.x, y: s.y, hunted, swam: s.swimming });
            }
        }
        if let Some(end) = s.end {
            l.ended = true;
            self.event(t, s.x, s.y, if end == End::Extracted { What::Out } else { What::Died }, s.fate.clone());
        }
        (l.health, l.hurt, l.dodged, l.shards, l.called) = (s.health, s.hurt, s.dodged, finds(s), s.boat.is_some());
        self.last = Some(l);
    }

    /// A run nobody played, for pictures: from one settlement to the next, with something of everything on the way.
    pub fn made_up(w: &mut World) -> Journey {
        let mut j = Journey { went: 74000.0, played: 4530.0, awake: 4600.0, indoors: 1800.0, aloft: 120.0, low: 700.0, hunted: 214.0, asleep: 980.0, wounds: 1, lost: 34.0, rolled: 2, hunts: 6, nearest: Some((TREX as u8, 47.0)), passed: (900001..900015).collect(), ..Default::default() };
        w.made_up_files();
        let Some(mut s) = w.spy.take() else { return j };
        let c = *w.get(s.id).unwrap();
        let towns: Vec<(f32, f32)> = w.nav.as_ref().map_or(Vec::new(), |n| n.ruins.settlements.iter().map(|q| (q.x, q.y)).take(7).collect());
        let mut at = (s.x, s.y);
        j.event(w.time, at.0, at.1, What::Landed, "You landed here".into());
        for (n, to) in towns.iter().enumerate() {
            for k in 0..60 {
                let f = k as f32 / 60.0;
                let bend = (f * std::f32::consts::PI).sin() * 900.0 * if n % 2 == 0 { 1.0 } else { -1.0 };
                j.path.push(Place { x: at.0 + (to.0 - at.0) * f + bend * 0.4, y: at.1 + (to.1 - at.1) * f + bend, hunted: n % 3 == 1 && (30..44).contains(&k), swam: n == 3 && (10..16).contains(&k) });
            }
            at = *to;
            if n < SHARDS {
                j.event(w.time, at.0, at.1, What::Shard(n as u8 + 1), format!("Shard {} of {SHARDS}", n + 1));
            }
            let p = j.path[j.path.len() - 25];
            let what = [What::Wound, What::Slept, What::Called][n % 3];
            j.event(w.time, p.x, p.y, what, "Something happened here".into());
        }
        let prey: Vec<usize> = (0..w.creatures.len()).filter(|&i| w.creatures[i].id != s.id).step_by(37).take(6).collect();
        for i in prey {
            w.fell(&mut s, &c, i);
        }
        let hit: Vec<usize> = (0..w.creatures.len()).filter(|&i| w.creatures[i].alive && w.creatures[i].id != s.id).skip(9).step_by(41).take(5).collect();
        for (n, i) in hit.into_iter().enumerate() {
            for _ in 0..n % 2 + 1 {
                w.wing(&mut s, &c, i, 30.0);
            }
        }
        for k in std::mem::take(&mut s.struck) {
            j.harm(w, k);
        }
        let slain = std::mem::take(&mut s.slain);
        for (n, k) in slain.into_iter().enumerate() {
            let p = j.path[(n * 61 + 40).min(j.path.len() - 1)];
            j.event(k.t, p.x, p.y, What::Kill, format!("You killed {}", w.name_of(k.id, k.sp)));
            j.slain.push((k, 0.0));
        }
        j.event(w.time, at.0, at.1, if s.end == Some(End::Extracted) { What::Out } else { What::Died }, s.fate.clone());
        w.spy = Some(s);
        w.step(DT);
        j.bury(w, 0.0);
        j.follow(w);
        j.last = Some(Last { t: w.time, x: at.0, y: at.1, look_t: 0.0, health: 0.0, hurt: 0.0, dodged: 0.0, shards: 0, asleep: None, called: true, ended: true });
        j
    }

    /// Who is after him, and who goes by.
    fn look(&mut self, w: &World, s: &Spy, gone: f32) {
        let t = w.time;
        let mut any = false;
        for q in w.creatures.iter().filter(|q| q.alive && q.id != s.id) {
            let hunts = q.target_id == Some(s.id) || q.irate_at == Some(s.id);
            let d = dist(q.x, q.y, s.x, s.y);
            if hunts {
                any = true;
                match self.after.iter_mut().find(|h| h.id == q.id) {
                    Some(h) => (h.near, h.last) = (h.near.min(d), t),
                    None => {
                        self.hunts += 1;
                        self.after.push(Hunter { id: q.id, sp: q.sp as u8, near: d, last: t });
                    }
                }
                if !self.hunters.contains(&q.id) {
                    self.hunters.push(q.id);
                }
            } else if d < CLOSE && q.is_carn() && !self.passed.contains(&q.id) {
                self.passed.push(q.id);
            }
        }
        self.hunted += if any { gone } else { 0.0 };
        let (off, on): (Vec<Hunter>, Vec<Hunter>) = std::mem::take(&mut self.after).into_iter().partition(|h| t - h.last > GAVE_UP);
        self.after = on;
        for h in off {
            if self.nearest.map_or(true, |n| h.near < n.1) {
                self.nearest = Some((h.sp, h.near));
            }
        }
    }

    /// Writes down the lives of those he has killed, once their stories know of it.
    fn bury(&mut self, w: &World, dt: f32) {
        let mut wait = Vec::new();
        for (k, age) in std::mem::take(&mut self.slain) {
            let told = w.stories.lives.get(&k.id).map_or(false, |l| l.end.is_some());
            if !told && age < 3.0 {
                wait.push((k, age + dt));
                continue;
            }
            let mut o = w.obituary(k.id).unwrap_or_default();
            let d = k.d / METRE;
            let how = format!("You killed it {}{}.", with(k.how), if d < 3.0 { String::new() } else { format!(" from {d:.0} metres") });
            // (what he did to it before that belongs to its story)
            if let Some(i) = self.hurt.iter().position(|h| h.id == k.id) {
                weave(&mut o.lines, &self.hurt.remove(i).blows);
            }
            self.spite.retain(|h| h.id != k.id);
            self.killed.push(Killed { sp: k.sp as u8, name: w.name_of(k.id, k.sp), sort: o.sort, how, life: o.life, left: o.left, lines: o.lines });
        }
        self.slain = wait;
    }

    /// He has hurt an animal, and it lives.
    fn harm(&mut self, w: &World, k: Slain) {
        let i = self.hurt.iter().position(|h| h.id == k.id).unwrap_or_else(|| {
            let told = Killed { sp: k.sp as u8, name: w.name_of(k.id, k.sp), sort: String::new(), how: String::new(), life: String::new(), left: String::new(), lines: Vec::new() };
            self.hurt.push(Hurt { id: k.id, blows: Vec::new(), dead: false, told });
            self.hurt.len() - 1
        });
        let blows = &mut self.hurt[i].blows;
        match blows.last_mut() {
            Some(b) if k.how == "smoke" && b.how == "smoke" && k.t - b.t < SMOKED => b.lost += k.lost,
            _ => blows.push(Blow { t: k.t, how: k.how.into(), d: k.d, lost: k.lost }),
        }
        self.fates_t = FATES;
    }

    /// What has become of those he hurt, as far as the island knows by now.
    pub(super) fn follow(&mut self, w: &World) {
        self.fates_t = 0.0;
        let metal = w.killer_files();
        if !metal.is_empty() {
            self.metal = metal.into_iter().map(|(name, alive, say, lines)| {
                let mut say = say.into_iter();
                let mut next = || say.next().unwrap_or_default();
                let told = Killed { sp: DEINO as u8, name, sort: String::new(), how: next(), life: next(), left: next(), lines };
                Hurt { id: 0, blows: Vec::new(), dead: !alive, told }
            }).collect();
        }
        for id in w.raged() {
            if let Some(l) = w.stories.lives.get(&id).filter(|_| !self.spite.iter().any(|h| h.id == id) && !self.slain.iter().any(|k| k.0.id == id)) {
                if l.end.is_some_and(|e| e.by_spy()) {
                    continue; // (among those he killed)
                }
                let told = Killed { sp: l.sp, name: w.name_of(id, l.sp as usize), sort: String::new(), how: String::new(), life: String::new(), left: String::new(), lines: Vec::new() };
                self.spite.push(Hurt { id, blows: Vec::new(), dead: false, told });
            }
        }
        // (what he did to those is known from the others)
        for h in &mut self.spite {
            if let Some(q) = self.hurt.iter().find(|q| q.id == h.id) {
                h.blows = q.blows.clone();
            }
        }
        for (h, raged) in self.hurt.iter_mut().map(|h| (h, false)).chain(self.spite.iter_mut().map(|h| (h, true))).filter(|h| !h.0.dead) {
            if self.slain.iter().any(|k| k.0.id == h.id) {
                continue;
            }
            let n = h.blows.len();
            let hit = if n == 0 { String::new() } else { format!("ou hurt it {}", match n { 1 => "once".into(), 2 => "twice".into(), n => format!("{n} times") }) };
            let (did, last) = if raged {
                (format!("It went into a rage when you got away from it{}", if n > 0 { format!(", and y{hit}") } else { String::new() }), w.stories.lives.get(&h.id).and_then(|l| l.raged_at()))
            } else {
                (format!("Y{hit}"), None)
            };
            let last = last.unwrap_or_else(|| h.blows.last().map_or(0.0, |b| b.t));
            let end = w.stories.lives.get(&h.id).and_then(|l| l.end).map(|e| e.t);
            let q = w.get(h.id);
            if q.is_none() && end.is_none() && w.stories.lives.contains_key(&h.id) {
                continue; // (its story hears of its death in a moment)
            }
            h.dead = q.is_none();
            h.told.how = match (q, end) {
                (Some(q), _) => format!("{did}. It is alive, with {:.0}% of its health.", (q.health / q.max_health() * 100.0).clamp(1.0, 100.0)),
                (None, Some(t)) => format!("{did}. It died {} later.", match (((t - last) / DAY_SECONDS * 1440.0) as u32, hours(t - last)) { (0 | 1, _) => "a minute".into(), (m, _) if m < 60 => format!("{m} minutes"), (_, h) => h }),
                (None, None) => format!("{did}. It is dead, and nobody saw how."),
            };
            if let Some(mut o) = w.obituary(h.id) {
                weave(&mut o.lines, &h.blows);
                h.told = Killed { sp: h.told.sp, name: w.name_of(h.id, h.told.sp as usize), sort: o.sort, how: std::mem::take(&mut h.told.how), life: o.life, left: if h.dead { o.left } else { String::new() }, lines: o.lines };
            }
        }
    }

    /// What the run came to, for the end screen.
    fn sums(&self, w: &World, s: &Spy) -> Vec<(&'static str, String)> {
        let of = |v: f32| if self.awake > 0.0 { format!("{:.0}% of the time awake", v / self.awake * 100.0) } else { "none".into() };
        let count = |n: usize, one: &str, many: &str| if n == 0 { "none".into() } else { format!("{n} {}", if n == 1 { one } else { many }) };
        let end = self.events.iter().rev().find(|e| matches!(e.what, What::Out | What::Died)).map_or(w.time, |e| e.t);
        let passed = self.passed.iter().filter(|id| !self.hunters.contains(id)).count();
        let mut rows = vec![
            if let Some(t) = s.tale() { ("Glowing eggs", format!("{} of {}, from {} nest{}{}", t.got.min(t.contract), t.contract, t.taken.len(), if t.taken.len() == 1 { "" } else { "s" }, if s.end == Some(End::Extracted) { "" } else { ", lost" })) } else { ("Data shards", if s.end == Some(End::Extracted) { format!("all {SHARDS} brought out") } else if s.secured.is_empty() { "none found".into() } else { format!("{} of {SHARDS}, lost with you", s.secured.len()) }) },
            ("On the island", hours(end - s.landed)),
            ("Playing time", clock(self.played)),
            ("Ground covered", format!("{:.1} km", self.went / METRE / 1000.0)),
            ("Hunted", if self.hunts == 0 { "never".into() } else { format!("{}, {}", if self.hunts == 1 { "once".into() } else { format!("{} times", self.hunts) }, clock(self.hunted)) }),
            ("Closest you got away from", self.nearest.map_or("nothing".into(), |n| format!("{}, {:.0} m", SPECIES[n.0 as usize].name, n.1 / METRE))),
            ("Passed close by", count(passed, "meat-eater", "meat-eaters")),
            ("Wounds", if self.wounds == 0 { "none".into() } else { format!("{}, {:.0} health lost", self.wounds, self.lost) }),
            ("Bites rolled clear of", count(self.rolled as usize, "", "").trim().into()),
            ("Shots fired", s.shots.to_string()),
            ("Animals killed", s.kills.to_string()),
            ("Animals hurt, not killed", self.hurt.len().to_string()),
            ("In a rage at you", if w.raged().is_empty() { "none".into() } else { w.raged().len().to_string() }),
            ("Indoors", of(self.indoors)),
            ("Crouched or lying", of(self.low)),
            ("Up trees", of(self.aloft)),
            ("Slept", if self.asleep > 0.0 { hours(self.asleep) } else { "not at all".into() }),
        ];
        if let Some((have, all)) = s.tale().map(|t| t.blood_count()).filter(|f| f.1 > 0) {
            rows.insert(1, ("Blood", format!("{have} of {all} samples")));
        }
        // (what the hunter killers came to, before what he did to the animals)
        rows.splice(7..7, w.killer_sums());
        rows
    }
}

/// How many shards or eggs he has.
fn finds(s: &Spy) -> usize {
    s.secured.len() + s.tale().map_or(0, |t| t.taken.len())
}

/// Puts what he did to an animal among the moments of its life.
fn weave(lines: &mut Vec<(f32, String)>, blows: &[Blow]) {
    lines.extend(blows.iter().map(|b| (b.t, b.say())));
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
}

/// A stretch of the island's time: "2 days 5 h", "7 h".
fn hours(t: f32) -> String {
    let h = (t / DAY_SECONDS * 24.0).round() as u32;
    match (h / 24, h % 24) {
        (0, 0) => "less than an hour".into(),
        (0, h) => format!("{h} h"),
        (d, h) => format!("{d} day{}{}", if d == 1 { "" } else { "s" }, if h > 0 { format!(" {h} h") } else { String::new() }),
    }
}

/// Seconds of play: "1 h 15 min", "3 min 20 s".
fn clock(t: f32) -> String {
    let t = t as u32;
    if t >= 3600 { format!("{} h {} min", t / 3600, t / 60 % 60) } else if t >= 60 { format!("{} min {} s", t / 60, t % 60) } else { format!("{t} s") }
}

/// Where the end screen is: which page (0 his path, 1 those he killed, 2 those he hurt, 3 those in a rage at him, 4 the hunter killers), which animal and how far down its story.
#[derive(Default)]
pub struct Page {
    tab: usize,
    which: usize,
    down: f32,
    /// The run is written down, to be opened again.
    filed: bool,
    /// A button that would lose the island he is watching has been pressed once.
    sure: Option<usize>,
}

impl Page {
    pub fn showing(tab: usize) -> Page {
        Page { tab, ..Page::default() }
    }
}

/// What the map shows of an island besides the land: its roads, its settlements (place, name, size of the mark) and the dock.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Lay {
    pub roads: Vec<Vec<(f32, f32)>>,
    pub places: Vec<(f32, f32, String, f32)>,
    pub dock: Option<(f32, f32)>,
}

impl Lay {
    pub fn of(w: &World) -> Lay {
        let mark = |s: Site| match s {
            Site::Port => ("Port", 8.0),
            Site::Town => ("Town", 8.0),
            Site::Airport => ("Airport", 6.5),
            Site::Village => ("", 5.0),
            Site::Outpost => ("", 3.5),
        };
        let (roads, places) = w.nav.as_ref().map_or(Default::default(), |n| (n.ruins.roads.iter().map(|r| r.pts.clone()).collect(), n.ruins.settlements.iter().map(|s| (s.x, s.y, mark(s.site).0.to_string(), mark(s.site).1)).collect()));
        Lay { roads, places, dock: w.berth().map(|b| b.0) }
    }
}

/// The end of a run as it is kept, once the island may be gone: how it ended, the numbers and the map.
#[derive(Serialize, Deserialize)]
pub struct Report {
    won: bool,
    head: String,
    rows: Vec<(String, String)>,
    lay: Lay,
    picture: (u16, u16, Vec<u8>),
    /// The map as it is drawn (none: that of the island in the game).
    #[serde(skip)]
    drawn: Option<Texture2D>,
}

/// How wide and tall Jon's painting of a hunter killer is.
const ART: (f32, f32) = (864.0, 1152.0);

/// The painting, to be drawn this wide: read when their page is first opened, and kept by halves as well, or its fine lines would break up in
/// a small window.
pub(super) fn painting(wide: f32) -> Texture2D {
    thread_local!(static ART_BY_HALVES: std::cell::OnceCell<Vec<Texture2D>> = const { std::cell::OnceCell::new() });
    ART_BY_HALVES.with(|p| {
        let all = p.get_or_init(|| {
            let mut now = Image::from_file_with_format(include_bytes!("../assets/sprites/hunter_art.jpg"), Some(ImageFormat::Jpeg)).expect("the painting");
            let mut all = Vec::new();
            loop {
                let t = Texture2D::from_image(&now);
                t.set_filter(FilterMode::Linear);
                all.push(t);
                if all.len() == 3 {
                    return all;
                }
                let (w, h) = (now.width as usize / 2, now.height as usize / 2);
                let from = |x: usize, y: usize, k: usize| now.bytes[(y * now.width as usize + x) * 4 + k] as u16;
                let bytes = (0..w * h * 4).map(|i| { let (x, y, k) = (i / 4 % w * 2, i / 4 / w * 2, i % 4); ((from(x, y, k) + from(x + 1, y, k) + from(x, y + 1, k) + from(x + 1, y + 1, k) + 2) / 4) as u8 }).collect();
                now = Image { bytes, width: w as u16, height: h as u16 };
            }
        });
        // (the smallest that needn't be stretched)
        all.iter().rev().find(|t| t.width() >= wide).unwrap_or(&all[0]).weak_clone()
    })
}

/// Whether there is a last run to look at (it is asked every frame, so it isn't read every time).
static KEPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn last_run() -> bool {
    KEPT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Asked once, at the start.
pub fn look_for_last() {
    KEPT.store(read_slot(LAST_SLOT).map_or(false, |b| b.starts_with(LAST_MAGIC)), std::sync::atomic::Ordering::Relaxed);
}

impl Front {
    /// From The Living Island: the end screen of the last run again, if it can be read.
    pub fn review(game: &mut Game) -> Option<Front> {
        let mut f = Front::new(false);
        f.from_island = true;
        f.open_last(game);
        (f.stage == Stage::Last).then_some(f)
    }

    /// Opens the end screen of the last run.
    pub(super) fn open_last(&mut self, game: &mut Game) {
        let read = read_slot(LAST_SLOT).filter(|b| b.starts_with(LAST_MAGIC)).and_then(|b| {
            let mut b = &b[8..];
            let (r, j, hurt): (Report, Journey, Vec<Hurt>) = bincode::deserialize_from(&mut b).ok()?;
            // (a run from before 26 Dec 2026 ends here)
            let spite = bincode::deserialize_from(&mut b).unwrap_or_default();
            Some((r, j, hurt, spite, bincode::deserialize_from(&mut b).unwrap_or_default()))
        });
        let Some((mut r, journey, hurt, spite, metal)) = read.filter(|q| q.0.picture.2.len() == q.0.picture.0 as usize * q.0.picture.1 as usize * 3) else {
            KEPT.store(false, std::sync::atomic::Ordering::Relaxed);
            self.word = ("The last run was kept by another version of the game and can't be opened.", game.t);
            game.world.push_log(self.word.0.into(), (255, 190, 170));
            return;
        };
        let rgba: Vec<u8> = r.picture.2.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
        let t = Texture2D::from_rgba8(r.picture.0, r.picture.1, &rgba);
        t.set_filter(FilterMode::Linear);
        r.drawn = Some(t);
        self.report = Some(r);
        self.journey = journey;
        (self.journey.hurt, self.journey.spite, self.journey.metal) = (hurt, spite, metal);
        self.end = Page { filed: true, ..Page::default() };
        // (the island has gone on, and with it the animals he hurt)
        if self.from_island && game.spys {
            self.journey.follow(&game.world);
            self.file();
        }
        self.go(Stage::Last);
    }

    /// Writes the end of the run down.
    fn file(&mut self) {
        // (a fight in the testing room isn't a run: it doesn't take the place of the last one)
        let Some(r) = self.report.as_ref().filter(|_| self.room.is_none()) else { return };
        let mut out = LAST_MAGIC.to_vec();
        if self.live && bincode::serialize_into(&mut out, &(r, &self.journey, &self.journey.hurt, &self.journey.spite, &self.journey.metal)).is_ok() && write_slot(LAST_SLOT, &out) {
            KEPT.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.end.filed = true;
    }

    pub(super) fn over_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        self.step(game, &Orders::default(), dt);
        self.draw_island(game);
        let Some(s) = &game.world.spy else { return Next::NewIsland { land: false } };
        let won = s.end == Some(End::Extracted);
        let rows = self.journey.sums(&game.world, s).into_iter().map(|(a, b)| (a.to_string(), b)).collect();
        match &mut self.report {
            Some(r) => r.rows = rows,
            None => self.report = Some(Report { won, head: format!("{} on day {}, {}", s.fate, game.world.day(), clock_text(game.world.time_of_day())), rows, lay: Lay::of(&game.world), picture: game.art.small.clone(), drawn: None }),
        }
        if self.t < if won { 1.2 } else { LIES + 1.2 } {
            self.shade(won);
            self.end = Page { tab: if self.live { 0 } else { self.end.tab }, ..Page::default() };
            return Next::Stay;
        }
        if !self.end.filed && self.t > FILED {
            self.file();
        }
        // it stays until something is chosen
        let mut names = Vec::new();
        let room = self.room.is_some();
        if !won && !room {
            names.push(("The island goes on", KeyCode::Enter));
        }
        names.push((if room { "Again" } else { "Try again on a new island" }, if won || room { KeyCode::Enter } else { KeyCode::F5 }));
        names.push(("Main menu", KeyCode::Escape));
        let picked = self.end_page(game, &names).map(|k| k + (won || room) as usize);
        if picked.is_some() {
            // (as it is now, with the latest of those he hurt)
            self.journey.follow(&game.world);
            self.file();
        }
        match picked {
            Some(0) => {
                // the game is over, but not the island: it goes on in The Living Island
                game.outlive_spy();
                Next::Leave
            }
            Some(1) if room => Next::Room,
            Some(k) => Next::NewIsland { land: k == 1 },
            None => Next::Stay,
        }
    }

    /// The end screen of the last run again, over The Living Island (which stands still) or the choice of modes.
    pub(super) fn last_frame(&mut self, game: &mut Game) -> Next {
        show_mouse(true);
        draw_world(&game.world, &game.art, &game.cam, &game.view, game.t);
        if !self.from_island {
            if self.end_page(game, &[("Back", KeyCode::Escape)]).is_some() {
                self.report = None;
                self.journey = Default::default();
                self.menu();
            }
            return Next::Stay;
        }
        let ask = |k: usize, s: &'static str| if self.end.sure == Some(k) { "Leave this island? Press again" } else { s };
        let names = [("Back to the island", KeyCode::Escape), (ask(1, "Try again on a new island"), KeyCode::F5), (ask(2, "Main menu"), KeyCode::M)];
        match self.end_page(game, &names) {
            Some(0) => Next::Leave,
            // (the island he has been watching is lost, unless it was saved)
            Some(k) if self.end.sure == Some(k) => {
                self.from_island = false;
                Next::NewIsland { land: k == 1 }
            }
            Some(k) => {
                self.end.sure = Some(k);
                Next::Stay
            }
            None => Next::Stay,
        }
    }

    fn shade(&self, won: bool) {
        let a = if self.stage == Stage::Last { 1.0 } else { ((self.t - if won { 0.0 } else { LIES }) / 1.5).clamp(0.0, 1.0) };
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), if won { Color::new(0.02, 0.07, 0.08, 0.86 * a) } else { Color::new(0.10, 0.02, 0.02, 0.84 * a) });
    }

    /// The pages of the end screen, with these buttons under them and the one for the recording. Which was picked.
    fn end_page(&mut self, game: &mut Game, buttons: &[(&'static str, KeyCode)]) -> Option<usize> {
        let (sw, sh) = (screen_width(), screen_height());
        let Some(r) = self.report.take() else { return Some(0) };
        self.shade(r.won);
        mid_text(if r.won { "EXTRACTED" } else { "YOU DIED" }, sw * 0.5, 58.0, 56.0, if r.won { GOLD } else { RED });
        mid_text(&r.head, sw * 0.5, 86.0, 22.0, CREAM);

        // the pages
        let count = |n: usize, what: &str| format!("The {} you {what}", if n == 1 { "animal".into() } else { format!("{n} animals") });
        let (killed, hurt, spite, metal) = (self.journey.killed.len(), self.journey.hurt.len(), self.journey.spite.len(), self.journey.metal.len());
        let tabs: Vec<(usize, String)> = [(0, "Your path".to_string(), 1), (1, count(killed, "killed"), killed), (2, count(hurt, "hurt"), hurt), (3, if spite == 1 { "The animal in a rage at you".into() } else { format!("The {spite} in a rage at you") }, spite), (4, if metal == 1 { "The hunter killer".into() } else { "The hunter killers".into() }, metal)].into_iter().filter(|t| t.2 > 0).map(|t| (t.0, t.1)).collect();
        if !tabs.iter().any(|t| t.0 == self.end.tab) {
            self.end.tab = 0;
        }
        let top = if tabs.len() > 1 {
            let wide = ((sw - 50.0) / tabs.len() as f32 - 10.0).min(280.0);
            let x0 = (sw - tabs.len() as f32 * (wide + 10.0) + 10.0) * 0.5;
            for (k, (tab, name)) in tabs.iter().enumerate() {
                let b = Rect::new(x0 + k as f32 * (wide + 10.0), 100.0, wide, 36.0);
                // (in a small window only the last words fit)
                let brief = ["Your path", "Killed", "Hurt", "In a rage", "Hunters"][*tab];
                let long = format!("{name} [{}]", k + 1);
                self.button(b, &if measure_text(&long, None, 22, 1.0).width > wide - 6.0 { format!("{brief} [{}]", k + 1) } else { long }, GOLD);
                if self.end.tab == *tab {
                    draw_rectangle(b.x, b.y + b.h, b.w, 3.0, GOLD);
                }
                if over(b) && self.click() || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5][k]) {
                    (self.end.tab, self.end.which, self.end.down) = (*tab, 0, 0.0);
                    game.cues.push("ui_click");
                }
            }
            152.0
        } else {
            110.0
        };
        let area = Rect::new(30.0, top, sw - 60.0, sh - 96.0 - top);
        if self.end.tab == 0 {
            self.draw_path(game, &r, area);
        } else {
            let j = std::mem::take(&mut self.journey);
            let list: Vec<(&Killed, &'static str)> = if self.end.tab == 1 { j.killed.iter().map(|q| (q, "")).collect() } else { match self.end.tab { 2 => &j.hurt, 3 => &j.spite, _ => &j.metal }.iter().map(|h| (&h.told, if h.dead { "died" } else { "alive" })).collect() };
            self.draw_lives(game, area, &list);
            self.journey = j;
        }

        // what next
        let mut names = buttons.to_vec();
        if self.track.can_save() {
            names.push(("Save the recording [F9]", KeyCode::F9));
        }
        let wide = ((sw - 60.0) / names.len() as f32 - 12.0).min(300.0);
        let x0 = (sw - names.len() as f32 * (wide + 12.0) + 12.0) * 0.5;
        let mut picked = None;
        for (k, (name, key)) in names.iter().enumerate() {
            let b = Rect::new(x0 + k as f32 * (wide + 12.0), sh - 80.0, wide, 44.0);
            self.button(b, name, GOLD);
            // (not the click that opened it)
            if self.t > 0.25 && (over(b) && self.click() || self.key(*key)) {
                picked = Some(k);
                game.cues.push("ui_click");
            }
        }
        mid_text(self.track.says(), sw * 0.5, sh - 14.0, 17.0, DIM);
        self.report = Some(r);
        if picked == Some(buttons.len()) {
            self.track.save();
            return None;
        }
        picked
    }

    /// The island, his way across it and what happened where, with the run in numbers beside it.
    fn draw_path(&self, game: &Game, r: &Report, area: Rect) {
        let j = &self.journey;
        let side = 440.0f32.min(area.w * 0.42);
        let k = ((area.w - side - 50.0) / WORLD_W).min((area.h - 24.0) / WORLD_H);
        let (w, h) = (WORLD_W * k, WORLD_H * k);
        let (x0, y0) = (area.x + (area.w - w - side - 50.0) * 0.5 + 24.0, area.y + 22.0);
        self.draw_chart(r.drawn.as_ref().unwrap_or(&game.art.terrain), &r.lay, x0, y0, k);
        let at = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
        // (drawn as he went)
        let shown = if self.live && self.stage == Stage::Over { ((self.t - 1.2) / DRAWS).clamp(0.0, 1.0) } else { 1.0 };
        let upto = ((j.path.len() as f32 * shown).ceil() as usize).max(1);
        for back in [true, false] {
            for q in j.path[..upto.min(j.path.len())].windows(2) {
                let (a, b) = (at(q[0].x, q[0].y), at(q[1].x, q[1].y));
                let col = if back { Color::new(0.03, 0.05, 0.05, 0.8) } else if q[1].hunted { RED } else if q[1].swam { CYAN } else { GOLD };
                draw_line(a.x, a.y, b.x, b.y, if back { 5.0 } else { 2.5 }, col);
            }
        }
        let mut near: Option<(f32, Vec2, String)> = None;
        // (the shards and the ends of the path on top)
        let rank = |e: &Event| match e.what {
            What::Slept | What::Called | What::Wound | What::Kill => 0,
            What::Landed | What::Shard(_) => 1,
            What::Out | What::Died => 2,
        };
        for n in 0..3 {
            for e in j.events.iter().filter(|e| e.at <= upto && rank(e) == n) {
                let p = at(e.x, e.y);
                let dot = |r: f32, c: Color| {
                    draw_circle(p.x, p.y, r + 1.5, Color::new(0.03, 0.05, 0.05, 1.0));
                    draw_circle(p.x, p.y, r, c);
                };
                let cross = |c: Color| {
                    for d in [-1.0, 1.0] {
                        draw_line(p.x - 5.0, p.y - 5.0 * d, p.x + 5.0, p.y + 5.0 * d, 5.0, Color::new(0.0, 0.0, 0.0, 0.8));
                        draw_line(p.x - 5.0, p.y - 5.0 * d, p.x + 5.0, p.y + 5.0 * d, 2.5, c);
                    }
                };
                match e.what {
                    What::Landed => dot(5.0, CREAM),
                    What::Shard(n) => {
                        dot(9.0, CYAN);
                        mid_text(&n.to_string(), p.x, p.y + 5.5, 18.0, Color::new(0.03, 0.08, 0.09, 1.0));
                    }
                    What::Kill => cross(Color::new(0.98, 0.62, 0.25, 1.0)),
                    What::Wound => dot(4.0, RED),
                    What::Slept => dot(4.0, Color::new(0.55, 0.62, 0.95, 1.0)),
                    What::Called => dot(4.0, Color::new(0.55, 0.9, 0.55, 1.0)),
                    What::Out => dot(7.0, GOLD),
                    What::Died => {
                        dot(8.0, RED);
                        mid_text("x", p.x, p.y + 5.0, 20.0, CREAM);
                    }
                }
                let d = dist(mouse_position().0, mouse_position().1, p.x, p.y);
                if d < 14.0 && near.as_ref().map_or(true, |n| d <= n.0) {
                    near = Some((d, p, format!("{}: {}", when(e.t), e.say)));
                }
            }
        }
        if let Some((_, p, s)) = near {
            let m = measure_text(&s, None, 18, 1.0).width;
            let x = (p.x - m * 0.5 - 8.0).clamp(4.0, (screen_width() - m - 20.0).max(4.0));
            let y = if p.y - y0 > 50.0 { p.y - 40.0 } else { p.y + 16.0 };
            draw_rectangle(x, y, m + 16.0, 26.0, Color::new(0.03, 0.05, 0.05, 0.94));
            text(&s, x + 8.0, y + 18.0, 18.0, CREAM);
        }
        // the numbers
        let rows = &r.rows;
        let step = ((h - 62.0) / rows.len() as f32).clamp(19.0, 30.0);
        let size = if step < 22.0 { 17.0 } else { 19.0 };
        let x = x0 + w + 30.0;
        for (k, (a, b)) in rows.iter().enumerate() {
            let y = y0 + 14.0 + k as f32 * step;
            text(a, x, y, size, DIM);
            text(b, x + side * 0.52, y, size, CREAM);
        }
        let mut lx = x;
        let y = y0 + 14.0 + rows.len() as f32 * step + 14.0;
        for (name, col) in [("Your path", GOLD), ("Hunted", RED), ("Swimming", CYAN)] {
            draw_line(lx, y - 5.0, lx + 20.0, y - 5.0, 3.0, col);
            text(name, lx + 26.0, y, 17.0, DIM);
            lx += measure_text(name, None, 17, 1.0).width + 46.0;
        }
        text("Crosses are animals you killed. Point at a mark to read it.", x, y + 22.0, 15.0, DIM);
    }

    /// Animals he killed or hurt (each with a word on how it is), and the life of the one that is picked. The hunter killers' page has
    /// Jon's painting of one under the list*, as large as there is room for.
    fn draw_lives(&mut self, game: &mut Game, area: Rect, all: &[(&Killed, &'static str)]) {
        let n = all.len();
        let was = self.end.which;
        if self.key(KeyCode::Down) || self.key(KeyCode::Right) {
            self.end.which = (self.end.which + 1) % n;
        }
        if self.key(KeyCode::Up) || self.key(KeyCode::Left) {
            self.end.which = (self.end.which + n - 1) % n;
        }
        let row = 32.0;
        let mut wide = area.w.min(1060.0);
        let mut list = 300.0f32.min(wide * 0.34);
        let mut art = None;
        if self.end.tab == 4 {
            let under = n as f32 * row + 8.0;
            let w = ((area.h - under) * ART.0 / ART.1).min(area.w * 0.42).min(ART.0);
            if w > 100.0 {
                // (what is written keeps its room)
                (list, wide) = (w.max(240.0f32.min(area.w * 0.42)), area.w.min(1060.0 + (w - 300.0).max(0.0)));
                art = Some((w, under));
            }
        }
        let x = area.x + (area.w - wide) * 0.5;
        if let Some((w, under)) = art {
            let r = Rect::new(x + (list - w) * 0.5, area.y + under, w, w * ART.1 / ART.0);
            draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.25));
            draw_texture_ex(&painting(w), r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.85, 0.75, 0.5, 0.6));
        }
        let fits = ((area.h / row) as usize).max(1);
        // (a long list moves along with the one picked)
        let first = (self.end.which + 1).saturating_sub(fits);
        for (k, (q, state)) in all.iter().enumerate().skip(first).take(fits) {
            let r = Rect::new(x, area.y + (k - first) as f32 * row, list, row - 4.0);
            let on = k == self.end.which;
            draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.24, 0.22, 0.14, 1.0) } else if over(r) { Color::new(0.16, 0.20, 0.18, 1.0) } else { Color::new(0.07, 0.10, 0.09, 0.9) });
            draw_circle(r.x + 15.0, r.y + r.h * 0.5, 6.0, rgb(SPECIES[q.sp as usize].color));
            text(&q.name, r.x + 30.0, r.y + 19.0, 18.0, if on { GOLD } else { CREAM });
            text(state, r.x + r.w - 42.0, r.y + 18.0, 15.0, if *state == "died" { RED } else { DIM });
            if over(r) && self.click() {
                self.end.which = k;
            }
        }
        if self.end.which != was {
            self.end.down = 0.0;
            game.cues.push("ui_click");
        }
        // its life
        let q = all[self.end.which].0;
        let (px, pw) = (x + list + 14.0, wide - list - 14.0);
        panel(px, area.y, pw, area.h);
        let mut lines: Vec<(f32, String, f32, Color)> = Vec::new();
        let mut say = |ind: f32, s: &str, size: f32, col: Color| {
            for l in wrap_px(s, pw - 34.0 - ind, size as u16) {
                lines.push((ind, l, size, col));
            }
        };
        say(0.0, &q.name, 26.0, GOLD);
        for (s, col) in [(&q.sort, DIM), (&q.how, CREAM), (&q.life, CREAM), (&q.left, CREAM)] {
            if !s.is_empty() {
                say(0.0, s, 18.0, col);
                say(0.0, "", 8.0, col);
            }
        }
        if q.lines.is_empty() {
            say(0.0, "Nothing more is known of its life.", 18.0, DIM);
        } else {
            say(0.0, if self.end.tab == 4 { "Its hunt" } else { "Its life" }, 21.0, GOLD);
        }
        for (t, s) in &q.lines {
            say(0.0, &when(*t), 15.0, DIM);
            say(14.0, s, 18.0, CREAM);
        }
        let tall: f32 = lines.iter().map(|l| l.2 + 6.0).sum::<f32>() + 14.0;
        let most = (tall - area.h).max(0.0);
        self.end.down = (self.end.down - mouse_wheel().1.signum() * if mouse_wheel().1 != 0.0 { 60.0 } else { 0.0 }).clamp(0.0, most);
        let mut y = area.y + 8.0 - self.end.down;
        for (ind, s, size, col) in &lines {
            if y >= area.y && y + size + 4.0 <= area.y + area.h {
                text(s, px + 16.0 + ind, y + size, *size, *col);
            }
            y += size + 6.0;
        }
        if most > 0.0 {
            let bar = area.h * area.h / tall;
            draw_rectangle(px + pw - 7.0, area.y + (area.h - bar) * self.end.down / most, 3.0, bar, Color::new(0.85, 0.75, 0.5, 0.7));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An animal he kills has its life written down, the way he went is kept, and the island comes out the same as unwatched.
    #[test]
    fn a_run_is_remembered() {
        let play = |mut j: Option<&mut Journey>| {
            let mut w = World::new(3);
            assert!(w.land_spy());
            for k in 0..600 {
                if k == 200 {
                    // one of the island's animals falls to his rifle
                    let mut s = w.spy.take().unwrap();
                    let c = *w.get(s.id).unwrap();
                    let i = w.creatures.iter().position(|q| q.id != s.id && q.alive && q.is_carn()).unwrap();
                    w.fell(&mut s, &c, i);
                    w.spy = Some(s);
                }
                // (round by the four quarters, so that no wall holds him up for long)
                let go = [(1.0, 0.3), (-0.3, 1.0), (-1.0, -0.3), (0.3, -1.0)][k / 100 % 4];
                w.spy_frame(&Orders { go, ..Default::default() }, 1.0 / 30.0, || false);
                if k == 300 {
                    // and another is hurt
                    let mut s = w.spy.take().unwrap();
                    let c = *w.get(s.id).unwrap();
                    let i = (0..w.creatures.len()).filter(|&i| w.creatures[i].alive && w.creatures[i].id != s.id).max_by(|&a, &b| w.creatures[a].health.total_cmp(&w.creatures[b].health)).unwrap();
                    w.wing(&mut s, &c, i, 40.0);
                    w.spy = Some(s);
                }
                let (slain, struck) = { let s = w.spy.as_mut().unwrap(); (std::mem::take(&mut s.slain), std::mem::take(&mut s.struck)) };
                w.spy.as_mut().unwrap().health = 100.0;
                if let Some(j) = j.as_deref_mut() {
                    j.watch(&w, slain, struck, 1.0 / 30.0);
                }
            }
            (w.creatures.len(), w.creatures.iter().map(|c| c.x as f64 + c.y as f64).sum::<f64>())
        };
        let mut j = Journey::default();
        assert_eq!(play(Some(&mut j)), play(None));
        assert_eq!(j.killed.len(), 1);
        let q = &j.killed[0];
        println!("{} / {} / {} / {} / {} / {:?}", q.name, q.sort, q.how, q.life, q.left, q.lines);
        assert!(q.life.contains("shot by you") && !q.lines.is_empty(), "{} {:?}", q.life, q.lines);
        assert_eq!(j.hurt.len(), 1);
        let h = &j.hurt[0];
        println!("{} / {} / {} / {:?}", h.told.name, h.told.how, h.told.life, h.told.lines);
        assert!(h.told.how.starts_with("You hurt it once. It ") && h.told.lines.iter().any(|l| l.1.starts_with("You hit it with a bullet")), "{} {:?}", h.told.how, h.told.lines);
        assert!(j.path.len() > 5 && j.went > 200.0, "{} {}", j.path.len(), j.went);
        // it goes through his save, and one saved without it still opens
        let b = bincode::serialize(&j).unwrap();
        assert_eq!(bincode::deserialize::<Journey>(&b).unwrap().path.len(), j.path.len());
    }
}
