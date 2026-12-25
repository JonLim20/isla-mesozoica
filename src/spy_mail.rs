// Transmissions to the spy: words that come in over the radio, to be read at once or later (Jon, 25 Dec 2026). A card says
// that one has come, and that the game stands still while it is read; [I] opens it, and all that have come so far. The
// list of them goes into his save, after everything else. They only watch: nothing here changes the island.
//
// The words are Jon's to write, in assets/transmissions.json, which is empty until he has: with none in it the player sees
// nothing of all this. Each has an "id" (its own, and never changed, for saves go by it), "from", "title", "text" (words in
// [square brackets] are drawn as keys, and \n starts a new paragraph) and "when" it comes:
//   {"landed": 60}        so many seconds after he lands
//   {"shards": 2}         once he has so many of the shards
//   {"lesson": "hunger"}  when that lesson of src/spy_tips.rs is wanted, learned or not (to explain how something works)
//   "sent"                when the code says so: `Front::transmit("id")`
// assets/transmissions_example.json has one of each, for the tests and the pictures (ISLA_SPY=mail, mail-read, mail-list).

use super::*;
use serde::{Deserialize, Serialize};

/// Seconds the card stays up, and from one transmission to the next.
const CARD: f32 = 25.0;
const APART: f32 = 5.0;
const SIZE: f32 = 21.0;
const ROW: f32 = 28.0;
/// Rows a turn of the wheel or a press of an arrow goes.
const TURN: usize = 2;

#[derive(Clone, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum When {
    Landed(f32),
    Shards(usize),
    Lesson(String),
    Sent,
}

#[derive(Clone, Deserialize)]
struct Transmission {
    id: String,
    from: String,
    title: String,
    text: String,
    when: When,
}

fn written(json: &str) -> Vec<Transmission> {
    serde_json::from_str(json).expect("the transmissions")
}

/// One that has come: which, on what day and at what time of it, and whether he has read it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
struct Got {
    id: String,
    day: u32,
    tod: f32,
    read: bool,
}

/// What is kept with his run: those that have come, in order, and those due that wait for a quiet moment.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Kept {
    got: Vec<Got>,
    due: Vec<String>,
}

pub struct Mail {
    all: Vec<Transmission>,
    pub kept: Kept,
    /// How long the card of the last one has been up, and how long ago the last one came.
    card: Option<f32>,
    since: f32,
    /// The one being read (its place in `got`), and the first row of it on the screen.
    open: Option<usize>,
    top: usize,
}

impl Mail {
    pub fn new() -> Mail {
        Mail::of(include_str!("../assets/transmissions.json"))
    }

    fn of(json: &str) -> Mail {
        Mail { all: written(json), kept: Kept::default(), card: None, since: 1e9, open: None, top: 0 }
    }

    /// For the pictures: the examples.
    pub fn example() -> Mail {
        Mail::of(include_str!("../assets/transmissions_example.json"))
    }

    /// As a run begins, or is carried on with what it had.
    pub fn begin(&mut self, mut kept: Kept) {
        // (one that is no longer in the game is let go)
        kept.got.retain(|g| self.all.iter().any(|t| t.id == g.id));
        kept.due.retain(|d| self.all.iter().any(|t| t.id == *d));
        *self = Mail { all: std::mem::take(&mut self.all), kept, card: None, since: 1e9, open: None, top: 0 };
    }

    pub fn any(&self) -> bool {
        !self.kept.got.is_empty()
    }

    pub fn unread(&self) -> usize {
        self.kept.got.iter().filter(|g| !g.read).count()
    }

    pub fn reading(&self) -> bool {
        self.open.is_some()
    }

    /// Due from now on, unless it has come already.
    fn send(&mut self, id: &str) {
        let known = self.all.iter().any(|t| t.id == id);
        if known && !self.kept.due.iter().any(|d| d == id) && !self.kept.got.iter().any(|g| g.id == id) {
            self.kept.due.push(id.into());
        }
    }

    /// A frame of play. `quiet`: nothing else wants his eyes. True as one comes.
    pub fn watch(&mut self, w: &World, tips: &Tips, bar: &[Slot; 8], quiet: bool, dt: f32) -> bool {
        let Some(s) = w.spy.as_ref().filter(|s| s.end.is_none() && !self.all.is_empty()) else { return false };
        self.since += dt;
        let wanted: Vec<String> = self
            .all
            .iter()
            .filter(|t| match &t.when {
                When::Landed(secs) => w.time - s.landed >= *secs,
                When::Shards(n) => s.secured.len() >= *n,
                When::Lesson(id) => tips.wanted(id, w, bar),
                When::Sent => false,
            })
            .map(|t| t.id.clone())
            .collect();
        wanted.iter().for_each(|id| self.send(id));
        if !quiet {
            return false;
        }
        if let Some(t) = self.card.as_mut() {
            *t += dt;
            if *t > CARD {
                self.card = None;
            }
            return false;
        }
        if self.since < APART || self.kept.due.is_empty() {
            return false;
        }
        let id = self.kept.due.remove(0);
        self.kept.got.push(Got { id, day: w.day() as u32, tod: w.time_of_day(), read: false });
        (self.card, self.since) = (Some(0.0), 0.0);
        true
    }

    fn show(&mut self, k: usize) {
        self.kept.got[k].read = true;
        (self.open, self.top) = (Some(k), 0);
    }

    /// Opens the oldest he hasn't read, or else the last that came.
    pub fn read(&mut self) -> bool {
        let got = &self.kept.got;
        let Some(k) = got.iter().position(|g| !g.read).or(got.len().checked_sub(1)) else { return false };
        self.show(k);
        self.card = None;
        true
    }

    pub fn close(&mut self) {
        self.open = None;
        self.since = 0.0;
    }

    fn words(&self, k: usize) -> &Transmission {
        // (`begin` and `send` let in only those that are in the game)
        self.all.iter().find(|t| t.id == self.kept.got[k].id).expect("a transmission that is in the game")
    }
}

impl Front {
    /// Sends him the transmission `id`, whose "when" is "sent". It comes at the next quiet moment, and only once in a run.
    #[allow(dead_code)] // (none is written yet)
    pub fn transmit(&mut self, id: &str) {
        self.mail.send(id);
    }

    /// The card that says one has come, top right; how far down it reaches.
    pub(super) fn draw_mail_card(&self, quiet: bool) -> f32 {
        let Some(t) = self.mail.card.filter(|_| quiet && self.mail.any()) else { return 0.0 };
        let q = self.mail.words(self.mail.kept.got.len() - 1);
        let (sw, w) = (screen_width(), 350.0f32.min(screen_width() * 0.42));
        let title = wrap_px(&q.title, w - 36.0, 20);
        let rows = key_rows("[I] to read it now. The game is paused while you read. You can also read it later.", w - 36.0, 18.0);
        let h = 74.0 + title.len() as f32 * 23.0 + rows.len() as f32 * 24.0;
        let come = 1.0 - (1.0 - (t / 0.25).min(1.0)).powi(2);
        let (x, y) = (sw - 14.0 - w * come, if sw < 1300.0 { 92.0 } else { 12.0 });
        panel(x, y, w, h);
        draw_rectangle(x, y, 5.0, h, CYAN);
        let glow = 0.5 + 0.5 * (t * 4.0).cos();
        draw_rectangle_lines(x, y, w, h, 2.0 + 3.0 * glow, Color::new(CYAN.r, CYAN.g, CYAN.b, 0.35 + 0.5 * glow));
        text("INCOMING TRANSMISSION", x + 18.0, y + 28.0, 22.0, CYAN);
        text(&q.from, x + 18.0, y + 50.0, 18.0, DIM);
        let mut ry = y + 74.0;
        for l in &title {
            text(l, x + 18.0, ry, 20.0, CREAM);
            ry += 23.0;
        }
        for row in &rows {
            draw_runs(row, x + 18.0, ry + 4.0, 18.0, CREAM);
            ry += 24.0;
        }
        y + h
    }

    /// The transmissions, with the one he is reading. The game stands still, and this says so.
    pub(super) fn mail_page(&mut self, game: &mut Game) {
        let Some(k) = self.mail.open else { return };
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.80));
        mid_text("GAME PAUSED", sw * 0.5, 44.0, 32.0, GOLD);
        mid_text("Take your time. Nothing on the island moves while you read.", sw * 0.5, 68.0, 19.0, CREAM);
        let got = self.mail.kept.got.len();
        let list = if got > 1 { 270.0f32.min(sw * 0.3) } else { 0.0 };
        let w = (sw - 40.0).min(760.0 + list);
        let (x, y) = ((sw - w) * 0.5, 86.0);
        // (as tall as its words need, or the list)
        const TALL: f32 = 54.0;
        let (tx, tw) = (x + list + 26.0, w - list - 52.0);
        let q = self.mail.words(k);
        let title = wrap_px(&q.title, tw, 28);
        let rows: Vec<Vec<Run>> = q.text.split('\n').flat_map(|p| key_rows(p, tw, SIZE)).collect();
        let above = 96.0 + title.len() as f32 * 32.0;
        let need = (above + rows.len() as f32 * ROW + 40.0).max(if list > 0.0 { got as f32 * TALL + 28.0 } else { 0.0 });
        let h = need.max(300.0).min((sh - y - 74.0).max(160.0));
        panel(x, y, w, h);
        draw_rectangle(x, y, w, 4.0, CYAN);
        let mut to = None;
        // those that have come, the last on top
        if list > 0.0 {
            draw_line(x + list, y + 14.0, x + list, y + h - 14.0, 1.5, Color::new(0.38, 0.88, 0.92, 0.3));
            let fit = (((h - 24.0) / TALL) as usize).max(1);
            let at = got - 1 - k;
            let first = at.saturating_sub(fit / 2).min(got.saturating_sub(fit));
            for (j, n) in (0..got).rev().skip(first).take(fit).enumerate() {
                let g = &self.mail.kept.got[n];
                let r = Rect::new(x + 10.0, y + 14.0 + j as f32 * TALL, list - 20.0, TALL - 6.0);
                let hot = over(r);
                draw_rectangle(r.x, r.y, r.w, r.h, if n == k { Color::new(0.14, 0.27, 0.28, 1.0) } else if hot { Color::new(0.16, 0.22, 0.2, 1.0) } else { Color::new(0.08, 0.12, 0.12, 1.0) });
                if !g.read {
                    draw_circle(r.x + r.w - 12.0, r.y + 12.0, 5.0, CYAN);
                }
                let q = self.mail.words(n);
                let mut title = wrap_px(&q.title, r.w - 36.0, 18);
                if title.len() > 1 {
                    title[0].push_str("...");
                }
                text(title.first().map_or("", |t| t), r.x + 10.0, r.y + 20.0, 18.0, if n == k { GOLD } else { CREAM });
                text(&format!("Day {}  {}", g.day, clock_text(g.tod)), r.x + 10.0, r.y + 39.0, 15.0, DIM);
                if hot && self.click() {
                    to = Some(n);
                }
            }
            if self.key(KeyCode::Left) && k + 1 < got {
                to = Some(k + 1);
            } else if self.key(KeyCode::Right) && k > 0 {
                to = Some(k - 1);
            }
        }
        let g = &self.mail.kept.got[k];
        text(&format!("From: {}", q.from), tx, y + 34.0, 19.0, CYAN);
        text(&format!("Received day {}, {}", g.day, clock_text(g.tod)), tx, y + 56.0, 16.0, DIM);
        let mut ty = y + 90.0;
        for l in &title {
            text(l, tx, ty, 28.0, GOLD);
            ty += 32.0;
        }
        ty += 6.0;
        let fit = (((y + h - 36.0 - ty) / ROW) as usize).max(1);
        let most = rows.len().saturating_sub(fit);
        for (j, row) in rows.iter().skip(self.mail.top.min(most)).take(fit).enumerate() {
            draw_runs(row, tx, ty + j as f32 * ROW, SIZE, CREAM);
        }
        if most > 0 {
            text(if self.mail.top < most { "More below: mouse wheel or down arrow" } else { "The end: mouse wheel or up arrow to go back" }, tx, y + h - 14.0, 17.0, CYAN);
        }
        // moving through it, on to another, and out
        if self.live {
            let wheel = mouse_wheel().1;
            if wheel < 0.0 || self.key(KeyCode::Down) {
                self.mail.top += TURN;
            } else if wheel > 0.0 || self.key(KeyCode::Up) {
                self.mail.top = self.mail.top.saturating_sub(TURN);
            }
        }
        self.mail.top = self.mail.top.min(most);
        if let Some(n) = to {
            self.mail.show(n);
            game.cues.push("ui_click");
        }
        let r = Rect::new(sw * 0.5 - 170.0, y + h + 14.0, 340.0, 44.0);
        self.button(r, if self.paused { "Back  [Esc]" } else { "Close and resume the game  [Esc]" }, GOLD);
        if (over(r) && self.click()) || self.key(KeyCode::Enter) {
            self.close_mail(game);
        }
    }

    pub(super) fn open_mail(&mut self, game: &mut Game) {
        if self.mail.read() {
            (self.map, self.craft, self.sextant) = (false, false, None);
            game.cues.push("ui_open");
        }
    }

    pub(super) fn close_mail(&mut self, game: &mut Game) {
        self.mail.close();
        game.cues.push("ui_close");
    }

    /// For a picture: `what` is mail (the card), mail-read (one, open) or mail-list (several).
    pub(super) fn stage_mail(&mut self, what: &str, w: &World) {
        self.mail = Mail::example();
        let ids: Vec<String> = self.mail.all.iter().map(|t| t.id.clone()).take(if what == "mail-list" { 9 } else { 1 }).collect();
        for id in ids {
            self.mail.send(&id);
            self.mail.since = 1e9;
            self.mail.card = None;
            self.mail.watch(w, &self.tips, &self.bar, true, 0.0);
        }
        self.mail.card = Some(1.0);
        self.played.1 = 1e9;
        if what != "mail" {
            self.mail.read();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> World {
        let mut w = World::new(3);
        assert!(w.land_spy());
        w
    }

    fn ids(m: &Mail) -> Vec<&str> {
        m.kept.got.iter().map(|g| g.id.as_str()).collect()
    }

    /// What is in the game can be shown: every one its own id, something to say, keys that are closed, and lessons that exist.
    #[test]
    fn the_transmissions_are_sound() {
        let w = island();
        for m in [Mail::new(), Mail::example()] {
            for (k, t) in m.all.iter().enumerate() {
                assert!(!t.id.is_empty() && !t.from.is_empty() && !t.title.is_empty() && !t.text.is_empty(), "{}", t.id);
                assert!(m.all[..k].iter().all(|o| o.id != t.id), "{} twice", t.id);
                assert_eq!(t.text.matches('[').count(), t.text.matches(']').count(), "{}", t.id);
                match &t.when {
                    When::Lesson(l) => assert!(Tips::is_lesson(l), "{}: no lesson {l}", t.id),
                    When::Shards(n) => assert!(*n <= SHARDS, "{}", t.id),
                    _ => {}
                }
            }
        }
        assert!(Mail::new().all.iter().all(|t| !t.text.contains("Placeholder")), "the examples are not for players");
        // (with none written nothing ever comes)
        let mut m = Mail::of("[]");
        m.send("example-1");
        assert!(!m.watch(&w, &Tips::new(false), &BAR, true, 1.0) && !m.any() && !m.read());
    }

    #[test]
    fn each_comes_once_at_its_time_in_a_quiet_moment() {
        let (mut w, tips, mut m) = (island(), Tips::new(false), Mail::example());
        let mut run = |m: &mut Mail, w: &World, quiet, secs: f32| (0..(secs * 10.0) as i32).filter(|_| m.watch(w, &tips, &BAR, quiet, 0.1)).count();
        assert_eq!(run(&mut m, &w, true, 10.0), 0);
        w.time += 61.0;
        assert_eq!(run(&mut m, &w, false, 10.0), 0, "not while something is after him");
        assert_eq!(run(&mut m, &w, true, 60.0), 1);
        assert_eq!((ids(&m), m.unread(), m.card), (vec!["example-1"], 1, None));
        // two at once come one after the other, and the lesson counts though it has passed by the time it is quiet
        w.spy.as_mut().unwrap().secured.push(0);
        w.spy.as_mut().unwrap().kit.food = 0.0;
        assert_eq!(run(&mut m, &w, false, 1.0), 0);
        w.spy.as_mut().unwrap().kit.food = 1.0;
        assert_eq!(run(&mut m, &w, true, 1.0), 1);
        assert_eq!(run(&mut m, &w, true, 90.0), 1);
        assert_eq!(ids(&m), ["example-1", "example-2", "example-3"]);
        // the code's own, asked for twice
        m.send("example-4");
        assert_eq!(run(&mut m, &w, true, 60.0), 1);
        m.send("example-4");
        assert_eq!(run(&mut m, &w, true, 60.0), 0);
        // read from the oldest on; after that the last again
        for (k, left) in [(0, 3), (1, 2), (2, 1), (3, 0), (3, 0)] {
            assert!(m.read() && m.open == Some(k) && m.unread() == left);
            m.close();
        }
    }

    #[test]
    fn they_are_kept_with_the_run() {
        let w = island();
        let mut m = Mail::example();
        m.send("example-1");
        m.send("example-2");
        assert!(m.watch(&w, &Tips::new(false), &BAR, true, 0.1));
        m.read();
        let b = bincode::serialize(&m.kept).unwrap();
        let mut back = Mail::example();
        back.begin(bincode::deserialize(&b).unwrap());
        assert!(back.kept == m.kept && !back.reading() && back.unread() == 0 && back.kept.due == ["example-2"]);
        // (and one taken out of the game since is let go)
        let mut none = Mail::of("[]");
        none.begin(back.kept);
        assert!(!none.any() && none.kept.due.is_empty());
    }
}
