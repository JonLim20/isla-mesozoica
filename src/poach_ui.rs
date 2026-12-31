// The Poacher's Tale on the screen: the choice of a contract, the eggs in hand, his part of the toolbar, and his snares, meat and glowing
// eggs on the ground. The egg, the snare and the meat are stand-ins until Jon has drawn them. Only draws, but for the choice itself.

use super::*;
use crate::sim::spy::commando::squad::betrayal::Act;
use crate::sim::spy::poach::{self, CONTRACTS};

/// His toolbar.
pub(super) const HIS_BAR: [Slot; 8] = [Slot::Hold(Tool::Bow), Slot::Hold(Tool::Binoculars), Slot::Snare, Slot::Meat, Slot::Bandage, Slot::Food, Slot::Water, Slot::Lamp];
pub(super) const HIS_BAR_SLOT: u32 = 14;
/// Where his run goes: beside the Spy's, so that one tale doesn't take the other's place.
pub(super) const POACHER_SLOT: u32 = 13;

/// How long a contract takes, as said before it begins: about two eggs a day, and 25 minutes to a day (Jon's own runs).
const TAKES: [&str; 3] = ["about 1 to 1½ hours", "about 2½ hours", "about 3½ to 4 hours"];
/// How far off an egg's glow is seen in the dark of night*.
const GLOWS: f32 = 1000.0;

const GLOW: Color = Color { r: 0.62, g: 1.0, b: 0.55, a: 1.0 };

pub(super) fn whole() -> Texture2D {
    thread_local! {
        static WHOLE: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() };
    }
    WHOLE.with(|c| c.get_or_init(|| load(include_bytes!("../assets/sprites/poacher_whole.png"))).clone())
}

/// A stand-in egg, `h` high.
pub(super) fn egg(p: Vec2, h: f32, lit: f32) {
    let w = h * 0.74;
    draw_ellipse(p.x, p.y, w * 0.5 + 1.0, h * 0.5 + 1.0, 0.0, Color::new(0.10, 0.20, 0.10, 0.9 * lit));
    draw_ellipse(p.x, p.y, w * 0.5, h * 0.5, 0.0, Color::new(0.50, 0.86, 0.46, lit));
    draw_ellipse(p.x - w * 0.08, p.y - h * 0.08, w * 0.34, h * 0.36, 0.0, Color::new(0.80, 1.0, 0.70, lit));
    for (x, y) in [(0.18, -0.14), (-0.20, 0.12), (0.06, 0.24), (0.24, 0.10)] {
        draw_circle(p.x + x * w, p.y + y * h, h * 0.05, Color::new(0.22, 0.50, 0.24, 0.8 * lit));
    }
}

pub(super) fn snare(c: Vec2, r: f32, col: Color) {
    draw_circle_lines(c.x, c.y, r, r * 0.22, col);
    draw_line(c.x + r * 0.7, c.y + r * 0.7, c.x + r * 1.5, c.y + r * 1.3, r * 0.2, col);
    draw_circle(c.x + r * 0.7, c.y + r * 0.7, r * 0.26, col);
}

pub(super) fn meat(c: Vec2, r: f32, raw: bool) {
    let flesh = if raw { Color::new(0.74, 0.22, 0.20, 1.0) } else { Color::new(0.50, 0.29, 0.16, 1.0) };
    draw_line(c.x - r * 1.5, c.y + r * 0.7, c.x + r * 0.4, c.y - r * 0.1, r * 0.42, Color::new(0.92, 0.88, 0.76, 1.0));
    draw_circle(c.x - r * 1.5, c.y + r * 0.7, r * 0.34, Color::new(0.92, 0.88, 0.76, 1.0));
    draw_ellipse(c.x + r * 0.3, c.y - r * 0.1, r * 1.15, r * 0.85, -20.0, Color::new(0.20, 0.08, 0.06, 1.0));
    draw_ellipse(c.x + r * 0.3, c.y - r * 0.1, r, r * 0.72, -20.0, flesh);
    draw_ellipse(c.x + r * 0.1, c.y - r * 0.3, r * 0.45, r * 0.25, -20.0, Color::new(1.0, 0.75, 0.62, 0.5));
}

/// His snares and the meat on the ground.
pub(super) fn draw_laid(world: &World, s: &Spy, cam: &Cam) {
    let Some(g) = s.bag() else { return };
    let z = cam.zoom;
    for t in g.laid.iter().filter(|t| dist(t.x, t.y, s.x, s.y) < 60.0 || world.spy_sees(t.x, t.y, 4.0)) {
        let p = cam.to_screen(t.x, t.y);
        snare(p + vec2(1.0, 1.5) * z, 7.0 * z, Color::new(0.0, 0.0, 0.0, 0.35));
        snare(p, 7.0 * z, Color::new(0.84, 0.78, 0.46, 1.0));
    }
    for b in g.bait.iter().filter(|b| dist(b.x, b.y, s.x, s.y) < 60.0 || world.spy_sees(b.x, b.y, 4.0)) {
        meat(cam.to_screen(b.x, b.y), 5.5 * z, b.raw);
    }
}

/// A drop of blood*.
fn drop(p: Vec2, r: f32) {
    let red = Color::new(0.80, 0.08, 0.10, 1.0);
    draw_circle(p.x, p.y + r * 0.35, r * 0.75, red);
    draw_triangle(vec2(p.x, p.y - r * 1.25), vec2(p.x - r * 0.68, p.y + r * 0.08), vec2(p.x + r * 0.68, p.y + r * 0.08), red);
    draw_circle(p.x - r * 0.25, p.y + r * 0.4, r * 0.2, Color::new(1.0, 0.65, 0.62, 0.9));
}

/// The F key, beating, over the body he can take blood from now.
fn f_key(p: Vec2, t: f32) {
    let beat = 0.5 + 0.5 * (t * 6.0).sin();
    let h = 19.0 + 2.5 * beat;
    for k in 1..4 {
        let w = h + k as f32 * (3.0 + 3.0 * beat);
        draw_rectangle(p.x - w, p.y - w, w * 2.0, w * 2.0, Color::new(1.0, 0.78, 0.25, 0.13));
    }
    draw_rectangle(p.x - h, p.y - h, h * 2.0, h * 2.0, GOLD);
    draw_rectangle(p.x - h + 3.0, p.y - h + 3.0, h * 2.0 - 6.0, h * 2.0 - 6.0, Color::new(0.10, 0.07, 0.06, 1.0));
    mid_text("F", p.x - 5.0, p.y + 9.0, 32.0, WHITE);
    drop(p + vec2(9.0, 0.0), 6.0);
}

/// The glowing eggs he can see: over the dark, for they shine through it from far off. And the snare that has just gone off.
pub(super) fn draw_eggs(world: &World, cam: &Cam, s: &Spy, t: f32) {
    let z = cam.zoom;
    if let Some((x, y, age, held)) = s.bag().and_then(|g| g.sprung) {
        let p = cam.to_screen(x, y);
        mid_text(if held { "SNARED" } else { "SNARE BROKEN" }, p.x, p.y - (34.0 + 22.0 * age) * z, 22.0, Color::new(if held { 0.6 } else { 1.0 }, if held { 1.0 } else { 0.7 }, if held { 0.8 } else { 0.4 }, 1.0 - age / 1.2));
    }
    let Some(tale) = s.tale() else { return };
    // a drop of blood over the bodies the Company wants some from, and the key itself once he stands over one
    if tale.plot.act == Act::Eggs {
        let here = world.blood_at(s).map(|k| (k.x, k.y, k.sp));
        for k in world.bodies(s).filter(|k| tale.wants_of(k, world.time) && world.spy_sees(k.x, k.y, 10.0)) {
            let top = cam.to_screen(k.x, k.y - 16.0 - SPECIES[k.sp].base_radius * k.scale * 0.8);
            if here == Some((k.x, k.y, k.sp)) {
                f_key(top - vec2(0.0, 12.0), t);
            } else {
                let p = top + vec2(0.0, (t * 2.4 + k.x).sin() * 2.0 * z);
                draw_circle(p.x, p.y, 10.0 * z, Color::new(0.05, 0.08, 0.08, 0.75));
                draw_circle_lines(p.x, p.y, 10.0 * z, 1.5 * z, GOLD);
                drop(p, 5.0 * z);
            }
        }
    }
    let night = night_depth(world.time_of_day());
    let room = |x: f32, y: f32| world.nav.as_ref().and_then(|n| n.room_at(x, y));
    for e in &tale.eggs {
        let d = dist(e.x, e.y, s.x, s.y);
        let near = d < 60.0 || world.spy_sees(e.x, e.y, 5.0);
        let far = !near && d < GLOWS * night && room(e.x, e.y) == room(s.x, s.y) && !world.wall_between(e.x, e.y, s.x, s.y);
        if !near && !far {
            continue;
        }
        let p = cam.to_screen(e.x, e.y);
        let beat = 1.0 + 0.10 * (t * 1.9 + e.x).sin();
        let much = (0.7 + 0.3 * night) * if far { (1.0 - d / GLOWS).clamp(0.15, 1.0) } else { 1.0 };
        for (r, a) in [(46.0, 0.05), (32.0, 0.08), (20.0, 0.13), (12.0, 0.20)] {
            draw_circle(p.x, p.y, r * z * beat * (0.7 + 0.5 * night), Color::new(GLOW.r, GLOW.g, GLOW.b, a * much * 1.6));
        }
        egg(p, 13.0 * z, if far { 0.55 + 0.45 * much } else { 1.0 });
    }
}

impl Front {
    /// The eggs he has of those he is to bring, beside the clock; and what he is to do next.
    pub(super) fn draw_haul(&self, w: &World, s: &Spy, x: f32) {
        let Some(t) = s.tale() else { return };
        let said = format!("{} of {}", t.got.min(t.contract), t.contract);
        let m = measure_text(&said, None, 20, 1.0);
        panel(x, 12.0, m.width + 48.0, 32.0);
        egg(vec2(x + 18.0, 28.0), 20.0, 1.0);
        text(&said, x + 34.0, 34.0, 20.0, if t.eggs_done() { GOLD } else { CREAM });
        let x = x + m.width + 54.0;
        let (have, all) = t.blood_count();
        if t.counts_blood() {
            let said = format!("{have} of {all}");
            let m = measure_text(&said, None, 20, 1.0);
            panel(x, 12.0, m.width + 48.0, 32.0);
            drop(vec2(x + 20.0, 28.0), 8.0);
            text(&said, x + 36.0, 34.0, 20.0, if t.blood_done() { GOLD } else { CREAM });
        }
        let said = match s.boat {
            Some(b) => {
                let at = |t: f32| clock_text((w.time_of_day() + (t - w.time) / DAY_SECONDS).rem_euclid(1.0));
                Some(if w.time >= b.comes { format!("The boat is at the pier: {:.0} seconds", (b.leaves - w.time).max(0.0)) } else { format!("Wait by the pier: the boat comes at {}", at(b.comes)) })
            }
            None => self.errand(w, s),
        };
        if let Some(said) = said {
            let m = measure_text(&said, None, 20, 1.0);
            let x = 512.0f32.min(screen_width() - m.width - 34.0); // (right of the recording's note, clear of the tips)
            panel(x, 12.0, m.width + 20.0, 32.0);
            text(&said, x + 10.0, 34.0, 20.0, GOLD);
        }
    }

    /// What the Company wants, on his map: the eggs, and whose blood, ticked off as he gets it.
    pub(super) fn wanted(&self, s: &Spy) {
        let Some(t) = s.tale().filter(|t| t.counts_blood()) else { return };
        // (right of the map, in the space its square leaves)
        let (w, line) = (152.0, 21.0);
        let h = 74.0 + (t.wants.len() + 1) as f32 * line;
        let (x, y) = (screen_width() - w - 6.0, (screen_height() - h) * 0.5);
        panel(x, y, w, h);
        text("Wanted", x + 10.0, y + 25.0, 20.0, GOLD);
        text("No animal twice", x + 10.0, y + 43.0, 14.0, DIM);
        let named = |sp: usize| if sp == TREX { "T. rex" } else { SPECIES[sp].name };
        let rows = std::iter::once(("Glowing eggs", t.got.min(t.contract), t.contract)).chain(t.wants.iter().map(|q| (named(q.0), t.blood_of(q.0).min(q.1), q.1)));
        for (j, (name, have, of)) in rows.enumerate() {
            // (the eggs, a gap, and then whose blood)
            let y = y + 66.0 + j as f32 * line + if j > 0 { 8.0 } else { 0.0 };
            let col = if have >= of { GOLD } else { CREAM };
            text(name, x + 10.0, y, 16.0, col);
            let said = format!("{have}/{of}");
            text(&said, x + w - 10.0 - measure_text(&said, None, 16, 1.0).width, y, 16.0, col);
            if j == 0 {
                draw_line(x + 10.0, y + 9.0, x + w - 10.0, y + 9.0, 1.0, DIM);
            }
        }
    }

    /// His own places on the toolbar: the picture, and the words under it.
    pub(super) fn his_slot(&self, s: &Spy, what: Slot, c: Vec2) -> String {
        let k = &s.kit;
        match what {
            Slot::Snare => {
                let n = s.bag().map_or(0, |g| g.snares);
                snare(c, 12.0, if n > 0 { Color::new(0.84, 0.78, 0.46, 1.0) } else { Color::new(0.55, 0.55, 0.55, 0.7) });
                format!("Snare {n}/{}", poach::MOST_SNARES)
            }
            Slot::Meat => {
                meat(c, 11.0, true);
                format!("Raw {}/{}", k.raw, poach::MOST_RAW)
            }
            _ => {
                let col = if k.lamp_on { Color::new(1.0, 0.92, 0.60, 1.0) } else { Color::new(0.50, 0.53, 0.50, 1.0) };
                draw_rectangle(c.x - 18.0, c.y - 5.0, 22.0, 10.0, Color::new(0.24, 0.27, 0.25, 1.0));
                draw_rectangle(c.x + 4.0, c.y - 8.0, 8.0, 16.0, Color::new(0.38, 0.42, 0.38, 1.0));
                draw_rectangle(c.x + 12.0, c.y - 8.0, 3.0, 16.0, col);
                format!("{:.0}%", k.lamp * 100.0)
            }
        }
    }

    /// Before he goes: how many eggs, what that means in hours, and that death is final (Jon). Plain words, until Jon's opening is written.
    pub(super) fn contracts(&mut self, game: &mut Game) -> Next {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.9));
        let w = 620.0f32.min(sw - 24.0);
        let x = (sw - w) * 0.5;
        let mut y = (sh * 0.5 - 300.0).max(8.0);
        mid_text("The Poacher's Tale", sw * 0.5, y + 32.0, 38.0, GOLD);
        mid_text("Bring the Company glowing predator eggs, and blood samples. How many eggs?", sw * 0.5, y + 64.0, 21.0, CREAM);
        y += 88.0;
        let mut pick = None;
        for (k, n) in CONTRACTS.iter().enumerate() {
            let r = Rect::new(x, y, w, 62.0);
            self.button(r, "", GOLD);
            for j in 0..n / 6 {
                egg(vec2(r.x + 26.0 + j as f32 * 20.0, r.y + 31.0), 26.0, 1.0);
            }
            text(&format!("[{}]  {n} eggs{}", k + 1, if k == 1 && w > 560.0 { ", the usual contract" } else { "" }), r.x + 96.0, r.y + 38.0, 24.0, if over(r) { GOLD } else { CREAM });
            let m = measure_text(TAKES[k], None, 20, 1.0);
            text(TAKES[k], r.x + r.w - m.width - 16.0, r.y + 38.0, 20.0, CREAM);
            if self.t > 0.25 && ((over(r) && self.click()) || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][k])) {
                pick = Some(*n);
            }
            y += 72.0;
        }
        y += 14.0;
        for (k, l) in ["Death is final. The run saves itself as you play, so you can leave and carry on another day.", "A T. rex's or a Carnotaurus's egg counts as two.", "Whatever you choose, take blood [F] from the bodies of two of each carnivore, and of one Brachiosaurus, Ankylosaurus, Triceratops and Stegosaurus. All different animals.", "The hours above are for the eggs. Allow about 2 for the blood, most of it while you look for eggs.", "When you have it all, take it to the Company's men at the portal."].iter().enumerate() {
            for q in wrap_px(l, w, 19) {
                mid_text(&q, sw * 0.5, y + 6.0, 19.0, if k == 0 { GOLD } else { CREAM });
                y += 24.0;
            }
            y += 4.0;
        }
        let back = Rect::new(sw * 0.5 - 90.0, y + 10.0, 180.0, 42.0);
        self.button(back, "[Esc] Back", CREAM);
        if (over(back) && self.click()) || self.key(KeyCode::Escape) {
            self.signing = false;
            game.cues.push("ui_click");
        } else if let Some(n) = pick {
            self.signing = false;
            self.tale = Some(n);
            return self.start(game);
        }
        Next::Stay
    }
}
