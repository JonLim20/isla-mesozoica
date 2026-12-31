// How the Poacher looks: his own pictures (tools/poacher_frames.py and poacher_moves.py, from Jon's drawings), and the light and dust of his machete. Only draws.

use super::*;
use crate::sim::spy::poacher::{Blades, KATA, KATA_SECS};

pub(super) struct Poacher {
    pub walk: Texture2D,
    /// The whole of him with the bow lowered, walking, running and crouched: rows and frames as in `walk`.
    pub go: Texture2D,
    /// Crawling: 16 frames to a row, rifle, revolver, bow and scanner, each the three ways he faces.
    pub crawl: Texture2D,
    pub arms: Texture2D,
    /// Three to a row: prone, reloading, swimming, climbing, then `FALLEN` ways to lie dead.
    pub still: Texture2D,
    pub prone: Texture2D,
    pub bed: Texture2D,
    pub face: Texture2D,
    kata: Texture2D,
}

pub(super) const FALLEN: u32 = 6;
/// A cell of his other bodies and of the kata, and where his hip is in it.
pub(super) const ROOM_OF: (f32, f32) = (144.0, 136.0);
pub(super) const HIP: (f32, f32) = (72.0, 84.0);

thread_local! {
    static POACHER: std::cell::OnceCell<Poacher> = const { std::cell::OnceCell::new() };
}

pub(super) fn poacher<T>(f: impl FnOnce(&Poacher) -> T) -> T {
    POACHER.with(|c| {
        f(c.get_or_init(|| Poacher {
            walk: load(include_bytes!("../assets/sprites/poacher_walk.png")),
            go: load(include_bytes!("../assets/sprites/poacher_go.png")),
            crawl: load(include_bytes!("../assets/sprites/poacher_crawl.png")),
            arms: load(include_bytes!("../assets/sprites/poacher_arms.png")),
            still: load(include_bytes!("../assets/sprites/poacher.png")),
            prone: load(include_bytes!("../assets/sprites/poacher_prone.png")),
            bed: load(include_bytes!("../assets/sprites/poacher_bed.png")),
            face: load(include_bytes!("../assets/sprites/poacher_ui.png")),
            kata: load(include_bytes!("../assets/sprites/poacher_kata.png")),
        }))
    })
}

/// How his hip is carried in frame `f` of 16 as he goes (kind: walking, running, crouched; col: seen from the front, the side, behind):
/// sideways, up, and how far he tilts. As `bears` in tools/poacher_moves.py has it.
pub(super) fn carries(kind: usize, col: usize, f: usize) -> (f32, f32, f32) {
    use std::f32::consts::TAU;
    let ph = f as f32 / 16.0 * TAU;
    let up = -[1.0, 1.9, 0.6][kind] * (2.0 * (ph - [0.05, 0.17, 0.05][kind] * TAU)).cos();
    if col == 1 {
        return (0.0, up, 0.015 * (2.0 * ph).sin());
    }
    let c = (ph - 0.3 * TAU).cos() * if col == 0 { -1.0 } else { 1.0 };
    ([0.9, 0.8, 0.8][kind] * c, up, 0.022 * c)
}

/// When each of the 12 figures of the kata begins.
const BEGINS: [f32; 12] = [0.0, 0.09, 0.17, 0.26, 0.34, 0.41, 0.48, 0.56, 0.70, 0.82, 0.92, 1.10];

const STEEL: Color = Color { r: 0.95, g: 0.97, b: 1.0, a: 1.0 };
const BLOOD: Color = Color { r: 0.88, g: 0.16, b: 0.10, a: 1.0 };
const EMBER: Color = Color { r: 1.0, g: 0.66, b: 0.25, a: 1.0 };
const DUST: Color = Color { r: 0.72, g: 0.62, b: 0.46, a: 1.0 };

fn faded(c: Color, a: f32) -> Color {
    Color { a: c.a * a.clamp(0.0, 1.0), ..c }
}

/// The light a blade leaves: a crescent from `from` to `to` (radians), thin and faint where the blade was, broad and bright where it is.
/// `flat` squashes it, for a stroke that goes round him.
fn crescent(at: Vec2, far: f32, from: f32, to: f32, flat: f32, thick: f32, a: f32) {
    let n = ((to - from).abs() / 0.12).ceil().max(1.0) as i32;
    for (r, w, col, k) in [(far * 1.03, thick * 1.5, BLOOD, 0.55), (far, thick, STEEL, 0.85), (far * 1.005, thick * 0.22, WHITE, 1.0)] {
        let edge = |i: i32| {
            let u = i as f32 / n as f32;
            let b = from + (to - from) * u;
            let d = vec2(b.cos(), b.sin() * flat);
            (at + d * r, at + d * (r - w * u * u.sqrt()), u)
        };
        for i in 0..n {
            let ((p, q, u), (p1, q1, _)) = (edge(i), edge(i + 1));
            let col = faded(col, a * k * u);
            draw_triangle(p, q, p1, col);
            draw_triangle(q, q1, p1, col);
        }
    }
}

/// How far through `t` is from `a` to `b`, and how much is left of what fades for `after` seconds from then. None: not to be seen.
fn sweep(t: f32, a: f32, b: f32, after: f32) -> Option<(f32, f32)> {
    (t > a && t < b + after).then(|| (((t - a) / (b - a)).min(1.0), 1.0 - ((t - b) / after).max(0.0)))
}

/// The light of one of his three strokes, `u` through it; `faces` as in `Gait`.
pub(super) fn stroke_light(p: Vec2, h: f32, stroke: usize, u: f32, faces: usize) {
    let u = u.clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let left = 1.0 - ((u - 0.7) / 0.3).max(0.0);
    let deg = |d: f32| d.to_radians();
    let (from, to) = match (stroke, faces) {
        // (as the machete goes in `cut_down` of tools/poacher_frames.py)
        (2, 0 | 2) => (-205.0, 70.0),
        (_, 0 | 2) => (-167.0, 75.0),
        (2, 1) => (-160.0, 90.0),
        (_, 1) => (255.0, 30.0),
        (2, _) => (-10.0, -130.0),
        _ => (70.0, -180.0),
    };
    let (from, to) = if stroke == 1 { (to, from) } else { (from, to) };
    let now = from + (to - from) * e;
    let tail = now - (now - from).clamp(-120.0, 120.0);
    let (mut a, mut b) = (deg(tail), deg(now));
    if faces == 2 {
        (a, b) = (std::f32::consts::PI - a, std::f32::consts::PI - b);
    }
    let at = vec2(p.x, p.y - h * 0.12);
    if stroke == 2 {
        // (the heavy blow: a second light comes after the first, further out, and the first is broader)
        let lag = (b - a) * 0.30;
        crescent(at, h * 1.52, a - lag * 0.5, b - lag, 1.0, h * 0.20, 0.55 * left);
        crescent(at, h * 1.24, a, b, 1.0, h * 0.54, left);
        return;
    }
    crescent(at, h * 0.94, a, b, 1.0, h * 0.22, 0.8 * left);
}

/// When the heavy blow comes down, on the screen, and until when it is to be seen.
const LANDS: f32 = 0.25;
const BLOW_SHOWS: f32 = 0.95;

/// How far the view jumps when the heavy blow lands, `swung` seconds after it began.
pub(super) fn blow_shakes(b: &Blades, swung: f32) -> (f32, f32) {
    let since = swung - LANDS;
    if b.stroke != 2 || b.kata.is_some() || !(0.0..0.26).contains(&since) {
        return (0.0, 0.0);
    }
    let much = (1.0 - since / 0.26).powi(2) * if b.struck[0].is_some() { 3.6 } else { 1.8 };
    let k = (since * 78.0).cos() * much;
    (b.way.cos() * k, b.way.sin() * k + (since * 61.0).sin() * much * 0.4)
}

/// What the heavy blow does to the air and the ground: `over` false for what lies under him, true for what flies over him.
pub(super) fn draw_blow(cam: &Cam, b: &Blades, swung: f32, over: bool) {
    let since = swung - LANDS;
    if b.stroke != 2 || b.kata.is_some() || swung > BLOW_SHOWS {
        return;
    }
    let h = TALL * cam.zoom;
    let chance = |i: usize, k: f32| (i as f32 * k + 0.13).fract();
    // streaks and dust behind whoever is thrown back: they fly as soon as he strikes
    if !over {
        let u = swung / 0.7;
        let open = 1.0 - (1.0 - u.min(1.0)).powi(3);
        for &(x, y, tx, ty, r) in b.struck.iter().flatten() {
            let (p, q) = (cam.to_screen(x, y), cam.to_screen(tx, ty));
            let d = q - p;
            if d.length() < 1.0 {
                continue;
            }
            let (d, long) = (d.normalize(), d.length());
            let (n, r) = (vec2(-d.y, d.x), r * cam.zoom);
            for i in 0..5 {
                let off = n * r * (i as f32 - 2.0) * 0.42;
                let (head, tail) = (q + off - d * r * 0.4, p + off - d * (long * 0.5 + r * (0.6 + chance(i, 0.618))) + d * long * open);
                let w = n * h * 0.035;
                draw_triangle(head - w, head + w, tail, faded(if i % 2 == 0 { WHITE } else { EMBER }, 0.8 * (1.0 - u)));
            }
            for i in 0..8 {
                let v = i as f32 / 7.0;
                let at = p.lerp(q, v) + n * r * (chance(i, 0.618) - 0.5) * 1.4 + vec2(0.0, r * 0.5 - h * 0.15 * open);
                draw_circle(at.x, at.y, h * (0.05 + 0.13 * open), faded(DUST, 0.5 * (1.0 - u)));
            }
        }
    }
    if since < 0.0 {
        return;
    }
    let u = since / (BLOW_SHOWS - LANDS);
    let open = 1.0 - (1.0 - u).powi(3);
    let feet = cam.to_screen(b.at.0, b.at.1) + vec2(0.0, h * 0.26);
    let on = |a: f32, r: f32| feet + vec2(a.cos(), a.sin() * 0.72) * r;
    let ink = |a: f32| Color::new(0.10, 0.07, 0.05, a);
    if !over {
        // the ground cracks before him
        for i in 0..7 {
            let a = b.way + (i as f32 - 3.0) * 0.30;
            let long = h * (1.15 + 0.55 * chance(i, 0.618)) * (since / 0.10).min(1.0);
            let side = if i % 2 == 0 { 0.10 } else { -0.10 };
            let (p0, p1, p2, p3) = (on(a, h * 0.34), on(a + side, long * 0.55), on(a - side * 0.6, long * 0.8), on(a + side * 0.3, long));
            let dark = 0.8 * (1.0 - u * u);
            draw_line(p0.x, p0.y, p1.x, p1.y, h * 0.050, ink(dark));
            draw_line(p1.x, p1.y, p2.x, p2.y, h * 0.034, ink(dark));
            draw_line(p2.x, p2.y, p3.x, p3.y, h * 0.018, ink(dark));
        }
        // the shock goes out before him: three waves of it, each fainter
        for (lag, much) in [(0.0, 1.0), (0.05, 0.6), (0.10, 0.35)] {
            let v = ((since - lag) / 0.42).min(1.0);
            if v <= 0.0 {
                continue;
            }
            let r = h * (0.45 + 1.65 * (1.0 - (1.0 - v).powi(2)));
            let a = (1.0 - v) * much;
            let n = 18;
            for i in 0..n {
                let edge = |i: i32| {
                    let s = i as f32 / n as f32 * 2.0 - 1.0;
                    (b.way + s * 1.12, (1.0 - s * s).max(0.0))
                };
                let ((g0, k0), (g1, k1)) = (edge(i), edge(i + 1));
                for (far, wide, col, k) in [(1.0, 0.42, DUST, 0.55), (1.0, 0.16, EMBER, 0.75), (1.01, 0.05, WHITE, 1.0)] {
                    let (p0, q0) = (on(g0, r * far), on(g0, r * far - h * wide * k0));
                    let (p1, q1) = (on(g1, r * far), on(g1, r * far - h * wide * k1));
                    let col = faded(col, a * k * k0.max(k1).sqrt());
                    draw_triangle(p0, q0, p1, col);
                    draw_triangle(q0, q1, p1, col);
                }
            }
        }
        // dust rolls out along the ground
        for i in 0..34 {
            let a = b.way + (chance(i, 0.618) - 0.5) * 2.3;
            let q = on(a, h * (0.4 + (0.9 + 0.8 * chance(i, 0.377)) * open)) - vec2(0.0, h * 0.12 * open);
            let r = h * (0.04 + 0.08 * open * (0.5 + chance(i, 0.271)));
            draw_circle(q.x, q.y, r * 1.5, faded(DUST, 0.16 * (1.0 - u)));
            draw_circle(q.x, q.y, r, faded(DUST, 0.26 * (1.0 - u)));
        }
        return;
    }
    // the flash where it lands: on whoever it strikes, or on the ground before him
    let bang = |o: Vec2, big: f32| {
        let f = since / 0.16;
        if f < 1.0 {
            for i in 0..10 {
                let a = i as f32 * 0.628 + 0.2;
                let d = vec2(a.cos(), a.sin());
                let n = vec2(-d.y, d.x) * big * 0.10 * (1.0 - f);
                let long = big * if i % 2 == 0 { 1.0 } else { 0.55 } * (0.5 + 0.5 * f);
                draw_triangle(o - n * 1.6, o + n * 1.6, o + d * long * 1.15, faded(BLOOD, 0.8 * (1.0 - f)));
                draw_triangle(o - n, o + n, o + d * long, faded(WHITE, 1.0 - f * f));
            }
            draw_circle(o.x, o.y, big * 0.30 * (1.0 - f), WHITE);
        }
        for i in 0..if since > 0.03 { 14 } else { 0 } {
            // sparks and clods, most of them the way he struck
            let a = b.way + (chance(i, 0.618) - 0.5) * 2.4;
            let v = big * (2.2 + 3.2 * chance(i, 0.377));
            let at = |s: f32| o + vec2(a.cos() * v * s, a.sin() * v * 0.72 * s - big * 2.4 * s + h * 3.4 * s * s);
            let (q, was) = (at(since), at((since - 0.035).max(0.0)));
            if i % 3 == 0 {
                draw_circle(q.x, q.y, h * 0.045, faded(DUST, 1.0 - u));
            } else {
                draw_line(was.x, was.y, q.x, q.y, h * 0.035, faded(if i % 3 == 1 { EMBER } else { WHITE }, 1.0 - u));
            }
        }
    };
    if b.struck[0].is_none() {
        bang(on(b.way, h * 0.72), h * 0.55);
    }
    for (i, &(x, y, _, _, r)) in b.struck.iter().flatten().enumerate() {
        let (o, me) = (cam.to_screen(x, y), cam.to_screen(b.at.0, b.at.1));
        // (on the side of it that is towards him)
        let o = o + (me - o).normalize_or_zero() * r * cam.zoom * 0.7;
        bang(o, h * if i == 0 { 0.85 } else { 0.55 });
    }
}

/// The whole of him in the kata, `t` seconds into it, at `p` on the screen; `way` he goes, and at what speed on the screen.
pub(super) fn draw_kata(p: Vec2, h: f32, t: f32, way: f32, speed: f32, tint: Color) {
    let m = if way.cos() < 0.0 { -1.0 } else { 1.0 };
    let on = vec2(way.cos(), way.sin());
    let chest = vec2(p.x, p.y - h * 0.12);
    let deg = |d: f32| if m > 0.0 { d.to_radians() } else { std::f32::consts::PI - d.to_radians() };
    let slam = KATA[3].0;
    // the ground breaks up where he comes down
    if let Some(since) = Some(t - slam).filter(|s| *s > 0.0) {
        let u = (since / (KATA_SECS - slam)).min(1.0);
        let o = vec2(p.x + m * h * 0.62, p.y + h * 0.36);
        let open = 1.0 - (1.0 - u).powi(3);
        for (k, w) in [(1.0, 5.0), (0.72, 2.5)] {
            draw_ellipse_lines(o.x, o.y, h * 1.5 * open * k, h * 0.62 * open * k, 0.0, (w * h / 50.0 * (1.0 - u)).max(0.5), faded(DUST, 0.8 * (1.0 - u)));
        }
        for i in 0..9 {
            let a = i as f32 * 0.698 + 0.3;
            let long = h * (0.5 + 0.35 * (i as f32 * 2.4).sin().abs()) * open;
            let d = vec2(a.cos(), a.sin() * 0.45);
            let bend = vec2(-d.y, d.x * 0.45) * long * 0.22 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let mid = o + d * long * 0.55 + bend;
            draw_line(o.x, o.y, mid.x, mid.y, h * 0.035, Color::new(0.10, 0.07, 0.05, 0.75 * (1.0 - u * u)));
            draw_line(mid.x, mid.y, o.x + d.x * long, o.y + d.y * long, h * 0.02, Color::new(0.10, 0.07, 0.05, 0.75 * (1.0 - u * u)));
        }
        for i in 0..16 {
            // clods, and sparks off the steel
            let a = -(0.25 + 2.6 * (i as f32 * 0.618).fract());
            let v = h * (2.0 + 2.6 * (i as f32 * 0.377).fract());
            let q = o + vec2(a.cos() * v * since, a.sin() * v * since + h * 7.0 * since * since);
            let (r, col) = if i % 3 == 0 { (h * 0.045, DUST) } else { (h * 0.026, EMBER) };
            draw_circle(q.x, q.y, r, faded(col, 1.0 - u));
        }
    }
    // round him, twice, the light goes behind him and before him
    let spin = sweep(t, 0.30, 0.62, 0.14);
    let round = |front: bool| {
        let Some((u, a)) = spin else { return };
        let now = std::f32::consts::TAU * 2.0 * u;
        let long = now.min(4.4);
        let step = 0.2;
        let mut b = now - long;
        while b < now {
            let e = (b + step).min(now);
            let from = std::f32::consts::PI + b;
            if (((from + e - b).sin() > 0.0) == front) && e > b {
                let k = ((b - (now - long)) / long).powf(1.4);
                let point = |g: f32, r: f32| chest + vec2(g.cos() * m, g.sin() * 0.46) * r + vec2(0.0, h * 0.10);
                let (g0, g1) = (from, std::f32::consts::PI + e);
                for (r, w, col, s) in [(1.20, 0.40, BLOOD, 0.55), (1.16, 0.24, STEEL, 0.85), (1.17, 0.05, WHITE, 1.0)] {
                    let (p0, q0, p1, q1) = (point(g0, h * r), point(g0, h * (r - w * k)), point(g1, h * r), point(g1, h * (r - w * k)));
                    draw_triangle(p0, q0, p1, faded(col, a * k * s));
                    draw_triangle(q0, q1, p1, faded(col, a * k * s));
                }
            }
            b += step;
        }
    };
    round(false);
    if let Some((u, a)) = sweep(t, 0.15, 0.28, 0.12) {
        let now = 80.0 - 190.0 * u;
        crescent(chest, h * 1.12, deg(80.0f32.min(now + 150.0)), deg(now), 0.9, h * 0.32, a);
    }
    // where he was a moment ago
    poacher(|c| {
        let unit = h * 1.28 / 68.0;
        let (w, tall) = (ROOM_OF.0 * unit, ROOM_OF.1 * unit);
        let figure = |back: f32, tint: Color| {
            let t = t - back;
            if t < 0.0 {
                return;
            }
            let k = BEGINS.iter().rposition(|b| t >= *b).unwrap_or(0);
            let at = p - on * speed * back;
            // (his hip is a little below the middle of him)
            let (x, y) = (at.x - if m > 0.0 { HIP.0 } else { ROOM_OF.0 - HIP.0 } * unit, at.y + (6.0 - HIP.1) * unit);
            draw_texture_ex(&c.kata, x, y, tint, DrawTextureParams { dest_size: Some(vec2(w, tall)), source: Some(Rect::new((k % 6) as f32 * ROOM_OF.0, (k / 6) as f32 * ROOM_OF.1, ROOM_OF.0, ROOM_OF.1)), flip_x: m < 0.0, ..Default::default() });
        };
        if t < slam + 0.12 {
            for (back, a) in [(0.15, 0.16), (0.10, 0.26), (0.05, 0.38)] {
                figure(back, Color::new(1.0, 0.42, 0.34, a));
            }
        }
        figure(0.0, tint);
    });
    round(true);
    if let Some((u, a)) = sweep(t, 0.74, slam + 0.02, 0.2) {
        let now = -165.0 + 200.0 * u * u;
        crescent(vec2(chest.x + m * h * 0.1, chest.y), h * 1.32, deg((now - 165.0).max(-165.0)), deg(now), 1.0, h * 0.52, a);
    }
}
