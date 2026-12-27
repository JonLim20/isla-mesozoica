// How wildfires look (see wildfire.rs): burnt ground, flames, smoke and their glow at night. Only draws. Placeholder shapes, until Jon
// has art for them.

use crate::render::Cam;
use crate::sim::wildfire::{Wildfire, SCAR_SECS};
use crate::sim::{sleep, World};
use crate::terrain::{CELL_SIZE, GRID_H, GRID_W, WORLD_H, WORLD_W};
use macroquad::prelude::*;

fn luck(c: u32, k: u32) -> f32 {
    let h = (c.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B);
    ((h ^ (h >> 15)) % 1000) as f32 / 1000.0
}

/// A round spot with fewer corners than `draw_circle` gives it: a big fire has thousands.
fn blot(x: f32, y: f32, r: f32, col: Color) {
    draw_poly(x, y, if r > 24.0 { 14 } else { 8 }, r, 0.0, col);
}

fn on_screen(cam: &Cam, x: f32, y: f32, r: f32) -> Option<Vec2> {
    let p = cam.to_screen(x, y);
    let r = r * cam.zoom;
    (p.x > -r && p.y > -r && p.x < screen_width() + r && p.y < screen_height() + r).then_some(p)
}

/// Blackened ground, under everything that stands on it. It greens over as the scar fades.
pub fn draw_scars(world: &World, cam: &Cam) {
    if !world.wild.any_scars() {
        return;
    }
    let (a, b) = (cam.to_world(-40.0, -40.0), cam.to_world(screen_width() + 40.0, screen_height() + 40.0));
    let span = |lo: f32, hi: f32, most: f32, n: usize| ((lo.clamp(0.0, most) / CELL_SIZE) as usize)..(((hi.clamp(0.0, most) / CELL_SIZE).ceil() as usize).min(n));
    for j in span(a.y, b.y, WORLD_H, GRID_H) {
        for i in span(a.x, b.x, WORLD_W, GRID_W) {
            let cell = (j * GRID_W + i) as u32;
            let (x, y) = Wildfire::mid(cell);
            let s = world.wild.scar_at(x, y, world.time);
            if s <= 0.02 {
                continue;
            }
            let p = cam.to_screen(x + (luck(cell, 1) - 0.5) * 16.0, y + (luck(cell, 2) - 0.5) * 16.0);
            let z = cam.zoom;
            // (black, then the brown and green of what comes up through the ash)
            let old = 1.0 - s;
            for (r, a) in [(50.0, 0.32), (33.0, 0.46)] {
                blot(p.x, p.y, r * z, Color::new(0.07 + 0.16 * old, 0.06 + 0.30 * old, 0.05 + 0.07 * old, a * s.sqrt()));
            }
        }
    }
    let _ = SCAR_SECS;
}

/// The flames and the smoke over them.
pub fn draw_flames(world: &World, cam: &Cam, t: f32) {
    let z = cam.zoom;
    let (wx, wy) = world.wind_dir();
    let gust = world.gust();
    // (the more there is of it in view, the fewer tongues to a cell)
    let seen = world.wild.burning.iter().filter(|q| { let (x, y) = Wildfire::mid(q.cell); on_screen(cam, x, y, 60.0).is_some() }).count();
    let most = if seen > 160 { 3 } else if seen > 70 { 4 } else { 6 };
    for q in &world.wild.burning {
        let (x, y) = Wildfire::mid(q.cell);
        let Some(p) = on_screen(cam, x, y, 60.0) else { continue };
        let age = q.lasts - q.left;
        let k = (age / 1.5).min(1.0) * (q.left / (q.lasts * 0.4)).clamp(0.25, 1.0);
        blot(p.x, p.y, (44.0 * z).max(2.0), Color::new(1.0, 0.42, 0.10, 0.20 * k));
        if z < 0.18 {
            blot(p.x, p.y, (24.0 * z).max(1.8), Color::new(1.0, 0.55, 0.15, 0.9 * k));
            continue;
        }
        let n = if z > 0.5 { most } else { most.min(3) };
        for i in 0..n {
            let (u, v) = (luck(q.cell, 10 + i) - 0.5, luck(q.cell, 30 + i) - 0.5);
            let at = p + vec2(u, v) * 46.0 * z;
            let flick = 0.8 + 0.3 * (t * (8.0 + 5.0 * luck(q.cell, 50 + i)) + luck(q.cell, 70 + i) * 6.3).sin();
            let h = (20.0 + 20.0 * luck(q.cell, 90 + i)) * k * flick * z;
            let lean = vec2(wx, wy * 0.4) * h * 0.7 * gust;
            for (col, s) in [(Color::from_rgba(214, 70, 24, 235), 1.0), (Color::from_rgba(250, 150, 40, 240), 0.68), (Color::from_rgba(255, 228, 130, 245), 0.36)] {
                let w = h * 0.34 * s;
                blot(at.x, at.y - w * 0.4, w, col);
                draw_triangle(vec2(at.x - w, at.y - w * 0.5), vec2(at.x + w, at.y - w * 0.5), vec2(at.x + lean.x * s, at.y + lean.y * s - h * s), col);
            }
        }
    }
    // buildings
    if let Some(nav) = &world.nav {
        for &b in &world.wild.gutted {
            let h = &nav.ruins.buildings[b];
            shade_house(h, cam, Color::new(0.05, 0.04, 0.04, 0.62));
        }
        for &(b, left) in &world.wild.houses {
            let h = &nav.ruins.buildings[b];
            shade_house(h, cam, Color::new(0.25, 0.07, 0.02, 0.35));
            for i in 0..(h.w * h.h / 900.0).clamp(6.0, 26.0) as u32 {
                let c = b as u32 + 7000;
                let (x, y) = h.to_world((luck(c, i) - 0.5) * h.w * 0.9, (luck(c, i + 100) - 0.5) * h.h * 0.9);
                let Some(p) = on_screen(cam, x, y, 60.0) else { continue };
                let s = (26.0 + 16.0 * luck(c, i + 200)) * z * (left / 30.0).clamp(0.3, 1.0) * (0.85 + 0.25 * (t * 9.0 + i as f32 * 1.9).sin());
                for (col, k) in [(Color::from_rgba(214, 70, 24, 225), 1.0), (Color::from_rgba(250, 160, 48, 235), 0.62), (Color::from_rgba(255, 230, 140, 240), 0.3)] {
                    let w = s * 0.36 * k;
                    blot(p.x, p.y - w * 0.4, w, col);
                    draw_triangle(vec2(p.x - w, p.y - w * 0.5), vec2(p.x + w, p.y - w * 0.5), vec2(p.x + wx * s * 0.3 * k, p.y - s * k), col);
                }
            }
        }
    }
    // smoke, driven off downwind (from every other cell or so, or it would hide the fire)
    if z > 0.06 {
        let drift = 90.0 + 160.0 * gust;
        for q in world.wild.burning.iter().filter(|q| luck(q.cell, 5) < if seen > 120 { 0.2 } else { 0.4 }) {
            let (x, y) = Wildfire::mid(q.cell);
            for i in 0..3 {
                let u = (t * 0.22 + luck(q.cell, 200) + i as f32 / 3.0).fract();
                let Some(p) = on_screen(cam, x + wx * drift * u, y + wy * drift * u - 50.0 * u, 80.0) else { continue };
                blot(p.x, p.y, (16.0 + 46.0 * u) * z, Color::new(0.30, 0.28, 0.27, 0.20 * (1.0 - u) * (u * 6.0).min(1.0)));
            }
        }
    }
}

fn shade_house(h: &crate::ruins::Building, cam: &Cam, col: Color) {
    let c = h.corners(0.0).map(|q| cam.to_screen(q.0, q.1));
    draw_triangle(c[0], c[1], c[2], col);
    draw_triangle(c[0], c[2], c[3], col);
}

/// Over the dark: the glow of the flames at night, and a flash of lightning.
pub fn draw_glow(world: &World, cam: &Cam, t: f32) {
    let night = sleep::night_depth(world.time_of_day());
    if night > 0.05 {
        for q in world.wild.burning.iter().filter(|q| luck(q.cell, 6) < 0.5) {
            let (x, y) = Wildfire::mid(q.cell);
            let Some(p) = on_screen(cam, x, y, 130.0) else { continue };
            let f = 0.9 + 0.1 * (t * 9.0 + luck(q.cell, 7) * 6.0).sin();
            for (r, a) in [(120.0, 0.035), (60.0, 0.07)] {
                draw_circle(p.x, p.y, r * cam.zoom * f, Color::new(1.0, 0.5, 0.15, a * night));
            }
        }
    }
    if let Some((x, y, at)) = world.wild.flash {
        let age = world.time - at;
        if (0.0..0.5).contains(&age) {
            let k = 1.0 - age / 0.5;
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.85, 0.92, 1.0, 0.35 * k * k));
            let foot = cam.to_screen(x, y);
            let mut p = foot;
            for i in 0..9 {
                let q = vec2(foot.x + (luck(x as u32, i) - 0.5) * 70.0, p.y - 60.0);
                draw_line(p.x, p.y, q.x, q.y, 9.0, Color::new(0.7, 0.85, 1.0, 0.3 * k));
                draw_line(p.x, p.y, q.x, q.y, 3.0, Color::new(1.0, 1.0, 1.0, k));
                p = q;
            }
        }
    }
}
