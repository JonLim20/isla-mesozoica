// How the hunter killers and what they carry look. The animal itself is Jon's own art (assets/sprites/hunter_killer.png, put together
// in render.rs like the other dinosaurs), and its green lamps are lit here. What they carry is still PLACEHOLDERS, drawn with simple
// shapes until his art is in (the list is in docs/HUNTER_KILLERS.md). Also the Tracking Test's screen: what each hunter knows and
// wants, and the buttons. Nothing here changes the simulation.

use super::*;
use crate::sim::spy::decoy::Decoy;
use crate::sim::spy::killer::fight::green::*;
use crate::sim::spy::killer::fight::*;
use crate::sim::spy::killer::sense::*;
use crate::sim::spy::killer::*;

const STEEL: Color = Color::new(0.30, 0.33, 0.37, 1.0);
const PALE: Color = Color::new(0.62, 0.67, 0.72, 1.0);
const LAMP: Color = Color::new(0.38, 1.0, 0.30, 1.0);
const PULSE: Color = Color::new(1.0, 0.24, 0.30, 1.0);
const PEACE: Color = Color::new(0.35, 0.65, 1.0, 1.0);
/// Drawn so much bigger than its body in the simulation, and its tail longer still, so that it stands a little over a full-grown
/// Utahraptor beside it (whose own tail is very long).
pub const DRAWN: f32 = 1.12;
pub const TAIL_LONG: f32 = 1.2;
/// Its tail is a jointed thing that fits on behind the hips as Jon drew it: stretched to their width like the other tails, the joints smear.
pub const TAIL_WIDE: f32 = 1.0;
/// One colour for each hunter on the Tracking Test's screen.
const OWN: [Color; 2] = [Color::new(1.0, 0.45, 0.35, 1.0), Color::new(0.75, 0.55, 1.0, 1.0)];
const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const CREAM: Color = Color::new(0.95, 0.91, 0.80, 1.0);

fn with(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// What lies on the ground: footprints, trail cams, traps. (Under the animals.)
pub fn draw_ground(world: &World, cam: &Cam, t: f32) {
    let Some(h) = &world.hunt else { return };
    let z = cam.zoom;
    let on = |x: f32, y: f32| { let p = cam.to_screen(x, y); p.x > -60.0 && p.y > -60.0 && p.x < screen_width() + 60.0 && p.y < screen_height() + 60.0 };
    for p in h.prints.iter().filter(|p| on(p.x, p.y) && world.spy_sees(p.x, p.y, 4.0)) {
        let s = cam.to_screen(p.x, p.y);
        let a = 0.45 * (1.0 - p.age / p.life);
        let col = if p.blood { Color::new(0.5, 0.05, 0.03, a + 0.15) } else { Color::new(0.10, 0.07, 0.04, a) };
        if world.watching() && z < 0.8 {
            draw_circle(s.x, s.y, 1.8, with(GOLD, a + 0.25));
            continue;
        }
        // (left and right by turns, heel and sole)
        let (ux, uy) = (p.a.cos(), p.a.sin());
        for (along, side) in [(-11.0, 4.0), (11.0, -4.0)] {
            let c = vec2(s.x + (ux * along - uy * side) * z, s.y + (uy * along + ux * side) * z);
            draw_ellipse(c.x + ux * 2.0 * z, c.y + uy * 2.0 * z, 3.4 * z, 1.8 * z, p.a.to_degrees(), col);
            draw_circle(c.x - ux * 2.6 * z, c.y - uy * 2.6 * z, 1.4 * z, col);
        }
    }
    for q in h.cams.iter().filter(|q| on(q.x, q.y) && world.spy_sees(q.x, q.y, 6.0)) {
        draw_cam(cam, q, t);
    }
    for q in h.show.traps.iter().filter(|q| on(q.x, q.y) && world.spy_sees(q.x, q.y, 6.0)) {
        draw_trap(cam.to_screen(q.x, q.y), z, q.t, t);
    }
}

fn draw_cam(cam: &Cam, q: &TrailCam, t: f32) {
    let (s, z) = (cam.to_screen(q.x, q.y), cam.zoom);
    if q.wrecked() {
        // (its legs flung about, the box split, the lens on the ground)
        for (a, d) in [(0.4f32, 11.0f32), (2.3, 14.0), (4.4, 10.0)] {
            let (x, y, b) = (s.x + a.cos() * d * z, s.y + a.sin() * d * z, a * 1.7 + 0.6);
            draw_line(x - b.cos() * 4.5 * z, y - b.sin() * 4.5 * z, x + b.cos() * 4.5 * z, y + b.sin() * 4.5 * z, 2.0 * z, STEEL);
        }
        for (x, y, w, h, turn) in [(-3.5f32, 1.5f32, 7.0f32, 8.0f32, 0.5f32), (4.5, -2.5, 6.0, 7.0, -0.7)] {
            draw_rectangle_ex(s.x + x * z, s.y + y * z, w * z, h * z, DrawRectangleParams { rotation: q.a + turn, offset: vec2(0.5, 0.5), color: Color::new(0.12, 0.14, 0.13, 1.0) });
        }
        draw_circle(s.x + 9.0 * z, s.y + 7.0 * z, 2.6 * z, Color::new(0.05, 0.05, 0.08, 1.0));
        draw_circle_lines(s.x + 9.0 * z, s.y + 7.0 * z, 2.6 * z, 1.0, STEEL);
        return;
    }
    let live = if q.off { Color::new(0.25, 0.25, 0.25, 1.0) } else if q.alert > 0.0 { PULSE } else { Color::new(0.3, 1.0, 0.45, 1.0) };
    if !q.off {
        // (what it sees, as a cone that turns)
        let r = CAM_SEES * z;
        let n = 12;
        for k in 0..n {
            let (a, b) = (q.a - CAM_HALF + 2.0 * CAM_HALF * k as f32 / n as f32, q.a - CAM_HALF + 2.0 * CAM_HALF * (k + 1) as f32 / n as f32);
            draw_triangle(s, vec2(s.x + a.cos() * r, s.y + a.sin() * r), vec2(s.x + b.cos() * r, s.y + b.sin() * r), with(live, 0.09));
        }
    }
    // three legs, a box, a lens
    for k in 0..3 {
        let a = k as f32 * 2.094 + 0.5;
        draw_line(s.x, s.y, s.x + a.cos() * 9.0 * z, s.y + a.sin() * 9.0 * z, 2.0 * z, STEEL);
    }
    let (ux, uy) = (q.a.cos(), q.a.sin());
    draw_rectangle_ex(s.x, s.y, 13.0 * z, 9.0 * z, DrawRectangleParams { rotation: q.a, offset: vec2(0.5, 0.5), color: Color::new(0.16, 0.19, 0.17, 1.0) });
    draw_circle(s.x + ux * 6.5 * z, s.y + uy * 6.5 * z, 3.0 * z, Color::new(0.05, 0.05, 0.08, 1.0));
    let blink = q.off || (t * 2.0).fract() < 0.6;
    draw_circle(s.x - ux * 3.0 * z, s.y - uy * 3.0 * z, 1.7 * z, if blink { live } else { STEEL });
    if q.arrows > 0 {
        // (an arrow stands in it)
        let wood = Color::new(0.62, 0.47, 0.28, 1.0);
        draw_line(s.x + 1.0 * z, s.y - 1.0 * z, s.x + 13.0 * z, s.y - 12.0 * z, 1.6 * z, wood);
        draw_line(s.x + 11.0 * z, s.y - 13.0 * z, s.x + 15.0 * z, s.y - 11.0 * z, 1.4 * z, PALE);
    }
}

fn draw_trap(s: Vec2, z: f32, age: f32, t: f32) {
    let armed = age > TRAP_ARMS;
    let on = armed && (t * 3.0).fract() < 0.5;
    if armed {
        draw_circle_lines(s.x, s.y, TRAP_R * z, 1.5, with(PEACE, if on { 0.5 } else { 0.2 }));
    }
    draw_circle(s.x, s.y, 8.0 * z, STEEL);
    draw_circle(s.x, s.y, 5.5 * z, Color::new(0.12, 0.13, 0.16, 1.0));
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.785;
        draw_line(s.x + a.cos() * 7.0 * z, s.y + a.sin() * 7.0 * z, s.x + a.cos() * 11.0 * z, s.y + a.sin() * 11.0 * z, 2.0 * z, PALE);
    }
    draw_circle(s.x, s.y, 3.0 * z, if on { PEACE } else { Color::new(0.1, 0.2, 0.35, 1.0) });
}

thread_local! {
    /// Which of Jon's four heads, bodies and tails each hunter has, and where its body and head were drawn in this frame, for the light
    /// of their lamps: which part, its middle, its scale and its turn.
    static BUILDS: std::cell::RefCell<Vec<(u32, [usize; 3])>> = Default::default();
    static POSES: std::cell::RefCell<Vec<(u32, [(usize, Vec2, f32, f32); 2])>> = Default::default();
    static BODIES: std::cell::RefCell<Vec<(f32, f32, [usize; 3])>> = Default::default();
}

/// Works out who is a hunter killer, before the animals are drawn. Two on one island never share a head, a body or a tail.
pub fn new_frame(world: &World) {
    POSES.with(|p| p.borrow_mut().clear());
    let mix = (world.terrain.seed as u32).wrapping_mul(2_654_435_761);
    let of = |id: u32| [7, 13, 19].map(|k| ((mix >> k).wrapping_add(id) % 4) as usize);
    // (in the row of all four for a picture, each as Jon set them out)
    let row = world.killer_ids.len() > HOW_MANY;
    BUILDS.with(|b| *b.borrow_mut() = world.killer_ids.iter().enumerate().map(|(n, &id)| (id, if row { [n % 4; 3] } else { of(id) })).collect());
    BODIES.with(|b| *b.borrow_mut() = world.hunt.iter().flat_map(|h| h.fallen.iter().map(|&(x, y, id)| (x, y, of(id)))).collect());
}

/// The head, body and tail (0 to 3 each) of a hunter killer. None for any other animal.
pub fn build(id: u32) -> Option<[usize; 3]> {
    BUILDS.with(|b| b.borrow().iter().find(|q| q.0 == id).map(|q| q.1))
}

/// The same for a body on the ground, told from a Deinonychus' by its size.
pub fn remains(k: &Carcass) -> Option<[usize; 3]> {
    (k.sp == DEINO && k.scale > 1.3).then(|| BODIES.with(|b| b.borrow().iter().find(|q| dist2(q.0, q.1, k.x, k.y) < 4.0).map_or([k.x as usize % 4; 3], |q| q.2)))
}

fn dist2(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    (x1 - x0).powi(2) + (y1 - y0).powi(2)
}

pub fn posed(id: u32, at: [(usize, Vec2, f32, f32); 2]) {
    POSES.with(|p| p.borrow_mut().push((id, at)));
}

/// How brightly its lamps burn: a slow pulse, low in its sleep, and rising as the rifle charges.
fn lamps(world: &World, id: u32, t: f32) -> f32 {
    let k = world.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == id));
    let slow = 0.86 + 0.14 * (t * 2.6 + id as f32).sin();
    match k {
        Some(k) if k.plan == Plan::Sleep || k.nods(world.time) => 0.3 * slow,
        Some(k) => slow + k.arms.beam.map_or(0.0, |b| 0.9 * (b.t / CHARGING).min(1.0)),
        None => slow,
    }
}

/// The green light of one of them, over where it was drawn in this frame.
pub fn glow(world: &World, id: u32, t: f32, much: f32) {
    let Some(pose) = POSES.with(|p| p.borrow().iter().rev().find(|q| q.0 == id).map(|q| q.1)) else { return };
    let much = much * lamps(world, id, t);
    crate::parts::with(|pp| {
        for (col, at, k, turn) in pose {
            let Some(p) = pp.get(crate::parts::KILLER_LIGHT, col) else { continue };
            // (brighter than the picture can be: laid on twice)
            for a in [much.min(1.0), much - 1.0] {
                if a > 0.02 {
                    draw_part(&pp.texs[p.tex], &p, at, k, turn, false, Color::new(1.0, 1.0, 1.0, a));
                }
            }
        }
    });
}

/// The green light of a body whose animal one of them killed (Jon, 26 Dec 2026): strong at first, fainter as the body gets older, so that it
/// tells how lately one was there. `much`: how strongly it is laid on.
pub fn body_light(world: &World, k: &Carcass, cam: &Cam, t: f32, much: f32) {
    if world.hunt.as_ref().map_or(true, |h| h.lit.iter().all(|p| dist2(p.0, p.1, k.x, k.y) >= 1.0)) {
        return;
    }
    let old = (k.age / (crate::sim::CARCASS_BEATS * crate::sim::BEAT)).clamp(0.0, 1.0);
    let s = cam.to_screen(k.x, k.y);
    let r = (SPECIES[k.sp].base_radius * k.scale * cam.zoom).max(3.0);
    let a = much * (1.0 - 0.6 * old) * (0.85 + 0.15 * (t * 1.9 + k.x).sin());
    let (far, turn) = (r * 2.0 + 14.0 * cam.zoom, k.heading.to_degrees());
    for i in 0..14 {
        let q = far * (1.0 - i as f32 * 0.066);
        draw_ellipse(s.x, s.y, q, q * 0.8, turn, with(LAMP, 0.042 * a));
    }
    // (hotter along the body, and motes of it going up)
    for i in 0..6 {
        let q = r * (1.7 - i as f32 * 0.22);
        draw_ellipse(s.x, s.y, q, q * 0.5, turn, Color::new(0.72, 1.0, 0.58, 0.06 * a));
    }
    for i in 0..7 {
        let up = (t * 0.45 + i as f32 * 0.37).fract();
        let side = ((i as f32 * 2.4 + k.y).sin() * 0.9 + (t * 1.3 + i as f32).sin() * 0.12) * r * 1.3;
        draw_circle(s.x + side, s.y + r * 0.4 - up * (r * 1.4 + 16.0 * cam.zoom), (1.9 - up) * cam.zoom.max(0.7), Color::new(0.66, 1.0, 0.52, 0.9 * a * (up * 6.0).min(1.0) * (1.0 - up)));
    }
}

/// Whether he has this one in sight, or had a moment ago.
fn in_view(world: &World, c: &Creature) -> bool {
    world.watching() || world.spy.as_ref().map_or(false, |s| s.recalls(c.id, world.time)) || world.spy_sees(c.x, c.y, c.radius() * c.draw_scale())
}

/// What goes over the animals: their green light, and sparks on whatever a pulse has stunned.
pub fn draw_metal(world: &World, cam: &Cam, t: f32) {
    let Some(h) = &world.hunt else { return };
    for &id in &world.killer_ids {
        let Some(c) = world.get(id).filter(|c| in_view(world, c)) else { continue };
        let (s, r) = (cam.to_screen(c.x, c.y), cam.zoom * c.radius() * c.draw_scale() * DRAWN);
        let k = h.killers.iter().find(|k| k.id == id);
        if !crate::parts::enabled() {
            // (the drawn shapes have no metal of their own)
            metal(s, r, c.heading, k.and_then(|k| k.arms.beam).map(|b| b.t / CHARGING), t);
        } else if r < 4.5 {
            draw_circle(s.x, s.y, 5.0, with(LAMP, 0.3));
            draw_circle(s.x, s.y, 2.2, LAMP);
        } else {
            glow(world, id, t, 1.0);
        }
        if k.map_or(false, |k| k.plan == Plan::Sleep) {
            draw_text("z z z", s.x + 12.0, s.y - 18.0 - 3.0 * (t * 2.0).sin(), 18.0, CREAM);
        }
    }
    for &(id, _) in &world.stunned {
        let Some(c) = world.get(id).filter(|c| world.spy_sees(c.x, c.y, c.radius())) else { continue };
        let (s, r) = (cam.to_screen(c.x, c.y), c.radius() * c.draw_scale() * cam.zoom);
        for k in 0..3 {
            sparks(s, r * 1.2, t * 9.0 + k as f32 * 2.1, PULSE);
        }
    }
    // (and on him, when a thunderblast has caught him)
    if let Some(s) = world.spy.as_ref().filter(|s| s.stunned > 0.0) {
        for k in 0..4 {
            sparks(cam.to_screen(s.x, s.y), 17.0 * cam.zoom, t * 11.0 + k as f32 * 2.1, STORM);
        }
    }
}

/// The metal of the drawn shapes (R switches the art): plates along the back, the rifle on it, an eye.
fn metal(s: Vec2, r: f32, a: f32, charge: Option<f32>, t: f32) {
    if r < 2.0 {
        draw_circle(s.x, s.y, 3.0, PULSE);
        return;
    }
    let (f, n) = (vec2(a.cos(), a.sin()), vec2(-a.sin(), a.cos()));
    let p = |x: f32, y: f32| s + f * x * r + n * y * r;
    // plates down the spine
    for (k, w) in [(-0.95f32, 0.24f32), (-0.55, 0.34), (-0.12, 0.40), (0.32, 0.34)] {
        let (q0, q1, q2, q3) = (p(k, -w), p(k + 0.32, -w * 0.8), p(k + 0.32, w * 0.8), p(k, w));
        draw_triangle(q0, q1, q2, STEEL);
        draw_triangle(q0, q2, q3, STEEL);
        draw_line(q1.x, q1.y, q2.x, q2.y, (r * 0.06).max(1.0), PALE);
    }
    // hips
    for side in [-1.0, 1.0] {
        let q = p(-0.35, 0.55 * side);
        draw_circle(q.x, q.y, r * 0.17, STEEL);
        draw_circle(q.x, q.y, r * 0.08, PALE);
    }
    // the rifle on its mount
    let (b0, b1) = (p(-0.55, 0.20), p(1.25, 0.20));
    draw_line(b0.x, b0.y, b1.x, b1.y, r * 0.24, Color::new(0.10, 0.11, 0.14, 1.0));
    draw_line(b0.x, b0.y, b1.x, b1.y, r * 0.09, charge.map_or(PALE, |c| Color::new(0.6 + 0.4 * c, 0.35 * (1.0 - c), 0.35, 1.0)));
    if let Some(c) = charge {
        let g = 0.8 + 0.2 * (t * 40.0).sin();
        draw_circle(b1.x, b1.y, r * (0.2 + 0.55 * c) * g, with(PULSE, 0.35));
        draw_circle(b1.x, b1.y, r * (0.1 + 0.25 * c), Color::new(1.0, 0.8, 0.8, 0.95));
    }
    // eyes
    let hd = p(1.62, 0.0);
    for side in [-1.0, 1.0] {
        let e = hd + n * r * 0.17 * side;
        draw_circle(e.x, e.y, (r * 0.13).max(1.6), with(PULSE, 0.4));
        draw_circle(e.x, e.y, (r * 0.07).max(1.0), PULSE);
    }
}

fn sparks(s: Vec2, r: f32, seed: f32, col: Color) {
    let mut q = s + vec2(seed.sin(), (seed * 1.7).cos()) * r;
    for k in 0..4 {
        let k = seed.floor() * 3.1 + k as f32 * 1.9;
        let n = s + vec2(k.sin(), (k * 2.3).cos()) * r;
        draw_line(q.x, q.y, n.x, n.y, 1.6, with(col, 0.7));
        q = n;
    }
}

/// The green pulses, from their sheet (tools/green_pulse_art.py): homing, set on their way, the splash, and gathering at the muzzle.
fn draw_greens(world: &World, h: &Hunt, cam: &Cam, t: f32) {
    thread_local!(static SHEET: std::cell::OnceCell<Texture2D> = const { std::cell::OnceCell::new() });
    const CELL: f32 = 96.0;
    // (the ball is 23 of the 96 pixels across, and lies 12 ahead of the middle)
    const WIDE: f32 = GREEN_R * 2.3 * CELL / 23.0;
    if h.show.greens.is_empty() && h.show.splashes.is_empty() && h.killers.iter().all(|k| k.gathering(world.time).is_none()) {
        return;
    }
    let tex = SHEET.with(|s| {
        s.get_or_init(|| {
            let t = Texture2D::from_file_with_format(include_bytes!("../assets/sprites/green_pulse.png"), Some(ImageFormat::Png));
            t.set_filter(FilterMode::Linear);
            t
        })
        .weak_clone()
    });
    let put = |row: usize, frame: usize, x: f32, y: f32, a: f32, size: f32| {
        let s = cam.to_screen(x, y);
        let w = size * cam.zoom;
        draw_texture_ex(&tex, s.x - w * 0.5, s.y - w * 0.5, WHITE, DrawTextureParams { dest_size: Some(vec2(w, w)), source: Some(Rect::new((frame % 8) as f32 * CELL, row as f32 * CELL, CELL, CELL)), rotation: a, ..Default::default() });
    };
    // their light on the ground
    let pool = |x: f32, y: f32, r: f32, a: f32| {
        let s = cam.to_screen(x, y);
        for k in 0..7 {
            draw_circle(s.x, s.y, r * cam.zoom * (1.0 - k as f32 * 0.13), with(LAMP, 0.022 * a));
        }
    };
    for (n, p) in h.show.greens.iter().enumerate() {
        pool(p.x, p.y, if p.set { 62.0 } else { 48.0 }, if p.set { 1.5 } else { 1.0 });
        let back = 12.0 / CELL * WIDE;
        put(p.set as usize, (t * if p.set { 22.0 } else { 13.0 }) as usize + n * 3, p.x - p.a.cos() * back, p.y - p.a.sin() * back, p.a, WIDE);
    }
    for &(x, y, age) in &h.show.splashes {
        pool(x, y, 75.0, 2.0 * (1.0 - age / SPLASH));
        put(2, ((age / SPLASH * 8.0) as usize).min(7), x, y, x + y, WIDE * 1.25);
    }
    for k in &h.killers {
        let (Some(c), Some(g)) = (world.get(k.id), k.gathering(world.time)) else { continue };
        let (x, y) = (c.x + c.heading.cos() * 6.0, c.y + c.heading.sin() * 6.0);
        pool(x, y, 55.0, g);
        put(3, ((g * 8.0) as usize).min(7), x, y, c.heading, WIDE * 1.1);
    }
}

/// What shines, and is seen in the dark and from afar: the aim, pulses, the blue laser, grenades, flares, yells. (Over the shade.)
pub fn draw_lights(world: &World, cam: &Cam, t: f32) {
    let Some(h) = &world.hunt else { return };
    let z = cam.zoom;
    let at = |x: f32, y: f32| cam.to_screen(x, y);
    for f in &h.show.flares {
        let s = at(f.x, f.y);
        let a = (f.t / 0.4).min(1.0) * ((FLARE_SECS - f.t) / 3.0).clamp(0.0, 1.0);
        for k in 0..12 {
            draw_poly(s.x, s.y, 48, FLARE_R * z * (1.0 - k as f32 * 0.083), 0.0, Color::new(1.0, 0.72, 0.45, 0.012 * a));
        }
        let up = s.y - 60.0 * z * (1.0 - f.t / FLARE_SECS);
        draw_line(s.x, up, s.x + (t * 3.0).sin() * 4.0, up - 22.0 * z, 2.0 * z, Color::new(0.8, 0.8, 0.8, 0.4 * a));
        draw_circle(s.x, up, (8.0 + 2.0 * (t * 31.0).sin()) * z, Color::new(1.0, 0.5, 0.35, 0.6 * a));
        draw_circle(s.x, up, 4.0 * z, Color::new(1.0, 0.95, 0.85, a));
    }
    // (the dark lies over their lamps too, so they are lit again above it, and so are the bodies they left)
    let night = crate::sim::sleep::night_depth(world.time_of_day());
    for k in world.carcasses.iter().filter(|k| night > 0.05 && !h.lit.is_empty() && (world.watching() || world.spy_sees(k.x, k.y, 10.0))) {
        body_light(world, k, cam, t, night * 0.9);
    }
    for &id in &world.killer_ids {
        if night > 0.05 && crate::parts::enabled() && world.get(id).map_or(false, |c| in_view(world, c)) {
            glow(world, id, t, night * 0.85);
        }
    }
    for k in &h.killers {
        let (Some(c), Some(b)) = (world.get(k.id), k.arms.beam) else { continue };
        // the line it will fire along: thin while it follows, bright once it is set
        let far = 640.0;
        // (from the barrel on its back)
        let (p, q) = (at(c.x + b.a.cos() * 10.0, c.y + b.a.sin() * 10.0), at(c.x + b.a.cos() * far, c.y + b.a.sin() * far));
        let set = b.t >= LOCKED;
        draw_line(p.x, p.y, q.x, q.y, if set { 3.0 } else { 1.4 }, with(PULSE, if set { 0.85 } else { 0.22 + 0.25 * b.t / CHARGING }));
        let g = b.t / CHARGING;
        // (a hot point at the muzzle, small enough to leave its lamps to be seen)
        draw_circle(p.x, p.y, (2.0 + 5.0 * g) * z * (0.85 + 0.15 * (t * 43.0).sin()), with(PULSE, 0.45));
        draw_circle(p.x, p.y, (0.8 + 1.8 * g) * z, Color::new(1.0, 0.85, 0.85, 0.9));
    }
    for &(x0, y0, x1, y1, age) in &h.show.bolts {
        let (p, q) = (at(x0, y0), at(x1, y1));
        let a = 1.0 - age / 0.35;
        draw_line(p.x, p.y, q.x, q.y, 11.0 * a * z.max(0.4), with(PULSE, 0.35 * a));
        draw_line(p.x, p.y, q.x, q.y, 4.0 * a * z.max(0.4), Color::new(1.0, 0.85, 0.85, a));
        draw_circle(q.x, q.y, 20.0 * z * (1.0 - a * 0.5), with(PULSE, 0.5 * a));
    }
    // (where they burst: as wide as it hurts)
    for &(x, y, age) in &h.show.rings {
        let (p, k) = (at(x, y), age / BURST_SHOWS);
        draw_circle(p.x, p.y, BURST * z * (0.5 + 0.5 * k.sqrt()), with(PULSE, 0.30 * (1.0 - k)));
        draw_circle_lines(p.x, p.y, BURST * z * (0.5 + 0.5 * k.sqrt()), 2.5, with(PULSE, 0.9 * (1.0 - k)));
    }
    draw_greens(world, h, cam, t);
    for &(a, b, age) in &h.show.lasers {
        let (Some(p), Some(q)) = (world.get(a), world.get(b)) else { continue };
        let (p, q) = (at(p.x, p.y), at(q.x, q.y));
        let on = (1.0 - age / 2.6) * (0.75 + 0.25 * (t * 20.0).sin());
        draw_line(p.x, p.y, q.x, q.y, 6.0, with(PEACE, 0.25 * on));
        draw_line(p.x, p.y, q.x, q.y, 2.0, with(PEACE, on));
        draw_circle(q.x, q.y, 9.0 * z, with(PEACE, 0.5 * on));
    }
    for n in &h.show.nades {
        let k = (n.t / 0.6).min(1.0);
        let (x, y) = (n.from.0 + (n.x - n.from.0) * k, n.from.1 + (n.y - n.from.1) * k);
        let s = at(x, y);
        let lift = (k * std::f32::consts::PI).sin() * 40.0 * z;
        let hot = (n.t * (2.0 + n.t * 3.0)).fract() < 0.5;
        if k >= 1.0 {
            draw_circle_lines(s.x, s.y, BLAST * z, 2.0, with(PULSE, 0.25 + 0.35 * n.t / FUSE));
        }
        draw_circle(s.x, s.y - lift, 5.5 * z, STEEL);
        draw_circle(s.x, s.y - lift, 2.6 * z, if hot { PULSE } else { Color::new(0.3, 0.05, 0.05, 1.0) });
    }
    for &(x, y, age) in &h.show.blasts {
        let (s, k) = (at(x, y), age / 0.8);
        draw_circle(s.x, s.y, BLAST * z * (0.4 + 0.6 * k.sqrt()), Color::new(1.0, 0.6 - 0.4 * k, 0.2, 0.7 * (1.0 - k)));
        draw_circle(s.x, s.y, BLAST * 0.5 * z * (1.0 - k), Color::new(1.0, 0.95, 0.8, 0.9 * (1.0 - k)));
        draw_circle_lines(s.x, s.y, BLAST * z * (0.6 + 0.9 * k), 3.0, Color::new(0.9, 0.85, 0.8, 0.5 * (1.0 - k)));
    }
    for &(x, y, age) in &h.show.thunder {
        thunderblast(at(x, y), THUNDER * z, age, x * 0.013 + y * 0.029);
    }
    for &(x, y, age) in &h.show.yells {
        let s = at(x, y);
        for k in 0..4 {
            let f = age / 2.0 - k as f32 * 0.09;
            if f > 0.0 {
                draw_circle_lines(s.x, s.y, yell_reach() * f * z, 4.0, Color::new(1.0, 0.9, 0.75, 0.45 * (1.0 - f)));
            }
        }
    }
}

/// The thunderblast: a ring that runs out to where it stops stunning, with lightning in it.
const STORM: Color = Color::new(0.70, 0.86, 1.0, 1.0);

fn thunderblast(s: Vec2, reach: f32, age: f32, seed: f32) {
    let k = (age / THUNDER_SHOWS).clamp(0.0, 1.0);
    // (the ring is there in a quarter of a second, and then dies away)
    let out = (age / 0.26).min(1.0).powf(0.7);
    let fade = 1.0 - k;
    draw_circle(s.x, s.y, reach * out, with(STORM, 0.20 * fade * fade));
    draw_circle(s.x, s.y, reach * 0.34 * (1.0 - k * 0.6), Color::new(1.0, 1.0, 1.0, 0.75 * (1.0 - (k * 3.2).min(1.0))));
    draw_poly_lines(s.x, s.y, 72, reach * out, 0.0, 7.0, with(STORM, 0.75 * fade));
    draw_poly_lines(s.x, s.y, 72, reach * out * 0.985, 0.0, 2.5, Color::new(1.0, 1.0, 1.0, 0.9 * fade));
    draw_poly_lines(s.x, s.y, 72, reach * out * 0.72, 0.0, 3.0, with(STORM, 0.35 * fade));
    // bolts from the middle to the ring, struck anew a few times
    let strike = (age * 14.0).floor();
    for b in 0..11 {
        let n = |q: f32| ((seed + strike * 3.7 + b as f32 * 17.23 + q * 5.91).sin() * 43758.547).fract();
        let a = b as f32 / 11.0 * std::f32::consts::TAU + n(0.0) * 0.35;
        let far = reach * out * (0.82 + 0.18 * n(1.0).abs());
        let mut p = s;
        for j in 1..=7 {
            let f = j as f32 / 7.0;
            let side = if j == 7 { 0.0 } else { n(j as f32 + 1.0) * reach * 0.075 };
            let q = s + vec2(a.cos(), a.sin()) * far * f + vec2(-a.sin(), a.cos()) * side;
            draw_line(p.x, p.y, q.x, q.y, 9.0, with(STORM, 0.30 * fade));
            draw_line(p.x, p.y, q.x, q.y, 2.6, Color::new(0.95, 0.98, 1.0, 0.95 * fade));
            p = q;
        }
    }
}

const VIEW: Color = Color::new(0.86, 1.0, 0.45, 1.0);
const AMBER: Color = Color::new(1.0, 0.72, 0.20, 1.0);

/// Over each hunter in his sight, how nearly it has noticed him: a sign that fills with amber, and turns red when it is sure. One out of
/// his sight, or past the edge of the screen, that is noticing him shows as an arc on that side of him, amber and then red.
pub fn draw_signs(world: &World, cam: &Cam, t: f32) {
    let (Some(h), Some(s)) = (&world.hunt, &world.spy) else { return };
    if s.kit.asleep && !world.watching() {
        return;
    }
    let me = cam.to_screen(s.x, s.y);
    // (a spiteful animal on his track: spite.rs)
    for g in &h.grudges {
        let Some(c) = world.get(g.id).filter(|c| c.alive && in_view(world, c) && !world.lies_in_wait_for_him(c)) else { continue };
        let p = cam.to_screen(c.x, c.y);
        let (x, y) = (p.x, p.y - (c.radius() * c.draw_scale() * DRAWN * 1.9 + 14.0) * cam.zoom - 10.0);
        draw_poly(x, y, 4, 13.5, 0.0, Color::new(0.03, 0.03, 0.03, 0.75));
        draw_poly_lines(x, y, 4, 12.5, 0.0, 1.8, AMBER);
        // (two footprints)
        for (dx, dy) in [(-3.0, 2.5), (3.0, -3.0)] {
            draw_ellipse(x + dx, y + dy, 1.9, 3.3, 0.0, AMBER);
        }
    }
    for k in &h.killers {
        let Some(c) = world.get(k.id).filter(|c| c.alive) else { continue };
        let much = k.sign(world.time);
        if much <= SHOWS {
            continue;
        }
        let p = cam.to_screen(c.x, c.y);
        let (x, y) = (p.x, p.y - (c.radius() * c.draw_scale() * DRAWN * 1.9 + 14.0) * cam.zoom - 10.0);
        let r = 11.0;
        // (they see almost as far as he does, which is further than most screens show)
        let on_screen = (r..screen_width() - r).contains(&x) && (r..screen_height() - r).contains(&y);
        if in_view(world, c) && on_screen {
            let sure = much >= 1.0;
            // (a lozenge that fills from below)
            draw_poly(x, y, 4, r + 2.5, 0.0, Color::new(0.03, 0.03, 0.03, 0.75));
            let n = 14;
            for i in 0..n {
                let v = 1.0 - (i as f32 + 0.5) / n as f32 * 2.0;
                if (i as f32 + 0.5) / (n as f32) < much {
                    let half = r * (1.0 - v.abs());
                    draw_rectangle(x - half, y + v * r - r / n as f32, half * 2.0, 2.0 * r / n as f32, if sure { with(PULSE, 0.75 + 0.25 * (t * 9.0).sin()) } else { AMBER });
                }
            }
            draw_poly_lines(x, y, 4, r + 1.5, 0.0, 1.8, if sure { PULSE } else { AMBER });
            draw_text(if sure { "!" } else { "?" }, x - if sure { 2.5 } else { 4.0 }, y + 5.0, if sure { 20.0 } else { 17.0 }, if sure { WHITE } else { Color::new(0.05, 0.03, 0.02, 1.0) });
        } else if let Some(a) = world.way_to(k) {
            let deg = a.to_degrees();
            let r = (crate::sim::spy::NEAR + 34.0) * cam.zoom;
            draw_arc(me.x, me.y, 24, r, deg - 20.0, 4.0 + 5.0 * much, 40.0, if much >= 1.0 { with(PULSE, 0.75 + 0.25 * (t * 9.0).sin()) } else { with(AMBER, 0.35 + 0.6 * much) });
        }
    }
}

/// While he creeps or lies flat: what a hunter in his sight takes in, as far as it would make him out just as he is now. (Walls, hills
/// and thickets hide him besides.) In the Tracking Test always.
pub fn draw_views(world: &World, cam: &Cam) {
    let (Some(h), Some(s)) = (&world.hunt, &world.spy) else { return };
    if !world.watching() && (s.stance == crate::sim::spy::Stance::Standing || s.kit.asleep) {
        return;
    }
    for k in h.killers.iter().filter(|k| k.plan != Plan::Sleep) {
        let Some(c) = world.get(k.id).filter(|c| c.alive && in_view(world, c)) else { continue };
        let at = cam.to_screen(c.x, c.y);
        let far = world.killer_reach(k) * cam.zoom;
        let g = k.wits.gaze;
        let fan = |from: f32, to: f32, r: f32, col: Color| {
            let n = 14;
            let p = |i: usize| { let a = g + from + (to - from) * i as f32 / n as f32; vec2(at.x + a.cos() * r, at.y + a.sin() * r) };
            for i in 0..n {
                draw_triangle(at, p(i), p(i + 1), col);
                draw_line(p(i).x, p(i).y, p(i + 1).x, p(i + 1).y, 1.4, with(col, col.a * 4.0));
            }
        };
        fan(-FOCUS, FOCUS, far, with(VIEW, 0.17));
        fan(FOCUS, EDGE, far * ASIDE, with(VIEW, 0.09));
        fan(-EDGE, -FOCUS, far * ASIDE, with(VIEW, 0.09));
    }
}

// ---------------------------------------------------------------- the Tracking Test

fn plan_words(k: &Killer, now: f32) -> &'static str {
    let resting = now < k.lull;
    match (k.plan, k.wits.odd) {
        (Plan::Search | Plan::Trail(..) | Plan::House(_), Some(o)) if k.pause > 0.0 => return if o.3 { "looking at something it half saw" } else { "listening to a noise" },
        _ => {}
    }
    match k.plan {
        _ if k.nods(now) => "nodding off where it stands",
        Plan::Search if k.wits.waits && k.pause > 0.0 => "waiting where he should come by",
        Plan::Fight if k.arms.hide_t > 0.0 && !k.sees => "keeping behind cover",
        Plan::Search if resting => "lying low before it comes again",
        Plan::Search if k.pause > 0.0 => "looking about",
        Plan::Search if k.lead.is_some() => "going where he should be by now",
        Plan::Search => "searching, with nothing to go on",
        Plan::Trail(_, true) => "following his footprints",
        Plan::Trail(_, false) => "following his footprints, the wrong way",
        Plan::House(_) if k.pause > 0.0 => "listening outside a building",
        Plan::House(_) => "going through a building",
        Plan::Fight => "attacking",
        Plan::Break if resting => "slipping off, to come again",
        Plan::Break => "getting away, hurt",
        Plan::Feed => "going to a body to eat",
        Plan::Prey(_) => "hunting for food",
        Plan::Sleep => "asleep",
    }
}

/// What each knows: where it thinks he may be (dots), what it goes by (ring), and where it is going (line).
pub fn draw_minds(world: &World, cam: &Cam, t: f32) {
    let Some((d, h)) = world.watched() else { return };
    let at = |x: f32, y: f32| cam.to_screen(x, y);
    for w in d.route(world).windows(2) {
        let (p, q) = (at(w[0].0, w[0].1), at(w[1].0, w[1].1));
        draw_line(p.x, p.y, q.x, q.y, 1.0, with(GOLD, 0.35));
    }
    for (i, k) in h.killers.iter().enumerate() {
        let col = OWN[i % 2];
        for g in &k.guesses {
            let s = at(g.x, g.y);
            draw_circle(s.x, s.y, 2.4, with(col, 0.6));
        }
        if let Some(l) = k.lead {
            let s = at(l.x, l.y);
            draw_circle_lines(s.x, s.y, (l.err * cam.zoom).max(7.0) + 1.5 * (t * 4.0).sin(), 2.0, col);
            draw_text(l.what.words(), s.x + 10.0, s.y - 8.0, 17.0, col);
        }
        if let Some(c) = world.get(k.id) {
            let (s, q) = (at(c.x, c.y), at(k.goal.0, k.goal.1));
            draw_line(s.x, s.y, q.x, q.y, 1.6, with(col, 0.8));
            draw_circle_lines(q.x, q.y, 6.0, 2.0, col);
            draw_circle_lines(s.x, s.y, (c.radius() * 2.2 * cam.zoom).max(9.0), 2.5, col);
            draw_text(&format!("Hunter {}", i + 1), s.x + 12.0, s.y + 20.0, 18.0, col);
        }
    }
    if let Some(s) = &world.spy {
        let p = at(s.x, s.y);
        draw_circle_lines(p.x, p.y, 13.0 + 2.0 * (t * 3.0).sin(), 2.5, GOLD);
        draw_text(if d.sleep > 0.0 { "Decoy (asleep)" } else { "Decoy" }, p.x + 15.0, p.y - 10.0, 18.0, GOLD);
    }
}

/// What a press on the Tracking Test's panel asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Shard,
    Sleep(f32),
    Wake,
    Away,
    Hunters(usize),
    Minds,
    Prints,
    Look(u32),
    /// On the panel, but on nothing.
    Nothing,
}

fn ago(secs: f32) -> String {
    if secs < 90.0 { format!("{secs:.0} s") } else { format!("{:.0} min", secs / 60.0) }
}

/// The panel. `click` is this frame's click, if there was one.
pub fn draw_panel(world: &World, minds: bool, lower: f32, click: Option<Vec2>) -> Option<Press> {
    let (d, h): (&Decoy, &Hunt) = match (world.decoy.as_deref(), world.hunt.as_deref()) {
        (Some(d), Some(h)) => (d, h),
        _ => return None,
    };
    let (sw, sh) = (screen_width(), screen_height());
    let w = 372.0f32.min(sw - 16.0);
    let scenes: Vec<&(f32, String)> = h.tally.scenes.iter().rev().take(if sh > 760.0 { 6 } else { 3 }).collect();
    let high = 246.0 + h.killers.len() as f32 * 62.0 + scenes.len() as f32 * 17.0;
    // (under the island's own buttons, at the left, and `lower` than that by so much)
    let (x, y0) = (8.0, PANEL_TOP + lower);
    let all = Rect::new(x, y0, w, high);
    draw_rectangle(all.x, all.y, all.w, all.h, Color::new(0.05, 0.07, 0.08, 0.86));
    draw_rectangle_lines(all.x, all.y, all.w, all.h, 2.0, with(GOLD, 0.5));
    let mut y = y0 + 22.0;
    draw_text("Tracking Test", x + 12.0, y, 22.0, GOLD);
    let now = world.time;
    draw_text(&format!("on the hunt for {}", ago(now - d.since)), x + 150.0, y, 16.0, CREAM);
    y += 19.0;
    let took = d.took.map_or(String::new(), |t| format!(", last after {}", ago(t)));
    draw_text(&format!("Would have killed him {} time{}{took}", d.caught, if d.caught == 1 { "" } else { "s" }), x + 12.0, y, 16.0, CREAM);
    y += 10.0;
    let mut press = None;
    let m = vec2(mouse_position().0, mouse_position().1);
    let mut button = |r: Rect, label: &str, on: bool, what: Press| {
        let hot = r.contains(m);
        draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.30, 0.26, 0.14, 1.0) } else if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.10, 0.14, 0.14, 1.0) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if hot || on { GOLD } else { with(GOLD, 0.4) });
        let s = measure_text(label, None, 16, 1.0);
        draw_text(label, (r.x + (r.w - s.width) * 0.5).round(), r.y + r.h * 0.5 + 5.0, 16.0, CREAM);
        if click.map_or(false, |c| r.contains(c)) {
            press = Some(what);
        }
    };
    let (g, bw) = (6.0, w - 24.0);
    button(Rect::new(x + 12.0, y, bw * 0.5 - g * 0.5, 28.0), "He finds a shard", false, Press::Shard);
    button(Rect::new(x + 12.0 + bw * 0.5 + g * 0.5, y, bw * 0.5 - g * 0.5, 28.0), "Move him far away", false, Press::Away);
    y += 34.0;
    let q = (bw - 4.0 * g) / 5.0;
    draw_text("Make him sleep", x + 12.0, y + 12.0, 15.0, CREAM);
    y += 18.0;
    for (k, hours) in [1.0f32, 3.0, 5.0, 7.0].iter().enumerate() {
        button(Rect::new(x + 12.0 + k as f32 * (q + g), y, q, 28.0), &format!("{hours:.0} h"), false, Press::Sleep(*hours));
    }
    button(Rect::new(x + 12.0 + 4.0 * (q + g), y, q, 28.0), "Wake", d.sleep > 0.0, Press::Wake);
    y += 34.0;
    let q = (bw - 3.0 * g) / 4.0;
    for n in 1..=2usize {
        button(Rect::new(x + 12.0 + (n - 1) as f32 * (q + g), y, q, 28.0), if n == 1 { "1 hunter" } else { "2 hunters" }, world.killers_wanted == n, Press::Hunters(n));
    }
    button(Rect::new(x + 12.0 + 2.0 * (q + g), y, q, 28.0), if world.many_prints { "Many prints" } else { "Few prints" }, world.many_prints, Press::Prints);
    button(Rect::new(x + 12.0 + 3.0 * (q + g), y, q, 28.0), "Their minds", minds, Press::Minds);
    y += 48.0;
    if d.sleep > 0.0 {
        draw_text(&format!("Asleep for {:.1} hours more", d.sleep / 75.0), x + 12.0, y - 2.0, 16.0, GOLD);
    }
    button(Rect::new(x + w - 102.0, y - 14.0, 90.0, 22.0), "Show him", false, Press::Look(world.spy.as_ref().map_or(0, |s| s.id)));
    y += 20.0;
    for (i, k) in h.killers.iter().enumerate() {
        let col = OWN[i % 2];
        let hp = world.get(k.id).map_or(0.0, |c| c.health / VIGOUR);
        draw_text(&format!("Hunter {}: {}", i + 1, if world.keeps_apart(k) { "leaving that ground to the other one" } else if let Some(w) = k.wits.whim.filter(|_| matches!(k.plan, Plan::Search | Plan::House(_))) { w.what.words() } else { plan_words(k, now) }), x + 12.0, y, 16.0, col);
        y += 17.0;
        let news = k.lead.map_or("knows nothing of him yet".into(), |l| format!("last clue: {}, {} ago", l.what.words(), ago(now - l.at)));
        draw_text(&news, x + 12.0, y, 15.0, CREAM);
        y += 17.0;
        let tired = if k.plan == Plan::Sleep { format!("naps {:.1} h more", k.nap / HOUR) } else { format!("sleep owed {:.1} h, tired {:.0}%", k.owed / HOUR, k.tired() * 100.0) };
        draw_text(&format!("hp {:.0}%, fed {:.0}%, {tired}", hp * 100.0, k.hunger), x + 12.0, y, 14.0, Color::new(0.7, 0.71, 0.66, 1.0));
        button(Rect::new(x + w - 62.0, y - 13.0, 50.0, 20.0), "Show", false, Press::Look(k.id));
        y += 16.0;
        let came = h.first.unwrap_or(now);
        draw_text(&format!("temper: {} ({:.0}%)", k.mood(now, came), k.vexed(now, came) * 100.0), x + 12.0, y, 14.0, Color::new(0.7, 0.71, 0.66, 1.0));
        y += 22.0;
    }
    if h.killers.is_empty() {
        let why = if h.first.is_none() { "No hunters yet: they come when he finds a shard." } else { "All are dead. Choose 1 or 2 hunters for new ones." };
        draw_text(why, x + 12.0, y, 15.0, CREAM);
        y += 18.0;
    }
    for s in scenes {
        let line = format!("{} ago: {}", ago(now - s.0), s.1);
        let short: String = line.chars().take(((w - 24.0) / 6.3) as usize).collect();
        draw_text(&short, x + 12.0, y, 14.0, Color::new(0.80, 0.80, 0.74, 1.0));
        y += 17.0;
    }
    press.or_else(|| click.filter(|c| all.contains(*c)).map(|_| Press::Nothing))
}

// ---------------------------------------------------------------- Mission Control's word of them

/// How long after the call sign the voice begins, and how long each message takes to say: Jon's two voices for the first (25.3 and 25.8 s),
/// and a guess for those that have none yet. The words go by as fast as that, so that they are read about as they are spoken.
const SPEAKS: f32 = 1.4;
/// How long the word of the scream over his radio stands there, as he takes a shard. (The recording, radio_scream, lasts 2.6 s.)
const SCREAM_SHOWS: f32 = 6.0;
const SAYS_TWO: f32 = 25.5;
const SAYS_ONE: f32 = 21.0;
const SAYS_DEAD: f32 = 7.0;
pub const WIRE_HIGH: f32 = 34.0;
/// Where the Tracking Test's panel is, and the message above it.
pub const PANEL_TOP: f32 = 134.0;

/// Jon's words (assets/hunter_warning.json): the message as they come, for two of them and for one, what is said of the first shard, and
/// of the scream over his radio at the others. Those for when one dies are placeholders.
fn words(which: &str) -> String {
    let all: std::collections::HashMap<String, String> = serde_json::from_str(include_str!("../assets/hunter_warning.json")).expect("the warning");
    all[which].clone()
}

/// What he feels about the first shard, as he looks at it.
pub fn shard_words() -> String {
    words("shard")
}

/// Mission Control's word of them, running across the top of the screen: as he takes his first shard and they come, and when one dies.
pub struct Wire {
    /// Who speaks; and whether the words stand still in the middle rather than run past.
    head: &'static str,
    stands: bool,
    words: String,
    voice: Option<&'static str>,
    says: f32,
    t: f32,
    gone: bool,
}

impl Wire {
    /// If there is news of them, the message. (Its voice is one of the takes there are of it, by chance; those not recorded yet, as
    /// radio_hunters_one, radio_hunter_dead and radio_hunters_dead, are silent until there is a file of that name in assets/sounds.)
    pub fn comes(world: &mut World) -> Option<Wire> {
        // (the Poacher has nobody to tell him)
        if world.spy.as_ref().map_or(false, |s| s.bag().is_some() && s.tale().is_some()) {
            (world.killers_scream(), world.killers_warning(), world.killer_fell());
            return None;
        }
        // (at every shard but the first they scream over his radio*, with word that it is from there*. Only he hears it.)
        if world.killers_scream() {
            if let Some(s) = world.spy.as_mut() {
                s.cue("radio_scream", 0.75);
            }
            return Some(Wire { head: "YOUR RADIO", stands: true, words: words("scream"), voice: None, says: SCREAM_SHOWS, t: 0.0, gone: false });
        }
        let (which, voice, says) = if let Some(n) = world.killers_warning() {
            if n > 1 { ("two", "radio_hunters_two", SAYS_TWO) } else { ("one", "radio_hunters_one", SAYS_ONE) }
        } else {
            if world.killer_fell()? > 0 { ("one_dead", "radio_hunter_dead", SAYS_DEAD) } else { ("last_dead", "radio_hunters_dead", SAYS_DEAD) }
        };
        if let Some(s) = world.spy.as_mut() {
            s.cue("radio_call", 0.4);
        }
        Some(Wire { head: "MISSION CONTROL", stands: false, words: words(which), voice: Some(voice), says, t: 0.0, gone: false })
    }

    /// `t` seconds into it, for a picture.
    pub fn at(self, t: f32) -> Wire {
        Wire { t, voice: None, ..self }
    }

    pub fn over(&self) -> bool {
        self.gone
    }

    /// Whether it is the word of a scream over his radio.
    pub fn is_scream(&self) -> bool {
        self.stands
    }

    /// From right to left along a band with its top at `y`. `dt`: 0 while the game stands still.
    pub fn draw(&mut self, world: &mut World, y: f32, dt: f32) {
        self.t += dt;
        if self.t >= SPEAKS {
            if let (Some(v), Some(s)) = (self.voice.take(), world.spy.as_mut()) {
                s.cue(v, 0.85);
            }
        }
        let sw = screen_width();
        let head = self.head;
        let hw = measure_text(head, None, 18, 1.0).width + 40.0;
        let mut size = 25;
        let mut wide = measure_text(&self.words, None, size, 1.0).width;
        while self.stands && size > 12 && wide > sw - hw - 24.0 {
            size -= 1;
            wide = measure_text(&self.words, None, size, 1.0).width;
        }
        // (it glides in while the call sign sounds; from then on the word being said is always at the same place, a little right of the middle)
        let said = hw + (sw - hw) * 0.55;
        let speed = wide / self.says;
        let glide = (1.0 - self.t / SPEAKS).max(0.0);
        let (x, left) = if self.stands {
            (hw + (sw - hw - wide) * 0.5, self.says - self.t)
        } else {
            let x = said + (sw - said) * glide * glide - speed * (self.t - SPEAKS).max(0.0);
            (x, (x + wide - hw) / speed)
        };
        self.gone = self.t > SPEAKS && left <= 0.0;
        // (the band comes and goes softly)
        let a = (self.t / 0.4).min(left / 0.8).clamp(0.0, 1.0);
        let red = Color::new(0.86, 0.25, 0.20, a);
        draw_rectangle(0.0, y, sw, WIRE_HIGH, Color::new(0.05, 0.03, 0.03, 0.84 * a));
        for edge in [y, y + WIRE_HIGH - 2.0] {
            draw_rectangle(0.0, edge, sw, 2.0, red);
        }
        if self.stands {
            // (static)
            for k in 0..46 {
                let n = ((self.t * 24.0).floor() * 7.3 + k as f32 * 12.9898).sin() * 43758.547;
                let (u, v) = (n.fract().abs(), (n * 1.37).fract().abs());
                draw_rectangle(hw + u * (sw - hw), y + 3.0 + v * (WIRE_HIGH - 8.0), 3.0 + 26.0 * (n * 2.11).fract().abs(), 1.5, Color::new(0.85, 0.9, 0.95, 0.22 * a));
            }
        }
        draw_text(&self.words, x, y + 24.0 - (25 - size) as f32 * 0.35, size as f32, Color::new(0.97, 0.93, 0.84, a));
        draw_rectangle(0.0, y + 2.0, hw, WIRE_HIGH - 4.0, Color::new(0.16, 0.05, 0.04, a));
        let on = (self.t * 2.2).fract() < 0.6;
        draw_circle(15.0, y + WIRE_HIGH * 0.5, 5.0, if on { red } else { Color::new(0.4, 0.12, 0.10, a) });
        draw_text(head, 28.0, y + 23.0, 18.0, Color::new(0.97, 0.93, 0.84, a));
    }
}
