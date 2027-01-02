// The Spy's Tale, on screen: the choice of modes at the start, the opening dialogue, and everything drawn round the
// player on foot. What happens to him on the island is src/spy.rs; the words of the dialogue are Dr. Lim's, in
// assets/spys_tale_dialogue.json, written with the dialogue app and never changed here.
//
// While a `Front` is up it has the whole frame to itself (see `run`); once The Living Island is chosen it is gone, and
// the game is as it always was.

use super::*;
use crate::ruins::Site;
use crate::sim::spy::killer::Hunt;
use crate::sim::spy::kit::{self, Craft, Find, Thrown};
use crate::sim::spy::poacher::Blades;
use crate::sim::spy::*;
use crate::spy_tips::{Point, Tips};
use std::collections::HashMap;

#[path = "poach_ui.rs"]
mod poach_ui;
#[path = "quarry_ui.rs"]
mod quarry_ui;
#[path = "betray_ui.rs"]
mod betray_ui;
pub use betray_ui::draw_tale;
#[path = "spy_end.rs"]
pub mod ending;
#[path = "spy_mail.rs"]
mod mail;
#[path = "spy_pad.rs"]
mod pad;
#[path = "poacher_ui.rs"]
mod poacher_ui;
use poach_ui::{HIS_BAR, HIS_BAR_SLOT, POACHER_SLOT};
use poacher_ui::{blow_shakes, draw_blow, carries, draw_kata, poacher, stroke_light, ROOM_OF, FALLEN, HIP};
pub use ending::last_run;

const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const CREAM: Color = Color::new(0.95, 0.91, 0.80, 1.0);
const DIM: Color = Color::new(0.70, 0.71, 0.66, 1.0);
const CYAN: Color = Color::new(0.38, 0.88, 0.92, 1.0);
const RED: Color = Color::new(0.90, 0.30, 0.24, 1.0);
/// The view on foot: how close, and how far the wheel takes it.
const ZOOM: f32 = 1.35;
const ZOOMS: (f32, f32) = (0.9, 2.2);
/// How dark it is where he isn't looking.
const UNSEEN: f32 = 0.66;
const UNSEEN_DAY: f32 = 0.08;
const UNSEEN_ROOM: f32 = 0.42;
/// At night with no lamp or fire, nothing about him is lit: where he looks is this near to being as dark as the rest.
const UNLIT: f32 = 0.88;
/// How strongly slopes are shaded.
const SLOPE_INK: f32 = 0.7;
/// How tall he is drawn, in the island's units.
const TALL: f32 = 34.0;
/// Letters of the dialogue a second.
const TALK_SPEED: f32 = 55.0;
/// How long E or G must be held to count as held.
const HELD: f32 = 0.35;
/// Where his own save goes, beside the island's (which it never touches), and his toolbar.
const SPY_SLOT: u32 = 1;
const BAR_SLOT: u32 = 2;
const SPY_MAGIC: &[u8; 8] = b"SPYTALE2";
/// In a browser, which may close without a word, his run is written this often.
const KEEP_EVERY: f32 = 20.0;
/// Where the page leaves a run read from a file.
const FILE_SLOT: u32 = 3;
/// How long the words of a recording stay up.
const RECORDING_SHOWS: f32 = 10.0;
const RECORDING_WIDE: f32 = 460.0;
/// Holds something once the marks for sounds are switched off.
const HEARD_SLOT: u32 = 6;
// What he has in the testing room.
const PACK_SLOT: u32 = 9;
/// Whom he fights in the testing room.
const FOES_SLOT: u32 = 10;
/// Whether the hunter's pulses are the stronger ones there.
const PULSES_SLOT: u32 = 11;
/// Whether he was the spy or the Poacher in the testing room.
const WHO_SLOT: u32 = 12;
/// How long such a mark lasts, how long before the same edge is marked again, and how strong it is at most.
const HEARD_LASTS: f32 = 1.7;
/// Where Mission Control's word of the hunter killers runs: under the clock and the shards.
const WIRE_TOP: f32 = 50.0;
const HEARD_AGAIN: f32 = 3.0;
const HEARD_STRONG: f32 = 0.55;
const HEARD_PLAIN: (f32, f32, f32) = (0.93, 0.95, 0.86);
const HEARD_METAL: (f32, f32, f32) = (1.0, 0.56, 0.48);
/// Only the top and the bottom are marked, for the ears tell the sides: a sound must lie this far above or below him
/// (the sine of its angle; 0.4 is 24 degrees). A mark is up to so many radians off from where the sound was.
const HEARD_UP: f32 = 0.4;
const HEARD_VAGUE: f32 = 0.16;
/// Nearer than this the ripples beside him tell of it.
const HEARD_NEAR: f32 = 120.0;
/// Which way a sound lies, if it is to be marked: far enough above or below him, with no mark of its kind on that edge yet.
/// (`metal`: a hunter killer's, which are red.)
fn heard_from(marks: &[(f32, f32, bool)], dx: f32, dy: f32, metal: bool) -> Option<f32> {
    let a = dy.atan2(dx);
    (a.sin().abs() > HEARD_UP && marks.iter().all(|m| m.2 != metal || m.0.sin() * a.sin() < 0.0)).then_some(a)
}

/// What a place on the toolbar holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Slot {
    Hold(Tool),
    Bandage,
    Food,
    Water,
    /// The Poacher's.
    Snare,
    Meat,
    Lamp,
}

/// The panel of signs over his health: how high it is, and how far a noise is heard for each bar of its meter. (Lying down he
/// makes one bar as he moves, crouched two, a door or a walk four or five, a run or the crank seven, a shot all of them.)
const SIGNS_H: f32 = 64.0;
/// The eye: how far he must be seen for it to turn yellow and red, and to stand wide open. (A man walking by day is yellow, one
/// running or with his lamp on in the dark is red.)
const SEEN_LITTLE: f32 = 200.0;
const SEEN_FAR: f32 = 420.0;
const WIDE_OPEN: f32 = 600.0;
const NOISE: [f32; 9] = [20.0, 60.0, 90.0, 125.0, 180.0, 280.0, 360.0, 1000.0, 2000.0];
const BAR: [Slot; 8] = [Slot::Hold(Tool::Revolver), Slot::Hold(Tool::Bow), Slot::Hold(Tool::Rifle), Slot::Hold(Tool::Scanner), Slot::Hold(Tool::Binoculars), Slot::Bandage, Slot::Food, Slot::Water];
const DIGITS: [KeyCode; 8] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8];

/// An eye at `c`, `wide` open (0 shut, 1 staring).
fn eye(c: Vec2, wide: f32, col: Color) {
    let (hw, hh) = (19.0, 1.0 + 12.0 * wide);
    let lid = |u: f32| hh * (1.0 - u * u);
    let n = 16;
    for j in 0..n {
        let (u, v) = (j as f32 / n as f32 * 2.0 - 1.0, (j + 1) as f32 / n as f32 * 2.0 - 1.0);
        let (a, b) = (lid(u), lid(v));
        let at = |u: f32, h: f32| vec2(c.x + u * hw, c.y + h);
        if wide > 0.0 {
            let white = Color::new(0.90, 0.92, 0.88, 0.16);
            draw_triangle(at(u, -a), at(v, -b), at(v, b), white);
            draw_triangle(at(u, -a), at(v, b), at(u, a), white);
            draw_line(at(u, -a).x, at(u, -a).y, at(v, -b).x, at(v, -b).y, 2.0, col);
        }
        draw_line(at(u, a).x, at(u, a).y, at(v, b).x, at(v, b).y, 2.0, col);
    }
    if wide > 0.0 {
        let r = (hh - 1.5).clamp(1.5, 7.5);
        draw_circle(c.x, c.y, r, col);
        draw_circle(c.x, c.y, r * 0.45, Color::new(0.05, 0.07, 0.07, 1.0));
    } else {
        // (shut: lashes)
        for u in [-0.55, 0.0, 0.55] {
            draw_line(c.x + u * hw, c.y + 1.0, c.x + u * hw * 1.25, c.y + 7.0, 2.0, col);
        }
    }
}

/// A sighting under way: how far off each star still is before he turns the arm, which he is at (2: the scanner's dial), and
/// his misses so far.
struct Sextant {
    off: [f32; 2],
    at: usize,
    miss: [f32; 2],
    dial: f32,
}

#[derive(serde::Deserialize)]
struct Line {
    speaker: String,
    text: String,
    #[serde(default)]
    next: Vec<String>,
    #[serde(default)]
    end: bool,
    /// Shorter words for a choice.
    #[serde(default)]
    button: Option<String>,
    /// A choice that goes away once taken.
    #[serde(default)]
    once: bool,
}

#[derive(serde::Deserialize)]
struct Script {
    start: String,
    lines: HashMap<String, Line>,
}

impl Script {
    fn load() -> Script {
        serde_json::from_str(include_str!("../assets/spys_tale_dialogue.json")).expect("the opening dialogue")
    }

    /// The replies open after line `id` (all of them again, once every one has been used up).
    fn choices(&self, id: &str, used: &[String]) -> Vec<&String> {
        let all: Vec<&String> = self.lines.get(id).map_or(Vec::new(), |l| l.next.iter().filter(|n| self.lines.contains_key(*n)).collect());
        let left: Vec<&String> = all.iter().copied().filter(|n| !(self.lines[*n].once && used.contains(*n))).collect();
        if left.is_empty() { all } else { left }
    }
}

struct Pictures {
    small: Texture2D,
    large: Texture2D,
    walk: Texture2D,
    arms: Texture2D,
    bow: Texture2D,
    bed: Texture2D,
    /// Lying down with other things in hand than the rifle.
    prone: Texture2D,
    /// Coming down by parachute, and dead (tools/fall_frames.py).
    fall: Texture2D,
    /// Flint nodules (tools/cut_flint.py).
    flint: Texture2D,
}

/// The commandos' pictures, all from Jon's sheet of them (tools/commando_frames.py), laid out as the spy's are.
struct Commando {
    walk: Texture2D,
    arms: Texture2D,
    /// Three to a row: prone, reloading, swimming, climbing, then `LIES_IN` ways to lie dead.
    still: Texture2D,
    bed: Texture2D,
    chute: Texture2D,
}

/// How many ways a commando can lie dead.
const LIES_IN: u32 = 15;

/// His frames, as they were last drawn: how far through his stride he is, which way he faces, and the picture he is changing from.
#[derive(Clone, Copy, Default)]
struct Gait {
    at: (f32, f32),
    t: f32,
    man_t: f32,
    climb: f32,
    stride: f32,
    pace: f32,
    faces: usize,
    now: Option<Pose>,
    was: Option<Pose>,
    fade: f32,
    /// Shots fired so far, and when the last was seen.
    shots: u32,
    shot_t: f32,
    /// How far and how wide he sees and how dark the rest is, eased.
    sight: (f32, f32, f32, f32),
}

const STANDS: Gait = Gait { at: (0.0, 0.0), t: 0.0, man_t: 0.0, climb: 0.0, stride: 0.0, pace: 0.0, faces: 0, now: None, was: None, fade: 1.0, shots: 0, shot_t: 0.0, sight: (0.0, 0.0, 0.0, 0.0) };

/// A set of pictures: from the sheet of frames or the sheet of stills, the row, and whether it is mirrored.
#[derive(Clone, Copy, PartialEq)]
struct Pose {
    walks: bool,
    row: usize,
    col: usize,
    flip: bool,
    holds: Holds,
}

/// What the upper body has in hand: the rifle (in spy_walk.png), or a column of assets/sprites/spy_arms.png (tools/arm_frames.py).
#[derive(Clone, Copy, PartialEq)]
enum Holds {
    Rifle,
    Revolver,
    Radio,
    Both,
    Blade,
    /// A column of assets/sprites/spy_bow.png (tools/bow_frames.py): lowered, crouched shot, standing aim, full draw, strafing shot.
    Bow(usize),
}

/// Whether he has these in hand lying down too (assets/sprites/spy_prone.png, tools/prone_frames.py): a column of it. With the rifle he is in spy.png.
fn lying(h: Holds, kicks: bool) -> Option<usize> {
    match h {
        Holds::Revolver => Some(kicks as usize),
        Holds::Bow(k) => Some(2 + (k > 0) as usize),
        Holds::Both => Some(4 + kicks as usize),
        Holds::Radio => Some(6),
        Holds::Rifle | Holds::Blade => None,
    }
}

/// Seconds a swing of the machete is seen, and the last of it at rest; and the revolver's kick.
const SWING: f32 = 0.30;
const SWUNG: f32 = 0.42;
const KICK: f32 = 0.09;

/// Frames in two steps, in assets/sprites/spy_walk.png (tools/walk_frames.py); the one after them stands still.
const FRAMES: usize = 16;

thread_local! {
    /// Him in many poses at once, for a picture (`poses`).
    static POSED: std::cell::RefCell<Vec<Spy>> = const { std::cell::RefCell::new(Vec::new()) };
    static GAIT_OTHER: std::cell::Cell<Gait> = const { std::cell::Cell::new(STANDS) };
    /// Those of the battle room, by their numbers.
    static GAITS: std::cell::RefCell<std::collections::HashMap<u32, Gait>> = Default::default();
    static GAIT: std::cell::Cell<Gait> = const { std::cell::Cell::new(STANDS) };
    static COMMANDO: std::cell::OnceCell<Commando> = const { std::cell::OnceCell::new() };
    static FALL: std::cell::Cell<Option<Fall>> = const { std::cell::Cell::new(None) };
    static PICTURES: std::cell::OnceCell<Pictures> = const { std::cell::OnceCell::new() };
}

fn load(b: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
    t.set_filter(FilterMode::Linear);
    t
}

fn commando<T>(f: impl FnOnce(&Commando) -> T) -> T {
    COMMANDO.with(|c| f(c.get_or_init(|| Commando { walk: load(include_bytes!("../assets/sprites/commando_walk.png")), arms: load(include_bytes!("../assets/sprites/commando_arms.png")), still: load(include_bytes!("../assets/sprites/commando.png")), bed: load(include_bytes!("../assets/sprites/commando_bed.png")), chute: load(include_bytes!("../assets/sprites/commando_chute.png")) })))
}

fn picture(large: bool) -> Texture2D {
    PICTURES.with(|p| {
        let p = p.get_or_init(|| {
            Pictures { small: load(include_bytes!("../assets/sprites/spy.png")), large: load(include_bytes!("../assets/sprites/spy_ui.png")), walk: load(include_bytes!("../assets/sprites/spy_walk.png")), arms: load(include_bytes!("../assets/sprites/spy_arms.png")), bow: load(include_bytes!("../assets/sprites/spy_bow.png")), bed: load(include_bytes!("../assets/sprites/spy_bed.png")), prone: load(include_bytes!("../assets/sprites/spy_prone.png")), fall: load(include_bytes!("../assets/sprites/spy_fall.png")), flint: load(include_bytes!("../assets/sprites/flint.png")) }
        });
        if large { p.large.weak_clone() } else { p.small.weak_clone() }
    })
}

/// His legs (and the body with the rifle), and his other bodies.
fn frames() -> (Texture2D, Texture2D) {
    picture(false);
    PICTURES.with(|p| p.get().map(|p| (p.walk.weak_clone(), p.arms.weak_clone())).unwrap())
}

/// His bodies with the bow, and below them the bow alone and the River Reeds.
fn bow_sheet() -> Texture2D {
    picture(false);
    PICTURES.with(|p| p.get().unwrap().bow.weak_clone())
}

/// Him lying down with the revolver, the bow or the scanner.
fn prone_sheet() -> Texture2D {
    picture(false);
    PICTURES.with(|p| p.get().unwrap().prone.weak_clone())
}

/// He comes down by parachute for this long (Jon, 30 Dec 2026), and then takes off the harness, unless he is made to do something else.
const FALLS: f32 = 3.0;
const UNBUCKLES: f32 = 0.9;
/// World units to a pixel of assets/sprites/spy_fall.png for him on his feet, and lying dead.
const FALL_UNIT: f32 = 0.57;
const DEAD_UNIT: f32 = 0.53;
/// His feet are this far below the middle of him.
const FEET: f32 = 17.0;
/// How long he is seen lying there before the end screen comes up.
pub(super) const LIES: f32 = 1.2;

/// His landing: how long ago he jumped, and where he comes down (with the time he landed, to know this run by). It is only drawn: to the
/// island he is on the ground from the start.
#[derive(Clone, Copy)]
struct Fall {
    t: f32,
    at: (f32, f32),
    landed: f32,
}

fn falling(s: &Spy) -> Option<Fall> {
    FALL.get().filter(|f| f.landed == s.landed && s.end.is_none())
}

/// A picture of assets/sprites/spy_fall.png, `foot` of its cell at `p`, turned about there.
fn fall_part(col: usize, row: usize, foot: Vec2, p: Vec2, unit: f32, turn: f32, flip: bool, tint: Color) {
    let (w, h) = (82.0 * unit, 116.0 * unit);
    picture(false);
    let sheet = PICTURES.with(|q| q.get().unwrap().fall.weak_clone());
    let left = if flip { 82.0 - foot.x } else { foot.x } * unit;
    draw_texture_ex(&sheet, p.x - left, p.y - foot.y * unit, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(Rect::new(col as f32 * 82.0, row as f32 * 116.0, 82.0, 116.0)), rotation: turn, flip_x: flip, pivot: Some(p), ..Default::default() });
}

const FOOT: Vec2 = Vec2 { x: 41.0, y: 113.0 };

/// Him under his parachute, over everything, for he is above the trees.
fn draw_fall(world: &World, s: &Spy, cam: &Cam) {
    let Some(f) = falling(s).filter(|f| f.t < FALLS) else { return };
    let z = cam.zoom;
    let left = 1.0 - f.t / FALLS;
    // (from above the top of the picture, a little to the side, slower as he nears the ground)
    let high = left.powf(1.2);
    let foot = cam.to_screen(f.at.0, f.at.1 + FEET);
    let sway = (f.t * 2.6).sin() * left.min(0.4) * 2.5;
    let p = vec2(foot.x + (-130.0 * left.powf(1.4) + 7.0 * sway) * z, foot.y - high * (screen_height() * 0.5 + 10.0 * z));
    let near = 1.0 - high;
    draw_ellipse(foot.x + (p.x - foot.x) * 0.5, foot.y - 3.0 * z, (26.0 - 15.0 * near) * z, (11.0 - 6.0 * near) * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.08 + 0.24 * near));
    let night = 1.0 - 0.45 * night_depth(world.time_of_day());
    let unit = FALL_UNIT * z * (1.0 + 0.35 * high);
    let show = |k: usize, a: f32| fall_part(k, 0, FOOT, p, unit, sway * 0.05, false, Color::new(night, night, night, a));
    // (hanging, steering, touching down, each melting into the next)
    let begins = [0.0, 1.1, FALLS - 0.4];
    let k = begins.iter().rposition(|b| f.t >= *b).unwrap_or(0);
    let new = if k == 0 { 1.0 } else { ((f.t - begins[k]) / 0.15).min(1.0) };
    if new < 1.0 {
        show(k - 1, (2.0 - 2.0 * new).min(1.0));
    }
    show(k, (2.0 * new).min(1.0));
}

/// Him getting out of the harness, or the parachute where he left it. Whether he is to be drawn as he is otherwise.
fn draw_landed(s: &Spy, cam: &Cam) -> bool {
    let Some(f) = FALL.get().filter(|f| f.landed == s.landed) else { return true };
    let z = cam.zoom;
    let foot = cam.to_screen(f.at.0, f.at.1 + FEET);
    if f.t < FALLS && s.end.is_none() {
        return false;
    }
    if f.t < FALLS + UNBUCKLES && s.end.is_none() {
        draw_ellipse(foot.x, foot.y - 3.0 * z, 11.0 * z, 5.0 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
        fall_part(3, 0, FOOT, foot, FALL_UNIT * z, 0.0, false, WHITE);
        return false;
    }
    fall_part(3, 1, vec2(41.0, 58.0), foot + vec2(3.0, -12.0) * z, 0.75 * z, 0.0, false, WHITE);
    true
}

// where things are in spy_bow.png
const BOW: Rect = Rect { x: 0.0, y: 312.0, w: 72.0, h: 108.0 };
const REEDS: Rect = Rect { x: 112.0, y: 312.0, w: 81.0, h: 90.0 };
/// How wide River Reeds stand in the world.
const REEDS_W: f32 = 30.0;

/// Flint nodules in flint.png: how many, how many to a row, and the size of a cell; and world units to a pixel of it.
const FLINTS: u32 = 21;
const FLINT_ROW: u32 = 7;
const FLINT: Vec2 = Vec2 { x: 56.0, y: 44.0 };
const FLINT_UNIT: f32 = 0.44;

/// Which of them lies at a place: any, but always the same one there, so that nothing about it has to be saved.
fn flint_at(x: f32, y: f32) -> u32 {
    let h = (x.to_bits() ^ y.to_bits().rotate_left(16)).wrapping_mul(0x9E37_79B1);
    let h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA6B);
    (h ^ (h >> 13)) % FLINTS
}

/// A flint nodule (Jon's drawing) and its shadow, the middle of it at `p`.
fn draw_flint(x: f32, y: f32, p: Vec2, z: f32) {
    picture(false);
    let sheet = PICTURES.with(|q| q.get().unwrap().flint.weak_clone());
    let k = flint_at(x, y);
    let size = FLINT * FLINT_UNIT * z;
    let src = Rect::new((k % FLINT_ROW) as f32 * FLINT.x, (k / FLINT_ROW) as f32 * FLINT.y, FLINT.x, FLINT.y);
    for (off, tint) in [(1.6 * z, Color::new(0.0, 0.0, 0.0, 0.35)), (0.0, WHITE)] {
        draw_texture_ex(&sheet, p.x - size.x * 0.5 + off, p.y - size.y * 0.5 + off, tint, DrawTextureParams { dest_size: Some(size), source: Some(src), ..Default::default() });
    }
}

// where things are in spy_ui.png
const WHOLE: Rect = Rect { x: 0.0, y: 0.0, w: 330.0, h: 440.0 };
const FACE: Rect = Rect { x: 336.0, y: 0.0, w: 170.0, h: 170.0 };
const TOOLS: [Rect; 3] = [Rect { x: 336.0, y: 176.0, w: 128.0, h: 72.0 }, Rect { x: 336.0, y: 252.0, w: 160.0, h: 72.0 }, Rect { x: 336.0, y: 328.0, w: 72.0, h: 108.0 }];

/// A picture from spy_ui.png, as large as fits in `r`.
fn show(src: Rect, r: Rect, tint: Color) {
    let k = (r.w / src.w).min(r.h / src.h);
    let (w, h) = (src.w * k, src.h * k);
    draw_texture_ex(&picture(true), r.x + (r.w - w) * 0.5, r.y + (r.h - h) * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), ..Default::default() });
}

fn mid_text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    draw_text(s, (x - m.width * 0.5).round(), y, size, col);
}

fn over(r: Rect) -> bool {
    r.contains(vec2(mouse_position().0, mouse_position().1))
}

#[derive(PartialEq)]
enum Stage {
    Menu,
    Talk,
    /// Dr Yang's info pad, before he lands.
    Pad,
    Play,
    Over,
    /// The end screen of the last run, opened again.
    Last,
}

/// What the main loop should do after a frame of this.
#[derive(PartialEq, Clone, Copy)]
pub enum Next {
    Stay,
    /// To The Living Island.
    Leave,
    /// A new island first, then a landing on it, or the choice of modes.
    NewIsland { land: bool },
    /// To the Tracking Test, on the island at hand.
    Track,
    /// To the testing room, on the island at hand.
    Room,
    /// To the battle room, on the island at hand.
    Battle,
}

/// Something that would lose the mission left off earlier.
enum Ask {
    New,
    /// The same for the Poacher.
    Contract,
    File(Vec<u8>),
}

pub struct Front {
    stage: Stage,
    script: Script,
    line: String,
    said: f32,
    used: Vec<String>,
    paused: bool,
    map: bool,
    marks: Vec<(f32, f32)>,
    /// Seconds in this stage.
    t: f32,
    /// The keys are listed for the first minute, and with H.
    keys: bool,
    keys_t: f32,
    /// No spy on a phone.
    phone: bool,
    /// The person has the mouse (not for pictures).
    live: bool,
    seen: Vec<u32>,
    craft: bool,
    sextant: Option<Sextant>,
    bar: [Slot; 8],
    /// The place on the toolbar picked up to be swapped (in the pause menu).
    lifted: Option<usize>,
    /// How long E and G have been down (None: up, or already done with).
    e_t: Option<f32>,
    /// The animal the Poacher points at and could mark.
    pointed: Option<u32>,
    f_t: Option<f32>,
    l_t: Option<f32>,
    /// The gun was lowered with the right button down: it has to be pressed again.
    lowered: bool,
    /// Why an aimed shot came to nothing, and for how long that has been shown.
    gave_up: (&'static str, f32),
    /// The words on the shards; which of them he heard last (from 1), and how long ago.
    recordings: Vec<String>,
    played: (usize, f32),
    /// The shard that came with a scream over his radio, the last time.
    screamed: usize,
    /// A run waiting to be carried on, and when this one was last written.
    waiting: bool,
    kept: f32,
    ask: Option<Ask>,
    /// He is asked whether he means to call for the lift: for how long now. Nothing moves meanwhile.
    calling: Option<f32>,
    /// How saving to a file, or loading, went, and when it was said.
    word: (&'static str, f32),
    /// Lessons that come up when they are needed (src/spy_tips.rs).
    pub tips: Tips,
    pub track: crate::track::Tracker,
    /// Transmissions that come in, to read (src/spy_mail.rs).
    mail: mail::Mail,
    /// Dr Yang's info pad (src/spy_pad.rs).
    pad: pad::Pad,
    /// His run as the end screen tells it, and that screen.
    journey: ending::Journey,
    end: ending::Page,
    report: Option<ending::Report>,
    /// The end screen was opened again from The Living Island.
    from_island: bool,
    /// The menu's theme has begun since the menu was last come to. (It plays once, and goes on under the last run's end screen.)
    themed: bool,
    /// Marks at the top and bottom of the screen for animals heard but not seen: which way, and for how long.
    heard: Vec<(f32, f32, bool)>,
    heard_on: bool,
    /// (For the film: how often the hunter has used each of its weapons, and when last.)
    used_n: [(u32, f32); 7],
    /// In the testing room (src/test_room.rs), where nothing is saved: the piece of music being tried, and whether it is night.
    room: Option<Room>,
    /// What he takes into the testing room, and whether he is choosing it now.
    pack: [u32; 4],
    foes: crate::sim::spy::test_room::Foes,
    /// He is the Poacher in the testing room.
    poacher: bool,
    /// How long V (or the middle button) has been down, for the Poacher's kata (None: up, or done with).
    v_t: Option<f32>,
    stronger: bool,
    packing: bool,
    /// He is the Poacher, with a contract for so many eggs (none: the Spy). A run of the Poacher's waiting to be carried on, and whether a
    /// contract is being chosen.
    tale: Option<u32>,
    waits: bool,
    signing: bool,
    /// Something is being said in the Poacher's Tale.
    talk: Option<betray_ui::Talk>,
    /// (For the pictures in the info pad: where the view is, what he does, and where the sights are.)
    posed: Option<Shot>,
}

#[derive(Clone, Copy, Default)]
struct Room {
    music: Option<usize>,
    night: bool,
    /// For how long the hunter hasn't fought (`World::room_tells`).
    quiet: Option<f32>,
}

// Whether the page is on a phone or a tablet, without a mouse (web/index.html).
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn isla_touch_only() -> i32;
}

fn touch_only() -> bool {
    #[cfg(target_arch = "wasm32")]
    return unsafe { isla_touch_only() } != 0;
    #[cfg(not(target_arch = "wasm32"))]
    false
}

impl Front {
    pub fn new(phone: bool) -> Front {
        let script = Script::load();
        ending::look_for_last();
        Front { stage: Stage::Menu, line: script.start.clone(), script, said: 0.0, used: Vec::new(), paused: false, map: false, marks: Vec::new(), t: 0.0, keys: false, keys_t: 0.0, phone: phone || touch_only(), live: true, seen: Vec::new(), craft: false, sextant: None, bar: load_bar(), lifted: None, e_t: None, pointed: None, f_t: None, l_t: None, lowered: false, gave_up: ("", 1e9), recordings: serde_json::from_str(include_str!("../assets/shard_recordings.json")).expect("the recordings"), played: (0, 1e9), screamed: 0, waiting: read_slot(SPY_SLOT).is_some(), kept: 0.0, ask: None, calling: None, word: ("", 0.0), tips: Tips::new(true), track: crate::track::Tracker::new(), mail: mail::Mail::new(), pad: pad::Pad::new(), posed: None, journey: Default::default(), end: Default::default(), report: None, from_island: false, themed: false, heard: Vec::new(), heard_on: read_slot(HEARD_SLOT).is_none(), used_n: [(0, 0.0); 7], room: None, pack: load_pack(), foes: read_slot(FOES_SLOT).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(), poacher: read_slot(WHO_SLOT).map_or(false, |b| b == b"poacher"), v_t: None, stronger: read_slot(PULSES_SLOT).map_or(true, |b| b != b"off"), packing: false, tale: None, waits: read_slot(POACHER_SLOT).is_some(), signing: false, talk: None }
    }

    fn go(&mut self, to: Stage) {
        self.stage = to;
        self.t = 0.0;
    }

    /// Puts him on the island of `game`.
    pub fn land(&mut self, game: &mut Game) {
        if self.room.is_some() {
            return self.open_room(game);
        }
        let landed = match self.tale { Some(n) => game.world.land_poacher(n), None => game.world.land_spy() };
        if !landed {
            // (an island without a settlement or a pier)
            self.go(Stage::Menu);
            return;
        }
        FALL.set(None);
        // (the Poacher is there already: no parachute, and no hunter killers so far)
        if self.tale.is_none() {
            game.world.begin_hunt();
        }
        if let Some(s) = game.world.spy.as_mut().filter(|_| self.tale.is_none()) {
            // (the thud comes when he touches down)
            s.cues.retain(|c| c.name != "parachute_land");
            s.cue("parachute_open", 0.5);
            FALL.set(Some(Fall { t: 0.0, at: (s.x, s.y), landed: s.landed }));
        }
        game.wire = None;
        self.paused = false;
        self.map = false;
        self.marks.clear();
        self.journey = Default::default();
        self.mail.begin(Default::default());
        self.settle(game);
        // (the first lesson comes instead of the list)
        self.keys = !self.tips.greets() && self.tale.is_none();
        self.keys_t = 0.0;
        self.go(Stage::Play);
        // (kept from the first moment)
        self.keep(game);
    }

    /// Into the testing room, or into it afresh.
    pub fn open_room(&mut self, game: &mut Game) {
        if !game.world.open_room() {
            self.menu();
            self.word = ("This island has no place for the testing room. Try another.", game.t);
            return;
        }
        self.room = Some(Room::default());
        FALL.set(None);
        game.wire = None;
        self.marks.clear();
        self.journey = Default::default();
        self.mail.begin(Default::default());
        self.settle(game);
        self.keys = false;
        self.go(Stage::Play);
    }

    /// Its keys: the hunter back in full health, his own health and pack, the time of day, and the music.
    fn room_keys(&mut self, game: &mut Game) {
        let Some(mut r) = self.room.filter(|_| !self.stopped() && !self.map && !self.craft) else { return };
        if self.key(KeyCode::H) {
            game.world.room_foes();
            game.cues.push("ui_click");
        }
        if self.key(KeyCode::O) {
            game.world.room_refill();
            game.cues.push("ui_click");
        }
        if self.key(KeyCode::N) {
            r.night = !r.night;
            game.world.room_clock(r.night);
            game.cues.push("ui_click");
        }
        if self.key(KeyCode::U) && !game.world.killer_ids.is_empty() {
            self.stronger = !self.stronger;
            self.sets_pulses(game);
            game.cues.push("ui_click");
        }
        if self.key(KeyCode::J) {
            r.music = match r.music {
                None => Some(0),
                Some(k) if k + 1 < crate::killer_music::TO_TRY.len() => Some(k + 1),
                _ => None,
            };
        }
        self.room = Some(r);
    }

    /// The hunter's pulses as chosen, kept for the next time.
    fn sets_pulses(&self, game: &mut Game) {
        write_slot(PULSES_SLOT, if self.stronger { b"on" } else { b"off" });
        crate::sim::spy::test_room::pulses(self.stronger);
        game.world.room_pulses();
    }

    fn draw_room(&self) {
        use crate::sim::spy::test_room::{self, Foes};
        let Some(r) = self.room else { return };
        let music = r.music.map_or("as the fight goes", |k| crate::killer_music::TO_TRY[k].0);
        let back = match test_room::foes() {
            Foes::Hunter => "[H]  hunter back, unhurt",
            Foes::Commando => "[H]  commando back, unhurt",
            Foes::Both => "[H]  both back, unhurt",
        };
        let mut rows = vec!["TESTING ROOM".to_string(), back.into(), "[O]  heal and refill me".into(), format!("[N]  {}", if r.night { "to daytime" } else { "to night" }), format!("[J]  music: {music}"), "[Esc]  pause, leave".into()];
        if test_room::foes() != Foes::Commando {
            rows.insert(2, format!("[U]  its pulses: {}", if self.stronger { "as in missions, green ones burst" } else { "the older, weaker ones" }));
        }
        if self.poacher {
            rows.insert(1, "[V]  two strokes, a heavy blow; hold: kata".into());
        }
        panel(14.0, 14.0, 410.0, 24.0 + 22.0 * rows.len() as f32);
        for (k, s) in rows.iter().enumerate() {
            text(s, 28.0, 40.0 + 22.0 * k as f32, 18.0, if k == 0 { GOLD } else { CREAM });
        }
    }

    /// The view and the screens as he begins, or carries on.
    fn settle(&mut self, game: &mut Game) {
        self.paused = false;
        self.calling = None;
        self.pad.begin(pad::Pad::due(&game.world));
        self.map = false;
        self.craft = false;
        self.sextant = None;
        self.lifted = None;
        self.kept = 0.0;
        self.tips.begin();
        self.heard.clear();
        self.seen.clear();
        game.view.selected = None;
        game.view.follow = false;
        game.speed = 0;
        game.acc = 0.0;
        game.cam.zoom = ZOOM;
        game.cam.target_zoom = ZOOM;
        if let Some(s) = &game.world.spy {
            (game.cam.x, game.cam.y) = (s.x, s.y);
            self.played = (s.secured.len(), 1e9);
            self.bar = if s.tale().is_some() { load_his_bar() } else { load_bar() };
        }
    }

    // ---------------------------------------------------------------- leaving off and carrying on

    /// His run as it is written down, if he is alive.
    fn pack(&self, game: &Game) -> Option<Vec<u8>> {
        let s = game.world.spy.as_ref().filter(|s| s.end.is_none() && self.stage == Stage::Play && self.live && self.room.is_none())?;
        if s.tale().is_some() {
            return keep::write(&game.world, s, &self.marks, &self.journey, (game.cam.x, game.cam.y, game.cam.zoom));
        }
        let tail = bincode::serialize(&(&**s, &self.marks, &s.kit.air, &self.journey, &self.mail.kept, &self.journey.hurt, &s.kit.snug, s.kit.smoke_t, HUNT_MARK, &game.world.hunt, &self.journey.spite, game.world.hunt.as_ref().map(|h| &h.lit), game.world.hunt.as_ref().map(|h| &h.files), &s.kit.before, s.kit.burn));
        let meta = SaveMeta { version: SAVE_VERSION, cam: (game.cam.x, game.cam.y, game.cam.zoom), selected: None, speed: 0 };
        let (Ok(island), Ok(tail)) = (island_bytes(&meta, &game.world), tail) else { return None };
        let mut out = SPY_MAGIC.to_vec();
        out.extend_from_slice(&(island.len() as u64).to_le_bytes());
        out.extend_from_slice(&island);
        out.extend_from_slice(&tail);
        Some(out)
    }

    /// Writes his run down. The game keeps only this one, and it goes when he dies.
    pub fn keep(&mut self, game: &mut Game) -> bool {
        let Some(out) = self.pack(game) else { return false };
        self.put_by(&out)
    }

    /// Each tale's run has a place of its own.
    fn put_by(&mut self, run: &[u8]) -> bool {
        let his = keep::is_one(run);
        let done = write_slot(if his { POACHER_SLOT } else { SPY_SLOT }, run);
        *(if his { &mut self.waits } else { &mut self.waiting }) |= done;
        done
    }

    /// Hears how a file went.
    fn hear_file(&mut self, game: &mut Game) {
        let (word, cue) = match file_said() {
            1 => ("Saved to a file. Load it from the start screen.", "ui_save"),
            2 => ("The file wasn't saved.", "ui_error"),
            3 => ("That isn't a saved mission.", "ui_error"),
            4 => {
                let run = read_slot(FILE_SLOT);
                write_slot(FILE_SLOT, &[]);
                match run {
                    Some(b) if self.stage == Stage::Menu => {
                        if if keep::is_one(&b) { self.waits } else { self.waiting } {
                            self.ask = Some(Ask::File(b));
                        } else {
                            self.open_file(game, &b);
                        }
                    }
                    _ => {}
                }
                return;
            }
            _ => return,
        };
        self.word = (word, game.t);
        game.cues.push(cue);
    }

    /// Into a run from a file, which becomes the one the game keeps.
    fn open_file(&mut self, game: &mut Game, b: &[u8]) {
        if self.carry_on(game, b) {
            self.put_by(b);
        } else {
            self.word = (OTHER_VERSION, game.t);
            game.cues.push("ui_error");
        }
    }

    fn say_word(&self, game: &Game, y: f32) {
        if !self.word.0.is_empty() && game.t - self.word.1 < 8.0 {
            mid_text(self.word.0, screen_width() * 0.5, y, 20.0, GOLD);
        }
    }

    fn forget(&mut self) {
        if !self.live || self.room.is_some() {
            return;
        }
        if self.tale.is_some() && self.waits {
            write_slot(POACHER_SLOT, &[]);
            self.waits = false;
        } else if self.tale.is_none() && self.waiting {
            write_slot(SPY_SLOT, &[]);
            self.waiting = false;
        }
    }

    /// Back into a run left off earlier, in whatever trouble it was.
    fn carry_on(&mut self, game: &mut Game, b: &[u8]) -> bool {
        if keep::is_one(b) {
            let Some(run) = keep::read(b) else { return false };
            let Some(contract) = run.spy.tale().map(|t| t.contract) else { return false };
            if !game.load_from(run.island) {
                return false;
            }
            FALL.set(None);
            game.world.spy = Some(Box::new(run.spy));
            game.world.manhunt_in(run.manhunt);
            self.tale = Some(contract);
            self.marks = run.marks;
            self.journey = run.journey;
            self.mail.begin(Default::default());
            self.settle(game);
            self.keys = false;
            self.go(Stage::Play);
            return true;
        }
        let Some((spy, marks, journey, mail, hunt, island)) = run_from(b) else { return false };
        if !game.load_from(island) {
            return false;
        }
        self.tale = None;
        game.world.spy = Some(Box::new(spy));
        match hunt {
            Ok(h) => game.world.resume_hunt(h),
            Err(_) => game.world.hunt_afresh(),
        }
        self.marks = marks;
        self.journey = journey;
        self.mail.begin(mail);
        self.settle(game);
        self.keys = false;
        self.go(Stage::Play);
        true
    }

    /// Back to the choice of modes.
    pub fn menu(&mut self) {
        self.go(Stage::Menu);
        self.room = None;
        self.tale = None;
        self.signing = false;
        self.line = self.script.start.clone();
        self.used.clear();
    }

    pub fn frame(&mut self, game: &mut Game, sound: &mut Option<audio::Audio>, dt: f32) -> Next {
        self.t += dt;
        game.t += dt;
        let next = match self.stage {
            Stage::Menu => self.menu_frame(game),
            Stage::Talk => self.talk_frame(game, dt),
            Stage::Pad => self.pad_frame(game, dt),
            Stage::Play => self.play_frame(game, dt),
            Stage::Over => self.over_frame(game, dt),
            Stage::Last => self.last_frame(game),
        };
        // the tracker (before the sounds are played, which empties the list of them)
        let at = match self.stage {
            Stage::Menu if !self.phone => track::At::Menu,
            Stage::Play => track::At::Play,
            Stage::Over => track::At::Over,
            _ => track::At::Elsewhere,
        };
        if self.room.is_some() && at != track::At::Menu {
            crate::sim::spy::test_room::remembers(&game.world);
        }
        if let Some(mut r) = self.room.filter(|_| at == track::At::Play && !self.stopped()) {
            game.world.room_tells(&mut r.quiet, dt);
            self.room = Some(r);
        }
        let screens = track::Screens { paused: self.stopped() && at == track::At::Play, reading: self.mail.reading(), pad: self.pad.open && at == track::At::Play, map: self.map, craft: self.craft, stars: self.sextant.is_some() };
        let tips = std::mem::take(&mut self.tips.news);
        self.track.music = sound.as_ref().and_then(|a| a.hunt_music());
        let mouse = self.room.map(|_| { let m = mouse_position(); game.cam.to_world(m.0, m.1).into() });
        self.track.frame(&game.world, at, screens, game.cam.zoom, sound.is_some(), self.live, mouse, &tips);
        if let Some(au) = sound.as_mut() {
            if self.live && is_key_pressed(KeyCode::X) {
                au.muted = !au.muted;
            }
            au.at_end = self.stage == Stage::Over;
            au.trying = self.room.filter(|_| self.stage == Stage::Play).and_then(|r| r.music);
            au.at_menu = self.stage == Stage::Menu || (self.stage == Stage::Last && !self.from_island && next == Next::Stay);
            if au.at_menu && !self.themed && !au.menu_has_music() {
                game.cues.push("music_menu");
            }
            self.themed = au.at_menu;
            for name in game.cues.drain(..) {
                au.cue(name, 0.4);
            }
            let cues = game.world.spy.as_mut().map_or(Vec::new(), |s| std::mem::take(&mut s.cues));
            au.hush = game.world.spy.as_ref().map_or(0.0, |s| (s.aimed / STEADY).min(1.0));
            au.spot = game.world.spy.as_ref().map(|s| (s.id, s.x, s.y));
            let running = self.stage == Stage::Play && !self.stopped();
            let cam = &game.cam;
            au.update(
                &mut game.world,
                |x, y| {
                    let s = cam.to_screen(x, y);
                    (s.x, s.y)
                },
                screen_width(),
                screen_height(),
                cam.zoom,
                dt,
                running,
                |x, y| {
                    let w = cam.to_world(x, y);
                    (w.x, w.y)
                },
            );
            au.hunt_sounds(&game.world, dt, running);
            for q in cues {
                match q.at {
                    Some((x, y, reach)) => au.cue_at(q.name, &game.world, x, y, reach, q.volume),
                    None => au.cue(q.name, q.volume),
                }
            }
            self.hear_out(game, &au.noted, if running { dt } else { 0.0 });
            let mut loops = if running { game.world.spy_loops() } else { Vec::new() };
            if running && game.world.spy.as_ref().and_then(|s| falling(s)).is_some_and(|f| f.t < FALLS) {
                loops.push(("parachute_fall_loop", None, 0.35));
            }
            au.keep_on(&game.world, &loops);
            if next == Next::Leave {
                au.spot = None;
                au.hush = 0.0;
            }
        }
        if next == Next::Leave {
            show_mouse(true);
        }
        next
    }

    /// Marks the sides on which he hears animals he can't see.
    fn hear_out(&mut self, game: &Game, noted: &[(f32, f32, bool)], dt: f32) {
        self.heard.iter_mut().for_each(|h| h.1 += dt);
        self.heard.retain(|h| h.1 < HEARD_AGAIN);
        let w = &game.world;
        let Some(s) = w.spy.as_ref().filter(|s| self.heard_on && dt > 0.0 && s.end.is_none() && !s.kit.asleep) else { return };
        for &(x, y, metal) in noted {
            let p = game.cam.to_screen(x, y);
            let on_screen = p.x > 0.0 && p.y > 0.0 && p.x < screen_width() && p.y < screen_height();
            if dist(x, y, s.x, s.y) < HEARD_NEAR || (on_screen && w.spy_sees(x, y, 10.0)) {
                continue;
            }
            let off = HEARD_VAGUE * (x * 0.37 + y * 0.73 + self.t * 9.1).sin();
            if let Some(a) = heard_from(&self.heard, x - s.x, y - s.y, metal) {
                self.heard.push((a + off, 0.0, metal));
            }
        }
    }

    /// Two short curves, like sound arriving, near the top or bottom of the screen. All are alike: they tell neither how far off it
    /// was nor what, but that a hunter killer's are slightly red (Jon, 26 Dec 2026).
    fn draw_heard(&self, game: &Game) {
        let Some(s) = &game.world.spy else { return };
        let (sw, sh) = (screen_width(), screen_height());
        let at = game.cam.to_screen(s.x, s.y);
        for &(a, t, metal) in self.heard.iter().filter(|h| h.1 < HEARD_LASTS) {
            // (at the bottom, clear of the toolbar and the panels in the corners)
            let up = a.sin() < 0.0;
            let (y, x0, x1) = if up { (34.0, 60.0, sw - 60.0) } else { (sh - 122.0, 360.0, sw - 300.0) };
            let x = at.x + (y - at.y) * a.cos() / a.sin();
            let x = if x0 < x1 { x.clamp(x0, x1) } else { sw * 0.5 };
            let n = if up { -1.0 } else { 1.0 };
            let col = if metal { HEARD_METAL } else { HEARD_PLAIN };
            let strong = HEARD_STRONG * (t / 0.15).min(1.0) * (1.0 - t / HEARD_LASTS).powf(0.8);
            for (back, half, k) in [(0.0, 46.0, 1.0f32), (13.0, 28.0, 0.7)] {
                // (each thins out to its ends)
                let bend = 110.0;
                let mid = vec2(x, y - n * (back + bend));
                let point = |i: i32| {
                    let b = half / bend * i as f32 / 8.0;
                    vec2(mid.x + b.sin() * bend, mid.y + n * b.cos() * bend)
                };
                for i in -8..8 {
                    let (p, q) = (point(i), point(i + 1));
                    let thin = 1.0 - ((i as f32 + 0.5) / 8.0).powi(2);
                    draw_line(p.x, p.y, q.x, q.y, 7.0 * thin + 3.0, Color::new(0.03, 0.05, 0.06, strong * k * thin * 0.75));
                    draw_line(p.x, p.y, q.x, q.y, 3.6 * thin + 0.6, Color::new(col.0, col.1, col.2, strong * k * thin));
                }
            }
        }
    }

    fn click(&self) -> bool {
        self.live && is_mouse_button_pressed(MouseButton::Left)
    }

    fn key(&self, k: KeyCode) -> bool {
        self.live && is_key_pressed(k)
    }

    // ---------------------------------------------------------------- the choice of modes

    fn menu_frame(&mut self, game: &mut Game) -> Next {
        show_mouse(true);
        self.hear_file(game);
        if self.stage != Stage::Menu {
            return Next::Stay;
        }
        let (sw, sh) = (screen_width(), screen_height());
        let free = self.ask.is_none() && !self.packing && !self.signing;
        // the island lies waiting behind the choice
        draw_world(&game.world, &game.art, &game.cam, &game.view, game.t);
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.07, 0.72));
        let narrow = sw < 760.0;
        let title = (sw * 0.075).clamp(30.0, 64.0);
        let top = if narrow { sh * 0.09 } else { sh * 0.15 };
        mid_text("ISLA MESOZOICA", sw * 0.5, top, title, GOLD);
        mid_text("Choose how to visit the island", sw * 0.5, top + title * 0.6, 20.0, CREAM);
        // (between cards one under another: room for the buttons under each)
        let apart = if self.phone { 14.0 } else { 56.0 };
        let (w, h) = if narrow { (sw - 32.0, ((sh - top - title * 0.6 - 26.0 - 2.0 * apart - 100.0) / 3.0).min(300.0)) } else { (((sw - 108.0) / 3.0).min(400.0), (sh * 0.56).min(430.0)) };
        let y0 = top + title * 0.6 + 26.0;
        let gap = 24.0;
        let cards: [Rect; 3] = std::array::from_fn(|k| if narrow { Rect::new(16.0, y0 + k as f32 * (h + apart), w, h) } else { Rect::new(sw * 0.5 + (k as f32 - 1.5) * (w + gap) + gap * 0.5, y0 + 14.0, w, h) });
        let what = [("The Living Island", "Watch nineteen kinds of dinosaur live their lives. Follow one, name it, and let the years go by."), ("The Spy's Tale", "On foot, among them. Find five data shards, call for extraction, and get out alive."), ("The Poacher's Tale", "Bow and blade. Steal glowing eggs from the predators that guard them, and get off the island.")];
        let mut pick = None;
        for (k, r) in cards.iter().enumerate() {
            let shut = k > 0 && self.phone;
            let hot = free && over(*r) && !shut;
            draw_rectangle(r.x + 4.0, r.y + 6.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.11, 0.16, 0.15, 0.97) } else { Color::new(0.07, 0.10, 0.10, 0.95) });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if hot { 4.0 } else { 2.0 }, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.4) });
            let fade = if shut { Color::new(0.45, 0.45, 0.45, 0.7) } else { WHITE };
            let words = wrap_px(if shut { "Only on a computer, with a keyboard and mouse." } else { what[k].1 }, r.w - 40.0, 18);
            let foot = 62.0 + words.len() as f32 * 21.0;
            let art = Rect::new(r.x + 14.0, r.y + 14.0, r.w - 28.0, (r.h - foot - 22.0).max(0.0));
            if art.h > 40.0 {
                if k == 0 {
                    // the island itself
                    let side = art.h.min(art.w * WORLD_H / WORLD_W);
                    let wide = side * WORLD_W / WORLD_H;
                    let (x, y) = (art.x + (art.w - wide) * 0.5, art.y + (art.h - side) * 0.5);
                    draw_texture_ex(&game.art.terrain, x, y, fade, DrawTextureParams { dest_size: Some(vec2(wide, side)), ..Default::default() });
                    draw_rectangle_lines(x, y, wide, side, 2.0, Color::new(0.0, 0.0, 0.0, 0.4));
                } else if k == 1 {
                    show(WHOLE, art, fade);
                } else {
                    let t = poach_ui::whole();
                    let f = (art.w / t.width()).min(art.h / t.height());
                    let (w, h) = (t.width() * f, t.height() * f);
                    draw_texture_ex(&t, art.x + (art.w - w) * 0.5, art.y + (art.h - h) * 0.5, fade, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
                }
            }
            let y = r.y + r.h - foot + 24.0;
            mid_text(what[k].0, r.x + r.w * 0.5, y, 30.0, if shut { DIM } else { GOLD });
            let mut ly = y + 26.0;
            for l in words {
                mid_text(&l, r.x + r.w * 0.5, ly, 18.0, if shut { DIM } else { CREAM });
                ly += 21.0;
            }
            if (hot && self.click()) || (free && !shut && self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key7][k])) {
                pick = Some(k);
            }
        }
        for his in [false, true].into_iter().filter(|_| !self.phone) {
            let r = cards[1 + his as usize];
            let waiting = if his { self.waits } else { self.waiting };
            let y = (r.y + r.h + 10.0).min(sh - 46.0);
            let files = cfg!(target_arch = "wasm32") || !self.live;
            let w = if files && waiting { (r.w - 12.0) * 0.5 } else { r.w.min(300.0) };
            let left = if files && waiting { r.x } else { r.x + (r.w - w) * 0.5 };
            if waiting {
                let b = Rect::new(left, y, w, 40.0);
                self.button(b, "Carry on", GOLD);
                if free && self.t > 0.25 && ((over(b) && self.click()) || self.key(if his { KeyCode::Key8 } else { KeyCode::Key3 })) {
                    game.cues.push("ui_click");
                    let run = read_slot(if his { POACHER_SLOT } else { SPY_SLOT });
                    if !run.map_or(false, |b| self.carry_on(game, &b)) {
                        // (written by another version of the game, or spoilt)
                        *(if his { &mut self.waits } else { &mut self.waiting }) = false;
                        self.word = (OTHER_VERSION, game.t);
                        game.cues.push("ui_error");
                    }
                    return Next::Stay;
                }
            }
            if files {
                let b = Rect::new(r.x + r.w - (left - r.x) - w, y, w, 40.0);
                self.button(b, "Load from a file", GOLD);
                if free && self.t > 0.25 && over(b) && self.click() {
                    game.cues.push("ui_click");
                    file_in();
                    return Next::Stay;
                }
            }
        }
        if !self.phone && last_run() {
            let r = cards[0];
            let b = Rect::new(r.x + (r.w - 300.0) * 0.5, (r.y + r.h + 10.0).min(sh - 46.0), 300.0, 40.0);
            self.button(b, "Your last run", GOLD);
            if free && self.t > 0.25 && over(b) && self.click() {
                game.cues.push("ui_click");
                self.open_last(game);
                return Next::Stay;
            }
        }
        // the Tracking Test, and how many hunters there are, for Jon to compare
        {
            let y = (cards[2].y + cards[2].h + if narrow && self.phone { 50.0 } else { 58.0 }).min(sh - 44.0);
            // (the testing room is for a mouse and a keyboard, like the mission)
            let n = if self.phone { 2.0 } else { 4.0 };
            let w = ((sw - 32.0 - 12.0 * (n - 1.0)) / n).min(280.0);
            let x = sw * 0.5 - (w * n + 12.0 * (n - 1.0)) * 0.5;
            let left = Rect::new(x, y, w, 36.0);
            let right = Rect::new(x + (w + 12.0) * (n - 1.0), y, w, 36.0);
            if !self.phone {
                let mid = Rect::new(x + w + 12.0, y, w, 36.0);
                self.button(mid, "Testing room", GOLD);
                if free && self.t > 0.25 && ((over(mid) && self.click()) || self.key(KeyCode::Key5)) {
                    game.cues.push("ui_click");
                    self.packing = true;
                    return Next::Stay;
                }
            }
            // (the battle room is only looked on, so it is there on a phone too, above the others)
            let fight = if self.phone { Rect::new(x, y - 42.0, w * n + 12.0 * (n - 1.0), 36.0) } else { Rect::new(x + (w + 12.0) * 2.0, y, w, 36.0) };
            self.button(fight, "Battle room", GOLD);
            if free && self.t > 0.25 && ((over(fight) && self.click()) || self.key(KeyCode::Key6)) {
                game.cues.push("ui_click");
                return Next::Battle;
            }
            self.button(left, "Tracking Test", GOLD);
            let n = game.world.killers_wanted;
            self.button(right, &format!("Hunter killers: {}", ["none", "one", "two"][n.min(2)]), GOLD);
            if free && self.t > 0.25 && ((over(left) && self.click()) || self.key(KeyCode::Key4)) {
                game.cues.push("ui_click");
                return Next::Track;
            }
            if free && self.t > 0.25 && over(right) && self.click() {
                game.cues.push("ui_click");
                game.world.killers_wanted = [2, 0, 1][n.min(2)];
                return Next::Stay;
            }
        }
        self.say_word(game, y0 - 2.0);
        if self.ask.is_some() {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.82));
            mid_text("You left a mission unfinished.", sw * 0.5, sh * 0.36, 32.0, GOLD);
            mid_text("Going ahead loses it.", sw * 0.5, sh * 0.36 + 32.0, 22.0, CREAM);
            let ahead = if matches!(self.ask, Some(Ask::New | Ask::Contract)) { "Start a new mission" } else { "Load the file" };
            match self.pick(sh * 0.36 + 62.0, &["Go back", ahead], &[KeyCode::Escape, KeyCode::Enter]) {
                Some(0) => {
                    self.ask = None;
                    game.cues.push("ui_click");
                }
                Some(_) => {
                    game.cues.push("ui_click");
                    match self.ask.take() {
                        Some(Ask::File(b)) => self.open_file(game, &b),
                        Some(Ask::Contract) => (self.signing, self.t) = (true, 0.0),
                        _ => self.brief(),
                    }
                }
                None => {}
            }
            return Next::Stay;
        }
        if self.packing {
            return self.packs(game);
        }
        if self.signing {
            return self.contracts(game);
        }
        // (the click that wakes the page's sound shouldn't also choose)
        match pick.filter(|_| self.t > 0.25) {
            Some(0) => {
                game.cues.push("ui_click");
                Next::Leave
            }
            Some(2) => {
                game.cues.push("ui_click");
                if self.waits {
                    self.ask = Some(Ask::Contract);
                } else {
                    (self.signing, self.t) = (true, 0.0);
                }
                Next::Stay
            }
            Some(_) => {
                game.cues.push("ui_click");
                self.tale = None;
                if self.waiting {
                    self.ask = Some(Ask::New);
                } else {
                    self.brief();
                }
                Next::Stay
            }
            None => Next::Stay,
        }
    }

    fn brief(&mut self) {
        self.line = self.script.start.clone();
        self.said = 0.0;
        self.go(Stage::Talk);
    }

    // ---------------------------------------------------------------- the opening dialogue

    fn talk_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        show_mouse(true);
        self.said += dt * TALK_SPEED;
        let (sw, sh) = (screen_width(), screen_height());
        clear_background(Color::from_rgba(6, 10, 13, 255));
        // a line of light where the sea meets the sky, an hour out
        for k in 0..24 {
            let f = k as f32 / 24.0;
            draw_rectangle(0.0, sh * (0.30 + 0.14 * f), sw, sh * 0.007, Color::new(0.25, 0.45, 0.5, 0.05 * (1.0 - (f - 0.5).abs() * 2.0)));
        }
        let line = &self.script.lines[&self.line];
        let spy = line.speaker == "spy";
        let side = (sh * 0.34).min(sw * 0.26).min(300.0);
        let y = sh * 0.44 - side;
        for (k, x) in [(false, sw * 0.5 - side * 1.25), (true, sw * 0.5 + side * 0.25)] {
            let on = k == spy;
            let r = Rect::new(x, y, side, side);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.10, 0.12, 1.0));
            let tint = if on { WHITE } else { Color::new(0.35, 0.35, 0.38, 1.0) };
            if k {
                show(FACE, r, tint);
            } else {
                // nobody has seen the Supervisor
                mid_text("?", r.x + r.w * 0.5, r.y + r.h * 0.72, side * 0.75, if on { CYAN } else { Color::new(0.16, 0.30, 0.33, 1.0) });
                for j in 0..(side / 6.0) as i32 {
                    draw_line(r.x, r.y + j as f32 * 6.0, r.x + r.w, r.y + j as f32 * 6.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
                }
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if on { 4.0 } else { 2.0 }, if on { GOLD } else { Color::new(0.4, 0.4, 0.36, 0.6) });
            mid_text(if k { "The Spy" } else { "The Supervisor" }, r.x + r.w * 0.5, r.y + r.h + 24.0, 22.0, if on { GOLD } else { DIM });
        }
        let w = (sw - 60.0).min(900.0);
        let x = (sw - w) * 0.5;
        let top = y + side + 52.0;
        let all = line.text.chars().count() as f32;
        let whole = self.said >= all;
        let rows = wrap_px(&line.text, w - 48.0, 24);
        panel(x, top, w, rows.len() as f32 * 29.0 + 34.0);
        let mut left = self.said as usize;
        for (k, l) in rows.iter().enumerate() {
            let part: String = l.chars().take(left).collect();
            left = left.saturating_sub(l.chars().count() + 1);
            draw_text(&part, x + 24.0, top + 34.0 + k as f32 * 29.0, 24.0, CREAM);
        }
        let mut ly = top + rows.len() as f32 * 29.0 + 50.0;
        let on = self.t > 0.2 && (self.key(KeyCode::Space) || self.key(KeyCode::Enter) || self.key(KeyCode::E));
        if self.key(KeyCode::Escape) {
            return self.start(game);
        }
        mid_text("Esc skips", sw * 0.5, sh - 16.0, 16.0, DIM);
        if !whole {
            if on || self.click() {
                self.said = all;
            }
            return Next::Stay;
        }
        let choices: Vec<String> = self.script.choices(&self.line, &self.used).into_iter().cloned().collect();
        let mut to = None;
        if line.end || choices.is_empty() {
            let r = Rect::new(sw * 0.5 - 130.0, ly, 260.0, 42.0);
            self.button(r, "Open your info pad", GOLD);
            if on || (self.click() && over(r)) {
                return self.start(game);
            }
        } else if choices.len() == 1 {
            mid_text("Click or press Space to go on", sw * 0.5, ly + 18.0, 18.0, if (self.t * 1.5).fract() < 0.7 { CREAM } else { DIM });
            if on || self.click() {
                to = Some(choices[0].clone());
            }
        } else {
            for (k, id) in choices.iter().enumerate() {
                let l = &self.script.lines[id];
                let words = wrap_px(&format!("{}. {}", k + 1, l.button.as_ref().unwrap_or(&l.text)), w - 40.0, 20);
                let r = Rect::new(x, ly, w, words.len() as f32 * 24.0 + 16.0);
                let hot = over(r);
                draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.16, 0.22, 0.2, 1.0) } else { Color::new(0.08, 0.12, 0.12, 1.0) });
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.35) });
                for (j, s) in words.iter().enumerate() {
                    draw_text(s, r.x + 18.0, r.y + 27.0 + j as f32 * 24.0, 20.0, if hot { GOLD } else { CREAM });
                }
                if (hot && self.click()) || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4][k.min(3)]) {
                    to = Some(id.clone());
                }
                ly += r.h + 8.0;
            }
        }
        if let Some(id) = to {
            game.cues.push("ui_click");
            self.used.push(id.clone());
            // (a reply picked in full has already been read)
            let read = choices.len() > 1 && self.script.lines[&id].button.is_none();
            self.said = if read { 1e6 } else { 0.0 };
            self.line = id;
            self.t = 0.0;
        }
        Next::Stay
    }

    fn start(&mut self, game: &mut Game) -> Next {
        game.cues.push("ui_click");
        // (the Spy has something to read first; his own toolbar, for the keys it names)
        if self.has_pad() {
            self.bar = load_bar();
            self.pad.afresh();
            self.go(Stage::Pad);
        } else {
            self.land(game);
        }
        Next::Stay
    }

    /// What he is to have in the testing room, before it opens*: "let me define my ammo numbers ... so i can test encountering one when i'm
    /// depleted vs when I'm fully stocked" (Jon, 27 Dec 2026).
    fn packs(&mut self, game: &mut Game) -> Next {
        use crate::sim::spy::test_room::{against, stock, Foes, PACK, PACK_MOST};
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.88));
        let (w, x) = (560.0f32.min(sw - 24.0), (sw - 560.0f32.min(sw - 24.0)) * 0.5);
        let mut y = (sh * 0.5 - 330.0).max(4.0);
        mid_text("Testing room: whom do you fight?", sw * 0.5, y + 28.0, 30.0, GOLD);
        y += 44.0;
        // (Jon, 28 Dec 2026: "give the option in the test to spawn a hunter, or the commando, or both")
        let third = (w - 20.0) / 3.0;
        for (k, (name, foes, key)) in [("[H] Hunter", Foes::Hunter, KeyCode::H), ("[C] Commando", Foes::Commando, KeyCode::C), ("[B] Both", Foes::Both, KeyCode::B)].into_iter().enumerate() {
            let r = Rect::new(x + k as f32 * (third + 10.0), y, third, 40.0);
            self.button(r, name, GOLD);
            if self.foes == foes {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 5.0, GOLD);
            }
            if (over(r) && self.click()) || self.key(key) {
                self.foes = foes;
                game.cues.push("ui_click");
            }
        }
        y += 48.0;
        mid_text(match self.foes {
            Foes::Hunter => "A hunter killer.",
            Foes::Commando => "A man who fights the way you do, with the pack you choose.",
            Foes::Both => "The hunter is after you alone. The commando attacks you and the hunter.",
        }, sw * 0.5, y + 14.0, 18.0, CREAM);
        y += 30.0;
        if self.foes != Foes::Commando {
            let half = (w - 10.0) * 0.5;
            for (k, name) in ["Older, weaker pulses", "As in missions"].into_iter().enumerate() {
                let r = Rect::new(x + k as f32 * (half + 10.0), y, half, 36.0);
                self.button(r, name, GOLD);
                if self.stronger == (k == 1) {
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 5.0, GOLD);
                }
                if over(r) && self.click() {
                    self.stronger = k == 1;
                    game.cues.push("ui_click");
                }
            }
        }
        y += 44.0;
        let half = (w - 10.0) * 0.5;
        for (k, name) in ["[S] Be the Spy", "[P] Be the Poacher"].into_iter().enumerate() {
            let r = Rect::new(x + k as f32 * (half + 10.0), y, half, 36.0);
            self.button(r, name, GOLD);
            if self.poacher == (k == 1) {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 5.0, GOLD);
            }
            if (over(r) && self.click()) || self.key([KeyCode::S, KeyCode::P][k]) {
                self.poacher = k == 1;
                game.cues.push("ui_click");
            }
        }
        y += 44.0;
        mid_text("What do you carry?", sw * 0.5, y + 14.0, 24.0, GOLD);
        y += 26.0;
        // (as after a hard fight, as the room had it at first, and all he can carry)
        let sets = [("[1] Depleted", [3, 6, 2, 1]), ("[2] Usual", PACK), ("[3] Fully stocked", PACK_MOST)];
        let each = (w - 20.0) / 3.0;
        for (k, (name, pack)) in sets.iter().enumerate() {
            let r = Rect::new(x + k as f32 * (each + 10.0), y, each, 40.0);
            self.button(r, name, GOLD);
            if (over(r) && self.click()) || self.key([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][k]) {
                self.pack = *pack;
                game.cues.push("ui_click");
            }
        }
        y += 52.0;
        for (k, name) in ["Revolver rounds", "Rifle rounds", "Arrows", "Bandages"].iter().enumerate() {
            let most = PACK_MOST[k];
            let n = self.pack[k];
            text(name, x, y + 17.0, 20.0, CREAM);
            let said = if k < 2 { format!("{n}   ({} loaded, {} spare)", n.min(GUNS[k].holds), n - n.min(GUNS[k].holds)) } else { n.to_string() };
            text(&said, x + 190.0, y + 17.0, 20.0, GOLD);
            let (less, more) = (Rect::new(x, y + 27.0, 36.0, 30.0), Rect::new(x + w - 36.0, y + 27.0, 36.0, 30.0));
            self.button(less, "-", GOLD);
            self.button(more, "+", GOLD);
            let bar = Rect::new(x + 50.0, y + 27.0, w - 100.0, 30.0);
            draw_rectangle(bar.x, bar.y + 9.0, bar.w, 12.0, Color::new(0.09, 0.13, 0.12, 1.0));
            draw_rectangle(bar.x, bar.y + 9.0, bar.w * n as f32 / most as f32, 12.0, GOLD);
            draw_rectangle(bar.x + bar.w * n as f32 / most as f32 - 4.0, bar.y + 3.0, 8.0, 24.0, CREAM);
            if self.click() && over(less) {
                self.pack[k] = n.saturating_sub(1);
            } else if self.click() && over(more) {
                self.pack[k] = (n + 1).min(most);
            } else if self.live && is_mouse_button_down(MouseButton::Left) && over(bar) {
                self.pack[k] = ((mouse_position().0 - bar.x) / bar.w * most as f32).round().clamp(0.0, most as f32) as u32;
            }
            y += 70.0;
        }
        let (back, go) = (Rect::new(x, y + 6.0, 160.0, 44.0), Rect::new(x + w - 300.0, y + 6.0, 300.0, 44.0));
        self.button(back, "[Esc] Back", CREAM);
        self.button(go, "[Enter] Open the room", GOLD);
        if (over(back) && self.click()) || self.key(KeyCode::Escape) {
            self.packing = false;
            game.cues.push("ui_click");
        } else if (over(go) && self.click()) || self.key(KeyCode::Enter) {
            self.packing = false;
            game.cues.push("ui_click");
            write_slot(PACK_SLOT, serde_json::to_string(&self.pack).unwrap_or_default().as_bytes());
            write_slot(FOES_SLOT, serde_json::to_string(&self.foes).unwrap_or_default().as_bytes());
            stock(self.pack);
            against(self.foes);
            write_slot(WHO_SLOT, if self.poacher { b"poacher" } else { b"spy" });
            crate::sim::spy::test_room::plays_poacher(self.poacher);
            self.sets_pulses(game);
            return Next::Room;
        }
        Next::Stay
    }

    fn button(&self, r: Rect, label: &str, col: Color) {
        let hot = over(r);
        draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.09, 0.13, 0.12, 1.0) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { col } else { Color::new(0.85, 0.75, 0.5, 0.45) });
        mid_text(label, r.x + r.w * 0.5, r.y + r.h * 0.5 + 7.0, 22.0, if hot { col } else { CREAM });
    }

    // ---------------------------------------------------------------- on the island

    fn play_frame(&mut self, game: &mut Game, dt: f32) -> Next {
        if self.calling.is_some() || self.pad.open {
            // (their own keys only)
        } else if self.mail.reading() {
            if self.key(KeyCode::Escape) || self.key(KeyCode::I) {
                self.close_mail(game);
            }
        } else if self.key(KeyCode::H) && self.has_pad() && self.talk.is_none() && game.world.spy.as_ref().map_or(false, |s| s.end.is_none()) {
            self.open_pad(game);
        } else if self.key(KeyCode::I) && self.mail.any() {
            self.open_mail(game);
        } else if self.key(KeyCode::Escape) && (self.map || self.craft || self.sextant.is_some()) {
            self.map = false;
            self.craft = false;
            self.sextant = None;
            game.cues.push("ui_close");
        } else if self.key(KeyCode::Escape) || self.key(KeyCode::P) {
            self.paused = !self.paused;
            game.cues.push(if self.paused { "ui_pause" } else { "ui_resume" });
        }
        self.talk_begins(&game.world);
        let in_air = game.world.spy.as_ref().and_then(|s| falling(s)).is_some_and(|f| f.t < FALLS);
        if self.key(KeyCode::M) && !self.stopped() && !in_air {
            self.map = !self.map;
            game.cues.push(if self.map { "ui_open" } else { "ui_close" });
        }
        if self.key(KeyCode::Tab) && !self.stopped() && !self.map && !in_air {
            self.craft = !self.craft;
            self.sextant = None;
            game.cues.push(if self.craft { "ui_open" } else { "ui_close" });
        }
        if self.key(KeyCode::T) && !self.stopped() && !self.map && !in_air {
            self.craft = false;
            if self.sextant.take().is_none() {
                match game.world.stars_out() {
                    Ok(()) => {
                        let f = |k: f32| 0.45 + 0.5 * (game.t * 13.7 + k).sin().abs();
                        self.sextant = Some(Sextant { off: [f(0.0), -f(2.1)], at: 0, miss: [0.0; 2], dial: 0.0 });
                        game.cues.push("sextant_adjust");
                    }
                    Err(why) => {
                        if let Some(s) = game.world.spy.as_mut() {
                            s.note(why);
                        }
                    }
                }
            }
        }
        if self.key(KeyCode::K) && !self.mail.reading() && !self.pad.open && self.calling.is_none() {
            self.keys = !self.keys;
            self.keys_t = -1e9;
        }
        self.keys_t += dt;
        if self.keys_t > 45.0 {
            self.keys = false;
        }
        self.room_keys(game);
        show_mouse(self.stopped() || self.map || self.craft || !self.live);
        let mut orders = if self.live && !self.stopped() && !in_air { self.orders(game, dt) } else { Orders { aim: !self.live && std::env::var("ISLA_AIMS").is_ok(), ..Default::default() } };
        self.lower(game, &mut orders);
        if game.world.would_radio(&orders) {
            self.calling = Some(0.0);
            game.cues.push("ui_open");
        }
        let was = game.world.spy.as_ref().map_or((0.0, 0, 0), |s| (s.aimed, s.shots, s.kit.arrows));
        let posed = POSED.with(|p| p.borrow().first().map(|s| (s.x, s.y)));
        if let Some(o) = self.posed.as_ref().and_then(|p| p.does) {
            orders = o;
        }
        if !self.stopped() && posed.is_none() && self.posed.as_ref().map_or(true, |p| p.does.is_some()) {
            self.step(game, &orders, dt);
            self.comes_down(game, dt);
        }
        // (his first shard: they come, and Mission Control has word of it; or one is dead)
        if let Some(wire) = crate::killer_ui::Wire::comes(&mut game.world) {
            if wire.is_scream() {
                self.screamed = game.world.spy.as_ref().map_or(0, |s| s.secured.len());
            }
            game.wire = Some(wire);
        }
        self.gave_up.1 += dt;
        self.played.1 += if self.stopped() { 0.0 } else { dt };
        if let Some(n) = game.world.spy.as_ref().map(|s| s.secured.len()).filter(|&n| n != self.played.0) {
            self.played = (n, 0.0);
        }
        if let Some(s) = game.world.spy.as_ref().filter(|s| s.aimed == 0.0 && was.0 > 0.25 && s.shots == was.1 && s.kit.arrows == was.2) {
            let why = if orders.lower || orders.bandage { "Shot cancelled" } else if s.hurt < 0.2 { "Hit: aim lost" } else if s.dodge_t > 0.0 || orders.sprint || s.swimming || s.reload_t > 0.0 { "Aim lost" } else { "Too soon: not fired" };
            self.gave_up = (why, 0.0);
        }
        self.look(game, dt);
        if let Some((p, me)) = self.posed.as_ref().zip(game.world.spy.as_ref()) {
            (game.cam.x, game.cam.y, game.cam.zoom) = (me.x + p.view.0, me.y + p.view.1, p.zoom);
        }
        if posed.is_some() {
            // (a sheet of poses: from right above)
            (game.cam.x, game.cam.y) = game.world.spy.as_ref().map_or((0.0, 0.0), |s| (s.x, s.y));
        }
        if !self.stopped() {
            if self.key(KeyCode::Enter) && self.tips.skip() {
                game.cues.push("ui_click");
            }
            if !in_air {
                game.cues.extend(self.tips.watch(&game.world, &self.bar, self.map, self.sextant.is_some(), self.map || self.craft, dt));
            }
        }
        // (a transmission waits until nothing else wants his eyes)
        let quiet = !self.stopped() && !in_air && game.wire.is_none() && self.played.1 > RECORDING_SHOWS && !self.map && !self.craft && self.sextant.is_none() && game.world.hunter_seen().is_none() && game.world.spy.as_ref().map_or(false, |s| s.bleeding <= 0.0 && !s.kit.asleep);
        if self.has_pad() && !self.stopped() && self.pad.watch(&game.world, quiet, dt) {
            game.cues.push("radio_call");
        }
        // (one thing at a time)
        let quiet_mail = quiet && !self.pad.card_up();
        if !self.stopped() && self.mail.watch(&game.world, &self.tips, &self.bar, quiet_mail, dt) {
            game.cues.push("radio_call");
        }
        let over_now = game.world.spy.as_ref().map_or(true, |s| s.end.is_some());
        if posed.is_some() {
            clear_background(Color::new(0.40, 0.50, 0.30, 1.0));
            POSED.with(|p| p.borrow().iter().for_each(|s| {
                GAIT.set(STANDS);
                draw_man(&game.world, s, &game.cam, game.t);
            }));
            return Next::Stay;
        }
        // (the Poacher's heavy blow shakes the view: only the picture, not where he aims)
        let was = (game.cam.x, game.cam.y);
        let jolt = game.world.spy.as_ref().and_then(|s| s.kit.blades.as_ref().map(|b| blow_shakes(b, s.kit.swung))).unwrap_or((0.0, 0.0));
        (game.cam.x, game.cam.y) = (was.0 + jolt.0, was.1 + jolt.1);
        self.draw_island(game);
        (game.cam.x, game.cam.y) = was;
        if self.map {
            self.draw_map(game);
        } else {
            self.draw_hud(game);
            if !self.stopped() {
                self.draw_run(&game.world);
            }
            self.draw_room();
            self.draw_heard(game);
            if self.craft && !self.stopped() {
                self.craft_menu(game);
            }
            self.sight_stars(game);
            if !self.stopped() && !over_now {
                let below = self.draw_mail_card(quiet_mail).max(self.draw_pad_card(quiet));
                self.draw_tip(game, if game.wire.is_some() { below.max(WIRE_TOP + crate::killer_ui::WIRE_HIGH) } else { below });
                self.cry_smoke(game);
            }
        }
        if let Some(q) = game.wire.as_mut().filter(|_| !over_now) {
            q.draw(&mut game.world, WIRE_TOP, if self.stopped() { 0.0 } else { dt });
        }
        game.wire = game.wire.take().filter(|q| !q.over());
        self.kept += dt;
        if (self.kept > KEEP_EVERY && !self.stopped() || page_leaving()) && !over_now {
            self.kept = 0.0;
            self.keep(game);
        }
        if self.mail.reading() {
            self.mail_page(game);
            return Next::Stay;
        }
        if self.pad.open {
            if self.pad_page(game, dt, if self.paused { "Back  [Esc]" } else { "Close and resume  [Esc]" }) {
                self.pad.open = false;
                game.cues.push("ui_close");
            }
            return Next::Stay;
        }
        if let Some(t) = self.calling {
            self.calling = Some(t + dt);
            self.ask_extract(game, t);
            return Next::Stay;
        }
        if !over_now {
            self.draw_talk(game, dt);
        }
        if self.paused && !over_now {
            return self.pause_menu(game);
        }
        if over_now {
            self.forget();
            self.map = false;
            self.craft = false;
            self.sextant = None;
            let won = game.world.spy.as_ref().map_or(false, |s| s.end == Some(End::Extracted));
            game.cues.push(if won { "music_victory" } else { "music_lost" });
            self.report = None;
            self.go(Stage::Over);
        }
        Next::Stay
    }

    /// The question before the radio call goes out. (Jon's words.)
    fn ask_extract(&mut self, game: &mut Game, t: f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (430.0f32.min(sw - 16.0), 206.0);
        let y = sh * 0.5 - h * 0.5 - 30.0;
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.45));
        panel(sw * 0.5 - w * 0.5, y, w, h);
        draw_rectangle_lines(sw * 0.5 - w * 0.5, y, w, h, 3.0, GOLD);
        mid_text("Are you sure you want to extract?", sw * 0.5, y + 36.0, 25.0, GOLD);
        mid_text("Make sure you know where you are.", sw * 0.5, y + 64.0, 21.0, CREAM);
        // (not by the click that brought it up, nor by one meant for something else)
        let pick = self.pick(y + 88.0, &["Not yet (Esc)", "Call for extraction (Enter)"], &[KeyCode::Escape, KeyCode::Enter]);
        if let Some(k) = pick.filter(|_| t > 0.3) {
            self.calling = None;
            game.cues.push("ui_click");
            if k == 1 {
                self.step(game, &Orders { scan: true, ..Default::default() }, 1.0 / 60.0);
            }
        }
    }

    /// The game stands still: paused, while he reads a transmission, or while he is asked whether to call for the lift.
    fn stopped(&self) -> bool {
        self.paused || self.mail.reading() || self.pad.open || self.calling.is_some() || self.talk.is_some()
    }

    /// Changing weapon, or opening a screen, while the right button is down lowers the gun: nothing is fired, and the new
    /// weapon doesn't start winding up until the button is pressed again.
    fn lower(&mut self, game: &Game, o: &mut Orders) {
        let Some(s) = &game.world.spy else { return };
        let busy = self.stopped() || self.map || self.craft || self.sextant.is_some();
        let held = self.live && is_mouse_button_down(MouseButton::Right);
        if busy || ((s.aiming || s.fan_t > 0.0) && o.tool.map_or(false, |t| t != s.tool)) {
            self.lowered = true;
        }
        if self.lowered {
            o.aim = false;
            o.lower = true;
            self.lowered = busy || held;
        }
    }

    fn orders(&mut self, game: &Game, dt: f32) -> Orders {
        let mut o = Orders::default();
        let down = |a: KeyCode, b: KeyCode| (is_key_down(a) || is_key_down(b)) as i32 as f32;
        o.go = (down(KeyCode::D, KeyCode::Right) - down(KeyCode::A, KeyCode::Left), down(KeyCode::S, KeyCode::Down) - down(KeyCode::W, KeyCode::Up));
        o.sprint = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        o.dodge = is_key_pressed(KeyCode::Space);
        o.crouch = is_key_pressed(KeyCode::C);
        o.prone = is_key_pressed(KeyCode::Z);
        self.pointed = None;
        if self.map {
            self.l_t = None;
            return o; // (his eyes are on the map)
        }
        // E does one thing at a tap and another when held
        let mut tap = |t: &mut Option<f32>, k: KeyCode| {
            if is_key_pressed(k) {
                *t = Some(0.0);
            }
            let Some(d) = *t else { return (false, false) };
            if !is_key_down(k) {
                *t = None;
                return (true, false);
            }
            *t = Some(d + dt);
            if d + dt > HELD {
                *t = None;
                return (false, true);
            }
            (false, false)
        };
        // (E waits to see which it is only at a door he could make stronger)
        let prompt = game.world.spy_prompt();
        let braces = prompt.as_ref().map_or(false, |p| p.contains("Hold [E]"));
        // (nor, with the Poacher, when there is nothing at hand for it: then it marks the animal he points at, or, held, lets his quarry be)
        let hunts = prompt.is_none() && !self.craft && self.sextant.is_none() && game.world.spy.as_ref().map_or(false, |s| s.bag().is_some() && !s.kit.asleep);
        if hunts {
            let (mx, my) = mouse_position();
            let at = game.cam.to_world(mx, my);
            self.pointed = game.world.pointed_at(at.x, at.y);
        }
        if self.e_t.is_some() || braces || hunts {
            (o.interact, o.hold) = tap(&mut self.e_t, KeyCode::E);
            if hunts {
                // (a slow press still marks, if there is nothing to let be)
                let after = game.world.spy.as_ref().and_then(|s| s.bag()).map_or(false, |b| b.quarry.is_some());
                o.unmark = o.hold && after;
                o.mark = self.pointed.filter(|_| o.interact || (o.hold && !after));
                (o.interact, o.hold) = (false, false);
            }
        } else {
            o.interact = is_key_pressed(KeyCode::E);
        }
        // (Q and G are for meat and snares with the Poacher, who has no scanner)
        if game.world.spy.as_ref().map_or(false, |s| s.bag().is_some()) {
            o.throw = is_key_pressed(KeyCode::Q);
            o.snare = is_key_pressed(KeyCode::G);
        } else {
            o.scan = is_key_pressed(KeyCode::Q);
        }
        // (F likewise, at a campfire: tapped it puts it out, held it sets the brush alight)
        let douses = game.world.spy_prompt().map_or(false, |p| p.contains("Hold [F]"));
        if is_key_pressed(KeyCode::F) && douses {
            self.f_t = Some(0.0);
        } else {
            o.take_apart = is_key_pressed(KeyCode::F);
        }
        if let Some(d) = self.f_t {
            let held = d > HELD;
            (o.torch, o.take_apart) = if is_key_down(KeyCode::F) { (held, false) } else { (false, !held) };
            self.f_t = is_key_down(KeyCode::F).then_some(d + dt);
        }
        // (L is let go for the lamp, and held for as long as he winds it)
        if is_key_pressed(KeyCode::L) {
            self.l_t = Some(0.0);
        }
        if let Some(d) = self.l_t {
            let held = d > HELD;
            (o.wind, o.lamp) = if is_key_down(KeyCode::L) { (held, false) } else { (false, !held) };
            self.l_t = is_key_down(KeyCode::L).then_some(d + dt);
        }
        o.bag = is_key_pressed(KeyCode::B);
        o.reload = is_key_pressed(KeyCode::R);
        for (k, _) in DIGITS.iter().enumerate().filter(|d| is_key_pressed(*d.1)) {
            match self.bar[k] {
                Slot::Hold(t) => o.tool = game.world.spy.as_ref().map(|s| s.tool.press(t)),
                Slot::Bandage => o.bandage = true,
                Slot::Food => o.eat = true,
                Slot::Water => o.drink = true,
                Slot::Snare => o.snare = true,
                Slot::Meat => o.throw = true,
                Slot::Lamp => o.lamp = true,
            }
        }
        // (the guns of dead commandos have their own two places)
        if let Some(p) = game.world.spy.as_ref().and_then(|s| s.plot()) {
            for (k, t) in [(KeyCode::Key9, Tool::Revolver), (KeyCode::Key0, Tool::Rifle)].into_iter().enumerate().filter(|q| p.owns[q.0]).map(|q| q.1) {
                if is_key_pressed(k) {
                    o.tool = game.world.spy.as_ref().map(|s| s.tool.press(t));
                }
            }
        }
        if self.craft || self.sextant.is_some() {
            return o; // (the mouse is busy)
        }
        let (mx, my) = mouse_position();
        let w = game.cam.to_world(mx, my);
        o.look = Some((w.x, w.y));
        o.aim = is_mouse_button_down(MouseButton::Right);
        o.fire = is_mouse_button_pressed(MouseButton::Left);
        o.machete = is_mouse_button_pressed(MouseButton::Middle) || is_key_pressed(KeyCode::V);
        // (the Poacher strikes at once, and goes over into the kata if it is held)
        if o.machete {
            self.v_t = Some(0.0);
        }
        if let Some(d) = self.v_t.filter(|_| is_key_down(KeyCode::V) || is_mouse_button_down(MouseButton::Middle)) {
            o.kata = d > HELD;
            self.v_t = (d <= HELD).then_some(d + dt);
        } else {
            self.v_t = None;
        }
        o
    }

    fn step(&mut self, game: &mut Game, orders: &Orders, dt: f32) {
        let world = &mut game.world;
        let dt = dt.min(DT);
        // (asleep, the hours fly, as fast as the computer can keep up with)
        let began = crate::clock::Instant::now();
        with_cores(|| world.spy_frame(orders, dt, || began.elapsed().as_secs_f32() < 0.03));
        self.track.sim = began.elapsed().as_secs_f32() * 1000.0;
        let (slain, struck) = game.world.spy.as_mut().map_or(Default::default(), |s| (std::mem::take(&mut s.slain), std::mem::take(&mut s.struck)));
        self.journey.watch(&game.world, slain, struck, dt);
        game.art.update(&game.world, dt);
    }

    /// His parachute, a moment on.
    fn comes_down(&self, game: &mut Game, dt: f32) {
        // (a picture stays at the moment asked for)
        let Some(s) = game.world.spy.as_mut().filter(|_| self.live) else { return };
        let Some(mut f) = falling(s).filter(|f| f.t < FALLS + UNBUCKLES) else { return };
        let was = f.t;
        // (the first frames on a new island can be long ones)
        f.t += dt.min(0.05);
        if was < FALLS && f.t >= FALLS {
            s.cue("parachute_land", 0.6);
        }
        if f.t >= FALLS && (s.moving || s.aiming || s.dodge_t > 0.0 || s.hurt < 1.0 || s.stance != Stance::Standing || s.kit.swung < SWUNG || dist(s.x, s.y, f.at.0, f.at.1) > 3.0) {
            f.t = FALLS + UNBUCKLES;
        }
        FALL.set(Some(f));
    }

    /// The camera keeps by him, leaning the way he looks.
    fn look(&mut self, game: &mut Game, dt: f32) {
        let world_sight = game.world.spy_sight();
        let Some(s) = &game.world.spy else { return };
        let cam = &mut game.cam;
        if self.live && !self.map && !self.stopped() {
            let wheel = mouse_wheel().1;
            if wheel != 0.0 {
                cam.target_zoom = (cam.target_zoom * 1.1f32.powf(wheel.signum())).clamp(ZOOMS.0, ZOOMS.1);
            }
        }
        let zoom = if s.glassing() || s.kit.aloft() { cam.target_zoom.min(0.95) * if s.glassing() { 0.85 } else { 1.0 } } else { cam.target_zoom };
        cam.zoom += (zoom - cam.zoom) * (10.0 * dt).min(1.0);
        let lean = if s.glassing() { world_sight * 0.55 } else if s.aiming || s.kit.aloft() { 200.0 } else { 80.0 };
        // (no further than the mouse is from the middle of the picture: with the mouse close by him the view keeps still)
        let (mx, my) = mouse_position();
        let off = (mx - screen_width() * 0.5).hypot(my - screen_height() * 0.5) / (screen_height() * 0.38);
        let lean = if self.live && !self.map && !self.craft { lean * off.min(1.0) } else { lean };
        let (x, y) = (s.x + s.aim.cos() * lean, s.y + s.aim.sin() * lean);
        let k = (5.0 * dt).min(1.0);
        cam.x += (x - cam.x) * k;
        cam.y += (y - cam.y) * k;
    }

    fn draw_island(&mut self, game: &mut Game) {
        let g = &mut *game;
        g.view.phone = false;
        draw_world(&g.world, &g.art, &g.cam, &g.view, g.t);
        let Some(s) = &g.world.spy else { return };
        if s.end.is_none() {
            draw_smoke(&g.world, s, &g.cam, g.t);
            shade(&g.world, &g.cam, s, g.t);
            crate::killer_ui::draw_views(&g.world, &g.cam);
            crate::killer_ui::draw_lights(&g.world, &g.cam, g.t);
            crate::render::draw_portal_light(&g.world, &g.art, &g.cam, g.t);
            sparkle(&g.world, &g.cam, s, g.t);
            quarry_ui::draw_quarry(&g.world, &g.cam, s, g.t);
            poach_ui::draw_eggs(&g.world, &g.cam, s, g.t);
            betray_ui::draw_fence_light(&g.world, &g.cam, s, g.t);
            crate::render::draw_recalled(&g.world, &g.cam, g.t);
            crate::killer_ui::draw_signs(&g.world, &g.cam, g.t);
            draw_fall(&g.world, s, &g.cam);
        }
        draw_tracers(s.tracers.iter().chain(g.world.rival().into_iter().flat_map(|r| &r.tracers)), &g.cam);
        self.commando_circles(&g.world, &g.cam);
        self.focus(g);
        self.first_shard(g);
        let at = g.cam.to_screen(s.x, s.y);
        let z = g.cam.zoom;
        // something moving where he can't see it: ripples at the edge of what he can, that never say what it is
        for &(a, k) in &s.sensed {
            let deg = a.to_degrees();
            for j in 0..3 {
                let f = ((g.t * 1.6 + j as f32 / 3.0) % 1.0) as f32;
                draw_arc(at.x, at.y, 20, (NEAR + 10.0 + 16.0 * f) * z, deg - 16.0, 2.0, 32.0, Color::new(0.85, 0.95, 1.0, 0.5 * k * (1.0 - f)));
            }
        }
        // a blow on its way
        for &(id, t, _) in &s.strikes {
            if let Some(c) = g.world.get(id) {
                let a = (s.y - c.y).atan2(s.x - c.x);
                draw_arc(at.x, at.y, 20, (NEAR - 6.0) * z, a.to_degrees() + 180.0 - 28.0, 4.0, 56.0, Color::new(1.0, 0.35, 0.2, (0.35 + t * 1.6).min(1.0)));
            }
        }
        if s.dodged < 0.9 {
            mid_text("DODGED", at.x, at.y - (40.0 + 26.0 * s.dodged) * z, 24.0, Color::new(0.6, 1.0, 0.8, 1.0 - s.dodged / 0.9));
        }
        if let Some((x, y, t)) = s.jolted {
            let p = g.cam.to_screen(x, y);
            mid_text("INTERRUPTED", p.x, p.y - (40.0 + 26.0 * t) * z, 22.0, Color::new(0.6, 1.0, 0.8, 1.0 - t / 0.9));
        }
        if s.crit.2 < 0.9 {
            let p = g.cam.to_screen(s.crit.0, s.crit.1);
            mid_text("CRITICAL", p.x, p.y - (24.0 + 26.0 * s.crit.2) * z, 24.0, Color::new(1.0, 0.82, 0.35, 1.0 - s.crit.2 / 0.9));
        }
        if s.kit.asleep {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.01, 0.03, 0.82));
            // (all is dark but him, and the clock runs)
            let p = g.cam.to_screen(s.x, s.y);
            draw_bed(p.x, p.y, z, self.t, false, s.kit.blades.is_some());
            let y = screen_height() * 0.24;
            let stirs = s.kit.stir.on();
            let smoke = s.kit.stir.smoke();
            if smoke {
                mid_text("While half asleep, you start to smell smoke...", screen_width() * 0.5, y, (screen_width() / 24.0).min(32.0), CREAM);
            } else if stirs {
                mid_text("As you sleep, you are blearily aware of a noise nearby...", screen_width() * 0.5, y, (screen_width() / 27.0).min(32.0), CREAM);
            } else {
                mid_text("Asleep", screen_width() * 0.5, y, 40.0, CREAM);
            }
            mid_text(&clock_text(g.world.time_of_day()), screen_width() * 0.5, y + 40.0, 36.0, GOLD);
            mid_text(&if smoke { "[E] Wake up fully      [B] Sleep on".into() } else if stirs { "[B] Sleep on, and let the hours fly.  Move to wake.".into() } else { format!("{:.1} hours to go. Move to wake.", s.kit.owed) }, screen_width() * 0.5, y + 68.0, 22.0, CREAM);
        }
        // (his eyes falling shut)
        let nod = s.nodding(g.world.time);
        if nod > 0.0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.01, 0.97 * nod));
        }
        // (smoke in his eyes)
        let air = s.kit.air.here;
        if air > smoke::HAZE && !s.kit.asleep {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.30, 0.29, 0.28, 0.45 * (air - smoke::HAZE)));
            if air >= smoke::CHOKES && (g.t * 3.0).fract() < 0.6 {
                mid_text("SUFFOCATING", at.x, at.y - 40.0 * z, 24.0, RED);
            }
        }
        if s.hurt < 0.6 {
            let a = 0.4 * (1.0 - s.hurt / 0.6);
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.7, 0.05, 0.03, a));
        }
    }

    // ---------------------------------------------------------------- the edges of the screen

    fn draw_hud(&self, game: &Game) {
        let w = &game.world;
        let Some(s) = &w.spy else { return };
        let (sw, sh) = (screen_width(), screen_height());
        // health, and how he is doing for food, water and sleep
        let k = &s.kit;
        let (x, y) = (14.0, sh - 146.0);
        panel(x, y, 290.0, 132.0);
        let (at, tint) = (Rect::new(x + 8.0, y + 8.0, 82.0, 82.0), if s.hurt < 0.3 { Color::new(1.0, 0.5, 0.45, 1.0) } else { WHITE });
        if k.blades.is_some() {
            poacher(|c| draw_texture_ex(&c.face, at.x, at.y, tint, DrawTextureParams { dest_size: Some(vec2(at.w, at.h)), ..Default::default() }));
        } else {
            show(FACE, at, tint);
        }
        let bx = x + 102.0;
        gauge(bx, y + 14.0, 174.0, 16.0, s.health / HEALTH, if s.health < 30.0 { RED } else { Color::new(0.45, 0.78, 0.42, 1.0) });
        text(&format!("{:.0}", s.health.max(0.0).ceil()), bx + 6.0, y + 27.0, 17.0, WHITE);
        gauge(bx, y + 36.0, 174.0, 8.0, s.stamina / (s.breath() * k.snug.lifts(kit::FRESH_WIND)), Color::new(0.85, 0.75, 0.35, 1.0));
        let stance = if k.up.is_some() { "Up a tree" } else if s.swimming { "Swimming" } else if s.sprinting { "Sprinting" } else { match s.stance { Stance::Standing => "Standing", Stance::Crouched => "Crouched", Stance::Prone => "Prone" } };
        let climb = GAIT.get().climb;
        let stance = if s.moving && climb > 0.06 && k.up.is_none() { format!("{stance}, uphill") } else { stance.to_string() };
        // (the plain ones are on the signs above)
        if !k.asleep && !["Standing", "Crouched", "Prone"].contains(&stance.as_str()) {
            text(&stance, bx, y + 65.0, 18.0, CREAM);
        }
        let blink = (self.t * 3.0).fract() < 0.6;
        if s.bleeding > 0.0 {
            text("BLEEDING", bx, y + 86.0, 18.0, if blink { RED } else { DIM });
        } else if k.burn >= 0.05 {
            text("BURNT", bx, y + 86.0, 18.0, Color::new(1.0, 0.6, 0.25, 1.0));
        } else if k.ill > 0.0 {
            text("ILL", bx, y + 86.0, 18.0, Color::new(0.7, 0.8, 0.35, 1.0));
        }
        let wants = k.wants();
        if s.bleeding <= 0.0 && k.ill <= 0.0 && k.burn < 0.05 {
            let worst: Vec<&str> = ["STARVING", "PARCHED", "WORN OUT"].into_iter().zip(wants).filter(|q| q.1 > 0.0).map(|q| q.0).collect();
            text(&worst.join(" "), bx, y + 86.0, if worst.len() > 2 { 13.0 } else { 17.0 }, if blink { RED } else { DIM });
            let time = |t: f32| format!("{}:{:02}", (t / crate::sleep::HOUR) as i32, (t / crate::sleep::HOUR * 60.0) as i32 % 60);
            if !worst.is_empty() {
            } else if k.snug.left > 0.0 {
                text(&format!("Well rested {}", time(k.snug.left)), bx, y + 86.0, 17.0, Color::new(0.55, 0.85, 0.5, 1.0));
            } else if k.snug.now && k.snug.rest > 5.0 {
                text(&format!("By the fire {}/3:00", time(k.snug.rest)), bx, y + 86.0, 17.0, Color::new(0.95, 0.72, 0.4, 1.0));
            }
        }
        for (j, (name, f, col)) in [("Food", k.food, Color::new(0.82, 0.58, 0.32, 1.0)), ("Water", k.wet, Color::new(0.38, 0.66, 0.86, 1.0)), ("Rest", 1.0 - k.owed / kit::OWES, Color::new(0.68, 0.60, 0.84, 1.0))].into_iter().enumerate() {
            let gx = x + 12.0 + j as f32 * 91.0;
            text(name, gx, y + 108.0, 16.0, if wants[j] > 0.0 { if blink { RED } else { DIM } } else { CREAM });
            gauge(gx, y + 114.0, 82.0, 8.0, f, col);
        }
        let y = y - SIGNS_H - 8.0;
        self.signs(w, s, x, y);
        // his pack
        let mut lines = vec![format!("Sticks {}/{}   Flint {}/{}", k.twigs, k.most(Find::Twig), k.stones, k.most(Find::Stone)), format!("River Reeds {}/{}", k.herbs, k.most(Find::Herb))];
        if k.bow || k.arrows > 0 {
            lines.push(format!("Arrows {}/{}", k.arrows, k.most(Find::Arrow)));
        }
        if let Some(g) = &k.bag {
            lines.push(format!("Snares {}/{}   Raw meat {}/{}", g.snares, crate::sim::spy::poach::MOST_SNARES, k.raw, crate::sim::spy::poach::MOST_RAW));
        } else if k.raw > 0 {
            lines.push(format!("Raw meat {} (food {}/{})", k.raw, k.raw + k.rations, kit::MOST_FOOD));
        }
        lines.push(format!("Lamp {:.0}%{}{}", k.lamp * 100.0, if k.lamp_on { " on" } else { "" }, if k.spare > 0 { format!("   Batteries {}", k.spare) } else { String::new() }));
        let ph = lines.len() as f32 * 20.0 + 14.0;
        panel(x, y - ph - 8.0, 222.0, ph);
        for (j, l) in lines.iter().enumerate() {
            text(l, x + 12.0, y - ph + 12.0 + j as f32 * 20.0, 17.0, CREAM);
        }
        // his toolbar
        let slots = self.slots();
        let y0 = slots[0].y;
        for (j, r) in slots.iter().enumerate() {
            let what = self.bar[j];
            let on = matches!(what, Slot::Hold(t) if s.tool.has(t));
            panel(r.x, r.y, r.w, r.h);
            if on || self.lifted == Some(j) {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0, if on { GOLD } else { CYAN });
            }
            let pic = Rect::new(r.x + 8.0, r.y + 10.0, r.w - 16.0, 38.0);
            let c = vec2(r.x + r.w * 0.5, r.y + 28.0);
            let linen = Color::new(0.90, 0.87, 0.79, 1.0);
            let label = match what {
                Slot::Hold(Tool::Revolver) => {
                    show(TOOLS[0], pic, WHITE);
                    format!("{} / {}", s.loaded[0], s.spare[0])
                }
                Slot::Hold(Tool::Rifle) => {
                    show(TOOLS[1], pic, WHITE);
                    format!("{} / {}", s.loaded[1], s.spare[1])
                }
                Slot::Hold(Tool::Scanner | Tool::Both) => {
                    show(TOOLS[2], pic, WHITE);
                    "Scanner".into()
                }
                Slot::Hold(Tool::Bow) => {
                    // (leaning, so that it fills its place)
                    let (h, tint) = (60.0, if k.bow { WHITE } else { Color::new(0.55, 0.55, 0.55, 0.7) });
                    let w = h * BOW.w / BOW.h;
                    draw_texture_ex(&bow_sheet(), c.x - w * 0.5, c.y - h * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(BOW), rotation: 0.9, ..Default::default() });
                    if k.bow { format!("x {}", k.arrows) } else { "No bow".into() }
                }
                Slot::Hold(Tool::Binoculars) => {
                    let dark = Color::new(0.24, 0.27, 0.25, 1.0);
                    for d in [-1.0, 1.0] {
                        draw_rectangle(c.x + d * 10.0 - 6.0, c.y - 15.0, 12.0, 14.0, dark);
                        draw_rectangle(c.x + d * 11.0 - 8.5, c.y - 3.0, 17.0, 16.0, dark);
                        draw_rectangle(c.x + d * 11.0 - 8.5, c.y + 11.0, 17.0, 4.0, Color::new(0.45, 0.72, 0.80, 1.0));
                    }
                    draw_rectangle(c.x - 4.0, c.y - 8.0, 8.0, 8.0, Color::new(0.38, 0.42, 0.38, 1.0));
                    "Glasses".into()
                }
                Slot::Bandage => {
                    draw_circle(c.x, c.y, 16.0, linen);
                    draw_circle(c.x, c.y, 6.0, Color::new(0.62, 0.58, 0.50, 1.0));
                    draw_rectangle(c.x, c.y + 10.0, 24.0, 6.0, linen);
                    format!("x {}", s.bandages)
                }
                Slot::Food => {
                    draw_rectangle(c.x - 15.0, c.y - 12.0, 30.0, 26.0, Color::new(0.46, 0.50, 0.36, 1.0));
                    draw_rectangle(c.x - 15.0, c.y - 12.0, 30.0, 5.0, Color::new(0.68, 0.70, 0.62, 1.0));
                    draw_rectangle(c.x - 9.0, c.y - 2.0, 18.0, 9.0, linen);
                    format!("{} / {}", k.rations, kit::MOST_FOOD)
                }
                Slot::Water => {
                    draw_rectangle(c.x - 5.0, c.y - 18.0, 10.0, 7.0, Color::new(0.68, 0.70, 0.72, 1.0));
                    draw_rectangle(c.x - 12.0, c.y - 12.0, 24.0, 28.0, Color::new(0.33, 0.42, 0.47, 1.0));
                    let h = 24.0 * k.flask as f32 / kit::FLASK as f32;
                    draw_rectangle(c.x - 9.0, c.y + 14.0 - h, 18.0, h, if k.dirty { Color::new(0.55, 0.52, 0.30, 1.0) } else { Color::new(0.40, 0.72, 0.92, 1.0) });
                    format!("{}/{}{}", k.flask, kit::FLASK, if k.dirty { " dirty" } else { "" })
                }
                Slot::Snare | Slot::Meat | Slot::Lamp => self.his_slot(s, what, c),
            };
            text(&(j + 1).to_string(), r.x + 5.0, r.y + 14.0, 16.0, DIM);
            mid_text(&label, r.x + r.w * 0.5, r.y + r.h - 7.0, 15.0, if on { GOLD } else { CREAM });
        }
        self.taken_guns(s);
        // busy hands
        let mid = slots[3].x + slots[3].w + 3.0;
        let cooking = k.fires.iter().find(|f| f.cook > 0.0 && dist(f.x, f.y, s.x, s.y) < kit::FIRE_NEAR);
        let busy = if k.winding { Some(("Winding the lamp", k.lamp)) } else if let Some(j) = k.job { Some((j.name(), 1.0 - j.left / j.total)) } else if s.reload_t > 0.0 { Some(("Reloading", 1.0 - s.reload_t / 3.0)) } else if s.bandage_t > 0.0 { Some(("Bandaging", 1.0 - s.bandage_t / 3.0)) } else if s.scan_t > 0.0 { Some(("Scanning", 1.0 - s.scan_t / SCAN_SECS)) } else if let Some(f) = cooking { Some((if k.raw > 0 { "Cooking" } else { "Boiling" }, 1.0 - f.cook / kit::COOK_SECS)) } else { None };
        if let Some((what, f)) = busy {
            gauge(mid - 90.0, y0 - 28.0, 180.0, 12.0, f, CYAN);
            mid_text(what, mid, y0 - 34.0, 18.0, CREAM);
        } else if let Some(p) = w.spy_prompt().filter(|_| !k.asleep) {
            let m = measure_text(&p, None, 20, 1.0);
            draw_rectangle(mid - m.width * 0.5 - 10.0, y0 - 44.0, m.width + 20.0, 28.0, Color::new(0.05, 0.08, 0.08, 0.8));
            mid_text(&p, mid, y0 - 24.0, 20.0, GOLD);
        } else if let Some((p, lit)) = quarry_ui::words(w, s, self.pointed).filter(|_| !k.asleep) {
            let m = measure_text(&p, None, 20, 1.0);
            draw_rectangle(mid - m.width * 0.5 - 10.0, y0 - 44.0, m.width + 20.0, 28.0, Color::new(0.05, 0.08, 0.08, if lit { 0.8 } else { 0.55 }));
            mid_text(&p, mid, y0 - 24.0, 20.0, if lit { GOLD } else { CREAM });
        }
        // what he has just noticed (under the message across the top and what was on the shard, while they show)
        let top = if game.wire.is_some() { WIRE_TOP + crate::killer_ui::WIRE_HIGH + 8.0 } else { 12.0 };
        let under = (top + self.recording_rows().map_or(0.0, |r| 44.0 + r.len() as f32 * 23.0) + 30.0).max(74.0);
        for (k, (n, age)) in s.notes.iter().rev().enumerate() {
            let a = (7.0 - age).clamp(0.0, 1.0);
            let m = measure_text(n, None, 20, 1.0);
            let y = under + k as f32 * 30.0;
            draw_rectangle(sw * 0.5 - m.width * 0.5 - 12.0, y - 20.0, m.width + 24.0, 28.0, Color::new(0.04, 0.07, 0.07, 0.75 * a));
            mid_text(n, sw * 0.5, y, 20.0, Color::new(CREAM.r, CREAM.g, CREAM.b, a));
        }
        // the time of day
        let clock = format!("Day {}  {}", w.day(), clock_text(w.time_of_day()));
        let m = measure_text(&clock, None, 20, 1.0);
        panel(14.0, 12.0, m.width + 24.0, 32.0);
        text(&clock, 26.0, 34.0, 20.0, CREAM);
        // the shards he has, and those still to find; or the Poacher's eggs
        let px = 14.0 + m.width + 24.0 + 8.0;
        let his = s.tale().is_some();
        if his {
            self.draw_haul(w, s, px);
        } else {
            panel(px, 12.0, SHARDS as f32 * 20.0 + 14.0, 32.0);
        }
        for j in 0..if his { 0 } else { SHARDS } {
            let c = vec2(px + 17.0 + j as f32 * 20.0, 28.0);
            let q = [vec2(c.x, c.y - 10.0), vec2(c.x + 6.0, c.y), vec2(c.x, c.y + 10.0), vec2(c.x - 6.0, c.y)];
            if j < s.secured.len() {
                draw_triangle(q[0], q[1], q[3], Color::from_rgba(150, 240, 250, 255));
                draw_triangle(q[3], q[1], q[2], Color::from_rgba(70, 180, 205, 255));
            } else {
                for e in 0..4 {
                    draw_line(q[e].x, q[e].y, q[(e + 1) % 4].x, q[(e + 1) % 4].y, 1.5, Color::new(0.38, 0.88, 0.92, 0.45));
                }
            }
        }
        self.recording(top);
        if !his {
            scanner(game, s, sw - 14.0, sh - 14.0);
        }
        if self.keys {
            let mut help = vec![
                "WASD  move        Mouse  look", "Shift  sprint", "Space  dodge, with smoke if ready", "C  crouch         Z  lie down", "Left click  use, fire", "Right click  aim, look far", "  rifle, bow: hold 2 s, let go", "  revolver: hold, fan all", "Middle click or V  machete", "R  reload         1-8 tools", "1 and 4  revolver and scanner", "  together; again: put away", "Q  scan, radio", "E  use, open     hold E  brace door", "F  take apart, put out", "Tab  make things  M  map",
                "L  headlamp   hold L  wind it", "B  sleep", "T  find yourself by the stars", "P  pause, toolbar, save", "Enter  skip a tip", "K  hide this list X  sound",
            ];
            if self.has_pad() {
                help.push("H  Dr Yang's pad (pauses)");
            }
            if his {
                for l in &mut help {
                    *l = match *l {
                        "Space  dodge, with smoke if ready" => "Space  dodge, drops a snare",
                        "Left click  use, fire" => "Left click  loose an arrow",
                        "  rifle, bow: hold 2 s, let go" => "  bow: hold 2 s, let go",
                        "  revolver: hold, fan all" => "V twice more  a heavy blow",
                        "Middle click or V  machete" => "Middle click or V  machete",
                        "R  reload         1-8 tools" => "hold V  kata      1-8 tools",
                        "1 and 4  revolver and scanner" => "Q  throw meat to the mouse",
                        "  together; again: put away" => "G  set a snare",
                        "Q  scan, radio" => "E  take an egg",
                        "L  headlamp   hold L  wind it" => "L  flashlight  hold L  wind it",
                        l => l,
                    };
                }
            }
            if s.plot().map_or(false, |p| p.owns != [false; 2]) {
                help.push("9 and 0  taken guns   R  reload");
            }
            if self.mail.any() {
                help.push("I  transmissions (pauses)");
            }
            panel(14.0, 54.0, 300.0, help.len() as f32 * 19.0 + 14.0);
            for (k, l) in help.iter().enumerate() {
                text(l, 26.0, 76.0 + k as f32 * 19.0, 17.0, CREAM);
            }
        } else {
            self.keys_now(w, s, if game.wire.is_some() { top } else { if self.room.is_some() { 200.0 } else { 54.0 } }, y - ph - 8.0);
        }
        // the sights
        let posed = self.posed.as_ref().and_then(|p| p.sights).map(|q| game.cam.to_screen(q.0, q.1));
        if (self.live || posed.is_some()) && !self.stopped() && s.end.is_none() && !self.craft && self.sextant.is_none() && !s.kit.asleep {
            let (mx, my) = posed.map_or(mouse_position(), |p| (p.x, p.y));
            let reach = s.gun().map(|g| GUNS[g].range).or((s.tool == Tool::Bow).then_some(kit::BOW_RANGE));
            let far = reach.map_or(false, |r| {
                let p = game.cam.to_world(mx, my);
                dist(p.x, p.y, s.x, s.y) > r
            });
            let (gap, col) = (if s.aiming { 14.0 - 11.0 * (s.aimed / STEADY).min(1.0) } else if s.fan_t > 0.0 || s.fanning { 20.0 } else { 9.0 }, if reach.is_none() { CYAN } else if far { DIM } else { WHITE });
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                draw_line(mx + dx * gap, my + dy * gap, mx + dx * (gap + 9.0), my + dy * (gap + 9.0), 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_line(mx + dx * gap, my + dy * gap, mx + dx * (gap + 9.0), my + dy * (gap + 9.0), 2.0, col);
            }
            self.steadiness(s, mx, my);
        }
    }

    /// Three signs over his health: how he holds himself, how loud he is, and his smoke.
    fn signs(&self, w: &World, s: &Spy, x: f32, y: f32) {
        let k = &s.kit;
        panel(x, y, if k.blades.is_some() { 322.0 } else { 384.0 }, SIGNS_H);
        let foot = y + SIGNS_H - 9.0;
        let faint = Color::new(CREAM.r, CREAM.g, CREAM.b, 0.22);
        // standing, crouched, lying down, asleep: the one he is in lit
        let now = if k.asleep { 3 } else { match s.stance { Stance::Standing => 0, Stance::Crouched => 1, Stance::Prone => 2 } };
        for j in 0..4 {
            let c = vec2(x + 24.0 + j as f32 * 31.0, y + 24.0);
            if j == now {
                draw_rectangle(c.x - 15.0, c.y - 17.0, 30.0, 34.0, Color::new(GOLD.r, GOLD.g, GOLD.b, 0.18));
                draw_rectangle_lines(c.x - 15.0, c.y - 17.0, 30.0, 34.0, 2.0, GOLD);
            }
            figure(j, c, if j == now { GOLD } else { faint });
        }
        mid_text(["Standing", "Crouched", "Lying down", "Asleep"][now], x + 70.5, foot, 16.0, CREAM);
        // how far off a hunter could see him: an eye, the wider open the plainer he is to see
        let c = vec2(x + 184.0, y + 24.0);
        let wide = (k.shown / WIDE_OPEN).min(1.0).powf(0.7);
        let col = if k.shown < SEEN_LITTLE { Color::new(0.45, 0.78, 0.42, 1.0) } else if k.shown < SEEN_FAR { Color::new(0.92, 0.78, 0.36, 1.0) } else { RED };
        eye(c, wide, col);
        mid_text(&if k.shown <= 0.0 { "Hidden".to_string() } else { format!("Seen {:.0} m", k.shown / ending::METRE) }, c.x, foot, 16.0, if k.shown >= SEEN_FAR { RED } else { CREAM });
        let x = x + 94.0;
        // how far off a hunter would hear him (the walls of a room keep half of it in, as they do for `muffled`)
        let far = k.heard() * if w.indoors(s.x, s.y) { 0.5 } else { 1.0 };
        let level = NOISE.iter().filter(|n| far >= **n).count();
        for j in 0..NOISE.len() {
            let h = 9.0 + j as f32 * 2.4;
            let col = if j < 3 { Color::new(0.45, 0.78, 0.42, 1.0) } else if j < 6 { Color::new(0.92, 0.78, 0.36, 1.0) } else { RED };
            draw_rectangle(x + 147.0 + j as f32 * 9.0, y + 41.0 - h, 7.0, h, if j < level { col } else { faint });
        }
        mid_text(&if level == 0 { "Silent".to_string() } else { format!("Heard {:.0} m", far / ending::METRE) }, x + 187.0, foot, 16.0, if level > 6 { RED } else { CREAM });
        if k.blades.is_some() {
            return;
        }
        // the smoke: a cloud, and the ring round it filling up until it is ready
        let c = vec2(x + 260.0, y + 24.0);
        let ready = k.smoke_ready();
        let col = if ready { Color::new(0.88, 0.90, 0.90, 1.0) } else { Color::new(0.88, 0.90, 0.90, 0.3) };
        for (dx, dy, r) in [(-5.5, 2.5, 5.0), (5.5, 2.5, 5.0), (0.0, -2.5, 6.5), (0.0, 3.5, 4.5)] {
            draw_circle(c.x + dx, c.y + dy, r, col);
        }
        let full = 1.0 - (k.smoke_t / kit::SMOKE_AGAIN).clamp(0.0, 1.0);
        draw_circle_lines(c.x, c.y, 17.0, 2.0, faint);
        draw_arc(c.x, c.y, 40, 15.5, -90.0, 3.0, 360.0 * full, if ready { Color::new(0.45, 0.78, 0.42, 1.0) } else { CYAN });
        let m = (k.smoke_t.max(0.0) / crate::sleep::HOUR * 60.0).ceil() as u32;
        mid_text(&if ready { "Smoke".to_string() } else { format!("{}:{:02}", m / 60, m % 60) }, c.x, foot, 16.0, if ready { CREAM } else { DIM });
    }

    /// The keys he has, down the left side from `top` as far as `bottom`: lit are those of use to him now. (The tools have their numbers on the toolbar.)
    fn keys_now(&self, w: &World, s: &Spy, top: f32, bottom: f32) {
        let k = &s.kit;
        let night = night_depth(w.time_of_day());
        let inside = w.indoors(s.x, s.y);
        let prompt = w.spy_prompt().unwrap_or_default();
        let near = s.aware || !s.strikes.is_empty();
        let short = s.gun().map_or(false, |g| s.loaded[g] == 0 && s.spare[g] > 0);
        let makes = k.crafts().iter().any(|c| k.can_make(*c, s.bandages).is_ok());
        let mut keys = vec![
            ("E", "Use, open", prompt.contains("[E]")),
            ("Q", if s.shard.taken { "Radio for the lift" } else { "Scan the room" }, s.tool.has(Tool::Scanner) && ((s.shard.taken && s.boat.is_none()) || (inside && !s.shard.found && !s.shard.taken && dist(s.x, s.y, s.shard.x, s.shard.y) < PING_RANGE))),
            ("F", if w.blood_at(s).is_some() { "Take a blood sample" } else { "Take apart" }, prompt.contains("[F]")),
            ("L", if k.lamp < kit::FADES { "Lamp (hold: wind it)" } else if k.lamp_on { "Lamp off" } else { "Lamp on" }, if k.lamp < kit::FADES { night > 0.1 && !near } else { night > 0.4 && !k.lamp_on }),
            ("B", "Sleep", k.owed > kit::OWES * 0.6 && !near),
            ("C", "Crouch", inside && near),
            ("Z", "Lie down", inside && near),
            ("Space", if k.smoke_ready() { "Roll clear, with smoke" } else { "Roll clear" }, near && !s.swimming),
            ("V", "Machete", near || s.swimming),
            ("R", "Reload", short),
            ("Tab", "Make things", makes),
            ("M", "Map", false),
            ("T", "Find yourself by the stars", w.stars_out().is_ok()),
            ("K", "All keys", false),
        ];
        if k.bag.is_some() {
            keys.retain(|q| q.0 != "Q" && (q.0 != "R" || s.gun().is_some()));
            let g = k.bag.as_ref().map_or(0, |g| g.snares);
            let tracks = prompt.is_empty() && k.bag.as_ref().map_or(false, |b| b.quarry.is_some());
            if self.pointed.is_some() || tracks {
                keys[0] = ("E", if tracks { "Mark another (hold: stop tracking)" } else { "Mark it, to follow its tracks" }, self.pointed.is_some());
            }
            keys.insert(1, ("Q", "Throw meat to the mouse", k.raw + k.rations > 0 && near));
            keys.insert(2, ("G", "Set a snare", g > 0 && near));
        } else if self.has_pad() {
            let new = self.pad.unread();
            let row = ("H", if new { "Dr Yang's message (pauses)" } else { "Dr Yang's info pad (pauses)" }, new);
            keys.insert(if new { 0 } else { keys.len() }, row);
        }
        // (only once there is something to read)
        if self.mail.any() {
            keys.insert(0, ("I", if self.mail.unread() > 0 { "Read the transmission (pauses)" } else { "Transmissions (pauses)" }, self.mail.unread() > 0));
        }
        const ROW: f32 = 21.0;
        let room = ((bottom - top) / ROW).max(1.0) as usize;
        let mut show: Vec<_> = keys.iter().collect();
        if show.len() > room {
            show.sort_by_key(|q| !(q.2 || q.0 == "K"));
            show.truncate(room);
        }
        for (j, (key, what, lit)) in show.into_iter().enumerate() {
            let y = top + j as f32 * ROW;
            let kw = measure_text(key, None, 16, 1.0).width.max(9.0) + 10.0;
            let ww = measure_text(what, None, 16, 1.0).width;
            draw_rectangle(14.0, y, kw + ww + 16.0, ROW - 2.0, Color::new(0.04, 0.07, 0.07, if *lit { 0.82 } else { 0.42 }));
            draw_rectangle(16.0, y + 2.0, kw, ROW - 6.0, if *lit { GOLD } else { Color::new(0.90, 0.87, 0.77, 0.45) });
            mid_text(key, 16.0 + kw * 0.5, y + 14.0, 16.0, Color::new(0.07, 0.10, 0.09, 1.0));
            text(what, kw + 24.0, y + 14.0, 16.0, if *lit { GOLD } else { Color::new(CREAM.r, CREAM.g, CREAM.b, 0.62) });
        }
    }

    /// Corners round whatever E would act on, with its name.
    fn focus(&self, g: &Game) {
        let Some((things, name)) = g.world.spy_focus() else { return };
        let z = g.cam.zoom;
        let beat = 1.0 + 0.07 * (g.t * 5.0).sin();
        let mut top = vec2(0.0, f32::MAX);
        for &(x, y, r) in &things {
            let (p, r) = (g.cam.to_screen(x, y), r * z * beat);
            let arm = (r * 0.55).max(5.0);
            for (wide, col) in [(5.0, Color::new(0.0, 0.0, 0.0, 0.55)), (2.5, GOLD)] {
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let (cx, cy) = (p.x + sx * r, p.y + sy * r);
                    draw_line(cx, cy, cx - sx * arm, cy, wide, col);
                    draw_line(cx, cy, cx, cy - sy * arm, wide, col);
                }
            }
            if p.y - r < top.y {
                top = vec2(p.x, p.y - r);
            }
        }
        let w = measure_text(name, None, 18, 1.0).width;
        let (x, y) = (top.x - (w + 34.0) * 0.5, top.y - 30.0);
        draw_rectangle(x, y, w + 34.0, 23.0, Color::new(0.04, 0.07, 0.07, 0.82));
        draw_rectangle(x + 3.0, y + 3.0, 18.0, 17.0, GOLD);
        mid_text("E", x + 12.0, y + 17.0, 17.0, Color::new(0.07, 0.10, 0.09, 1.0));
        text(name, x + 27.0, y + 17.0, 18.0, CREAM);
    }

    /// What he feels about the first shard, under it, once it is marked out or he points at it. (Jon's words.)
    fn first_shard(&self, g: &Game) {
        let Some(s) = g.world.spy.as_ref().filter(|s| s.end.is_none() && !s.kit.asleep && s.secured.is_empty() && s.shard.found && !s.shard.taken) else { return };
        let p = g.cam.to_screen(s.shard.x, s.shard.y);
        let (mx, my) = mouse_position();
        let near = dist(s.x, s.y, s.shard.x, s.shard.y) < crate::sim::spy::REACH;
        if !g.world.killers_to_come() || !(near || self.live && dist(mx, my, p.x, p.y) < 20.0 * g.cam.zoom) {
            return;
        }
        let w = 330.0f32.min(screen_width() - 20.0);
        let rows = wrap_px(&crate::killer_ui::shard_words(), w - 28.0, 19);
        let h = rows.len() as f32 * 23.0 + 18.0;
        let x = (p.x - w * 0.5).clamp(10.0, screen_width() - w - 10.0);
        let y = p.y + 13.0 * g.cam.zoom + 16.0;
        draw_rectangle(x, y, w, h, Color::new(0.04, 0.07, 0.07, 0.86));
        draw_rectangle(x, y, 3.0, h, CYAN);
        for (k, row) in rows.iter().enumerate() {
            text(row, x + 16.0, y + 25.0 + k as f32 * 23.0, 19.0, CREAM);
        }
    }

    /// On the commando, while the player sees him: a red circle that fills as he takes aim, and a gold one as he winds up the revolver.
    fn commando_circles(&self, w: &World, cam: &Cam) {
        let Some(s) = w.rival().filter(|s| w.spy_sees(s.x, s.y, 8.0)) else { return };
        let (winds, aims) = w.commando_aims();
        let p = cam.to_screen(s.x, s.y);
        let r = TALL * cam.zoom * 0.72;
        for (part, col) in [(winds, GOLD), (aims, Color::new(1.0, 0.36, 0.26, 1.0))] {
            let Some(k) = part else { continue };
            draw_circle_lines(p.x, p.y, r, 5.0, Color::new(0.0, 0.0, 0.0, 0.45));
            draw_arc(p.x, p.y, 48, r - 2.0, -90.0, 4.0, 360.0 * k, col);
        }
    }

    /// Round the sights: how near the aimed rifle shot is, that it is ready, or that it was given up.
    fn steadiness(&self, s: &Spy, mx: f32, my: f32) {
        const R: f32 = 30.0;
        let black = |a: f32| Color::new(0.0, 0.0, 0.0, a);
        // (on a dark strip, to be read over leaves and sand alike)
        let line = |words: &str, y: f32, size: f32, col: Color| {
            let w = measure_text(words, None, size as u16, 1.0).width;
            draw_rectangle(mx - w * 0.5 - 8.0, y - size * 0.75, w + 16.0, size * 1.05, black(0.72 * col.a));
            text(words, mx - w * 0.5, y, size, col);
        };
        // (below the sights, or above them near the bottom of the window)
        let y = if my + R + 60.0 < screen_height() { my + R + 28.0 } else { my - R - 34.0 };
        // (while it loads, only a small word with a thin shadow, no strip: Jon's words)
        let murmur = |words: &str| {
            let (x, y) = ((mx - measure_text(words, None, 20, 1.0).width * 0.5).round(), y.round());
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 2.0)] {
                text(words, x + dx, y + dy, 20.0, black(0.45));
            }
            text(words, x, y, 20.0, Color::new(CREAM.r, CREAM.g, CREAM.b, 0.85));
        };
        if s.aiming && if s.tool == Tool::Bow { s.kit.arrows == 0 } else { s.loaded[1] == 0 } {
            line(if s.tool == Tool::Bow { "No arrows" } else { "Empty: R to reload" }, y, 20.0, Color::new(1.0, 0.62, 0.45, 1.0));
        } else if s.aimed >= STEADY {
            let since = s.aimed - STEADY;
            let lit = Color::new(0.45, 1.0, 0.50, 1.0);
            // (a ring runs outward at the moment it is ready, and then the sights beat slowly)
            let burst = (since / 0.45).min(1.0);
            if burst < 1.0 {
                draw_circle_lines(mx, my, R + 45.0 * burst, 5.0 * (1.0 - burst) + 1.0, Color::new(lit.r, lit.g, lit.b, 1.0 - burst));
            }
            let beat = 0.5 + 0.5 * (since * 6.0).cos();
            draw_circle_lines(mx, my, R + 2.0, 9.0, black(0.6));
            draw_circle_lines(mx, my, R, 5.0, Color::new(lit.r, lit.g, lit.b, 0.75 + 0.25 * beat));
            draw_circle(mx, my, 4.5, black(0.6));
            draw_circle(mx, my, 3.0, lit);
            line("AIMED SHOT", y, 28.0, lit);
            line("Let go to fire. Change weapon to cancel.", y + 23.0, 18.0, CREAM);
        } else if s.aimed > 0.0 {
            draw_circle_lines(mx, my, R + 1.0, 6.0, black(0.45));
            draw_arc(mx, my, 48, R - 2.0, -90.0, 4.0, 360.0 * s.aimed / STEADY, GOLD);
            murmur("Aiming...");
        } else if s.fan_t > 0.0 {
            // the revolver winding up: full, it fires every round
            draw_circle_lines(mx, my, R + 1.0, 6.0, black(0.45));
            draw_arc(mx, my, 48, R - 2.0, -90.0, 4.0, 360.0 * (s.fan_t / FAN_READY).min(1.0), GOLD);
            murmur("AHHH, DIE!!");
        } else if s.fanning {
            // (and on until the gun is empty)
            murmur("AHHH, DIE!!");
        } else if self.gave_up.1 < 1.2 {
            let a = ((1.2 - self.gave_up.1) / 0.4).min(1.0);
            line(self.gave_up.0, y, 20.0, Color::new(1.0, 0.62, 0.45, a));
        }
    }

    /// The words of that, in rows, while they show.
    fn recording_rows(&self) -> Option<Vec<String>> {
        let (n, t) = self.played;
        // (one that is still to be written gives way to the word of the scream over his radio*)
        let words = self.recordings.get(n.wrapping_sub(1)).filter(|q| t < RECORDING_SHOWS && !(self.screamed == n && q.starts_with("[Placeholder")))?;
        Some(wrap_px(words, RECORDING_WIDE.min(screen_width() - 40.0) - 36.0, 19))
    }

    /// What was on the shard he has just picked up.
    fn recording(&self, top: f32) {
        let (n, t) = self.played;
        let Some(rows) = self.recording_rows() else { return };
        let w = RECORDING_WIDE.min(screen_width() - 40.0);
        let h = 44.0 + rows.len() as f32 * 23.0;
        let (x, y) = ((screen_width() - w) * 0.5, top - (1.0 - (t / 0.3).min(1.0)) * (h + 20.0));
        panel(x, y, w, h);
        draw_rectangle(x, y, w, 4.0, CYAN);
        text(&format!("DATA SHARD {n} OF {SHARDS}: RECORDING"), x + 18.0, y + 28.0, 18.0, CYAN);
        for (j, r) in rows.iter().enumerate() {
            text(r, x + 18.0, y + 52.0 + j as f32 * 23.0, 19.0, CREAM);
        }
    }

    /// The lesson of the moment, top right (under whatever is there already, `below`), and a pulse round what it is about.
    fn draw_tip(&self, game: &Game, below: f32) {
        let Some(c) = self.tips.card(&game.world, &self.bar, self.sextant.is_some()).filter(|_| game.world.spy.as_ref().map_or(false, |s| !s.kit.asleep)) else { return };
        self.point_out(game, c.point);
        let (sw, w, size) = (screen_width(), 350.0f32.min(screen_width() * 0.42), 19.0);
        let rows = key_rows(&c.words, w - 36.0, size);
        let h = 76.0 + rows.len() as f32 * 25.0;
        // (it slides in, and is lit up for a moment)
        let come = 1.0 - (1.0 - (c.age / 0.25).min(1.0)).powi(2);
        // (in a narrow window, clear of the short lines along the top)
        let (x, y) = (sw - 14.0 - w * come, if below > 0.0 { below + 10.0 } else if sw < 1300.0 { 92.0 } else { 12.0 });
        let edge = if c.done { Color::new(0.45, 0.85, 0.50, 1.0) } else if c.urgent { RED } else { GOLD };
        panel(x, y, w, h);
        draw_rectangle(x, y, 5.0, h, edge);
        let glow = (1.0 - c.age / 1.6).clamp(0.0, 1.0);
        draw_rectangle_lines(x, y, w, h, 2.0 + 4.0 * glow, Color::new(edge.r, edge.g, edge.b, 0.35 + 0.65 * glow));
        text(c.title, x + 18.0, y + 28.0, 24.0, edge);
        for (j, row) in rows.iter().enumerate() {
            let ry = y + 56.0 + j as f32 * 25.0;
            draw_runs(row, x + 18.0, ry, size, if c.done { DIM } else { CREAM });
        }
        let foot = y + h - 12.0;
        if c.done {
            text("Done", x + 18.0, foot, 18.0, edge);
        } else {
            text("Enter: skip", x + 18.0, foot, 16.0, DIM);
        }
        // how far through it he is
        for k in (0..c.steps).filter(|_| c.steps > 1) {
            let on = k < c.step || (k == c.step && c.done);
            let px = x + w - 18.0 - (c.steps - 1 - k) as f32 * 15.0;
            draw_circle(px, foot - 5.0, 4.5, if on { Color::new(0.45, 0.85, 0.50, 1.0) } else if k == c.step { edge } else { Color::new(1.0, 1.0, 1.0, 0.18) });
        }
    }

    /// A giant is coming and he has smoke: said where his eyes are, every time and not only until it is learned.
    fn cry_smoke(&self, game: &Game) {
        let Some(s) = game.world.spy.as_ref().filter(|s| s.kit.smoke_ready() && self.tips.on()) else { return };
        let Some((x, y, now)) = game.world.giant_coming() else { return };
        let beat = 0.5 + 0.5 * (game.t * 9.0).sin();
        let (q, me, z) = (game.cam.to_screen(x, y), game.cam.to_screen(s.x, s.y), game.cam.zoom);
        draw_circle_lines(q.x, q.y, (46.0 + 6.0 * beat) * z, 3.0, Color::new(1.0, 0.85, 0.5, 0.45 + 0.5 * beat));
        // (above him, or below if that is where it comes from)
        let up = q.y > me.y;
        let words = if now { ["[Space] now:", "SMOKE stuns it"] } else { ["Let it come close, then [Space]:", "SMOKE stuns it"] };
        let row = &key_rows(words[0], 600.0, 22.0)[0];
        let wide = row.last().map_or(0.0, |r| r.x + r.w).max(measure_text(words[1], None, 26, 1.0).width);
        let (w, h) = (wide + 32.0, 66.0);
        let (x0, y0) = (me.x - w * 0.5, if up { me.y - 62.0 * z - h } else { me.y + 40.0 * z });
        draw_rectangle(x0, y0, w, h, Color::new(0.04, 0.07, 0.07, 0.85));
        draw_rectangle_lines(x0, y0, w, h, 2.0 + 2.0 * beat, Color::new(RED.r, RED.g, RED.b, 0.6 + 0.4 * beat));
        for r in row {
            if r.key {
                draw_rectangle(x0 + 16.0 + r.x, y0 + 8.0, r.w, 24.0, GOLD);
            }
            text(&r.s, x0 + 16.0 + r.x + if r.key { 6.0 } else { 0.0 }, y0 + 26.0, 22.0, if r.key { Color::new(0.07, 0.10, 0.09, 1.0) } else { CREAM });
        }
        mid_text(words[1], me.x, y0 + 55.0, 26.0, GOLD);
    }

    /// A pulsing frame round the part of the screen a lesson is about, or rings round things on the ground.
    fn point_out(&self, game: &Game, p: Point) {
        let beat = 0.5 + 0.5 * (game.t * 5.0).sin();
        let col = Color::new(GOLD.r, GOLD.g, GOLD.b, 0.45 + 0.55 * beat);
        let (sw, sh) = (screen_width(), screen_height());
        let r = match p {
            Point::Nothing => return,
            Point::Bar(what) => match self.bar.iter().position(|b| *b == what) {
                Some(k) => self.slots()[k],
                None => return,
            },
            Point::Gauge(k) => Rect::new(14.0 + 8.0 + k as f32 * 91.0, sh - 146.0 + 94.0, 90.0, 32.0),
            Point::Scanner => Rect::new(sw - 250.0, sh - 146.0, 236.0, 132.0),
            Point::Loot => {
                let Some(s) = &game.world.spy else { return };
                for l in s.kit.loot.iter().filter(|l| dist(l.x, l.y, s.x, s.y) < 300.0 && game.world.spy_sees(l.x, l.y, 4.0)) {
                    let q = game.cam.to_screen(l.x, l.y);
                    draw_circle_lines(q.x, q.y, (9.0 + 4.0 * beat) * game.cam.zoom, 2.0, col);
                }
                return;
            }
        };
        let g = 3.0 + 4.0 * beat;
        draw_rectangle_lines(r.x - g, r.y - g, r.w + g * 2.0, r.h + g * 2.0, 4.0, col);
    }

    /// Where the toolbar's places are.
    fn slots(&self) -> [Rect; 8] {
        let (sw, sh) = (screen_width(), screen_height());
        // (between his health and the scanner)
        let (left, right) = (312.0, sw - 258.0);
        let w = ((right - left - 7.0 * 6.0) / 8.0).clamp(50.0, 84.0);
        let x0 = ((left + right) * 0.5 - (w * 8.0 + 42.0) * 0.5).max(left);
        std::array::from_fn(|k| Rect::new(x0 + k as f32 * (w + 6.0), sh - 86.0, w, 72.0))
    }

    /// Tab: what he can make here and now.
    fn craft_menu(&mut self, game: &mut Game) {
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (430.0, 74.0 + 4.0 * 50.0);
        let (x, y) = (sw * 0.5 - w * 0.5, (sh * 0.5 - h * 0.5 - 40.0).max(10.0));
        panel(x, y, w, h);
        text("Make", x + 18.0, y + 32.0, 26.0, GOLD);
        text("Cooking and boiling: E beside a burning fire", x + 88.0, y + 30.0, 16.0, DIM);
        let Some(s) = game.world.spy.as_ref() else { return };
        let have = [s.kit.twigs, s.kit.stones, s.kit.herbs];
        let mut pick: Option<Craft> = None;
        for (k, c) in s.kit.crafts().iter().enumerate() {
            let r = Rect::new(x + 14.0, y + 48.0 + k as f32 * 50.0, w - 28.0, 44.0);
            let ok = s.kit.can_make(*c, s.bandages).is_ok();
            let hot = over(r) && ok;
            draw_rectangle(r.x, r.y, r.w, r.h, if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.09, 0.13, 0.12, 1.0) });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, if hot { GOLD } else { Color::new(0.85, 0.75, 0.5, 0.3) });
            let (name, cost) = c.what();
            let grey = Color::new(0.45, 0.46, 0.43, 1.0);
            let name = if *c == Craft::Arrow && s.kit.bag.is_some() { "Two arrows" } else { name };
            text(name, r.x + 14.0, r.y + 28.0, 21.0, if ok { CREAM } else { grey });
            let mut cx = r.x + r.w - 14.0;
            for (j, what) in ["River Reeds", "flint", "sticks"].iter().enumerate() {
                let j = 2 - j;
                if cost[j] > 0 {
                    let l = format!("{} {}", cost[j], if cost[j] == 1 { what.trim_end_matches('s') } else { what });
                    cx -= measure_text(&l, None, 18, 1.0).width;
                    text(&l, cx, r.y + 28.0, 18.0, if have[j] >= cost[j] { CREAM } else { RED });
                    cx -= 16.0;
                }
            }
            if over(r) && self.click() {
                pick = Some(*c);
            }
        }
        text("Click to make. Tab closes.", x + 18.0, y + h - 10.0, 16.0, DIM);
        if let Some(c) = pick {
            game.cues.push("ui_click");
            // (what is set down goes where he faces: out of the way with the menu)
            self.craft = c != Craft::Fire;
            with_cores(|| game.world.move_spy(&Orders { craft: Some(c), ..Default::default() }, 0.0));
        }
    }

    /// T: his place by two stars, and the scanner's dial. Bring each star down to the horizon and click; then turn the dial to
    /// where the signal is strongest and click.
    fn sight_stars(&mut self, game: &mut Game) {
        let t = game.t;
        let Some(q) = self.sextant.as_mut() else { return };
        let Some(s) = game.world.spy.as_ref() else { return };
        if s.moving || s.hurt < 0.2 || s.end.is_some() {
            self.sextant = None;
            return;
        }
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (460.0f32.min(sw - 20.0), 380.0);
        let (x, y) = (sw * 0.5 - w * 0.5, (sh * 0.44 - h * 0.5).max(8.0));
        panel(x, y, w, h);
        let c = vec2(x + w * 0.5, y + 196.0);
        let radius = 132.0;
        draw_circle(c.x, c.y, radius + 5.0, Color::new(0.62, 0.50, 0.28, 1.0));
        draw_circle(c.x, c.y, radius, Color::from_rgba(9, 14, 34, 255));
        let (mx, my) = if self.live { mouse_position() } else { (c.x + 60.0, c.y - 40.0) };
        let clicked = self.live && is_mouse_button_pressed(MouseButton::Left);
        if q.at < 2 {
            for k in 0..26 {
                let (a, r) = (k as f32 * 2.4, (k as f32 * 37.0 % 100.0) / 100.0 * radius * 0.94);
                draw_circle(c.x + a.cos() * r, c.y + a.sin() * r, 1.2, Color::new(0.9, 0.93, 1.0, 0.5));
            }
            // the sea below the horizon
            let half = |dy: f32| (radius * radius - dy * dy).max(0.0).sqrt();
            for k in 0..(radius as i32 - 40) {
                let dy = 40.0 + k as f32;
                draw_line(c.x - half(dy), c.y + dy, c.x + half(dy), c.y + dy, 1.5, Color::from_rgba(20, 44, 58, 255));
            }
            draw_line(c.x - half(40.0), c.y + 40.0, c.x + half(40.0), c.y + 40.0, 2.0, Color::new(0.55, 0.85, 0.95, 0.9));
            // his hand is never quite steady, and less so worn out
            let sway = ((t * 1.7).sin() * 4.0 + (t * 4.3).sin() * 2.0) * s.kit.shake();
            let arm = ((my - y) / h - 0.5) * 1.9;
            let miss = q.off[q.at] + arm;
            let star = vec2(c.x + 26.0 * (q.at as f32 * 2.0 - 1.0), c.y + 40.0 + (miss * 110.0 + sway).clamp(-150.0, 70.0));
            for (r, a) in [(11.0, 0.15), (6.0, 0.35), (3.0, 1.0)] {
                draw_circle(star.x, star.y, r, Color::new(1.0, 0.95, 0.75, a));
            }
            mid_text(&format!("Star {} of 2", q.at + 1), c.x, y + 34.0, 24.0, GOLD);
            mid_text("Move the mouse to bring it down to the horizon, then click", c.x, y + h - 18.0, 17.0, CREAM);
            if clicked {
                q.miss[q.at] = (miss + sway / 110.0).clamp(-1.0, 1.0);
                q.at += 1;
                game.cues.push("sextant_adjust");
                if q.at == 2 && s.shard.taken {
                    let m = q.miss;
                    self.sextant = None;
                    game.world.take_fix((m[0], m[1]), 0.0);
                }
            }
            return;
        }
        // the dial: the signal swells as it comes round to the shard
        q.dial = (my - c.y).atan2(mx - c.x);
        let true_way = (s.shard.y - s.y).atan2(s.shard.x - s.x);
        let off = (q.dial - true_way + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let strength = (-(off / 0.4) * (off / 0.4)).exp() * 0.9 + 0.05 + 0.05 * (t * 9.0).sin();
        for k in 0..36 {
            let a = k as f32 * std::f32::consts::TAU / 36.0;
            let r = radius - if k % 9 == 0 { 16.0 } else { 8.0 };
            draw_line(c.x + a.cos() * r, c.y + a.sin() * r, c.x + a.cos() * radius, c.y + a.sin() * radius, 2.0, Color::new(0.5, 0.75, 0.8, 0.6));
        }
        draw_line(c.x, c.y, c.x + q.dial.cos() * (radius - 20.0), c.y + q.dial.sin() * (radius - 20.0), 4.0, CYAN);
        for k in 1..5 {
            let on = strength > k as f32 * 0.2;
            draw_circle_lines(c.x, c.y, 16.0 * k as f32, 3.0, Color::new(0.38, 0.88, 0.92, if on { 0.8 } else { 0.1 }));
        }
        mid_text("The shard's bearing", c.x, y + 34.0, 24.0, GOLD);
        mid_text("Turn the dial to where the signal is strongest, then click", c.x, y + h - 18.0, 17.0, CREAM);
        if clicked {
            let m = q.miss;
            self.sextant = None;
            game.world.take_fix((m[0], m[1]), off);
        }
    }

    // ---------------------------------------------------------------- the map

    /// The map: a grid of squares, the settlements, the roads and the dock. It never shows where he is.
    /// The map itself, its corner at (x0, y0) and `k` pixels to the unit: the land, the grid, the roads, the settlements and the dock.
    fn draw_chart(&self, picture: &Texture2D, lay: &ending::Lay, x0: f32, y0: f32, k: f32) {
        let at = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
        draw_texture_ex(picture, x0, y0, Color::new(0.86, 0.84, 0.78, 1.0), DrawTextureParams { dest_size: Some(vec2(WORLD_W * k, WORLD_H * k)), ..Default::default() });
        let ink = Color::new(0.05, 0.08, 0.08, 0.32);
        let (cols, rows) = ((WORLD_W / GRID).ceil() as i32, (WORLD_H / GRID).ceil() as i32);
        for c in 0..=cols {
            let p = at((c as f32 * GRID).min(WORLD_W), 0.0);
            draw_line(p.x, y0, p.x, y0 + WORLD_H * k, 1.0, ink);
            if c < cols {
                let mx = at(((c as f32 + 0.5) * GRID).min(WORLD_W), 0.0).x;
                mid_text(&((b'A' + c as u8) as char).to_string(), mx, y0 - 8.0, 18.0, CREAM);
            }
        }
        for r in 0..=rows {
            let p = at(0.0, (r as f32 * GRID).min(WORLD_H));
            draw_line(x0, p.y, x0 + WORLD_W * k, p.y, 1.0, ink);
            if r < rows {
                let my = at(0.0, ((r as f32 + 0.5) * GRID).min(WORLD_H)).y;
                mid_text(&format!("{}", r + 1), x0 - 18.0, my + 6.0, 18.0, CREAM);
            }
        }
        for road in &lay.roads {
            for q in road.windows(2) {
                let (a, b) = (at(q[0].0, q[0].1), at(q[1].0, q[1].1));
                draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(0.93, 0.88, 0.74, 0.75));
            }
        }
        for (x, y, name, r) in &lay.places {
            let (p, r) = (at(*x, *y), *r);
            draw_rectangle(p.x - r - 1.0, p.y - r - 1.0, r * 2.0 + 2.0, r * 2.0 + 2.0, Color::new(0.95, 0.92, 0.82, 1.0));
            draw_rectangle(p.x - r, p.y - r, r * 2.0, r * 2.0, Color::new(0.42, 0.22, 0.16, 1.0));
            if !name.is_empty() {
                label(name, p.x, p.y - r - 8.0, 18.0, CREAM);
            }
        }
        if let Some(b) = lay.dock {
            let p = at(b.0, b.1);
            draw_circle(p.x, p.y, 6.0, Color::new(0.05, 0.08, 0.1, 1.0));
            draw_circle(p.x, p.y, 4.5, CYAN);
            label("Dock", p.x, p.y + 24.0, 17.0, CYAN);
        }
    }

    fn draw_map(&mut self, game: &mut Game) {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.04, 0.05, 0.86));
        let k = ((sw - 110.0) / WORLD_W).min((sh - 130.0) / WORLD_H);
        let (x0, y0) = ((sw - WORLD_W * k) * 0.5 + 12.0, (sh - WORLD_H * k) * 0.5 + 10.0);
        let at = |x: f32, y: f32| vec2(x0 + x * k, y0 + y * k);
        self.draw_chart(&game.art.terrain, &ending::Lay::of(&game.world), x0, y0, k);
        // (once it works, he knows where the portal is)
        if let Some(q) = game.world.nav.as_ref().and_then(|n| n.ruins.portal).filter(|_| game.world.portal_on().is_some()) {
            let p = at(q.x, q.y);
            let beat = 0.7 + 0.3 * (game.t * 2.1).sin();
            draw_circle(p.x, p.y, 11.0, Color::new(0.38, 0.95, 0.90, 0.35 * beat));
            draw_circle(p.x, p.y, 7.0, Color::new(0.05, 0.08, 0.1, 1.0));
            draw_circle(p.x, p.y, 5.0, CYAN);
            label("Portal", p.x, p.y + 26.0, 17.0, CYAN);
        }
        // (and the port, once Sarah has named it)
        if let Some(q) = game.world.berth().map(|b| b.0).filter(|_| game.world.spy.as_ref().and_then(|s| s.plot()).map_or(false, |p| p.port_told)) {
            let p = at(q.0, q.1);
            draw_circle(p.x, p.y, 7.0, Color::new(0.05, 0.08, 0.1, 1.0));
            draw_circle(p.x, p.y, 5.0, GOLD);
            label("The boat", p.x, p.y + 26.0, 17.0, GOLD);
        }
        if let Some(s) = &game.world.spy {
            if s.boat.map_or(false, |b| b.air) {
                let p = at(s.hilltop.0, s.hilltop.1);
                draw_circle(p.x, p.y, 7.0, Color::new(0.05, 0.08, 0.1, 1.0));
                draw_circle(p.x, p.y, 5.0, RED);
                label("Helicopter", p.x, p.y + 24.0, 17.0, CYAN);
            }
            // where the stars have put him, and the way to the shard from each
            for (j, f) in s.kit.fixes.iter().enumerate() {
                let p = at(f.x, f.y);
                let last = j + 1 == s.kit.fixes.len();
                let col = Color::new(1.0, 0.85, 0.5, if last { 0.95 } else { 0.5 });
                draw_circle_lines(p.x, p.y, (f.r * k).max(4.0), 2.0, col);
                draw_circle(p.x, p.y, 2.5, col);
                if let Some(a) = f.bearing {
                    // (as far as the edge of the map)
                    let mut l = 0.0;
                    while (0.0..WORLD_W).contains(&(f.x + a.cos() * l)) && (0.0..WORLD_H).contains(&(f.y + a.sin() * l)) {
                        l += 50.0;
                    }
                    let q = at(f.x + a.cos() * l, f.y + a.sin() * l);
                    draw_line(p.x, p.y, q.x, q.y, 2.0, Color::new(0.38, 0.88, 0.92, if last { 0.9 } else { 0.5 }));
                }
            }
        }
        let (mx, my) = mouse_position();
        let here = ((mx - x0) / k, (my - y0) / k);
        let inside = self.live && here.0 > 0.0 && here.1 > 0.0 && here.0 < WORLD_W && here.1 < WORLD_H;
        if inside && self.click() {
            match self.marks.iter().position(|m| dist(m.0, m.1, here.0, here.1) * k < 12.0) {
                Some(i) => {
                    self.marks.remove(i);
                }
                None => self.marks.push(here),
            }
            game.cues.push("map_mark");
        }
        for m in &self.marks {
            let p = at(m.0, m.1);
            for d in [-1.0, 1.0] {
                draw_line(p.x - 7.0, p.y - 7.0 * d, p.x + 7.0, p.y + 7.0 * d, 5.0, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_line(p.x - 7.0, p.y - 7.0 * d, p.x + 7.0, p.y + 7.0 * d, 3.0, RED);
            }
        }
        if inside {
            label(&square(here.0, here.1), mx + 24.0, my - 10.0, 18.0, GOLD);
        }
        if let Some(s) = &game.world.spy {
            self.wanted(s);
        }
        mid_text("Click to mark a place or rub a mark out. The map doesn't show where you are; the stars can (T, at night). M closes it; the island doesn't wait.", sw * 0.5, sh - 16.0, 18.0, CREAM);
    }

    // ---------------------------------------------------------------- pause and the end

    /// Buttons in the middle, one under another; which was pressed.
    fn pick(&self, y: f32, labels: &[&str], keys: &[KeyCode]) -> Option<usize> {
        let sw = screen_width();
        let mut picked = None;
        for k in 0..labels.len() {
            let r = Rect::new(sw * 0.5 - 150.0, y + k as f32 * 54.0, 300.0, 44.0);
            self.button(r, labels[k], GOLD);
            if (over(r) && self.click()) || self.key(keys[k]) {
                picked = Some(k);
            }
        }
        picked
    }

    fn pause_menu(&mut self, game: &mut Game) -> Next {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh - 92.0, Color::new(0.02, 0.04, 0.05, 0.6));
        mid_text("Paused", sw * 0.5, sh * 0.26, 48.0, GOLD);
        mid_text("Click two places on the toolbar to swap them", sw * 0.5, sh - 104.0, 18.0, CREAM);
        // the toolbar, set out as he likes it
        if self.click() {
            if let Some(k) = self.slots().iter().position(|r| over(*r)) {
                match self.lifted.take() {
                    Some(j) => {
                        self.bar.swap(j, k);
                        let his = game.world.spy.as_ref().map_or(false, |s| s.tale().is_some());
                        write_slot(if his { HIS_BAR_SLOT } else { BAR_SLOT }, serde_json::to_string(&self.bar).unwrap_or_default().as_bytes());
                        game.cues.push("ui_click");
                    }
                    None => {
                        self.lifted = Some(k);
                        game.cues.push("ui_select");
                    }
                }
            }
        }
        self.hear_file(game);
        self.say_word(game, sh * 0.26 + 30.0);
        let files = cfg!(target_arch = "wasm32") || !self.live;
        let (labels, keys) = (["Carry on", "Save and leave", "Save to a file", if self.room.is_some() { "Leave the testing room" } else { "Give up the mission" }, if self.tips.on() { "Tips: on" } else { "Tips: off" }], [KeyCode::Enter, KeyCode::F6, KeyCode::F7, KeyCode::F10, KeyCode::F4]);
        let shown: Vec<usize> = [0, 4, 1, 2, 3].into_iter().filter(|&k| (k != 2 || files) && (self.room.is_none() || !matches!(k, 1 | 2))).collect();
        // (beside the tips)
        let r = Rect::new(sw * 0.5 + 160.0, sh * 0.32 + 54.0, 200.0, 44.0);
        self.button(r, if self.heard_on { "Sound marks: on" } else { "Sound marks: off" }, GOLD);
        if (over(r) && self.click()) || self.key(KeyCode::F2) {
            self.heard_on = !self.heard_on;
            self.heard.clear();
            write_slot(HEARD_SLOT, if self.heard_on { b"" } else { b"off" });
            self.word = (if self.heard_on { "Faint marks show unseen animals heard above or below you." } else { "Sounds are not marked: by ear alone." }, game.t);
            game.cues.push("ui_click");
        }
        if self.has_pad() {
            let r = Rect::new(r.x, r.y + 54.0, 250.0, 44.0);
            self.button(r, if self.pad.unread() { "Info pad: 1 new  [H]" } else { "Info pad  [H]" }, if self.pad.unread() { CYAN } else { GOLD });
            if over(r) && self.click() {
                self.open_pad(game);
                return Next::Stay;
            }
        }
        if self.mail.any() {
            let r = Rect::new(r.x, r.y + if self.has_pad() { 108.0 } else { 54.0 }, 250.0, 44.0);
            let n = self.mail.unread();
            self.button(r, &if n > 0 { format!("Transmissions: {n} new") } else { "Transmissions  [I]".into() }, if n > 0 { CYAN } else { GOLD });
            if over(r) && self.click() {
                self.open_mail(game);
                return Next::Stay;
            }
        }
        let picked = self.pick(sh * 0.32, &shown.iter().map(|&k| labels[k]).collect::<Vec<_>>(), &shown.iter().map(|&k| keys[k]).collect::<Vec<_>>());
        match picked.map(|k| shown[k]) {
            Some(0) => {
                self.paused = false;
                self.lifted = None;
                game.cues.push("ui_resume");
                Next::Stay
            }
            Some(1) => {
                if self.keep(game) {
                    game.cues.push("ui_save");
                    return Next::NewIsland { land: false };
                }
                game.cues.push("ui_error");
                if let Some(s) = game.world.spy.as_mut() {
                    s.note("It couldn't be saved here.");
                }
                Next::Stay
            }
            Some(2) => {
                game.cues.push("ui_click");
                if let Some(run) = self.pack(game) {
                    file_out(&run, game.world.day() as u32);
                }
                Next::Stay
            }
            Some(4) => {
                self.tips.switch();
                self.word = (if self.tips.on() { "Tips are on, and start again from the beginning." } else { "Tips are off." }, game.t);
                game.cues.push("ui_click");
                Next::Stay
            }
            Some(_) => {
                self.forget();
                game.cues.push("ui_click");
                Next::NewIsland { land: false }
            }
            None => Next::Stay,
        }
    }

    // ---------------------------------------------------------------- for pictures

    /// One frame of a film of a fight in the testing room, fought by the stand-in player: 15 a second. False once it is over.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn film(&mut self, game: &mut Game) -> bool {
        if self.stage == Stage::Menu {
            self.live = false;
            self.tips = Tips::new(false);
            // (an island just made, as the search for the fight had it)
            game.world = World::new(game.world.terrain.seed as u32);
            assert!(game.world.film_begins());
            self.settle(game);
            self.keys = false;
            self.stage = Stage::Play;
            game.cam.zoom = 1.25;
        }
        for _ in 0..2 {
            if !game.world.film_goes_on() {
                return false;
            }
        }
        let dt = 1.0 / 15.0;
        self.t += dt;
        game.t += dt;
        game.art.update(&game.world, dt);
        // the view takes in both of them
        let w = &game.world;
        let Some(s) = &w.spy else { return false };
        let foe = w.killer_ids.first().and_then(|i| w.get(*i)).map(|c| (c.x, c.y)).filter(|p| dist(p.0, p.1, s.x, s.y) < 420.0);
        let to = foe.map_or((s.x, s.y), |p| (s.x * 0.55 + p.0 * 0.45, s.y * 0.55 + p.1 * 0.45));
        let wide = foe.map_or(0.0, |p| ((p.0 - s.x).abs() / screen_width()).max((p.1 - s.y).abs() / screen_height()));
        let zoom = if wide > 0.0 { (0.62 / wide).clamp(1.0, 1.7) } else { 1.4 };
        let k = if self.t < 0.1 { 1.0 } else { 2.2 * dt };
        game.cam.x += (to.0 - game.cam.x) * k;
        game.cam.y += (to.1 - game.cam.y) * k;
        game.cam.zoom += (zoom - game.cam.zoom) * k;
        self.draw_island(game);
        // how both are doing, and what it uses
        let (sw, sh, w) = (screen_width(), screen_height(), &game.world);
        let him = w.spy.as_ref().map_or(0.0, |s| s.health / HEALTH);
        let it = w.killer_ids.first().and_then(|i| w.get(*i)).map_or(0.0, |c| c.health / crate::sim::spy::killer::VIGOUR);
        for (x, name, much, col) in [(16.0, "Spy", him, Color::new(0.45, 0.78, 0.42, 1.0)), (sw - 236.0, "Hunter killer", it, RED)] {
            panel(x, sh - 58.0, 220.0, 46.0);
            text(name, x + 10.0, sh - 39.0, 18.0, CREAM);
            gauge(x + 10.0, sh - 32.0, 200.0, 11.0, much, col);
        }
        let mut now = Vec::new();
        if let Some(t) = w.hunt.as_ref().map(|h| &h.tally) {
            for (k, (name, n)) in [("GREEN PULSES", t.greens), ("PULSE RIFLE", t.pulses), ("TEETH", t.bites), ("GRENADE", t.grenades), ("FLARE", t.flares), ("SHOCK TRAP", t.traps), ("THUNDERBLAST", t.thunder)].into_iter().enumerate() {
                if n > self.used_n[k].0 {
                    self.used_n[k] = (n, game.t);
                }
                if n > 0 && game.t - self.used_n[k].1 < 1.8 {
                    now.push(name);
                }
            }
        }
        if !now.is_empty() {
            let now = now.join(" + ");
            let wide = measure_text(&now, None, 34, 1.0).width + 40.0;
            panel(sw * 0.5 - wide * 0.5, 16.0, wide, 46.0);
            mid_text(&now, sw * 0.5, 49.0, 34.0, GOLD);
        }
        true
    }

    /// Sets a scene for `--screenshot` (ISLA_SPY): menu, menu-phone, talk, choice, land, fall (ISLA_SECS seconds into his parachute jump), play, aim, room, scan, prone, prone-revolver, prone-bow, prone-scanner, prone-both, both (these with ISLA_FACE quarter turns from the right, the bow drawn with ISLA_AIMS=1), dodge, giant, map,
    /// smoke, window, dock, portal, portal-behind, wade, extract, shards, pause, dead (with ISLA_FRAME=20 before the end screen covers him), won (ISLA_PAGE=lives for the animals he killed, hurt for those he hurt), camp, craft, sextant, fixes, heli, tree, siege (ISLA_SECS seconds into it), door, asleep, stirred, mail (mail-read, mail-list, mail-pause; made-up transmissions), pad (Dr Yang's info pad; pad-pause over the game, pad-message his message about the hunter killers, pad-card the word that it has come; ISLA_ASK, ISLA_DOWN), shot-<name> (a scene for a picture in it), first-shard (what he feels about it), warning (Mission Control's word of the hunter killers), hunter-dead (and of the death of one), scream (the word that comes with the scream over his radio at a shard) or roar (one roaring out of sight, ISLA_WAY degrees from east); or tip- and the name of a lesson (src/spy_tips.rs).
    pub fn stage(what: &str, game: &mut Game) -> Front {
        let mut f = Front::new(what == "menu-phone");
        f.heard_on = true;
        f.live = false;
        f.tips = Tips::new(false);
        let (what, tip) = what.split_once("tip-").map_or((what, ""), |q| (if q.1 == "treed" { "siege" } else { "play" }, q.1));
        match what {
            "menu" | "menu-phone" => return f,
            "test-pack" => {
                f.packing = true;
                return f;
            }
            "test-room" => {
                use crate::sim::spy::test_room::{self, Foes};
                f.foes = match std::env::var("ISLA_FOES").as_deref() { Ok("commando") => Foes::Commando, Ok("both") => Foes::Both, _ => Foes::Hunter };
                test_room::against(f.foes);
                test_room::pulses(f.stronger);
                // (ISLA_WHO=poacher; his strokes with ISLA_STROKE=0|1|2, his kata with ISLA_KATA=1, ISLA_AT seconds into them; ISLA_FACE as for prone)
                f.poacher = std::env::var("ISLA_WHO").as_deref() == Ok("poacher");
                test_room::plays_poacher(f.poacher);
                f.open_room(game);
                if std::env::var("ISLA_POSES").is_ok() {
                    POSED.set(game.world.spy.as_ref().map_or(Vec::new(), |s| poses(s)));
                }
                let told = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
                if let Some(at) = told("ISLA_AT") {
                    let way = told("ISLA_FACE").unwrap_or(0.0) * std::f32::consts::FRAC_PI_2;
                    let times = if told("ISLA_KATA").is_some() { 1 } else { told("ISLA_STROKE").unwrap_or(0.0) as usize + 1 };
                    for n in 0..times {
                        let secs = if n + 1 == times { at } else { 0.8 };
                        // (ISLA_PREY=1: three Deinonychus stand before him for the last stroke, to be thrown back)
                        #[cfg(not(target_arch = "wasm32"))]
                        if n + 1 == times && told("ISLA_PREY").is_some() {
                            game.world.stand_prey(way);
                        }
                        for k in 0..((secs * 60.0) as u32).max(1) {
                            let Some((x, y)) = game.world.spy.as_ref().map(|s| (s.x, s.y)) else { break };
                            let look = Some((x + way.cos() * 90.0, y + way.sin() * 90.0));
                            let begins = k == 0;
                            game.world.spy_frame(&Orders { look, kata: begins && told("ISLA_KATA").is_some(), machete: begins && told("ISLA_KATA").is_none(), ..Default::default() }, 1.0 / 60.0, || false);
                        }
                    }
                }
                // (ISLA_SECS seconds of the commando's fight against a player who stands and looks at him)
                for _ in 0..std::env::var("ISLA_SECS").ok().and_then(|v| v.parse::<f32>().ok()).map_or(0, |s| (s * 60.0) as u32) {
                    let look = game.world.rival().map(|r| (r.x, r.y));
                    game.world.spy_frame(&Orders { look, ..Default::default() }, 1.0 / 60.0, || false);
                }
                f.settle(game);
                if let Some(z) = told("ISLA_ZOOM") {
                    (game.cam.zoom, game.cam.target_zoom) = (z, z);
                }
                return f;
            }
            "pad" => {
                f.go(Stage::Pad);
                f.stage_pad(what);
                return f;
            }
            "talk" | "choice" => {
                f.go(Stage::Talk);
                f.said = 1e6;
                if what == "choice" {
                    if let Some((id, _)) = f.script.lines.iter().find(|l| l.1.next.len() > 1) {
                        f.line = id.clone();
                    }
                }
                return f;
            }
            _ => {}
        }
        if what == "contracts" {
            f.signing = true;
            return f;
        }
        // (the Poacher's Tale: ISLA_SPY=egg|egg-play|tale-camp|tale-run|..., see `stage_tale`, and tips with ISLA_WHO=poacher)
        if what == "quarry" || what.starts_with("egg") || what.starts_with("tale-") || std::env::var("ISLA_WHO").as_deref() == Ok("poacher") {
            f.tale = Some(6);
        }
        f.land(game);
        // (the scenes that tools/pad_shots.py takes for the info pad; ISLA_PLACE=<n> sets them elsewhere)
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(q) = what.strip_prefix("shot-") {
            FALL.set(None);
            f.keys = false;
            f.tips.switch();
            let place = std::env::var("ISLA_PLACE").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
            f.posed = Some(game.world.stage_shot(q, place));
            return f;
        }
        if what.starts_with("egg") {
            game.world.stage_poacher(what);
        }
        if what == "quarry" {
            game.world.stage_quarry();
        }
        if let Some(q) = what.strip_prefix("tale-") {
            game.world.stage_tale(q);
            if let Some(n) = std::env::var("ISLA_LINE").ok().and_then(|v| v.parse().ok()) {
                f.stage_talk(&game.world, n);
            }
        }
        // (ISLA_SPY=fall, ISLA_SECS seconds after the jump)
        FALL.set(FALL.get().filter(|_| what == "fall").map(|q| Fall { t: std::env::var("ISLA_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(1.5), ..q }));
        f.keys = what == "land";
        game.world.stage_spy(what);
        if what == "spiteful" {
            game.world.stage_spite();
        }
        if what == "first-shard" {
            game.world.stage_spy("scan");
        } else if what == "warning" || what == "hunter-dead" || what == "scream" {
            // (he has just taken it: ISLA_SECS seconds into the message)
            game.world.stage_spy("scan");
            game.world.spy_frame(&Orders { interact: true, ..Default::default() }, 1.0 / 60.0, || false);
            if what == "hunter-dead" {
                game.world.stage_fall();
            }
            let secs = std::env::var("ISLA_SECS").ok().and_then(|v| v.parse().ok());
            if what == "scream" {
                // (it comes with the second)
                crate::killer_ui::Wire::comes(&mut game.world);
                game.world.stage_scream();
                f.screamed = 2;
            }
            game.wire = crate::killer_ui::Wire::comes(&mut game.world).map(|w| w.at(secs.unwrap_or(if what == "scream" { 1.5 } else { 9.0 })));
        } else if what == "roar" {
            game.world.stage_roar();
        } else if what.starts_with("hunter") {
            game.world.stage_hunt(what);
        }
        // (ISLA_HOUR=<0-24> sets the clock, and ISLA_LAMP=on lights his lamp)
        if let Some(h) = std::env::var("ISLA_HOUR").ok().and_then(|v| v.parse::<f32>().ok()) {
            let w = &mut game.world;
            // (a day begins at six)
            let day = (w.time / DAY_SECONDS).floor() * DAY_SECONDS;
            w.time = day + DAY_SECONDS * ((h - 6.0) / 24.0).rem_euclid(1.0);
            w.weather = Weather::Mild;
            if let Some(s) = w.spy.as_mut() {
                s.kit.lamp_on = std::env::var("ISLA_LAMP").map_or(false, |v| v == "on");
            }
        }
        if what == "siege" {
            let secs = std::env::var("ISLA_SECS").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(5.0);
            for _ in 0..(secs * 60.0) as usize {
                game.world.spy_frame(&Orders::default(), 1.0 / 60.0, || false);
            }
        }
        if let Some(s) = &game.world.spy {
            (game.cam.x, game.cam.y) = (s.x, s.y);
            f.played = (s.secured.len(), 1.0);
        }
        if matches!(what, "dead" | "won") {
            f.journey = ending::Journey::made_up(&mut game.world);
            f.end = ending::Page::showing(match std::env::var("ISLA_PAGE").as_deref() { Ok("lives") => 1, Ok("hurt") => 2, Ok("hunters") => 4, _ => 0 });
        }
        game.world.meter_sight();
        // (ISLA_ZOOM for the portal)
        if let Some(z) = std::env::var("ISLA_ZOOM").ok().and_then(|v| v.parse().ok()).filter(|_| what.starts_with("portal") || what.starts_with("tale-")) {
            (game.cam.zoom, game.cam.target_zoom) = (z, z);
        }
        f.map = what == "map" || what == "tale-map" || what == "fixes" || what == "portal-map";
        f.craft = what == "craft";
        f.calling = (what == "extract").then_some(0.0);
        if what == "sextant" {
            f.sextant = Some(Sextant { off: [0.4, -0.5], at: 0, miss: [0.0; 2], dial: 0.0 });
        }
        if tip.is_empty() && what != "giant" {
            f.tips.switch(); // (only the pictures of tips have them)
        } else if !tip.is_empty() {
            f.tips.stage(tip, &mut game.world);
        }
        if what == "heard" {
            f.heard = vec![(-0.75, 0.2, false), (1.3, 0.2, true), (-1.9, 0.2, true)];
        }
        f.paused = what == "pause" || what == "mail-pause";
        if what.starts_with("pad-") {
            f.stage_pad(what);
        }
        if what.starts_with("mail") {
            f.stage_mail(if f.paused { "mail" } else { what }, &game.world);
        }
        if what == "map" {
            f.marks.push((WORLD_W * 0.4, WORLD_H * 0.55));
        }
        f
    }
}

/// A run of words of a lesson, or a key, `x` along its row.
struct Run {
    s: String,
    x: f32,
    w: f32,
    key: bool,
}

/// Words set in rows no wider than `w`, with what is in [square brackets] as keys.
fn key_rows(words: &str, w: f32, size: f32) -> Vec<Vec<Run>> {
    let wide = |s: &str| measure_text(s, None, size as u16, 1.0).width;
    let gap = wide("a a") - wide("aa");
    let mut rows: Vec<Vec<Run>> = vec![Vec::new()];
    let mut x = 0.0;
    let mut put = |s: &str, key: bool, close: bool| {
        let long = wide(s) + if key { 12.0 } else { 0.0 };
        let lead = if x == 0.0 || close { 0.0 } else { gap };
        if x > 0.0 && x + lead + long > w && !close {
            rows.push(Vec::new());
            x = 0.0;
        } else {
            x += lead;
        }
        rows.last_mut().unwrap().push(Run { s: s.into(), x, w: long, key });
        x += long;
    };
    for (k, part) in words.split(['[', ']']).enumerate() {
        if k % 2 == 1 {
            put(part, true, false);
        } else {
            // (a full stop or a bracket right after a key stays with it)
            let touching = k > 0 && !part.starts_with(' ');
            for (j, q) in part.split_whitespace().enumerate() {
                put(q, false, touching && j == 0);
            }
        }
    }
    rows
}

/// One such row, its first letter at (x, y).
fn draw_runs(row: &[Run], x: f32, y: f32, size: f32, col: Color) {
    for q in row {
        if q.key {
            draw_rectangle(x + q.x, y - 16.0, q.w, 22.0, Color::new(0.90, 0.87, 0.77, 1.0));
            draw_rectangle(x + q.x, y + 4.0, q.w, 2.0, Color::new(0.55, 0.50, 0.40, 1.0));
            text(&q.s, x + q.x + 6.0, y, size, Color::new(0.07, 0.10, 0.09, 1.0));
        } else {
            text(&q.s, x + q.x, y, size, col);
        }
    }
}

fn label(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let m = measure_text(s, None, size as u16, 1.0);
    draw_rectangle(x - m.width * 0.5 - 5.0, y - size * 0.75, m.width + 10.0, size, Color::new(0.04, 0.07, 0.08, 0.75));
    mid_text(s, x, y, size, col);
}

/// A little man about `c`: standing, crouched, lying down or asleep.
fn figure(how: usize, c: Vec2, col: Color) {
    let p = |x: f32, y: f32| vec2(c.x + x, c.y + y);
    let limb = |a: Vec2, b: Vec2, w: f32| {
        draw_line(a.x, a.y, b.x, b.y, w, col);
        draw_circle(b.x, b.y, w * 0.5, col);
    };
    let head = |at: Vec2| draw_circle(at.x, at.y, 3.6, col);
    match how {
        0 => {
            head(p(0.0, -11.0));
            limb(p(0.0, -7.0), p(0.0, 3.0), 6.0);
            limb(p(-1.0, 3.0), p(-3.0, 13.0), 3.0);
            limb(p(1.0, 3.0), p(3.0, 13.0), 3.0);
        }
        1 => {
            head(p(5.0, -4.0));
            limb(p(3.0, -1.0), p(-4.0, 5.0), 6.0);
            limb(p(-4.0, 5.0), p(4.0, 7.0), 3.0);
            limb(p(4.0, 7.0), p(1.0, 13.0), 3.0);
            limb(p(-4.0, 6.0), p(-6.0, 13.0), 3.0);
        }
        _ => {
            head(p(9.0, 8.0));
            limb(p(5.0, 10.0), p(-3.0, 11.0), 5.0);
            limb(p(-3.0, 11.0), p(-11.0, 12.0), 3.0);
            if how == 3 {
                draw_text("z", c.x - 2.0, c.y + 1.0, 18.0, col);
                draw_text("z", c.x + 5.0, c.y - 7.0, 14.0, col);
            }
        }
    }
}

fn gauge(x: f32, y: f32, w: f32, h: f32, f: f32, col: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(x, y, w * f.clamp(0.0, 1.0), h, col);
    draw_rectangle_lines(x, y, w, h, 2.0, Color::new(0.0, 0.0, 0.0, 0.6));
}

/// The scanner's face, its bottom right corner at (x1, y1): how near the shard is, or the time to the boat.
fn scanner(game: &Game, s: &Spy, x1: f32, y1: f32) {
    let w = &game.world;
    let (pw, ph) = (236.0, 132.0);
    let (x, y) = (x1 - pw, y1 - ph);
    if let Some(b) = s.boat {
        panel(x, y, pw, ph);
        let coming = w.time < b.comes;
        let left = if coming { b.comes - w.time } else { b.leaves - w.time }.max(0.0);
        let what = if b.air { "HELICOPTER" } else { "BOAT" };
        text(&format!("{what} {}", if coming { "ARRIVES IN" } else { "LEAVES IN" }), x + 14.0, y + 28.0, 18.0, if coming { CREAM } else { RED });
        text(&format!("{}:{:02}", left as u32 / 60, left as u32 % 60), x + 14.0, y + 76.0, 52.0, CYAN);
        text(&format!("{}, map square {}", if b.air { "Hilltop" } else { "Dock" }, w.pickup_square(s, b.air)), x + 14.0, y + 112.0, 18.0, CREAM);
        return;
    }
    if s.shard.taken {
        panel(x, y, pw, ph);
        text("ALL SHARDS SECURED", x + 14.0, y + 28.0, 18.0, CYAN);
        for (k, l) in ["Radio for extraction:", "scanner in hand,", if s.tool == Tool::Both { "then Q." } else { "then left click." }].iter().enumerate() {
            text(l, x + 14.0, y + 58.0 + k as f32 * 22.0, 18.0, CREAM);
        }
        return;
    }
    let d = dist(s.x, s.y, s.shard.x, s.shard.y);
    let far = d > PING_RANGE;
    if !far && !s.tool.has(Tool::Scanner) {
        return;
    }
    panel(x, y, pw, ph);
    let n = s.secured.len() + 1;
    if far {
        // only a rough idea of the way, wavering
        text(&format!("SHARD {n}: FAR OFF"), x + 14.0, y + 28.0, 18.0, DIM);
        let a = (s.shard.y - s.y).atan2(s.shard.x - s.x) + 0.35 * (game.t * 0.4).sin();
        let c = vec2(x + pw * 0.5, y + 80.0);
        draw_circle_lines(c.x, c.y, 38.0, 2.0, Color::new(0.38, 0.88, 0.92, 0.25));
        draw_arc(c.x, c.y, 30, 38.0, a.to_degrees() - 40.0, 6.0, 80.0, Color::new(0.38, 0.88, 0.92, 0.8));
        return;
    }
    let near = 1.0 - (d / PING_RANGE).sqrt();
    let flash = (1.0 - s.pinged / 0.25).max(0.0);
    text(&format!("SHARD {n}: {}", if s.shard.found { "IN THIS ROOM" } else { "SIGNAL" }), x + 14.0, y + 28.0, 18.0, CREAM);
    draw_circle(x + pw - 22.0, y + 22.0, 7.0, Color::new(0.38, 0.88, 0.92, 0.2 + 0.8 * flash));
    let n = 20;
    for k in 0..n {
        let f = k as f32 / n as f32;
        let h = 10.0 + 34.0 * f;
        draw_rectangle(x + 14.0 + k as f32 * 10.5, y + 88.0 - h, 8.0, h, if f < near { Color::new(0.38, 0.88, 0.92, 0.55 + 0.45 * flash) } else { Color::new(1.0, 1.0, 1.0, 0.1) });
    }
    text(&format!("{:.0}%", near * 100.0), x + 14.0, y + 116.0, 20.0, CYAN);
    if w.indoors(s.x, s.y) && !s.shard.found {
        text(if s.tool == Tool::Both { "Q: scan room" } else { "click: scan room" }, x + 72.0, y + 115.0, 17.0, DIM);
    }
}

/// The dark over what he can't see: soft at the edges of his sight, light by day.
fn shade(world: &World, cam: &Cam, s: &Spy, t: f32) {
    let night = night_depth(world.time_of_day());
    let dark = if world.indoors(s.x, s.y) { UNSEEN_ROOM.max(UNSEEN * night) } else { UNSEEN_DAY + (UNSEEN - UNSEEN_DAY) * night };
    // (a hunter's flare over him takes the dark off everything near)
    let flare = world.hunt.as_ref().map_or(0.0, |h| h.flare_at(s.x, s.y));
    let dark = dark * (1.0 - 0.55 * flare);
    let lit = if s.kit.by_fire(s.x, s.y, 130.0) || flare > 0.3 { 1.0 } else { s.kit.beam(world.time) };
    let to = (world.spy_sight(), world.spy_angle(), dark, night * (1.0 - lit));
    // (going in at a door, or raising the rifle, his sight closes in rather than jumps)
    let mut g = GAIT.get();
    let k = if g.sight.0 <= 0.0 { 1.0 } else { ((t - g.t) * 7.0).clamp(0.0, 1.0) };
    g.sight = (g.sight.0 + (to.0 - g.sight.0) * k, g.sight.1 + (to.1 - g.sight.1) * k, g.sight.2 + (to.2 - g.sight.2) * k, g.sight.3 + (to.3 - g.sight.3) * k);
    g.t = t;
    GAIT.set(g);
    let (sight, half, dark, veil) = g.sight;
    let c = cam.to_screen(s.x, s.y);
    let z = cam.zoom;
    let far = screen_width().max(screen_height()) * 1.6 / z;
    const ROUND: usize = 192;
    const RINGS: usize = 8;
    const PART: usize = 32;
    // (the wider his view, the softer its sides)
    let blur = 0.40 + 0.9 * ((half - 0.62) / 1.25).clamp(0.0, 1.0);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    // how far he sees each way: along the cone as far as the walls let him, elsewhere just round about, and in between at its sides
    let ink = |a: f32| Color::new(0.01, 0.03, 0.05, a);
    let rim: Vec<[Vertex; RINGS + 1]> = (0..=ROUND).map(|k| {
        let off = -std::f32::consts::PI + k as f32 / ROUND as f32 * std::f32::consts::TAU;
        let a = s.aim + off;
        let side = soft((half + blur * 0.5 - off.abs()) / blur);
        let want = NEAR * 1.3 + (sight - NEAR * 1.3).max(0.0) * side;
        let r = world.spy_ray(a, want);
        let edge = if r < want - 1.0 { (r * 0.5).min(24.0 + 16.0 * (1.0 - night)) } else { r * (0.42 + 0.2 * (1.0 - night)) };
        // (the dark that lies even on what he sees, by night without a light)
        let least = dark * veil * (1.0 - (1.0 - UNLIT) * side);
        std::array::from_fn(|j| {
            let (d, o) = match j {
                0 => (0.0, least),
                RINGS => (far, dark),
                _ => { let u = (j - 1) as f32 / (RINGS - 2) as f32; (r - edge * (1.0 - u), least + (dark - least) * soft(u)) }
            };
            Vertex::new(c.x + a.cos() * d * z, c.y + a.sin() * d * z, 0.0, 0.0, 0.0, ink(o))
        })
    }).collect();
    // (in slices, as one mesh may hold only so much)
    for part in (0..ROUND).step_by(PART) {
        let vertices: Vec<Vertex> = rim[part..=part + PART].iter().flatten().copied().collect();
        let mut indices: Vec<u16> = Vec::with_capacity(PART * RINGS * 6);
        for k in 0..PART {
            for j in 0..RINGS {
                let (p, q) = ((k * (RINGS + 1) + j) as u16, ((k + 1) * (RINGS + 1) + j) as u16);
                indices.extend([p, p + 1, q, q, p + 1, q + 1]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
}

/// The lie of the land about him: slopes lit from the top left and shaded on the other side, with contour lines where they are steep.
pub fn draw_slopes(world: &World, cam: &Cam) {
    const STEP: f32 = 32.0;
    const RISE: f32 = 24.0;
    let (a, b) = (cam.to_world(0.0, 0.0), cam.to_world(screen_width(), screen_height()));
    let (i0, j0) = ((a.x / STEP).floor() - 1.0, (a.y / STEP).floor() - 1.0);
    let (nx, ny) = (((b.x / STEP).ceil() - i0) as usize + 2, ((b.y / STEP).ceil() - j0) as usize + 2);
    if nx * ny > 9000 {
        return;
    }
    let at = |i: usize, j: usize| ((i0 + i as f32) * STEP, (j0 + j as f32) * STEP);
    let up: Vec<f32> = (0..nx * ny).map(|k| { let p = at(k % nx, k / nx); world.terrain.height_at(p.0.clamp(0.0, WORLD_W), p.1.clamp(0.0, WORLD_H)) }).collect();
    let h = |i: usize, j: usize| up[j * nx + i];
    let grade = |i: usize, j: usize| ((h((i + 1).min(nx - 1), j) - h(i.max(1) - 1, j)) / (2.0 * STEP), (h(i, (j + 1).min(ny - 1)) - h(i, j.max(1) - 1)) / (2.0 * STEP));
    let ink = |i: usize, j: usize| {
        let p = at(i, j);
        if !world.terrain.is_land(p.0, p.1) {
            return Color::new(0.0, 0.0, 0.0, 0.0);
        }
        let (gx, gy) = grade(i, j);
        let lit = (gx + gy) * 0.7;
        let a = (lit.abs() * SLOPE_INK).min(0.20);
        if lit > 0.0 { Color::new(1.0, 0.97, 0.82, a * 0.8) } else { Color::new(0.02, 0.03, 0.08, a) }
    };
    for j in 0..ny - 1 {
        let mut vertices = Vec::with_capacity(nx * 2);
        let mut indices: Vec<u16> = Vec::with_capacity(nx * 6);
        for i in 0..nx {
            for k in [j, j + 1] {
                let p = at(i, k);
                let q = cam.to_screen(p.0, p.1);
                vertices.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, ink(i, k)));
            }
            if i > 0 {
                let v = i as u16 * 2;
                indices.extend([v - 2, v - 1, v, v, v - 1, v + 1]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
    for j in 0..ny - 1 {
        for i in 0..nx - 1 {
            let g = grade(i, j);
            let steep = ((g.0.hypot(g.1) - 0.05) / 0.15).clamp(0.0, 1.0);
            let p = at(i, j);
            if steep <= 0.0 || [(0.0, 0.0), (STEP, 0.0), (0.0, STEP), (STEP, STEP)].iter().any(|k| !world.terrain.is_land(p.0 + k.0, p.1 + k.1)) {
                continue;
            }
            // (each square is two triangles: a level crosses each in one straight line)
            let c = [(p.0, p.1, h(i, j)), (p.0 + STEP, p.1, h(i + 1, j)), (p.0 + STEP, p.1 + STEP, h(i + 1, j + 1)), (p.0, p.1 + STEP, h(i, j + 1))];
            for t in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                let (lo, hi) = (t[0].2.min(t[1].2).min(t[2].2), t[0].2.max(t[1].2).max(t[2].2));
                let mut l = (lo / RISE).ceil() * RISE;
                while l < hi {
                    let mut ends: Vec<Vec2> = Vec::with_capacity(3);
                    for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        if (p.2 < l) != (q.2 < l) {
                            let u = (l - p.2) / (q.2 - p.2);
                            ends.push(cam.to_screen(p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u));
                        }
                    }
                    if let [p, q] = ends[..] {
                        // (a dark line with a pale one on its upper side shows on sand and on jungle alike)
                        let l = g.0.hypot(g.1).max(0.001);
                        let (ox, oy) = (g.0 / l * 1.5 * cam.zoom, g.1 / l * 1.5 * cam.zoom);
                        draw_line(p.x + ox, p.y + oy, q.x + ox, q.y + oy, 1.5 * cam.zoom, Color::new(1.0, 0.95, 0.75, 0.07 * steep));
                        draw_line(p.x, p.y, q.x, q.y, 1.7 * cam.zoom, Color::new(0.14, 0.09, 0.04, 0.17 * steep));
                    }
                    l += RISE;
                }
            }
        }
    }
}

/// What lies on the ground for him, the boat, and the man himself (called by `draw_world`, under the trees).
pub fn draw_spy(world: &World, cam: &Cam, t: f32) {
    let Some(s) = &world.spy else { return };
    let z = cam.zoom;
    for a in s.ammo.iter().filter(|a| world.spy_sees(a.x, a.y, 4.0)) {
        let p = cam.to_screen(a.x, a.y);
        draw_ellipse(p.x + 1.5 * z, p.y + 2.5 * z, 8.0 * z, 5.0 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
        if a.gun == WRAP {
            // a roll of bandage, its end loose
            draw_rectangle(p.x, p.y + 2.5 * z, 9.0 * z, 2.5 * z, Color::from_rgba(214, 208, 188, 255));
            draw_circle(p.x, p.y, 5.5 * z, Color::from_rgba(236, 230, 212, 255));
            draw_circle(p.x, p.y, 2.0 * z, Color::from_rgba(150, 140, 120, 255));
            continue;
        }
        if a.gun == CELL {
            // a battery on its side
            draw_rectangle(p.x - 7.0 * z, p.y - 3.5 * z, 12.0 * z, 7.0 * z, Color::from_rgba(52, 56, 62, 255));
            draw_rectangle(p.x + 1.0 * z, p.y - 3.5 * z, 4.0 * z, 7.0 * z, Color::from_rgba(214, 150, 62, 255));
            draw_rectangle(p.x + 5.0 * z, p.y - 1.5 * z, 2.0 * z, 3.0 * z, Color::from_rgba(200, 204, 206, 255));
            continue;
        }
        draw_rectangle(p.x - 7.0 * z, p.y - 4.5 * z, 14.0 * z, 9.0 * z, Color::from_rgba(92, 98, 62, 255));
        draw_rectangle(p.x - 7.0 * z, p.y - 4.5 * z, 14.0 * z, 2.5 * z, Color::from_rgba(122, 128, 84, 255));
        draw_rectangle(p.x - 1.5 * z, p.y - 2.0 * z, 3.0 * z, 5.0 * z, Color::from_rgba(214, 170, 72, 255));
    }
    if s.shard.found && !s.shard.taken {
        let p = cam.to_screen(s.shard.x, s.shard.y);
        let glow = 0.5 + 0.3 * (t * 3.0).sin();
        draw_circle(p.x, p.y, 15.0 * z, Color::new(0.3, 0.9, 1.0, 0.18 * glow));
        draw_circle(p.x, p.y, 9.0 * z, Color::new(0.3, 0.9, 1.0, 0.3 * glow));
        let q = |x: f32, y: f32| vec2(p.x + x * z, p.y + y * z);
        draw_triangle(q(0.0, -9.0), q(4.5, 0.0), q(-4.5, 0.0), Color::from_rgba(150, 240, 250, 255));
        draw_triangle(q(-4.5, 0.0), q(4.5, 0.0), q(1.0, 8.0), Color::from_rgba(70, 180, 205, 255));
    }
    draw_kit(world, s, cam, t);
    if let (Some(b), Some(p)) = (s.boat.filter(|b| !b.air), world.nav.as_ref().and_then(|n| n.ruins.piers.first())) {
        // it comes in from the open sea, lies alongside, and goes out again
        let out = ((b.comes - world.time) / BOAT_SAIL).max(0.0);
        if out < 1.0 {
            crate::ruins_art::pickup_boat(p, cam, out * out * 900.0);
        }
    }
    draw_commando(world, s, cam, t);
    if draw_landed(s, cam) && s.kit.up.is_none() {
        draw_man(world, s, cam, t);
    }
}

/// Up a tree he is drawn over it (called by `draw_world`, after the trees).
pub fn draw_climber(world: &World, cam: &Cam, t: f32) {
    if let Some(s) = world.spy.as_ref().filter(|s| s.kit.up.is_some()) {
        draw_man(world, s, cam, t);
    }
}

/// The commandos of the battle room (called by `draw_world`, under the trees): those that lie dead first.
pub fn draw_squad(world: &World, cam: &Cam, t: f32) {
    let Some(q) = &world.squad else { return };
    draw_fires(q.watch.groups.iter().filter_map(|g| g.camp.as_ref()).map(|c| &c.fire), cam, t);
    // (in the Poacher's Tale only those he sees, or saw a moment ago; he himself is drawn by `draw_spy`)
    let me = world.spy.as_ref().filter(|s| q.tale.is_some() && s.end.is_none());
    let known = |s: &Spy| me.map_or(true, |m| world.spy_sees(s.x, s.y, 8.0) || s.end.is_none() && m.recalls(s.id, world.time));
    let seen = |s: &&Spy| { let p = cam.to_screen(s.x, s.y); known(s) && p.x > -80.0 && p.y > -80.0 && p.x < screen_width() + 80.0 && p.y < screen_height() + 80.0 };
    // (one still under his parachute is drawn over everything: `draw_shots`)
    let mut men: Vec<&Spy> = q.men.iter().filter(|m| m.nerve.falls <= 0.0 || m.body.as_ref().map_or(false, |s| s.end.is_some())).filter_map(|m| m.body.as_deref()).filter(seen).collect();
    men.sort_by(|a, b| b.end.is_some().cmp(&a.end.is_some()).then(a.y.total_cmp(&b.y)));
    for s in men {
        draw_man(world, s, cam, t);
        draw_flights(s, cam);
    }
}

/// Over everything in the battle room: smoke, and the bullets' paths.
pub fn draw_shots(world: &World, cam: &Cam, t: f32) {
    let Some(q) = &world.squad else { return };
    // (thin, for a dozen men throw a great deal of it, and one wants to see what goes on inside)
    draw_clouds(q.smoke(), cam, t, 0.3);
    for s in q.men.iter().filter_map(|m| m.body.as_deref()) {
        draw_tracers(s.tracers.iter(), cam);
    }
    for m in q.men.iter().filter(|m| m.nerve.falls > 0.0) {
        if let Some(s) = m.body.as_deref().filter(|s| s.end.is_none()) {
            draw_jumper(world, s, m.nerve.falls, cam);
        }
    }
}

fn draw_tracers<'a>(all: impl Iterator<Item = &'a crate::sim::spy::Tracer>, cam: &Cam) {
    for &(x0, y0, x1, y1, age) in all {
        let (a, b) = (cam.to_screen(x0, y0), cam.to_screen(x1, y1));
        draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.92, 0.6, (0.8 * (1.0 - age / 0.12)).max(0.0)));
        if age < 0.05 {
            draw_circle(a.x, a.y, 7.0 * cam.zoom, Color::new(1.0, 0.85, 0.45, 0.8));
        }
    }
}

/// A commando under his parachute, `left` seconds from the ground.
fn draw_jumper(world: &World, s: &Spy, left: f32, cam: &Cam) {
    let z = cam.zoom;
    let high = (left / 5.0).min(1.5);
    let foot = cam.to_screen(s.x, s.y + FEET);
    let sway = (left * 2.2 + s.id as f32).sin() * high.min(0.4) * 2.5;
    let p = vec2(foot.x + (-110.0 * high.powf(1.3) + 6.0 * sway) * z, foot.y - high.powf(1.2) * 420.0 * z);
    if p.x < -150.0 || p.x > screen_width() + 150.0 || p.y < -20.0 || foot.y > screen_height() + 500.0 * z {
        return;
    }
    let near = (1.0 - high).max(0.0);
    draw_ellipse(foot.x, foot.y - 3.0 * z, (24.0 - 13.0 * near) * z, (10.0 - 5.0 * near) * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.08 + 0.22 * near));
    let night = 1.0 - 0.45 * night_depth(world.time_of_day());
    // (he is 88 of the picture's 186 pixels tall, his boots under its middle)
    let (h, turn) = (TALL * z * 186.0 / 88.0, sway * 0.05);
    let w = h * 141.0 / 186.0;
    commando(|c| draw_texture_ex(&c.chute, p.x - w * 0.62, p.y - h, Color::new(night, night, night, (6.5 - left).clamp(0.0, 1.0)), DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: turn, pivot: Some(p), ..Default::default() }));
}

/// The commando of the testing room, where the player sees him or saw him a moment ago.
fn draw_commando(world: &World, me: &Spy, cam: &Cam, t: f32) {
    let Some(s) = world.rival() else { return };
    if me.end.is_some() || world.spy_sees(s.x, s.y, 8.0) || s.end.is_none() && me.recalls(s.id, world.time) {
        draw_man(world, s, cam, t);
    }
    draw_flights(s, cam);
}

fn draw_flights(s: &Spy, cam: &Cam) {
    for f in &s.kit.flights {
        let u = (f.t / f.secs.max(0.01)).min(1.0);
        let p = cam.to_screen(f.from.0 + (f.to.0 - f.from.0) * u, f.from.1 + (f.to.1 - f.from.1) * u);
        let a = (f.to.1 - f.from.1).atan2(f.to.0 - f.from.0);
        let (dx, dy) = (a.cos() * 9.0 * cam.zoom, a.sin() * 9.0 * cam.zoom);
        draw_line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 2.0 * cam.zoom, Color::from_rgba(230, 206, 160, 255));
    }
}

/// Him in his sleeping bag (a placeholder, from tools/arm_frames.py), breathing slowly.
fn draw_bed(x: f32, y: f32, z: f32, t: f32, other: bool, hides: bool) {
    let u = TALL * z * 1.28 / 68.0 * 0.92;
    let (w, h) = (48.0 * u, 72.0 * u * (1.0 + (t * 1.3).sin() * 0.012));
    draw_ellipse(x + 2.0 * z, y + 2.5 * z, w * 0.5, h * 0.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    picture(false);
    let bed = if hides { poacher(|c| c.bed.weak_clone()) } else if other { commando(|c| c.bed.weak_clone()) } else { PICTURES.with(|p| p.get().unwrap().bed.weak_clone()) };
    draw_texture_ex(&bed, x - w * 0.5, y - h * 0.5, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}

/// The Poacher in all his poses round where he stands (ISLA_POSES=1 in the testing room), to look his pictures over.
fn poses(s: &Spy) -> Vec<Spy> {
    let mut out: Vec<Spy> = Vec::new();
    let mut add = |f: &dyn Fn(&mut Spy)| {
        let mut m = s.clone();
        let n = out.len();
        (m.x, m.y) = (s.x + (n % 8) as f32 * 100.0 - 350.0, s.y + (n / 8) as f32 * 84.0 - 185.0);
        (m.hurt, m.aim, m.moving, m.kit.swung) = (100.0, 0.0, false, 100.0);
        m.strikes.clear();
        f(&mut m);
        out.push(m);
    };
    // (ISLA_POSES=k0, k1 or k2: a third of the kata, 12 moments of it, 4 to a row, for a clip)
    if let Some(third) = std::env::var("ISLA_POSES").ok().and_then(|v| v.strip_prefix('k')?.parse::<usize>().ok()) {
        for n in 0..12 {
            add(&|m| {
                (m.x, m.y) = (s.x + (n % 4) as f32 * 118.0 - 177.0, s.y + (n / 4) as f32 * 98.0 - 90.0);
                m.kit.blades = Some(Blades { kata: Some((third * 12 + n) as f32 * crate::sim::spy::poacher::KATA_SECS / 36.0), ..Default::default() });
            });
        }
        return out;
    }
    const RIGHT: f32 = std::f32::consts::FRAC_PI_2;
    // (ISLA_POSES=b0 to b3: 12 moments of the heavy blow, each way he faces)
    if let Some(face) = std::env::var("ISLA_POSES").ok().and_then(|v| v.strip_prefix('b')?.parse::<f32>().ok()) {
        for n in 0..12 {
            add(&|m| {
                (m.x, m.y) = (s.x + (n % 4) as f32 * 118.0 - 177.0, s.y + (n / 4) as f32 * 98.0 - 90.0);
                (m.kit.swung, m.aim) = ((n as f32 + 0.5) * 0.08, face * RIGHT);
                m.kit.blades = Some(Blades { stroke: 2, at: (m.x, m.y), way: m.aim, ..Default::default() });
            });
        }
        return out;
    }
    for t in [0.05, 0.20, 0.27, 0.38, 0.45, 0.53, 0.62, 0.74, 0.83, 0.88, 0.98, 1.15] {
        add(&|m| m.kit.blades = Some(Blades { kata: Some(t), ..Default::default() }));
    }
    for (stroke, face, at) in [(0, 0, 0.12), (1, 0, 0.12), (2, 0, 0.24), (2, 0, 0.36), (0, 1, 0.12), (2, 1, 0.24), (0, 3, 0.12), (1, 2, 0.12)] {
        add(&|m| (m.kit.blades, m.kit.swung, m.aim) = (Some(Blades { stroke, at: (m.x, m.y), way: face as f32 * RIGHT, ..Default::default() }), at, face as f32 * RIGHT));
    }
    for face in 0..4 {
        add(&|m| (m.tool, m.aiming, m.aimed, m.aim) = (Tool::Bow, face != 1, if face == 0 { 9.0 } else { 0.0 }, face as f32 * RIGHT));
    }
    for (tool, face) in [(Tool::Rifle, 0), (Tool::Rifle, 1), (Tool::Rifle, 3), (Tool::Revolver, 0), (Tool::Revolver, 1), (Tool::Both, 0), (Tool::Scanner, 1), (Tool::Revolver, 3)] {
        add(&|m| (m.tool, m.aim) = (tool, face as f32 * RIGHT));
    }
    add(&|m| (m.stance, m.aiming) = (Stance::Crouched, true));
    add(&|m| (m.stance, m.aiming) = (Stance::Prone, true));
    add(&|m| (m.stance, m.tool) = (Stance::Prone, Tool::Rifle));
    add(&|m| (m.stance, m.tool, m.aim) = (Stance::Prone, Tool::Revolver, RIGHT));
    add(&|m| m.swimming = true);
    add(&|m| (m.tool, m.reload_t) = (Tool::Rifle, 1.0));
    add(&|m| m.kit.asleep = true);
    add(&|m| m.end = Some(End::Dead));
    out
}

fn draw_man(world: &World, s: &Spy, cam: &Cam, t: f32) {
    // (the commandos have pictures of their own)
    let many = world.squad.is_some() || betray_ui::of_the_camp(s.id);
    // (and so has the Poacher, as the player in the testing room or his stand-in in the battle room)
    let him = s.kit.blades.is_some();
    let other = !him && (betray_ui::of_the_camp(s.id) || world.is_commando(s.id) || world.squad.as_ref().map_or(false, |q| !q.men.iter().any(|m| m.id == s.id && m.player.is_some())));
    let gait = if other { &GAIT_OTHER } else { &GAIT };
    if many {
        gait.set(GAITS.with(|g| g.borrow().get(&s.id).copied().unwrap_or(STANDS)));
    }
    if matches!(s.end, Some(End::Extracted | End::Left)) {
        return;
    }
    let z = cam.zoom;
    let mut p = cam.to_screen(s.x, s.y);
    if let Some(u) = s.kit.up.filter(|_| s.end.is_none()) {
        // (up the trunk to the crown)
        p.y -= world.trees.get(u.tree).map_or(0.0, |q| q.r * 1.3) * (u.t - 0.4) * cam.zoom;
    }
    let h = TALL * z;
    draw_ellipse(p.x, p.y + h * 0.30, h * 0.26, h * 0.12, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    let climbing = s.kit.up.filter(|u| u.t < 1.0);
    let still = if s.end.is_some() || s.kit.asleep { 3 } else if climbing.is_some() { 6 } else if s.swimming { 5 } else {
        match s.stance {
            Stance::Prone => 3,
            _ if s.reload_t > 0.0 && !s.moving => 4,
            _ => 0,
        }
    };
    // (winding up to fan the revolver, he shakes, harder and harder)
    let shake = if s.fanning { 1.0 } else { s.fan_t / FAN_READY } * h * 0.045;
    let p = vec2(p.x + (t * 71.0).sin() * shake, p.y + (t * 93.0).cos() * shake);
    for d in &s.dazed {
        if let Some(q) = world.get(d.0).filter(|q| world.spy_sees(q.x, q.y, q.radius())) {
            // stars before its eyes
            let r = q.radius() * q.draw_scale();
            let o = cam.to_screen(q.x + q.heading.cos() * r, q.y + q.heading.sin() * r);
            for k in 0..4 {
                let a = t * 7.0 + k as f32 * std::f32::consts::FRAC_PI_2;
                draw_circle(o.x + a.cos() * r * 0.7 * z, o.y - r * 0.5 * z + a.sin() * r * 0.25 * z, (r * 0.09).max(1.6) * z, Color::new(1.0, 0.92, 0.5, 0.95));
            }
        }
    }
    let mut g = gait.get();
    let dt = (t - g.man_t).clamp(0.0, 0.1);
    let went = dist(g.at.0, g.at.1, s.x, s.y);
    let ahead = (s.x - g.at.0) * s.aim.cos() + (s.y - g.at.1) * s.aim.sin();
    if went > 0.02 && went < 40.0 && dt > 0.0 {
        // (two steps to a round of the frames, in time with the sound of them; walking backwards they run backwards)
        let step = if s.sprinting { 30.0 } else if s.stance == Stance::Crouched { 15.0 } else if him && s.stance == Stance::Prone { 12.0 } else { 20.0 } * (1.0 - 1.2 * g.climb.max(0.0)).max(0.6);
        let rise = (world.terrain.height_at(s.x, s.y) - world.terrain.height_at(g.at.0, g.at.1)) / went;
        g.climb += (rise.clamp(-0.4, 0.4) - g.climb) * (dt * 6.0).min(1.0);
        g.stride = (g.stride + went / (2.0 * step) * if ahead < -went * 0.3 { -1.0 } else { 1.0 }).rem_euclid(1.0);
    }
    let speed = if dt > 0.0 && went < 40.0 { went / dt } else { 0.0 };
    g.pace += (speed - g.pace) * (dt * 12.0).min(1.0);
    (g.at, g.man_t) = ((s.x, s.y), t);
    // which way he faces: right, down, left or up, and he keeps to it until he has clearly turned
    let off = |k: usize| { let d = (s.aim - k as f32 * std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU); d.min(std::f32::consts::TAU - d) };
    let wide = |k: usize| if k % 2 == 0 { 0.92 } else { 0.65 };
    if off(g.faces) > wide(g.faces) + 0.14 {
        g.faces = (0..4).min_by(|&a, &b| (off(a) - wide(a)).total_cmp(&(off(b) - wide(b)))).unwrap();
    }
    let (col, flip) = [(1, false), (0, false), (1, true), (2, false)][g.faces];
    let (col, flip) = climbing.map_or((col, flip), |u| ((u.t * 9.0) as i32 % 3, false));
    let col = col as usize;
    // (the Poacher's heavy blow takes longer, and his short strokes less)
    let swing = match s.kit.blades { Some(b) if b.stroke == 2 => 0.46, Some(_) => 0.24, None => SWING };
    let swings = s.kit.swung < swing + SWUNG - SWING && s.stance != Stance::Prone;
    let holds = if swings { Holds::Blade } else { match s.tool { Tool::Revolver => Holds::Revolver, Tool::Scanner => Holds::Radio, Tool::Both => Holds::Both, Tool::Bow => Holds::Bow({
        // (just let go or held long enough: the full draw)
        let full = s.kit.bow_cd > kit::BOW_GAP - 0.25 || s.aimed >= STEADY;
        match (s.stance == Stance::Crouched, s.aiming && s.kit.arrows > 0) {
            (true, aims) => (aims || full) as usize,
            _ if s.stance == Stance::Prone => (s.aiming && s.kit.arrows > 0) as usize,
            _ if full => 3,
            (_, false) => 0,
            _ => if g.pace > 5.0 { 4 } else { 2 },
        }
    }), _ => Holds::Rifle } };
    // (a commando has no bow, nor a scanner)
    let holds = match holds { Holds::Bow(_) | Holds::Radio if other => Holds::Rifle, Holds::Both if other => Holds::Revolver, h => h };
    if s.shots != g.shots {
        (g.shots, g.shot_t) = (s.shots, t);
    }
    let kicks = t - g.shot_t < KICK && t > KICK;
    let pose = if other && s.end.is_some() {
        // (he lies as he fell, each in his own way)
        let k = s.id.wrapping_mul(7).wrapping_add(s.shots.wrapping_mul(11)) % (LIES_IN * 2);
        Pose { holds: Holds::Rifle, walks: false, row: 7 + (k % LIES_IN / 3) as usize, col: (k % LIES_IN % 3) as usize, flip: k >= LIES_IN }
    } else if him && s.end.is_some() {
        let k = (s.id ^ s.x.to_bits() ^ s.y.to_bits().rotate_left(9)).wrapping_mul(2654435761) >> 16;
        Pose { holds: Holds::Rifle, walks: false, row: 7 + (k % FALLEN / 3) as usize, col: (k % FALLEN % 3) as usize, flip: k / FALLEN % 2 == 1 }
    } else if still == 0 { Pose { holds, walks: true, row: if s.sprinting { 1 } else if s.stance == Stance::Crouched { 2 } else { 0 }, col, flip } } else { Pose { holds: if still == 3 && s.end.is_none() { holds } else { Holds::Rifle }, walks: false, row: still, col, flip } };
    if g.now != Some(pose) {
        (g.was, g.now, g.fade) = (g.now, Some(pose), 0.0);
    }
    g.fade = (g.fade + dt / 0.12).min(1.0);
    gait.set(g);
    if many {
        GAITS.with(|m| m.borrow_mut().insert(s.id, g));
    }
    let going = g.pace > 5.0;
    // (standing he breathes; crawling and swimming he pulls himself along)
    let pull = if him && still == 3 && going { 0.0 } else if still == 3 || still == 5 { if going { (g.stride * std::f32::consts::TAU * 2.0).sin() * 0.05 } else { 0.0 } } else if going { 0.0 } else { (t * 2.1).sin() * 0.008 };
    let (dh, dw) = (h * 1.28 * (1.0 + pull), h * 1.28 * 84.0 / 68.0 * (1.0 - pull));
    // (between the four ways he faces, he leans to where he aims)
    let tilt = if still != 0 { 0.0 } else { let d = s.aim - g.faces as f32 * std::f32::consts::FRAC_PI_2; let d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI; d * if g.faces % 2 == 0 { 0.22 } else { 0.12 } };
    // (into the hill he leans forward, and steps shorter)
    let tilt = tilt + if still == 0 && going && g.faces % 2 == 0 { (g.climb * 0.9).clamp(-0.08, 0.26) * if flip { -1.0 } else { 1.0 } } else { 0.0 };
    let roll = tilt + if s.dodge_t > 0.0 { s.dodge_t / 0.38 * std::f32::consts::TAU * if flip { 1.0 } else { -1.0 } } else { 0.0 };
    if s.kit.asleep && s.end.is_none() {
        draw_bed(p.x, p.y, z, t, other, him);
        return;
    }
    if let Some((t, way)) = s.kit.blades.and_then(|b| b.kata.map(|t| (t, b.way))).filter(|_| s.end.is_none() && still == 0) {
        draw_kata(p, h, t, way, s.kit.blades.and_then(|b| b.speed()).unwrap_or(0.0) * z, if s.hurt < 0.25 { Color::new(1.0, 0.55, 0.5, 1.0) } else { WHITE });
        return;
    }
    if let Some(b) = s.kit.blades.filter(|_| s.kit.swung < swing && s.stance != Stance::Prone) {
        draw_blow(cam, &b, s.kit.swung, false);
        stroke_light(p, h, b.stroke, s.kit.swung / swing, g.faces);
    } else if s.kit.swung < swing {
        // the blade's trail: down in front of him seen from the right, from his right to his left seen from the front or behind
        let u = s.kit.swung / SWING;
        let tail = 48.0 * (u * 3.0).min(1.0);
        let a = s.aim.to_degrees() + if g.faces == 0 { -60.0 + 110.0 * u - tail } else { 60.0 - 110.0 * u };
        draw_arc(p.x, p.y - h * 0.1, 90, h * 0.86, a, h * 0.05, tail, Color::new(0.92, 0.95, 0.98, 0.5 * (1.0 - u)));
    } else if let Some(b) = &s.kit.blades {
        // (what the heavy blow stirred up is there a little longer than the blow)
        draw_blow(cam, b, s.kit.swung, false);
    }
    let tint = if s.end.is_some() { if other || him { Color::new(0.86, 0.74, 0.74, 1.0) } else { Color::new(0.75, 0.5, 0.5, 1.0) } } else if s.hurt < 0.25 { Color::new(1.0, 0.55, 0.5, 1.0) } else { WHITE };
    let show = |q: Pose, a: f32| {
        if s.end.is_some() && !other && !him && q == pose {
            // (dead: one of Jon's three, at random, either way round, and it stays that one)
            let n = (s.id ^ s.x.to_bits() ^ s.y.to_bits().rotate_left(9)).wrapping_mul(2654435761) >> 16;
            fall_part(n as usize % 3, 1, vec2(41.0, 58.0), p, DEAD_UNIT * z, 0.0, n / 3 % 2 == 1, Color::new(1.0, 0.90, 0.90, a));
            return;
        }
        let frame = if going { (g.stride * FRAMES as f32) as usize % FRAMES } else { FRAMES };
        let tint = Color { a, ..tint };
        let part = |sheet: &Texture2D, x: usize, y: usize| {
            let src = Rect::new(x as f32 * 84.0, y as f32 * 68.0, 84.0, 68.0);
            draw_texture_ex(sheet, p.x - dw * 0.5, p.y - dh * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(src), rotation: roll, flip_x: q.flip, ..Default::default() });
        };
        // (the Poacher crawls, arm by arm; his rifle is in his own sheet of lying pictures)
        let crawls = him && going && q.row == 3 && !q.walks;
        let lies = lying(q.holds, kicks).or((him && q.row == 3).then_some(7));
        if let Some(k) = lies.filter(|_| !q.walks) {
            let (w, h) = (dw / 84.0 * 112.0, dh / 68.0 * 104.0);
            if crawls {
                let kind = match q.holds { Holds::Revolver | Holds::Both => 1, Holds::Bow(_) => 2, Holds::Radio => 3, _ => 0 };
                let src = Rect::new(frame as f32 * 112.0, (kind * 3 + q.col) as f32 * 104.0, 112.0, 104.0);
                draw_texture_ex(&poacher(|c| c.crawl.weak_clone()), p.x - w * 0.5, p.y - h * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), rotation: roll, flip_x: q.flip, ..Default::default() });
                return;
            }
            let src = Rect::new(k as f32 * 112.0, q.col as f32 * 104.0, 112.0, 104.0);
            // (the commandos' are in the last row of their other bodies)
            let (sheet, src) = if other { (commando(|c| c.arms.weak_clone()), Rect::new((k * 3 + q.col) as f32 * 112.0, 312.0, 112.0, 104.0)) } else if him { (poacher(|c| c.prone.weak_clone()), src) } else { (prone_sheet(), src) };
            draw_texture_ex(&sheet, p.x - w * 0.5, p.y - h * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(src), rotation: roll, flip_x: q.flip, ..Default::default() });
            return;
        }
        if !q.walks {
            if him {
                part(&poacher(|c| c.still.weak_clone()), q.col, q.row - 3);
            } else if other {
                part(&commando(|c| c.still.weak_clone()), q.col, q.row - 3);
            } else {
                part(&picture(false), q.col, q.row);
            }
            return;
        }
        let ((walk, arms), bow) = (if him { poacher(|c| (c.walk.weak_clone(), c.arms.weak_clone())) } else if other { commando(|c| (c.walk.weak_clone(), c.arms.weak_clone())) } else { frames() }, bow_sheet());
        // how far down his cell his hip is
        let low = if other { [38.0, 38.0, 42.0][q.row] } else if him && q.row == 2 { 46.0 } else { 40.0 };
        let y = q.row * 3 + q.col;
        if him && matches!(q.holds, Holds::Bow(0)) {
            // (the bow lowered: the whole of him, his arms swinging)
            part(&poacher(|c| c.go.weak_clone()), frame, y);
            return;
        }
        part(&walk, frame, y);
        // the body on the legs, swaying as tools/walk_frames.py has it
        let ph = frame as f32 / FRAMES as f32 * std::f32::consts::TAU;
        let (sway, up, lean) = if frame == FRAMES {
            (0.0, 0.0, 0.0)
        } else if him {
            carries(q.row, q.col, frame)
        } else if q.col == 1 {
            (0.0, [1.2, 2.0, 0.8][q.row] * (0.6 - ph.cos().abs()), (2.0 * ph).sin() * 0.0175)
        } else {
            ([0.7, 1.0, 0.6][q.row] * ph.sin(), [1.0, 1.7, 0.8][q.row] * (ph.sin().abs() - 0.4), ph.sin() * 0.0227)
        };
        let (src, hip) = match q.holds {
            Holds::Rifle => (Rect::new((FRAMES + 1) as f32 * 84.0, y as f32 * 68.0, 84.0, 68.0), (if q.col == 1 { 32.0 } else { 41.0 }, low)),
            h if him => {
                // (two rows to each way he faces: tools/poacher_frames.py)
                let k = match h {
                    Holds::Radio => 2,
                    Holds::Both => 3 + kicks as usize,
                    Holds::Bow(k) => 5 + k,
                    Holds::Blade => {
                        let u = s.kit.swung / swing;
                        11 + match s.kit.blades.map_or(0, |b| b.stroke) { 2 => 6 + ((u * 5.0) as usize).min(4), 1 => 5 - ((u * 6.0) as usize).min(5), _ => ((u * 6.0) as usize).min(5) }
                    }
                    _ => kicks as usize,
                };
                (Rect::new((k % 11) as f32 * ROOM_OF.0, (q.col * 2 + k / 11) as f32 * ROOM_OF.1, ROOM_OF.0, ROOM_OF.1), HIP)
            }
            h => {
                let k = match h {
                    Holds::Bow(k) => k,
                    Holds::Radio => 2,
                    Holds::Both => 9 + kicks as usize,
                    Holds::Blade => (if other { 2 } else { 3 }) + ((s.kit.swung / SWING * 6.0) as usize).min(5),
                    _ => kicks as usize,
                };
                (Rect::new(k as f32 * 112.0, q.col as f32 * 104.0, 112.0, 104.0), (56.0, 64.0))
            }
        };
        // (running and crouching he leans forward; with the rifle it is in the picture)
        let lean = lean + if q.holds != Holds::Rifle && q.col == 1 { [0.0, 0.14, if him { 0.24 } else { 0.12 }][q.row] } else { 0.0 };
        let (ux, uy, m) = (dw / 84.0, dh / 68.0, if q.flip { -1.0 } else { 1.0 });
        // his hip, on the screen
        let (hx, hy) = ((if q.col == 1 { 32.0 } else { 41.0 } + sway - 42.0) * ux * m, (low - up - 34.0) * uy);
        let at = vec2(p.x + hx * roll.cos() - hy * roll.sin(), p.y + hx * roll.sin() + hy * roll.cos());
        let left = if q.flip { src.w - hip.0 } else { hip.0 };
        let sheet = match q.holds { Holds::Rifle => &walk, Holds::Bow(_) if !him => &bow, _ => &arms };
        draw_texture_ex(sheet, at.x - left * ux, at.y - hip.1 * uy, tint, DrawTextureParams { dest_size: Some(vec2(src.w * ux, src.h * uy)), source: Some(src), rotation: roll + lean * m, flip_x: q.flip, pivot: Some(at), ..Default::default() });
    };
    // (one picture melts into the next)
    if let Some(q) = g.was.filter(|_| g.fade < 1.0) {
        show(q, (2.0 - 2.0 * g.fade).min(1.0));
    }
    show(pose, (2.0 * g.fade).min(1.0));
    // (wading, the water stands round his legs)
    if let Some(c) = world.get(s.id).filter(|c| c.depth > 0.08 && still != 5) {
        let d = (c.depth / 0.5).min(1.0);
        let hip = if pose.col != 1 { 0.0 } else if pose.flip { 0.19 } else { -0.19 };
        let side = if still == 0 { hip - tilt.sin() * 0.45 } else { 0.0 };
        let (x, y) = (p.x + side * h, p.y + h * (0.43 - 0.08 * d));
        draw_ellipse(x, y, h * 0.27, h * (0.06 + 0.08 * d), 0.0, Color::new(0.24, 0.50, 0.58, 0.5 + 0.3 * d));
        let r = (t * if s.moving { 1.6 } else { 0.5 }).fract();
        draw_ellipse_lines(x, y, h * (0.27 + 0.16 * r), h * (0.12 + 0.07 * r), 0.0, 1.5, Color::new(0.88, 0.96, 0.98, 0.7 * (1.0 - r)));
    }
    if let Some(b) = &s.kit.blades {
        draw_blow(cam, b, s.kit.swung, true);
    }
}

/// Sparks that come and go round the River Reeds he can see, so that they catch the eye: over the dark too.
fn sparkle(world: &World, cam: &Cam, s: &Spy, t: f32) {
    let z = cam.zoom;
    let sight = world.spy_sight() * 1.3 + 20.0;
    for l in s.kit.loot.iter().filter(|l| l.what == Find::Herb && (l.x - s.x).abs() < sight && (l.y - s.y).abs() < sight && world.spy_sees(l.x, l.y, 4.0)) {
        let p = cam.to_screen(l.x, l.y);
        for k in 0..2 {
            // each lives 1.6 s and shows up somewhere else 2.4 s later, faint and small (there were six, bright ones: Jon, 26 Dec 2026)
            let u = t / 4.0 + k as f32 / 2.0 + (l.x * 0.37 + l.y * 0.73).fract();
            let (turn, u) = (u.floor(), u.fract() * 2.5);
            if u >= 1.0 {
                continue;
            }
            let a = l.x + k as f32 * 1.047 + turn * 2.4;
            let r = REEDS_W * (0.42 + 0.22 * (a * 5.3).sin());
            let (x, y) = (p.x + a.cos() * r * z, p.y + (a.sin() * r - REEDS_W * 0.36 - 5.0 * u) * z);
            let b = (u * std::f32::consts::PI).sin();
            let (long, thin) = (((2.4 + 1.0 * (a * 3.1).sin()) * z).max(2.8) * b, (0.6 * z).max(0.8) * b);
            draw_circle(x, y, long * 0.7, Color::new(1.0, 0.95, 0.55, 0.12 * b));
            let col = Color::new(1.0, 0.99, 0.84, 0.6 * b);
            for (dx, dy) in [(long, 0.0), (0.0, long)] {
                let (nx, ny) = (if dx > 0.0 { 0.0 } else { thin }, if dx > 0.0 { thin } else { 0.0 });
                draw_triangle(vec2(x - nx, y - ny), vec2(x + nx, y + ny), vec2(x + dx, y + dy), col);
                draw_triangle(vec2(x - nx, y - ny), vec2(x + nx, y + ny), vec2(x - dx, y - dy), col);
            }
        }
    }
}

/// Camp fires, his or the commandos'.
fn draw_fires<'a>(fires: impl Iterator<Item = &'a kit::Fire>, cam: &Cam, t: f32) {
    let z = cam.zoom;
    let c = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    for f in fires {
        let p = cam.to_screen(f.x, f.y);
        let lit = f.left > 0.0;
        // (it dims in its last hour)
        let full = (f.left / (DAY_SECONDS / 24.0)).clamp(0.35, 1.0);
        if lit {
            let flick = 1.0 + 0.08 * (t * 11.0 + f.x).sin() + 0.05 * (t * 23.0).sin();
            for (r, a) in [(95.0, 0.06), (60.0, 0.09), (32.0, 0.14)] {
                draw_circle(p.x, p.y, r * z * flick * (0.6 + 0.4 * full), Color::new(1.0, 0.62, 0.22, a));
            }
        }
        for j in 0..7 {
            let a = j as f32 * std::f32::consts::TAU / 7.0;
            draw_circle(p.x + a.cos() * 11.0 * z, p.y + a.sin() * 9.0 * z, 3.6 * z, c(118, 116, 112));
        }
        draw_ellipse(p.x, p.y, 8.5 * z, 7.0 * z, 0.0, c(38, 32, 30));
        if lit {
            for (j, col, h) in [(0, c(232, 96, 34), 17.0), (1, c(250, 160, 48), 12.0), (2, c(255, 226, 128), 7.0)] {
                let w = (6.5 - j as f32 * 1.8) * z * full;
                let sway = (t * (7.0 + j as f32 * 2.0)).sin() * 2.0 * z;
                draw_triangle(vec2(p.x - w, p.y + 3.0 * z), vec2(p.x + w, p.y + 3.0 * z), vec2(p.x + sway, p.y - h * z * full), col);
            }
        }
    }
}

/// His fires, smoke, things to gather, things in the air, barricades, and the helicopter.
fn draw_kit(world: &World, s: &Spy, cam: &Cam, t: f32) {
    let z = cam.zoom;
    let k = &s.kit;
    let c = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    let sight = world.spy_sight() * 1.3 + 20.0;
    for l in k.loot.iter().filter(|l| (l.x - s.x).abs() < sight && (l.y - s.y).abs() < sight && world.spy_sees(l.x, l.y, 4.0)) {
        let p = cam.to_screen(l.x, l.y);
        // (each lies its own way)
        let a = l.x * 1.7 + l.y;
        let (dx, dy) = (a.cos() * 8.0 * z, a.sin() * 8.0 * z);
        match l.what {
            Find::Twig => {
                draw_line(p.x - dx, p.y - dy + 1.5 * z, p.x + dx, p.y + dy + 1.5 * z, 3.0 * z, Color::new(0.0, 0.0, 0.0, 0.3));
                draw_line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 2.6 * z, c(150, 108, 66));
                draw_line(p.x, p.y, p.x + dy * 0.6 + dx * 0.4, p.y - dx * 0.6 + dy * 0.4, 1.8 * z, c(176, 132, 84));
            }
            Find::Stone => draw_flint(l.x, l.y, p, z),
            Find::Herb => {
                // (his drawing, standing in its pool, in a soft glow; `sparkle` adds the rest)
                let (w, h) = (REEDS_W * z, REEDS_W * REEDS.h / REEDS.w * z);
                let beat = 1.0 + 0.04 * (t * 1.4 + a).sin();
                for (r, k) in [(0.95, 0.04), (0.74, 0.06), (0.54, 0.07)] {
                    draw_circle(p.x, p.y - h * 0.30, w * r * beat, Color::new(1.0, 0.95, 0.60, k));
                }
                draw_texture_ex(&bow_sheet(), p.x - w * 0.5, p.y - h * 0.82, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(REEDS), flip_x: a.sin() > 0.0, ..Default::default() });
            }
            Find::Arrow => {
                draw_line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 1.8 * z, c(206, 178, 130));
                draw_circle(p.x - dx, p.y - dy, 2.4 * z, c(230, 226, 214));
            }
        }
    }
    draw_fires(k.fires.iter(), cam, t);
    poach_ui::draw_laid(world, s, cam);
    // where a barricade would go: a pale one to see through, red if something is in the way, filling in as he builds
    if let (Some((b, k, free, done)), Some(nav)) = (world.barricade_here(), world.nav.as_ref()) {
        let h = &nav.ruins.buildings[b];
        let o = &h.openings[k];
        let at = |u: f32, v: f32| {
            let q = if o.vertical { h.to_world(o.x + v, o.y + u) } else { h.to_world(o.x + u, o.y + v) };
            cam.to_screen(q.0, q.1)
        };
        let w = o.width * 0.5;
        let col = |r: f32, g: f32, b: f32| if free { Color::new(r, g, b, 0.6 + 0.12 * (t * 4.0).sin() + 0.28 * done) } else { Color::new(0.9, 0.3, 0.22, 0.5) };
        for (u0, v0, u1, v1, c) in [(-w - 3.0, -3.0, w + 3.0, 3.5, col(0.75, 0.90, 0.80)), (-w - 3.0, 3.5, w + 3.0, -3.0, col(0.82, 0.95, 0.85)), (-w - 2.0, 0.0, w + 2.0, 0.0, col(0.70, 0.86, 0.76))] {
            let (a, b) = (at(u0, v0), at(u1, v1));
            draw_line(a.x, a.y, b.x, b.y, 4.0 * z, c);
        }
    }
    // barricades, and doors made stronger or showing their blows
    if let Some(nav) = world.nav.as_ref() {
        for d in &k.doors {
            let h = &nav.ruins.buildings[d.b];
            let o = &h.openings[d.k];
            if o.open || o.breach || !(d.strong || d.barricade || d.hits > 0) {
                continue;
            }
            let at = |u: f32, v: f32| {
                let q = if o.vertical { h.to_world(o.x + v, o.y + u) } else { h.to_world(o.x + u, o.y + v) };
                cam.to_screen(q.0, q.1)
            };
            let w = o.width * 0.5;
            let plank = |u0: f32, v0: f32, u1: f32, v1: f32, col: Color| {
                let (a, b) = (at(u0, v0), at(u1, v1));
                draw_line(a.x, a.y, b.x, b.y, 4.0 * z, col);
            };
            if d.barricade {
                plank(-w - 3.0, -3.0, w + 3.0, 3.5, c(142, 104, 64));
                plank(-w - 3.0, 3.5, w + 3.0, -3.0, c(166, 124, 78));
                plank(-w - 2.0, 0.0, w + 2.0, 0.0, c(122, 88, 54));
            }
            if d.strong {
                plank(-w - 4.0, -5.0, w + 4.0, -5.0, c(190, 148, 96));
                plank(-w - 4.0, 5.0, w + 4.0, 5.0, c(190, 148, 96));
            }
            for j in 0..d.hits {
                let u = -w + (j as f32 + 0.5) * 2.0 * w / d.holds() as f32;
                let (a, b) = (at(u - 2.0, -5.0), at(u + 2.0, 5.0));
                draw_line(a.x, a.y, b.x, b.y, 1.6 * z, c(28, 20, 16));
            }
        }
    }
    // windows he has cracked open: a dark gap, and the casement standing out from it
    if let Some(nav) = world.nav.as_ref() {
        for &(b, w) in &k.air.open {
            let (h, o) = (&nav.ruins.buildings[b], &nav.windows[b][w]);
            let at = |u: f32, v: f32| {
                let q = if o.vertical { h.to_world(o.x + v, o.y + u) } else { h.to_world(o.x + u, o.y + v) };
                cam.to_screen(q.0, q.1)
            };
            let (r, out) = (o.width * 0.5, if o.out < 0 { -1.0 } else { 1.0 });
            let line = |a: Vec2, b: Vec2, wide: f32, col: Color| draw_line(a.x, a.y, b.x, b.y, wide * z, col);
            line(at(-r, 0.0), at(r, 0.0), 5.0, c(24, 28, 32));
            let tip = at(-r + o.width * 0.72, out * o.width * 0.62);
            line(at(-r, 0.0), tip, 4.6, c(64, 58, 54));
            line(at(-r, 0.0), tip, 2.6, c(150, 206, 224));
        }
    }
    for f in &k.flights {
        let u = (f.t / f.secs.max(0.01)).min(1.0);
        let (x, y) = (f.from.0 + (f.to.0 - f.from.0) * u, f.from.1 + (f.to.1 - f.from.1) * u);
        let p = cam.to_screen(x, y);
        match f.what {
            Thrown::Arrow(..) | Thrown::Keen(..) => {
                let a = (f.to.1 - f.from.1).atan2(f.to.0 - f.from.0);
                draw_line(p.x - a.cos() * 9.0 * z, p.y - a.sin() * 9.0 * z, p.x + a.cos() * 9.0 * z, p.y + a.sin() * 9.0 * z, 2.0 * z, c(230, 206, 160));
            }
            Thrown::Meat(raw) => {
                let up = (u * std::f32::consts::PI).sin() * 40.0 * z;
                draw_circle(p.x, p.y, 3.0 * z, Color::new(0.0, 0.0, 0.0, 0.3));
                poach_ui::meat(vec2(p.x, p.y - up), 5.0 * z, raw);
            }
            what => {
                let up = (u * std::f32::consts::PI).sin() * 34.0 * z;
                draw_circle(p.x, p.y, 3.0 * z, Color::new(0.0, 0.0, 0.0, 0.3));
                draw_circle(p.x, p.y - up, if what == Thrown::Smoke { 4.0 } else { 3.6 } * z, if what == Thrown::Smoke { c(86, 96, 92) } else { c(160, 158, 152) });
            }
        }
    }
    if let Some(b) = s.boat.filter(|b| b.air) {
        let p = cam.to_screen(s.hilltop.0, s.hilltop.1);
        // the flare to stand by, and its smoke
        for j in 0..9 {
            let u = (t * 0.35 + j as f32 / 9.0).fract();
            draw_circle(p.x + (u * 70.0 + (t + j as f32).sin() * 5.0) * z, p.y - u * 90.0 * z, (6.0 + 22.0 * u) * z, Color::new(0.92, 0.25, 0.2, 0.38 * (1.0 - u)));
        }
        draw_circle(p.x, p.y, (9.0 + 2.0 * (t * 17.0).sin()) * z, Color::new(1.0, 0.35, 0.2, 0.45));
        draw_circle(p.x, p.y, 3.5 * z, c(255, 220, 190));
        let out = ((b.comes - world.time) / BOAT_SAIL).max(0.0);
        if out < 1.0 {
            draw_helicopter(cam.to_screen(s.hilltop.0 + 50.0 + out * 2400.0, s.hilltop.1 - 26.0 - out * 1500.0), z, t, out);
        }
    }
    draw_clouds(&k.clouds, cam, t, 1.0);
}

fn draw_clouds(clouds: &[kit::Cloud], cam: &Cam, t: f32, much: f32) {
    let z = cam.zoom;
    for q in clouds {
        let p = cam.to_screen(q.x, q.y);
        let grow = (q.age / 0.7).min(1.0).sqrt();
        let a = ((kit::SMOKE_SECS - q.age) / 3.0).clamp(0.0, 1.0);
        for j in 0..18 {
            let (b, r) = (j as f32 * 2.4 + t * 0.12, ((j * 41 % 100) as f32 / 100.0).sqrt() * kit::SMOKE_R * 0.8 * grow);
            draw_circle(p.x + b.cos() * r * z, p.y + b.sin() * r * z, kit::SMOKE_R * 0.34 * grow * z, Color::new(0.80, 0.82, 0.82, 0.34 * a * much));
        }
    }
}

/// Smoke in rooms, thicker as it gathers, and what comes out of their open windows and doorways, down the wind.
fn draw_smoke(world: &World, s: &Spy, cam: &Cam, t: f32) {
    let Some(nav) = world.nav.as_ref() else { return };
    let z = cam.zoom;
    let grey = |v: f32, a: f32| Color::new(v, v * 0.98, v * 0.95, a);
    for q in &s.kit.air.rooms {
        let h = &nav.ruins.buildings[q.room.0];
        let r = &h.rooms[q.room.1];
        let at = |x: f32, y: f32| { let p = h.to_world(x, y); cam.to_screen(p.0, p.1) };
        let (a, b, c, d) = (at(r.x0, r.y0), at(r.x1, r.y0), at(r.x1, r.y1), at(r.x0, r.y1));
        let (w, hi) = (screen_width(), screen_height());
        if [a, b, c, d].iter().all(|p| p.x < 0.0) || [a, b, c, d].iter().all(|p| p.x > w) || [a, b, c, d].iter().all(|p| p.y < 0.0) || [a, b, c, d].iter().all(|p| p.y > hi) {
            continue;
        }
        let haze = grey(0.44, 0.88 * q.fill.powf(0.8));
        draw_triangle(a, b, c, haze);
        draw_triangle(a, c, d, haze);
        // (puffs that turn over slowly and keep inside the walls)
        let big = r.w().min(r.h()) * 0.24;
        let n = ((r.w() * r.h() / (big * big)) as usize).clamp(8, 40);
        for j in 0..n {
            let (u, v) = ((j as f32 * 0.618).fract(), (j as f32 * 0.7548).fract());
            let (u, v) = (u + 0.05 * (t * 0.5 + j as f32 * 1.7).sin(), v + 0.05 * (t * 0.4 + j as f32 * 2.3).cos());
            let p = at(r.x0 + big + (r.w() - big * 2.0) * u.clamp(0.0, 1.0), r.y0 + big + (r.h() - big * 2.0) * v.clamp(0.0, 1.0));
            draw_circle(p.x, p.y, big * z, grey(0.52 + 0.14 * (j % 3) as f32, 0.30 * q.fill));
        }
    }
    let (wx, wy) = world.wind_now;
    let l = wx.hypot(wy).max(0.01);
    for ((x, y), fill) in world.smoke_vents() {
        for j in 0..8 {
            let u = (t * 0.28 + j as f32 / 8.0).fract();
            let sway = (t * 1.3 + j as f32 * 2.0).sin() * 5.0 * u;
            let p = cam.to_screen(x + wx / l * u * 85.0 - wy / l * sway, y + wy / l * u * 85.0 + wx / l * sway);
            draw_circle(p.x, p.y, (4.0 + 17.0 * u) * z, grey(0.66, 0.9 * fill.min(0.7) * (1.0 - u) * (u * 8.0).min(1.0)));
        }
    }
}

fn draw_helicopter(p: Vec2, z: f32, t: f32, out: f32) {
    let q = |x: f32, y: f32| vec2(p.x + x * z, p.y + y * z);
    let hull = Color::from_rgba(52, 62, 58, 255);
    draw_ellipse(p.x + 10.0 * z, p.y + (18.0 + 60.0 * out) * z, 40.0 * z, 16.0 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    for d in [-1.0, 1.0] {
        let (a, b) = (q(-24.0, d * 17.0), q(26.0, d * 17.0));
        draw_line(a.x, a.y, b.x, b.y, 3.0 * z, Color::from_rgba(30, 34, 34, 255));
    }
    draw_rectangle(p.x + 18.0 * z, p.y - 4.0 * z, 62.0 * z, 8.0 * z, hull);
    draw_rectangle(p.x + 74.0 * z, p.y - 14.0 * z, 9.0 * z, 28.0 * z, hull);
    draw_ellipse(p.x, p.y, 34.0 * z, 16.0 * z, 0.0, hull);
    draw_ellipse(p.x - 20.0 * z, p.y, 13.0 * z, 12.0 * z, 0.0, Color::from_rgba(120, 178, 196, 255));
    draw_circle(p.x, p.y, 50.0 * z, Color::new(0.85, 0.88, 0.9, 0.12));
    for k in 0..2 {
        let a = t * 31.0 + k as f32 * std::f32::consts::FRAC_PI_2;
        let (b, c) = (q(a.cos() * 50.0, a.sin() * 50.0), q(-a.cos() * 50.0, -a.sin() * 50.0));
        draw_line(b.x, b.y, c.x, c.y, 3.0 * z, Color::new(0.1, 0.12, 0.12, 0.7));
    }
}

// ---------------------------------------------------------------- his save and his toolbar, kept apart from the island's

/// Before the hunt in a saved run. To be changed whenever what a `Hunt` holds changes.
const HUNT_MARK: [u8; 4] = *b"HK03";

/// A run from its bytes: him, his marks on the map, where he has been, the transmissions he has had, and his island.
fn run_from(b: &[u8]) -> Option<(Spy, Vec<(f32, f32)>, ending::Journey, mail::Kept, Result<Option<Hunt>, ()>, (SaveMeta, World))> {
    if b.get(..8)? != SPY_MAGIC {
        return None;
    }
    let n = u64::from_le_bytes(b.get(8..16)?.try_into().ok()?) as usize;
    let end = 16usize.checked_add(n)?;
    let mut tail = b.get(end..)?;
    let (mut spy, marks): (Spy, Vec<(f32, f32)>) = bincode::deserialize_from(&mut tail).ok()?;
    // (a run from before there was smoke ends here, one from before 25 Dec 2026's end screen after the smoke, and one from
    // before the transmissions after that; then came the animals he hurt, how rested he is, and last when his smoke is ready)
    spy.kit.air = bincode::deserialize_from(&mut tail).unwrap_or_default();
    let mut journey: ending::Journey = bincode::deserialize_from(&mut tail).unwrap_or_default();
    let mail = bincode::deserialize_from(&mut tail).unwrap_or_default();
    journey.hurt = bincode::deserialize_from(&mut tail).unwrap_or_default();
    spy.kit.snug = bincode::deserialize_from(&mut tail).unwrap_or_default();
    spy.kit.smoke_t = bincode::deserialize_from(&mut tail).unwrap_or_default();
    spy.kit.without_charger();
    // (and a mission from before the hunter killers has none)
    // (its first bytes say of which make it is; one that can't be read any more is begun afresh)
    let hunt = match tail.get(..4) {
        Some(m) if m == HUNT_MARK => {
            tail = &tail[4..];
            let mut h: Result<Option<Hunt>, ()> = bincode::deserialize_from(&mut tail).map_err(|_| ());
            // (and after it the animals in a rage at him)
            journey.spite = bincode::deserialize_from(&mut tail).unwrap_or_default();
            // (and the bodies their rifles left aglow: none in a run from before 26 Dec 2026)
            if let (Ok(Some(h)), Ok(Some(lit))) = (&mut h, bincode::deserialize_from::<_, Option<Vec<(f32, f32)>>>(&mut tail)) {
                h.lit = lit;
            }
            if let (Ok(Some(h)), Ok(Some(files))) = (&mut h, bincode::deserialize_from::<_, Option<Vec<killer::file::File>>>(&mut tail)) {
                h.files = files;
            }
            // (and the doors that were fast before he came)
            spy.kit.before = bincode::deserialize_from(&mut tail).unwrap_or_default();
            // (and how badly he is burnt)
            spy.kit.burn = bincode::deserialize_from::<_, f32>(&mut tail).ok().filter(|b| (0.0..=1.0).contains(b)).unwrap_or(0.0);
            h
        }
        Some(m) if m[0] == 1 => Err(()),
        _ => Ok(None),
    };
    Some((spy, marks, journey, mail, hunt, island_from(b.get(16..end)?).ok()?))
}

/// Said of a run that can't be read.
const OTHER_VERSION: &str = "That mission was saved by another version of the game and can't be opened.";

fn load_pack() -> [u32; 4] {
    use crate::sim::spy::test_room::{PACK, PACK_MOST};
    let pack: Option<[u32; 4]> = read_slot(PACK_SLOT).and_then(|b| serde_json::from_slice(&b).ok());
    pack.filter(|p| p.iter().zip(PACK_MOST).all(|(n, most)| *n <= most)).unwrap_or(PACK)
}

fn load_his_bar() -> [Slot; 8] {
    let bar: Option<[Slot; 8]> = read_slot(HIS_BAR_SLOT).and_then(|b| serde_json::from_slice(&b).ok());
    bar.filter(|b| HIS_BAR.iter().all(|s| b.contains(s))).unwrap_or(HIS_BAR)
}

fn load_bar() -> [Slot; 8] {
    // (whatever else is in there, each thing must be on it once)
    let bar: Option<[Slot; 8]> = read_slot(BAR_SLOT).and_then(|b| serde_json::from_slice(&b).ok());
    bar.filter(|b| BAR.iter().all(|s| b.contains(s))).unwrap_or(BAR)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run left off comes back as it was: him, his pack, the doors and his marks.
    #[test]
    fn only_sounds_above_or_below_are_marked() {
        // (y grows down the screen)
        assert!(heard_from(&[], 0.0, -500.0, false).unwrap() < 0.0);
        assert!(heard_from(&[], 300.0, 400.0, false).unwrap() > 0.0);
        assert!(heard_from(&[], 500.0, 100.0, false).is_none() && heard_from(&[], -500.0, -100.0, false).is_none());
        // one at a time on each edge, however vague the mark
        let top = [(heard_from(&[], 500.0, -230.0, false).unwrap() + HEARD_VAGUE, 0.0, false)];
        assert!(heard_from(&top, 0.0, -500.0, false).is_none());
        // (a hunter killer's stands beside another's)
        assert!(heard_from(&top, 0.0, -500.0, true).is_some());
        assert!(heard_from(&top, 0.0, 500.0, false).is_some());
    }

    #[test]
    fn a_run_comes_back_as_it_was() {
        let mut w = World::new(3);
        assert!(w.land_spy());
        let step = |w: &mut World, o: Orders| {
            w.move_spy(&o, DT);
            w.step(DT);
            w.after_spy_step();
        };
        w.spy.as_mut().unwrap().kit.twigs = 7;
        w.spy.as_mut().unwrap().health = 61.0;
        w.spy.as_mut().unwrap().kit.air.open.push((2, 1));
        let id = w.spy.as_ref().unwrap().id;
        let i = w.creatures.iter().position(|c| c.id == id).unwrap();
        w.creatures[i].health = 61.0;
        for _ in 0..60 {
            step(&mut w, Orders { go: (1.0, 0.0), ..Default::default() });
        }
        let s = w.spy.as_ref().unwrap();
        let meta = SaveMeta { version: SAVE_VERSION, cam: (0.0, 0.0, 1.0), selected: None, speed: 0 };
        let t = std::time::Instant::now();
        let island = island_bytes(&meta, &w).unwrap();
        let mut out = SPY_MAGIC.to_vec();
        out.extend_from_slice(&(island.len() as u64).to_le_bytes());
        out.extend_from_slice(&island);
        out.extend_from_slice(&bincode::serialize(&(&**s, &vec![(5.0f32, 6.0f32)])).unwrap());
        println!("{} KB in {:.0} ms", out.len() / 1024, t.elapsed().as_secs_f32() * 1000.0);
        let (spy, marks, _, _, hunt, (_, mut back)) = run_from(&out).unwrap();
        assert!(matches!(hunt, Ok(None)));
        assert_eq!((spy.kit.twigs, spy.x, spy.y, spy.health, marks.len()), (7, s.x, s.y, s.health, 1));
        assert_eq!(spy.kit.loot.len(), s.kit.loot.len());
        // (a run from before there was smoke has no open windows; one from now keeps them)
        assert!(spy.kit.air.open.is_empty());
        out.extend(bincode::serialize(&s.kit.air).unwrap());
        assert_eq!(run_from(&out).unwrap().0.kit.air.open, vec![(2, 1)]);
        // (and how rested he is, at the very end)
        let (none, mut snug) = (ending::Journey::default(), s.kit.snug);
        snug.left = 77.0;
        let mut full = out.clone();
        full.extend(bincode::serialize(&(&none, &mail::Kept::default(), &none.hurt, &snug)).unwrap());
        assert_eq!((run_from(&full).unwrap().0.kit.snug.left, run_from(&out).unwrap().0.kit.snug.left), (77.0, 0.0));
        // the hunter killers after him go with it; those of an older make are begun afresh, as many as there were
        full.extend(bincode::serialize(&0.0f32).unwrap());
        w.land_killers();
        let mut older = full.clone();
        older.push(1);
        older.extend([7; 40]);
        full.extend(bincode::serialize(&(HUNT_MARK, &w.hunt)).unwrap());
        let ids = |h: &Option<Hunt>| h.iter().flat_map(|h| h.killers.iter().map(|k| k.id)).collect::<Vec<_>>();
        assert_eq!(ids(&run_from(&full).unwrap().4.unwrap()), w.killer_ids);
        assert!(run_from(&older).unwrap().4.is_err());
        let had = w.killer_ids.clone();
        w.hunt = None;
        w.killer_ids.clear();
        // (none before he has a shard: that brings them)
        w.hunt_afresh();
        assert!(w.killer_ids.is_empty() && w.killers_to_come() && had.iter().all(|i| w.get(*i).is_none()));
        w.land_killers();
        assert_eq!(w.killer_ids.len(), had.len());
        w.spy.as_mut().unwrap().secured.push(0);
        w.hunt_afresh();
        assert!(w.killer_ids.len() == had.len() && !w.killers_to_come());
        w.spy.as_mut().unwrap().secured.clear();
        let doors = |w: &World| w.nav.as_ref().unwrap().ruins.buildings.iter().flat_map(|b| b.openings.iter().map(|o| (o.open, o.breach))).collect::<Vec<_>>();
        assert_eq!(doors(&w), doors(&back));
        back.spy = Some(Box::new(spy));
        for _ in 0..60 {
            step(&mut back, Orders { go: (0.0, 1.0), ..Default::default() });
        }
        assert!(back.spy.as_ref().unwrap().end.is_none() && back.get(id).is_some());
        // (and a spoilt one is refused)
        assert!(run_from(&out[..out.len() / 2]).is_none() && run_from(b"SPYTALE2").is_none());
    }

    /// Every way through the dialogue leads to the start of the mission.
    #[test]
    fn the_dialogue_always_reaches_the_mission() {
        let s = Script::load();
        let mut open = vec![(s.start.clone(), 0)];
        let mut ends = 0;
        while let Some((id, n)) = open.pop() {
            assert!(n < 50, "it goes round in circles");
            let l = &s.lines[&id];
            assert!(l.speaker == "spy" || l.speaker == "supervisor");
            if l.end || l.next.is_empty() {
                assert!(l.end, "{id} leads nowhere");
                ends += 1;
                continue;
            }
            open.extend(s.choices(&id, &[]).into_iter().map(|c| (c.clone(), n + 1)));
        }
        assert_eq!(ends, 3);
    }
}
