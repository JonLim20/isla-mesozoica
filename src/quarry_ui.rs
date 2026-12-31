// The Poacher's quarry on the screen: its tracks, the mark over it while he sees it, and the words by the toolbar. Only draws. (quarry.rs)

use super::*;
use crate::sim::spy::quarry::{Quarry, LASTS};
use crate::species::{ANKY, BRACH, DSUC, PROTO, STEG, TRIC};

const MARK: Color = Color { r: 1.0, g: 0.80, b: 0.36, a: 1.0 };

fn quarry(s: &Spy) -> Option<&Quarry> {
    s.bag()?.quarry.as_ref()
}

/// One footprint, `r` long from the middle, going along `a`: three toes, or a round foot with its nails.
fn foot(c: Vec2, r: f32, a: f32, round: bool, wide: f32, col: Color) {
    let to = |along: f32, side: f32| vec2(c.x + (a.cos() * along - a.sin() * side) * r, c.y + (a.sin() * along + a.cos() * side) * r);
    if round {
        draw_circle(c.x, c.y, r * 0.62 + wide, col);
        for side in [-0.5f32, 0.0, 0.5] {
            let p = to(0.85 - side.abs() * 0.4, side);
            draw_circle(p.x, p.y, r * 0.20 + wide, col);
        }
        return;
    }
    let heel = to(-0.55, 0.0);
    for (along, side) in [(1.0, 0.0), (0.55, 0.62), (0.55, -0.62)] {
        let p = to(along, side);
        draw_line(heel.x, heel.y, p.x, p.y, r * 0.30 + wide * 2.0, col);
    }
}

/// Its tracks where he can see the ground, over the dark so that they can be read by night, and the mark over it.
pub(super) fn draw_quarry(world: &World, cam: &Cam, s: &Spy, t: f32) {
    let Some(q) = quarry(s) else { return };
    let z = cam.zoom;
    let seen = world.get(q.id).filter(|c| !world.lies_hidden(c) && world.spy_sees(c.x, c.y, c.radius() * c.draw_scale()));
    let round = matches!(q.sp, BRACH | STEG | TRIC | ANKY | PROTO | DSUC);
    let r = (q.r * 0.30).clamp(3.2, 11.0);
    let (sw, sh) = (screen_width(), screen_height());
    for p in &q.tracks {
        let c = cam.to_screen(p.x, p.y);
        if c.x < -40.0 || c.y < -40.0 || c.x > sw + 40.0 || c.y > sh + 40.0 {
            continue;
        }
        // (not over the animal, nor over him)
        if seen.map_or(false, |b| dist(b.x, b.y, p.x, p.y) < b.radius() * 1.6) || dist(p.x, p.y, s.x, s.y) < 16.0 || !world.spy_sees(p.x, p.y, 6.0) {
            continue;
        }
        let a = 0.30 + 0.60 * (1.0 - p.age / LASTS).clamp(0.0, 1.0);
        let col = if p.blood { Color::new(0.92, 0.22, 0.16, a) } else { Color::new(MARK.r, MARK.g, MARK.b, a) };
        let (ux, uy) = (p.a.cos(), p.a.sin());
        for (along, side) in [(-0.9, 0.8), (0.9, -0.8)] {
            let f = vec2(c.x + (ux * along - uy * side) * r * z, c.y + (uy * along + ux * side) * r * z);
            foot(f, r * z, p.a, round, 1.2, Color::new(0.05, 0.04, 0.02, a * 0.55));
            foot(f, r * z, p.a, round, 0.0, col);
        }
    }
    if let Some(b) = seen {
        let c = cam.to_screen(b.x, b.y - b.radius() * 1.5);
        let y = c.y - 16.0 - 3.0 * (t * 3.0).sin();
        for (k, col) in [(3.0, Color::new(0.0, 0.0, 0.0, 0.6)), (0.0, MARK)] {
            draw_triangle(vec2(c.x - 9.0 - k, y - 6.0 - k * 0.6), vec2(c.x + 9.0 + k, y - 6.0 - k * 0.6), vec2(c.x, y + 8.0 + k), col);
        }
    }
}

/// What E would do for the hunt, when there is nothing at hand for it: gold when it would mark something, dim while he only follows.
pub(super) fn words(w: &World, s: &Spy, pointed: Option<u32>) -> Option<(String, bool)> {
    let after = quarry(s);
    let new = pointed.filter(|&id| after.map_or(true, |q| q.id != id)).and_then(|id| w.get(id));
    match (new, after) {
        (Some(c), _) => Some((format!("[E] Mark the {}", c.def().name), true)),
        (None, Some(q)) => Some((format!("Tracking the {}    Hold [E] to stop", SPECIES[q.sp].name), false)),
        _ => None,
    }
}
