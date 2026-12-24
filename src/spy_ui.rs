// The Spy's Tale, on screen: the choice of modes at the start, the opening dialogue, and everything drawn round the
// player on foot. What happens to him on the island is src/spy.rs; the words of the dialogue are Dr. Lim's, in
// assets/spys_tale_dialogue.json, written with the dialogue app and never changed here.
//
// While a `Front` is up it has the whole frame to itself (see `run`); once The Living Island is chosen it is gone, and
// the game is as it always was.

use super::*;
use crate::ruins::Site;
use crate::sim::spy::*;
use std::collections::HashMap;

const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const CREAM: Color = Color::new(0.95, 0.91, 0.80, 1.0);
const DIM: Color = Color::new(0.70, 0.71, 0.66, 1.0);
const CYAN: Color = Color::new(0.38, 0.88, 0.92, 1.0);
const RED: Color = Color::new(0.90, 0.30, 0.24, 1.0);
/// The view on foot: how close, and how far the wheel takes it.
const ZOOM: f32 = 1.35;
const ZOOMS: (f32, f32) = (0.9, 2.2);
/// How dark it is where he isn't looking.
const UNSEEN: f32 = 0.66;
/// How tall he is drawn, in the island's units.
const TALL: f32 = 34.0;
/// Letters of the dialogue a second.
const TALK_SPEED: f32 = 55.0;

#[derive(serde::Deserialize)]
struct Line {
    speaker: String,
    text: String,
    #[serde(default)]
    next: Vec<String>,
    #[serde(default)]
    end: bool,
    /// Shorter words for a choice.
    #[serde(default)]
    button: Option<String>,
    /// A choice that goes away once taken.
    #[serde(default)]
    once: bool,
}

#[derive(serde::Deserialize)]
struct Script {
    start: String,
    lines: HashMap<String, Line>,
}

impl Script {
    fn load() -> Script {
        serde_json::from_str(include_str!("../assets/spys_tale_dialogue.json")).expect("the opening dialogue")
    }

    /// The replies open after line `id` (all of them again, once every one has been used up).
    fn choices(&self, id: &str, used: &[String]) -> Vec<&String> {
        let all: Vec<&String> = self.lines.get(id).map_or(Vec::new(), |l| l.next.iter().filter(|n| self.lines.contains_key(*n)).collect());
        let left: Vec<&String> = all.iter().copied().filter(|n| !(self.lines[*n].once && used.contains(*n))).collect();
        if left.is_empty() { all } else { left }
    }
}

struct Pictures {
    small: Texture2D,
    large: Texture2D,
}

thread_local! {
    static PICTURES: std::cell::OnceCell<Pictures> = const { std::cell::OnceCell::new() };
}

fn picture(large: bool) -> Texture2D {
    PICTURES.with(|p| {
        let p = p.get_or_init(|| {
            let load = |b: &[u8]| {
                let t = Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
                t.set_filter(FilterMode::Linear);
                t
            };
            Pictures { small: load(include_bytes!("../assets/sprites/spy.png")), large: load(include_bytes!("../assets/sprites/spy_ui.png")) }
        });
        if large { p.large.weak_clone() } else { p.small.weak_clone() }
    })
}

// where things are in spy_ui.png
const WHOLE: Rect = Rect { x: 0.0, y: 0.0, w: 330.0, h: 440.0 };
const FACE: Rect = Rect { x: 336.0, y: 0.0, w: 170.0, h: 170.0 };
const TOOLS: [Rect; 3] = [Rect { x: 336.0, y: 176.0, w: 128.0, h: 72.0 }, Rect { x: 336.0, y: 252.0, w: 160.0, h: 72.0 }, Rect { x: 336.0, y: 328.0, w: 72.0, h: 108.0 }];

/// A picture from spy_ui.png, as large as fits in `r`.
fn show(src: Rect, r: Rect, tint: Color) {
    let k = (r.w / src.w).min(r.h / src.h);
    let (w, h) = (src.w * k, src.h * k);
    draw_texture_ex(&picture(true), r.x + (r.w - w) * 0.5, r.y + (r.h - h) * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), ..Default::default() });
}

fn mid_text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    draw_text(s, (x - m.width * 0.5).round(), y, size, col);
}

fn over(r: Rect) -> bool {
    r.contains(vec2(mouse_position().0, mouse_position().1))
}

#[derive(PartialEq)]
enum Stage {
    Menu,
    Talk,
    Play,
    Over,
}

/// What the main loop should do after a frame of this.
#[derive(PartialEq, Clone, Copy)]
pub enum Next {
    Stay,
    /// To The Living Island.
    Leave,
    /// A new island first, then a landing on it, or the choice of modes.
    NewIsland { land: bool },
}

pub struct Front {
    stage: Stage,
    script: Script,
    line: String,
    said: f32,
    used: Vec<String>,
    paused: bool,
    map: bool,
    marks: Vec<(f32, f32)>,
    /// Seconds in this stage.
    t: f32,
    /// The keys are listed for the first minute, and with H.
    keys: bool,
    keys_t: f32,
    /// No spy on a phone.
    phone: bool,
    /// The person has the mouse (not for pictures).
    live: bool,
    seen: Vec<u32>,
}

// Whether the page is on a phone or a tablet, without a mouse (web/index.html).
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn isla_touch_only() -> i32;
}

fn touch_only() -> bool {
    #[cfg(target_arch = "wasm32")]
    return unsafe { isla_touch_only() } != 0;
    #[cfg(not(target_arch = "wasm32"))]
    false
}

impl Front {
    pub fn new(phone: bool) -> Front {
        let script = Script::load();
        Front { stage: Stage::Menu, line: script.start.clone(), script, said: 0.0, used: Vec::new(), paused: false, map: false, marks: Vec::new(), t: 0.0, keys: false, keys_t: 0.0, phone: phone || touch_only(), live: true, seen: Vec::new() }
    }

    fn go(&mut self, to: Stage) {
        self.stage = to;
        self.t = 0.0;
    }

    /// Puts him on the island of `game`.
    pub fn land(&mut self, game: &mut Game) {
        if !game.world.land_spy() {
            // (an island without a settlement or a pier)
            self.go(Stage::Menu);
            return;
        }
        self.paused = false;
        self.map = false;
        self.marks.clear();
        self.keys = true;
        self.keys_t = 0.0;
        self.seen.clear();
        game.view.selected = None;
        game.view.follow = false;
        game.speed = 0;
        game.acc = 0.0;
        game.cam.zoom = ZOOM;
        game.cam.target_zoom = ZOOM;
        if let Some(s) = &game.world.spy {
            (game.cam.x, game.cam.y) = (s.x, s.y);
        }
        self.go(Stage::Play);
    }

    /// Back to the choice of modes.
    pub fn menu(&mut self) {
        self.go(Stage::Menu);
        self.line = self.script.start.clone();
        self.used.clear();
    }

    pub fn frame(&mut self, game: &mut Game, sound: &mut Option<audio::Audio>, dt: f32) -> Next {
        self.t += dt;
        game.t += dt;
        let next = match self.stage {
            Stage::Menu => self.menu_frame(game),
            Stage::Talk => self.talk_frame(game, dt),
            Stage::Play => self.play_frame(game, dt),
            Stage::Over => self.over_frame(game, dt),
        };
        if let Some(au) = sound.as_mut() {
            if self.live && is_key_pressed(KeyCode::X) {
                au.muted = !au.muted;
            }
            for name in game.cues.drain(..) {
                au.cue(name, 0.4);
            }
            let cues = game.world.spy.as_mut().map_or(Vec::new(), |s| std::mem::take(&mut s.cues));
            au.hush = game.world.spy.as_ref().map_or(0.0, |s| (s.aimed / STEADY).min(1.0));
            au.spot = game.world.spy.as_ref().map(|s| (s.id, s.x, s.y));
            let running = self.stage == Stage::Play && !self.paused;
            let cam = &game.cam;
            au.update(
                &mut game.world,
                |x, y| {
                    let s = cam.to_screen(x, y);
                    (s.x, s.y)
                },
                screen_width(),
                screen_height(),
                cam.zoom,
                dt,
                running,
                |x, y| {
                    let w = cam.to_world(x, y);
                    (w.x, w.y)
                },
            );
            for q in cues {
                match q.at {
                    Some((x, y, reach)) => au.cue_at(q.name, &game.world, x, y, reach, q.volume),
                    None => au.cue(q.name, q.volume),
                }
            }
            if next == Next::Leave {
                au.spot = None;
                au.hush = 0.0;
            }
        }
        if next == Next::Leave {
            show_mouse(true);
        }
        next
    }

    fn click(&self) -> bool {
        self.live && is_mouse_button_pressed(MouseButton::Left)
    }

    fn key(&self, k: KeyCode) -> bool {
        self.live && is_key_pressed(k)
    }

    // ---------------------------------------------------------------- the choice of modes

    fn menu_frame(&mut self, game: &mut Game) -> Next {
        show_mouse(true);
        let (sw, sh) = (screen_width(), screen_height());
        // the island lies waiting behind the choice
        draw_world(&game.world, &game.art, &game.cam, &game.view, game.t);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.07, 0.72));
        let narrow = sw < 760.0;
        let title = (sw * 0.075).clamp(30.0, 64.0);
        let top = if narrow { sh * 0.09 } else { sh * 0.15 };
        mid_text("ISLA MESOZOICA", sw * 0.5, top, title, GOLD);
        mid_text("Choose how to visit the island", sw * 0.5, top + title * 0.6, 20.0, CREAM);
        let (w, h) = if narrow { (sw - 32.0, ((sh - top - 90.0) * 0.5).min(300.0)) } else { (((sw - 100.0) * 0.5).min(430.0), (sh * 0.56).min(430.0)) };
        let y0 = top + title * 0.6 + 26.0;
        let gap = 24.0;
        let cards = if narrow { [Rect::new(16.0, y0, w, h), Rect::new(16.0, y0 + h + 14.0, w, h)] } else { [Rect::new(sw * 0.5 - w - gap * 0.5, y0 + 14.0, w, h), Rect::new(sw * 0.5 + gap * 0.5, y0 + 14.0, w, h)] };
        let what = [("The Living Island", "Watch nineteen kinds of dinosaur live their lives. Follow one, name it, and let the years go by."), ("The Spy's Tale", "On foot, among them. Find the data shard, call for extraction, and get out alive.")];
        let mut pick = None;
        for (k, r) in cards.iter().enumerate() {
            let shut = k == 1 && self.phone;
            let hot = over(*r) && !shut;
            draw_rectangle(r.x + 4.0, r.y + 6.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.11, 0.16, 0.15, 0.97) } else { Color::new(0.07, 0.10, 0.10, 0.95) });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if hot { 4.0 } else { 2.0 }, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.4) });
            let fade = if shut { Color::new(0.45, 0.45, 0.45, 0.7) } else { WHITE };
            let words = wrap_px(if shut { "Only on a computer, with a keyboard and mouse." } else { what[k].1 }, r.w - 40.0, 18);
            let foot = 62.0 + words.len() as f32 * 21.0;
            let art = Rect::new(r.x + 14.0, r.y + 14.0, r.w - 28.0, (r.h - foot - 22.0).max(0.0));
            if art.h > 40.0 {
                if k == 0 {
                    // the island itself
                    let side = art.h.min(art.w * WORLD_H / WORLD_W);
                    let wide = side * WORLD_W / WORLD_H;
                    let (x, y) = (art.x + (art.w - wide) * 0.5, art.y + (art.h - side) * 0.5);
                    draw_texture_ex(&game.art.terrain, x, y, fade, DrawTextureParams { dest_size: Some(vec2(wide, side)), ..Default::default() });
                    draw_rectangle_lines(x, y, wide, side, 2.0, Color::new(0.0, 0.0, 0.0, 0.4));
                } else {
                    show(WHOLE, art, fade);
                }
            }
            let y = r.y + r.h - foot + 24.0;
            mid_text(what[k].0, r.x + r.w * 0.5, y, 30.0, if shut { DIM } else { GOLD });
            let mut ly = y + 26.0;
            for l in words {
                mid_text(&l, r.x + r.w * 0.5, ly, 18.0, if shut { DIM } else { CREAM });
                ly += 21.0;
            }
            if (hot && self.click()) || (!shut && self.key([KeyCode::Key1, KeyCode::Key2][k])) {
                pick = Some(k);
            }
        }
        // (the click that wakes the page's sound shouldn't also choose)
        match pick.filter(|_| self.t > 0.25) {
            Some(0) => {
                game.cues.push("ui_click");
                Next::Leave
            }
            Some(_) => {
                game.cues.push("ui_click");
                self.line = self.script.start.clone();
                self.said = 0.0;
                self.go(Stage::Talk);
                Next::Stay
            }
            None => Next::Stay,
        }
    }

    // ---------------------------------------------------------------- the opening dialogue

    fn talk_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        self.said += dt * TALK_SPEED;
        let (sw, sh) = (screen_width(), screen_height());
        clear_background(Color::from_rgba(6, 10, 13, 255));
        // a line of light where the sea meets the sky, an hour out
        for k in 0..24 {
            let f = k as f32 / 24.0;
            draw_rectangle(0.0, sh * (0.30 + 0.14 * f), sw, sh * 0.007, Color::new(0.25, 0.45, 0.5, 0.05 * (1.0 - (f - 0.5).abs() * 2.0)));
        }
        let line = &self.script.lines[&self.line];
        let spy = line.speaker == "spy";
        let side = (sh * 0.34).min(sw * 0.26).min(300.0);
        let y = sh * 0.44 - side;
        for (k, x) in [(false, sw * 0.5 - side * 1.25), (true, sw * 0.5 + side * 0.25)] {
            let on = k == spy;
            let r = Rect::new(x, y, side, side);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.10, 0.12, 1.0));
            let tint = if on { WHITE } else { Color::new(0.35, 0.35, 0.38, 1.0) };
            if k {
                show(FACE, r, tint);
            } else {
                // nobody has seen the Supervisor
                mid_text("?", r.x + r.w * 0.5, r.y + r.h * 0.72, side * 0.75, if on { CYAN } else { Color::new(0.16, 0.30, 0.33, 1.0) });
                for j in 0..(side / 6.0) as i32 {
                    draw_line(r.x, r.y + j as f32 * 6.0, r.x + r.w, r.y + j as f32 * 6.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
                }
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if on { 4.0 } else { 2.0 }, if on { GOLD } else { Color::new(0.4, 0.4, 0.36, 0.6) });
            mid_text(if k { "The Spy" } else { "The Supervisor" }, r.x + r.w * 0.5, r.y + r.h + 24.0, 22.0, if on { GOLD } else { DIM });
        }
        let w = (sw - 60.0).min(900.0);
        let x = (sw - w) * 0.5;
        let top = y + side + 52.0;
        let all = line.text.chars().count() as f32;
        let whole = self.said >= all;
        let rows = wrap_px(&line.text, w - 48.0, 24);
        panel(x, top, w, rows.len() as f32 * 29.0 + 34.0);
        let mut left = self.said as usize;
        for (k, l) in rows.iter().enumerate() {
            let part: String = l.chars().take(left).collect();
            left = left.saturating_sub(l.chars().count() + 1);
            draw_text(&part, x + 24.0, top + 34.0 + k as f32 * 29.0, 24.0, CREAM);
        }
        let mut ly = top + rows.len() as f32 * 29.0 + 50.0;
        let on = self.t > 0.2 && (self.key(KeyCode::Space) || self.key(KeyCode::Enter) || self.key(KeyCode::E));
        if self.key(KeyCode::Escape) {
            return self.start(game);
        }
        mid_text("Esc skips", sw * 0.5, sh - 16.0, 16.0, DIM);
        if !whole {
            if on || self.click() {
                self.said = all;
            }
            return Next::Stay;
        }
        let choices: Vec<String> = self.script.choices(&self.line, &self.used).into_iter().cloned().collect();
        let mut to = None;
        if line.end || choices.is_empty() {
            let r = Rect::new(sw * 0.5 - 130.0, ly, 260.0, 42.0);
            self.button(r, "Begin the mission", GOLD);
            if on || (self.click() && over(r)) {
                return self.start(game);
            }
        } else if choices.len() == 1 {
            mid_text("Click or press Space to go on", sw * 0.5, ly + 18.0, 18.0, if (self.t * 1.5).fract() < 0.7 { CREAM } else { DIM });
            if on || self.click() {
                to = Some(choices[0].clone());
            }
        } else {
            for (k, id) in choices.iter().enumerate() {
                let l = &self.script.lines[id];
                let words = wrap_px(&format!("{}. {}", k + 1, l.button.as_ref().unwrap_or(&l.text)), w - 40.0, 20);
                let r = Rect::new(x, ly, w, words.len() as f32 * 24.0 + 16.0);
                let hot = over(r);
                draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.16, 0.22, 0.2, 1.0) } else { Color::new(0.08, 0.12, 0.12, 1.0) });
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.35) });
                for (j, s) in words.iter().enumerate() {
                    draw_text(s, r.x + 18.0, r.y + 27.0 + j as f32 * 24.0, 20.0, if hot { GOLD } else { CREAM });
                }
                if (hot && self.click()) || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4][k.min(3)]) {
                    to = Some(id.clone());
                }
                ly += r.h + 8.0;
            }
        }
        if let Some(id) = to {
            game.cues.push("ui_click");
            self.used.push(id.clone());
            // (a reply picked in full has already been read)
            let read = choices.len() > 1 && self.script.lines[&id].button.is_none();
            self.said = if read { 1e6 } else { 0.0 };
            self.line = id;
            self.t = 0.0;
        }
        Next::Stay
    }

    fn start(&mut self, game: &mut Game) -> Next {
        game.cues.push("ui_click");
        self.land(game);
        Next::Stay
    }

    fn button(&self, r: Rect, label: &str, col: Color) {
        let hot = over(r);
        draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.09, 0.13, 0.12, 1.0) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { col } else { Color::new(0.85, 0.75, 0.5, 0.45) });
        mid_text(label, r.x + r.w * 0.5, r.y + r.h * 0.5 + 7.0, 22.0, if hot { col } else { CREAM });
    }

    // ---------------------------------------------------------------- on the island

    fn play_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        if self.key(KeyCode::Escape) && self.map {
            self.map = false;
            game.cues.push("ui_close");
        } else if self.key(KeyCode::Escape) || self.key(KeyCode::P) {
            self.paused = !self.paused;
            game.cues.push(if self.paused { "ui_pause" } else { "ui_resume" });
        }
        if self.key(KeyCode::M) && !self.paused {
            self.map = !self.map;
            game.cues.push(if self.map { "ui_open" } else { "ui_close" });
        }
        if self.key(KeyCode::H) {
            self.keys = !self.keys;
            self.keys_t = -1e9;
        }
        self.keys_t += dt;
        if self.keys_t > 45.0 {
            self.keys = false;
        }
        show_mouse(self.paused || self.map || !self.live);
        let orders = if self.live && !self.paused { self.orders(game) } else { Orders::default() };
        if !self.paused {
            self.step(game, &orders, dt);
        }
        self.look(game, dt);
        let over_now = game.world.spy.as_ref().map_or(true, |s| s.end.is_some());
        self.draw_island(game);
        if self.map {
            self.draw_map(game);
        } else {
            self.draw_hud(game);
        }
        if self.paused {
            return self.pause_menu(game);
        }
        if over_now {
            self.map = false;
            let won = game.world.spy.as_ref().map_or(false, |s| s.end == Some(End::Extracted));
            game.cues.push(if won { "music_extracted" } else { "music_lost" });
            self.go(Stage::Over);
        }
        Next::Stay
    }

    fn orders(&self, game: &Game) -> Orders {
        let mut o = Orders::default();
        let down = |a: KeyCode, b: KeyCode| (is_key_down(a) || is_key_down(b)) as i32 as f32;
        o.go = (down(KeyCode::D, KeyCode::Right) - down(KeyCode::A, KeyCode::Left), down(KeyCode::S, KeyCode::Down) - down(KeyCode::W, KeyCode::Up));
        o.sprint = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        o.dodge = is_key_pressed(KeyCode::Space);
        o.crouch = is_key_pressed(KeyCode::C);
        o.prone = is_key_pressed(KeyCode::Z);
        if self.map {
            return o; // (his eyes are on the map)
        }
        let (mx, my) = mouse_position();
        let w = game.cam.to_world(mx, my);
        o.look = Some((w.x, w.y));
        o.aim = is_mouse_button_down(MouseButton::Right);
        o.fire = is_mouse_button_pressed(MouseButton::Left);
        o.reload = is_key_pressed(KeyCode::R);
        o.interact = is_key_pressed(KeyCode::E);
        // Jon's order: 1 revolver, 2 the bow (not built yet), 3 rifle
        o.bandage = is_key_pressed(KeyCode::Key5);
        o.tool = [(KeyCode::Key1, Tool::Revolver), (KeyCode::Key3, Tool::Rifle), (KeyCode::Key4, Tool::Scanner)].into_iter().find(|k| is_key_pressed(k.0)).map(|k| k.1);
        o
    }

    fn step(&mut self, game: &mut Game, orders: &Orders, dt: f32) {
        let world = &mut game.world;
        let dt = dt.min(DT);
        with_cores(|| {
            world.move_spy(orders, dt);
            world.step(dt);
            world.after_spy_step();
        });
        game.art.update(&game.world, dt);
    }

    /// The camera keeps by him, leaning the way he looks.
    fn look(&mut self, game: &mut Game, dt: f32) {
        let Some(s) = &game.world.spy else { return };
        let cam = &mut game.cam;
        if self.live && !self.map && !self.paused {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                cam.target_zoom = (cam.target_zoom * 1.1f32.powf(wheel.signum())).clamp(ZOOMS.0, ZOOMS.1);
            }
        }
        cam.zoom += (cam.target_zoom - cam.zoom) * (10.0 * dt).min(1.0);
        let lean = if s.aiming { 200.0 } else { 80.0 };
        let (x, y) = (s.x + s.aim.cos() * lean, s.y + s.aim.sin() * lean);
        let k = (5.0 * dt).min(1.0);
        cam.x += (x - cam.x) * k;
        cam.y += (y - cam.y) * k;
    }

    fn draw_island(&mut self, game: &mut Game) {
        let g = &mut *game;
        g.view.phone = false;
        draw_world(&g.world, &g.art, &g.cam, &g.view, g.t);
        let Some(s) = &g.world.spy else { return };
        if s.end.is_none() {
            shade(&g.world, &g.cam, s);
        }
        for &(x0, y0, x1, y1, age) in &s.tracers {
            let (a, b) = (g.cam.to_screen(x0, y0), g.cam.to_screen(x1, y1));
            draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.92, 0.6, 0.8 * (1.0 - age / 0.12)));
            if age < 0.05 {
                draw_circle(a.x, a.y, 7.0 * g.cam.zoom, Color::new(1.0, 0.85, 0.45, 0.8));
            }
        }
        let at = g.cam.to_screen(s.x, s.y);
        let z = g.cam.zoom;
        // something moving where he can't see it: ripples at the edge of what he can, that never say what it is
        for &(a, k) in &s.sensed {
            let deg = a.to_degrees();
            for j in 0..3 {
                let f = ((g.t * 1.6 + j as f32 / 3.0) % 1.0) as f32;
                draw_arc(at.x, at.y, 20, (NEAR + 10.0 + 16.0 * f) * z, deg - 16.0, 2.0, 32.0, Color::new(0.85, 0.95, 1.0, 0.5 * k * (1.0 - f)));
            }
        }
        // a blow on its way
        for &(id, t, _) in &s.strikes {
            if let Some(c) = g.world.get(id) {
                let a = (s.y - c.y).atan2(s.x - c.x);
                draw_arc(at.x, at.y, 20, (NEAR - 6.0) * z, a.to_degrees() + 180.0 - 28.0, 4.0, 56.0, Color::new(1.0, 0.35, 0.2, (0.35 + t * 1.6).min(1.0)));
            }
        }
        if s.dodged < 0.9 {
            mid_text("DODGED", at.x, at.y - (40.0 + 26.0 * s.dodged) * z, 24.0, Color::new(0.6, 1.0, 0.8, 1.0 - s.dodged / 0.9));
        }
        if s.crit.2 < 0.9 {
            let p = g.cam.to_screen(s.crit.0, s.crit.1);
            mid_text("CRITICAL", p.x, p.y - (24.0 + 26.0 * s.crit.2) * z, 24.0, Color::new(1.0, 0.82, 0.35, 1.0 - s.crit.2 / 0.9));
        }
        if s.hurt < 0.6 {
            let a = 0.4 * (1.0 - s.hurt / 0.6);
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.7, 0.05, 0.03, a));
        }
    }

    // ---------------------------------------------------------------- the edges of the screen

    fn draw_hud(&self, game: &Game) {
        let w = &game.world;
        let Some(s) = &w.spy else { return };
        let (sw, sh) = (screen_width(), screen_height());
        // health
        let (x, y) = (14.0, sh - 112.0);
        panel(x, y, 290.0, 98.0);
        show(FACE, Rect::new(x + 8.0, y + 8.0, 82.0, 82.0), if s.hurt < 0.3 { Color::new(1.0, 0.5, 0.45, 1.0) } else { WHITE });
        let bx = x + 102.0;
        gauge(bx, y + 14.0, 174.0, 16.0, s.health / HEALTH, if s.health < 30.0 { RED } else { Color::new(0.45, 0.78, 0.42, 1.0) });
        text(&format!("{:.0}", s.health.max(0.0).ceil()), bx + 6.0, y + 27.0, 17.0, WHITE);
        gauge(bx, y + 36.0, 174.0, 8.0, s.stamina / STAMINA, Color::new(0.85, 0.75, 0.35, 1.0));
        let stance = if s.swimming { "Swimming" } else if s.sprinting { "Sprinting" } else { match s.stance { Stance::Standing => "Standing", Stance::Crouched => "Crouched", Stance::Prone => "Prone" } };
        text(stance, bx, y + 65.0, 18.0, CREAM);
        if s.bleeding > 0.0 {
            text("BLEEDING", bx, y + 86.0, 18.0, if (self.t * 3.0).fract() < 0.6 { RED } else { DIM });
        }
        // what he carries
        let (bw, bh) = (104.0, 72.0);
        let x0 = (sw - bw * 4.0 - 24.0) * 0.5;
        let y0 = sh - bh - 14.0;
        for k in 0..4 {
            let r = Rect::new(x0 + k as f32 * (bw + 8.0), y0, bw, bh);
            let on = k == match s.tool { Tool::Revolver => 0, Tool::Rifle => 1, Tool::Scanner => 2 };
            panel(r.x, r.y, r.w, r.h);
            if on {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, GOLD);
            }
            let pic = Rect::new(r.x + 10.0, r.y + 8.0, r.w - 20.0, 40.0);
            let label = match k {
                0 | 1 => {
                    show(TOOLS[k], pic, WHITE);
                    format!("{} / {}", s.loaded[k], s.spare[k])
                }
                2 => {
                    show(TOOLS[2], pic, WHITE);
                    "Scanner".into()
                }
                _ => {
                    let c = vec2(r.x + r.w * 0.5, r.y + 28.0);
                    draw_circle(c.x, c.y, 17.0, Color::new(0.90, 0.87, 0.79, 1.0));
                    draw_circle(c.x, c.y, 6.0, Color::new(0.62, 0.58, 0.50, 1.0));
                    draw_rectangle(c.x, c.y + 11.0, 26.0, 6.0, Color::new(0.90, 0.87, 0.79, 1.0));
                    format!("x {}", s.bandages)
                }
            };
            text(["1", "3", "4", "5"][k], r.x + 6.0, r.y + 15.0, 16.0, DIM);
            mid_text(&label, r.x + r.w * 0.5, r.y + r.h - 8.0, 17.0, if on { GOLD } else { CREAM });
        }
        // busy hands
        let busy = if s.reload_t > 0.0 { Some(("Reloading", 1.0 - s.reload_t / 3.0)) } else if s.bandage_t > 0.0 { Some(("Bandaging", 1.0 - s.bandage_t / 3.0)) } else if s.scan_t > 0.0 { Some(("Scanning", 1.0 - s.scan_t / SCAN_SECS)) } else if s.search_t > 0.0 { Some(("Searching", 1.0 - s.search_t / SEARCH_SECS)) } else { None };
        if let Some((what, f)) = busy {
            gauge(sw * 0.5 - 90.0, y0 - 28.0, 180.0, 12.0, f, CYAN);
            mid_text(what, sw * 0.5, y0 - 34.0, 18.0, CREAM);
        } else if let Some(p) = w.spy_prompt() {
            let p = format!("[E] {p}");
            let m = measure_text(&p, None, 20, 1.0);
            draw_rectangle(sw * 0.5 - m.width * 0.5 - 10.0, y0 - 44.0, m.width + 20.0, 28.0, Color::new(0.05, 0.08, 0.08, 0.8));
            mid_text(&p, sw * 0.5, y0 - 24.0, 20.0, GOLD);
        }
        // what he has just noticed
        for (k, (n, age)) in s.notes.iter().rev().enumerate() {
            let a = (7.0 - age).clamp(0.0, 1.0);
            let m = measure_text(n, None, 20, 1.0);
            let y = 74.0 + k as f32 * 30.0;
            draw_rectangle(sw * 0.5 - m.width * 0.5 - 12.0, y - 20.0, m.width + 24.0, 28.0, Color::new(0.04, 0.07, 0.07, 0.75 * a));
            mid_text(n, sw * 0.5, y, 20.0, Color::new(CREAM.r, CREAM.g, CREAM.b, a));
        }
        // the time of day
        let clock = format!("Day {}  {}", w.day(), clock_text(w.time_of_day()));
        let m = measure_text(&clock, None, 20, 1.0);
        panel(14.0, 12.0, m.width + 24.0, 32.0);
        text(&clock, 26.0, 34.0, 20.0, CREAM);
        scanner(game, s, sw - 14.0, sh - 14.0);
        if self.keys {
            let help = ["WASD  move        Mouse  look", "Shift  sprint     Space  dodge", "C  crouch         Z  lie down", "Left click  use, fire", "Right click  2nd fire: hold", "  rifle: aim 2 s, let go", "  revolver: fan all rounds", "R  reload         1,3-5 tools", "E  search, pick up, board", "M  map            P  pause", "H  hide this list X  sound"];
            panel(14.0, 54.0, 300.0, help.len() as f32 * 21.0 + 16.0);
            for (k, l) in help.iter().enumerate() {
                text(l, 26.0, 78.0 + k as f32 * 21.0, 17.0, CREAM);
            }
        } else {
            text("H: keys", 16.0, 62.0, 16.0, DIM);
        }
        // the sights
        if self.live && !self.paused && s.end.is_none() {
            let (mx, my) = mouse_position();
            let far = s.gun().map_or(false, |g| {
                let p = game.cam.to_world(mx, my);
                dist(p.x, p.y, s.x, s.y) > GUNS[g].range
            });
            let (gap, col) = (if s.aiming { 14.0 - 11.0 * (s.aimed / STEADY).min(1.0) } else if s.fan_t > 0.0 || s.fanning { 20.0 } else { 9.0 }, if s.gun().is_none() { CYAN } else if far { DIM } else { WHITE });
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(mx + dx * gap, my + dy * gap, mx + dx * (gap + 9.0), my + dy * (gap + 9.0), 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_line(mx + dx * gap, my + dy * gap, mx + dx * (gap + 9.0), my + dy * (gap + 9.0), 2.0, col);
            }
        }
    }

    // ---------------------------------------------------------------- the map

    /// The map: a grid of squares, the settlements, the roads and the dock. It never shows where he is.
    fn draw_map(&mut self, game: &mut Game) {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.86));
        let k = ((sw - 110.0) / WORLD_W).min((sh - 130.0) / WORLD_H);
        let (x0, y0) = ((sw - WORLD_W * k) * 0.5 + 12.0, (sh - WORLD_H * k) * 0.5 + 10.0);
        let at = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
        draw_texture_ex(&game.art.terrain, x0, y0, Color::new(0.86, 0.84, 0.78, 1.0), DrawTextureParams { dest_size: Some(vec2(WORLD_W * k, WORLD_H * k)), ..Default::default() });
        let ink = Color::new(0.05, 0.08, 0.08, 0.32);
        let (cols, rows) = ((WORLD_W / GRID).ceil() as i32, (WORLD_H / GRID).ceil() as i32);
        for c in 0..=cols {
            let p = at((c as f32 * GRID).min(WORLD_W), 0.0);
            draw_line(p.x, y0, p.x, y0 + WORLD_H * k, 1.0, ink);
            if c < cols {
                let mx = at(((c as f32 + 0.5) * GRID).min(WORLD_W), 0.0).x;
                mid_text(&((b'A' + c as u8) as char).to_string(), mx, y0 - 8.0, 18.0, CREAM);
            }
        }
        for r in 0..=rows {
            let p = at(0.0, (r as f32 * GRID).min(WORLD_H));
            draw_line(x0, p.y, x0 + WORLD_W * k, p.y, 1.0, ink);
            if r < rows {
                let my = at(0.0, ((r as f32 + 0.5) * GRID).min(WORLD_H)).y;
                mid_text(&format!("{}", r + 1), x0 - 18.0, my + 6.0, 18.0, CREAM);
            }
        }
        if let Some(n) = &game.world.nav {
            for road in &n.ruins.roads {
                for q in road.pts.windows(2) {
                    let (a, b) = (at(q[0].0, q[0].1), at(q[1].0, q[1].1));
                    draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(0.93, 0.88, 0.74, 0.75));
                }
            }
            for s in &n.ruins.settlements {
                let p = at(s.x, s.y);
                let (name, r) = match s.site {
                    Site::Port => ("Port", 8.0),
                    Site::Town => ("Town", 8.0),
                    Site::Village => ("", 5.0),
                    Site::Outpost => ("", 3.5),
                };
                draw_rectangle(p.x - r - 1.0, p.y - r - 1.0, r * 2.0 + 2.0, r * 2.0 + 2.0, Color::new(0.95, 0.92, 0.82, 1.0));
                draw_rectangle(p.x - r, p.y - r, r * 2.0, r * 2.0, Color::new(0.42, 0.22, 0.16, 1.0));
                if !name.is_empty() {
                    label(name, p.x, p.y - r - 8.0, 18.0, CREAM);
                }
            }
        }
        if let Some(b) = game.world.berth() {
            let p = at(b.0 .0, b.0 .1);
            draw_circle(p.x, p.y, 6.0, Color::new(0.05, 0.08, 0.1, 1.0));
            draw_circle(p.x, p.y, 4.5, CYAN);
            label("Dock", p.x, p.y + 24.0, 17.0, CYAN);
        }
        let (mx, my) = mouse_position();
        let here = ((mx - x0) / k, (my - y0) / k);
        let inside = self.live && here.0 > 0.0 && here.1 > 0.0 && here.0 < WORLD_W && here.1 < WORLD_H;
        if inside && self.click() {
            match self.marks.iter().position(|m| dist(m.0, m.1, here.0, here.1) * k < 12.0) {
                Some(i) => {
                    self.marks.remove(i);
                }
                None => self.marks.push(here),
            }
            game.cues.push("map_mark");
        }
        for m in &self.marks {
            let p = at(m.0, m.1);
            for d in [-1.0, 1.0] {
                draw_line(p.x - 7.0, p.y - 7.0 * d, p.x + 7.0, p.y + 7.0 * d, 5.0, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_line(p.x - 7.0, p.y - 7.0 * d, p.x + 7.0, p.y + 7.0 * d, 3.0, RED);
            }
        }
        if inside {
            label(&square(here.0, here.1), mx + 24.0, my - 10.0, 18.0, GOLD);
        }
        mid_text("Click to mark a place or rub a mark out. The map doesn't show where you are. M closes it; the island doesn't wait.", sw * 0.5, sh - 16.0, 18.0, CREAM);
    }

    // ---------------------------------------------------------------- pause and the end

    /// Two buttons in the middle; which was pressed.
    fn two(&self, y: f32, labels: [&str; 2], keys: [KeyCode; 2]) -> Option<usize> {
        let sw = screen_width();
        (0..2).find(|&k| {
            let r = Rect::new(sw * 0.5 - 150.0, y + k as f32 * 54.0, 300.0, 44.0);
            self.button(r, labels[k], GOLD);
            (over(r) && self.click()) || self.key(keys[k])
        })
    }

    fn pause_menu(&mut self, game: &mut Game) -> Next {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.6));
        mid_text("Paused", sw * 0.5, sh * 0.34, 48.0, GOLD);
        match self.two(sh * 0.42, ["Carry on", "Give up the mission"], [KeyCode::Enter, KeyCode::F10]) {
            Some(0) => {
                self.paused = false;
                game.cues.push("ui_resume");
                Next::Stay
            }
            Some(_) => {
                game.cues.push("ui_click");
                Next::NewIsland { land: false }
            }
            None => Next::Stay,
        }
    }

    fn over_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        self.step(game, &Orders::default(), dt);
        self.draw_island(game);
        let (sw, sh) = (screen_width(), screen_height());
        let Some(s) = &game.world.spy else { return Next::NewIsland { land: false } };
        let won = s.end == Some(End::Extracted);
        let a = (self.t / 1.5).min(1.0);
        draw_rectangle(0.0, 0.0, sw, sh, if won { Color::new(0.02, 0.07, 0.08, 0.72 * a) } else { Color::new(0.10, 0.02, 0.02, 0.72 * a) });
        if self.t < 1.2 {
            return Next::Stay;
        }
        mid_text(if won { "EXTRACTED" } else { "YOU DIED" }, sw * 0.5, sh * 0.27, 64.0, if won { GOLD } else { RED });
        mid_text(&format!("{} on day {}, {}", s.fate, game.world.day(), clock_text(game.world.time_of_day())), sw * 0.5, sh * 0.27 + 38.0, 22.0, CREAM);
        let mins = (game.world.time - s.landed) / 60.0;
        let rows = [
            ("Data shard", if !s.shard.taken { "not found" } else if won { "brought out" } else { "lost with you" }.to_string()),
            ("Time on the island", format!("{:.0} min {:02.0} s", mins.floor(), (mins.fract() * 60.0).floor())),
            ("Shots fired", s.shots.to_string()),
            ("Animals killed", s.kills.to_string()),
        ];
        for (k, (a, b)) in rows.iter().enumerate() {
            let y = sh * 0.27 + 86.0 + k as f32 * 28.0;
            let m = measure_text(a, None, 20, 1.0);
            text(a, sw * 0.5 - 14.0 - m.width, y, 20.0, DIM);
            text(b, sw * 0.5 + 14.0, y, 20.0, CREAM);
        }
        match self.two(sh * 0.27 + 214.0, ["Try again on a new island", "Main menu"], [KeyCode::Enter, KeyCode::Escape]) {
            Some(k) => {
                game.cues.push("ui_click");
                Next::NewIsland { land: k == 0 }
            }
            None => Next::Stay,
        }
    }

    // ---------------------------------------------------------------- for pictures

    /// Sets a scene for `--screenshot` (ISLA_SPY): menu, menu-phone, talk, choice, land, play, aim, room, scan, prone, dodge, map,
    /// dock, pause, dead or won.
    pub fn stage(what: &str, game: &mut Game) -> Front {
        let mut f = Front::new(what == "menu-phone");
        f.live = false;
        match what {
            "menu" | "menu-phone" => return f,
            "talk" | "choice" => {
                f.go(Stage::Talk);
                f.said = 1e6;
                if what == "choice" {
                    if let Some((id, _)) = f.script.lines.iter().find(|l| l.1.next.len() > 1) {
                        f.line = id.clone();
                    }
                }
                return f;
            }
            _ => {}
        }
        f.land(game);
        f.keys = what == "land";
        game.world.stage_spy(what);
        if let Some(s) = &game.world.spy {
            (game.cam.x, game.cam.y) = (s.x, s.y);
        }
        f.map = what == "map";
        f.paused = what == "pause";
        if what == "map" {
            f.marks.push((WORLD_W * 0.4, WORLD_H * 0.55));
        }
        f
    }
}

fn label(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    draw_rectangle(x - m.width * 0.5 - 5.0, y - size * 0.75, m.width + 10.0, size, Color::new(0.04, 0.07, 0.08, 0.75));
    mid_text(s, x, y, size, col);
}

fn gauge(x: f32, y: f32, w: f32, h: f32, f: f32, col: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(x, y, w * f.clamp(0.0, 1.0), h, col);
    draw_rectangle_lines(x, y, w, h, 2.0, Color::new(0.0, 0.0, 0.0, 0.6));
}

/// The scanner's face, its bottom right corner at (x1, y1): how near the shard is, or the time to the boat.
fn scanner(game: &Game, s: &Spy, x1: f32, y1: f32) {
    let w = &game.world;
    let (pw, ph) = (236.0, 132.0);
    let (x, y) = (x1 - pw, y1 - ph);
    if let Some(b) = s.boat {
        panel(x, y, pw, ph);
        let coming = w.time < b.comes;
        let left = if coming { b.comes - w.time } else { b.leaves - w.time }.max(0.0);
        text(if coming { "BOAT ARRIVES IN" } else { "BOAT LEAVES IN" }, x + 14.0, y + 28.0, 18.0, if coming { CREAM } else { RED });
        text(&format!("{}:{:02}", left as u32 / 60, left as u32 % 60), x + 14.0, y + 76.0, 52.0, CYAN);
        text(&format!("Dock, map square {}", w.dock_square()), x + 14.0, y + 112.0, 18.0, CREAM);
        return;
    }
    if s.shard.taken {
        panel(x, y, pw, ph);
        text("SHARD SECURED", x + 14.0, y + 28.0, 18.0, CYAN);
        for (k, l) in ["Radio for extraction:", "scanner in hand (4),", "then left click."].iter().enumerate() {
            text(l, x + 14.0, y + 58.0 + k as f32 * 22.0, 18.0, CREAM);
        }
        return;
    }
    let d = dist(s.x, s.y, s.shard.x, s.shard.y);
    let far = d > PING_RANGE;
    if !far && s.tool != Tool::Scanner {
        return;
    }
    panel(x, y, pw, ph);
    if far {
        // only a rough idea of the way, wavering
        text("SIGNAL FAR OFF", x + 14.0, y + 28.0, 18.0, DIM);
        let a = (s.shard.y - s.y).atan2(s.shard.x - s.x) + 0.35 * (game.t * 0.4).sin();
        let c = vec2(x + pw * 0.5, y + 80.0);
        draw_circle_lines(c.x, c.y, 38.0, 2.0, Color::new(0.38, 0.88, 0.92, 0.25));
        draw_arc(c.x, c.y, 30, 38.0, a.to_degrees() - 40.0, 6.0, 80.0, Color::new(0.38, 0.88, 0.92, 0.8));
        return;
    }
    let near = 1.0 - (d / PING_RANGE).sqrt();
    let flash = (1.0 - s.pinged / 0.25).max(0.0);
    text(if s.shard.found { "SHARD IN THIS ROOM" } else { "SHARD SIGNAL" }, x + 14.0, y + 28.0, 18.0, CREAM);
    draw_circle(x + pw - 22.0, y + 22.0, 7.0, Color::new(0.38, 0.88, 0.92, 0.2 + 0.8 * flash));
    let n = 20;
    for k in 0..n {
        let f = k as f32 / n as f32;
        let h = 10.0 + 34.0 * f;
        draw_rectangle(x + 14.0 + k as f32 * 10.5, y + 88.0 - h, 8.0, h, if f < near { Color::new(0.38, 0.88, 0.92, 0.55 + 0.45 * flash) } else { Color::new(1.0, 1.0, 1.0, 0.1) });
    }
    text(&format!("{:.0}%", near * 100.0), x + 14.0, y + 116.0, 20.0, CYAN);
    if w.indoors(s.x, s.y) && !s.shard.found {
        text("click: scan room", x + 72.0, y + 115.0, 17.0, DIM);
    }
}

/// Darkens everything he isn't looking at.
fn shade(world: &World, cam: &Cam, s: &Spy) {
    let sight = world.spy_sight();
    let half = world.spy_angle();
    let c = cam.to_screen(s.x, s.y);
    let z = cam.zoom;
    let far = screen_width().max(screen_height()) * 1.6;
    // how far he sees each way: along the cone as far as the walls let him, elsewhere just round about
    const IN: usize = 72;
    const OUT: usize = 48;
    let mut rim: Vec<(f32, f32)> = Vec::with_capacity(IN + OUT + 4);
    let close = |a: f32| world.spy_ray(a, NEAR);
    for k in 0..=IN {
        let a = s.aim - half + 2.0 * half * k as f32 / IN as f32;
        rim.push((a, world.spy_ray(a, sight)));
    }
    for k in 0..=OUT {
        let a = s.aim + half + 0.03 + (std::f32::consts::TAU - 2.0 * half - 0.06) * k as f32 / OUT as f32;
        rim.push((a, close(a)));
    }
    rim.push(rim[0]);
    let mut vertices: Vec<Vertex> = Vec::with_capacity(rim.len() * 4);
    let mut indices: Vec<u16> = Vec::with_capacity(rim.len() * 18);
    let ink = |a: f32| Color::new(0.01, 0.03, 0.05, a);
    for &(a, r) in &rim {
        // (a soft edge, then the dark)
        for (r, o) in [((r - 26.0).max(r * 0.55), 0.0), (r, UNSEEN * 0.8), (r + 14.0, UNSEEN), (far / z, UNSEEN)] {
            vertices.push(Vertex::new(c.x + a.cos() * r * z, c.y + a.sin() * r * z, 0.0, 0.0, 0.0, ink(o)));
        }
    }
    for k in 0..rim.len() as u16 - 1 {
        for j in 0..3 {
            let (p, q) = (k * 4 + j, (k + 1) * 4 + j);
            indices.extend([p, p + 1, q, q, p + 1, q + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// What lies on the ground for him, the boat, and the man himself (called by `draw_world`, under the trees).
pub fn draw_spy(world: &World, cam: &Cam, t: f32) {
    let Some(s) = &world.spy else { return };
    let z = cam.zoom;
    for a in s.ammo.iter().filter(|a| world.spy_sees(a.x, a.y, 4.0)) {
        let p = cam.to_screen(a.x, a.y);
        draw_ellipse(p.x + 1.5 * z, p.y + 2.5 * z, 8.0 * z, 5.0 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
        draw_rectangle(p.x - 7.0 * z, p.y - 4.5 * z, 14.0 * z, 9.0 * z, Color::from_rgba(92, 98, 62, 255));
        draw_rectangle(p.x - 7.0 * z, p.y - 4.5 * z, 14.0 * z, 2.5 * z, Color::from_rgba(122, 128, 84, 255));
        draw_rectangle(p.x - 1.5 * z, p.y - 2.0 * z, 3.0 * z, 5.0 * z, Color::from_rgba(214, 170, 72, 255));
    }
    if s.shard.found && !s.shard.taken {
        let p = cam.to_screen(s.shard.x, s.shard.y);
        let glow = 0.5 + 0.3 * (t * 3.0).sin();
        draw_circle(p.x, p.y, 15.0 * z, Color::new(0.3, 0.9, 1.0, 0.18 * glow));
        draw_circle(p.x, p.y, 9.0 * z, Color::new(0.3, 0.9, 1.0, 0.3 * glow));
        let q = |x: f32, y: f32| vec2(p.x + x * z, p.y + y * z);
        draw_triangle(q(0.0, -9.0), q(4.5, 0.0), q(-4.5, 0.0), Color::from_rgba(150, 240, 250, 255));
        draw_triangle(q(-4.5, 0.0), q(4.5, 0.0), q(1.0, 8.0), Color::from_rgba(70, 180, 205, 255));
    }
    if let (Some(b), Some(p)) = (s.boat, world.nav.as_ref().and_then(|n| n.ruins.piers.first())) {
        // it comes in from the open sea, lies alongside, and goes out again
        let out = ((b.comes - world.time) / BOAT_SAIL).max(0.0);
        if out < 1.0 {
            crate::ruins_art::pickup_boat(p, cam, out * out * 900.0);
        }
    }
    if s.end == Some(End::Extracted) {
        return;
    }
    let p = cam.to_screen(s.x, s.y);
    let h = TALL * z;
    draw_ellipse(p.x, p.y + h * 0.30, h * 0.26, h * 0.12, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    let row = if s.end.is_some() { 3 } else if s.swimming { 5 } else {
        match s.stance {
            Stance::Prone => 3,
            _ if s.reload_t > 0.0 => 4,
            Stance::Crouched => 2,
            // (one still for each way he faces, so his stride is two of them by turns)
            _ if s.moving && (s.sprinting || (t * 5.0).fract() < 0.5) => 1,
            _ => 0,
        }
    };
    // (winding up to fan the revolver, he shakes, harder and harder)
    let shake = if s.fanning { 1.0 } else { s.fan_t / FAN_READY } * h * 0.045;
    let p = vec2(p.x + (t * 71.0).sin() * shake, p.y + (t * 93.0).cos() * shake);
    for d in &s.dazed {
        if let Some(q) = world.get(d.0).filter(|q| world.spy_sees(q.x, q.y, q.radius())) {
            // stars before its eyes
            let r = q.radius() * q.draw_scale();
            let o = cam.to_screen(q.x + q.heading.cos() * r, q.y + q.heading.sin() * r);
            for k in 0..4 {
                let a = t * 7.0 + k as f32 * std::f32::consts::FRAC_PI_2;
                draw_circle(o.x + a.cos() * r * 0.7 * z, o.y - r * 0.5 * z + a.sin() * r * 0.25 * z, (r * 0.09).max(1.6) * z, Color::new(1.0, 0.92, 0.5, 0.95));
            }
        }
    }
    let (cx, cy) = (s.aim.cos(), s.aim.sin());
    let (col, flip) = if cx.abs() > cy.abs() * 0.8 { (1, cx < 0.0) } else { (if cy > 0.0 { 0 } else { 2 }, false) };
    let src = Rect::new(col as f32 * 84.0, row as f32 * 68.0, 84.0, 68.0);
    let bob = if s.moving && s.end.is_none() { (t * if s.sprinting { 17.0 } else { 11.0 }).sin() * h * 0.03 } else { 0.0 };
    let (dh, dw) = (h * 1.28, h * 1.28 * 84.0 / 68.0);
    let roll = if s.dodge_t > 0.0 { s.dodge_t / 0.38 * std::f32::consts::TAU * if flip { 1.0 } else { -1.0 } } else { 0.0 };
    let tint = if s.end.is_some() { Color::new(0.75, 0.5, 0.5, 1.0) } else if s.hurt < 0.25 { Color::new(1.0, 0.55, 0.5, 1.0) } else { WHITE };
    draw_texture_ex(&picture(false), p.x - dw * 0.5, p.y - dh * 0.5 + bob, tint, DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(src), rotation: roll, flip_x: flip, ..Default::default() });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way through the dialogue leads to the start of the mission.
    #[test]
    fn the_dialogue_always_reaches_the_mission() {
        let s = Script::load();
        let mut open = vec![(s.start.clone(), 0)];
        let mut ends = 0;
        while let Some((id, n)) = open.pop() {
            assert!(n < 50, "it goes round in circles");
            let l = &s.lines[&id];
            assert!(l.speaker == "spy" || l.speaker == "supervisor");
            if l.end || l.next.is_empty() {
                assert!(l.end, "{id} leads nowhere");
                ends += 1;
                continue;
            }
            open.extend(s.choices(&id, &[]).into_iter().map(|c| (c.clone(), n + 1)));
        }
        assert_eq!(ends, 3);
    }
}
