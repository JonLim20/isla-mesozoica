// Draws the settlements of ruins.rs with plain placeholder shapes. The furniture is decoration to show what a room is
// for (animals walk over it); the rooms, walls and doors are the ones the animals have to deal with (indoors.rs).

use crate::noise::Rng;
use crate::render::Cam;
use crate::ruins::*;
use crate::sim::*;
use crate::species::*;
use macroquad::prelude::*;
use crate::sim::indoors::Nav;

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

/// Roofs are drawn from far off, and lifted away close up so that the animals inside can be seen.
fn roofs(cam: &Cam) -> bool {
    cam.zoom < 0.3
}

/// On the ground of the airport town.
fn at_airport(r: &Ruins, x: f32, y: f32) -> bool {
    r.settlements.iter().any(|s| s.site == Site::Airport && { let q = turn(x - s.x, y - s.y, -s.angle); q.0.abs() < s.hw + 60.0 && q.1.abs() < s.hh + 60.0 })
}

/// Paint, weeds and tyre marks on the runways, and the slabs of the apron.
fn airfield(r: &Ruins, cam: &Cam) {
    let z = cam.zoom;
    let paint = |a: (f32, f32), b: (f32, f32), w: f32, k: f32| {
        let (p, q) = (cam.to_screen(a.0, a.1), cam.to_screen(b.0, b.1));
        draw_line(p.x, p.y, q.x, q.y, (w * z).max(0.7), Color::new(0.93, 0.92, 0.86, k));
    };
    for road in r.roads.iter().filter(|q| q.street && q.width > 80.0) {
        let n = road.pts.len();
        let (a, b) = (road.pts[0], road.pts[n - 1]);
        let d = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
        let (ux, uy) = ((b.0 - a.0) / d, (b.1 - a.1) / d);
        let p = |u: f32, v: f32| (a.0 + ux * u - uy * v, a.1 + uy * u + ux * v);
        let mut rng = Rng::new((a.0 as u64) * 71 + a.1 as u64);
        if road.width < 150.0 {
            // piano keys at each end, a broken centre line, thin edges
            let h = road.width * 0.5;
            for e in [22.0, d - 72.0] {
                let mut v = -h + 13.0;
                while v < h - 8.0 {
                    paint(p(e, v), p(e + 50.0, v), 6.5, 0.72);
                    v += 13.0;
                }
            }
            let mut u = 110.0;
            while u < d - 120.0 {
                if rng.chance(0.85) {
                    paint(p(u, 0.0), p(u + 46.0, 0.0), 5.0, 0.62);
                }
                u += 84.0;
            }
            // grass along the joints, and tyre marks where they came down
            for _ in 0..(d / 16.0) as usize {
                let (u, v) = (rng.range(0.0, d), rng.range(-h, h));
                let q = p(u, v);
                let s = cam.to_screen(q.0, q.1);
                draw_circle(s.x, s.y, (rng.range(3.0, 11.0) * z).max(0.4), Color::new(0.36, 0.47, 0.25, 0.75));
            }
            for _ in 0..8 {
                let (u, v) = (rng.range(90.0, d * 0.3), rng.range(-16.0, 16.0));
                for u in [u, d - u - 90.0] {
                    let (a, b) = (p(u, v), p(u + 90.0, v + 2.0));
                    let (a, b) = (cam.to_screen(a.0, a.1), cam.to_screen(b.0, b.1));
                    draw_line(a.x, a.y, b.x, b.y, 4.0 * z, Color::new(0.1, 0.1, 0.1, 0.3));
                }
            }
        } else {
            // the apron's slabs
            let h = road.width * 0.5;
            let mut u = 60.0;
            while u < d {
                let (a, b) = (p(u, -h), p(u, h));
                let (a, b) = (cam.to_screen(a.0, a.1), cam.to_screen(b.0, b.1));
                draw_line(a.x, a.y, b.x, b.y, (1.6 * z).max(0.4), Color::new(0.3, 0.32, 0.27, 0.5));
                u += 60.0;
            }
        }
    }
}

/// An old propeller aeroplane from above (placeholder), or only its shadow: that is on the ground, the
/// rest over the animals, so that they walk under the wings.
fn plane(cam: &Cam, p: &Plane, shadow: bool) {
    let z = cam.zoom;
    let &Plane { x, y, angle: a, size: k, twin, broken, paint } = p;
    if !seen(cam, x, y, 100.0 * k) {
        return;
    }
    let paint = [c(206, 84, 62), c(58, 116, 150), c(214, 168, 66), c(92, 134, 96)][paint as usize % 4];
    let s = |u: f32, v: f32, d: f32| { let q = turn(u * k, v * k, a); cam.to_screen(x + q.0 + d, y + q.1 + d * 1.2) };
    let shape = |d: f32, body: Color, trim: Color| {
        let four = |p: [(f32, f32); 4], col: Color| quad(p.map(|q| s(q.0, q.1, d)), col);
        four([(18.0, 0.0), (10.0, -74.0), (-6.0, -74.0), (-12.0, 0.0)], body);
        four([(17.0, -48.0), (10.0, -74.0), (-6.0, -74.0), (-9.0, -48.0)], trim);
        if !broken {
            four([(18.0, 0.0), (10.0, 74.0), (-6.0, 74.0), (-12.0, 0.0)], body);
            four([(17.0, 48.0), (10.0, 74.0), (-6.0, 74.0), (-9.0, 48.0)], trim);
        } else {
            four([(18.0, 0.0), (15.0, 30.0), (-4.0, 38.0), (-12.0, 0.0)], body);
            four([(-14.0, 52.0), (-20.0, 88.0), (-34.0, 84.0), (-32.0, 50.0)], body);
        }
        four([(-44.0, 0.0), (-50.0, -26.0), (-60.0, -26.0), (-60.0, 0.0)], trim);
        four([(-44.0, 0.0), (-50.0, 26.0), (-60.0, 26.0), (-60.0, 0.0)], trim);
        four([(40.0, -7.5), (40.0, 7.5), (-58.0, 3.0), (-58.0, -3.0)], body);
        four([(40.0, -7.5), (52.0, -3.0), (52.0, 3.0), (40.0, 7.5)], trim);
        if twin {
            for v in [-26.0, 26.0] {
                if v < 0.0 || !broken {
                    four([(29.0, v - 5.0), (29.0, v + 5.0), (2.0, v + 4.0), (2.0, v - 4.0)], trim);
                }
            }
        }
    };
    let dark = Color::new(0.0, 0.0, 0.0, 0.16);
    if shadow {
        return shape(8.0, dark, dark);
    }
    shape(0.0, c(218, 218, 208), paint);
    let q = [(34.0, -5.0), (34.0, 5.0), (25.0, 6.0), (25.0, -6.0)].map(|p| s(p.0, p.1, 0.0));
    quad(q, c(62, 84, 96));
    if z > 0.1 {
        for (u, v) in if twin { vec![(31.0, -26.0), (31.0, if broken { -26.0 } else { 26.0 })] } else { vec![(53.0, 0.0)] } {
            let (p, q) = (s(u, v - 13.0, 0.0), s(u + 2.0, v + 13.0, 0.0));
            draw_line(p.x, p.y, q.x, q.y, (2.6 * k * z).max(0.8), c(66, 62, 58));
        }
    }
}

/// Everything under the animals.
pub fn draw_ground(world: &World, cam: &Cam) {
    let Some(nav) = &world.nav else { return };
    let r = &nav.ruins;
    let z = cam.zoom;
    for p in &r.piers {
        pier(p, cam);
    }
    let wide = |w: f32| (w * z).max(if w > 40.0 { 2.6 } else { 1.8 });
    // (runways and aprons go over any road that runs into them)
    for (edge, only_bridges, field) in [(true, false, false), (false, false, false), (true, false, true), (false, false, true), (true, true, false), (false, true, false)] {
        for road in r.roads.iter().filter(|q| q.bridge == only_bridges && (q.street && q.width > 80.0) == field) {
            let w = wide(road.width) + if edge { (7.0 * z).max(1.0) } else { 0.0 };
            let tarmac = road.street && road.width > 80.0;
            let col = match (road.bridge, edge) {
                (false, _) if tarmac => if edge { c(104, 106, 92) } else if road.width > 150.0 { c(158, 156, 146) } else { c(92, 94, 96) },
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
                if !road.bridge && !tarmac {
                    draw_circle(a.x, a.y, w * 0.5, col);
                    draw_circle(b.x, b.y, w * 0.5, col);
                }
            }
        }
    }
    airfield(r, cam);
    for p in &r.planes {
        plane(cam, p, true);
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
    for p in &r.piers {
        waterfront(p, r, cam);
    }
    let up = roofs(cam);
    for (i, b) in r.buildings.iter().enumerate().filter(|(_, b)| seen(cam, b.x, b.y, (b.w + b.h) * 0.6)) {
        for q in &b.rooms {
            // (the shadow falls the same way whichever way the building faces)
            let (dx, dy) = turn(10.0, 12.0, -b.angle);
            block(b, cam, q.x0 + dx, q.y0 + dy, q.x1 + dx, q.y1 + dy, Color::new(0.0, 0.0, 0.0, 0.16));
        }
        if !up {
            floors(nav, i, cam);
        }
    }
}

/// A rectangle in a pier's frame (y out to sea).
fn plank(p: &Pier, cam: &Cam, x0: f32, y0: f32, x1: f32, y1: f32, col: Color) {
    let q = |x: f32, y: f32| {
        let w = p.to_world(x, y);
        cam.to_screen(w.0, w.1)
    };
    quad([q(x0, y0), q(x1, y0), q(x1, y1), q(x0, y1)], col);
}

/// A boat seen from above, in a pier's frame: pointed at one end, `along` its heading from the pier's x axis.
fn boat(p: &Pier, cam: &Cam, x: f32, y: f32, along: f32, len: f32, beam: f32, cols: [Color; 3]) {
    let at = |u: f32, v: f32| {
        let (a, b) = turn(u, v, along);
        let w = p.to_world(x + a, y + b);
        cam.to_screen(w.0, w.1)
    };
    for (k, col) in [(1.0, cols[0]), (0.86, cols[1]), (0.62, cols[2])] {
        let (l, b) = (len * 0.5 * k, beam * 0.5 * k);
        let rim = [(-l, -b * 0.72), (l * 0.35, -b), (l * 0.78, -b * 0.55), (l, 0.0), (l * 0.78, b * 0.55), (l * 0.35, b), (-l, b * 0.72)];
        for i in 1..rim.len() - 1 {
            draw_triangle(at(rim[0].0, rim[0].1), at(rim[i].0, rim[i].1), at(rim[i + 1].0, rim[i + 1].1), col);
        }
    }
}

/// The boat that comes for the player, off the head of the pier: `off` is how far out it still is.
pub fn pickup_boat(p: &Pier, cam: &Cam, off: f32) {
    let (x, y) = ((p.x0 + p.x1) * 0.5 + off * 0.4, p.len + p.depth + 30.0 + off);
    let z = cam.zoom;
    if off > 1.0 {
        // (its wake)
        for k in 1..6 {
            let w = p.to_world(x + k as f32 * 24.0, y + k as f32 * 26.0);
            let s = cam.to_screen(w.0, w.1);
            draw_circle(s.x, s.y, (8.0 + k as f32 * 4.0) * z, Color::new(1.0, 1.0, 1.0, 0.16 - 0.025 * k as f32));
        }
    }
    boat(p, cam, x + 5.0, y + 7.0, std::f32::consts::PI, 128.0, 40.0, [Color::new(0.0, 0.05, 0.1, 0.25); 3]);
    boat(p, cam, x, y, std::f32::consts::PI, 128.0, 40.0, [c(38, 48, 58), c(150, 158, 160), c(104, 112, 116)]);
    plank(p, cam, x - 6.0, y - 11.0, x + 30.0, y + 11.0, c(58, 70, 82));
    plank(p, cam, x - 2.0, y - 8.0, x + 26.0, y + 8.0, c(214, 218, 212));
    plank(p, cam, x - 10.0, y - 9.0, x - 6.0, y + 9.0, c(90, 170, 190));
}

/// The deck, on its piles, with the sea showing through where planks have gone.
fn pier(p: &Pier, cam: &Cam) {
    let z = cam.zoom;
    let end = p.len + p.depth;
    let mid = p.to_world(0.0, end * 0.5);
    if !seen(cam, mid.0, mid.1, end) {
        return;
    }
    let h = p.w * 0.5;
    let mut rng = Rng::new((p.x as u64) * 977 + p.y as u64);
    let parts = [(-h, -8.0, h, p.len), (p.x0, p.len, p.x1, end)];
    let (sx, sy) = turn(16.0, 20.0, -p.angle);
    for q in parts {
        plank(p, cam, q.0 + sx, q.1 + sy, q.2 + sx, q.3 + sy, Color::new(0.0, 0.05, 0.1, 0.28));
    }
    // a trawler went down beside the trunk, and lies on the bottom
    let side = if p.x1 > -p.x0 { -1.0 } else { 1.0 };
    let wreck = |k: f32, a: f32| Color::new(0.10 * k, 0.20 * k, 0.24 * k, a);
    boat(p, cam, side * (h + 62.0), p.len * 0.62, 1.32 * side, 150.0, 46.0, [wreck(1.0, 0.45), wreck(1.5, 0.4), wreck(0.7, 0.45)]);
    if z > 0.12 {
        for q in parts {
            let mut y = q.1 + 20.0;
            while y < q.3 {
                for x in [q.0, q.2] {
                    let w = p.to_world(x, y);
                    let s = cam.to_screen(w.0, w.1);
                    draw_circle(s.x, s.y, 6.5 * z, c(66, 54, 42));
                }
                y += 48.0;
            }
        }
    }
    for q in parts {
        plank(p, cam, q.0, q.1, q.2, q.3, c(92, 76, 58));
        plank(p, cam, q.0 + 3.0, q.1, q.2 - 3.0, q.3 - 3.0, c(146, 124, 96));
    }
    if z < 0.2 {
        return;
    }
    // planks lie across the trunk, and along the head
    for (n, q) in parts.into_iter().enumerate() {
        let mut y = q.1;
        while y + 9.0 < q.3 - 3.0 {
            let shade = rng.range(0.86, 1.1);
            let col = Color::new(0.57 * shade, 0.49 * shade, 0.38 * shade, 1.0);
            plank(p, cam, q.0 + 3.0, y, q.2 - 3.0, y + 8.0, col);
            if rng.chance(0.2) && y > 20.0 {
                // a length of it rotted through (small enough to step over)
                let l = rng.range(8.0, 26.0);
                let x = rng.range(q.0 + 8.0, q.2 - 8.0 - l);
                plank(p, cam, x, y, x + l, y + 8.0, c(36, 72, 92));
            } else if rng.chance(0.16) {
                let l = rng.range(8.0, 20.0);
                let x = rng.range(q.0 + 8.0, q.2 - 8.0 - l);
                plank(p, cam, x, y, x + l, y + 8.0, Color::new(0.36, 0.44, 0.22, 0.5));
            }
            y += 9.0;
        }
        // what is left of the railings: along both sides of the trunk, and round the back of the head
        let post = c(206, 198, 182);
        if n == 0 {
            for x in [q.0 + 2.0, q.2 - 4.0] {
                let mut y = 14.0;
                while y < q.3 - 30.0 {
                    if rng.chance(0.72) {
                        plank(p, cam, x, y, x + 2.0, y + 30.0, post);
                    }
                    plank(p, cam, x - 1.5, y - 2.0, x + 3.5, y + 2.0, c(120, 106, 88));
                    y += 30.0;
                }
            }
        }
    }
    // bollards along the berth, and tyres hung over the edge for a boat to lie against
    let mut x = p.x0 + 24.0;
    while x < p.x1 - 12.0 {
        let w = p.to_world(x, end - 12.0);
        let s = cam.to_screen(w.0, w.1);
        draw_circle(s.x + 1.5 * z, s.y + 2.0 * z, 5.5 * z, Color::new(0.0, 0.0, 0.0, 0.3));
        draw_circle(s.x, s.y, 5.0 * z, c(60, 64, 68));
        draw_circle(s.x, s.y, 2.6 * z, c(118, 122, 124));
        let w = p.to_world(x + 24.0, end + 2.0);
        let s = cam.to_screen(w.0, w.1);
        draw_circle(s.x, s.y, 5.0 * z, c(34, 34, 36));
        draw_circle(s.x, s.y, 2.2 * z, c(58, 84, 98));
        x += 52.0;
    }
    // crates and a derrick on the wide arm of the head
    let (far, back) = (if side < 0.0 { p.x1 } else { p.x0 }, p.len);
    for _ in 0..5 {
        let k = rng.range(12.0, 18.0);
        let x = far + side * rng.range(26.0, 100.0);
        let y = back + rng.range(10.0, 30.0);
        plank(p, cam, x + 2.0, y + 3.0, x + k + 2.0, y + k + 3.0, Color::new(0.0, 0.0, 0.0, 0.25));
        plank(p, cam, x, y, x + k, y + k, c(156, 114, 68));
        plank(p, cam, x + 2.5, y + 2.5, x + k - 2.5, y + k - 2.5, c(128, 92, 56));
    }
    let foot = (far + side * 134.0, back + p.depth * 0.42);
    let tip = (foot.0 - side * 64.0, end + 16.0);
    let s = |q: (f32, f32)| { let w = p.to_world(q.0, q.1); cam.to_screen(w.0, w.1) };
    plank(p, cam, foot.0 - 12.0, foot.1 - 12.0, foot.0 + 12.0, foot.1 + 12.0, c(110, 112, 108));
    let (a, b) = (s(foot), s(tip));
    draw_line(a.x + 6.0 * z, a.y + 8.0 * z, b.x + 6.0 * z, b.y + 8.0 * z, 6.0 * z, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_line(a.x, a.y, b.x, b.y, 7.0 * z, c(150, 84, 44));
    draw_line(a.x, a.y, b.x, b.y, 2.6 * z, c(196, 128, 66));
    draw_circle(a.x, a.y, 7.0 * z, c(84, 60, 44));
}

/// Odds and ends along the harbour front: boats drawn up, pots, nets and cable drums.
fn waterfront(p: &Pier, r: &Ruins, cam: &Cam) {
    let z = cam.zoom;
    if z < 0.12 || !seen(cam, p.x, p.y, 900.0) {
        return;
    }
    let mut rng = Rng::new((p.x as u64) * 331 + p.y as u64 * 7);
    // (the last two points are the way onto the deck)
    for (i, q) in p.quay[..p.quay.len() - 2].iter().enumerate() {
        let (u, v) = turn(q.0 - p.x, q.1 - p.y, -p.angle);
        let what = rng.below(9);
        let (du, dv) = (rng.range(-8.0, 8.0), rng.range(26.0, 36.0));
        if u.abs() < p.w * 0.5 + 40.0 || i % 2 == 1 || !seen(cam, q.0, q.1, 80.0) || r.buildings.iter().any(|b| b.covers(q.0, q.1, 60.0) && b.kind == Kind::DryDock) {
            continue;
        }
        let (x, y) = (u + du, v + dv);
        match what {
            0 | 1 => boat(p, cam, x, y - 8.0, rng.range(-0.5, 0.5), 54.0, 20.0, [c(70, 60, 52), [c(64, 118, 134), c(168, 82, 60), c(206, 200, 184)][rng.below(3)], c(120, 98, 72)]),
            2 | 3 => {
                for k in 0..4 {
                    let (a, b) = (x + (k % 2) as f32 * 13.0, y - (k / 2) as f32 * 12.0);
                    plank(p, cam, a, b, a + 11.0, b + 9.0, c(96, 84, 62));
                    plank(p, cam, a + 2.0, b + 2.0, a + 9.0, b + 7.0, c(58, 54, 46));
                }
            }
            4 | 5 => {
                // a heap of net
                let w = p.to_world(x, y - 6.0);
                let s = cam.to_screen(w.0, w.1);
                for k in 0..5 {
                    draw_circle(s.x + rng.range(-9.0, 9.0) * z, s.y + rng.range(-6.0, 6.0) * z, (12.0 - k as f32 * 1.6) * z, Color::new(0.18 + 0.03 * k as f32, 0.38 + 0.03 * k as f32, 0.36, 0.75));
                }
            }
            6 => {
                let w = p.to_world(x, y - 4.0);
                let s = cam.to_screen(w.0, w.1);
                draw_circle(s.x, s.y, 12.0 * z, c(118, 90, 60));
                draw_circle(s.x, s.y, 9.0 * z, c(150, 118, 80));
                draw_circle(s.x, s.y, 3.0 * z, c(60, 50, 42));
            }
            _ => {}
        }
    }
}

fn floors(nav: &Nav, house: usize, cam: &Cam) {
    let b = &nav.ruins.buildings[house];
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
            Use::Hall if b.kind == Kind::FishMarket => {
                // rows of slabs
                let mut x = q.x0 + 22.0;
                while x < q.x1 - 50.0 {
                    for f in [0.16, 0.42] {
                        if rng.chance(0.75) {
                            thing(x, q.y0 + q.h() * f, 34.0, 13.0, c(188, 200, 202));
                        }
                    }
                    x += 54.0;
                }
            }
            Use::Hall if b.kind == Kind::BoatShed => {
                // rails down to the slip, and a boat left on them half built
                let m = (q.x0 + q.x1) * 0.5;
                for k in [-16.0, 16.0] {
                    block(b, cam, m + k - 2.0, q.y0 + 20.0, m + k + 2.0, q.y1, c(92, 74, 62));
                }
                let (l, w) = (q.h() * 0.26, 21.0);
                let y = q.y0 + q.h() * 0.38;
                for (k, col) in [(1.0, c(98, 72, 48)), (0.84, c(176, 138, 92)), (0.6, c(120, 90, 60))] {
                    block(b, cam, m - w * k, y - l * k, m + w * k, y + l * 0.45 * k, col);
                    let p = |x: f32, y: f32| { let w = b.to_world(x, y); cam.to_screen(w.0, w.1) };
                    draw_triangle(p(m - w * k, y + l * 0.45 * k), p(m + w * k, y + l * 0.45 * k), p(m, y + l * k), col);
                }
            }
            Use::Hall if b.kind == Kind::HarbourOffice => {
                thing(q.x0 + 16.0, q.y0 + 14.0, q.w() * 0.4, 9.0, c(110, 82, 54));
                thing(q.x1 - 40.0, q.y0 + 12.0, 24.0, 12.0, c(92, 98, 100));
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
    for &(x0, y0, x1, y1) in &nav.walls[house] {
        block(b, cam, x0 - t, y0 - t, x1 + t, y1 + t, c(64, 58, 54));
    }
    for &(x0, y0, x1, y1) in &nav.walls[house] {
        block(b, cam, x0 - t * 0.45, y0 - t * 0.45, x1 + t * 0.45, y1 + t * 0.45, c(196, 186, 170));
    }
    // windows: a pale strip of glass between dark jambs, some of it broken
    let mut rng = Rng::new((b.x as u64) * 53 + b.y as u64 + 11);
    for o in &nav.windows[house] {
        let (h, k) = (o.width * 0.5, t * 1.05);
        let at = |u: f32, v: f32| if o.vertical { (o.x + v, o.y + u) } else { (o.x + u, o.y + v) };
        let mut strip = |u0: f32, u1: f32, v: f32, col: Color| {
            let (p, q) = (at(u0, -v), at(u1, v));
            block(b, cam, p.0, p.1, q.0, q.1, col);
        };
        strip(-h - 1.5, h + 1.5, k, c(64, 58, 54));
        strip(-h, h, k * 0.62, c(126, 186, 206));
        if rng.chance(0.5) {
            let u = rng.range(-h, h * 0.3);
            strip(u, u + h * 0.7, k * 0.62, c(52, 70, 78));
        }
        strip(-0.8, 0.8, k * 0.62, c(64, 58, 54));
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

/// The portal, or only its arch and pillars, to go over what stands behind them: broken, or repaired and at work since `on` seconds.
pub fn portal(sp: &crate::sprites::Sprites, cam: &Cam, p: &Portal, arch: bool, on: Option<f32>, t: f32) {
    if !seen(cam, p.x, p.y, Portal::TALL * 1.2) {
        return;
    }
    // (it flickers into its new shape)
    let come = on.map_or(0.0, |s| (s / COMES).clamp(0.0, 1.0));
    let come = if come < 1.0 { (come + 0.25 * (t * 23.0).sin() * come * (1.0 - come) * 4.0).clamp(0.0, 1.0) } else { 1.0 };
    if come < 1.0 {
        let tex = &sp.portal;
        let src = Rect::new(if arch { tex.width() * 0.5 } else { 0.0 }, 0.0, tex.width() * 0.5, tex.height());
        let h = Portal::TALL * cam.zoom;
        let w = h * src.w / src.h;
        let s = cam.to_screen(p.x, p.y);
        draw_texture_ex(tex, s.x - w * 0.5, s.y - h * Portal::ABOVE, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), ..Default::default() });
    }
    if come > 0.0 {
        part_on(&sp.portal_on, cam, p, arch as usize, come);
        vortex(&sp.portal_on, cam, p, t, come);
    }
}

/// How long it takes to come to life, in seconds.
const COMES: f32 = 5.0;

/// How big a pixel of the repaired portal's picture is in the world (that of the broken one is 292 high), and where its top left corner is.
/// It stands 16 taller.
fn on_at(cam: &Cam, p: &Portal) -> (f32, Vec2) {
    let k = Portal::TALL / 292.0;
    (k * cam.zoom, cam.to_screen(p.x - 155.0 * k, p.y - Portal::TALL * Portal::ABOVE - 16.0 * k))
}

fn part_on(tex: &Texture2D, cam: &Cam, p: &Portal, part: usize, a: f32) {
    let (k, at) = on_at(cam, p);
    let (w, h) = (tex.width() / 3.0, tex.height());
    draw_texture_ex(tex, at.x, at.y, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(w, h) * k), source: Some(Rect::new(w * part as f32, 0.0, w, h)), ..Default::default() });
}

/// Its vortex turning: Jon's picture of it, turned within the edge of the arch (the further out, the slower), and a light that swells in the middle.
fn vortex(tex: &Texture2D, cam: &Cam, p: &Portal, t: f32, a: f32) {
    thread_local! {
        static RIM: Vec<f32> = include_str!("../assets/sprites/portal_rim.txt").split_whitespace().map(|v| v.parse().expect("the rim")).collect();
    }
    const RINGS: usize = 6;
    let (k, at) = on_at(cam, p);
    let (tw, th) = (tex.width(), tex.height());
    RIM.with(|rim| {
        let (mx, my, rim) = (rim[0], rim[1], &rim[2..]);
        let n = rim.len();
        let edge = |a: f32| {
            let f = (a / std::f32::consts::TAU).rem_euclid(1.0) * n as f32;
            let i = f as usize % n;
            rim[i] + (rim[(i + 1) % n] - rim[i]) * f.fract()
        };
        // two turns of it one over the other: each winds itself up and fades out before that shows, while the other comes in
        for half in 0..2 {
            let u = (t / WINDS + half as f32 * 0.5).fract();
            let much = if half == 0 { 1.0 } else { 1.0 - (2.0 * (t / WINDS).fract() - 1.0).abs() };
            // (the first is opaque, so it may only start anew while the second covers it)
            let much = if half == 1 { 1.0 - much } else { much };
            let mut vertices = Vec::with_capacity(n * (RINGS + 1));
            for i in 0..n {
                let to = i as f32 / n as f32 * std::f32::consts::TAU;
                for j in 0..=RINGS {
                    let f = j as f32 / RINGS as f32;
                    let from = to - t * TURNS - (u - 0.5) * WINDS * TURNS * 2.2 * (1.0 - f) * (1.0 - f);
                    let (r, q) = (edge(to) * f, edge(from) * f * 0.97);
                    let (ux, uy) = (mx + from.cos() * q, my + from.sin() * q);
                    let clear = if j == RINGS { 0.0 } else { 1.0 };
                    vertices.push(Vertex::new(at.x + (mx + to.cos() * r) * k, at.y + (my + to.sin() * r) * k, 0.0, ux / tw, uy / th, Color::new(1.0, 1.0, 1.0, a * much * clear)));
                }
            }
            let mut indices: Vec<u16> = Vec::with_capacity(n * RINGS * 6);
            for i in 0..n {
                for j in 0..RINGS {
                    let (v, w) = ((i * (RINGS + 1) + j) as u16, ((i + 1) % n * (RINGS + 1) + j) as u16);
                    indices.extend([v, v + 1, w, w, v + 1, w + 1]);
                }
            }
            draw_mesh(&Mesh { vertices, indices, texture: Some(tex.clone()) });
        }
        // the middle glows
        let beat = 0.72 + 0.28 * (t * 2.1).sin();
        let c = at + vec2(mx, my) * k;
        const SHELLS: usize = 8;
        let size = 66.0 * k * (0.8 + 0.2 * beat);
        let mut vertices = Vec::with_capacity(32 * (SHELLS + 1));
        let mut indices: Vec<u16> = Vec::with_capacity(32 * SHELLS * 6);
        for i in 0..32usize {
            let to = i as f32 / 32.0 * std::f32::consts::TAU;
            for j in 0..=SHELLS {
                let f = j as f32 / SHELLS as f32;
                let heat = (1.0 - f) * (1.0 - f);
                vertices.push(Vertex::new(c.x + to.cos() * size * f, c.y + to.sin() * size * f, 0.0, 0.0, 0.0, Color::new(0.45 + 0.55 * heat, 1.0, 0.90 + 0.10 * heat, 0.95 * heat * beat * a)));
                if j < SHELLS {
                    let (v, w) = ((i * (SHELLS + 1) + j) as u16, ((i + 1) % 32 * (SHELLS + 1) + j) as u16);
                    indices.extend([v, v + 1, w, w, v + 1, w + 1]);
                }
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    });
}

/// A turn of the vortex, in radians a second; and how long one winding of it lasts.
const TURNS: f32 = 0.7;
const WINDS: f32 = 4.0;

/// The light of the portal at work, over the dark: `much` is how strongly it is laid on.
pub fn portal_light(sp: &crate::sprites::Sprites, cam: &Cam, p: &Portal, on: f32, t: f32, much: f32) {
    if !seen(cam, p.x, p.y, Portal::TALL * 3.0) {
        return;
    }
    let much = much * (on / COMES).clamp(0.0, 1.0);
    let beat = 0.85 + 0.15 * (t * 2.1).sin();
    let c = cam.to_screen(p.x, p.y - 20.0);
    for i in 0..16 {
        let f = 1.0 - i as f32 / 16.0;
        draw_ellipse(c.x, c.y, 170.0 * f * cam.zoom, 130.0 * f * cam.zoom, 0.0, Color::new(0.25, 0.95, 0.88, 0.016 * much * beat));
    }
    part_on(&sp.portal_on, cam, p, 2, much * beat);
    vortex(&sp.portal_on, cam, p, t, much);
}

/// Roofs go over the animals, and so do the wings of the aeroplanes.
pub fn draw_roofs(world: &World, cam: &Cam) {
    let Some(r) = world.nav.as_ref().map(|n| &n.ruins) else { return };
    for p in &r.planes {
        plane(cam, p, false);
    }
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
            Kind::Warehouse | Kind::Factory | Kind::DryDock | Kind::FishMarket => c(128, 142, 150),
            Kind::HarbourOffice => c(186, 190, 182),
            Kind::BoatShed | Kind::NetStore => c(94, 112, 116),
            Kind::Terminal => c(222, 220, 208),
            Kind::Hangar => [c(104, 136, 142), c(150, 158, 152)][(b.x as usize) % 2],
            Kind::ControlTower => c(228, 226, 216),
        };
        // the airport's houses are prefabs under painted tin, not tiles
        let col = if b.kind == Kind::House && at_airport(r, b.x, b.y) { [c(112, 160, 158), c(206, 202, 186), c(148, 170, 186), c(214, 178, 104)][(b.x as usize) % 4] } else { col };
        let dark = Color::new(col.r * 0.72, col.g * 0.72, col.b * 0.72, 1.0);
        for q in &b.rooms {
            block(b, cam, q.x0 - 7.0, q.y0 - 7.0, q.x1 + 7.0, q.y1 + 7.0, dark);
        }
        for q in &b.rooms {
            block(b, cam, q.x0 - 3.0, q.y0 - 3.0, q.x1 + 3.0, q.y1 + 3.0, col);
        }
        let (hw, hh) = (b.w * 0.5, b.h * 0.5);
        match b.kind {
            Kind::Hangar => {
                // ribs over a rounded roof
                block(b, cam, -hw, -hh, -hw * 0.55, hh, Color::new(0.0, 0.0, 0.0, 0.16));
                block(b, cam, -hw * 0.2, -hh, hw * 0.2, hh, Color::new(1.0, 1.0, 1.0, 0.16));
                for i in 1..6 {
                    let v = -hh + b.h * i as f32 / 6.0;
                    block(b, cam, -hw, v - 2.0, hw, v + 2.0, Color::new(0.0, 0.0, 0.0, 0.22));
                }
            }
            Kind::Terminal => {
                block(b, cam, -hw, hh - 16.0, hw, hh + 3.0, c(86, 150, 170));
                block(b, cam, -hw * 0.3, -hh * 0.35, hw * 0.3, hh * 0.35, c(196, 92, 66));
            }
            Kind::ControlTower => {
                let p = cam.to_screen(b.x, b.y);
                draw_circle(p.x + 16.0 * cam.zoom, p.y + 20.0 * cam.zoom, 40.0 * cam.zoom, Color::new(0.0, 0.0, 0.0, 0.25));
                draw_circle(p.x, p.y, 40.0 * cam.zoom, c(52, 92, 112));
                draw_circle(p.x, p.y, 30.0 * cam.zoom, c(206, 84, 62));
            }
            _ => {}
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
pub fn draw_labels(world: &World, cam: &Cam) {
    let Some(r) = world.nav.as_ref().map(|n| &n.ruins) else { return };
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
                Site::Airport => ("AIRPORT TOWN", 30.0),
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

/// ISLA_RUINS=<view>: points the camera of a screenshot at a settlement. Views: island, portal, portal:1, harbour, pier, port, town, village:<n>,
/// outpost:<n>, or a kind of building, such as factory:<n>, with a few animals set down inside it.
pub fn stage(world: &mut World, cam: &mut Cam, view: &str) {
    let Some(nav) = world.nav.clone() else { return };
    let ruins = &nav.ruins;
    let (what, nth) = view.split_once(':').map_or((view, 0), |(a, b)| (a, b.parse().unwrap_or(0)));
    world.names.clear();
    world.bookmarks.clear();
    let mut rng = Rng::new(world.terrain.seed as u64 + 77);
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
        "airport" => site(Site::Airport),
        "village" => site(Site::Village),
        "outpost" => site(Site::Outpost),
        _ => None,
    };
    let pier = ruins.piers.first();
    if what == "harbour" || what == "pier" {
        let Some(p) = pier else { return println!("no pier on this island") };
        let (w, m) = if what == "pier" { (p.len + 420.0, p.to_world(0.0, p.len * 0.5)) } else { (1500.0, p.to_world(0.0, 60.0)) };
        fit(m.0, m.1, w * 1.3, w);
        // a few animals out for a walk on it
        for (k, sp) in [TREX, PARA, DRYO, DRYO, VELO].into_iter().enumerate() {
            let at = [(0.0, 150.0), ((p.x0 + p.x1) * 0.5, p.len + p.depth * 0.5), (18.0, 60.0), (-14.0, 84.0), (10.0, p.len - 40.0)][k];
            let at = p.to_world(at.0, at.1);
            let Some(q) = world.creatures.iter_mut().filter(|q| q.sp == sp && q.is_adult() && !ruins.piers[0].decks().iter().any(|d| d.holds(q.x, q.y))).next() else { continue };
            (q.x, q.y) = at;
            q.heading = p.angle + std::f32::consts::FRAC_PI_2 * if k % 2 == 0 { 1.0 } else { -1.0 };
        }
    } else if what == "portal" {
        let Some(p) = ruins.portal else { return println!("no portal on this island") };
        // (portal:1 from further off)
        let w = if nth == 0 { 420.0 } else { 1800.0 };
        fit(p.x, p.y - 20.0, w, w * 0.6);
        // animals behind it, before it and in the archway
        for (sp, x, y) in [(TREX, 80.0, 62.0), (PARA, -28.0, -30.0), (VELO, 3.0, -4.0), (DRYO, -60.0, 45.0)] {
            if let Some(q) = world.creatures.iter_mut().find(|q| q.sp == sp && q.is_adult()) {
                (q.x, q.y, q.heading) = (p.x + x, p.y + y, 0.3);
            }
        }
    } else if what == "island" {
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
}
