// The end of the Poacher's Tale on the screen (src/betrayal.rs): what is said, the camp behind its fence, RUN, the wrecks, dropped guns and his
// light over the sea. The words are in assets/poacher_dialogue.json: the handover and "lie low" are Jon's, never to be changed here. The fence, the
// wrecks and Sarah's picture are stand-ins until Jon has drawn them. Only draws, but for telling the world that a talk is over.

use super::*;
use crate::sim::spy::commando::squad::betrayal::{self, Act, Scene};

/// A talk: which one, how far, and how much of the line is out.
pub(super) struct Talk {
    scene: Scene,
    line: usize,
    said: f32,
    t: f32,
}

/// The camp's men are told from the rest by their numbers.
pub(super) fn of_the_camp(id: u32) -> bool {
    (0xC000_0000..0xC000_0100).contains(&id)
}

type Words = HashMap<String, Vec<(String, String)>>;

fn words(s: Scene) -> Vec<(String, String)> {
    thread_local! {
        static WORDS: Words = serde_json::from_str(include_str!("../assets/poacher_dialogue.json")).expect("the Poacher's dialogue");
    }
    let name = match s { Scene::Early => "early", Scene::Again => "again", Scene::Handover => "handover", Scene::First => "first", Scene::Port => "port", Scene::Missed => "missed" };
    WORDS.with(|w| w.get(name).cloned().unwrap_or_default())
}

fn man_face() -> Texture2D {
    thread_local! {
        static FACE: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() };
    }
    FACE.with(|c| c.get_or_init(|| load(include_bytes!("../assets/sprites/commando_face.png"))).clone())
}

/// A voice on the radio: nobody has drawn her yet.
fn sarah(r: Rect, t: f32) {
    let (cx, dark) = (r.x + r.w * 0.5, Color::new(0.10, 0.24, 0.27, 1.0));
    draw_ellipse(cx, r.y + r.h * 0.84, r.w * 0.36, r.h * 0.155, 0.0, dark);
    draw_ellipse(cx, r.y + r.h * 0.44, r.w * 0.21, r.h * 0.27, 0.0, dark);
    draw_rectangle(cx - r.w * 0.07, r.y + r.h * 0.6, r.w * 0.14, r.h * 0.2, dark);
    for j in 0..15 {
        let h = r.h * (0.03 + 0.10 * ((t * 7.0 + j as f32 * 1.9).sin() * (t * 3.1 + j as f32).cos()).abs());
        draw_rectangle(r.x + r.w * (0.14 + j as f32 * 0.05), r.y + r.h * 0.83 - h, r.w * 0.022, h * 2.0, CYAN);
    }
    for j in 0..(r.h / 4.0) as i32 {
        draw_line(r.x, r.y + j as f32 * 4.0, r.x + r.w, r.y + j as f32 * 4.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
    }
}

impl Front {
    /// Whether a talk has begun, or the world has gone on without it.
    pub(super) fn talk_begins(&mut self, w: &World) {
        let scene = w.spy.as_ref().filter(|s| s.end.is_none()).and_then(|s| s.plot()).and_then(|p| p.scene);
        if self.talk.as_ref().map(|t| t.scene) != scene {
            self.talk = scene.map(|scene| Talk { scene, line: 0, said: 0.0, t: 0.0 });
            (self.map, self.craft, self.sextant) = (self.map && scene.is_none(), self.craft && scene.is_none(), self.sextant.take().filter(|_| scene.is_none()));
        }
    }

    /// (For pictures: a line, all of it.)
    pub(super) fn stage_talk(&mut self, w: &World, line: usize) {
        self.talk_begins(w);
        if let Some(t) = self.talk.as_mut() {
            (t.line, t.said) = (line.min(words(t.scene).len() - 1), 1e6);
        }
    }

    /// The talk over the picture of the island, which stands still for it.
    pub(super) fn draw_talk(&mut self, game: &mut Game, dt: f32) {
        let Some(k) = self.talk.as_ref() else { return };
        let lines = words(k.scene);
        let Some((who, said)) = lines.get(k.line).cloned() else { return self.talk_ends(game) };
        let (sw, sh) = (screen_width(), screen_height());
        let w = (sw - 24.0).min(860.0);
        let side = 128.0;
        let rows = wrap_px(&said, w - side - 60.0, 25);
        let h = (rows.len() as f32 * 30.0 + 84.0).max(side + 24.0);
        let (x, y) = ((sw - w) * 0.5, sh - h - 28.0);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.30));
        panel(x, y, w, h);
        draw_rectangle_lines(x, y, w, h, 3.0, GOLD);
        let r = Rect::new(x + 12.0, y + 12.0, side, side);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.10, 0.12, 1.0));
        let face = |t: &Texture2D| draw_texture_ex(t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
        let name = match who.as_str() {
            "poacher" => { poacher(|c| face(&c.face)); "The Poacher" }
            "sarah" => { sarah(r, if self.live { game.t } else { 1.3 }); "Sarah, on the radio" }
            _ => { face(&man_face()); "Commando" }
        };
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.85, 0.75, 0.5, 0.6));
        let tx = r.x + side + 20.0;
        text(name, tx, y + 34.0, 20.0, if who == "sarah" { CYAN } else { GOLD });
        let k = self.talk.as_ref().unwrap();
        let mut left = k.said as usize;
        for (j, l) in rows.iter().enumerate() {
            let part: String = l.chars().take(left).collect();
            left = left.saturating_sub(l.chars().count() + 1);
            text(&part, tx, y + 66.0 + j as f32 * 30.0, 25.0, CREAM);
        }
        let all = said.chars().count() as f32;
        let whole = k.said >= all;
        if whole && (game.t * 1.5).fract() < 0.7 {
            let m = measure_text("Space or click", None, 17, 1.0);
            text("Space or click", x + w - m.width - 16.0, y + h - 12.0, 17.0, DIM);
        }
        if self.paused {
            return;
        }
        let on = k.t > 0.25 && (self.key(KeyCode::Space) || self.key(KeyCode::Enter) || self.key(KeyCode::E) || self.click());
        let k = self.talk.as_mut().unwrap();
        k.t += dt;
        // (the pause in the handover is a pause)
        k.said += dt * if said.chars().all(|c| c == '.') { 2.0 } else { TALK_SPEED };
        if on && !whole {
            k.said = all;
        } else if on {
            game.cues.push("ui_click");
            (k.line, k.said, k.t) = (k.line + 1, 0.0, 0.0);
            if k.line >= lines.len() {
                self.talk_ends(game);
            }
        }
    }

    fn talk_ends(&mut self, game: &mut Game) {
        self.talk = None;
        game.world.scene_over();
        // (kept at every turn of the tale)
        self.keep(game);
    }

    /// Ten seconds in which neither side has eyes for him.
    pub(super) fn draw_run(&self, w: &World) {
        let Some(p) = w.spy.as_ref().and_then(|s| s.plot()).filter(|p| p.act == Act::Run) else { return };
        let gone = w.time - p.since;
        let (sw, sh) = (screen_width(), screen_height());
        let beat = (gone * 9.0).sin().abs();
        let size = (sh * 0.36).min(sw * 0.36) * (1.0 + 0.5 * (1.0 - gone * 4.0).max(0.0) + 0.04 * beat);
        // (loud at first, then less in the way)
        let a = (1.0 - (gone - 2.5) / 2.0).clamp(0.38, 1.0);
        let y = sh * 0.36 + size * 0.2;
        mid_text("RUN", sw * 0.5 + 5.0, y + 5.0, size, Color::new(0.0, 0.0, 0.0, 0.6 * a));
        mid_text("RUN", sw * 0.5, y, size, Color::new(0.95, 0.16 + 0.12 * beat, 0.12, a));
        let left = (1.0 - gone / betrayal::TO_RUN).clamp(0.0, 1.0);
        gauge(sw * 0.5 - 150.0, y + 22.0, 300.0, 12.0, left, RED);
    }

    /// What he is to do next, for the line beside his eggs.
    pub(super) fn errand(&self, w: &World, s: &Spy) -> Option<String> {
        let p = s.plot()?;
        Some(match p.act {
            Act::Eggs | Act::Drawn | Act::Run => return None,
            Act::Deliver => { let q = w.nav.as_ref()?.ruins.portal?; format!("Show them {} at the portal, {}", if s.tale().map_or(true, |t| t.wants.is_empty()) { "the eggs" } else { "the eggs and the blood" }, square(q.x, q.y)) }
            Act::Hunted if !p.told => "Get out of their sight".into(),
            Act::Hunted if !p.port_told => "Lie low until Sarah calls".into(),
            Act::Hunted => format!("{}: signal from the pier, {}, after dark", if p.missed > 0 { "Last boat" } else { "The boat" }, w.dock_square()),
        })
    }

    /// The guns he has taken, to the right of his toolbar.
    pub(super) fn taken_guns(&self, s: &Spy) {
        let Some(p) = s.plot() else { return };
        let last = self.slots()[7];
        let mut x = last.x + last.w + 6.0;
        for g in (0..2).filter(|g| p.owns[*g]) {
            let on = s.gun() == Some(g);
            panel(x, last.y, last.w, last.h);
            if on {
                draw_rectangle_lines(x, last.y, last.w, last.h, 4.0, GOLD);
            }
            show(TOOLS[g], Rect::new(x + 8.0, last.y + 10.0, last.w - 16.0, 38.0), WHITE);
            text(["9", "0"][g], x + 5.0, last.y + 14.0, 16.0, DIM);
            mid_text(&format!("{} / {}", s.loaded[g], s.spare[g]), x + last.w * 0.5, last.y + last.h - 7.0, 15.0, if on { GOLD } else { CREAM });
            x += last.w + 6.0;
        }
    }
}

// -------------------------------------------------------------------- on the island

/// Guns that dead commandos have dropped, the wrecks, and the camp (called by `draw_world`, under the trees).
pub fn draw_tale(world: &World, cam: &Cam, t: f32) {
    let z = cam.zoom;
    let near = |x: f32, y: f32, r: f32| { let p = cam.to_screen(x, y); p.x > -r * z && p.y > -r * z && p.x < screen_width() + r * z && p.y < screen_height() + r * z };
    let me = world.spy.as_ref().filter(|s| s.end.is_none() && !world.watching());
    if let Some(k) = &world.camp {
        for w in k.wrecks.iter().filter(|w| near(w.x, w.y, 120.0)) {
            wreck(cam.to_screen(w.x, w.y), z, w.a, w.boat);
        }
        if k.up && near(k.at.0, k.at.1, betrayal::FENCE + 60.0) {
            fence(k.at, cam);
            let mut men: Vec<&Spy> = k.men.iter().map(|m| &**m).filter(|m| me.map_or(true, |_| world.spy_sees(m.x, m.y, 8.0))).collect();
            men.sort_by(|a, b| a.y.total_cmp(&b.y));
            for m in men {
                draw_man(world, m, cam, t);
            }
        }
    }
    for d in world.dropped.iter().filter(|d| near(d.x, d.y, 30.0) && me.map_or(true, |_| world.spy_sees(d.x, d.y, 4.0))) {
        let p = cam.to_screen(d.x, d.y);
        let (src, w) = [(TOOLS[0], 17.0), (TOOLS[1], 34.0)][d.gun.min(1)];
        let h = w * src.h / src.w;
        let turn = (d.x * 0.7 + d.y * 1.3).sin() * 0.9;
        let put = |dx: f32, tint: Color| draw_texture_ex(&picture(true), p.x + (dx - w * 0.5) * z, p.y + (dx - h * 0.5) * z, tint, DrawTextureParams { dest_size: Some(vec2(w * z, h * z)), source: Some(src), rotation: turn, ..Default::default() });
        put(1.5, Color::new(0.0, 0.0, 0.0, 0.4));
        put(0.0, WHITE);
        if d.rounds == 0 {
            continue;
        }
        // (a glint, so that it is found in the grass)
        let a = ((t * 2.2 + d.x).sin() - 0.6).max(0.0) * 2.0;
        draw_circle(p.x + w * 0.25 * z, p.y - 2.0 * z, 1.8 * z, Color::new(1.0, 0.95, 0.75, a));
    }
}

/// The posts of the repulsor fence. Its light is `draw_fence_light`.
fn fence(at: (f32, f32), cam: &Cam) {
    let z = cam.zoom;
    for j in 0..POSTS {
        let a = j as f32 / POSTS as f32 * std::f32::consts::TAU;
        let p = cam.to_screen(at.0 + a.cos() * betrayal::FENCE, at.1 + a.sin() * betrayal::FENCE);
        draw_ellipse(p.x + 2.0 * z, p.y + 3.0 * z, 7.0 * z, 4.0 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(p.x - 3.5 * z, p.y - 18.0 * z, 7.0 * z, 21.0 * z, Color::from_rgba(38, 44, 48, 255));
        draw_rectangle(p.x - 2.0 * z, p.y - 16.0 * z, 4.0 * z, 9.0 * z, CYAN);
    }
}

const POSTS: usize = 16;

/// The field between the posts, over the dark; and his light, flashed out to sea.
pub(super) fn draw_fence_light(world: &World, cam: &Cam, s: &Spy, t: f32) {
    let z = cam.zoom;
    if let Some(k) = world.camp.as_ref().filter(|k| k.up && dist(k.at.0, k.at.1, s.x, s.y) < 1400.0) {
        let post = |j: usize| { let a = j as f32 / POSTS as f32 * std::f32::consts::TAU; cam.to_screen(k.at.0 + a.cos() * betrayal::FENCE, k.at.1 + a.sin() * betrayal::FENCE) - vec2(0.0, 12.0 * z) };
        for j in 0..POSTS {
            let (a, b) = (post(j), post(j + 1));
            let beat = 0.7 + 0.3 * (t * 5.0 + j as f32 * 2.4).sin();
            draw_line(a.x, a.y, b.x, b.y, 9.0 * z, Color::new(0.30, 0.85, 1.0, 0.10 * beat));
            for d in [-5.0, 0.0, 5.0] {
                draw_line(a.x, a.y + d * z, b.x, b.y + d * z, 1.3 * z, Color::new(0.55, 0.95, 1.0, 0.45 * beat));
            }
            draw_circle(a.x, a.y, 5.0 * z, Color::new(0.55, 0.95, 1.0, 0.35));
        }
    }
    let Some(b) = s.boat.filter(|b| !b.air && s.plot().is_some()) else { return };
    let since = world.time - (b.comes - betrayal::BOAT_TAKES);
    // (three long flashes)
    if (0.0..3.6).contains(&since) && (since / 1.2).fract() < 0.55 {
        let Some(sea) = world.nav.as_ref().and_then(|n| n.ruins.piers.first()).map(|p| { let (a, b) = (p.to_world(0.0, 0.0), p.to_world(0.0, 100.0)); (b.1 - a.1).atan2(b.0 - a.0) }) else { return };
        let p = cam.to_screen(s.x, s.y);
        for (wide, a) in [(0.20, 0.10), (0.12, 0.14), (0.05, 0.22)] {
            let q = |d: f32| vec2(p.x + (sea + d).cos() * 520.0 * z, p.y + (sea + d).sin() * 520.0 * z);
            draw_triangle(p, q(-wide), q(wide), Color::new(1.0, 0.95, 0.70, a));
        }
        draw_circle(p.x, p.y, 16.0 * z, Color::new(1.0, 0.95, 0.75, 0.4));
    }
}

fn wreck(p: Vec2, z: f32, a: f32, boat: bool) {
    let q = |x: f32, y: f32| vec2(p.x + (x * a.cos() - y * a.sin()) * z, p.y + (x * a.sin() + y * a.cos()) * z);
    let bar = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32, col: Color| { let (b, c) = (q(x0, y0), q(x1, y1)); draw_line(b.x, b.y, c.x, c.y, w * z, col) };
    let turn = a.to_degrees();
    let (soot, hull, rust, ink) = (Color::new(0.05, 0.05, 0.05, 0.30), Color::from_rgba(66, 72, 68, 255), Color::from_rgba(122, 74, 48, 255), Color::from_rgba(24, 27, 28, 255));
    for (x, y, r) in [(0.0, 0.0, 62.0), (30.0, 12.0, 44.0), (-34.0, -8.0, 40.0)] {
        let c = q(x, y);
        draw_circle(c.x, c.y, r * z, Color { a: soot.a * 0.6, ..soot });
    }
    if boat {
        // on her side, her bottom torn open
        let rim = [(-62.0, -15.0), (30.0, -20.0), (66.0, 0.0), (30.0, 20.0), (-62.0, 17.0)];
        for (grow, col) in [(1.07, ink), (1.0, Color::from_rgba(96, 108, 112, 255)), (0.80, Color::from_rgba(70, 58, 46, 255))] {
            for j in 1..4 {
                draw_triangle(q(rim[0].0 * grow, rim[0].1 * grow), q(rim[j].0 * grow, rim[j].1 * grow), q(rim[j + 1].0 * grow, rim[j + 1].1 * grow), col);
            }
        }
        for x in [-36.0, -14.0, 30.0] {
            bar(x, -15.0, x, 15.0, 4.0, Color::from_rgba(110, 92, 70, 255));
        }
        let hole = [(2.0, -22.0), (10.0, -4.0), (4.0, 6.0), (18.0, 22.0), (24.0, 2.0), (18.0, -23.0)];
        for j in 1..5 {
            draw_triangle(q(hole[0].0, hole[0].1), q(hole[j].0, hole[j].1), q(hole[j + 1].0, hole[j + 1].1), ink);
        }
        bar(-70.0, 30.0, -46.0, 38.0, 5.0, rust);
        bar(28.0, 34.0, 52.0, 30.0, 4.0, rust);
        return;
    }
    // a helicopter, its tail broken off and its blades about
    let c = q(0.0, 0.0);
    draw_ellipse(c.x, c.y, 39.0 * z, 20.0 * z, turn, ink);
    draw_ellipse(c.x, c.y, 36.0 * z, 17.0 * z, turn, hull);
    let c = q(8.0, 3.0);
    draw_ellipse(c.x, c.y, 16.0 * z, 9.0 * z, turn, ink);
    let c = q(-23.0, 0.0);
    draw_ellipse(c.x, c.y, 11.0 * z, 11.0 * z, turn, Color::from_rgba(58, 82, 90, 255));
    bar(-30.0, -6.0, -18.0, 5.0, 1.2, Color::new(0.8, 0.9, 0.9, 0.7));
    bar(-22.0, -9.0, -25.0, 8.0, 1.2, Color::new(0.8, 0.9, 0.9, 0.5));
    bar(46.0, 10.0, 88.0, 27.0, 10.0, ink);
    bar(47.0, 10.5, 87.0, 26.5, 7.0, hull);
    bar(80.0, 12.0, 92.0, 40.0, 7.0, rust);
    bar(-4.0, 0.0, -46.0, -44.0, 4.0, ink);
    bar(0.0, 0.0, 26.0, -52.0, 4.0, ink);
    bar(-30.0, 38.0, 14.0, 46.0, 4.0, ink);
    let c = q(0.0, 0.0);
    draw_circle(c.x, c.y, 5.0 * z, rust);
}
