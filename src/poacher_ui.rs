// How the Poacher looks: his own pictures (tools/poacher_frames.py and poacher_moves.py, from Jon's drawings), and the light and dust of his machete. Only draws.

use super::*;
use crate::sim::spy::poacher::{KATA, KATA_SECS};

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
    let far = h * if stroke == 2 { 1.08 } else { 0.94 };
    crescent(vec2(p.x, p.y - h * 0.12), far, a, b, 1.0, h * if stroke == 2 { 0.34 } else { 0.22 }, 0.8 * left);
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
