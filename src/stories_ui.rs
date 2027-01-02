// The storyteller's side of the interface (Jon, 24 Dec 2026): the quiet notices, an animal's life story, and the
// stories told at dawn. The same pages serve the full view and the phone view: they fit themselves to the
// screen, scroll with a finger, a drag or the wheel, and their buttons are finger-sized on a phone.

use super::*;
use crate::sim::stories::{when, NOBODY};

const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const CREAM: Color = Color::new(0.95, 0.91, 0.80, 1.0);
const DIM: Color = Color::new(0.72, 0.72, 0.66, 1.0);

/// The font is fixed-width, so text is wrapped by counting letters (see the event log in `draw_hud_panels`).
fn letters(w: f32, size: u16) -> usize {
    (w / measure_text("M", None, size, 1.0).width.max(1.0)).max(12.0) as usize
}

fn text_w(s: &str, size: u16) -> f32 {
    s.chars().count() as f32 * measure_text("M", None, size, 1.0).width
}

// ---------------------------------------------------------------- the notice

struct Slip {
    r: Rect,
    lines: Vec<String>,
    close: Rect,
    hush: Option<Rect>,
}

fn slip(view: &View) -> Option<Slip> {
    let n = view.notice.as_ref()?;
    if view.window != Window::None || view.ui_all_hidden || view.confirm_new || view.renaming.is_some() {
        return None;
    }
    let (sw, sh) = (screen_width(), screen_height());
    let w = if view.phone { (sw - 16.0).min(420.0) } else { (sw - PANEL_W - 300.0).clamp(300.0, 520.0) };
    let btn = if view.phone { 34.0 } else { 24.0 };
    let mut lines = wrap(&n.text, letters(w - 24.0 - if view.phone { btn } else { 0.0 }, 16));
    lines.truncate(5);
    // (nudges can be turned off right here; the dawn notice stays, and word of a fire)
    let quiet = !matches!(n.go, Go::Stories | Go::Fire);
    let h = 32.0 + lines.len() as f32 * 18.0 + if quiet { btn + 10.0 } else { 26.0 };
    let (x, y) = if view.phone {
        // under the buttons at the top right
        ((sw - w) * 0.5, 180.0)
    } else {
        // low in the middle, between the minimap and the panels on the right
        (((sw - PANEL_W - 10.0 + 270.0 - w) * 0.5).max(10.0), sh - h - if view.night_panel { 200.0 } else { 44.0 })
    };
    let r = Rect::new(x, y, w, h);
    Some(Slip { r, lines, close: Rect::new(x + w - btn - 6.0, y + 5.0, btn, btn), hush: quiet.then(|| Rect::new(x + w - 136.0, y + h - btn - 6.0, 130.0, btn)) })
}

/// Takes a click on the notice (it lies on top of everything else); returns whether there was one.
pub fn notice_click(view: &mut View, click: Option<Vec2>, out: &mut HudOut) -> bool {
    let (Some(p), Some(s)) = (click, slip(view)) else { return false };
    if !s.r.contains(p) {
        return false;
    }
    if s.hush.map_or(false, |b| b.contains(p)) {
        out.hush = Some(true);
    } else if !s.close.contains(p) {
        out.go = view.notice.as_ref().map(|n| n.go);
    }
    view.notice = None;
    out.consumed = true;
    true
}

pub fn draw_notice(view: &View) {
    let (Some(s), Some(n)) = (slip(view), view.notice.as_ref()) else { return };
    let r = s.r;
    panel(r.x, r.y, r.w, r.h);
    draw_rectangle(r.x, r.y, 3.0, r.h, GOLD);
    text(&n.head, r.x + 14.0, r.y + 21.0, 16.0, GOLD);
    for (k, l) in s.lines.iter().enumerate() {
        text(l, r.x + 14.0, r.y + 42.0 + k as f32 * 18.0, 16.0, CREAM);
    }
    let hint = match n.go {
        Go::Animal(..) | Go::Fire => "Tap to go there",
        Go::Life(_) => "Tap for its story",
        Go::Stories => "Tap to read them",
    };
    text(hint, r.x + 14.0, r.y + r.h - 12.0, 14.0, DIM);
    let mut none = HudOut::default();
    button(s.close, "x", None, &mut none);
    if let Some(b) = s.hush {
        button(b, "No more nudges", None, &mut none);
    }
}

// ---------------------------------------------------------------- the pages

enum Row {
    Line(String, u16, Color),
    /// The day and time, then what happened.
    Entry(String, String),
    Buttons(Vec<(String, Press)>),
    Rule,
    Gap(f32),
}

#[derive(Clone, Copy)]
enum Press {
    Go(Go),
    Hush(bool),
}

/// A page of rows in a frame, scrolled by `view.page`.
fn page(title: &str, dot: Option<Color>, rows: Vec<Row>, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let (sw, sh) = (screen_width(), screen_height());
    let ph = view.phone;
    let (x, y, w, h) = if ph {
        (6.0, 6.0, sw - 12.0, sh - 12.0)
    } else {
        let w = (sw - 40.0).min(700.0);
        let h = (sh - 90.0).min(780.0);
        ((sw - w) * 0.5, ((sh - h) * 0.5).max(40.0), w, h)
    };
    let head = if ph { 46.0 } else { 32.0 };
    draw_rectangle(x, y, w, h, Color::new(0.05, 0.07, 0.06, 0.6));
    panel(x, y, w, h);
    draw_rectangle(x, y, w, head, Color::new(0.25, 0.20, 0.12, 0.95));
    let tx = if let Some(c) = dot {
        draw_circle(x + 18.0, y + head * 0.5, 7.0, c);
        x + 34.0
    } else {
        x + 14.0
    };
    text(title, tx, y + head * 0.5 + 7.0, 22.0, GOLD);
    let b = head - 8.0;
    if button(Rect::new(x + w - b - 6.0, y + 4.0, b, b), "X", click, out) {
        out.close = true;
    }
    let (left, wide) = (x + 14.0, w - 30.0);
    let (top, bottom) = (y + head + 6.0, y + h - 8.0);
    let bh = if ph { 36.0 } else { 24.0 };
    let mut yy = top - view.page;
    let shown = |y0: f32, y1: f32| y0 >= top - 1.0 && y1 <= bottom + 1.0;
    for r in rows {
        match r {
            Row::Gap(g) => yy += g,
            Row::Rule => {
                if shown(yy, yy + 10.0) {
                    draw_line(left, yy + 5.0, left + wide, yy + 5.0, 1.0, Color::new(0.85, 0.75, 0.5, 0.3));
                }
                yy += 10.0;
            }
            Row::Line(s, size, col) => {
                let step = size as f32 + 4.0;
                for l in wrap(&s, letters(wide, size)) {
                    if shown(yy, yy + step) {
                        text(&l, left, yy + size as f32, size as f32, col);
                    }
                    yy += step;
                }
            }
            Row::Entry(t, s) => {
                // (on a phone the time goes above, to leave the words the whole width)
                let ind = if ph { 0.0 } else { 126.0 };
                if shown(yy, yy + 20.0) {
                    text(&t, left, yy + 15.0, if ph { 14.0 } else { 15.0 }, DIM);
                }
                if ph {
                    yy += 17.0;
                }
                for l in wrap(&s, letters(wide - ind, 16)) {
                    if shown(yy, yy + 20.0) {
                        text(&l, left + ind, yy + 15.0, 16.0, CREAM);
                    }
                    yy += 19.0;
                }
                yy += if ph { 7.0 } else { 3.0 };
            }
            Row::Buttons(list) => {
                let mut bx = left;
                for (label, press) in list {
                    let bw = (text_w(&label, 16) + 18.0).min(wide);
                    if bx > left && bx + bw > left + wide {
                        bx = left;
                        yy += bh + 6.0;
                    }
                    if shown(yy, yy + bh) && button(Rect::new(bx, yy, bw, bh), &label, click, out) {
                        match press {
                            Press::Go(g) => out.go = Some(g),
                            Press::Hush(on) => out.hush = Some(on),
                        }
                    }
                    bx += bw + 6.0;
                }
                yy += bh + 8.0;
            }
        }
    }
    let long = yy + view.page - top;
    view.page_max = (long - (bottom - top)).max(0.0);
    view.page = view.page.min(view.page_max);
    if view.page_max > 0.0 {
        // how far down the page it is
        let track = bottom - top;
        let k = (track / long).clamp(0.08, 1.0) * track;
        draw_rectangle(x + w - 7.0, top + (track - k) * view.page / view.page_max, 3.0, k, Color::new(0.85, 0.75, 0.5, 0.6));
    }
    if click.is_some() {
        // (a tap beside the page doesn't reach the island)
        out.consumed = true;
    }
}

pub fn draw_life(world: &World, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let s = &world.stories;
    let Some(l) = view.life.and_then(|id| s.lives.get(&id)) else {
        page("Life story", None, vec![Row::Line("Its story has been forgotten: only the most remarkable of those long dead are remembered.".into(), 16, CREAM)], view, click, out);
        return;
    };
    let def = &SPECIES[l.sp as usize];
    let now = world.get(l.id);
    let name = |id: u32| s.lives.get(&id).map(|o| world.name_of(id, o.sp as usize));
    let mut rows = Vec::new();
    let sex = if l.male { "Male" } else { "Female" };
    let gen = if l.generation > 0 { format!(", generation {}", l.generation) } else { String::new() };
    match now {
        Some(c) => {
            let stage = if c.growth() < 1.0 { "juvenile" } else if c.is_elder() { "elder" } else { "adult" };
            rows.push(Row::Line(format!("{} {}, {}{}, {:.1} days old", sex, def.name, stage, gen, days(c.age)), 16, DIM));
            rows.push(Row::Gap(4.0));
            rows.push(Row::Buttons(vec![(format!("{} {}", if view.selected == Some(l.id) { "Back to" } else { "Follow" }, if l.male { "him" } else { "her" }), Press::Go(Go::Animal(l.id, c.x, c.y)))]));
        }
        None => {
            rows.push(Row::Line(format!("{} {}{}, no longer living", sex, def.name, gen), 16, DIM));
            rows.push(Row::Gap(4.0));
        }
    }
    rows.push(Row::Line(world.life_summary(l), 17, CREAM));
    rows.push(Row::Gap(8.0));
    if now.is_none() {
        // the story goes on with those it leaves
        let heirs = world.heirs(l.id);
        if heirs.is_empty() {
            rows.push(Row::Line(format!("{} leaves no family or companions living.", if l.male { "He" } else { "She" }), 16, DIM));
        } else {
            rows.push(Row::Line("Carry on with".into(), 18, GOLD));
            rows.push(Row::Buttons(
                heirs
                    .iter()
                    .take(6)
                    .filter_map(|&(id, what)| world.get(id).map(|c| (format!("{} {}, {}", if l.male { "his" } else { "her" }, what, world.name_of(id, c.sp)), Press::Go(Go::Animal(id, c.x, c.y)))))
                    .collect(),
            ));
        }
        rows.push(Row::Gap(4.0));
    }
    // its family, each a tap away
    let mut kin: Vec<(String, Press)> = Vec::new();
    let mut add = |what: &str, id: u32| {
        if let Some(n) = (id != NOBODY).then(|| name(id)).flatten() {
            if !kin.iter().any(|k| k.0.contains(&n)) {
                let gone = if world.get(id).is_none() { " (dead)" } else { "" };
                kin.push((format!("{}: {}{}", what, n, gone), Press::Go(Go::Life(id))));
            }
        }
    };
    add("Mother", l.mother);
    add("Father", l.father);
    for m in l.mates().into_iter().take(3) {
        add("Mate", m);
    }
    if let Some(id) = now.and_then(|c| c.companion()) {
        add("Companion", id);
    }
    // (the living first)
    let mut young = l.young.clone();
    young.sort_by_key(|&y| world.get(y).is_none());
    for y in young.iter().take(8) {
        add(if s.lives.get(y).map_or(false, |o| o.male) { "Son" } else { "Daughter" }, *y);
    }
    if !kin.is_empty() {
        rows.push(Row::Line("Family and companions".into(), 18, GOLD));
        rows.push(Row::Buttons(kin));
        rows.push(Row::Gap(4.0));
    }
    rows.push(Row::Line(format!("{} life{}", if l.male { "His" } else { "Her" }, if now.is_some() { " so far" } else { "" }), 18, GOLD));
    rows.push(Row::Gap(2.0));
    for m in &l.moments {
        rows.push(Row::Entry(when(m.t), world.moment_line(l, m)));
    }
    let title = world.name_of(l.id, l.sp as usize);
    page(&title, Some(rgb(def.color)), rows, view, click, out);
}

pub fn draw_stories(world: &World, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let s = &world.stories;
    let short = |id: u32, sp: u8| world.name_of(id, sp as usize);
    let mut rows = Vec::new();
    let hush = s.hush;
    rows.push(Row::Buttons(vec![(if hush { "Nudges are off: turn them on".into() } else { "Nudges are on: turn them off".into() }, Press::Hush(!hush))]));
    rows.push(Row::Line(if hush { "Everything waits for dawn." } else { "A quiet note comes up when something that matters happens elsewhere, or when the animal you follow meets one with a past." }.into(), 14, DIM));
    rows.push(Row::Gap(6.0));
    for d in &s.dawns {
        rows.push(Row::Rule);
        rows.push(Row::Line(format!("While you were watching: dawn of day {}", d.day), 18, GOLD));
        rows.push(Row::Gap(4.0));
        for t in &d.told {
            rows.push(Row::Line(t.title.clone(), 17, Color::new(0.98, 0.85, 0.55, 1.0)));
            rows.push(Row::Line(t.text.clone(), 16, CREAM));
            let mut b = Vec::new();
            for (id, sp) in std::iter::once((t.id, t.sp)).chain(t.others.iter().copied()) {
                match world.get(id) {
                    Some(c) => b.push((format!("Go to {}", short(id, sp)), Press::Go(Go::Animal(id, c.x, c.y)))),
                    None if s.lives.contains_key(&id) => b.push((format!("Life of {}", short(id, sp)), Press::Go(Go::Life(id)))),
                    None => {}
                }
            }
            rows.push(Row::Gap(3.0));
            rows.push(Row::Buttons(b));
            rows.push(Row::Gap(6.0));
        }
    }
    if s.dawns.is_empty() {
        rows.push(Row::Line("The first stories are told at the dawn of day 2 (06:00 by the island's clock).".into(), 17, CREAM));
    }
    page("Stories of the island", None, rows, view, click, out);
}
