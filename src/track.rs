// The play tracker of The Spy's Tale. On unless the player switches it off (F8), it writes down where the spy goes, which
// keys are pressed and what happens to him, to be saved to a file after a run and read back with tools/read_track.py.
// (What the player himself is shown of his run is kept apart from it, in src/spy_end.rs.)
//
// It only watches: it changes nothing on the island and draws no random numbers.
//
// The recording is one JSON object a line. Each has `r`, seconds since the recording began, `t`, the island's own clock in
// seconds (it runs faster while he sleeps), and `e`, what it is; the rest depends on that.

use super::*;
use crate::sim::spy::kit::Work;
use crate::sim::spy::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// Seconds between two notes of where he is, and of what he carries.
const EVERY: f32 = 0.5;
const PACK_EVERY: f32 = 10.0;
/// And between two notes of what the hunter killers are about.
const KILLERS_EVERY: f32 = 1.0;
/// Seconds between handing over what has been written.
const HAND_OVER: f32 = 15.0;
/// In the testing room: seconds between two notes of what his hands do and exactly where the two of them are, and how many go in a line.
const HANDS_EVERY: f32 = 0.05;
const HANDS_LINE: usize = 20;
/// How far off an animal is put down as near him.
const NEARBY: f32 = 700.0;
/// An animal that takes him up again within this many seconds never let him go.
const LETS_GO: f32 = 2.0;
/// Seconds the key for marking a moment is told at the start of a run.
const TELLS: f32 = 20.0;

/// The screens over the island.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Screens {
    pub paused: bool,
    /// A transmission is open (the game is paused for it).
    pub reading: bool,
    /// Dr Yang's info pad is (the same).
    pub pad: bool,
    pub map: bool,
    pub craft: bool,
    pub stars: bool,
}

/// The player's hands on the keys and the mouse. Noted in the testing room only (Jon, 28 Dec 2026: "to train an AI of a human commando").
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Hands {
    /// The sum of what is held down: 1 up, 2 down, 4 left, 8 right, 16 sprint, 32 the left button, 64 the right one.
    pub held: u8,
    /// Where on the island the mouse points.
    pub mouse: (f32, f32),
}

/// What there is to know of a frame besides the island.
#[derive(Default)]
pub struct Frame {
    /// Seconds it took, and milliseconds of that in the simulation.
    pub dt: f32,
    pub sim: f32,
    pub screens: Screens,
    /// He is being told to walk.
    pub going: bool,
    pub keys: Vec<String>,
    /// The sounds may be read (without a sound device they pile up).
    pub sounds: bool,
    pub zoom: f32,
    /// The hunter killers' music that is playing.
    pub music: Option<&'static str>,
    /// Only in the testing room.
    pub hands: Option<Hands>,
}

struct Hunter {
    sp: usize,
    since: f32,
    near: f32,
    seen: bool,
    /// When it was last after him.
    last: f32,
}

/// What was last seen of him.
struct Last {
    hp: f32,
    hurt: f32,
    dodged: f32,
    dodge_t: f32,
    shots: u32,
    shards: usize,
    kills: u32,
    notes: Vec<(String, f32)>,
    job: Option<(String, f32)>,
    screens: Screens,
    asleep: bool,
    stirs: bool,
}

/// Writes down one mission after another.
#[derive(Default)]
pub struct Recorder {
    out: String,
    r: f32,
    /// Which mission this is: the island's seed, and when he landed.
    run: Option<(u32, u32)>,
    ended: bool,
    last: Option<Last>,
    hunters: HashMap<u32, Hunter>,
    blows: Vec<u32>,
    /// The hunter killers: when they are next noted, and how many of the things that came of them have been.
    kill_t: f32,
    scenes: usize,
    diary: usize,
    music: Option<&'static str>,
    pos_t: f32,
    pack_t: f32,
    pack: Value,
    prompt: String,
    // since the last note of where he is
    from: (f32, f32),
    frames: u32,
    secs: f32,
    worst: f32,
    sim: f32,
    going: f32,
    /// The hands' notes waiting for their line, when the next is due, and the last one.
    hands: Vec<Value>,
    hands_t: f32,
    hands_at: f32,
    hands_was: Option<[i32; 9]>,
}

fn r1(v: f32) -> f64 {
    (v as f64 * 10.0).round() / 10.0
}

fn job_name(w: Work) -> String {
    match w {
        Work::Make(c) => format!("make {}", c.what().0.to_lowercase()),
        Work::Barricade(..) => "barricade".into(),
        Work::Reinforce(..) => "reinforce".into(),
        Work::Dismantle(..) => "dismantle".into(),
        Work::Bash(..) => "bash a door in".into(),
        Work::Den(_) => "take nest apart".into(),
        w => format!("{w:?}").to_lowercase(),
    }
}

impl Recorder {
    fn put(&mut self, t: f32, e: &str, more: Value) {
        let mut m = Map::new();
        m.insert("r".into(), json!(r1(self.r)));
        m.insert("t".into(), json!(r1(t)));
        m.insert("e".into(), json!(e));
        if let Value::Object(o) = more {
            m.extend(o);
        }
        self.out.push_str(&Value::Object(m).to_string());
        self.out.push('\n');
    }

    /// What the hands do and where the two of them are, 20 times a second: [r in thousandths, held, his x and y in tenths, the mouse from him, his aim in
    /// degrees, the hunter's x and y in tenths and which way it faces in degrees]. One that is like the last but for the time is left out.
    fn notes_hands(&mut self, w: &World, s: &Spy, h: Hands, dt: f32) {
        self.hands_t -= dt;
        if self.hands_t > 0.0 {
            return;
        }
        // (at a steady pace, but without catching up after a long frame)
        self.hands_t = (self.hands_t + HANDS_EVERY).max(0.0);
        let k = w.hunt.as_ref().and_then(|q| q.killers.first()).and_then(|k| w.get(k.id)).filter(|c| c.alive);
        let ten = |v: f32| (v * 10.0).round() as i32;
        let (kx, ky, kh) = k.map_or((0, 0, 0), |c| (ten(c.x), ten(c.y), c.heading.to_degrees().rem_euclid(360.0).round() as i32));
        let now = [h.held as i32, ten(s.x), ten(s.y), (h.mouse.0 - s.x).round() as i32, (h.mouse.1 - s.y).round() as i32, s.aim.to_degrees().rem_euclid(360.0).round() as i32, kx, ky, kh];
        if self.hands_was == Some(now) {
            return;
        }
        self.hands_was = Some(now);
        self.hands_at = w.time;
        let mut v = vec![(self.r as f64 * 1000.0).round() as i64];
        v.extend(now.iter().map(|n| *n as i64));
        if k.is_none() {
            v.truncate(7);
        }
        // (and the commando's, with his health: always ten numbers before them)
        if let Some(q) = w.rival().filter(|q| q.end.is_none()) {
            v.resize(10, 0);
            v.extend([ten(q.x) as i64, ten(q.y) as i64, q.aim.to_degrees().rem_euclid(360.0).round() as i64, q.health.round() as i64]);
        }
        self.hands.push(json!(v));
        if self.hands.len() >= HANDS_LINE {
            self.puts_hands();
        }
    }

    fn puts_hands(&mut self) {
        if !self.hands.is_empty() {
            let all = std::mem::take(&mut self.hands);
            self.put(self.hands_at, "hands", json!({ "all": all }));
        }
    }

    /// What has been written since this was last asked.
    pub fn take(&mut self) -> String {
        self.puts_hands();
        std::mem::take(&mut self.out)
    }

    /// The player wants this moment looked at.
    pub fn mark(&mut self, w: &World) {
        self.put(w.time, "mark", json!({}));
    }

    /// He is off the island's screen: back to the choice of modes, or the tracker was switched off.
    pub fn leave(&mut self, w: &World, why: &str) {
        self.puts_hands();
        if self.run.take().is_some() && !self.ended {
            self.put(w.time, "leave", json!({ "why": why }));
        }
        self.last = None;
    }

    fn begin(&mut self, w: &World, s: &Spy, run: (u32, u32), room: bool) {
        self.puts_hands();
        (self.hands_t, self.hands_was) = (0.0, None);
        self.run = Some(run);
        self.ended = false;
        self.hunters.clear();
        self.blows.clear();
        self.pack = Value::Null;
        self.prompt.clear();
        (self.pos_t, self.pack_t, self.kill_t) = (0.0, 0.0, 0.0);
        (self.scenes, self.diary) = w.hunt.as_ref().map_or((0, 0), |h| (h.tally.scenes.len(), h.diary.count()));
        self.from = (s.x, s.y);
        self.last = None;
        let sites: Vec<Value> = w.nav.as_ref().map_or(Vec::new(), |n| n.ruins.settlements.iter().map(|q| json!([format!("{:?}", q.site), r1(q.x), r1(q.y), r1(q.hw.max(q.hh))])).collect());
        let place = |p: Option<(f32, f32)>| p.map(|p| json!([r1(p.0), r1(p.1)]));
        self.put(w.time, "start", json!({
            "v": 1, "seed": w.terrain.seed, "day": w.day(), "hour": r1(w.time_of_day() * 24.0), "since_landing": r1(w.time - s.landed),
            "at": [r1(s.x), r1(s.y)], "island": [WORLD_W, WORLD_H], "day_seconds": DAY_SECONDS, "browser": cfg!(target_arch = "wasm32"), "room": room, "foes": room.then(|| format!("{:?}", crate::sim::spy::test_room::foes())),
            "shard": [r1(s.shard.x), r1(s.shard.y)], "shard_taken": s.shard.taken, "shards": s.secured.len(), "contract": s.tale().map(|t| t.contract),
            "dock": place(w.pickup_at(s, false)), "hilltop": place(w.pickup_at(s, true)), "sites": sites,
        }));
    }

    /// One frame with him on the island, after it was played.
    pub fn watch(&mut self, w: &World, f: &Frame) {
        self.r += f.dt;
        let Some(s) = &w.spy else { return };
        let run = (w.terrain.seed, s.landed.to_bits());
        if self.run != Some(run) {
            if s.end.is_some() {
                return;
            }
            self.begin(w, s, run, f.hands.is_some());
        }
        if self.ended {
            return;
        }
        let t = w.time;
        let last = self.last.take().unwrap_or_else(|| Last { hp: s.health, hurt: s.hurt, dodged: s.dodged, dodge_t: s.dodge_t, shots: s.shots, shards: s.secured.len(), kills: s.kills, notes: Vec::new(), job: None, screens: Screens::default(), asleep: s.kit.asleep, stirs: s.kit.stir.on() });

        // the player's hands
        if let Some(h) = f.hands.filter(|_| !f.screens.paused) {
            self.notes_hands(w, s, h, f.dt);
        }
        for k in &f.keys {
            self.put(t, "key", json!({ "k": k }));
        }
        for (name, was, is) in [("pause", last.screens.paused, f.screens.paused), ("transmission", last.screens.reading, f.screens.reading), ("info pad", last.screens.pad, f.screens.pad), ("map", last.screens.map, f.screens.map), ("craft", last.screens.craft, f.screens.craft), ("stars", last.screens.stars, f.screens.stars)] {
            if was != is {
                self.put(t, "screen", json!({ "what": name, "on": is }));
            }
        }
        let prompt = if f.screens.paused || s.kit.asleep { String::new() } else { w.spy_prompt().unwrap_or_default() };
        if prompt != self.prompt {
            self.put(t, "prompt", json!({ "text": prompt }));
            self.prompt = prompt;
        }

        // what the game told him, and what was to be heard of him
        for n in &s.notes {
            // (the same words again are new if they are younger than they were)
            if !last.notes.iter().any(|o| o.0 == n.0 && o.1 <= n.1) {
                self.put(t, "note", json!({ "text": n.0 }));
            }
        }
        if f.sounds {
            let mut names: Vec<&str> = s.cues.iter().map(|c| c.name).filter(|n| !n.starts_with("spy_step") && *n != "locator_ping").collect();
            names.dedup();
            if !names.is_empty() {
                self.put(t, "sound", json!({ "names": names }));
            }
        }

        // who is after him
        let mut after = Vec::new();
        let mut close: Option<(f32, usize, bool)> = None;
        for q in w.creatures.iter().filter(|q| q.alive && q.id != s.id) {
            let hunts = q.target_id == Some(s.id) || q.irate_at == Some(s.id);
            let d = dist(q.x, q.y, s.x, s.y);
            if hunts {
                after.push((q.id, q.sp, d, s.recalls(q.id, t), format!("{:?}", q.state)));
            }
            if d < NEARBY && (hunts || q.is_carn()) && close.map_or(true, |c| d < c.0) {
                close = Some((d, q.sp, hunts));
            }
        }
        for (id, sp, d, seen, state) in &after {
            if let Some(h) = self.hunters.get_mut(id) {
                h.near = h.near.min(*d);
                h.last = t;
                if *seen && !h.seen {
                    h.seen = true;
                    let late = t - h.since;
                    self.put(t, "hunter_seen", json!({ "id": id, "sp": SPECIES[*sp].name, "d": r1(*d), "after": r1(late) }));
                }
            } else {
                self.hunters.insert(*id, Hunter { sp: *sp, since: t, near: *d, seen: *seen, last: t });
                self.put(t, "hunter", json!({ "id": id, "sp": SPECIES[*sp].name, "d": r1(*d), "seen": seen, "state": state }));
            }
        }
        let mut gone: Vec<u32> = self.hunters.iter().filter(|(id, h)| t - h.last > LETS_GO || !w.get(**id).map_or(false, |q| q.alive)).map(|h| *h.0).collect();
        gone.sort_unstable();
        for id in gone {
            let h = self.hunters.remove(&id).unwrap();
            let q = w.get(id);
            let dead = q.map_or(true, |q| !q.alive);
            let d = q.map(|q| r1(dist(q.x, q.y, s.x, s.y)));
            self.put(t, "hunter_off", json!({ "id": id, "sp": SPECIES[h.sp].name, "secs": r1(h.last - h.since), "nearest": r1(h.near), "d": d, "seen": h.seen, "dead": dead }));
        }

        if f.music != self.music {
            self.music = f.music;
            self.put(t, "music", json!({ "now": f.music }));
        }

        // the hunter killers: where each is, what it is about, and whether it has him in sight
        if let Some(h) = &w.hunt {
            for (at, what) in h.tally.scenes.iter().skip(self.scenes) {
                self.put(*at, "scene", json!({ "what": what }));
            }
            self.scenes = h.tally.scenes.len();
            // (and what each of them has sensed, decided and done: killer_file.rs)
            for q in h.diary.since(self.diary) {
                self.put(q.t, "hk", json!({ "id": q.id, "what": q.what, "say": q.say, "x": r1(q.at.0), "y": r1(q.at.1), "d": r1(q.d) }));
            }
            self.diary = h.diary.count();
            self.kill_t -= f.dt;
            if self.kill_t <= 0.0 && !f.screens.paused {
                self.kill_t = KILLERS_EVERY;
                let all: Vec<Value> = h.killers.iter().filter_map(|k| w.get(k.id).map(|c| (k, c))).filter(|(_, c)| c.alive).map(|(k, c)| {
                    let plan = format!("{:?}", k.plan);
                    json!({ "id": k.id, "x": r1(c.x), "y": r1(c.y), "hp": r1(c.health), "plan": plan.split('(').next(), "sees": k.sees, "aims": k.arms.beam.is_some(), "keeps_off": t < k.lull, "notice": r1(k.notice), "tired": r1(k.tired()), "knows": k.lead.map(|l| json!([l.what.words(), r1(t - l.at), r1(l.x), r1(l.y)])), "d": r1(dist(c.x, c.y, s.x, s.y)) })
                }).collect();
                self.put(t, "killers", json!({ "all": all }));
            }
        }

        // blows, dodges and wounds
        for k in &s.strikes {
            if !self.blows.contains(&k.0) {
                if let Some(q) = w.get(k.0) {
                    self.put(t, "blow", json!({ "id": k.0, "sp": SPECIES[q.sp].name, "seen": s.recalls(k.0, t) }));
                }
            }
        }
        self.blows = s.strikes.iter().map(|k| k.0).collect();
        if s.dodge_t > last.dodge_t {
            self.put(t, "dodge", json!({ "blow_coming": !s.strikes.is_empty() }));
        }
        if s.dodged < last.dodged {
            self.put(t, "dodged", json!({}));
        }
        if s.hurt < last.hurt && s.health < last.hp {
            self.put(t, "hurt", json!({ "lost": r1(last.hp - s.health), "hp": r1(s.health), "by": s.by }));
        }
        if s.secured.len() > last.shards {
            self.put(t, "shard", json!({ "n": s.secured.len(), "next": (!s.shard.taken).then(|| [r1(s.shard.x), r1(s.shard.y)]) }));
        }
        if s.shots > last.shots {
            self.put(t, "shot", json!({ "n": s.shots - last.shots, "gun": format!("{:?}", s.tool), "aimed": s.aiming, "fanned": s.fanning, "nearest": close.map(|c| r1(c.0)) }));
        }
        if s.kills > last.kills {
            self.put(t, "kill", json!({ "n": s.kills - last.kills }));
        }
        let job = s.kit.job.map(|j| (job_name(j.work), j.left));
        match (&last.job, &job) {
            (None, Some(j)) => self.put(t, "job", json!({ "what": j.0 })),
            // (what had hardly anything left to do was finished)
            (Some(j), None) => self.put(t, "job_end", json!({ "what": j.0, "done": j.1 < 0.2 })),
            (Some(a), Some(b)) if a.0 != b.0 => self.put(t, "job", json!({ "what": b.0 })),
            _ => {}
        }
        if s.kit.asleep != last.asleep {
            self.put(t, if s.kit.asleep { "sleep" } else { "wake" }, json!({ "owed": r1(s.kit.owed) }));
        }
        if s.kit.stir.on() && !last.stirs {
            self.put(t, "stirred", json!({}));
        }

        // where he is, and how the game runs
        self.frames += 1;
        self.secs += f.dt;
        self.worst = self.worst.max(f.dt);
        self.sim += f.sim;
        self.going += if f.going { f.dt } else { 0.0 };
        self.pos_t -= f.dt;
        if self.pos_t <= 0.0 && !f.screens.paused {
            self.pos_t = EVERY;
            let how = if s.kit.asleep {
                "asleep"
            } else if s.kit.up.is_some() {
                "tree"
            } else if s.swimming {
                "swim"
            } else if s.sprinting {
                "sprint"
            } else {
                match s.stance {
                    Stance::Prone => "prone",
                    Stance::Crouched => "crouch",
                    Stance::Standing if s.moving => "walk",
                    Stance::Standing => "stand",
                }
            };
            let room = w.nav.as_ref().and_then(|n| n.room_at(s.x, s.y));
            let secs = self.secs.max(1e-3);
            let v = json!({
                "x": r1(s.x), "y": r1(s.y), "aim": r1(s.aim.to_degrees()), "how": how, "hp": r1(s.health), "wind": r1(s.stamina),
                "tool": format!("{:?}", s.tool), "room": room.map(|r| json!([r.0, r.1])),
                "went": r1(dist(s.x, s.y, self.from.0, self.from.1)), "going": r1(self.going / secs),
                "hunters": after.len(), "near": close.map(|c| json!([SPECIES[c.1].name, r1(c.0), c.2])),
                "hour": r1(w.time_of_day() * 24.0), "sight": r1(w.spy_sight()), "zoom": r1(f.zoom),
                "fps": r1(self.frames as f32 / secs), "worst_ms": r1(self.worst * 1000.0), "sim_ms": r1(self.sim / self.frames as f32),
            });
            self.put(t, "pos", v);
            self.from = (s.x, s.y);
            (self.frames, self.secs, self.worst, self.sim, self.going) = (0, 0.0, 0.0, 0.0, 0.0);
        }
        self.pack_t -= f.dt;
        if self.pack_t <= 0.0 {
            self.pack_t = PACK_EVERY;
            let k = &s.kit;
            let v = json!({
                "food": (k.food as f64 * 100.0).round() / 100.0, "water": (k.wet as f64 * 100.0).round() / 100.0, "owed": r1(k.owed), "ill": k.ill > 0.0, "bleeding": s.bleeding > 0.0,
                "revolver": [s.loaded[0], s.spare[0]], "rifle": [s.loaded[1], s.spare[1]], "bandages": s.bandages, "rations": k.rations, "raw": k.raw,
                "flask": k.flask, "dirty": k.dirty, "twigs": k.twigs, "stones": k.stones, "herbs": k.herbs, "bow": k.bow, "arrows": k.arrows, "smoke": k.smoke_ready() as u8,
                "lamp": (k.lamp as f64 * 100.0).round() / 100.0, "lamp_on": k.lamp_on, "batteries": k.spare, "rooms_scanned": s.scanned.len(),
            });
            if v != self.pack {
                self.put(t, "pack", v.clone());
                self.pack = v;
            }
        }
        if let Some(end) = s.end {
            self.ended = true;
            self.puts_hands();
            // (and the file kept on each: killer_file.rs)
            for (name, alive, say, lines) in w.killer_files() {
                self.put(t, "hk_file", json!({ "name": name, "alive": alive, "say": say, "lines": lines.iter().map(|l| json!([r1(l.0), l.1])).collect::<Vec<_>>() }));
            }
            if let Some(h) = &w.hunt {
                let y = &h.tally;
                self.put(t, "hunt", json!({
                    "killers": h.killers.len(), "first": y.first.map(|v| r1(v - s.landed)), "met": y.met, "in_sight": r1(y.watched), "pulses": y.pulses, "hits": y.pulse_hits, "bites": y.bites,
                    "harm": r1(y.harm), "broke_off": y.broke_off, "lost_him": y.lost, "grenades": y.grenades, "flares": y.flares, "traps": y.traps, "zapped": y.zapped, "cams": y.cams, "cams_off": y.cams_off, "died": y.died,
                }));
            }
            self.put(t, "end", json!({ "how": format!("{end:?}"), "fate": s.fate, "secs": r1(t - s.landed), "shots": s.shots, "kills": s.kills, "shard": s.shard.taken, "shards": s.secured.len(), "eggs": s.tale().map(|t| t.got), "blood": s.tale().map(|t| t.blood.iter().map(|f| json!([f.sp, r1(f.t - s.landed)])).collect::<Vec<_>>()) }));
        }
        self.last = Some(Last { hp: s.health, hurt: s.hurt, dodged: s.dodged, dodge_t: s.dodge_t, shots: s.shots, shards: s.secured.len(), kills: s.kills, notes: s.notes.clone(), job, screens: f.screens, asleep: s.kit.asleep, stirs: s.kit.stir.on() });
    }
}

// ---------------------------------------------------------------- the switch, on screen

/// What the front of the game shows just now.
#[derive(Clone, Copy, PartialEq)]
pub enum At {
    /// The start or the end screen: the switch is shown.
    Menu,
    Play,
    Over,
    Elsewhere,
}

pub struct Tracker {
    on: bool,
    rec: Recorder,
    hand_t: f32,
    /// Something to say of it, and for how much longer.
    word: (&'static str, f32),
    /// For how long the key for marking has been shown.
    told: f32,
    /// Milliseconds the last step of the simulation took.
    pub sim: f32,
    /// The hunter killers' music that is playing.
    pub music: Option<&'static str>,
}

const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const PALE: Color = Color::new(0.85, 0.83, 0.74, 1.0);
const DOT: Color = Color::new(0.90, 0.30, 0.24, 1.0);

/// A button; whether it was clicked.
fn pressed(r: Rect, label: &str) -> bool {
    let hot = r.contains(mouse_position().into());
    draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.09, 0.13, 0.12, 1.0) });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.45) });
    let m = measure_text(label, None, 17, 1.0);
    text(label, r.x + (r.w - m.width) * 0.5, r.y + r.h * 0.5 + 5.0, 17.0, if hot { GOLD } else { PALE });
    hot && is_mouse_button_pressed(MouseButton::Left)
}

/// What was pressed this frame, but for walking and sprinting, which show in where he goes.
fn presses() -> Vec<String> {
    use KeyCode::*;
    let mut v: Vec<String> = get_keys_pressed().into_iter().filter(|k| !matches!(k, W | A | S | D | Up | Down | Left | Right | LeftShift | RightShift | F8 | F9)).map(|k| format!("{k:?}")).collect();
    v.sort();
    for (b, name) in [(MouseButton::Left, "MouseLeft"), (MouseButton::Right, "MouseRight"), (MouseButton::Middle, "MouseMiddle")] {
        if is_mouse_button_pressed(b) {
            v.push(name.into());
        }
    }
    v
}

/// What is held down now.
fn held() -> u8 {
    use KeyCode::*;
    let keys = [[W, Up], [S, Down], [A, Left], [D, Right], [LeftShift, RightShift]].iter().enumerate().map(|(n, k)| (is_key_down(k[0]) || is_key_down(k[1])) as u8 * (1 << n)).sum::<u8>();
    keys + is_mouse_button_down(MouseButton::Left) as u8 * 32 + is_mouse_button_down(MouseButton::Right) as u8 * 64
}

impl Tracker {
    pub fn new() -> Tracker {
        Tracker { on: read_slot(TRACK_SLOT).map_or(true, |b| b != b"off"), rec: Recorder::default(), music: None, hand_t: 0.0, word: ("", 0.0), told: 0.0, sim: 0.0 }
    }

    fn switch(&mut self, w: &World, on: bool) {
        if !on {
            self.rec.leave(w, "tracker off");
            self.hand_over();
        }
        self.on = on;
        write_slot(TRACK_SLOT, if on { b"on" } else { b"off" });
    }

    /// Whether there is a recording to be saved to a file (on a computer it is one already).
    pub fn can_save(&self) -> bool {
        self.on && kept()
    }

    pub fn save(&mut self) {
        self.hand_over();
        track_file();
    }

    /// What there is to say of it on the end screen.
    pub fn says(&self) -> &'static str {
        if self.word.1 > 0.0 {
            self.word.0
        } else if self.on && !cfg!(target_arch = "wasm32") {
            "The recording of this run is beside the game: isla_spy_track.jsonl"
        } else {
            ""
        }
    }

    /// Passes on what has been written down so far.
    pub fn hand_over(&mut self) {
        self.hand_t = 0.0;
        let s = self.rec.take();
        if !s.is_empty() {
            track_out(&s);
        }
    }

    /// (`room`: where the mouse points on the island, in the testing room, where the hands are noted too.)
    /// Every frame of the mode, once the rest of it is drawn. `live`: somebody is at the keys (it isn't a picture). `tips`:
    /// what became of the tips since the last frame.
    pub fn frame(&mut self, w: &World, at: At, screens: Screens, zoom: f32, sounds: bool, live: bool, room: Option<(f32, f32)>, tips: &[(&'static str, usize, &'static str)]) {
        let dt = get_frame_time();
        if at == At::Elsewhere {
            return;
        }
        // (the end screen has buttons of its own)
        let panel_up = at == At::Menu || screens.paused;
        if self.on && live {
            if at == At::Menu {
                self.rec.leave(w, "to the menu");
            } else {
                let going = !screens.paused && [KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D, KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right].into_iter().any(is_key_down);
                for t in tips {
                    self.rec.put(w.time, "tip", json!({ "id": t.0, "step": t.1, "what": t.2 }));
                }
                let over = self.rec.ended;
                self.rec.watch(w, &Frame { dt, sim: self.sim, screens, going, keys: presses(), sounds, zoom, music: self.music, hands: room.map(|mouse| Hands { held: held(), mouse }) });
                if self.rec.ended && !over {
                    self.hand_over();
                }
            }
            self.hand_t += dt;
            if self.hand_t > HAND_OVER || page_leaving() || at == At::Menu {
                self.hand_over();
            }
        }
        self.word.1 -= dt;
        match track_said() {
            1 => self.word = ("The recording is saved to a file.", 8.0),
            2 => self.word = ("The file wasn't saved.", 8.0),
            _ => {}
        }
        if screens.reading || screens.pad {
            return; // (its page has the whole screen)
        }
        let sw = screen_width();
        let key = live && is_key_pressed(KeyCode::F8);
        if !panel_up {
            if at == At::Over {
                return;
            }
            if key && !self.on {
                self.switch(w, true);
                self.word = ("Play tracker on", 3.0);
            } else if key {
                self.rec.mark(w);
                self.hand_over();
                self.word = ("Moment marked", 2.0);
            }
            // (right of the Poacher's count of blood samples, while that shows)
            let along = if w.spy.as_ref().and_then(|s| s.tale()).map_or(false, |t| t.counts_blood()) { 140.0 } else { 0.0 };
            if self.on && self.word.1 <= 0.0 && self.told > TELLS {
                // (after that only the light)
                draw_circle(282.0 + along, 28.0, 4.0, Color { a: 0.7, ..DOT });
            } else if self.on {
                self.told += dt;
                let s = if self.word.1 > 0.0 { self.word.0 } else { "Recording. F8 marks a moment" };
                let m = measure_text(s, None, 16, 1.0);
                // (beside the clock)
                let x = 294.0 + along;
                draw_rectangle(x - 22.0, 16.0, m.width + 34.0, 24.0, Color::new(0.04, 0.07, 0.07, 0.6));
                draw_circle(x - 9.0, 28.0, 5.0, DOT);
                text(s, x, 33.0, 16.0, PALE);
            }
            return;
        }
        let (x, y, wide) = (sw - 314.0, 12.0, 302.0);
        let where_to = track_state();
        let can_save = where_to != 0 && cfg!(target_arch = "wasm32");
        panel(x, y, wide, if can_save { 104.0 } else { 70.0 });
        if self.on {
            draw_circle(x + 18.0, y + 22.0, 5.0, DOT);
        }
        if pressed(Rect::new(x + 32.0, y + 8.0, wide - 42.0, 28.0), if self.on { "Play tracker: on   [F8]" } else { "Play tracker: off   [F8]" }) && live || key {
            self.switch(w, !self.on);
        }
        let say = if self.word.1 > 0.0 {
            self.word.0
        } else if !self.on && where_to == 0 {
            "Writes down how you play, to look back on"
        } else if where_to == 2 {
            "Also in this page's own store"
        } else if !cfg!(target_arch = "wasm32") {
            "Kept beside the game: isla_spy_track.jsonl"
        } else {
            "Kept in this browser until you save it"
        };
        text(say, x + 14.0, y + 56.0, 16.0, PALE);
        if can_save && (pressed(Rect::new(x + 32.0, y + 68.0, wide - 42.0, 28.0), "Save the recording   [F9]") && live || live && is_key_pressed(KeyCode::F9)) {
            self.hand_over();
            track_file();
        }
    }
}

// ---------------------------------------------------------------- from The Living Island, where a lost run ends up

/// Whether this browser holds a recording that can be saved to a file.
pub fn kept() -> bool {
    cfg!(target_arch = "wasm32") && track_state() != 0
}

pub fn save_file() {
    track_file();
}

/// What became of it. Told once.
pub fn saved() -> Option<&'static str> {
    match track_said() {
        1 => Some("The play recording is saved to a file."),
        2 => Some("The play recording wasn't saved."),
        _ => None,
    }
}

// ---------------------------------------------------------------- where it goes

/// Whether the tracker is on, from one visit to the next.
const TRACK_SLOT: u32 = 5;

// In the browser the page keeps it (PlayTracker in web/index.html), and sends it on where it can.
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn isla_track_out(ptr: *const u8, len: u32);
    fn isla_track_file();
    fn isla_track_state() -> i32;
    fn isla_track_said() -> i32;
}
#[cfg(target_arch = "wasm32")]
fn track_out(s: &str) {
    unsafe { isla_track_out(s.as_ptr(), s.len() as u32) }
}
#[cfg(target_arch = "wasm32")]
fn track_file() {
    unsafe { isla_track_file() }
}
/// 0: nothing recorded; 1: it is only here; 2: Claude can read it.
#[cfg(target_arch = "wasm32")]
fn track_state() -> i32 {
    unsafe { isla_track_state() }
}
/// What came of saving it to a file: 1 saved, 2 not. Told once.
#[cfg(target_arch = "wasm32")]
fn track_said() -> i32 {
    unsafe { isla_track_said() }
}

#[cfg(not(target_arch = "wasm32"))]
fn track_path() -> std::path::PathBuf {
    save_path().with_file_name("isla_spy_track.jsonl")
}
#[cfg(not(target_arch = "wasm32"))]
fn track_out(s: &str) {
    use std::io::Write;
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(track_path()).and_then(|mut f| f.write_all(s.as_bytes()));
}
#[cfg(not(target_arch = "wasm32"))]
fn track_file() {}
#[cfg(not(target_arch = "wasm32"))]
fn track_state() -> i32 {
    track_path().exists() as i32
}
#[cfg(not(target_arch = "wasm32"))]
fn track_said() -> i32 {
    0
}

// ---------------------------------------------------------------- the scripted stand-in, recorded (--spy-test run)

/// ISLA_TRACK=<file> with `--spy-test run` records the stand-in, to try the reader on.
#[cfg(not(target_arch = "wasm32"))]
pub fn stand_in(w: &World, dt: f32, going: bool) {
    use std::io::Write;
    thread_local!(static REC: std::cell::RefCell<Recorder> = Default::default());
    let Ok(path) = std::env::var("ISLA_TRACK") else { return };
    REC.with(|r| {
        let mut r = r.borrow_mut();
        r.watch(w, &Frame { dt, going, sounds: true, zoom: 1.35, ..Default::default() });
        let s = r.take();
        if !s.is_empty() {
            let _ = std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| f.write_all(s.as_bytes()));
        }
    });
}
#[cfg(target_arch = "wasm32")]
pub fn stand_in(_: &World, _: f32, _: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same mission with and without the tracker comes out the same, and every line of the recording can be read.
    #[test]
    fn it_only_watches() {
        let play = |rec: &mut Option<Recorder>| {
            let mut w = World::new(3);
            assert!(w.land_spy());
            for k in 0..900 {
                let o = Orders { go: (1.0, 0.3), sprint: k > 300, dodge: k == 200, fire: k % 90 == 0, tool: (k == 1).then_some(Tool::Rifle), ..Default::default() };
                w.spy_frame(&o, 1.0 / 30.0, || false);
                if let Some(r) = rec {
                    r.watch(&w, &Frame { dt: 1.0 / 30.0, going: true, sounds: true, keys: if k == 200 { vec!["Space".into()] } else { vec![] }, ..Default::default() });
                }
                if let Some(s) = w.spy.as_mut() {
                    s.cues.clear();
                    // (whatever wanders by must not end it early)
                    s.health = 100.0;
                }
            }
            let s = w.spy.as_ref().unwrap();
            (s.x, s.y, s.health, w.creatures.len(), w.creatures.iter().map(|c| c.x as f64 + c.y as f64).sum::<f64>())
        };
        let mut rec = Some(Recorder::default());
        let with = play(&mut rec);
        assert_eq!(play(&mut None), with);
        let text = rec.unwrap().take();
        let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let n = |e: &str| lines.iter().filter(|l| l["e"] == e).count();
        assert_eq!((n("start"), n("dodge"), n("key")), (1, 1, 1), "{text}");
        // twice a second or nearly, for as long as it lasted
        let secs = lines.last().unwrap()["r"].as_f64().unwrap();
        assert!(secs > 10.0 && n("pos") as f64 > secs * 1.8, "{} in {secs} s", n("pos"));
        assert!(n("shot") > 1 && n("pack") >= 1, "{} {}", n("shot"), n("pack"));
    }

    /// The hands are noted in the testing room, often enough and in few enough letters, and change nothing there either.
    #[test]
    fn hands_in_the_room() {
        const SECS: usize = 40;
        let play = |rec: &mut Option<Recorder>| {
            let mut w = (0..9).map(|k| World::new(3 + k)).find_map(|mut w| w.open_room().then_some(w)).expect("a testing room");
            let mut took = 0.0;
            for k in 0..60 * SECS {
                let go = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k / 45 % 4];
                let (x, y) = w.spy.as_ref().map(|s| (s.x, s.y)).unwrap();
                let mouse = (x + (k as f32 * 0.05).cos() * 200.0, y + (k as f32 * 0.05).sin() * 200.0);
                let o = Orders { go, look: Some(mouse), fire: k % 40 == 0, dodge: k % 300 == 0, tool: (k == 1).then_some(Tool::Rifle), ..Default::default() };
                w.spy_frame(&o, 1.0 / 60.0, || false);
                if let Some(r) = rec {
                    let began = std::time::Instant::now();
                    r.watch(&w, &Frame { dt: 1.0 / 60.0, going: true, hands: Some(Hands { held: 1 << (k / 45 % 4), mouse }), ..Default::default() });
                    took += began.elapsed().as_secs_f64();
                }
                w.spy.as_mut().unwrap().cues.clear();
                // (he is to last, and his gun too)
                w.room_refill();
            }
            let s = w.spy.as_ref().unwrap();
            ((s.x, s.y, s.shots, w.creatures.iter().map(|c| c.x as f64 + c.y as f64 + c.health as f64).sum::<f64>()), took)
        };
        let mut rec = Some(Recorder::default());
        let (with, took) = play(&mut rec);
        assert_eq!(play(&mut None).0, with);
        let text = rec.unwrap().take();
        let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines[0]["room"], true);
        let of: Vec<&Value> = lines.iter().filter(|l| l["e"] == "hands").collect();
        let notes: Vec<&Value> = of.iter().flat_map(|l| l["all"].as_array().unwrap()).collect();
        let letters = text.lines().filter(|l| l.contains("\"e\":\"hands\"")).map(|l| l.len()).sum::<usize>();
        let (rate, size, all) = (notes.len() as f64 / SECS as f64, letters / SECS, text.len() / SECS);
        println!("{rate:.1} notes a second, {size} letters a second of {all}; {:.4} ms a frame for the whole recorder", took * 1000.0 / (60 * SECS) as f64);
        assert!((18.0..21.0).contains(&rate), "{rate}");
        assert!(size < 1500, "{size}");
        assert!(notes.iter().all(|n| [7, 10].contains(&n.as_array().unwrap().len())));
        assert!(notes.windows(2).all(|n| n[0][0].as_i64() < n[1][0].as_i64()));
    }
}
