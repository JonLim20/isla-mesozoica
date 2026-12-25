// How a run ended, on screen: where the player went, what the run came to in numbers, and the lives of the animals he
// killed (Jon, 25 Dec 2026). The `Journey` that is kept for it while he plays only watches: it changes nothing on the
// island and draws no random numbers. It goes into his save, after everything else, so runs saved without one still open.

use super::*;
use crate::sim::stories::when;
use serde::{Deserialize, Serialize};

/// Units to the metre: he walks 43 a second, which for a man is 1.4 metres.
const METRE: f32 = 30.0;
/// Seconds between two looks at where he is and who is near, and how far he goes before it is a new point of the path.
const LOOK: f32 = 0.5;
const STEP: f32 = 45.0;
/// A hunter that leaves him alone for this long has given up, and how near a meat-eater passes to have passed close.
const GAVE_UP: f32 = 20.0;
const CLOSE: f32 = 300.0;
/// Seconds it takes the path to be drawn.
const DRAWS: f32 = 5.0;
/// The end screen counts down to the island going on once nobody has touched anything for so long, and this is when the
/// seconds begin to show.
const GOES_ON: f32 = 45.0;
const GOES_ON_SHOWS: f32 = 15.0;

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

    /// Every frame of a run, after it was played; `slain`: what he has killed since the last.
    pub fn watch(&mut self, w: &World, slain: Vec<Slain>, dt: f32) {
        let Some(s) = &w.spy else { return };
        let t = w.time;
        if self.path.is_empty() {
            self.path.push(Place { x: s.x, y: s.y, hunted: false, swam: false });
            self.event(t, s.x, s.y, What::Landed, if t - s.landed < 5.0 { "You landed here".into() } else { "Your path is known from here".into() });
        }
        for k in slain {
            let name = w.name_of(k.id, k.sp);
            self.event(t, k.x, k.y, What::Kill, format!("You killed {name}"));
            self.slain.push((k, 0.0));
        }
        self.bury(w, dt);
        let mut l = self.last.take().unwrap_or(Last { t, x: s.x, y: s.y, look_t: 0.0, health: s.health, hurt: s.hurt, dodged: s.dodged, shards: s.secured.len(), asleep: s.kit.asleep.then_some(t), called: s.boat.is_some(), ended: false });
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
        if s.secured.len() > l.shards {
            self.event(t, s.x, s.y, What::Shard(s.secured.len() as u8), format!("Shard {} of {SHARDS}", s.secured.len()));
        }
        if s.boat.is_some() && !l.called {
            self.event(t, s.x, s.y, What::Called, "You called for extraction".into());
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
        (l.health, l.hurt, l.dodged, l.shards, l.called) = (s.health, s.hurt, s.dodged, s.secured.len(), s.boat.is_some());
        self.last = Some(l);
    }

    /// A run nobody played, for pictures: from one settlement to the next, with something of everything on the way.
    pub fn made_up(w: &mut World) -> Journey {
        let mut j = Journey { went: 74000.0, played: 4530.0, awake: 4600.0, indoors: 1800.0, aloft: 120.0, low: 700.0, hunted: 214.0, asleep: 980.0, wounds: 1, lost: 34.0, rolled: 2, hunts: 6, nearest: Some((TREX as u8, 47.0)), passed: (900001..900015).collect(), ..Default::default() };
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
            let o = w.obituary(k.id).unwrap_or_default();
            let d = k.d / METRE;
            let how = format!("You killed it {}{}.", match k.how { "gunshot" => "with a bullet", "arrow" => "with an arrow", "smoke" => "with the smoke of your fire", _ => "with the machete" }, if d < 3.0 { String::new() } else { format!(" from {d:.0} metres") });
            self.killed.push(Killed { sp: k.sp as u8, name: w.name_of(k.id, k.sp), sort: o.sort, how, life: o.life, left: o.left, lines: o.lines });
        }
        self.slain = wait;
    }

    /// What the run came to, for the end screen.
    fn sums(&self, w: &World, s: &Spy) -> Vec<(&'static str, String)> {
        let of = |v: f32| if self.awake > 0.0 { format!("{:.0}% of the time awake", v / self.awake * 100.0) } else { "none".into() };
        let count = |n: usize, one: &str, many: &str| if n == 0 { "none".into() } else { format!("{n} {}", if n == 1 { one } else { many }) };
        let end = self.events.iter().rev().find(|e| matches!(e.what, What::Out | What::Died)).map_or(w.time, |e| e.t);
        let passed = self.passed.iter().filter(|id| !self.hunters.contains(id)).count();
        vec![
            ("Data shards", if s.end == Some(End::Extracted) { format!("all {SHARDS} brought out") } else if s.secured.is_empty() { "none found".into() } else { format!("{} of {SHARDS}, lost with you", s.secured.len()) }),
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
            ("Indoors", of(self.indoors)),
            ("Crouched or lying", of(self.low)),
            ("Up trees", of(self.aloft)),
            ("Slept", if self.asleep > 0.0 { hours(self.asleep) } else { "not at all".into() }),
        ]
    }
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

/// Where the end screen is: which page, which animal and how far down its story, and for how long nobody has touched it.
#[derive(Default)]
pub struct Page {
    lives: bool,
    which: usize,
    down: f32,
    idle: f32,
    mouse: (f32, f32),
}

impl Page {
    pub fn showing(lives: bool) -> Page {
        Page { lives, ..Page::default() }
    }
}

impl Front {
    pub(super) fn over_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        self.step(game, &Orders::default(), dt);
        self.draw_island(game);
        let (sw, sh) = (screen_width(), screen_height());
        let Some(s) = &game.world.spy else { return Next::NewIsland { land: false } };
        let won = s.end == Some(End::Extracted);
        let a = (self.t / 1.5).min(1.0);
        draw_rectangle(0.0, 0.0, sw, sh, if won { Color::new(0.02, 0.07, 0.08, 0.86 * a) } else { Color::new(0.10, 0.02, 0.02, 0.84 * a) });
        if self.t < 1.2 {
            self.end = Page { lives: self.end.lives && !self.live, ..Page::default() };
            return Next::Stay;
        }
        mid_text(if won { "EXTRACTED" } else { "YOU DIED" }, sw * 0.5, 58.0, 56.0, if won { GOLD } else { RED });
        mid_text(&format!("{} on day {}, {}", s.fate, game.world.day(), clock_text(game.world.time_of_day())), sw * 0.5, 86.0, 22.0, CREAM);

        // a hand on the mouse or the keys puts off the island's going on
        let mouse = mouse_position();
        if mouse != self.end.mouse || mouse_wheel().1 != 0.0 || is_mouse_button_down(MouseButton::Left) || get_last_key_pressed().is_some() {
            self.end.idle = 0.0;
        }
        self.end.mouse = mouse;
        self.end.idle += dt;

        // the two pages
        let n = self.journey.killed.len();
        let top = if n > 0 {
            let names = ["Your path [1]".to_string(), format!("The {} you killed [2]", if n == 1 { "animal".into() } else { format!("{n} animals") })];
            for (k, name) in names.iter().enumerate() {
                let r = Rect::new(sw * 0.5 - 285.0 + k as f32 * 290.0, 100.0, 280.0, 36.0);
                self.button(r, name, GOLD);
                if self.end.lives == (k == 1) {
                    draw_rectangle(r.x, r.y + r.h, r.w, 3.0, GOLD);
                }
                if over(r) && self.click() || self.key([KeyCode::Key1, KeyCode::Key2][k]) {
                    self.end.lives = k == 1;
                    game.cues.push("ui_click");
                }
            }
            152.0
        } else {
            110.0
        };
        let area = Rect::new(30.0, top, sw - 60.0, sh - 96.0 - top);
        if self.end.lives && n > 0 {
            self.draw_lives(game, area);
        } else {
            self.draw_path(game, area);
        }

        // what next
        let mut names: Vec<(String, KeyCode)> = Vec::new();
        if !won {
            let left = (GOES_ON - self.end.idle).max(0.0);
            names.push((if left < GOES_ON_SHOWS { format!("The island goes on ({:.0})", left.ceil()) } else { "The island goes on".into() }, KeyCode::Enter));
        }
        names.push(("Try again on a new island".into(), if won { KeyCode::Enter } else { KeyCode::F5 }));
        names.push(("Main menu".into(), KeyCode::Escape));
        if self.track.can_save() {
            names.push(("Save the recording [F9]".into(), KeyCode::F9));
        }
        let wide = ((sw - 60.0) / names.len() as f32 - 12.0).min(300.0);
        let x0 = (sw - names.len() as f32 * (wide + 12.0) + 12.0) * 0.5;
        let mut picked = None;
        for (k, (name, key)) in names.iter().enumerate() {
            let r = Rect::new(x0 + k as f32 * (wide + 12.0), sh - 80.0, wide, 44.0);
            self.button(r, name, GOLD);
            if over(r) && self.click() || self.key(*key) {
                picked = Some(k + won as usize);
            }
        }
        mid_text(self.track.says(), sw * 0.5, sh - 14.0, 17.0, DIM);
        if !won && self.live && self.end.idle >= GOES_ON {
            picked = picked.or(Some(0));
        }
        if picked.is_some() {
            game.cues.push("ui_click");
        }
        match picked {
            Some(0) => {
                // the game is over, but not the island: it goes on in The Living Island
                game.outlive_spy();
                Next::Leave
            }
            Some(3) => {
                self.track.save();
                Next::Stay
            }
            Some(k) => Next::NewIsland { land: k == 1 },
            None => Next::Stay,
        }
    }

    /// The island, his way across it and what happened where, with the run in numbers beside it.
    fn draw_path(&self, game: &Game, area: Rect) {
        let j = &self.journey;
        let side = 440.0f32.min(area.w * 0.42);
        let k = ((area.w - side - 50.0) / WORLD_W).min((area.h - 24.0) / WORLD_H);
        let (w, h) = (WORLD_W * k, WORLD_H * k);
        let (x0, y0) = (area.x + (area.w - w - side - 50.0) * 0.5 + 24.0, area.y + 22.0);
        self.draw_chart(game, x0, y0, k);
        let at = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
        // (drawn as he went)
        let shown = if self.live { ((self.t - 1.2) / DRAWS).clamp(0.0, 1.0) } else { 1.0 };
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
        for r in 0..3 {
            for e in j.events.iter().filter(|e| e.at <= upto && rank(e) == r) {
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
        let Some(s) = &game.world.spy else { return };
        let rows = j.sums(&game.world, s);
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

    /// The animals he killed, and the life of the one that is picked.
    fn draw_lives(&mut self, game: &mut Game, area: Rect) {
        let n = self.journey.killed.len();
        let was = self.end.which;
        if self.key(KeyCode::Down) || self.key(KeyCode::Right) {
            self.end.which = (self.end.which + 1) % n;
        }
        if self.key(KeyCode::Up) || self.key(KeyCode::Left) {
            self.end.which = (self.end.which + n - 1) % n;
        }
        let wide = area.w.min(1060.0);
        let x = area.x + (area.w - wide) * 0.5;
        let (list, row) = (300.0f32.min(wide * 0.34), 32.0);
        let fits = ((area.h / row) as usize).max(1);
        // (a long list moves along with the one picked)
        let first = (self.end.which + 1).saturating_sub(fits);
        for (k, q) in self.journey.killed.iter().enumerate().skip(first).take(fits) {
            let r = Rect::new(x, area.y + (k - first) as f32 * row, list, row - 4.0);
            let on = k == self.end.which;
            draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.24, 0.22, 0.14, 1.0) } else if over(r) { Color::new(0.16, 0.20, 0.18, 1.0) } else { Color::new(0.07, 0.10, 0.09, 0.9) });
            draw_circle(r.x + 15.0, r.y + r.h * 0.5, 6.0, rgb(SPECIES[q.sp as usize].color));
            text(&q.name, r.x + 30.0, r.y + 19.0, 18.0, if on { GOLD } else { CREAM });
            if over(r) && self.click() {
                self.end.which = k;
            }
        }
        if self.end.which != was {
            self.end.down = 0.0;
            game.cues.push("ui_click");
        }
        // its life
        let q = &self.journey.killed[self.end.which];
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
            say(0.0, "Its life", 21.0, GOLD);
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
                let slain = std::mem::take(&mut w.spy.as_mut().unwrap().slain);
                w.spy.as_mut().unwrap().health = 100.0;
                if let Some(j) = j.as_deref_mut() {
                    j.watch(&w, slain, 1.0 / 30.0);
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
        assert!(j.path.len() > 5 && j.went > 200.0, "{} {}", j.path.len(), j.went);
        // it goes through his save, and one saved without it still opens
        let b = bincode::serialize(&j).unwrap();
        assert_eq!(bincode::deserialize::<Journey>(&b).unwrap().path.len(), j.path.len());
    }
}
