// PREVIEW ONLY: draws the settlements of ruins.rs into a screenshot, with plain placeholder shapes. The furniture is
// decoration to show what a room is for; the rooms, walls and doors are the generator's own.

use crate::noise::Rng;
use crate::render::Cam;
use crate::ruins::*;
use crate::sim::*;
use crate::species::*;
use macroquad::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

/// The settlements being shown, if any (set once, by the ISLA_RUINS screenshot option).
pub static SHOWN: OnceLock<Ruins> = OnceLock::new();

fn c(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn quad(p: [Vec2; 4], col: Color) {
    draw_triangle(p[0], p[1], p[2], col);
    draw_triangle(p[0], p[2], p[3], col);
}

/// A rectangle in a building's own frame.
fn block(b: &Building, cam: &Cam, x0: f32, y0: f32, x1: f32, y1: f32, col: Color) {
    let p = |x: f32, y: f32| {
        let w = b.to_world(x, y);
        cam.to_screen(w.0, w.1)
    };
    quad([p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)], col);
}

fn seen(cam: &Cam, x: f32, y: f32, r: f32) -> bool {
    let s = cam.to_screen(x, y);
    let r = r * cam.zoom;
    s.x > -r && s.y > -r && s.x < screen_width() + r && s.y < screen_height() + r
}

/// Roofs are drawn from far off, and lifted away close up (ISLA_RUINS_ROOFS=1 or 0 to choose).
fn roofs(cam: &Cam) -> bool {
    std::env::var("ISLA_RUINS_ROOFS").map_or(cam.zoom < 0.3, |v| v == "1")
}

/// Time spent drawing the settlements (microseconds) and how often, for the report at the end of a screenshot.
static SPENT: AtomicU64 = AtomicU64::new(0);
static TIMES: AtomicU64 = AtomicU64::new(0);

pub fn report() {
    let n = TIMES.load(Ordering::Relaxed);
    if n > 0 {
        println!("settlements drawn {} times, {:.3} ms each", n, SPENT.load(Ordering::Relaxed) as f64 / 1000.0 / n as f64);
    }
}

/// Everything under the animals.
pub fn draw_ground(cam: &Cam) {
    let t0 = crate::clock::Instant::now();
    if let Some(r) = SHOWN.get() {
        ground(r, cam);
        SPENT.fetch_add((t0.elapsed().as_secs_f64() * 1e6) as u64, Ordering::Relaxed);
        TIMES.fetch_add(1, Ordering::Relaxed);
    }
}

fn ground(r: &Ruins, cam: &Cam) {
    let z = cam.zoom;
    let wide = |w: f32| (w * z).max(if w > 40.0 { 2.6 } else { 1.8 });
    for (edge, only_bridges) in [(true, false), (false, false), (true, true), (false, true)] {
        for road in r.roads.iter().filter(|q| q.bridge == only_bridges) {
            let w = wide(road.width) + if edge { (7.0 * z).max(1.0) } else { 0.0 };
            let col = match (road.bridge, edge) {
                (true, true) => c(70, 66, 62),
                (true, false) => c(150, 143, 132),
                (false, true) => c(96, 92, 80),
                (false, false) => if road.street { c(126, 124, 119) } else { c(140, 135, 126) },
            };
            for q in road.pts.windows(2) {
                if !seen(cam, q[0].0, q[0].1, 120.0) {
                    continue;
                }
                let (a, b) = (cam.to_screen(q[0].0, q[0].1), cam.to_screen(q[1].0, q[1].1));
                draw_line(a.x, a.y, b.x, b.y, w, col);
                if !road.bridge {
                    draw_circle(a.x, a.y, w * 0.5, col);
                    draw_circle(b.x, b.y, w * 0.5, col);
                }
            }
        }
    }
    // cracks, potholes and grass coming through
    if z > 0.25 {
        for road in &r.roads {
            for (i, q) in road.pts.windows(2).enumerate() {
                if !seen(cam, q[0].0, q[0].1, 80.0) {
                    continue;
                }
                let mut rng = Rng::new((q[0].0 as u64) << 20 ^ q[0].1 as u64 ^ i as u64);
                for _ in 0..2 {
                    let h = road.width * 0.5;
                    let p = cam.to_screen(q[0].0 + rng.range(-h, h), q[0].1 + rng.range(-h, h));
                    let to = p + vec2(rng.range(-14.0, 14.0), rng.range(-14.0, 14.0)) * z;
                    if rng.chance(0.45) {
                        draw_circle(p.x, p.y, rng.range(2.0, 6.0) * z, c(88, 116, 62));
                    } else {
                        draw_line(p.x, p.y, to.x, to.y, (1.6 * z).max(1.0), c(74, 72, 70));
                    }
                }
            }
        }
    }
    for p in r.pools.iter().filter(|p| seen(cam, p.x, p.y, p.r * 1.5)) {
        let s = cam.to_screen(p.x, p.y);
        let k = (p.r * z).max(1.5);
        match p.kind {
            Drink::Pond => {
                let turn = p.x % 180.0;
                draw_ellipse(s.x, s.y, k * 1.16, k * 1.0, turn, c(92, 96, 62));
                draw_ellipse(s.x, s.y, k, k * 0.86, turn, c(74, 134, 142));
                draw_ellipse(s.x, s.y, k * 0.62, k * 0.5, turn, c(52, 106, 124));
            }
            Drink::Fountain => {
                draw_circle(s.x, s.y, k, c(168, 162, 150));
                draw_circle(s.x, s.y, k * 0.8, c(70, 130, 140));
                draw_circle(s.x, s.y, k * 0.24, c(178, 172, 160));
            }
            Drink::Trough => {
                draw_rectangle(s.x - k * 1.3, s.y - k * 0.6, k * 2.6, k * 1.2, c(110, 100, 86));
                draw_rectangle(s.x - k * 1.1, s.y - k * 0.4, k * 2.2, k * 0.8, c(70, 130, 140));
            }
        }
    }
    let up = roofs(cam);
    for b in r.buildings.iter().filter(|b| seen(cam, b.x, b.y, (b.w + b.h) * 0.6)) {
        for q in &b.rooms {
            // (the shadow falls the same way whichever way the building faces)
            let (dx, dy) = turn(10.0, 12.0, -b.angle);
            block(b, cam, q.x0 + dx, q.y0 + dy, q.x1 + dx, q.y1 + dy, Color::new(0.0, 0.0, 0.0, 0.16));
        }
        if !up {
            floors(b, cam);
        }
    }
}

fn floors(b: &Building, cam: &Cam) {
    let z = cam.zoom;
    let near = |x0: f32, y0: f32, x1: f32, y1: f32| {
        b.openings.iter().any(|o| {
            let m = o.width * 0.5 + 14.0;
            o.x > x0 - m && o.x < x1 + m && o.y > y0 - m && o.y < y1 + m
        })
    };
    for (i, q) in b.rooms.iter().enumerate() {
        let col = match q.kind {
            Use::Room => c(158, 134, 104),
            Use::Hall => c(148, 146, 138),
            Use::Corridor => c(176, 172, 158),
            Use::Ward => c(166, 182, 176),
            Use::Class => c(170, 150, 112),
            Use::Office => c(142, 148, 132),
            Use::Store => c(140, 130, 114),
            Use::Basin => c(142, 140, 134),
        };
        block(b, cam, q.x0, q.y0, q.x1, q.y1, col);
        let mut rng = Rng::new((b.x as u64) * 7919 + (b.y as u64) * 31 + i as u64);
        // damp, dirt and moss
        for _ in 0..(q.w() * q.h() / 2600.0) as usize + 1 {
            let (x, y) = (rng.range(q.x0 + 8.0, q.x1 - 8.0), rng.range(q.y0 + 8.0, q.y1 - 8.0));
            let w = b.to_world(x, y);
            let s = cam.to_screen(w.0, w.1);
            let col = if rng.chance(0.4) { Color::new(0.32, 0.42, 0.2, 0.28) } else { Color::new(0.25, 0.2, 0.14, 0.16) };
            let k = rng.range(4.0, 13.0).min(x - q.x0).min(q.x1 - x).min(y - q.y0).min(q.y1 - y);
            draw_circle(s.x, s.y, k * z, col);
        }
        let mut thing = |x: f32, y: f32, w: f32, h: f32, col: Color| {
            if x > q.x0 + 2.0 && y > q.y0 + 2.0 && x + w < q.x1 - 2.0 && y + h < q.y1 - 2.0 && !near(x, y, x + w, y + h) {
                block(b, cam, x + 1.5, y + 2.0, x + w + 1.5, y + h + 2.0, Color::new(0.0, 0.0, 0.0, 0.2));
                block(b, cam, x, y, x + w, y + h, col);
            }
        };
        match q.kind {
            Use::Ward => {
                let mut x = q.x0 + 8.0;
                while x < q.x1 - 20.0 {
                    for y in [q.y0 + 5.0, q.y1 - 31.0] {
                        if rng.chance(0.6) {
                            thing(x, y, 14.0, 26.0, c(214, 216, 208));
                        }
                    }
                    x += 26.0;
                }
            }
            Use::Class => {
                let (mut x, step) = (q.x0 + 16.0, 24.0);
                while x < q.x1 - 18.0 {
                    let mut y = q.y0 + 16.0;
                    while y < q.y1 - 14.0 {
                        if rng.chance(0.6) {
                            thing(x + rng.range(-3.0, 3.0), y + rng.range(-3.0, 3.0), 11.0, 7.0, c(118, 86, 54));
                        }
                        y += step;
                    }
                    x += step;
                }
            }
            Use::Office => {
                thing(q.x0 + 8.0, q.y0 + 8.0, 26.0, 12.0, c(104, 78, 52));
                thing(q.x1 - 18.0, q.y1 - 34.0, 11.0, 26.0, c(92, 98, 100));
            }
            Use::Room => {
                thing(q.x0 + 5.0, q.y0 + 5.0, 17.0, 28.0, c(188, 170, 150));
                thing(q.x1 - 24.0, q.y1 - 22.0, 16.0, 14.0, c(108, 78, 50));
            }
            Use::Store => {
                for _ in 0..(q.w() * q.h() / 3600.0) as usize + 1 {
                    let k = rng.range(11.0, 20.0);
                    thing(rng.range(q.x0 + 4.0, q.x1 - 24.0), rng.range(q.y0 + 4.0, q.y1 - 24.0), k, k, c(150, 110, 66));
                }
            }
            Use::Hall if b.kind == Kind::Factory => {
                let mut x = q.x0 + 50.0;
                while x < q.x1 - 80.0 {
                    for f in [0.2, 0.62] {
                        if rng.chance(0.8) {
                            thing(x, q.y0 + q.h() * f, 54.0, 32.0, c(86, 104, 110));
                        }
                    }
                    x += 104.0;
                }
            }
            Use::Hall if b.kind == Kind::Chapel => {
                let mut y = q.y0 + 40.0;
                while y < q.y1 - 30.0 {
                    thing(q.x0 + 8.0, y, q.w() * 0.5 - 20.0, 6.0, c(110, 80, 52));
                    thing(q.x0 + q.w() * 0.5 + 12.0, y, q.w() * 0.5 - 20.0, 6.0, c(110, 80, 52));
                    y += 18.0;
                }
            }
            Use::Basin => {
                let m = q.w() * 0.2;
                block(b, cam, q.x0 + m - 5.0, q.y0 + q.h() * 0.24 - 5.0, q.x1 - m + 5.0, q.y1, c(104, 100, 94));
                block(b, cam, q.x0 + m, q.y0 + q.h() * 0.24, q.x1 - m, q.y1, c(56, 108, 126));
            }
            _ => {}
        }
    }
    // walls, with pale tops
    let t = 3.2f32.max(1.1 / z);
    for (x0, y0, x1, y1) in b.walls() {
        block(b, cam, x0 - t, y0 - t, x1 + t, y1 + t, c(64, 58, 54));
    }
    for (x0, y0, x1, y1) in b.walls() {
        block(b, cam, x0 - t * 0.45, y0 - t * 0.45, x1 + t * 0.45, y1 + t * 0.45, c(196, 186, 170));
    }
    for (i, o) in b.openings.iter().enumerate() {
        let h = o.width * 0.5;
        if o.breach {
            // tumbled wall
            let mut rng = Rng::new((b.x as u64) * 31 + i as u64 * 977 + 5);
            for _ in 0..(o.width / 5.0) as usize {
                let (along, off) = (rng.range(-h, h), rng.range(-13.0, 13.0));
                let k = rng.range(2.0, 4.6);
                let (x, y) = if o.vertical { (o.x + off, o.y + along) } else { (o.x + along, o.y + off) };
                block(b, cam, x - k, y - k, x + k, y + k * 0.8, c(158, 146, 130));
            }
        } else if o.open {
            // the leaf stands open, back against the jamb
            let k = o.width.min(34.0);
            if o.vertical {
                block(b, cam, o.x, o.y - h - 1.6, o.x + k, o.y - h + 1.6, c(214, 150, 70));
            } else {
                block(b, cam, o.x - h - 1.6, o.y - k, o.x - h + 1.6, o.y, c(214, 150, 70));
            }
        } else if o.vertical {
            block(b, cam, o.x - 2.4, o.y - h, o.x + 2.4, o.y + h, c(140, 52, 40));
        } else {
            block(b, cam, o.x - h, o.y - 2.4, o.x + h, o.y + 2.4, c(140, 52, 40));
        }
    }
}

/// Roofs go over the animals.
pub fn draw_roofs(cam: &Cam) {
    let Some(r) = SHOWN.get() else { return };
    if !roofs(cam) {
        return;
    }
    for b in r.buildings.iter().filter(|b| seen(cam, b.x, b.y, (b.w + b.h) * 0.6)) {
        let col = match b.kind {
            Kind::Shack | Kind::Barn => c(134, 104, 78),
            Kind::House => [c(158, 88, 66), c(142, 98, 76), c(128, 110, 98)][(b.x as usize) % 3],
            Kind::Shop | Kind::Garage | Kind::Market => c(120, 128, 134),
            Kind::Chapel => c(98, 92, 104),
            Kind::Clinic | Kind::Hospital => c(196, 200, 194),
            Kind::School | Kind::Hotel => c(176, 148, 112),
            Kind::Warehouse | Kind::Factory | Kind::DryDock => c(128, 142, 150),
        };
        let dark = Color::new(col.r * 0.72, col.g * 0.72, col.b * 0.72, 1.0);
        for q in &b.rooms {
            block(b, cam, q.x0 - 7.0, q.y0 - 7.0, q.x1 + 7.0, q.y1 + 7.0, dark);
        }
        for q in &b.rooms {
            block(b, cam, q.x0 - 3.0, q.y0 - 3.0, q.x1 + 3.0, q.y1 + 3.0, col);
        }
        let mut rng = Rng::new((b.x as u64) * 131 + b.y as u64);
        for q in &b.rooms {
            // fallen in here and there
            if rng.chance(0.25) {
                let (w, h) = (rng.range(0.15, 0.45) * q.w(), rng.range(0.15, 0.45) * q.h());
                let (x, y) = (rng.range(q.x0, q.x1 - w), rng.range(q.y0, q.y1 - h));
                block(b, cam, x, y, x + w, y + h, c(58, 52, 46));
            }
        }
    }
}

/// Names over the settlements (whole-island pictures) and a caption.
pub fn draw_labels(cam: &Cam) {
    let Some(r) = SHOWN.get() else { return };
    let tag = |s: &str, x: f32, y: f32, size: f32| {
        let m = measure_text(s, None, size as u16, 1.0);
        draw_rectangle(x - m.width * 0.5 - 6.0, y - size * 0.75, m.width + 12.0, size, Color::new(0.05, 0.08, 0.1, 0.72));
        draw_text(s, x - m.width * 0.5, y, size, WHITE);
    };
    let k = screen_width() / 1600.0;
    if cam.zoom < 0.1 {
        for s in &r.settlements {
            let p = cam.to_screen(s.x, s.y);
            let (name, size) = match s.site {
                Site::Port => ("PORT TOWN", 30.0),
                Site::Town => ("INLAND TOWN", 30.0),
                Site::Village => ("village", 22.0),
                Site::Outpost => ("outpost", 18.0),
            };
            let up = s.hh.max(s.hw * 0.75) * cam.zoom + 12.0;
            tag(name, p.x, p.y - up, size * k);
        }
        for b in &r.buildings {
            // lone shacks are too small to see from here, so they are ringed
            if matches!(b.kind, Kind::Shack | Kind::Barn) && r.settlements.iter().all(|s| (s.x - b.x).hypot(s.y - b.y) > s.hw + 300.0) {
                let p = cam.to_screen(b.x, b.y);
                draw_circle_lines(p.x, p.y, 7.0 * k, 1.6, c(255, 226, 120));
            }
        }
    }
    if let Ok(s) = std::env::var("ISLA_RUINS_CAPTION") {
        let size = 30.0 * k;
        let m = measure_text(&s, None, size as u16, 1.0);
        tag(&s, m.width * 0.5 + 16.0, size + 6.0, size);
    }
}

/// ISLA_RUINS=<view>: puts settlements on the island in front of the camera. Views: island, port, town, village:<n>,
/// outpost:<n>, or a kind of building, such as factory:<n>. The world is only ever drawn after this, never stepped.
pub fn stage(world: &mut World, decor: &mut Vec<crate::render::Decor>, cam: &mut Cam, view: &str) {
    let ruins = generate(&world.terrain);
    decor.retain(|d| !ruins.built_on(d.x, d.y, 14.0));
    let (what, nth) = view.split_once(':').map_or((view, 0), |(a, b)| (a, b.parse().unwrap_or(0)));
    world.trees.retain(|t| !ruins.built_on(t.x, t.y, 20.0));
    world.plants.retain(|t| t.kind >= FISH || !ruins.built_on(t.x, t.y, 8.0));
    world.cover.retain(|t| !ruins.built_on(t.x, t.y, 20.0));
    world.rocks.retain(|t| !ruins.built_on(t.x, t.y, t.r + 10.0));
    world.colonies.retain(|t| !ruins.built_on(t.x, t.y, 10.0));
    world.creatures.retain(|t| !ruins.buildings.iter().any(|b| b.covers(t.x, t.y, 40.0)));
    world.names.clear();
    world.bookmarks.clear();
    let mut rng = Rng::new(world.terrain.seed as u64 + 77);
    for &(x, y, g) in &ruins.greens {
        match g {
            Green::Tree => world.trees.push(Tree { x, y, r: rng.range(20.0, 32.0), kind: rng.below(2) as u8, foliage: 60.0, max: 60.0 }),
            Green::Fruit => world.trees.push(Tree { x, y, r: rng.range(12.0, 16.0), kind: 3, foliage: 60.0, max: 60.0 }),
            Green::Shrub => world.plants.push(Plant { x, y, food: 26.0, max: 30.0, kind: if rng.chance(0.5) { P_FRUIT } else { P_FERN }, vigor: 1.0 }),
        }
    }
    let mut fit = |x: f32, y: f32, w: f32, h: f32| {
        cam.x = x;
        cam.y = y;
        cam.zoom = (screen_width() / w).min(screen_height() / h);
        cam.target_zoom = cam.zoom;
    };
    let site = |k: Site| ruins.settlements.iter().filter(move |s| s.site == k).nth(nth);
    let at = match what {
        "port" => site(Site::Port),
        "town" => site(Site::Town),
        "village" => site(Site::Village),
        "outpost" => site(Site::Outpost),
        _ => None,
    };
    if what == "island" {
        fit(crate::terrain::WORLD_W * 0.5, crate::terrain::WORLD_H * 0.5, crate::terrain::WORLD_W, crate::terrain::WORLD_H);
    } else if let Some(s) = at {
        // the box round a settlement as it is turned
        let (sn, cs) = (s.angle.sin().abs(), s.angle.cos().abs());
        let pad = if s.hw > 800.0 { 1.0 } else if s.hw > 300.0 { 1.12 } else { 1.7 };
        fit(s.x, s.y, 2.0 * pad * (s.hw * cs + s.hh * sn), 2.0 * pad * (s.hw * sn + s.hh * cs));
    } else if let Some(b) = ruins.buildings.iter().filter(|b| format!("{:?}", b.kind).to_lowercase() == what).nth(nth) {
        let (sn, cs) = (b.angle.sin().abs(), b.angle.cos().abs());
        fit(b.x, b.y, 1.16 * (b.w * cs + b.h * sn) + 60.0, 1.16 * (b.w * sn + b.h * cs) + 60.0);
        // a few animals set down inside, to show its size: each in a room it could have walked to
        let mut used = vec![false; b.rooms.len()];
        for sp in [TREX, CARN, DRYO, VELO, TROO, DRYO] {
            let Some(k) = world.creatures.iter().position(|q| q.sp == sp && q.is_adult() && !b.covers(q.x, q.y, 0.0)) else { continue };
            let r = world.creatures[k].radius();
            let ok = b.reachable(r * 1.1);
            let room = (0..b.rooms.len()).filter(|&i| ok[i] && !used[i] && b.rooms[i].kind != Use::Basin && b.rooms[i].w().min(b.rooms[i].h()) > r * 3.6);
            let best = if sp == TREX { room.max_by(|&i, &j| b.rooms[i].w().total_cmp(&b.rooms[j].w())) } else { let v: Vec<usize> = room.collect(); if v.is_empty() { None } else { Some(v[rng.below(v.len())]) } };
            if let Some(i) = best {
                used[i] = true;
                let m = b.rooms[i].mid();
                let (x, y) = b.to_world(m.0, m.1);
                let q = &mut world.creatures[k];
                (q.x, q.y) = (x, y);
                q.heading = b.angle + if b.rooms[i].w() > b.rooms[i].h() { 0.0 } else { std::f32::consts::FRAC_PI_2 };
            }
        }
    } else {
        println!("no {} on this island", view);
    }
    println!("seed {}: {} buildings, {} settlements, view {}, {:.2} px a unit", world.terrain.seed, ruins.buildings.len(), ruins.settlements.len(), view, cam.zoom);
    let _ = SHOWN.set(ruins);
}
