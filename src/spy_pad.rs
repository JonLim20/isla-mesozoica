// Dr Yang's info pad: how to stay alive, to be read before the spy lands and again whenever he likes with [H], the game standing
// still (Jon, 2 Jan 2027). It changes nothing on the island.
//
// What it says is in assets/spy_pad.json. What Dr Yang says ("say") and the questions ("ask", which fold out) are Jon's words and not to be
// reworded; the cards about the controls are ours. In a card, words in [square brackets] are drawn as keys, {rifle} and the like stand for the
// place that tool has on his toolbar at the time, and \n starts a new paragraph. The pictures, assets/pad/<pic>.jpg, are of the game itself:
// tools/pad_shots.py takes them again when it has changed.
//
// A second entry, assets/spy_pad_hunters.json, is Dr Yang's message about the hunter killers, all of it Jon's words. It comes with his first shard,
// as they do; a card says so in a quiet moment, and it stays on the pad for the rest of the run. Whether he has it follows from his run, so nothing
// more is saved.

use super::*;
use std::cell::OnceCell;

const SIZE: f32 = 21.0;
const ROW: f32 = 28.0;
const SMALL: f32 = 18.0;
const SMALL_ROW: f32 = 24.0;
/// Between paragraphs of a card, and between one thing on the page and the next.
const PARAGRAPH: f32 = 9.0;
const APART: f32 = 18.0;
/// The pad's rim, and the strips at its top and its foot.
const RIM: f32 = 14.0;
const HEAD: f32 = 44.0;
const FOOT: f32 = 62.0;
/// How far a turn of the wheel goes, and an arrow key held for a second.
const TURN: f32 = 110.0;
const SCROLLS: f32 = 900.0;

const GLASS: Color = Color::new(0.030, 0.062, 0.075, 1.0);
/// Seconds the card about a message stays up.
const CARD: f32 = 25.0;

const DARK: Color = Color::new(0.010, 0.018, 0.024, 1.0);

fn cyan(a: f32) -> Color {
    Color { a, ..CYAN }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Part {
    Say { say: String },
    Card { pic: String, title: String, text: String },
    Ask { ask: String, inside: Vec<Part> },
    /// Jon's painting of a hunter killer.
    Photo {
        #[allow(dead_code)]
        photo: String,
    },
}

/// The guide and the message, with what their tabs say.
const GUIDE: usize = 0;
const MESSAGE: usize = 1;
const ENTRIES: [(&str, &str); 2] = [("Field guide", include_str!("../assets/spy_pad.json")), ("Hunter-killers", include_str!("../assets/spy_pad_hunters.json"))];

fn parts(entry: usize) -> Vec<Part> {
    serde_json::from_str(ENTRIES[entry].1).expect("Dr Yang's info pad")
}

macro_rules! pictures {
    ($($name:literal),* $(,)?) => {
        const PICTURES: &[(&str, &[u8])] = &[$(($name, include_bytes!(concat!("../assets/pad/", $name, ".jpg")))),*];
    };
}
pictures!("run", "smoke", "low", "warn", "hunted", "tree", "glass", "map", "rifle", "rifle-aim", "revolver", "fan", "find", "bow", "cut", "cook", "window", "signal", "shard");

/// A picture, read when it first comes into view.
fn shot(name: &str) -> Option<Texture2D> {
    thread_local!(static SHOTS: [OnceCell<Texture2D>; PICTURES.len()] = const { [const { OnceCell::new() }; PICTURES.len()] });
    let k = PICTURES.iter().position(|p| p.0 == name)?;
    Some(SHOTS.with(|s| {
        s[k].get_or_init(|| {
            let t = Texture2D::from_file_with_format(PICTURES[k].1, Some(ImageFormat::Jpeg));
            t.set_filter(FilterMode::Linear);
            t
        })
        .weak_clone()
    }))
}

/// The tools named in the cards, and where they are on his toolbar.
const NAMED: [(&str, Slot); 8] = [
    ("{revolver}", Slot::Hold(Tool::Revolver)),
    ("{bow}", Slot::Hold(Tool::Bow)),
    ("{rifle}", Slot::Hold(Tool::Rifle)),
    ("{scanner}", Slot::Hold(Tool::Scanner)),
    ("{glasses}", Slot::Hold(Tool::Binoculars)),
    ("{bandage}", Slot::Bandage),
    ("{food}", Slot::Food),
    ("{water}", Slot::Water),
];

fn with_keys(words: &str, bar: &[Slot; 8]) -> String {
    NAMED.iter().filter(|n| words.contains(n.0)).fold(words.to_string(), |s, (name, slot)| {
        let k = bar.iter().position(|b| b == slot).map_or("?".into(), |k| (k + 1).to_string());
        s.replace(name, &k)
    })
}

/// What lies where on the page, from its top.
enum Put<'a> {
    Words(Vec<String>),
    Card { pic: &'a str, title: Vec<String>, words: Vec<Vec<Vec<Run>>>, pw: f32, beside: bool },
    /// (which question, from 0)
    Fold(usize, Vec<String>),
    Photo(f32),
}

/// One of the pad's entries, as he left it.
struct Entry {
    parts: Vec<Part>,
    unfolded: Vec<bool>,
    /// How far down the page he is, and where he is going.
    top: f32,
    to: f32,
}

pub struct Pad {
    entries: [Entry; 2],
    /// The one on the screen.
    at: usize,
    /// The pad is open over the game, which stands still.
    pub open: bool,
    /// The message has come; he hasn't opened it yet; and how long the card about it has been up.
    has: bool,
    unread: bool,
    card: Option<f32>,
    /// He has hold of the scroll bar, so far from its top.
    held: Option<f32>,
    t: f32,
}

impl Pad {
    pub fn new() -> Pad {
        let entries = std::array::from_fn(|k| {
            let parts = parts(k);
            let asks = parts.iter().filter(|p| matches!(p, Part::Ask { .. })).count();
            Entry { parts, unfolded: vec![false; asks], top: 0.0, to: 0.0 }
        });
        Pad { entries, at: GUIDE, open: false, has: false, unread: false, card: None, held: None, t: 0.0 }
    }

    /// From the beginning, all folded in, for a new agent.
    pub fn afresh(&mut self) {
        for e in &mut self.entries {
            e.unfolded.fill(false);
            (e.top, e.to) = (0.0, 0.0);
        }
        (self.at, self.open, self.held, self.t) = (GUIDE, false, None, 0.0);
        self.begin(false);
    }

    /// As a run begins, or is carried on: then he `has` read the message if it had come.
    pub fn begin(&mut self, has: bool) {
        (self.open, self.at, self.has, self.unread, self.card) = (false, GUIDE, has, false, None);
    }

    pub fn unread(&self) -> bool {
        self.unread
    }

    pub fn card_up(&self) -> bool {
        self.card.is_some_and(|t| t < CARD)
    }

    /// Whether the message is due: he has a shard, and hunter killers have come for it.
    pub fn due(w: &World) -> bool {
        w.spy.as_ref().is_some_and(|s| !s.secured.is_empty() && s.tale().is_none()) && w.hunt.as_ref().is_some_and(|h| h.first.is_some() && h.wanted > 0)
    }

    /// A frame of play. `quiet`: nothing else wants his eyes. True as the card comes up.
    pub fn watch(&mut self, w: &World, quiet: bool, dt: f32) -> bool {
        if !self.has && Pad::due(w) {
            (self.has, self.unread) = (true, true);
        }
        if !quiet || !self.unread {
            return false;
        }
        let comes = self.card.is_none();
        self.card = Some(self.card.map_or(0.0, |t| t + dt));
        comes
    }

    fn turn_to(&mut self, entry: usize) {
        (self.at, self.held) = (entry, None);
        if entry == MESSAGE {
            (self.unread, self.card) = (false, None);
        }
    }

    /// The page set out `w` wide: each thing with its top, its height and how far it is set in. And how tall it all is.
    fn lay(&self, w: f32, bar: &[Slot; 8]) -> (Vec<(f32, f32, f32, Put<'_>)>, f32) {
        let e = &self.entries[self.at];
        fn put<'a>(p: &'a Part, w: f32, set_in: f32, bar: &[Slot; 8], y: &mut f32, out: &mut Vec<(f32, f32, f32, Put<'a>)>) {
            let w = w - set_in;
            let (what, h) = match p {
                Part::Say { say } => {
                    let rows = wrap_px(say, w, SIZE as u16);
                    let h = rows.len() as f32 * ROW;
                    (Put::Words(rows), h)
                }
                Part::Card { pic, title, text } => {
                    let beside = w > 640.0;
                    let pw = if beside { (w * 0.42).min(400.0) } else { w - 24.0 };
                    let tw = if beside { w - pw - 42.0 } else { w - 28.0 };
                    let title = wrap_px(title, tw, 24);
                    let words = with_keys(text, bar);
                    let words: Vec<Vec<Vec<Run>>> = words.split('\n').map(|p| key_rows(p, tw, SMALL)).collect();
                    let rows: usize = words.iter().map(|p| p.len()).sum();
                    let th = title.len() as f32 * 27.0 + 8.0 + rows as f32 * SMALL_ROW + (words.len() - 1) as f32 * PARAGRAPH;
                    let ph = pw * 9.0 / 16.0;
                    let h = if beside { th.max(ph) } else { th + ph + 12.0 } + 24.0;
                    (Put::Card { pic, title, words, pw, beside }, h)
                }
                Part::Photo { .. } => {
                    // (whole on the screen)
                    let pw = (w - 24.0).min(620.0).min(((screen_height() - 230.0) * 0.75).max(150.0));
                    (Put::Photo(pw), pw * 4.0 / 3.0 + 24.0)
                }
                Part::Ask { .. } => return,
            };
            out.push((*y, h, set_in, what));
            *y += h + APART;
        }
        let (mut out, mut y, mut n) = (Vec::new(), 20.0, 0);
        for p in &e.parts {
            let Part::Ask { ask, inside } = p else {
                put(p, w, 0.0, bar, &mut y, &mut out);
                continue;
            };
            let rows = wrap_px(ask, w - 120.0, 22);
            let h = rows.len() as f32 * 27.0 + 25.0;
            out.push((y, h, 0.0, Put::Fold(n, rows)));
            y += h + APART;
            if e.unfolded[n] {
                inside.iter().for_each(|q| put(q, w, 22.0, bar, &mut y, &mut out));
            }
            n += 1;
        }
        (out, y + 8.0)
    }
}

/// A rectangle with rounded corners.
fn rounded(r: Rect, c: f32, col: Color) {
    draw_rectangle(r.x + c, r.y, r.w - 2.0 * c, r.h, col);
    draw_rectangle(r.x, r.y + c, c, r.h - 2.0 * c, col);
    draw_rectangle(r.x + r.w - c, r.y + c, c, r.h - 2.0 * c, col);
    for (x, y) in [(r.x + c, r.y + c), (r.x + r.w - c, r.y + c), (r.x + c, r.y + r.h - c), (r.x + r.w - c, r.y + r.h - c)] {
        draw_circle(x, y, c, col);
    }
}

impl Front {
    /// Whether there is a pad to open: it is the Spy's, and no use in the testing room, whose [H] is another.
    pub(super) fn has_pad(&self) -> bool {
        self.tale.is_none() && self.room.is_none()
    }

    /// After the dialogue, before he lands.
    pub(super) fn pad_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        if self.pad_page(game, dt, "Deploy to the island  [Esc]") {
            game.cues.push("ui_close");
            self.pad.open = false;
            self.land(game);
        }
        Next::Stay
    }

    pub(super) fn open_pad(&mut self, game: &mut Game) {
        (self.map, self.craft, self.sextant) = (false, false, None);
        (self.pad.open, self.pad.t, self.pad.held) = (true, 0.0, None);
        // (what is new first)
        let at = if self.pad.unread { MESSAGE } else { self.pad.at };
        self.pad.turn_to(at);
        game.cues.push("ui_open");
    }

    /// The pad over the whole screen. True once he puts it away.
    pub(super) fn pad_page(&mut self, game: &mut Game, dt: f32, done: &str) -> bool {
        let (sw, sh) = (screen_width(), screen_height());
        self.pad.t += dt;
        let t = self.pad.t;
        clear_background(DARK);
        draw_rectangle(0.0, 0.0, sw, sh, DARK);
        let paused = self.stage == Stage::Play;
        let w = (sw - 24.0).min(1080.0);
        let y = if paused { 40.0 } else { 14.0 };
        let pad = Rect::new((sw - w) * 0.5, y, w, sh - y - 14.0);
        let glass = Rect::new(pad.x + RIM, pad.y + RIM, pad.w - 2.0 * RIM, pad.h - 2.0 * RIM);
        draw_rectangle(glass.x, glass.y, glass.w, glass.h, GLASS);
        // what is on it, between the head and the foot
        let view = Rect::new(glass.x + 26.0, glass.y + HEAD, glass.w - 70.0, (glass.h - HEAD - FOOT).max(60.0));
        let (page, tall) = self.pad.lay(view.w, &self.bar);
        let most = (tall - view.h).max(0.0);
        let at_entry = self.pad.at;
        let top = self.pad.entries[at_entry].top.min(most);
        let seen = over(view);
        let mut fold = None;
        for (py, h, set_in, what) in &page {
            let (x, y, w) = (view.x + set_in, view.y + py - top, view.w - set_in);
            if y + h < view.y || y > view.y + view.h {
                continue;
            }
            if *set_in > 0.0 {
                // (what belongs to a question hangs on a line under it)
                draw_rectangle(view.x + 4.0, y - APART, 2.0, h + APART, cyan(0.35));
            }
            match what {
                Put::Words(rows) => {
                    for (k, l) in rows.iter().enumerate() {
                        text(l, x, y + 19.0 + k as f32 * ROW, SIZE, CREAM);
                    }
                }
                Put::Card { pic, title, words, pw, beside } => {
                    draw_rectangle(x, y, w, *h, Color::new(0.06, 0.115, 0.13, 1.0));
                    draw_rectangle_lines(x, y, w, *h, 2.0, cyan(0.22));
                    draw_rectangle(x, y, 3.0, *h, cyan(0.8));
                    let r = Rect::new(x + 12.0, y + 12.0, *pw, pw * 9.0 / 16.0);
                    if let Some(t) = shot(pic) {
                        draw_texture_ex(&t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
                    }
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, cyan(0.45));
                    let (tx, mut ty) = if *beside { (r.x + r.w + 18.0, y + 32.0) } else { (x + 14.0, r.y + r.h + 32.0) };
                    for l in title {
                        text(l, tx, ty, 24.0, GOLD);
                        ty += 27.0;
                    }
                    ty += 4.0;
                    for p in words {
                        for row in p {
                            draw_runs(row, tx, ty, SMALL, CREAM);
                            ty += SMALL_ROW;
                        }
                        ty += PARAGRAPH;
                    }
                }
                Put::Photo(pw) => {
                    let r = Rect::new(x + ((w - pw) * 0.5).max(0.0), y + 12.0, *pw, pw * 4.0 / 3.0);
                    draw_rectangle(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, Color::new(0.06, 0.115, 0.13, 1.0));
                    draw_texture_ex(&ending::painting(r.w), r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
                    draw_rectangle_lines(r.x - 10.0, r.y - 10.0, r.w + 20.0, r.h + 20.0, 2.0, cyan(0.45));
                }
                Put::Fold(n, rows) => {
                    let r = Rect::new(x, y, w, *h);
                    let out = self.pad.entries[at_entry].unfolded[*n];
                    let hot = seen && over(r);
                    draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.09, 0.24, 0.28, 1.0) } else { Color::new(0.05, 0.16, 0.19, 1.0) });
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, cyan(if hot { 1.0 } else { 0.6 }));
                    // (a mark that points along when folded in, down when out)
                    let c = vec2(r.x + 26.0, r.y + r.h * 0.5);
                    let p = if out { [vec2(-8.0, -5.0), vec2(8.0, -5.0), vec2(0.0, 8.0)] } else { [vec2(-5.0, -8.0), vec2(-5.0, 8.0), vec2(8.0, 0.0)] };
                    draw_triangle(c + p[0], c + p[1], c + p[2], CYAN);
                    for (k, l) in rows.iter().enumerate() {
                        text(l, r.x + 50.0, r.y + 32.0 + k as f32 * 27.0, 22.0, if hot { WHITE } else { CYAN });
                    }
                    draw_runs(&key_rows(&format!("[{}]", n + 1), 60.0, SMALL)[0], r.x + r.w - 38.0, c.y + 6.0, SMALL, CREAM);
                    if (hot && self.click()) || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][(*n).min(2)]) {
                        fold = Some((*n, *py));
                    }
                }
            }
        }
        // (a question whose line is out of sight can still be chosen by its number: then it is brought into view)
        for (py, h, _, what) in &page {
            if let Put::Fold(n, _) = what {
                let y = view.y + py - top;
                if (y + h < view.y || y > view.y + view.h) && self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][(*n).min(2)]) {
                    fold = Some((*n, *py));
                }
            }
        }
        drop(page);
        // a faint line runs down the glass
        let scan = view.y + (t * 0.12).fract() * view.h;
        draw_rectangle(glass.x, scan, glass.w, 2.0, cyan(0.06));

        // the pad itself goes over whatever stuck out of the glass
        draw_rectangle(0.0, 0.0, sw, pad.y, DARK);
        draw_rectangle(0.0, pad.y + pad.h, sw, sh, DARK);
        for (x, y, w, h) in [(pad.x + 12.0, pad.y, pad.w - 24.0, RIM), (pad.x + 12.0, pad.y + pad.h - RIM, pad.w - 24.0, RIM), (pad.x, pad.y + 12.0, RIM, pad.h - 24.0), (pad.x + pad.w - RIM, pad.y + 12.0, RIM, pad.h - 24.0)] {
            draw_rectangle(x, y, w, h, Color::new(0.13, 0.16, 0.18, 1.0));
        }
        for (sx, sy, x, y) in [(0.0, 0.0, pad.x, pad.y), (1.0, 0.0, pad.x + pad.w - 26.0, pad.y), (0.0, 1.0, pad.x, pad.y + pad.h - 26.0), (1.0, 1.0, pad.x + pad.w - 26.0, pad.y + pad.h - 26.0)] {
            // (its corners: thicker, with a light in each)
            rounded(Rect::new(x, y, 26.0, 26.0), 9.0, Color::new(0.19, 0.23, 0.25, 1.0));
            draw_circle(x + 13.0, y + 13.0, 2.5, cyan(0.45 + 0.35 * (t * 1.6 + sx * 1.5 + sy * 3.0).sin()));
        }
        // its head
        let head = Color::new(0.045, 0.115, 0.135, 1.0);
        draw_rectangle(glass.x + 12.0, glass.y, glass.w - 24.0, HEAD, head);
        draw_rectangle(glass.x, glass.y + 12.0, glass.w, HEAD - 12.0, head);
        draw_rectangle(glass.x, glass.y + HEAD - 2.0, glass.w, 2.0, cyan(0.7));
        // (a tab for each entry, once there is more than one)
        let mut to = None;
        if self.pad.has {
            let mut x = glass.x + 14.0;
            for (k, (name, _)) in ENTRIES.iter().enumerate() {
                let w = measure_text(name, None, 22, 1.0).width;
                let r = Rect::new(x, glass.y + 6.0, w + if k == MESSAGE && self.pad.unread { 48.0 } else { 28.0 }, HEAD - 8.0);
                let (on, hot) = (k == at_entry, over(r));
                if on || hot {
                    draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.08, 0.25, 0.29, 1.0) } else { Color::new(0.06, 0.17, 0.20, 1.0) });
                }
                if on {
                    draw_rectangle(r.x, r.y + r.h - 3.0, r.w, 5.0, CYAN);
                }
                text(name, r.x + 14.0, glass.y + 29.0, 22.0, if on { WHITE } else { CYAN });
                if k == MESSAGE && self.pad.unread {
                    draw_circle(r.x + r.w - 17.0, glass.y + 23.0, 5.0, GOLD);
                }
                if hot && self.click() && !on {
                    to = Some(k);
                }
                x += r.w + 8.0;
            }
            if self.key(KeyCode::Left) || self.key(KeyCode::Right) {
                to = Some(ENTRIES.len() - 1 - at_entry);
            }
        } else {
            text("FIELD GUIDE", glass.x + 26.0, glass.y + 29.0, 24.0, CYAN);
        }
        if glass.w > if self.pad.has { 700.0 } else { 560.0 } {
            let who = "Dr Yang, ecologist";
            text(who, glass.x + glass.w - 84.0 - measure_text(who, None, 19, 1.0).width, glass.y + 28.0, 19.0, CREAM);
        }
        // (how well it is charged)
        let b = vec2(glass.x + glass.w - 62.0, glass.y + 14.0);
        draw_rectangle_lines(b.x, b.y, 32.0, 17.0, 3.0, cyan(0.8));
        draw_rectangle(b.x + 32.0, b.y + 5.0, 3.0, 7.0, cyan(0.8));
        for k in 0..3 {
            draw_rectangle(b.x + 4.0 + k as f32 * 8.5, b.y + 4.0, 6.5, 9.0, cyan(0.75));
        }
        // and its foot
        let fy = glass.y + glass.h - FOOT;
        draw_rectangle(glass.x, fy, glass.w, FOOT - 12.0, head);
        draw_rectangle(glass.x + 12.0, fy, glass.w - 24.0, FOOT, head);
        draw_rectangle(glass.x, fy, glass.w, 2.0, cyan(0.7));
        let b = Rect::new(glass.x + glass.w * 0.5 - 170.0, fy + 10.0, 340.0, 42.0);
        self.button(b, done, GOLD);
        if most > 0.0 && glass.w > 820.0 {
            text(if top < most - 2.0 { "More below: mouse wheel" } else { "The end" }, glass.x + 26.0, fy + 37.0, 17.0, CYAN);
            let how = match (at_entry, self.pad.has) { (GUIDE, _) => "1 to 3: open a question", _ => "Arrow keys: the other page" };
            text(how, glass.x + glass.w - 26.0 - measure_text(how, None, 17, 1.0).width, fy + 37.0, 17.0, DIM);
        }
        if paused {
            mid_text("GAME PAUSED", sw * 0.5, 28.0, 26.0, GOLD);
        }

        // moving through it
        let click = self.click();
        let page_at = &mut self.pad.entries[at_entry];
        let track = Rect::new(glass.x + glass.w - 24.0, view.y + 8.0, 10.0, view.h - 16.0);
        let thumb = (track.h * view.h / tall).clamp(36.0, track.h);
        let at = |top: f32| track.y + (track.h - thumb) * if most > 0.0 { top / most } else { 0.0 };
        if most > 0.0 {
            let near = Rect::new(track.x - 8.0, track.y, track.w + 16.0, track.h);
            draw_rectangle(track.x, track.y, track.w, track.h, cyan(0.10));
            draw_rectangle(track.x, at(top), track.w, thumb, cyan(if self.pad.held.is_some() || over(near) { 0.95 } else { 0.55 }));
            let my = mouse_position().1;
            if click && over(near) {
                let y = at(top);
                self.pad.held = Some(if my >= y && my <= y + thumb { my - y } else { thumb * 0.5 });
            }
            if !self.live || !is_mouse_button_down(MouseButton::Left) {
                self.pad.held = None;
            }
            if let Some(grip) = self.pad.held {
                let f = ((my - grip - track.y) / (track.h - thumb).max(1.0)).clamp(0.0, 1.0);
                (page_at.to, page_at.top) = (f * most, f * most);
            }
        }
        if self.live {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                page_at.to -= wheel.signum() * TURN;
            }
            let down = |k: KeyCode| is_key_down(k) as i32 as f32;
            page_at.to += (down(KeyCode::Down) + down(KeyCode::S) - down(KeyCode::Up) - down(KeyCode::W)) * SCROLLS * dt;
            for (k, by) in [(KeyCode::PageDown, view.h * 0.85), (KeyCode::PageUp, -view.h * 0.85), (KeyCode::Home, -1e6), (KeyCode::End, 1e6)] {
                if is_key_pressed(k) {
                    page_at.to += by;
                }
            }
        }
        if let Some((n, py)) = fold {
            page_at.unfolded[n] ^= true;
            game.cues.push(if page_at.unfolded[n] { "ui_open" } else { "ui_close" });
            if page_at.unfolded[n] {
                // (the question goes to the top, with its answer under it)
                page_at.to = py - 12.0;
            }
        }
        // (the page may have grown or shrunk)
        let most = (self.pad.lay(view.w, &self.bar).1 - view.h).max(0.0);
        let page_at = &mut self.pad.entries[at_entry];
        page_at.to = page_at.to.clamp(0.0, most);
        page_at.top += (page_at.to - page_at.top) * (14.0 * dt).min(1.0);
        if let Some(k) = to {
            self.pad.turn_to(k);
            game.cues.push("ui_select");
        }

        // (not by the press that brought it here)
        t > 0.25 && ((over(b) && self.click()) || [KeyCode::Escape, KeyCode::H, KeyCode::Enter].into_iter().any(|k| self.key(k)))
    }

    /// The card that says a message has come, top right; how far down it reaches.
    pub(super) fn draw_pad_card(&self, quiet: bool) -> f32 {
        let Some(t) = self.pad.card.filter(|t| quiet && *t < CARD) else { return 0.0 };
        let (sw, w) = (screen_width(), 350.0f32.min(screen_width() * 0.42));
        let rows = key_rows("It is about what is hunting you. [H] to read it now. The game is paused while you read. You can also read it later.", w - 36.0, 18.0);
        let h = 62.0 + rows.len() as f32 * 24.0;
        let come = 1.0 - (1.0 - (t / 0.25).min(1.0)).powi(2);
        let (x, y) = (sw - 14.0 - w * come, if sw < 1300.0 { 92.0 } else { 12.0 });
        panel(x, y, w, h);
        draw_rectangle(x, y, 5.0, h, CYAN);
        let glow = 0.5 + 0.5 * (t * 4.0).cos();
        draw_rectangle_lines(x, y, w, h, 2.0 + 3.0 * glow, cyan(0.35 + 0.5 * glow));
        text("MESSAGE FROM DR YANG", x + 18.0, y + 30.0, 22.0, CYAN);
        for (k, row) in rows.iter().enumerate() {
            draw_runs(row, x + 18.0, y + 60.0 + k as f32 * 24.0, 18.0, CREAM);
        }
        y + h
    }

    /// For a picture (ISLA_SPY=pad or pad-pause): ISLA_ASK=<1-3> with that question open, ISLA_DOWN=<pixels> further down. (pad-message: the message
    /// about the hunter killers; pad-card: the word that it has come.)
    pub(super) fn stage_pad(&mut self, what: &str) {
        let told = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
        (self.pad.has, self.pad.unread) = (matches!(what, "pad-message" | "pad-card"), what == "pad-card");
        if what == "pad-card" {
            self.pad.card = Some(1.0);
            self.played.1 = 1e9;
            return;
        }
        self.pad.at = if what == "pad-message" { MESSAGE } else { GUIDE };
        self.pad.open = what != "pad";
        let e = &mut self.pad.entries[self.pad.at];
        if let Some(n) = told("ISLA_ASK").filter(|_| what != "pad-message") {
            e.unfolded[(n as usize).clamp(1, 3) - 1] = true;
        }
        e.to = told("ISLA_DOWN").unwrap_or(0.0);
        e.top = e.to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spy::kit::Craft;

    fn all(parts: &[Part], f: &mut impl FnMut(&Part)) {
        for p in parts {
            f(p);
            if let Part::Ask { inside, .. } = p {
                all(inside, f);
            }
        }
    }

    /// Every card has its picture, every picture its card, and every key is closed and every tool known.
    #[test]
    fn the_pad_is_sound() {
        let (mut pics, mut asks) = (Vec::new(), 0);
        all(&parts(GUIDE), &mut |p| match p {
            Part::Say { say } => assert!(!say.is_empty() && !say.contains(['[', '{'])),
            Part::Card { pic, title, text } => {
                assert!(!title.is_empty());
                pics.push(pic.clone());
                let text = with_keys(text, &BAR);
                assert!(!text.contains(['{', '}', '?']), "{title}: {text}");
                assert_eq!(text.matches('[').count(), text.matches(']').count(), "{title}");
            }
            Part::Ask { .. } => asks += 1,
            Part::Photo { .. } => panic!("not in the guide"),
        });
        assert_eq!(asks, 3);
        assert_eq!(pics, PICTURES.iter().map(|p| p.0).collect::<Vec<_>>());
    }

    /// The numbers it gives are those of the game.
    #[test]
    fn what_it_says_is_so() {
        let mut said = String::new();
        all(&parts(GUIDE), &mut |p| {
            if let Part::Card { text, .. } = p {
                said.push_str(&with_keys(text, &BAR));
            }
        });
        let hours = kit::SMOKE_AGAIN / crate::sleep::HOUR;
        for s in [
            format!("fabricates a new bomb every {hours:.0} hours"),
            format!("It holds {} rounds", GUNS[0].holds),
            format!("It holds {} rounds", GUNS[1].holds),
            format!("Hold [Right click] on your target for {STEADY:.0} seconds"),
            format!("In {:.0} seconds it cooks", kit::COOK_SECS),
            format!("With all {}", ["none", "one", "two", "three", "four", "five"][SHARDS]),
        ] {
            assert!(said.contains(&s), "{s}");
        }
        // (what things are made of)
        let _ = Craft::Bow;
        let mut k = World::new(3);
        assert!(k.land_spy());
        let k = &mut k.spy.as_mut().unwrap().kit;
        for (c, twigs, stones, herbs) in [(Craft::Bow, 6, 0, 2), (Craft::Arrow, 1, 1, 0), (Craft::Fire, 3, 3, 0), (Craft::Bandage, 0, 0, 3)] {
            k.bow = c == Craft::Arrow;
            (k.twigs, k.stones, k.herbs) = (twigs, stones, herbs);
            assert!(k.can_make(c, 0).is_ok());
            for less in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                if less.0 <= twigs && less.1 <= stones && less.2 <= herbs {
                    (k.twigs, k.stones, k.herbs) = (twigs - less.0, stones - less.1, herbs - less.2);
                    assert!(k.can_make(c, 0).is_err());
                }
            }
        }
    }

    /// The message comes with the first shard, as the hunter killers do, once, and is there again (read) in a run carried on.
    #[test]
    fn the_message_comes_with_the_first_shard() {
        let mut w = World::new(3);
        w.killers_wanted = 2;
        assert!(w.land_spy());
        w.begin_hunt();
        let mut pad = Pad::new();
        assert_eq!(pad.entries[MESSAGE].parts.iter().filter(|p| matches!(p, Part::Photo { .. })).count(), 1);
        pad.begin(Pad::due(&w));
        assert!(!pad.watch(&w, true, 0.1) && !pad.has);
        // (picked up as a player does it: he stands by the shard he has found, and E)
        let s = w.spy.as_mut().unwrap();
        s.shard.found = true;
        let (id, at) = (s.id, (s.shard.x, s.shard.y));
        let c = w.creatures.iter_mut().find(|c| c.id == id).unwrap();
        (c.x, c.y) = at;
        let mut o = Orders { interact: true, ..Default::default() };
        w.spy_frame(&mut o, 1.0 / 60.0, || false);
        assert_eq!(w.spy.as_ref().unwrap().secured.len(), 1);
        // (there at once, but the card waits for a quiet moment)
        assert!(!pad.watch(&w, false, 0.1) && pad.has && pad.unread() && !pad.card_up());
        assert!(pad.watch(&w, true, 0.1) && pad.card_up());
        assert_eq!((0..1000).filter(|_| pad.watch(&w, true, 0.1)).count(), 0);
        assert!(!pad.card_up() && pad.unread());
        pad.turn_to(MESSAGE);
        assert!(!pad.unread() && !pad.watch(&w, true, 0.1));
        pad.begin(Pad::due(&w));
        assert!(pad.has && !pad.unread() && !pad.watch(&w, true, 0.1));
        // (with none to come there is nothing to warn of)
        w.hunt.as_mut().unwrap().wanted = 0;
        assert!(!Pad::due(&w));
    }

    /// The keys follow the toolbar when he sets it out otherwise.
    #[test]
    fn keys_follow_the_toolbar() {
        let mut bar = BAR;
        assert_eq!(with_keys("[{rifle}] [{water}]", &bar), "[3] [8]");
        bar.swap(2, 7);
        assert_eq!(with_keys("[{rifle}] [{water}]", &bar), "[8] [3]");
    }
}
