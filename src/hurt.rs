//! How hurt an animal looks (Jon, 24 Dec 2026: "more obvious signs of dino injury"): rakes and stains on the hide,
//! drips, a lurching gait, a ruined eye, a stump, and drops of blood over it that say how bad it is. A part of the
//! drawing (a child of render.rs): it only reads the animal, so nothing here can change what happens to one.

use super::*;

/// Below this share of its health a wounded animal is badly hurt, and below the next it is close to death.
const BADLY: f32 = 0.6;
const DYING: f32 = 0.3;

/// How badly hurt it is: 0 not at all, 1 hurt, 2 badly (or a serious wound or a broken leg), 3 close to death. Weakness
/// from hunger or thirst alone doesn't count, nor do old injuries it has got over (those show on the body).
pub fn level(c: &Creature) -> u8 {
    let left = c.health / c.max_health().max(1.0);
    // (a wound closes before the health it cost comes back)
    let mending = c.cause == "wounds" && left < 0.85;
    if !(c.wound_minor > 0.0 || c.wound_serious > 0.0 || c.broken_leg > 0.0 || c.bleed_t > 0.0 || c.fracture_t > 0.0 || mending) {
        0
    } else if left < DYING {
        3
    } else if left < BADLY || c.wound_serious > 0.0 || c.broken_leg > 0.0 {
        2
    } else {
        1
    }
}

/// How the hurt body carries itself: (how far it lurches to one side, in body radii, and how far it is turned).
pub fn gait(c: &Creature, t: f32) -> (f32, f32) {
    let limp = if c.broken_leg > 0.0 { 1.0 } else if c.lame || c.lost_limb || c.fracture_t > 0.0 { 0.65 } else { 0.0 };
    let side = if c.id % 2 == 0 { 1.0 } else { -1.0 };
    let (mut lurch, mut turn) = (0.0, 0.0);
    if limp > 0.0 && c.speed_now > 3.0 {
        // down hard on the bad leg, then a slower heave back up
        let dip = (c.walk_phase * 2.0).sin().max(0.0).powf(0.7);
        lurch += side * 0.3 * limp * dip;
        turn += side * 0.17 * limp * dip;
    }
    if level(c) == 3 && c.state != State::Sleeping {
        // reeling
        let k = t * 1.7 + (c.id % 13) as f32;
        lurch += 0.1 * k.sin();
        turn += 0.07 * (k * 0.8 + 1.0).sin();
    }
    (lurch, turn)
}

/// The colour an animal close to death is washed with (white for the rest), and the black of its burns.
pub fn pallor(c: &Creature) -> Color {
    let p = if level(c) == 3 { Color::new(0.86, 0.79, 0.77, 1.0) } else { WHITE };
    let soot = 1.0 - 0.7 * c.burn.clamp(0.0, 1.0);
    Color::new(p.r * soot, p.g * soot, p.b * soot, 1.0)
}

/// A number from 0 to 1 that stays the same for this animal and this `k`.
fn luck(c: &Creature, k: u32) -> f32 {
    let h = (c.id.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B);
    ((h ^ (h >> 15)) % 1000) as f32 / 1000.0
}

/// One cut from `a` to `b`: open in the middle and pointed at the ends, dark at the lips and raw inside.
fn cut(a: Vec2, b: Vec2, w: f32, raw: Color) {
    let across = (b - a).perp().normalize_or_zero();
    let mid = (a + b) * 0.5 + across * w * 0.6;
    for (w, col) in [(w * 0.5 + (w * 0.22).max(0.7), Color::new(0.16, 0.02, 0.02, 0.9)), (w * 0.5, raw)] {
        draw_triangle(a, b, mid + across * w, col);
        draw_triangle(a, b, mid - across * w, col);
    }
}

/// The wounds on the body at `s`, facing `h`: `half` is half the length of its trunk and `wide` half its width.
pub fn draw_wounds(c: &Creature, s: Vec2, h: f32, half: f32, wide: f32, t: f32) {
    let n = level(c);
    let at = |f: f32, o: f32| s + rot(vec2(f * half, o * wide), h);
    if c.lost_limb {
        // the stump: puckered flesh at the hip, for life
        for (f, o, r, col) in [(-0.45, 0.8, 0.34, Color::new(0.2, 0.05, 0.05, 0.9)), (-0.45, 0.8, 0.26, Color::new(0.55, 0.2, 0.18, 1.0)), (-0.4, 0.86, 0.13, Color::new(0.74, 0.36, 0.32, 1.0))] {
            let q = at(f, o);
            draw_ellipse(q.x, q.y, wide * r * 1.3, wide * r, h.to_degrees(), col);
        }
    }
    if n == 0 {
        return;
    }
    // red while it bleeds, darkening to a scab as it closes
    let fresh = if c.bleed_t > 0.0 { 1.0 } else if c.wound_serious > 0.0 || c.wound_minor > 0.0 { 0.6 } else { 0.15 };
    let raw = Color::new(0.36 + 0.5 * fresh, 0.05 + 0.03 * fresh, 0.04 + 0.03 * fresh, 1.0);
    let stain = Color::new(0.24 + 0.26 * fresh, 0.02, 0.02, 0.5);
    let sets = [0, 1, 3, 5][n as usize];
    // (stains first, so that no cut is under one)
    let place = |k: u32| {
        let f = [0.28, -0.3, -0.02, 0.52, -0.6][k as usize] + 0.12 * (luck(c, k) - 0.5);
        let o = (if (k + c.id) % 2 == 0 { 1.0 } else { -1.0 }) * (0.22 + 0.3 * luck(c, k + 10));
        (f, o)
    };
    for k in 0..sets {
        let (f, o) = place(k);
        let q = at(f, o * 1.15);
        let big = 0.8 + 0.4 * luck(c, k + 20);
        draw_ellipse(q.x, q.y, half * 0.24 * big, wide * 0.36 * big, h.to_degrees(), stain);
        // a run of blood down the flank
        let e = at(f - 0.06, o.signum() * 0.88);
        draw_line(q.x, q.y, e.x, e.y, (wide * 0.12).max(1.0), stain);
    }
    for k in 0..sets {
        let (f, o) = place(k);
        let slant = 0.5 + 0.7 * luck(c, k + 30);
        let along = rot(vec2(slant.cos(), slant.sin() * o.signum()), h);
        let long = wide * (0.42 + 0.14 * n as f32) * (0.85 + 0.3 * luck(c, k + 40));
        // three claws together, or one gash where three would run into each other
        let claws: &[f32] = if wide > 9.0 { &[-1.0, 0.0, 1.0] } else { &[0.0] };
        let w = (wide * if claws.len() > 1 { 0.11 } else { 0.24 }).max(1.2);
        for &j in claws {
            let q = at(f, o) + along.perp() * j * w * 2.0;
            let l = along * long * (0.5 - 0.12 * j.abs());
            cut(q - l, q + l, w, raw);
        }
    }
    if c.bleed_t > 0.0 {
        // drips falling from the flanks
        for k in 0..1 + n as u32 {
            let ph = (t * 1.5 + luck(c, k + 50)).fract();
            let q = at(0.5 - 0.9 * luck(c, k + 60), (if k % 2 == 0 { 1.0 } else { -1.0 }) * (0.85 + 0.45 * ph));
            draw_circle(q.x, q.y, (wide * 0.13).max(1.3) * (1.0 - 0.3 * ph), Color::new(0.75, 0.04, 0.04, 1.0 - ph * ph));
        }
    }
}

/// Lost eyes on the head at `hp`, facing `ha`, `hs` half its width across: a dark socket, bleeding down the cheek.
pub fn draw_lost_eyes(c: &Creature, hp: Vec2, ha: f32, hs: f32) {
    // (the left one goes first)
    for side in [-1.0f32, 1.0].into_iter().take(c.eyes_lost as usize) {
        let e = hp + rot(vec2(0.15, side * 0.42) * hs, ha);
        let q = hp + rot(vec2(0.7, side * 0.36) * hs, ha);
        draw_line(e.x, e.y, q.x, q.y, (hs * 0.15).max(1.0), Color::new(0.5, 0.04, 0.04, 0.85));
        draw_circle(e.x, e.y, (hs * 0.24).max(1.6), Color::new(0.6, 0.07, 0.06, 1.0));
        draw_circle(e.x, e.y, (hs * 0.14).max(0.9), Color::new(0.1, 0.02, 0.02, 1.0));
    }
}

/// The one of these animals under the pointer (the nearest, if several are): only it has its drops shown, and the selected one
/// (Jon, 24 Dec 2026). On a touch screen that is the one last tapped.
pub fn pointed<'a>(some: impl Iterator<Item = &'a Creature>, cam: &Cam) -> Option<u32> {
    let m = Vec2::from(mouse_position());
    // (a little room around the small ones, which are hard to stay on)
    let reach = |c: &Creature| (c.radius() * c.draw_scale() * cam.zoom * 1.7).max(16.0);
    some.map(|c| (c.id, cam.to_screen(c.x, c.y).distance(m) / reach(c))).filter(|q| q.1 < 1.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0)
}

fn drop(x: f32, y: f32, r: f32, col: Color) {
    draw_circle(x, y, r, col);
    draw_triangle(vec2(x - r * 0.88, y - r * 0.45), vec2(x + r * 0.88, y - r * 0.45), vec2(x, y - r * 2.1), col);
}

/// Over a hurt animal, its middle at `x` and its foot at `y`: one drop of blood for hurt, two for badly hurt, three for close
/// to death (these beat like a pulse), and a snapped bone for a broken leg.
pub fn draw_mark(c: &Creature, x: f32, y: f32, z: f32, t: f32) {
    let n = level(c);
    if n == 0 {
        return;
    }
    let r = (3.4 + 1.4 * z).clamp(3.6, 6.0) * if n == 3 { 1.0 + 0.16 * (t * 7.0).sin().max(0.0) } else { 1.0 };
    let gap = r * 2.5;
    let bone = if c.broken_leg > 0.0 { gap * 1.55 } else { 0.0 };
    let x0 = x - ((n - 1) as f32 * gap + bone) * 0.5;
    let edge = Color::new(0.07, 0.02, 0.02, 0.9);
    for k in 0..n {
        let x = x0 + k as f32 * gap;
        drop(x, y, r + 1.4, edge);
        drop(x, y, r, Color::new(0.93, 0.12, 0.1, 1.0));
        draw_circle(x - r * 0.3, y + r * 0.1, r * 0.25, Color::new(1.0, 0.75, 0.7, 0.8));
    }
    if bone > 0.0 {
        let q = vec2(x0 + (n - 1) as f32 * gap + bone, y - r * 0.4);
        for (grow, col) in [(1.4, edge), (0.0, Color::new(0.97, 0.94, 0.84, 1.0))] {
            for s in [-1.0f32, 1.0] {
                // two halves, apart and at an angle where it snapped
                let a = q + vec2(s * r * 0.35, -r * 0.55);
                let b = q + vec2(s * r * 1.45, r * 0.45);
                let along = (b - a).normalize();
                let (a, e) = (a - along * grow, b + along * r * 0.1);
                draw_line(a.x, a.y, b.x, b.y, r * 0.6 + grow * 2.0, col);
                for k in [-1.0f32, 1.0] {
                    let q = e + along.perp() * k * r * 0.4;
                    draw_circle(q.x, q.y, r * 0.42 + grow, col);
                }
            }
        }
    }
}

/// Lays out five species in seven states of hurt, for a picture (ISLA_HURT=1), or hurts every animal on the island
/// in the ways in turn (ISLA_HURT=all) or in one of them (ISLA_HURT=all1 to all6).
pub fn stage(w: &mut World, what: &str) {
    let ways: [fn(&mut Creature); 7] = [
        |_| {},
        |c| (c.wound_minor, c.bleed_t, c.health) = (60.0, 3.0, c.max_health() * 0.9),
        |c| (c.wound_serious, c.bleed_t, c.health) = (200.0, 9.0, c.max_health() * 0.55),
        |c| (c.wound_serious, c.broken_leg, c.health) = (120.0, 500.0, c.max_health() * 0.5),
        |c| (c.wound_serious, c.bleed_t, c.health) = (250.0, 9.0, c.max_health() * 0.15),
        |c| (c.wound_minor, c.eyes_lost, c.lost_limb, c.health) = (0.0, 1, true, c.max_health()),
        |c| (c.cause, c.eyes_lost, c.health) = ("wounds", 2, c.max_health() * 0.5),
    ];
    if let Some(way) = what.strip_prefix("all") {
        let way = way.parse::<usize>().ok();
        for (i, c) in w.creatures.iter_mut().enumerate() {
            ways[way.unwrap_or(i) % 7](c);
        }
        return;
    }
    let (sx, sy) = (w.stage_x, w.stage_y);
    let row: Vec<Creature> = [TREX, PARA, DEINO, TRIC, DRYO].iter().filter_map(|&sp| w.creatures.iter().find(|c| c.sp == sp && c.is_adult()).copied()).collect();
    w.creatures.clear();
    for (j, q) in row.iter().enumerate() {
        for (i, hurt) in ways.iter().enumerate() {
            let mut c = Creature { id: 900_000 + (j * 7 + i) as u32, x: sx - 330.0 + 110.0 * i as f32, y: sy - 180.0 + 90.0 * j as f32, heading: 0.0, state: State::Wandering, ..*q };
            (c.wound_minor, c.wound_serious, c.broken_leg, c.bleed_t, c.fracture_t, c.lame) = (0.0, 0.0, 0.0, 0.0, 0.0, false);
            c.health = c.max_health();
            hurt(&mut c);
            w.creatures.push(c);
        }
    }
    w.rebuild_index();
}
