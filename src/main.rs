// Isla Mesozoica - an island ecosystem you watch, steer the camera over and fast-forward.

mod noise;
mod parts;
mod render;
mod ruins;
mod ruins_art;
mod wildfire_art;
mod history;
mod sim;
mod smallgame;
mod spatial;
mod species;
mod spy_tips;
mod keep;
mod killer_music;
mod killer_ui;
mod battle_ui;
mod spy_ui;
mod track;
mod audio;
mod clock;
mod sprites;
mod terrain;

use sim::spy::commando::squad::Setup;
use macroquad::prelude::*;
use render::*;
use sim::*;
use species::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use terrain::*;

const TITLE: &str = "Isla Mesozoica";
const SPEEDS: [f32; 4] = [1.0, 2.0, 4.0, 8.0];
/// How many copies of the island the forecast runs side by side: one per CPU core (3 at least, for a
/// fair spread; 8 at most). The browser has no threads, so it runs 3, one after another.
fn forecast_runs() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::available_parallelism().map_or(3, |n| n.get()).clamp(3, 8)
    }
    #[cfg(target_arch = "wasm32")]
    {
        3
    }
}

/// A change made on screen while the island skips ahead on its own thread (desktop): it is made to the
/// island on screen at once, and passed to the skipping island to make there too.
#[derive(Clone)]
enum Edit {
    Bookmark(u32),
    Name(u32, String),
    Log(String, (u8, u8, u8)),
    /// Story nudges off (true) or on.
    Hush(bool),
}

fn apply_edit(w: &mut World, e: &Edit) {
    match e {
        Edit::Bookmark(id) => w.toggle_bookmark(*id),
        Edit::Name(id, n) => {
            if n.is_empty() {
                w.names.remove(id);
            } else {
                w.names.insert(*id, n.clone());
            }
        }
        Edit::Log(t, c) => w.push_log(t.clone(), *c),
        Edit::Hush(on) => w.stories.hush = *on,
    }
}

/// Skipping ahead (N/M) on the desktop: the island runs flat out on a thread of its own (each step
/// itself sharing work across the other cores), while the window keeps drawing at full speed from a copy
/// it refreshes ten times a second.
#[cfg(not(target_arch = "wasm32"))]
struct Skip {
    handle: Option<std::thread::JoinHandle<World>>,
    shared: Arc<SkipShared>,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct SkipShared {
    steps: std::sync::atomic::AtomicUsize,
    stop: std::sync::atomic::AtomicBool,
    view: std::sync::Mutex<Option<World>>,
    edits: std::sync::Mutex<Vec<Edit>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Play,
    Screenshot,
    SelfTest,
    SoundLoad,
    Bench,
}

#[derive(Default)]
struct Input {
    /// I: hide or show the whole interface; O: the menu for hiding parts of it.
    hide_ui: bool,
    ui_menu: bool,
    /// Q: the Night light panel.
    night: bool,
    pan: Vec2,
    zoom_steps: f32,
    zoom_at: Option<Vec2>,
    wheel: f32,
    click: Option<Vec2>,
    drag: Vec2,
    pause: bool,
    speed: Option<usize>,
    skip: Option<render::SkipTo>,
    follow: bool,
    escape: bool,
    scent: bool,
    next_of_species: bool,
    new_island: bool,
    rename: bool,
    bookmark: bool,
    save: bool,
    window: Option<Window>,
    /// 0 resources, 1 scent, 2 herds, 3 territories
    overlay: Option<u8>,
    mute: bool,
    /// Z: the life story of the animal selected; C: the island's stories.
    life: bool,
    stories: bool,
    save_game: bool,
    load_game: bool,
}

struct DragState {
    down_at: Option<Vec2>,
    last: Vec2,
    dragging: bool,
    /// The gap between two fingers last frame, while pinching to zoom on a touch screen.
    pinch: Option<f32>,
}

/// `tod` is the island's time of day (N skips to nighttime by day, and to daytime at night).
fn read_input(drag: &mut DragState, tod: f32) -> Input {
    let mut inp = Input::default();
    let mut pan = Vec2::ZERO;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        pan.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        pan.x += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        pan.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        pan.y += 1.0;
    }
    inp.pan = pan;
    let (_, wy) = mouse_wheel();
    if wy != 0.0 {
        inp.wheel = wy.signum();
        inp.zoom_steps = wy.signum();
        let (mx, my) = mouse_position();
        inp.zoom_at = Some(vec2(mx, my));
    }
    if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
        inp.zoom_steps += 1.0;
    }
    if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
        inp.zoom_steps -= 1.0;
    }
    let m = vec2(mouse_position().0, mouse_position().1);
    if is_mouse_button_pressed(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Right) {
        drag.down_at = Some(m);
        drag.last = m;
        drag.dragging = false;
    }
    if let Some(start) = drag.down_at {
        if (m - start).length() > 5.0 {
            drag.dragging = true;
        }
        if drag.dragging {
            inp.drag = m - drag.last;
        }
        drag.last = m;
    }
    if is_mouse_button_released(MouseButton::Left) {
        if !drag.dragging && drag.down_at.is_some() {
            inp.click = Some(m);
        }
        drag.down_at = None;
    }
    if is_mouse_button_released(MouseButton::Right) {
        drag.down_at = None;
    }
    // two fingers: pinch to zoom about the point between them (and neither pan nor tap)
    let t = touches();
    if t.len() >= 2 {
        let (a, b) = (t[0].position, t[1].position);
        let gap = a.distance(b);
        if let Some(prev) = drag.pinch {
            if prev > 1.0 && gap > 1.0 {
                inp.zoom_steps += (gap / prev).ln() / 1.18f32.ln();
                inp.zoom_at = Some((a + b) * 0.5);
            }
        }
        drag.pinch = Some(gap);
        drag.dragging = true;
        inp.drag = Vec2::ZERO;
        inp.click = None;
    } else {
        drag.pinch = None;
    }
    inp.pause = is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::P);
    for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4].iter().enumerate() {
        if is_key_pressed(*key) {
            inp.speed = Some(k);
        }
    }
    for (k, key) in [KeyCode::N, KeyCode::M, KeyCode::Comma, KeyCode::Period].iter().enumerate() {
        if is_key_pressed(*key) {
            inp.skip = Some(render::skips(tod)[k]);
        }
    }
    inp.follow = is_key_pressed(KeyCode::F);
    inp.escape = is_key_pressed(KeyCode::Escape);
    inp.scent = is_key_pressed(KeyCode::T);
    if is_key_pressed(KeyCode::V) {
        inp.overlay = Some(0);
    }
    if is_key_pressed(KeyCode::Y) {
        inp.overlay = Some(2);
    }
    if is_key_pressed(KeyCode::U) {
        inp.overlay = Some(3);
    }
    inp.mute = is_key_pressed(KeyCode::X);
    inp.life = is_key_pressed(KeyCode::Z);
    inp.stories = is_key_pressed(KeyCode::C);
    inp.hide_ui = is_key_pressed(KeyCode::I);
    inp.ui_menu = is_key_pressed(KeyCode::O);
    inp.night = is_key_pressed(KeyCode::Q);
    inp.save_game = is_key_pressed(KeyCode::F6);
    inp.load_game = is_key_pressed(KeyCode::F9);
    inp.next_of_species = is_key_pressed(KeyCode::Tab);
    inp.new_island = is_key_pressed(KeyCode::F5);
    inp.rename = is_key_pressed(KeyCode::E);
    inp.bookmark = is_key_pressed(KeyCode::B);
    inp.save = is_key_pressed(KeyCode::K);
    if is_key_pressed(KeyCode::H) {
        inp.window = Some(Window::Elders);
    }
    if is_key_pressed(KeyCode::L) {
        inp.window = Some(Window::Bookmarks);
    }
    if is_key_pressed(KeyCode::J) {
        inp.window = Some(Window::History);
    }
    if is_key_pressed(KeyCode::G) {
        inp.window = Some(Window::Forecast);
    }
    inp
}

const SAVE_FILE: &str = "isla_save.bin";

/// The save sits beside the game's program, so it is found however the game is started.
fn save_path() -> std::path::PathBuf {
    // (ISLA_SAVE points tests at a scratch file so a real save is never touched)
    if let Ok(p) = std::env::var("ISLA_SAVE") {
        return p.into();
    }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(SAVE_FILE))).unwrap_or_else(|| SAVE_FILE.into())
}
#[cfg(not(target_arch = "wasm32"))]
fn read_save_bytes() -> Option<Vec<u8>> {
    std::fs::read(save_path()).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_save_bytes(out: &[u8]) -> Result<(), String> {
    let path = save_path();
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, out).and_then(|_| std::fs::rename(&tmp, &path)).map_err(|e| e.to_string())
}

/// The other things kept beside the island's save (The Spy's Tale's run, 1, its toolbar, 2, and the tips learned, 4). An empty one is none.
#[cfg(not(target_arch = "wasm32"))]
fn slot_path(slot: u32) -> std::path::PathBuf {
    save_path().with_file_name(["", "isla_spy_run.bin", "isla_spy_toolbar.json", "isla_spy_loaded.bin", "isla_spy_tips.json", "isla_spy_tracking.txt", "isla_spy_sound_marks.txt", "isla_spy_last_run.bin", "isla_victory_theme.txt", "isla_spy_room_pack.json", "isla_spy_room_foes.json", "isla_spy_room_pulses.txt", "isla_spy_room_who.txt", "isla_poacher_run.bin", "isla_poacher_toolbar.json"][slot as usize])
}

#[cfg(not(target_arch = "wasm32"))]
fn read_slot(slot: u32) -> Option<Vec<u8>> {
    std::fs::read(slot_path(slot)).ok().filter(|b| !b.is_empty())
}

#[cfg(not(target_arch = "wasm32"))]
fn write_slot(slot: u32, out: &[u8]) -> bool {
    let path = slot_path(slot);
    if out.is_empty() {
        return std::fs::remove_file(&path).is_ok();
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, out).and_then(|_| std::fs::rename(&tmp, &path)).is_ok()
}

#[cfg(target_arch = "wasm32")]
fn read_slot(slot: u32) -> Option<Vec<u8>> {
    let n = unsafe { isla_slot_len(slot) };
    if n <= 0 {
        return None;
    }
    let mut v = vec![0u8; n as usize];
    unsafe { isla_slot_get(slot, v.as_mut_ptr(), n as u32) };
    Some(v)
}

#[cfg(target_arch = "wasm32")]
fn write_slot(slot: u32, out: &[u8]) -> bool {
    unsafe { isla_slot_put(slot, out.as_ptr(), out.len() as u32) == 1 }
}

// In the browser the save lives in the page's own storage (IndexedDB), kept by the page's script:
// it reads the save before the game starts and stores each new one in the background.
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn isla_save_put(ptr: *const u8, len: u32) -> i32;
    fn isla_save_len() -> i32;
    fn isla_save_get(ptr: *mut u8, len: u32);
    fn isla_slot_put(slot: u32, ptr: *const u8, len: u32) -> i32;
    fn isla_slot_len(slot: u32) -> i32;
    fn isla_slot_get(slot: u32, ptr: *mut u8, len: u32);
    fn isla_run_out(ptr: *const u8, len: u32, day: u32);
    fn isla_run_in();
    fn isla_run_said() -> i32;
    fn isla_leaving() -> i32;
}

// A run as a file on the person's own computer. Only the browser needs it: elsewhere the run is a file already.
#[cfg(target_arch = "wasm32")]
fn file_out(run: &[u8], day: u32) {
    unsafe { isla_run_out(run.as_ptr(), run.len() as u32, day) }
}
#[cfg(target_arch = "wasm32")]
fn file_in() {
    unsafe { isla_run_in() }
}
/// What came of it: 1 written, 2 not written, 3 not one of ours, 4 one read (it is in slot 3). Told once.
#[cfg(target_arch = "wasm32")]
fn file_said() -> i32 {
    unsafe { isla_run_said() }
}
/// Whether the page is being closed or hidden, and this may be the last frame.
#[cfg(target_arch = "wasm32")]
fn page_leaving() -> bool {
    unsafe { isla_leaving() != 0 }
}
#[cfg(not(target_arch = "wasm32"))]
fn file_out(_: &[u8], _: u32) {}
#[cfg(not(target_arch = "wasm32"))]
fn file_in() {}
#[cfg(not(target_arch = "wasm32"))]
fn file_said() -> i32 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn page_leaving() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn read_save_bytes() -> Option<Vec<u8>> {
    let n = unsafe { isla_save_len() };
    if n <= 0 {
        return None;
    }
    let mut v = vec![0u8; n as usize];
    unsafe { isla_save_get(v.as_mut_ptr(), n as u32) };
    Some(v)
}

#[cfg(target_arch = "wasm32")]
fn write_save_bytes(out: &[u8]) -> Result<(), String> {
    if unsafe { isla_save_put(out.as_ptr(), out.len() as u32) } == 1 {
        Ok(())
    } else {
        Err("this browser won't let the page store it".into())
    }
}

const SAVE_MAGIC: &[u8; 8] = b"ISLASAVE";
const SAVE_VERSION: u32 = 12; // 12: sleep and the 30-minute day; 11: fears of species 17-19 (phobia widened to 32 bits); 10: wave 3 (Stegosaurus, Pachycephalosaurus, Carnotaurus); 9: wave 2 (Triceratops, Protoceratops, Struthiomimus, Deinosuchus); 8: wave 1 (plant kinds, recolonisation, small game); 7: island 50% bigger (529 x 372 cells); 2: Utahraptor, Troodon, boulders, searching; 3: panic; 4: panic from wounds; 5: Velociraptor, Psittacosaurus; 6: sneaking and ambush charges, pack leaders, leaf litter

#[derive(serde::Serialize, serde::Deserialize)]
struct SaveMeta {
    version: u32,
    cam: (f32, f32, f32),
    selected: Option<u32>,
    speed: usize,
}

/// The bytes of a save.
fn island_bytes(meta: &SaveMeta, world: &World) -> Result<Vec<u8>, String> {
    let put = |out: &mut Vec<u8>, r: bincode::Result<Vec<u8>>| r.map(|b| out.extend_from_slice(&b)).map_err(|e| e.to_string());
    let mut out = SAVE_MAGIC.to_vec();
    put(&mut out, bincode::serialize(&(meta, world)))?;
    // the history goes after the world, where older versions of the game ignore it
    put(&mut out, bincode::serialize(&world.history))?;
    // and the rain ponds after it
    put(&mut out, bincode::serialize(&world.pools))?;
    // and who knows whom after those
    put(&mut out, bincode::serialize(&world.ties_out()))?;
    // and their temperaments after that
    put(&mut out, bincode::serialize(&world.tempers_out()))?;
    // and the buildings and favourite sleeping places after those
    put(&mut out, bincode::serialize(&(world.nav.as_ref().map(|n| &n.ruins), world.dens_out())))?;
    // and the animals' life stories after those
    put(&mut out, bincode::serialize(&world.stories))?;
    // and the piers after those
    put(&mut out, bincode::serialize(&world.nav.as_ref().map_or(Vec::new(), |n| n.ruins.piers.clone())))?;
    // and the aeroplanes after those
    put(&mut out, bincode::serialize(&world.nav.as_ref().map_or(Vec::new(), |n| n.ruins.planes.clone())))?;
    // and the broken portal after those
    put(&mut out, bincode::serialize(&world.nav.as_ref().and_then(|n| n.ruins.portal)))?;
    // and its fires after that
    put(&mut out, bincode::serialize(&world.fires_out()))?;
    // and what gave the animals their injuries after those
    put(&mut out, bincode::serialize(&world.harms_out()))?;
    Ok(out)
}

fn read_save() -> Result<(SaveMeta, World), String> {
    island_from(&read_save_bytes().ok_or_else(|| "no saved island yet (press F6 to save one)".to_string())?)
}

/// An island from the bytes of a save.
fn island_from(bytes: &[u8]) -> Result<(SaveMeta, World), String> {
    if bytes.len() < 8 || &bytes[..8] != SAVE_MAGIC {
        return Err("the save file isn't an island save".into());
    }
    let mut body = std::io::Cursor::new(&bytes[8..]);
    let (meta, mut world): (SaveMeta, World) = bincode::deserialize_from(&mut body).map_err(|_| "the save was made by a different version of the game".to_string())?;
    if meta.version != SAVE_VERSION {
        return Err("the save was made by a different version of the game".into());
    }
    // the island's history follows the world (saves from before it existed have none: it starts afresh)
    let rest = &bytes[8 + body.position() as usize..];
    let mut tail = std::io::Cursor::new(rest);
    let mut tempers = (Vec::new(), Vec::new());
    let mut fires = None;
    let mut harms = Vec::new();
    if let Ok(h) = bincode::deserialize_from::<_, history::History>(&mut tail) {
        world.history = h;
        // then the rain ponds (saves from before them have none)
        if let Ok(p) = bincode::deserialize_from::<_, Vec<sim::Pool>>(&mut tail) {
            world.pools = p;
            // then who knows whom (saves from before that have none: they get to know each other afresh)
            if let Ok(t) = bincode::deserialize_from::<_, Vec<(u32, sim::bonds::Ties)>>(&mut tail) {
                world.ties_in(t);
                // then their temperaments
                if let Ok(t) = bincode::deserialize_from(&mut tail) {
                    tempers = t;
                    // then its buildings, and the animals' favourite sleeping places (an island from before there
                    // were any stays without)
                    if let Ok((ruins, dens)) = bincode::deserialize_from::<_, (Option<ruins::Ruins>, sim::indoors::Dens)>(&mut tail) {
                        // then the life stories (an island from before there were any begins them where it is)
                        if let Ok(s) = bincode::deserialize_from(&mut tail) {
                            world.stories = s;
                        }
                        // (and the piers: none on an island from before those; the aeroplanes likewise; and the broken portal)
                        let piers = bincode::deserialize_from(&mut tail).unwrap_or_default();
                        let planes = bincode::deserialize_from(&mut tail).unwrap_or_default();
                        let portal = bincode::deserialize_from(&mut tail).unwrap_or_default();
                        // (and its fires: none on an island from before 28 Dec 2026)
                        fires = bincode::deserialize_from(&mut tail).ok();
                        // (and what hurt whom: not known on one from before 2 Jan 2027)
                        harms = bincode::deserialize_from(&mut tail).unwrap_or_default();
                        if let Some(mut r) = ruins {
                            (r.piers, r.planes, r.portal) = (piers, planes, portal);
                            world.build(r);
                            world.dens_in(dens);
                        }
                    }
                }
            }
        }
    }
    // (animals from saves before temperament get one of their own)
    world.tempers_in(tempers.0, tempers.1);
    if let Some(f) = fires {
        world.fires_in(f);
    }
    world.harms_in(harms);
    Ok((meta, world))
}

struct ForecastJob {
    days: u32,
    progress: Arc<AtomicU32>,
    #[cfg(not(target_arch = "wasm32"))]
    handles: Vec<std::thread::JoinHandle<Vec<DaySample>>>,
    #[cfg(target_arch = "wasm32")]
    runs: Vec<sim::ForecastRun>,
}

struct Game {
    world: World,
    art: Art,
    cam: Cam,
    view: View,
    paused: bool,
    /// The Tracking Test: whether what the hunters know is drawn, and whom the view stays with.
    minds: bool,
    with: Option<u32>,
    /// The battle room: how its screen is set, and which battle comes next.
    looks: battle_ui::Looks,
    battles: u64,
    /// Sounds of the controls to play this frame, by name (`Audio::cue`).
    cues: Vec<&'static str>,
    /// Mission Control's word of the hunter killers, while it runs across the top.
    wire: Option<killer_ui::Wire>,
    speed: usize,
    acc: f32,
    ff_left: usize,
    ff_total: usize,
    ff_to: render::SkipTo,
    t: f32,
    job: Option<ForecastJob>,
    runs: Vec<Vec<DaySample>>,
    run_days: u32,
    #[cfg(not(target_arch = "wasm32"))]
    skip: Option<Skip>,
    teller: Teller,
    /// This is the island that the last run of The Spy's Tale was on, so what becomes of the animals he hurt can still be seen.
    spys: bool,
}

/// What the storyteller has already told the person watching.
#[derive(Default)]
struct Teller {
    /// Tales up to this time have been told or passed over, and the last dawn told of.
    told: f32,
    dawn: u32,
    /// When the last nudge and the last crossing were shown (seconds of play), and the animals told of in
    /// crossings, with when.
    nudged: f32,
    crossed: f32,
    looked: f32,
    met: Vec<(u32, f32)>,
    /// The last fire told of, and the last told to be out (when each began).
    fire: Option<f32>,
    fire_out: Option<f32>,
    /// Grudges told of: the time of the last, on the island's clock, and of its notice.
    rage: f32,
    raged: f32,
}

impl Game {
    fn new(seed: u32) -> Game {
        let world = World::new(seed);
        let art = Art::new(&world);
        let mut cam = Cam::new();
        cam.x = world.stage_x;
        cam.y = world.stage_y;
        Game {
            world,
            art,
            cam,
            view: View { show_scent: false, show_resources: false, show_herds: false, show_territories: false, selected: None, follow: false, hud_drawn: [false; 4], window: Window::None, renaming: None, scroll: 0, hist_tab: 0, hist_hide: [false; NSP], hist_log: false, ui_hidden: UI_HIDDEN_AT_START, ui_all_hidden: false, ui_menu: false, ui_hint_at: -100.0, phone: false, phone_list: false, phone_stats: false, confirm_new: false, night_panel: false, night_light: NIGHT_LIGHT, night_hold: false, night_slider: None, night_drag: false, life: None, page: 0.0, page_max: 0.0, notice: None },
            minds: true,
            with: None,
            looks: Default::default(),
            battles: 1,
            paused: false,
            speed: 0,
            acc: 0.0,
            ff_left: 0,
            cues: Vec::new(),
            wire: None,
            ff_total: 0,
            ff_to: render::SkipTo::Daytime,
            t: 0.0,
            job: None,
            runs: Vec::new(),
            run_days: 0,
            #[cfg(not(target_arch = "wasm32"))]
            skip: None,
            teller: Teller::default(),
            spys: false,
        }
    }

    /// Opens an animal's life story, living or dead.
    fn open_life(&mut self, id: u32) {
        self.view.life = Some(id);
        self.view.page = 0.0;
        self.view.window = Window::Life;
    }

    /// Sets out one of the storyteller's pages or notices for a picture (ISLA_STORY).
    fn stage_story(&mut self, what: &str) {
        self.view.page = std::env::var("ISLA_PAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        self.view.page_max = self.view.page;
        let w = &self.world;
        let rich = |dead: bool| {
            let lives = w.stories.lives.values().filter(|l| l.end.is_some() == dead && (!dead || !w.heirs(l.id).is_empty()));
            lives.max_by_key(|l| (l.moments.len(), l.id)).map(|l| l.id)
        };
        let notice = |head: &str, text: String, go: Go| Some(Notice { head: head.into(), text, go, at: 0.0, stay: 1.0e6 });
        match what {
            "stories" => self.view.window = Window::Stories,
            "life" | "death" => {
                self.view.life = rich(what == "death");
                self.view.window = Window::Life;
            }
            "nudge" => {
                if let Some(t) = w.stories.tales.iter().max_by(|a, b| a.score.total_cmp(&b.score)) {
                    self.view.notice = notice("Elsewhere on the island", w.tale_text(t).unwrap_or_default(), Go::Animal(t.id, t.what.x, t.what.y));
                }
            }
            "crossing" => {
                let met = w.creatures.iter().find_map(|c| w.crossing(c.id, |_| false).map(|x| (c.id, x)));
                if let Some((id, (o, text))) = met {
                    self.view.notice = notice("Crossing paths", text, Go::Life(o));
                    self.select(id);
                }
            }
            _ => {}
        }
        if what != "dawn" {
            self.teller.dawn = self.world.stories.dawns.front().map_or(0, |d| d.day);
        }
    }

    /// The storyteller: a quiet notice when something that matters happens out of sight, when the animal being
    /// followed meets one with a past, and at dawn. One notice at a time, never while skipping ahead.
    fn tell(&mut self) {
        let now = self.t;
        if self.view.notice.as_ref().map_or(false, |n| now - n.at > n.stay) {
            self.view.notice = None;
        }
        if self.ff_left > 0 || self.paused {
            return;
        }
        let w = &self.world;
        let st = &w.stories;
        let show = |head: String, text: String, go: Go, stay: f32| Some(Notice { head, text, go, at: now, stay });
        // a wildfire (Jon, 2 Jan 2027): told of at once, whether nudges are on or off, and until it is out, unless it is closed
        let burning = self.view.notice.as_ref().map_or(false, |n| n.go == Go::Fire);
        if let Some(news) = w.fire_news() {
            let since = Some(w.wild.now.since);
            if self.teller.fire != since {
                self.teller.fire = since;
                self.view.notice = show("Wildfire!".into(), news, Go::Fire, f32::MAX);
                self.cues.push("story_danger");
                return;
            }
            if let Some(n) = self.view.notice.as_mut().filter(|_| burning) {
                n.text = news;
                return;
            }
        } else if let Some(l) = w.wild.last.as_ref().filter(|l| self.teller.fire == Some(l.since) && self.teller.fire_out != Some(l.since)) {
            self.teller.fire_out = Some(l.since);
            let words = l.words();
            self.view.notice = show("The wildfire is out".into(), format!("In all {words}."), Go::Fire, 14.0);
            return;
        } else if burning {
            return;
        }
        // dawn: what happened in the night (after a skip, of the last night only)
        if let Some(d) = st.dawns.front().filter(|d| d.day != self.teller.dawn) {
            let first = self.teller.dawn == 0 && d.day != w.day();
            self.teller.dawn = d.day;
            self.teller.told = w.time;
            if !first {
                let n = d.told.len();
                let titles = d.told.iter().take(2).map(|t| t.title.clone()).collect::<Vec<_>>().join("; ");
                self.view.notice = show(
                    "While you were watching".into(),
                    format!("Dawn of day {}: {} from the night. {}{}", d.day, if n == 1 { "a story".into() } else { format!("{} stories", n) }, titles, if n > 2 { "..." } else { "." }),
                    Go::Stories,
                    25.0,
                );
                self.teller.nudged = now;
                self.cues.push("story_dawn");
                return;
            }
        }
        if self.view.notice.is_some() || self.view.window != Window::None {
            return;
        }
        if st.hush {
            self.teller.told = w.time;
            return;
        }
        // somebody has set out after an enemy (Jon, 2 Jan 2027): at most one in half a minute
        if now - self.teller.raged > 30.0 || self.teller.raged == 0.0 {
            let fresh = w.rages.iter().rev().take_while(|r| r.t > self.teller.rage && w.time - r.t < 45.0);
            if let Some((r, (text, x, y))) = fresh.filter_map(|r| Some((*r, w.rage_news(r)?))).next() {
                self.view.notice = show("A grudge".into(), text, Go::Animal(r.id, x, y), 16.0);
                (self.teller.rage, self.teller.raged) = (r.t, now);
                self.cues.push("story_danger");
                return;
            }
        }
        // elsewhere on the island: the strongest tale since the last look, at most one in a minute and a half
        let gap = now - self.teller.nudged;
        if gap > 90.0 {
            // (a tale more than three minutes old waits for dawn)
            let from = self.teller.told.max(w.time - 180.0);
            let best = st
                .tales
                .iter()
                .rev()
                .take_while(|t| t.what.t > from)
                .filter(|t| t.score >= sim::stories::NUDGE && Some(t.id) != self.view.selected && (t.what.who == 0 || Some(t.what.who) != self.view.selected))
                .max_by(|a, b| a.score.total_cmp(&b.score));
            if let Some((t, text)) = best.and_then(|t| w.tale_text(t).map(|x| (*t, x))) {
                self.view.notice = show("Elsewhere on the island".into(), text, Go::Animal(t.id, t.what.x, t.what.y), 16.0);
                self.teller.nudged = now;
                self.teller.told = w.time;
                self.cues.push(t.what.kind.sound());
                return;
            }
            self.teller.told = w.time;
        }
        // crossing paths, looked for twice a second
        if self.view.follow && now - self.teller.looked > 0.5 && now - self.teller.crossed > 40.0 {
            self.teller.looked = now;
            self.teller.met.retain(|m| now - m.1 < 900.0);
            let met = &self.teller.met;
            if let Some((id, text)) = self.view.selected.and_then(|id| w.crossing(id, |o| met.iter().any(|m| m.0 == o))) {
                self.view.notice = show("Crossing paths".into(), text, Go::Life(id), 14.0);
                self.teller.met.push((id, now));
                self.teller.crossed = now;
                self.cues.push("story_crossing");
            }
        }
    }

    fn select(&mut self, id: u32) {
        self.view.selected = Some(id);
        self.view.follow = true;
        if let Some(c) = self.world.get(id) {
            self.cam.x = c.x;
            self.cam.y = c.y;
            self.cam.target_zoom = self.cam.target_zoom.max(0.9);
        }
    }

    fn select_next_of(&mut self, sp: usize) {
        let cur = self.view.selected;
        let list: Vec<u32> = self.world.creatures.iter().filter(|c| c.sp == sp).map(|c| c.id).collect();
        if list.is_empty() {
            return;
        }
        let pos = cur.and_then(|id| list.iter().position(|&x| x == id)).map(|p| (p + 1) % list.len()).unwrap_or(0);
        self.select(list[pos]);
    }

    fn start_forecast(&mut self, days: u32) {
        if self.job.is_some() {
            return;
        }
        let progress = Arc::new(AtomicU32::new(0));
        #[cfg(not(target_arch = "wasm32"))]
        let mut handles = Vec::new();
        #[cfg(target_arch = "wasm32")]
        let mut runs = Vec::new();
        for r in 0..forecast_runs() {
            let w = self.world.clone();
            let seed = (self.world.time as u64) * 7919 + r as u64 * 104729 + 17;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let p = progress.clone();
                handles.push(std::thread::spawn(move || forecast(w, days * 24, seed, p)));
            }
            #[cfg(target_arch = "wasm32")]
            runs.push(sim::ForecastRun::new(w, days * 24, seed));
        }
        self.runs.clear();
        #[cfg(not(target_arch = "wasm32"))]
        let job = ForecastJob { days, progress, handles };
        #[cfg(target_arch = "wasm32")]
        let job = ForecastJob { days, progress, runs };
        self.job = Some(job);
    }

    #[cfg(target_arch = "wasm32")]
    fn poll_forecast(&mut self) {
        // no threads in the browser: run the forecast in slices of about 10 ms per frame
        let Some(job) = self.job.as_mut() else { return };
        let t0 = crate::clock::Instant::now();
        while t0.elapsed().as_secs_f32() < 0.010 {
            let Some(run) = job.runs.iter_mut().find(|r| !r.done) else { break };
            let d = run.advance(60);
            job.progress.fetch_add(d, Ordering::Relaxed);
        }
        if job.runs.iter().all(|r| r.done) {
            let job = self.job.take().unwrap();
            self.run_days = job.days;
            self.runs = job.runs.into_iter().map(|r| r.take()).collect();
            self.edit(Edit::Log(format!("Forecast ready: {} day(s) ahead", self.run_days), (200, 220, 255)));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll_forecast(&mut self) {
        let done = self.job.as_ref().map_or(false, |j| j.handles.iter().all(|h| h.is_finished()));
        if done {
            let job = self.job.take().unwrap();
            self.run_days = job.days;
            self.runs = job.handles.into_iter().filter_map(|h| h.join().ok()).collect();
            self.edit(Edit::Log(format!("Forecast ready: {} day(s) ahead", self.run_days), (200, 220, 255)));
        }
    }

    fn save_selected(&mut self) {
        let Some(c) = self.view.selected.and_then(|id| self.world.get(id)).copied() else { return };
        let name = self.world.name_of(c.id, c.sp);
        let mut s = format!(
            "[Day {}] {} - {} {}, generation {}, age {:.1} days ({:.0}% of life){}\n",
            self.world.day(),
            name,
            if c.male { "male" } else { "female" },
            c.def().name,
            c.generation,
            c.age / DAY_SECONDS,
            c.life_frac() * 100.0,
            if c.washed { ", washed ashore" } else { "" }
        );
        for k in 0..6 {
            s += &format!("    {:13} {:>2.0}  (now {:.1})\n", STAT_NAMES[k], c.stats[k], c.stat(k));
        }
        s += &format!("    {:13} {:>4.1}\n\n", "Fearsomeness", c.fear());
        use std::io::Write;
        let ok = std::fs::OpenOptions::new().create(true).append(true).open("saved_creatures.txt").and_then(|mut f| f.write_all(s.as_bytes())).is_ok();
        let msg = if ok { format!("Saved {}'s stats to saved_creatures.txt", name) } else { "Could not save stats".to_string() };
        self.edit(Edit::Log(msg, (200, 230, 255)));
        if !self.world.is_bookmarked(c.id) {
            self.edit(Edit::Bookmark(c.id));
        }
    }

    /// Save the whole island (every animal, plant, nest, carcass, name, bookmark, the log, time and
    /// weather) plus the camera and selection to SAVE_FILE.
    fn save_game(&mut self) {
        if self.world.squad.is_some() {
            self.world.push_log("The battle room isn't saved".to_string(), (230, 200, 140));
            return;
        }
        if self.world.decoy.is_some() {
            self.world.push_log("The Tracking Test isn't saved".to_string(), (230, 200, 140));
            return;
        }
        let meta = SaveMeta { version: SAVE_VERSION, cam: (self.cam.x, self.cam.y, self.cam.target_zoom), selected: self.view.selected, speed: self.speed };
        let result = island_bytes(&meta, &self.world).and_then(|out| write_save_bytes(&out).map(|_| out.len()));
        let msg = match result {
            Ok(n) => {
                self.cues.push("ui_save");
                format!("Island saved (day {}, {} animals, {:.1} MB). F9 loads it.", self.world.day(), self.world.creatures.len(), n as f32 / 1_048_576.0)
            }
            Err(e) => format!("Could not save the island: {}", e),
        };
        self.edit(Edit::Log(msg, (200, 230, 255)));
    }

    /// Make a change to the island on screen, and to the skipping one if it is skipping ahead.
    fn edit(&mut self, e: Edit) {
        apply_edit(&mut self.world, &e);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(skip) = &self.skip {
            skip.shared.edits.lock().unwrap().push(e);
        }
    }

    /// Start skipping ahead `ff_total` steps on a thread of its own.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_skip(&mut self) {
        let shared = Arc::new(SkipShared::default());
        let sh = shared.clone();
        let mut w = self.world.clone();
        let total = self.ff_total;
        let handle = std::thread::spawn(move || with_cores(move || {
            let mut last = crate::clock::Instant::now();
            for k in 0..total {
                if sh.stop.load(Ordering::Relaxed) {
                    break;
                }
                w.go_on(DT);
                sh.steps.store(k + 1, Ordering::Relaxed);
                if last.elapsed().as_secs_f32() > 0.1 {
                    last = crate::clock::Instant::now();
                    for e in sh.edits.lock().unwrap().drain(..) {
                        apply_edit(&mut w, &e);
                    }
                    let mut v = sh.view.lock().unwrap();
                    if v.is_none() {
                        *v = Some(w.clone());
                    }
                }
            }
            for e in sh.edits.lock().unwrap().drain(..) {
                apply_edit(&mut w, &e);
            }
            w
        }));
        self.skip = Some(Skip { handle: Some(handle), shared });
    }

    /// Follow a skip in progress: show its latest copy of the island, and take the island back when it
    /// is done. Returns whether it is still skipping.
    #[cfg(not(target_arch = "wasm32"))]
    fn poll_skip(&mut self) -> bool {
        let Some(skip) = self.skip.as_mut() else { return false };
        self.ff_left = self.ff_total.saturating_sub(skip.shared.steps.load(Ordering::Relaxed)).max(1);
        if let Some(v) = skip.shared.view.lock().unwrap().take() {
            self.world = v;
        }
        if !skip.handle.as_ref().map_or(true, |h| h.is_finished()) {
            return true;
        }
        let h = skip.handle.take().unwrap();
        self.skip = None;
        self.ff_left = 0;
        if let Ok(w) = h.join() {
            self.world = w;
        }
        self.log_skipped();
        false
    }

    fn log_skipped(&mut self) {
        let msg = format!("Skipped ahead to day {}, {}", self.world.day(), render::clock_text(self.world.time_of_day()));
        self.world.push_log(msg, (200, 220, 255));
    }

    /// Stop a skip in progress where it is (loading another island replaces it anyway).
    fn cancel_skip(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(mut skip) = self.skip.take() {
            skip.shared.stop.store(true, Ordering::Relaxed);
            if let Some(h) = skip.handle.take() {
                let _ = h.join();
            }
        }
        self.ff_left = 0;
    }

    /// Load SAVE_FILE, replacing the current island. Returns false (and logs why) if it can't.
    fn load_game(&mut self) -> bool {
        match read_save() {
            Ok(r) => {
                self.cancel_skip();
                self.load_from(r)
            }
            Err(e) => {
                self.world.push_log(format!("Could not load a saved island: {}", e), (255, 190, 170));
                false
            }
        }
    }

    fn load_from(&mut self, (meta, mut world): (SaveMeta, World)) -> bool {
        world.sound_events.clear();
        let day = world.day();
        self.art = Art::new(&world);
        self.world = world;
        self.cam.x = meta.cam.0;
        self.cam.y = meta.cam.1;
        self.cam.target_zoom = meta.cam.2.clamp(self.cam.min_zoom, self.cam.max_zoom);
        self.cam.zoom = self.cam.target_zoom;
        self.view.selected = meta.selected.filter(|&id| self.world.get(id).is_some());
        self.view.follow = self.view.selected.is_some();
        self.view.window = Window::None;
        self.speed = meta.speed.min(SPEEDS.len() - 1);
        self.ff_left = 0;
        self.spys = false;
        self.job = None;
        self.runs.clear();
        self.view.notice = None;
        self.view.life = None;
        self.teller = Teller { told: self.world.time, dawn: self.world.stories.dawns.front().map_or(0, |d| d.day), nudged: self.t, crossed: self.t, ..Teller::default() };
        self.world.push_log(format!("Island loaded: day {}, {} animals", day, self.world.creatures.len()), (200, 230, 255));
        true
    }

    /// The Living Island takes over the island the spy died on, just as he left it.
    fn outlive_spy(&mut self) {
        let his = self.world.spy.as_ref().map_or(false, |s| s.tale().is_some());
        if his {
            // (his hunters go with him, and the camp with the tale)
            self.world.end_battle();
            self.world.camp = None;
        }
        self.world.spy = None;
        self.spys = true;
        self.speed = 0;
        self.acc = 0.0;
        self.cam.target_zoom = self.cam.zoom.clamp(self.cam.min_zoom, self.cam.max_zoom);
        self.view.ui_hint_at = get_time();
        self.teller = Teller { told: self.world.time, dawn: self.world.stories.dawns.front().map_or(0, |d| d.day), nudged: self.t, crossed: self.t, ..Teller::default() };
        let kept = read_save_bytes().is_some();
        self.world.push_log(format!("The island goes on without {}. F6 saves it{}", if his { "the Poacher" } else { "the spy" }, if kept { ", in place of the island you saved before" } else { "" }), (200, 230, 255));
        self.world.push_log("\"Your last run\", in the menu, opens the end screen again".into(), (200, 230, 255));
    }

    fn update(&mut self, inp: &Input, dt: f32) {
        self.t += dt;
        if inp.save_game {
            self.save_game();
        }
        if inp.load_game {
            self.load_game();
        }
        self.poll_forecast();
        let window_open = self.view.window != Window::None;
        if window_open && matches!(self.view.window, Window::Life | Window::Stories) {
            // a page of stories moves with a finger or the wheel
            self.view.page = (self.view.page - inp.drag.y - inp.wheel * 60.0).clamp(0.0, self.view.page_max);
        }
        let cam = &mut self.cam;
        let pan_speed = 900.0 / cam.zoom;
        let want = inp.pan * pan_speed;
        let k = (8.0 * dt).min(1.0);
        cam.vx += (want.x - cam.vx) * k;
        cam.vy += (want.y - cam.vy) * k;
        cam.x += cam.vx * dt;
        cam.y += cam.vy * dt;
        if inp.pan.length() > 0.0 || (inp.drag.length() > 0.0 && !window_open) {
            self.view.follow = false;
            self.with = None;
            self.looks.follows = false;
        }
        if !window_open {
            cam.x -= inp.drag.x / cam.zoom;
            cam.y -= inp.drag.y / cam.zoom;
        }
        let zoom_steps = if window_open { 0.0 } else { inp.zoom_steps };
        if window_open && inp.wheel != 0.0 {
            self.view.scroll = (self.view.scroll as i32 - inp.wheel as i32 * 3).max(0) as usize;
        }
        if zoom_steps != 0.0 {
            cam.target_zoom = (cam.target_zoom * 1.18f32.powf(zoom_steps)).clamp(cam.min_zoom, cam.max_zoom);
        }
        let zoom_at = if window_open { None } else { inp.zoom_at };
        let before = zoom_at.map(|p| cam.to_world(p.x, p.y));
        let zk = (10.0 * dt).min(1.0);
        cam.zoom += (cam.target_zoom - cam.zoom) * zk;
        if let (Some(p), Some(b)) = (zoom_at, before) {
            let after = cam.to_world(p.x, p.y);
            cam.x += b.x - after.x;
            cam.y += b.y - after.y;
        }
        cam.x = cam.x.clamp(0.0, WORLD_W);
        cam.y = cam.y.clamp(0.0, WORLD_H);

        if inp.pause {
            self.paused = !self.paused;
        }
        if let Some(s) = inp.speed {
            self.speed = s;
            self.paused = false;
        }
        if inp.scent {
            self.view.show_scent = !self.view.show_scent;
        }
        if let Some(k) = inp.overlay {
            self.toggle_overlay(k);
        }
        if inp.escape {
            if self.view.window != Window::None {
                self.view.window = Window::None;
            } else {
                self.view.selected = None;
                self.view.follow = false;
            }
        }
        if let Some(w) = inp.window {
            self.view.window = if self.view.window == w { Window::None } else { w };
            self.view.scroll = 0;
        }
        if inp.stories {
            self.view.window = if self.view.window == Window::Stories { Window::None } else { Window::Stories };
            self.view.page = 0.0;
        }
        if inp.life {
            if self.view.window == Window::Life {
                self.view.window = Window::None;
            } else if let Some(id) = self.view.selected {
                self.open_life(id);
            }
        }
        if inp.follow && self.view.selected.is_some() {
            self.view.follow = !self.view.follow;
        }
        if inp.next_of_species {
            let sp = self.view.selected.and_then(|id| self.world.get(id)).map(|c| c.sp).unwrap_or(0);
            self.select_next_of(sp);
        }
        if let Some(id) = self.view.selected {
            if inp.rename {
                self.view.renaming = Some(self.world.names.get(&id).cloned().unwrap_or_default());
            }
            if inp.bookmark {
                self.edit(Edit::Bookmark(id));
            }
            if inp.save {
                self.save_selected();
            }
        }
        if let Some(to) = inp.skip {
            self.skip_ahead(to);
        }

        #[cfg(not(target_arch = "wasm32"))]
        let skipping = self.poll_skip();
        #[cfg(target_arch = "wasm32")]
        let skipping = false;
        if skipping {
            // (the island is skipping ahead on its own thread; the window just draws its progress)
        } else if self.ff_left > 0 {
            // up to the original's chunk of steps, but never more than ~45 ms of work a frame, so the
            // window stays responsive while a big island skips ahead
            let t0 = crate::clock::Instant::now();
            let mut n = 0;
            let (world, left) = (&mut self.world, self.ff_left);
            with_cores(|| {
                while n < STEPS_PER_CHUNK.min(left) && (n == 0 || t0.elapsed().as_secs_f32() < 0.045) {
                    world.go_on(DT);
                    n += 1;
                }
            });
            self.ff_left -= n;
            if self.ff_left == 0 {
                self.log_skipped();
            }
        } else if !self.paused {
            self.acc += dt.min(0.1) * SPEEDS[self.speed];
            let (world, acc) = (&mut self.world, &mut self.acc);
            with_cores(|| {
                while *acc > 0.0 {
                    let step = acc.min(DT);
                    world.go_on(step);
                    *acc -= step;
                }
            });
        }
        self.art.update(&self.world, dt);

        if let Some(p) = Some(()).filter(|_| self.looks.follows && self.with.is_none() && !self.view.follow).and_then(|_| self.world.battle_heart()) {
            let k = (2.5 * dt).min(1.0);
            self.cam.x += (p.0 - self.cam.x) * k;
            self.cam.y += (p.1 - self.cam.y) * k;
        }
        if let Some(c) = self.with.filter(|_| self.world.watching() && !self.view.follow).and_then(|id| self.world.get(id)) {
            let k = (5.0 * dt).min(1.0);
            self.cam.x += (c.x - self.cam.x) * k;
            self.cam.y += (c.y - self.cam.y) * k;
        }
        if self.view.follow {
            if let Some(c) = self.view.selected.and_then(|id| self.world.get(id)) {
                let k = (5.0 * dt).min(1.0);
                self.cam.x += (c.x - self.cam.x) * k;
                self.cam.y += (c.y - self.cam.y) * k;
            }
        }
        if let Some(id) = self.view.selected {
            if self.world.get(id).is_none() {
                // it has died: its whole story, if it was being followed
                let followed = self.view.follow && self.world.stories.lives.get(&id).map_or(false, |l| l.end.is_some());
                self.view.selected = None;
                self.view.follow = false;
                if followed && self.view.window == Window::None && !self.view.ui_all_hidden {
                    self.open_life(id);
                    self.cues.push("story_life_end");
                }
            }
        }
        self.tell();
    }

    fn draw_hud_only(&mut self) -> HudOut {
        let speed = format!("Speed x{}", SPEEDS[self.speed]);
        let fc = ForecastView { running: None, runs: &self.runs, days: self.run_days, n_runs: forecast_runs() };
        draw_hud(&self.world, &self.art, &self.cam, &mut self.view, &speed, self.paused, None, None, &fc)
    }

    fn draw(&mut self, click: Option<Vec2>) -> HudOut {
        draw_world(&self.world, &self.art, &self.cam, &self.view, self.t);
        let click = if self.world.battle_room() { self.draw_battle(click) } else if self.world.watching() { self.draw_track_test(click) } else { click };
        let speed = format!("Speed x{}", SPEEDS[self.speed]);
        let ff = if self.ff_left > 0 { Some((1.0 - self.ff_left as f32 / self.ff_total as f32, self.ff_to)) } else { None };
        let running = self.job.as_ref().map(|j| (j.progress.load(Ordering::Relaxed), j.days * 24 * forecast_runs() as u32));
        let fc = ForecastView { running, runs: &self.runs, days: self.run_days, n_runs: forecast_runs() };
        draw_hud(&self.world, &self.art, &self.cam, &mut self.view, &speed, self.paused, ff, click, &fc)
    }

    /// The Tracking Test: a decoy on the island, and the hunter killers after him.
    fn track_test(&mut self) {
        if self.world.killers_wanted == 0 {
            self.world.killers_wanted = 2;
        }
        if !self.world.start_decoy() {
            self.world.push_log("There is nowhere to land a decoy on this island".to_string(), (230, 200, 140));
            return;
        }
        self.minds = true;
        self.wire = None;
        self.look_at(self.world.spy.as_ref().map_or(0, |s| s.id));
    }

    /// The battle room: a battle on the island at hand.
    fn battle_room(&mut self, setup: Setup) {
        self.battles += 1;
        self.wire = None;
        if !self.world.open_battle(setup, self.battles ^ (self.t * 1000.0) as u64) {
            self.world.push_log("There is no room for a battle on this island: try a new one (F5)".to_string(), (230, 200, 140));
            return;
        }
        let q = self.world.squad.as_mut().unwrap();
        q.heard = Some(Vec::new());
        self.view.selected = None;
        self.view.follow = false;
        self.with = None;
        self.looks.follows = true;
        if let Some(p) = self.world.battle_heart() {
            (self.cam.x, self.cam.y) = p;
        }
    }

    /// The battle room's own drawing over the island. What is left of the click is for the rest of the screen.
    fn draw_battle(&mut self, click: Option<Vec2>) -> Option<Vec2> {
        spy_ui::draw_shots(&self.world, &self.cam, self.t);
        killer_ui::draw_lights(&self.world, &self.cam, self.t);
        if self.looks.marks {
            battle_ui::draw_marks(&self.world, &self.cam);
        }
        if self.view.ui_all_hidden {
            return click;
        }
        let press = battle_ui::draw_panel(&self.world, &self.looks, click);
        let busy = self.ff_left > 0;
        match press {
            None => return click,
            Some(battle_ui::Press::Look(id)) => {
                self.look_at(id);
                self.looks.follows = false;
            }
            Some(battle_ui::Press::Follow) => {
                self.looks.follows = !self.looks.follows;
                self.with = None;
                self.view.follow = false;
            }
            Some(battle_ui::Press::Island) => {
                self.looks.follows = false;
                self.with = None;
                self.view.follow = false;
                (self.cam.x, self.cam.y) = (terrain::WORLD_W * 0.5, terrain::WORLD_H * 0.5);
                self.cam.target_zoom = (screen_width() / terrain::WORLD_W).min(screen_height() / terrain::WORLD_H).clamp(self.cam.min_zoom, self.cam.max_zoom);
            }
            Some(battle_ui::Press::Poacher) => {
                self.world.poacher_again();
            }
            Some(battle_ui::Press::Returns) => {
                if let Some(q) = self.world.squad.as_mut() {
                    q.returns = !q.returns;
                }
            }
            Some(battle_ui::Press::Marks) => self.looks.marks = !self.looks.marks,
            Some(battle_ui::Press::Groups(on)) => self.looks.groups = on,
            Some(battle_ui::Press::Small) => self.looks.small = !self.looks.small,
            Some(battle_ui::Press::Leave) => self.view.confirm_new = true,
            Some(battle_ui::Press::Begin(s)) if !busy => self.battle_room(s),
            Some(_) => {}
        }
        None
    }

    fn look_at(&mut self, id: u32) {
        if let Some(c) = self.world.get(id) {
            (self.cam.x, self.cam.y) = (c.x, c.y);
            self.cam.target_zoom = self.cam.target_zoom.max(0.5);
            self.view.selected = None;
            self.view.follow = false;
            self.with = Some(id);
        }
    }

    /// The Tracking Test's own drawing over the island. What is left of the click is for the rest of the screen.
    fn draw_track_test(&mut self, click: Option<Vec2>) -> Option<Vec2> {
        if self.minds {
            killer_ui::draw_views(&self.world, &self.cam);
            killer_ui::draw_signs(&self.world, &self.cam, self.t);
        }
        killer_ui::draw_lights(&self.world, &self.cam, self.t);
        if self.minds {
            killer_ui::draw_minds(&self.world, &self.cam, self.t);
        }
        if self.view.ui_all_hidden {
            return click;
        }
        let press = killer_ui::draw_panel(&self.world, self.minds, if self.wire.is_some() { killer_ui::WIRE_HIGH + 6.0 } else { 0.0 }, click);
        // (while the island skips ahead on its own thread, what is done to this copy of it would be lost)
        let busy = self.ff_left > 0;
        match press {
            None => return click,
            Some(killer_ui::Press::Minds) => self.minds = !self.minds,
            Some(killer_ui::Press::Prints) => self.world.many_prints = !self.world.many_prints,
            Some(killer_ui::Press::Look(id)) => self.look_at(id),
            Some(_) if busy => {}
            Some(killer_ui::Press::Shard) => self.world.decoy_shard(),
            Some(killer_ui::Press::Sleep(h)) => self.world.decoy_sleeps(h),
            Some(killer_ui::Press::Wake) => self.world.decoy_sleeps(0.0),
            Some(killer_ui::Press::Away) => self.world.decoy_moves(),
            Some(killer_ui::Press::Hunters(n)) => self.world.decoy_hunters(n),
            Some(killer_ui::Press::Nothing) => {}
        }
        None
    }

    /// Leave a skip under way where it has got to, and carry on from there.
    fn stop_skip(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(skip) = &self.skip {
            // (poll_skip then takes the island back)
            skip.shared.stop.store(true, Ordering::Relaxed);
            return;
        }
        self.ff_left = 0;
    }

    /// Skip ahead (the time buttons and keys), unless a skip is already running.
    fn skip_ahead(&mut self, to: render::SkipTo) {
        if self.ff_left == 0 {
            self.ff_to = to;
            match to {
                render::SkipTo::Daytime => self.cues.push("skip_to_day"),
                render::SkipTo::Nighttime => self.cues.push("skip_to_night"),
                render::SkipTo::Hours(_) => {}
            }
            self.ff_total = (to.seconds(self.world.time) / DT).round() as usize;
            self.ff_left = self.ff_total;
            #[cfg(not(target_arch = "wasm32"))]
            self.start_skip();
        }
    }

    fn toggle_overlay(&mut self, k: u8) {
        match k {
            0 => self.view.show_resources = !self.view.show_resources,
            1 => self.view.show_scent = !self.view.show_scent,
            2 => self.view.show_herds = !self.view.show_herds,
            _ => self.view.show_territories = !self.view.show_territories,
        }
    }

    fn apply(&mut self, click: Option<Vec2>, h: &HudOut) {
        if h.save_game {
            self.save_game();
        }
        if h.load_game {
            self.load_game();
        }
        if h.save_track {
            track::save_file();
        }
        if let Some(said) = track::saved() {
            self.world.push_log(said.into(), (200, 230, 255));
        }
        if let Some(k) = h.toggle {
            self.toggle_overlay(k);
        }
        if let Some(to) = h.skip {
            self.skip_ahead(to);
        }
        if h.stop_skip {
            self.stop_skip();
        }
        if h.close {
            self.view.window = Window::None;
        }
        if let Some(on) = h.hush {
            self.edit(Edit::Hush(on));
        }
        if let Some(id) = h.life {
            self.open_life(id);
        }
        if h.stories {
            self.view.window = Window::Stories;
            self.view.page = 0.0;
        }
        match h.go {
            Some(Go::Animal(id, x, y)) => {
                self.view.window = Window::None;
                if self.world.get(id).is_some() {
                    self.select(id);
                } else {
                    // (it has gone since: the place, and its story)
                    self.cam.x = x;
                    self.cam.y = y;
                    self.view.selected = None;
                    self.view.follow = false;
                    self.open_life(id);
                }
            }
            Some(Go::Life(id)) => self.open_life(id),
            Some(Go::Fire) => {
                let w = &self.world;
                if let Some((x, y)) = w.fire_front(false).or_else(|| w.fire_front(true)).or_else(|| w.wild.lit.first().map(|l| (l.0, l.1))) {
                    (self.cam.x, self.cam.y) = (x, y);
                    (self.view.selected, self.view.follow) = (None, false);
                }
            }
            Some(Go::Stories) => {
                self.view.window = Window::Stories;
                self.view.page = 0.0;
            }
            None => {}
        }
        if let Some(w) = h.open {
            self.view.window = if self.view.window == w { Window::None } else { w };
            self.view.scroll = 0;
        }
        if let Some(d) = h.forecast_days {
            self.start_forecast(d);
        }
        if let Some(sp) = h.jump_species {
            self.select_next_of(sp);
        }
        if let Some(p) = h.jump_to {
            self.cam.x = p.x;
            self.cam.y = p.y;
            self.view.follow = false;
        }
        if let Some(id) = h.select {
            self.select(id);
            self.view.window = Window::None;
        }
        if let Some(id) = self.view.selected {
            if h.rename {
                self.view.renaming = Some(self.world.names.get(&id).cloned().unwrap_or_default());
            }
            if h.bookmark {
                self.edit(Edit::Bookmark(id));
            }
            if h.save {
                self.save_selected();
            }
        }
        if let Some(p) = click {
            if !h.consumed && self.view.window == Window::None {
                let w = self.cam.to_world(p.x, p.y);
                let pick = self.world.creature_at(w.x, w.y, 14.0 / self.cam.zoom);
                self.view.selected = pick;
                self.view.follow = pick.is_some();
            }
        }
    }

    /// Typing a name: letters, digits, spaces; Enter keeps it, Esc cancels.
    fn typing(&mut self) {
        let Some(buf) = self.view.renaming.as_mut() else { return };
        while let Some(ch) = get_char_pressed() {
            if (ch.is_alphanumeric() || ch == ' ' || ch == '-' || ch == '\'') && buf.chars().count() < 24 {
                buf.push(ch);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            buf.pop();
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            let name = buf.trim().to_string();
            if let Some(id) = self.view.selected {
                self.edit(Edit::Name(id, name));
            }
            self.view.renaming = None;
        } else if is_key_pressed(KeyCode::Escape) {
            self.view.renaming = None;
        }
    }
}

#[cfg(windows)]
mod winwin {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    pub fn foreground() -> HWND {
        unsafe { GetForegroundWindow() }
    }
    /// Put our window behind the others without activating it, and give focus back.
    pub fn send_to_back(title: &str, previous: HWND) {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            if hwnd != 0 {
                SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            if previous != 0 && previous != hwnd {
                SetForegroundWindow(previous);
            }
        }
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn save_screenshot(path: &str) {
    let mut img = get_screen_data();
    for px in img.bytes.chunks_mut(4) {
        px[3] = 255;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    img.export_png(path);
}

struct TestStep {
    step: &'static str,
    passed: bool,
    detail: String,
}

fn write_results(path: &str, steps: &[TestStep]) {
    let mut s = String::from("{\"version\": 1, \"steps\": [");
    for (i, st) in steps.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push_str(&format!("{{\"step\": \"{}\", \"passed\": {}, \"detail\": \"{}\"}}", st.step, st.passed, json_escape(&st.detail)));
    }
    s.push_str("]}\n");
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, s);
}

fn window_conf() -> macroquad::conf::Conf {
    // (ISLA_SIZE=<width>x<height> for pictures of another shape)
    let size = std::env::var("ISLA_SIZE").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).unwrap_or((1440, 900));
    macroquad::conf::Conf {
        miniquad_conf: Conf { window_title: TITLE.to_string(), window_width: size.0, window_height: size.1, high_dpi: false, sample_count: 4, ..Default::default() },
        // far bigger batches than the default (10000 / 5000): every dinosaur is drawn from dozens of
        // shapes, and small batches meant hundreds of separate trips to the graphics card per frame
        draw_call_vertex_capacity: 60000,
        draw_call_index_capacity: 150000,
        ..Default::default()
    }
}

fn soak(days: f32) {
    with_cores(|| soak_inner(days))
}

/// `--terrain-stats <n>`: the reference island and n random ones side by side - land area, biomes,
/// fresh water and the resources set out on them - so the generator's spread can be checked.
fn terrain_stats(n: u32) {
    let row = |label: String, w: &World| {
        let t = &w.terrain;
        let cells = (GRID_W * GRID_H) as f32;
        let land = t.biome.iter().filter(|&&b| b != Biome::Ocean).count() as f32;
        let pct = |b: Biome| t.biome.iter().filter(|&&x| x == b).count() as f32 / land.max(1.0) * 100.0;
        let wc = |k: Water| t.water.iter().filter(|&&x| x == k).count();
        let kind = |k: u8| w.plants.iter().filter(|p| p.kind == k).count();
        println!(
            "{:<10} land {:5.1}% | coast {:4.1} plains {:4.1} jungle {:4.1} water {:4.1} high {:4.1} (% of land) | river {:5} lake {:5} pond {:4} ({:2} ponds) drink {:4} | fish {:4} crab {:4} trees {:4} rocks {:4}",
            label,
            land / cells * 100.0,
            pct(Biome::Coast),
            pct(Biome::Plains),
            pct(Biome::Jungle),
            pct(Biome::River),
            pct(Biome::Highlands),
            wc(Water::River),
            wc(Water::Lake),
            wc(Water::Seasonal),
            t.ponds.len(),
            t.water_points.len(),
            kind(sim::FISH),
            kind(sim::CRAB),
            w.trees.len(),
            w.rocks.len()
        );
    };
    let (q, rv, lk, pd, js) = terrain::reference_measures(20261217);
    let qs: Vec<String> = q.iter().map(|v| format!("{:.5}", v)).collect();
    std::fs::write("ref_elev_q.measured", format!("[{}]\n", qs.join(", "))).ok();
    println!("reference (classic, seed 20261217): river {} lake {} pond {} cells, jungle share of lowland {:.4}; heights written to ref_elev_q.measured", rv, lk, pd, js);
    row("reference".into(), &World::new_on(Terrain::generate_classic(20261217), 20261217));
    let t0 = crate::clock::Instant::now();
    let _ = Terrain::generate_natural(1);
    println!("(a natural island generates in {:.2} s)", t0.elapsed().as_secs_f32());
    for s in 1..=n {
        let seed = s.wrapping_mul(2_654_435_761) ^ 0x5eed;
        row(format!("seed {}", seed % 100000), &World::new(seed));
    }
}

/// `--lake-stats <n>`: the lakes on islands 1 to n, biggest first (cells / of them deep enough to swim in /
/// widest open water in cells), without setting anything out on the islands. ISLA_SEED=<n>: that one alone.
fn lake_stats(n: u32) {
    let one: Option<u32> = std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok());
    for seed in one.map_or(1..=n, |s| s..=s) {
        let t = Terrain::generate_natural(seed);
        let lakes: Vec<String> = t.lakes().iter().map(|l| format!("{}/{}/{:.0}", l.0, l.1, l.2)).collect();
        let c = |k: Water| t.water.iter().filter(|&&x| x == k).count();
        println!("seed {:<4} river {:5} lake {:5} pond {:4} | {}", seed, c(Water::River), c(Water::Lake), c(Water::Seasonal), lakes.join(" "));
    }
}

fn soak_inner(days: f32) {
    // ISLA_SEED=<n> starts a different island (for testing balance across several)
    let mut w = World::new(std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(20261217));
    w.probe_on = true;
    let mut spread = [(0.0f64, 0u64, 0u64); NSP];
    let mut fdist = [0u32; 5];
    let mut hungry_dryo: std::collections::HashMap<sim::State, u32> = std::collections::HashMap::new();
    let mut room = [(0.0f64, 0u64, 0u64); 3];
    let t_start = crate::clock::Instant::now();
    // ISLA_DT=<seconds> steps the soak at that size instead (the window steps at its frame time, e.g.
    // 1/60 s at x1, for checking that behaviour holds at small steps too)
    crate::clock::TIMING.store(std::env::var("ISLA_PROF").is_ok(), std::sync::atomic::Ordering::Relaxed);
    let step_dt = std::env::var("ISLA_DT").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0 && *v <= DT).unwrap_or(DT);
    // (wave 1) where each species spends its time: a heat map per species (one cell per 50 x 50 of
    // ground), sampled every 20 steps; ISLA_SOAK_MAPS=<folder> writes them out as pictures at the end
    let (mw, mh) = ((WORLD_W / CELL_SIZE) as usize, (WORLD_H / CELL_SIZE) as usize);
    let mut heat = vec![vec![0u32; mw * mh]; NSP];
    // per species, by day and by night: samples, asleep, resting, on watch, and total sleep need, fatigue, hunger
    let mut budget = [[[0.0f64; 7]; 2]; NSP];
    let mut doing: Vec<[std::collections::HashMap<State, u32>; 2]> = (0..NSP).map(|_| Default::default()).collect();
    let end = w.time + days * DAY_SECONDS;
    let quiet = std::env::var("ISLA_SOAK_FAST").is_ok();
    w.register_first();
    while w.time < end {
        // (a line of counts every hour of the island's clock)
        let d = w.hour();
        while w.hour() == d {
            w.step(step_dt);
            if quiet {
                continue;
            }
            if w.step_count % 20 == 0 {
                let dark = usize::from(w.night() > 0.5);
                for c in w.creatures.iter().filter(|c| c.alive) {
                    let b = &mut budget[c.sp][dark];
                    b[0] += 1.0;
                    b[1] += f64::from(c.state == State::Sleeping);
                    b[2] += f64::from(matches!(c.state, State::Resting | State::Roused));
                    b[3] += f64::from(c.state == State::Sentry);
                    b[4] += c.sleep_need as f64;
                    b[5] += c.fatigue as f64;
                    b[6] += c.hunger as f64;
                    *doing[c.sp][dark].entry(c.state).or_insert(0u32) += 1;
                    let (cx, cy) = (((c.x / CELL_SIZE) as usize).min(mw - 1), ((c.y / CELL_SIZE) as usize).min(mh - 1));
                    heat[c.sp][cy * mw + cx] += 1;
                }
            }
            if w.step_count % 20 == 0 {
                w.watch_carrion();
            }
            // test measurement: what hungry Dryosaurus (hunger under 30) are doing
            if w.step_count % 20 == 0 {
                for c in w.creatures.iter().filter(|c| c.alive && c.sp == DRYO && c.hunger < 30.0) {
                    *hungry_dryo.entry(c.state).or_insert(0u32) += 1;
                    if c.state == sim::State::Foraging {
                        let d = sim::dist(c.x, c.y, c.tx, c.ty);
                        let b = if d < 30.0 { 0 } else if d < 100.0 { 1 } else if d < 300.0 { 2 } else { 3 };
                        fdist[b] += 1;
                        if c.speed_now < 3.0 { fdist[4] += 1; }
                    }
                }
            }
            // test measurement: how much room plant-eaters on the move keep from the hunters they can see
            if w.step_count % 20 == 0 {
                for (i, c) in w.creatures.iter().enumerate() {
                    if !c.alive || c.is_carn() || c.speed_now < 3.0 {
                        continue;
                    }
                    let Some(h) = w.sight.get(i).filter(|s| s.id == c.id).and_then(|s| s.hunters.as_ref()) else { continue };
                    let Some(near) = h.iter().map(|p| sim::dist(c.x, c.y, p.x, p.y)).reduce(f32::min) else { continue };
                    let b = if c.stat(INT) <= 3.5 { 0 } else if c.stat(INT) < 6.5 { 1 } else { 2 };
                    room[b].0 += near as f64;
                    room[b].1 += 1;
                    if near < 120.0 {
                        room[b].2 += 1;
                    }
                }
            }
        }
        w.register_hour();
        // (wave 1) calibration: what breeding-age adults sense of their home range, and the island figure
        if std::env::var("ISLA_LOCAL_DEBUG").is_ok() {
            let mut acc = [(0.0f64, 0u32); NSP];
            for c in w.creatures.iter().filter(|c| c.alive && c.is_adult()) {
                let v = match c.sp {
                    BRACH => w.local_foliage_per_browser(c.x, c.y, sim::HOME_RANGE_BRACH),
                    BARY => w.local_fish_per_bary(c.x, c.y, sim::HOME_RANGE_CARN),
                    _ if c.is_carn() => w.local_prey_per_hunter(c.x, c.y, sim::HOME_RANGE_CARN),
                    _ => w.local_food_per_mouth(c.x, c.y, sim::HOME_RANGE_HERB),
                };
                acc[c.sp].0 += v as f64;
                acc[c.sp].1 += 1;
            }
            println!("LOCAL day {} island food/mouth {:.0} prey/hunter {:.2} foliage/brach {:.0} fish/bary {:.0} | {}", w.day(), w.food_per_mouth, w.prey_per_hunter, w.foliage_per_browser, w.fish_per_bary,
                (0..NSP).filter(|&s| acc[s].1 > 0).map(|s| format!("{} {:.1}", tag(s), acc[s].0 / acc[s].1 as f64)).collect::<Vec<_>>().join(" "));
        }
        // (wave 1) where each species is, once a day, by biome
        for c in w.creatures.iter().filter(|c| c.alive) {
            let b = w.terrain.biome_at(c.x, c.y) as usize;
            w.probe.biome_time[c.sp][b.min(5)] += 1;
        }
        // test measurements: how spread out each herd/pack is, and the Intelligence of living plant-eaters
        for c in w.creatures.iter().filter(|c| c.alive && !c.is_carn()) {
            w.probe.alive_int[(c.stat(INT).round() as usize).min(10)] += 1;
        }
        for g in &w.groups {
            if g.count < 2 {
                continue;
            }
            for c in w.creatures.iter().filter(|c| c.alive && c.group == Some(g.id)) {
                let d = sim::dist(c.x, c.y, g.cx, g.cy);
                spread[g.sp].0 += d as f64;
                spread[g.sp].1 += 1;
                if d > 400.0 {
                    spread[g.sp].2 += 1;
                }
            }
        }
        let counts: Vec<String> = (0..SPECIES.len()).map(|s| format!("{}={}", tag(s), w.count(s))).collect();
        let s = w.sample();
        println!(
            "hour {:3} {:11} {:8} {} | juv {} adult {} elder {} | kills {} births {} deaths {} washed {} shoves {} stealth {} stampedes {} mob-strikes {} pack-hunts {} waits {} sleeps {} fish {:.0} | food/mouth {:.0} prey/hunter {:.2} foliage/brach {:.0} fish/bary {:.0}",
            d,
            w.season().name(),
            w.weather.name(),
            counts.join(" "),
            s.juv,
            s.adult,
            s.elder,
            w.stats.kills,
            w.stats.births,
            w.stats.deaths,
            w.stats.migrants,
            w.stats.shoves,
            w.stats.stealth_hunts,
            w.stats.stampedes,
            w.stats.mobs,
            w.stats.pack_hunts,
            w.stats.waits,
            w.stats.sleeps,
            w.stats.fish_eaten,
            w.food_per_mouth,
            w.prey_per_hunter,
            w.foliage_per_browser,
            w.fish_per_bary
        );
    }
    w.register_close();
    println!(
        "group spread (mean distance from the group's centre, share more than 400 away): {}",
        (0..NSP).filter(|&s| spread[s].1 > 0).map(|s| format!("{} {:.0}/{:.1}%", tag(s), spread[s].0 / spread[s].1 as f64, spread[s].2 as f64 * 100.0 / spread[s].1 as f64)).collect::<Vec<_>>().join("  ")
    );
    let alive: u64 = w.probe.alive_int.iter().sum();
    let caught: u32 = w.probe.caught_int.iter().sum();
    println!(
        "plant-eaters caught, by Intelligence (share of catches vs share of the living): {}",
        (0..11).filter(|&k| w.probe.alive_int[k] > 0).map(|k| format!("INT{} {:.1}%/{:.1}%", k, w.probe.caught_int[k] as f64 * 100.0 / caught.max(1) as f64, w.probe.alive_int[k] as f64 * 100.0 / alive.max(1) as f64)).collect::<Vec<_>>().join("  ")
    );
    println!(
        "room kept from hunters in sight (plant-eaters on the move; mean distance, share closer than 120): {}",
        ["Intelligence 1-3", "4-6", "7-10"].iter().enumerate().map(|(b, n)| format!("{} {:.0}/{:.1}%", n, room[b].0 / room[b].1.max(1) as f64, room[b].2 as f64 * 100.0 / room[b].1.max(1) as f64)).collect::<Vec<_>>().join("  ")
    );
    let targeted: u32 = w.probe.targeted_int.iter().sum();
    println!(
        "plant-eaters picked out as a hunter's target, by Intelligence (share of targets vs share of the living): {}",
        (0..11).filter(|&k| w.probe.alive_int[k] > 0).map(|k| format!("INT{} {:.1}%/{:.1}%", k, w.probe.targeted_int[k] as f64 * 100.0 / targeted.max(1) as f64, w.probe.alive_int[k] as f64 * 100.0 / alive.max(1) as f64)).collect::<Vec<_>>().join("  ")
    );
    if std::env::var("ISLA_PROF").is_ok() {
        println!("PROF upkeep {:.1} herds {:.1} look {:.1} animals {:.1} (threats {:.1} needs {:.1} mates+rest {:.1} move {:.1})", w.prof[0], w.prof[1], w.prof[7], w.prof[2], w.prof[3], w.prof[4], w.prof[5], w.prof[6]);
    }
    println!("SLEEP beds (times, in cover, on raised ground): {}", (0..NSP).map(|s| { let b = w.probe.beds[s]; format!("{} {} {:.0}% {:.0}%", tag(s), b.0, b.1 as f32 * 100.0 / b.0.max(1) as f32, b.2 as f32 * 100.0 / b.0.max(1) as f32) }).collect::<Vec<_>>().join("  "));
    for s in 0..NSP {
        let row = |b: &[f64; 7]| { let n = b[0].max(1.0); format!("asleep {:3.0}% resting {:3.0}% on watch {:3.0}% need {:3.0} fatigue {:3.0} hunger {:3.0}", b[1] * 100.0 / n, b[2] * 100.0 / n, b[3] * 100.0 / n, b[4] / n, b[5] / n, b[6] / n) };
        println!("BUDGET {:5} day: {} | night: {}", tag(s), row(&budget[s][0]), row(&budget[s][1]));
    }
    for s in 0..NSP {
        for dark in 0..2 {
            let mut v: Vec<_> = doing[s][dark].iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1));
            let n: u32 = v.iter().map(|x| *x.1).sum();
            println!("DOING {:5} {}: {}", tag(s), ["day  ", "night"][dark], v.iter().take(8).map(|(k, n1)| format!("{:?} {:.0}%", k, **n1 as f32 * 100.0 / n.max(1) as f32)).collect::<Vec<_>>().join(", "));
        }
    }
    let mut up: Vec<_> = w.probe.got_up.iter().collect();
    up.sort_by(|a, b| b.1.cmp(a.1));
    println!("SLEEP on waking: {}", up.iter().take(20).map(|((s, k), n)| format!("{} {:?} {}", tag(*s), k, n)).collect::<Vec<_>>().join(", "));
    println!("SLEEP woken by danger {}, by noise {}, on their own {}", w.stats.startled, w.stats.disturbed, w.stats.stirred);
    println!("SLEEP kills by hour of the clock: {:?}", w.probe.kills_hour);
    println!("SLEEP kills at night: {}", (0..NSP).map(|s| format!("{} {} asleep-bites {}", tag(s), w.probe.kills_night[s], w.probe.struck_asleep[s])).collect::<Vec<_>>().join("  "));
    println!("time: whole run {:.2} s, of which looking round for hunters {:.2} s", t_start.elapsed().as_secs_f64(), w.prof[7]);
    println!(
        "flickers (a state, another and back within a second): {} in all, {} through snapping up small prey; Velociraptor kills of Psittacosaurus {}, Baryonyx kills {}",
        w.probe.flips,
        w.probe.snap_flips,
        w.history.kills[VELO][PSIT],
        w.history.kills[BARY].iter().sum::<u32>()
    );
    let mut hd: Vec<_> = hungry_dryo.iter().collect();
    hd.sort_by(|a, b| b.1.cmp(a.1));
    let tot: u32 = hd.iter().map(|x| *x.1).sum();
    println!("hungry Dryosaurus (hunger < 30) were: {}", hd.iter().take(10).map(|(s, n)| format!("{} {:.0}%", s.name(), **n as f64 * 100.0 / tot.max(1) as f64)).collect::<Vec<_>>().join(", "));
    println!("hungry foraging Dryosaurus, distance to target <30/<100/<300/more: {:?}, standing still {}", &fdist[..4], fdist[4]);
    let mut pairs: Vec<_> = w.probe.flip_pairs.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));
    println!("commonest flickers: {}", pairs.iter().take(8).map(|((a, b), n)| format!("{:?}<->{:?} {}", a, b, n)).collect::<Vec<_>>().join(", "));
    let mut causes: Vec<(&String, &u32)> = w.causes.iter().collect();
    causes.sort_by(|a, b| b.1.cmp(a.1));
    for (k, v) in causes {
        println!("  {:4}  {}", v, k);
    }
    let names: [&str; NSP] = std::array::from_fn(|s| SPECIES[s].name);
    print!("{}", w.history.report(&names));
    let overgrazed = w.plants.iter().filter(|p| p.vigor < 0.3).count();
    println!("plants with vigour < 0.3: {} of {}", overgrazed, w.plants.len());
    if std::env::var("ISLA_REX_DEBUG").is_ok() {
        for c in w.creatures.iter().filter(|c| c.sp == TREX || c.sp == UTAH || c.sp == TROO) {
            println!(
                "  {} #{} {} adult {} old {} cd {:.0} hunger {:.0} thirst {:.0} health {:.0}% room {} season {} state {:?}",
                SPECIES[c.sp].name, c.id, if c.male { "M" } else { "F" }, c.is_adult(), c.age > c.def().breed_max_s(), c.breed_cd, c.hunger, c.thirst,
                c.health / c.max_health() * 100.0, w.breeding_room(c), w.breeding_season_ok(c.sp), c.state
            );
            if c.sp == TROO {
                let same = w.creatures.iter().filter(|o| o.alive && o.sp == TROO && o.id != c.id && sim::dist(o.x, o.y, c.x, c.y) < 1600.0).count();
                println!("    local food/mouth (omnivore) {:.0}  Troodon within 1600: {}  biome {:?}", w.local_food_per_mouth_omni(c.x, c.y, sim::HOME_RANGE_HERB), same, w.terrain.biome_at(c.x, c.y));
            }
        }
    }    println!("breeding steps (no female / seeking / courting): {}", (0..NSP).map(|s| format!("{} {}/{}/{}", tag(s), w.stats.no_mate[s], w.stats.mate_seek[s], w.stats.courting[s])).collect::<Vec<_>>().join("  "));
    println!("ambush: {} sneaks broke into a charge, {} given away first, {} charges ended in a bite", w.stats.ambushes, w.stats.sneaks_spotted, w.stats.ambush_bites);
    println!("panic: {} stumbles, {} blind bolts uphill or into water; {} hunters confused by a scattering troop", w.stats.stumbles, w.stats.blind_bolts, w.stats.confusions);
    println!(
        "fights to the death (turned / won / died fighting / foe got away): {}",
        (0..NSP).map(|s| format!("{} {}/{}/{}/{}", tag(s), w.probe.vendettas[s], w.probe.vendetta_won[s], w.probe.vendetta_lost[s], w.probe.vendetta_off[s])).collect::<Vec<_>>().join("  ")
    );
    println!(
        "sprang clear of a losing fight: {}",
        (0..NSP).filter(|&s| w.probe.sprang_clear[s] > 0).map(|s| format!("{} {}", tag(s), w.probe.sprang_clear[s])).collect::<Vec<_>>().join("  ")
    );
    println!(
        "dodged a heavier animal's blow: {}",
        (0..NSP).filter(|&s| w.probe.dodged[s] > 0).map(|s| format!("{} {}", tag(s), w.probe.dodged[s])).collect::<Vec<_>>().join("  ")
    );
    println!(
        "brought down while standing / running / fighting to the death / otherwise: {}",
        (0..NSP).map(|s| { let f = w.probe.fell[s]; format!("{} {}/{}/{}/{}", tag(s), f[0], f[1], f[2], f[3]) }).collect::<Vec<_>>().join("  ")
    );
    println!("bites at heavier quarry with 0/1/2/3+ pack-mates at it too: Dein {:?}  Utah {:?}", w.probe.pack_bites[0], w.probe.pack_bites[1]);
    let mut ps: Vec<(&&str, &PathStat)> = w.probe.path_stats.iter().collect();
    ps.sort_by(|a, b| b.1.walked.partial_cmp(&a.1.walked).unwrap());
    println!("path straightness (trips of 200+ walked: count, mean net/walked, ended by arriving / change of mind / new state, mean walked, mean goal drift, goal shifts of 5-80 per 100 walked):");
    for (st, p) in ps.iter().take(14) {
        let n = p.trips.max(1) as f32;
        println!("  {:22} {:6}  {:.2}  {:5.1}% / {:5.1}% / {:5.1}%  {:5.0}  {:5.0}  {:5.2}", st, p.trips, p.straight / n, p.ends[0] as f32 / n * 100.0, p.ends[1] as f32 / n * 100.0, p.ends[2] as f32 / n * 100.0, p.walked / n, p.drift / n, p.flips as f32 / p.walked.max(1.0) * 100.0);
    }
    let mut pb: Vec<(&(&str, &str), &u32)> = w.probe.path_breaks.iter().collect();
    pb.sort_by(|a, b| b.1.cmp(a.1));
    println!("trips cut short by a change of state: {}", pb.iter().take(24).map(|((a, b), n)| format!("{}->{} {}", a, b, n)).collect::<Vec<_>>().join(", "));
    let pd = &w.probe.pool_days;
    println!(
        "rain ponds: {} filled, {} holding water now, {} dried up after {:.1} days on average ({:.1}-{:.1}); {} animals came to drink at one",
        w.probe.pools_filled,
        w.pools.iter().filter(|p| p.wet()).count(),
        pd.len(),
        pd.iter().sum::<f32>() / pd.len().max(1) as f32,
        pd.iter().cloned().fold(f32::MAX, f32::min).min(99.0),
        pd.iter().cloned().fold(0.0, f32::max),
        w.probe.pool_drinks
    );
    println!(
        "places of danger learned by plant-eaters: {} attacked there, {} saw an attack, {} heard their herd's alarm; herds that moved off feared ground {}; bites on Dryosaurus/Psittacosaurus inside a place they feared {} of {}",
        w.probe.danger_attacked, w.probe.danger_seen, w.probe.danger_heard, w.probe.fear_moves, w.probe.bites_feared, w.probe.bites_small
    );
    println!("{}", w.probe.cries.report());
    println!("{}", w.probe.carrion.report(|s| tag(s).to_string()));
    println!("{}", w.probe.carrion.passed_by());
    println!(
        "Psittacosaurus escapes: {:.0} s cutting aside from a hunter at their heels, {} dashes for the undergrowth, {} went to ground out of a pursuer's sight",
        w.probe.psit_jinks, w.probe.psit_dashes, w.probe.psit_hid
    );
    println!(
        "Psittacosaurus hunted / killed by: {}",
        (0..NSP).filter(|&k| w.probe.psit_hunted[k] > 0).map(|k| format!("{} {}/{}", tag(k), w.probe.psit_hunted[k], w.history.kills[k][PSIT])).collect::<Vec<_>>().join("  ")
    );
    for v in 0..NSP {
        let by: Vec<String> = (0..NSP).filter(|&k| w.history.kills[k][v] > 0).map(|k| format!("{} {}", tag(k), w.history.kills[k][v])).collect();
        if !by.is_empty() {
            println!("{} killed by: {}", SPECIES[v].name, by.join("  "));
        }
    }
    // ---- wave 1 reports
    println!("WAVE1 recolonisation ({}):", if w.immigration { "on" } else { "off" });
    for sp in 0..NSP {
        let recs: Vec<&sim::RecolRecord> = w.recol_log.iter().filter(|r| r.sp == sp).collect();
        if recs.is_empty() {
            continue;
        }
        println!(
            "  {}: {} time(s), {} newcomers; {}",
            SPECIES[sp].name,
            recs.len(),
            recs.iter().map(|r| r.arrivals).sum::<u32>(),
            recs.iter().map(|r| format!("day {}-{} {} beach x{}", r.start_day, r.end_day.map_or("now".to_string(), |d| d.to_string()), sim::BEACH_NAMES[r.beach as usize], r.arrivals)).collect::<Vec<_>>().join(", ")
        );
    }
    let first_seen: Vec<String> = (0..NSP).filter_map(|sp| w.recol_log.iter().find(|r| r.sp == sp).map(|r| format!("{} {}", tag(sp), r.start_day))).collect();
    println!("WAVE1 first lost its last breeding pair on day: {}", if first_seen.is_empty() { "none".to_string() } else { first_seen.join("  ") });
    const BIOMES: [&str; 6] = ["ocean", "coast", "plains", "jungle", "river", "highl"];
    println!("WAVE1 time spent by biome (share of daily samples):");
    for sp in 0..NSP {
        let t = &w.probe.biome_time[sp];
        let n: u32 = t.iter().sum();
        if n == 0 {
            continue;
        }
        println!("  {:18} {}", SPECIES[sp].name, (1..6).map(|b| format!("{} {:4.1}%", BIOMES[b], t[b] as f64 * 100.0 / n as f64)).collect::<Vec<_>>().join("  "));
    }
    println!("WAVE1 plant food eaten by kind (share of each species' ground-plant food):");
    for sp in 0..NSP {
        let e = &w.probe.plant_eaten[sp];
        let n: f32 = e.iter().sum();
        if n < 1.0 {
            continue;
        }
        println!("  {:18} {}", SPECIES[sp].name, (0..PLANT_KINDS).filter(|&k| e[k] > n * 0.01).map(|k| format!("{} {:.0}%", PLANT_NAMES[k], e[k] * 100.0 / n)).collect::<Vec<_>>().join(", "));
    }
    println!(
        "WAVE1 drinking places: {} lone hunters lay in wait by water, {} bites landed on animals caught drinking",
        w.probe.water_ambushes, w.probe.drinker_bites
    );
    let busy = w.colonies.iter().filter(|c| c.count >= 1.0).count();
    println!(
        "WAVE1 small game: {} colonies ({} holding animals, {:.0} animals), {} flushes, {} colonies spread; pounces/catches {}",
        w.colonies.len(),
        busy,
        w.colonies.iter().map(|c| c.count).sum::<f32>(),
        w.probe.sg_flushes,
        w.probe.sg_spread,
        (0..NSP).filter(|&s| w.probe.sg_pounces[s] > 0).map(|s| format!("{} {}/{}", tag(s), w.probe.sg_pounces[s], w.probe.sg_catches[s])).collect::<Vec<_>>().join("  ")
    );
    let mut rev: Vec<((State, usize), u32)> = w.probe.reversals.iter().map(|(k, v)| (*k, *v)).collect();
    rev.sort_by(|a, b| b.1.cmp(&a.1));
    println!("target reversals (target swung round behind within 1 s, same state): {}", rev.iter().take(14).map(|(k, v)| format!("{:?} {} {}", k.0, tag(k.1), v)).collect::<Vec<_>>().join("  "));
    println!(
        "small-game hunts (runners chased / pounces / catches / reached cover): {}",
        (0..NSP).filter(|&s| w.probe.sg_chased[s] > 0).map(|s| format!("{} {}/{}/{}/{}", tag(s), w.probe.sg_chased[s], w.probe.sg_pounces[s], w.probe.sg_catches[s], w.probe.sg_escaped[s])).collect::<Vec<_>>().join("  ")
    );
    // (Jon's rule: aggressive herd plant-eaters break away) breakaways, and herds now: count and mean size
    println!(
        "FISSION breakaways (herds now, mean size): {}",
        (0..NSP)
            .filter(|&s| !SPECIES[s].solitary && SPECIES[s].diet != Diet::Carn)
            .map(|s| {
                let gs: Vec<usize> = w.groups.iter().filter(|g| g.sp == s && g.count > 0).map(|g| g.count).collect();
                let mean = if gs.is_empty() { 0.0 } else { gs.iter().sum::<usize>() as f32 / gs.len() as f32 };
                format!("{} {} ({}, {:.1})", tag(s), w.probe.fissions[s], gs.len(), mean)
            })
            .collect::<Vec<_>>()
            .join("  ")
    );
    if let Ok(dir) = std::env::var("ISLA_SOAK_MAPS") {
        let _ = std::fs::create_dir_all(&dir);
        let seed = std::env::var("ISLA_SEED").unwrap_or_else(|_| "default".into());
        for sp in 0..NSP {
            let mx = heat[sp].iter().copied().max().unwrap_or(0).max(1) as f32;
            let mut buf = vec![0u8; mw * mh * 4];
            for cy in 0..mh {
                for cx in 0..mw {
                    let (x, y) = ((cx as f32 + 0.5) * CELL_SIZE, (cy as f32 + 0.5) * CELL_SIZE);
                    let base: [u8; 3] = match w.terrain.biome_at(x, y) {
                        Biome::Ocean => [40, 60, 90],
                        Biome::Coast => [150, 140, 110],
                        Biome::Plains => [120, 130, 90],
                        Biome::Jungle => [60, 90, 60],
                        Biome::River => [70, 110, 140],
                        Biome::Highlands => [110, 100, 95],
                    };
                    let h = (heat[sp][cy * mw + cx] as f32 / mx).sqrt();
                    let i = (cy * mw + cx) * 4;
                    let hot = [255.0, 230.0 - 180.0 * h, 40.0];
                    for k in 0..3 {
                        let b = base[k] as f32 * 0.6;
                        buf[i + k] = if h > 0.0 { (b + (hot[k] - b) * (0.25 + 0.75 * h)).min(255.0) as u8 } else { b as u8 };
                    }
                    buf[i + 3] = 255;
                }
            }
            let path = format!("{}/seed{}_{}.png", dir, seed, SPECIES[sp].id);
            Image { bytes: buf, width: mw as u16, height: mh as u16 }.export_png(&path);
        }
        println!("WAVE1 heat maps written to {}", dir);
    }
    // memory of individuals: how many animals hold each kind of tie, and what came of it
    {
        use sim::bonds::Tie;
        let n = |t: Tie| w.creatures.iter().filter(|c| c.ties.iter().any(|b| b.tie == t && (t != Tie::Companion || b.s >= sim::bonds::TIE_FRIEND))).count();
        println!(
            "TIES of {} animals: mother {}, mate {}, companion {}, bitten by a hunter it knows {}, saw a hunter strike its herd {}, hurt by its prey {}, rival {}, gives way {}; over the run {} hunters driven off another animal, {} stops to look before drinking, {} shoves",
            w.creatures.len(), n(Tie::Mother), n(Tie::Mate), n(Tie::Companion), n(Tie::Attacker), n(Tie::Seen), n(Tie::Quarry), n(Tie::Rival), n(Tie::Better), w.probe.rescues, w.probe.pauses, w.stats.shoves
        );
    }
    // temperament: how animals of each fared, and what those alive now are like against the founders' 5.5
    {
        use sim::temper::TEMPER_NAMES;
        println!("WARY {:?}", w.probe.wary);
        println!("TEMPER outings to look at something {}, of which found good feeding {}", w.probe.outings, w.probe.finds);
        for (hunt, who) in ["plant- and egg-eaters", "hunters"].iter().enumerate() {
            for k in 0..3 {
                let row = w.probe.temper[hunt][k].iter().zip(["low", "mid", "high"]).map(|(t, n)| format!("{} {} {:.0} {} {} {}", n, t.days, t.fed, t.killed, t.other_deaths, t.clutches)).collect::<Vec<_>>().join(" | ");
                println!("TEMPERROW {} {} | {}", hunt, k, row);
                let born: Vec<f32> = w.creatures.iter().filter(|c| c.is_carn() as usize == hunt && c.generation > 0).map(|c| c.temper[k]).collect();
                println!("TEMPERNOW {} {}: island-born {} mean {:.2}", who, TEMPER_NAMES[k], born.len(), born.iter().sum::<f32>() / born.len().max(1) as f32);
            }
        }
    }
    {
        let beds: u32 = w.probe.beds.iter().map(|b| b.0).sum();
        println!("INDOORS beds {} of {}, ran for a safe room {}, held out {}, small-game trips {}, ways planned {}", w.probe.beds_in.iter().sum::<u32>(), beds, w.probe.bolted.iter().sum::<u32>(), w.probe.held_out.iter().sum::<u32>(), w.probe.vermin_trips, w.routes.plans);
        println!("INDOORBEDS {}", (0..NSP).map(|s| format!("{} {}/{}", tag(s), w.probe.beds_in[s], w.probe.beds[s].0)).collect::<Vec<_>>().join("  "));
        println!("SIEGES roared {} (came out in sight {}), hid and waited {} (came out in sight {}), too hungry to stay {}", w.probe.sieges[0], w.probe.sieges[3], w.probe.sieges[1], w.probe.sieges[4], w.probe.sieges[2]);
        println!("HELDOUT {}", (0..NSP).map(|s| format!("{} {}/{}", tag(s), w.probe.held_out[s], w.probe.bolted[s])).collect::<Vec<_>>().join("  "));
    }
    println!("clutches laid / young hatched: {}", (0..NSP).map(|s| format!("{} {}/{}", tag(s), w.stats.clutches[s], w.stats.hatched[s])).collect::<Vec<_>>().join("  "));
    for sp in [DEINO, UTAH, VELO, BARY, TREX, CARN] {
        let cs: Vec<&Creature> = w.creatures.iter().filter(|c| c.sp == sp).collect();
        let n = cs.len().max(1) as f32;
        println!(
            "{}: {} alive, {} adults, kills/head {:.1}, giants killed (Brachiosaurus+Ankylosaurus, by the living) {}, phobic {}, injured {}, lame/limb/eye {}, mean hunger {:.0}, mean fatigue {:.0}",
            SPECIES[sp].name,
            cs.len(),
            cs.iter().filter(|c| c.is_adult()).count(),
            cs.iter().map(|c| c.total_kills()).sum::<u32>() as f32 / n,
            cs.iter().map(|c| (c.kills_by[BRACH] + c.kills_by[ANKY]) as u32).sum::<u32>(),
            cs.iter().filter(|c| c.phobia != 0).count(),
            cs.iter().filter(|c| c.is_injured()).count(),
            cs.iter().filter(|c| c.lame || c.lost_limb || c.eyes_lost > 0).count(),
            cs.iter().map(|c| c.hunger).sum::<f32>() / n,
            cs.iter().map(|c| c.fatigue).sum::<f32>() / n
        );
    }
    if std::env::var("ISLA_STORIES").is_ok() {
        w.stories_report();
    }
    let l = &w.wild;
    println!("WILDFIRES {} storms; lightning struck {} times before and after them and lit {}; {} fires burnt {} cells and killed {} animals in the flames", l.storms, l.strikes.0, l.strikes.1, l.fires.0, l.fires.1, l.fires.2);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut mode = Mode::Play;
    let mut out = String::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                mode = Mode::Screenshot;
                out = args[i + 1].clone();
                i += 1;
            }
            #[cfg(not(target_arch = "wasm32"))]
            "--spatial-demo" if i + 1 < args.len() => {
                audio::spatial_demo(&args[i + 1], args.get(i + 2).map_or(false, |a| a == "round"));
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            "--sound-music" => {
                audio::music_levels();
                return;
            }
            "--sound-load" => {
                mode = Mode::SoundLoad;
            }
            "--bench" => {
                mode = Mode::Bench;
            }
            "--sprite-rows" => {
                print!("{}", sprites::report());
                return;
            }
            "--audit" if i + 1 < args.len() => {
                audit(args[i + 1].parse().unwrap_or(10));
                return;
            }
            "--no-immigration" => {
                // recolonisation from the sea switched off (true extinction runs); same as ISLA_IMMIGRATION=off
                std::env::set_var("ISLA_IMMIGRATION", "off");
            }
            "--soak" if i + 1 < args.len() => {
                soak(args[i + 1].parse().unwrap_or(1.0));
                return;
            }
            "--terrain-png" if i + 2 < args.len() => {
                // a picture of the island for a seed, as the map draws its ground (no window needed)
                let seed: u32 = args[i + 1].parse().unwrap_or(1);
                let t = if std::env::var("ISLA_TERRAIN").map_or(false, |v| v == "classic") { Terrain::generate_classic(seed) } else { Terrain::generate_natural(seed) };
                let (w, h, buf) = t.render_rgba();
                Image { bytes: buf, width: w as u16, height: h as u16 }.export_png(&args[i + 2]);
                return;
            }
            "--terrain-stats" if i + 1 < args.len() => {
                terrain_stats(args[i + 1].parse().unwrap_or(10));
                return;
            }
            "--lake-stats" if i + 1 < args.len() => {
                lake_stats(args[i + 1].parse().unwrap_or(20));
                return;
            }
            "--ruins-stats" if i + 1 < args.len() => {
                // abandoned settlements laid out on n islands, and checked (see ruins.rs)
                ruins::stats(args[i + 1].parse().unwrap_or(10));
                return;
            }
            "--indoor-test" if i + 1 < args.len() => {
                // how animals manage in buildings: move, herd, chase, night, rain or den (see indoors_test.rs)
                World::indoor_test(std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(3), &args[i + 1]);
                return;
            }
            "--fire-test" if i + 1 < args.len() => {
                // how far fires spread and what they kill (see wildfire.rs)
                World::fire_test(std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(3), &args[i + 1]);
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            "--spy-test" if i + 1 < args.len() => {
                // The Spy's Tale without a window: walk, run, guns, or rules (see spy_test.rs)
                World::spy_test(std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(3), &args[i + 1]);
                return;
            }
            "--self-test" if i + 1 < args.len() => {
                mode = Mode::SelfTest;
                out = args[i + 1].clone();
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    #[cfg(windows)]
    let prev = winwin::foreground();
    #[cfg(not(windows))]
    let prev = 0isize;
    macroquad::Window::from_config(window_conf(), run(mode, out, prev as isize));
}

// In the browser the page draws the splash (a rising island, web/index.html) over the canvas, because it
// can keep moving while the game is busy making the island.
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn isla_splash(stage: i32);
}

const SPLASH_OFF: i32 = 0;
const SPLASH_ISLAND: i32 = 1;
const SPLASH_SOUNDS: i32 = 2;
/// As SPLASH_ISLAND, without its music: the sound is off.
const SPLASH_QUIET: i32 = 3;

fn splash(stage: i32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        isla_splash(stage)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = stage;
}

async fn loading_frame(sound: Option<&mut audio::Audio>) {
    splash(if sound.as_ref().map_or(false, |au| au.muted) { SPLASH_QUIET } else { SPLASH_ISLAND });
    if let Some(au) = sound {
        au.raise();
    }
    // (a few frames, so the browser has the page's splash moving before the island is made)
    for _ in 0..4 {
        clear_background(Color::from_rgba(14, 38, 66, 255));
        let msg = "Raising Isla Mesozoica from the sea...";
        // shrunk to fit a narrow window
        let size = (30.0 * screen_width() * 0.9 / measure_text(msg, None, 30, 1.0).width).min(30.0).floor();
        let m = measure_text(msg, None, size as u16, 1.0);
        draw_text(msg, (screen_width() - m.width) * 0.5, screen_height() * 0.5, size, Color::new(0.96, 0.85, 0.6, 1.0));
        next_frame().await;
    }
}

async fn run(mode: Mode, out: String, prev: isize) {
    let background = mode != Mode::Play;
    #[cfg(windows)]
    if background {
        winwin::send_to_back(TITLE, prev as _);
    }
    let _ = prev;
    loading_frame(None).await;
    let raising = if mode == Mode::Play { audio::Raising::begin().await } else { None };
    if mode == Mode::Bench {
        bench().await;
        return;
    }
    if mode == Mode::SoundLoad {
        // load every sound through the real audio engine without playing any, then report
        let t0 = crate::clock::Instant::now();
        let au = audio::Audio::load().await;
        println!("sounds loaded: {} in {:.1} s", au.loaded, t0.elapsed().as_secs_f32());
        return;
    }
    let seed = if background {
        // (ISLA_SEED picks another island for a picture)
        std::env::var("ISLA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(20261217)
    } else {
        ((macroquad::miniquad::date::now() * 1000.0) as u64 % 1_000_000) as u32
    };
    // (every letter in the usual sizes is made ready before anything is drawn: a letter that is new in the middle of a frame
    // makes the font's picture grow, and what is still to be drawn in that frame then uses one that is gone)
    let letters: String = (' '..='~').collect();
    for size in [10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26, 27, 28] {
        measure_text(&letters, None, size, 1.0);
    }
    let mut game = Game::new(seed);
    if mode == Mode::SelfTest {
        // the self-test checks that every panel draws
        game.view.ui_hidden = [false; UI_PARTS];
    }
    // a narrow screen (a phone) starts in the phone view
    if mode == Mode::Play && screen_width() < 700.0 {
        game.view.phone = true;
    }
    // sounds only when someone is playing (never for pictures or tests)
    splash(SPLASH_SOUNDS);
    let mut sound = if mode == Mode::Play { Some(audio::Audio::load().await) } else { None };
    if let Some(au) = &mut sound {
        au.raised(raising);
        game.world.push_log(format!("Sound ready: {} voices, footfalls and island sounds (X turns sound off)", au.loaded), (200, 220, 255));
    }
    let mut drag = DragState { down_at: None, last: Vec2::ZERO, dragging: false, pinch: None };
    let mut frame: u32 = 0;

    let mut steps: Vec<TestStep> = Vec::new();
    let mut cam_start = Vec2::ZERO;
    let mut travel_start = 0.0f32;
    let mut food_start = 0.0f32;
    let mut day_before = 0u32;
    let mut clicked_id: Option<u32> = None;

    if mode == Mode::Screenshot {
        for _ in 0..60 {
            game.world.step(DT);
        }
        // ISLA_DAYS=<n> runs the island n days on first, parts of a day allowed (for checking the History window, or 0.7
        // for a picture at night)
        if let Some(n) = std::env::var("ISLA_DAYS").ok().and_then(|v| v.parse::<f32>().ok()) {
            let end = game.world.time + n * DAY_SECONDS;
            while game.world.time < end {
                game.world.step(DT);
            }
        }
        let (sx, sy) = (game.world.stage_x, game.world.stage_y);
        let near = game.world.creatures.iter().filter(|c| c.sp == PARA).min_by(|a, b| dist(a.x, a.y, sx, sy).partial_cmp(&dist(b.x, b.y, sx, sy)).unwrap()).map(|c| c.id);
        if let Some(id) = near {
            game.world.names.insert(id, "Marigold".into());
            game.world.toggle_bookmark(id);
        }
        game.view.selected = near;
        game.view.follow = true;
        if let Some(c) = near.and_then(|id| game.world.get(id)) {
            game.cam.x = c.x;
            game.cam.y = c.y;
        }
        game.cam.zoom = 1.3;
        game.cam.target_zoom = 1.3;
        // ISLA_ELDER=1 selects the oldest creature (for checking age-related panels and tooltips)
        if std::env::var("ISLA_ELDER").is_ok() {
            if let Some(c) = game.world.creatures.iter().max_by(|a, b| a.life_frac().partial_cmp(&b.life_frac()).unwrap()).copied() {
                game.view.selected = Some(c.id);
                game.cam.x = c.x;
                game.cam.y = c.y;
            }
        }
        // ISLA_SPECIES=<0-18> selects one of that species, zoomed in (for checking its look); ISLA_PICK=<n>
        // takes its n-th adult instead of the one with the most kills
        if let Some(sp) = std::env::var("ISLA_SPECIES").ok().and_then(|v| v.parse::<usize>().ok()) {
            let pick = std::env::var("ISLA_PICK").ok().and_then(|v| v.parse::<usize>().ok());
            let adults = || game.world.creatures.iter().filter(|c| c.sp == sp && c.is_adult());
            let chosen = match pick {
                Some(n) => adults().nth(n).copied(),
                None => adults().max_by(|a, b| a.total_kills().cmp(&b.total_kills())).copied(),
            };
            if let Some(c) = chosen {
                game.view.selected = Some(c.id);
                game.cam.x = c.x;
                game.cam.y = c.y;
                game.cam.zoom = 2.2;
                game.cam.target_zoom = 2.2;
            }
        }
        // ISLA_LOOK=<n> selects the n-th good-sized animal that is looking well to one side (for checking the
        // turned heads and the line saying why it does what it does)
        if let Some(n) = std::env::var("ISLA_LOOK").ok().and_then(|v| v.parse::<usize>().ok()) {
            let w = &game.world;
            let aside = |c: &Creature| {
                w.attention(c).map_or(false, |(x, y)| {
                    let d = (y - c.y).atan2(x - c.x) - c.heading;
                    (0.7..2.0).contains(&((d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs())
                })
            };
            if let Some(c) = w.creatures.iter().filter(|c| c.radius() > 13.0 && aside(c)).nth(n).copied() {
                println!("looking aside: {} {:?} - {} - {}", w.name_of(c.id, c.sp), c.state, w.thought(&c), w.ties_text(&c).join("; "));
                game.view.selected = Some(c.id);
                game.cam.x = c.x;
                game.cam.y = c.y;
                game.cam.zoom = 2.2;
                game.cam.target_zoom = 2.2;
            }
        }
        // ISLA_CARCASS=1 lays out carcasses of four species at full, 60%, 25% and 5% meat (every other one charred) on open ground and
        // looks at them (for checking the carcass art)
        if std::env::var("ISLA_CARCASS").is_ok() {
            let (sx, sy) = (game.world.stage_x, game.world.stage_y);
            for (i, sp) in [TRIC, STEG, CARN, PACH].iter().enumerate() {
                let meat_full = SPECIES[*sp].max_health * 0.8;
                for (j, f) in [1.0f32, 0.6, 0.25, 0.05].iter().enumerate() {
                    game.world.carcasses.push(Carcass { x: sx - 210.0 + j as f32 * 140.0, y: sy - 150.0 + i as f32 * 100.0, meat: meat_full * f, max: meat_full, sp: *sp, age: 40.0 * j as f32, heading: 0.3 * i as f32, scale: 1.0, charred: j % 2 == 1 });
                }
            }
            game.cam.x = sx;
            game.cam.y = sy;
            game.cam.zoom = 2.6;
            game.cam.target_zoom = 2.6;
            game.view.selected = None;
        }
        // ISLA_WARY=grudge lets the island go on until somebody is on the trail of an enemy, and shows it with its notice;
        // ISLA_WARY=warn until somebody near the middle of the land warns a neighbour off
        if let Some(what) = std::env::var("ISLA_WARY").ok().filter(|v| v == "grudge" || v == "warn") {
            for _ in 0..40000 {
                game.world.step(0.05);
                let w = &game.world;
                let found = if what == "grudge" {
                    w.rages.iter().rev().take(3).map(|r| r.id).find(|&id| w.get(id).map_or(false, |c| c.state == sim::State::Avenging))
                } else {
                    w.creatures.iter().find(|c| c.state == sim::State::Warning && c.mind.called < 0.4 && c.mind.stage == sim::wary::Stage::Warns && c.radius() > 15.0).map(|c| c.id)
                };
                if let Some(id) = found {
                    game.select(id);
                    game.teller.dawn = game.world.stories.dawns.front().map_or(0, |d| d.day);
                    game.tell();
                    break;
                }
            }
            (game.cam.zoom, game.cam.target_zoom, game.paused) = (1.6, 1.6, true);
        }
        // ISLA_HURT=1 lays out five species in seven states of hurt (for checking how injuries look); ISLA_HURT=all hurts
        // every animal where it is instead, for any other picture, and all1 to all6 all in the same way; ISLA_HURT=card lets the
        // island go on for 10 minutes and opens the card of the animal hurt in the most ways (ISLA_UI=phone-stats: on a phone)
        if std::env::var("ISLA_HURT").as_deref() == Ok("card") {
            for _ in 0..12000 {
                game.world.step(0.05);
            }
            if let Some(id) = game.world.creatures.iter().max_by_key(|c| (c.injury_lines().len(), c.id)).map(|c| c.id) {
                game.select(id);
            }
            game.paused = true;
        } else if let Ok(v) = std::env::var("ISLA_HURT") {
            render::hurt::stage(&mut game.world, &v);
            if !v.starts_with("all") {
                game.cam.x = game.world.stage_x;
                game.cam.y = game.world.stage_y;
                let zoom = std::env::var("ISLA_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(1.8);
                (game.cam.zoom, game.cam.target_zoom) = (zoom, zoom);
                (game.view.selected, game.view.follow, game.paused) = (None, false, true);
            }
        }
        // ISLA_SMALLGAME=1 looks at a busy small-game colony and its neighbours, with a few residents just
        // burst out (for checking the small-game art)
        if std::env::var("ISLA_SMALLGAME").is_ok() {
            let (sx, sy) = (game.world.stage_x, game.world.stage_y);
            let pick = game.world.colonies.iter().enumerate().filter(|(_, c)| c.busy()).min_by(|a, b| dist(a.1.x, a.1.y, sx, sy).partial_cmp(&dist(b.1.x, b.1.y, sx, sy)).unwrap()).map(|(i, c)| (i, c.x, c.y));
            if let Some((ci, x, y)) = pick {
                game.world.flush_colony(ci, x - 60.0, y - 30.0);
                for _ in 0..2 {
                    game.world.step(0.2);
                }
                // (held where they are for the picture: the window runs two seconds before it is taken)
                for r in game.world.runners.iter_mut() {
                    r.speed = 0.0;
                    r.life = 1.0e6;
                }
                eprintln!("small game: {} animals burst out of colony {}", game.world.runners.len(), ci);
                game.view.selected = None;
                game.view.follow = false;
                game.cam.x = x;
                game.cam.y = y;
                game.cam.zoom = 3.0;
                game.cam.target_zoom = 3.0;
            }
        }
        // ISLA_POND=1 fills a rain pond and runs the island on a day so animals find it, then looks at it
        // (ISLA_POND=<0-1> how far through its life, for checking how it shrinks)
        if let Ok(v) = std::env::var("ISLA_POND") {
            if game.world.pools.is_empty() {
                game.world.spawn_pool();
            }
            let n = (sim::BEAT / DT) as usize;
            for _ in 0..n {
                game.world.step(DT);
            }
            if let (Some(p), Ok(f)) = (game.world.pools.first_mut(), v.parse::<f32>()) {
                if f > 0.0 && f < 1.0 {
                    p.age = p.life * f;
                }
            }
            if let Some(p) = game.world.pools.first().copied() {
                eprintln!("pond at {:.0},{:.0} r {:.0} level {:.2} (of {} ponds)", p.x, p.y, p.radius(), p.level(), game.world.pools.len());
                game.view.selected = None;
                game.cam.x = p.x;
                game.cam.y = p.y;
                game.cam.zoom = 1.1;
                game.cam.target_zoom = 1.1;
            }
        }
        // ISLA_SNEAK=1 runs the island on until a hunter is sneaking up on prey (ISLA_SNEAK=<species
        // number> for one of that kind), then pauses beside it (for checking how a sneaking hunter looks,
        // and the leaf litter round grazing animals)
        // (ISLA_SNEAK=leaves instead waits for leaf litter to pile up round an animal that is eating)
        if std::env::var("ISLA_SNEAK").as_deref() == Ok("leaves") {
            for _ in 0..200_000 {
                game.world.step(DT);
                let found = game.world.creatures.iter().find(|c| {
                    c.alive && c.state == State::Grazing && game.world.effects.iter().filter(|e| e.kind == Fx::LeafLitter && dist(e.x, e.y, c.x, c.y) < 140.0).count() >= 6
                });
                if let Some(c) = found.copied() {
                    game.view.selected = Some(c.id);
                    game.cam.x = c.x;
                    game.cam.y = c.y;
                    game.cam.zoom = 2.2;
                    game.cam.target_zoom = 2.2;
                    game.paused = true;
                    println!("leaf litter round {} #{} at day {}", SPECIES[c.sp].name, c.id, game.world.day());
                    break;
                }
            }
        } else if let Ok(v) = std::env::var("ISLA_SNEAK") {
            let want = v.parse::<usize>().ok().filter(|&s| s < NSP);
            for _ in 0..200_000 {
                game.world.step(DT);
                let found = game.world.creatures.iter().find(|c| c.alive && c.state == State::Sneaking && want.map_or(true, |s| c.sp == s) && c.target_id.and_then(|t| game.world.get(t)).map_or(false, |p| dist(c.x, c.y, p.x, p.y) < 160.0)).copied();
                if let Some(c) = found {
                    game.view.selected = Some(c.id);
                    game.cam.x = c.x;
                    game.cam.y = c.y;
                    game.cam.zoom = 2.0;
                    game.cam.target_zoom = 2.0;
                    game.paused = true;
                    println!("sneaking: {} #{} at day {}", SPECIES[c.sp].name, c.id, game.world.day());
                    break;
                }
            }
        }
        // ISLA_CRY=1 runs the island on until something hunted cries out, then looks at it a moment later (ISLA_CRY=mother
        // or hunter: until a mother or a hunter is on its way to a cry)
        if let Ok(v) = std::env::var("ISLA_CRY") {
            let going = match v.as_str() {
                "mother" => Some(State::Answering),
                "hunter" => Some(State::Investigating),
                _ => None,
            };
            for _ in 0..200_000 {
                game.world.step(0.05);
                let w = &game.world;
                let found = match going {
                    Some(st) => w.creatures.iter().find(|c| c.alive && c.state == st && c.speed_now > 5.0).copied(),
                    None => w.effects.iter().find(|e| e.kind == Fx::Cry && e.age > 0.5).and_then(|e| w.creatures.iter().find(|c| c.alive && c.sp == e.sp && c.hurt_t > 0.0 && dist(c.x, c.y, e.x, e.y) < 60.0)).copied(),
                };
                if let Some(c) = found {
                    game.view.selected = Some(c.id);
                    (game.cam.x, game.cam.y) = (c.x, c.y);
                    game.cam.zoom = 1.4;
                    game.cam.target_zoom = 1.4;
                    game.paused = true;
                    println!("{}: {} #{} at day {}", c.state.name(), SPECIES[c.sp].name, c.id, w.day());
                    break;
                }
            }
        }
        // ISLA_CROC=<n> is the n-th grown Deinosuchus lying in deep water by day (ISLA_ZOOM; for checking how hidden it is)
        if let Some(n) = std::env::var("ISLA_CROC").ok().and_then(|v| v.parse::<usize>().ok()) {
            let w = &mut game.world;
            w.time = (w.time / sim::DAY_SECONDS).floor() * sim::DAY_SECONDS + sim::DAY_SECONDS * 0.25;
            if let Some(c) = w.creatures.iter_mut().filter(|c| c.alive && c.sp == DSUC && c.growth() >= 1.0 && w.terrain.depth_at(c.x, c.y) > 0.5).nth(n) {
                (c.state, c.depth, c.vx, c.vy, c.speed_now) = (sim::State::LyingInWait, w.terrain.depth_at(c.x, c.y), 0.0, 0.0, 0.0);
                (game.cam.x, game.cam.y) = (c.x, c.y);
            }
            let z = std::env::var("ISLA_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(2.0);
            (game.cam.zoom, game.cam.target_zoom, game.paused, game.view.selected) = (z, z, true, None);
        }
        // ISLA_DODGE=1 runs the island on until a Deinonychus springs clear of a blow, then looks at it
        if std::env::var("ISLA_DODGE").as_deref() == Ok("1") {
            for _ in 0..200_000 {
                game.world.step(0.05);
                let w = &game.world;
                let dodge = w.effects.iter().find(|e| e.kind == Fx::Dodge && SPECIES[e.sp].id == "deinonychus" && e.age > 0.15);
                let found = dodge.and_then(|e| w.creatures.iter().find(|c| c.alive && c.sp == e.sp && dist(c.x, c.y, e.x, e.y) < 60.0)).copied();
                if let Some(c) = found {
                    game.view.selected = Some(c.id);
                    (game.cam.x, game.cam.y) = (c.x, c.y);
                    game.cam.zoom = 2.2;
                    game.cam.target_zoom = 2.2;
                    game.paused = true;
                    break;
                }
            }
        }
        // ISLA_SAVETEST=1 saves the island to ISLA_SAVE, lets it run on, then loads it back (for checking)
        if std::env::var("ISLA_SAVETEST").is_ok() {
            let day = game.world.day();
            let n = game.world.creatures.len();
            game.save_game();
            for _ in 0..400 {
                game.world.step(DT);
            }
            let ok = game.load_game();
            println!("save test: saved day {} with {} animals; loaded={} day {} with {} animals, {} rain ponds, {} animals with ties", day, n, ok, game.world.day(), game.world.creatures.len(), game.world.pools.len(), game.world.ties_out().len());
        }
        // ISLA_LOADTEST=1 loads the island in ISLA_SAVE and reports what came back, history included
        if std::env::var("ISLA_LOADTEST").is_ok() {
            let ok = game.load_game();
            game.world.step(DT);
            let h = &game.world.history;
            println!("load test: {} rain ponds, {} animals with ties", game.world.pools.len(), game.world.ties_out().len());
            println!(
                "load test: loaded={} day {} with {} animals; history from day {} with {} samples, {} deaths",
                ok,
                game.world.day(),
                game.world.creatures.len(),
                h.start_day,
                h.points.len(),
                (0..NSP).map(|s| h.total_deaths(s)).sum::<u32>()
            );
        }
        // ISLA_OVERLAY=resources|herds shows that overlay zoomed out (for checking the art)
        match std::env::var("ISLA_OVERLAY").as_deref() {
            Ok("resources") => {
                game.view.show_resources = true;
                game.cam.zoom = 0.12;
                game.cam.target_zoom = 0.12;
            }
            Ok("herds") => {
                game.view.show_herds = true;
                game.view.show_territories = true;
                game.cam.zoom = 0.25;
                game.cam.target_zoom = 0.25;
            }
            _ => {}
        }
        // ISLA_BATTLE=<seconds> is the battle room after so long (ISLA_MEN, ISLA_HUNTERS, ISLA_BEASTS=0 as for --spy-test battle)
        if let Some(secs) = std::env::var("ISLA_BATTLE").ok().and_then(|v| v.parse::<f32>().ok()) {
            let n = |name: &str, or: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
            game.battle_room(Setup { men: n("ISLA_MEN", 12), near: n("ISLA_HUNTERS", 8).clamp(1, 2), late: n("ISLA_HUNTERS", 8).max(2) - 2, beasts: n("ISLA_BEASTS", 1) == 1, wild: n("ISLA_WILD", 1) == 1, night: n("ISLA_DUSK", 0) == 1, ..Default::default() });
            if let Some(q) = game.world.squad.as_mut() {
                q.returns = n("ISLA_RETURNS", 0) == 1;
            }
            for _ in 0..(secs / DT) as usize {
                game.world.go_on(DT);
            }
            if let Some(p) = game.world.battle_heart() {
                (game.cam.x, game.cam.y) = p;
            }
            // (ISLA_ISLAND=1: all of the island, as its button shows it, with ISLA_ZOOM=0.054)
            if n("ISLA_ISLAND", 0) == 1 {
                (game.cam.x, game.cam.y) = (terrain::WORLD_W * 0.5, terrain::WORLD_H * 0.5);
                game.looks.follows = false;
            }
            // (ISLA_CAMP=1: at one of their camps, if there is one; ISLA_DUSK=1 begins the battle as it gets dark)
            if let Some(c) = game.world.squad.as_ref().filter(|_| n("ISLA_CAMP", 0) == 1).and_then(|q| q.watch.groups.iter().filter_map(|g| g.camp).last()) {
                (game.cam.x, game.cam.y) = (c.fire.x, c.fire.y);
                game.looks.follows = false;
            }
            // (ISLA_JUMP=1: a new patrol on its way down)
            if n("ISLA_JUMP", 0) == 1 {
                if let Some(p) = game.world.patrol_jumps(-7.0) {
                    (game.cam.x, game.cam.y) = (p.0, p.1 - 60.0);
                    game.looks.follows = false;
                }
            }
            // (ISLA_HIM=1: at the Poacher's stand-in; 2: at a new one, as the button brings him back)
            if n("ISLA_HIM", 0) > 0 {
                if n("ISLA_HIM", 0) == 2 {
                    game.world.poacher_again();
                }
                if let Some(s) = game.world.squad.as_ref().and_then(|q| q.men[q.player()?].body.as_ref()) {
                    (game.cam.x, game.cam.y) = (s.x, s.y);
                }
                (game.paused, game.looks.follows) = (true, false);
            }
            // (ISLA_POSES=1: the men in rows, each in another pose, to check their pictures; the last two rows have fallen)
            if n("ISLA_POSES", 0) == 1 {
                let (x, y) = (game.cam.x, game.cam.y);
                let end = game.world.squad.as_ref().and_then(|q| q.men.iter().filter_map(|m| m.body.as_ref()?.end).next());
                for (k, s) in game.world.squad.iter_mut().flat_map(|q| q.men.iter_mut()).filter_map(|m| m.body.as_deref_mut()).enumerate() {
                    (s.x, s.y, s.aim) = (x + (k % 6) as f32 * 62.0 - 155.0, y + (k / 6) as f32 * 58.0 - 87.0, (k % 3) as f32 * std::f32::consts::FRAC_PI_2 - std::f32::consts::FRAC_PI_2);
                    s.end = end.filter(|_| k >= 12);
                    (s.hurt, s.swimming, s.reload_t, s.moving, s.dodge_t, s.kit.asleep, s.kit.up) = (100.0, k / 3 == 3 && k % 3 < 2, 0.0, false, 0.0, k == 11, None);
                    s.tool = if k / 3 % 2 == 0 { sim::spy::Tool::Revolver } else { sim::spy::Tool::Rifle };
                    s.stance = match k / 3 { 1 => sim::spy::Stance::Crouched, 2 => sim::spy::Stance::Prone, _ => sim::spy::Stance::Standing };
                    s.kit.swung = if k == 3 || k == 4 { 0.12 } else { 100.0 };
                }
                (game.paused, game.looks.follows) = (true, false);
            }
            let z = std::env::var("ISLA_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(0.9);
            (game.cam.zoom, game.cam.target_zoom) = (z, z);
        }
        // ISLA_TRACK=<minutes> is the Tracking Test after so long, with a shard taken half way
        if let Some(m) = std::env::var("ISLA_TRACK").ok().and_then(|v| v.parse::<f32>().ok()) {
            game.track_test();
            let n = (m * 60.0 / DT) as usize;
            for k in 0..n {
                if k == n / 2 {
                    game.world.decoy_shard();
                }
                game.world.go_on(DT);
            }
            game.with = game.world.spy.as_ref().map(|s| s.id);
            let z = std::env::var("ISLA_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(0.12);
            (game.cam.zoom, game.cam.target_zoom) = (z, z);
        }
        // ISLA_LINEUP=<zoom> is the raptors and the four hunter killers in a row (with ISLA_HOUR=<0-24>; ISLA_SPOT=<n> tries another place)
        if let Some(z) = std::env::var("ISLA_LINEUP").ok().and_then(|v| v.parse::<f32>().ok()) {
            game.track_test();
            let w = &mut game.world;
            let h = std::env::var("ISLA_HOUR").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(12.0);
            w.time = (w.time / sim::DAY_SECONDS).floor() * sim::DAY_SECONDS + sim::DAY_SECONDS * ((h - 6.0) / 24.0).rem_euclid(1.0);
            if let Some(at) = w.stage_lineup(std::env::var("ISLA_SPOT").ok().and_then(|v| v.parse().ok()).unwrap_or(8)) {
                (game.cam.x, game.cam.y) = at;
            }
            (game.cam.zoom, game.cam.target_zoom, game.with, game.minds, game.paused) = (z, z, None, false, true);
        }
        // ISLA_UI=menu shows the Interface menu; ISLA_UI=<digits> shows all but those parts (0-6, see UI_PART_NAMES);
        // ISLA_UI=all shows every part, including those hidden at the start;
        // ISLA_UI=none hides the whole interface (for checking the art)
        if let Ok(v) = std::env::var("ISLA_UI") {
            match v.as_str() {
                "menu" => game.view.ui_menu = true,
                // ISLA_UI=phone / phone-closed: the phone view with its species list open / folded
                "phone" => {
                    game.view.phone = true;
                    game.view.phone_list = true;
                }
                "all" => game.view.ui_hidden = [false; UI_PARTS],
                // ISLA_UI=confirm-new / phone-confirm-new: the new-island warning (full / phone view)
                "confirm-new" => game.view.confirm_new = true,
                "phone-confirm-new" => {
                    game.view.phone = true;
                    game.view.phone_list = false;
                    game.view.confirm_new = true;
                }
                "phone-stats" => {
                    game.view.phone = true;
                    game.view.phone_list = false;
                    game.view.phone_stats = true;
                }
                "phone-closed" => {
                    game.view.phone = true;
                    game.view.phone_list = false;
                }
                // ISLA_UI=night / phone-night: the Night light panel (full / phone view)
                "night" => game.view.night_panel = true,
                "phone-night" => {
                    game.view.phone = true;
                    game.view.phone_list = false;
                    game.view.night_panel = true;
                }
                "none" => {
                    game.view.ui_all_hidden = true;
                    game.view.ui_hint_at = get_time();
                }
                _ => {
                    game.view.ui_hidden = [false; UI_PARTS];
                    for ch in v.chars().filter_map(|c| c.to_digit(10)) {
                        if (ch as usize) < UI_PARTS {
                            game.view.ui_hidden[ch as usize] = true;
                        }
                    }
                    game.view.ui_menu = v.contains('m');
                }
            }
        }
        // ISLA_NIGHT=<0-100> holds the picture at night with that much light
        if let Some(v) = std::env::var("ISLA_NIGHT").ok().and_then(|v| v.parse::<f32>().ok()) {
            game.view.night_light = (v / 100.0).clamp(0.0, 1.0);
            game.view.night_hold = true;
        }
        // ISLA_STORY=stories|life|death|nudge|crossing|dawn shows the storyteller's page or notice (for checking the
        // art); ISLA_PAGE=<n> scrolls the page down that far
        if let Ok(v) = std::env::var("ISLA_STORY") {
            game.stage_story(&v);
        }
        // ISLA_WINDOW=elders|bookmarks|forecast|history (ISLA_TAB=0-3) shows that window in the picture (for checking the art)
        match std::env::var("ISLA_WINDOW").as_deref() {
            Ok("elders") => game.view.window = Window::Elders,
            Ok("bookmarks") => game.view.window = Window::Bookmarks,
            Ok("history") => {
                game.view.window = Window::History;
                game.view.hist_tab = std::env::var("ISLA_TAB").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                game.view.hist_log = std::env::var("ISLA_LOG").is_ok();
            }
            Ok("forecast") => {
                game.view.window = Window::Forecast;
                game.start_forecast(1);
                while game.job.is_some() {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    game.poll_forecast();
                }
            }
            _ => {}
        }
    }

    // ISLA_RUINS=<view> with --screenshot points the camera at an abandoned settlement (see ruins_art.rs)
    if mode == Mode::Screenshot {
        if let Ok(v) = std::env::var("ISLA_RUINS") {
            ruins_art::stage(&mut game.world, &mut game.cam, &v);
            game.paused = true;
            game.view.selected = None;
            game.view.follow = false;
            game.view.ui_all_hidden = true;
            game.view.ui_hint_at = -100.0;
        }
    }

    // ISLA_FIRE=<seconds>,<zoom>[,night] with --screenshot: a wildfire that has burnt so long in a dry spell, seen from above
    if mode == Mode::Screenshot {
        if let Ok(v) = std::env::var("ISLA_FIRE") {
            let w: Vec<&str> = v.split(',').collect();
            let num = |k: usize, or: f32| w.get(k).and_then(|v| v.parse().ok()).unwrap_or(or);
            (game.view.selected, game.view.follow) = (None, false);
            game.world.stage_fire(num(0, 60.0), w.contains(&"night"), w.contains(&"house"));
            if let Some((x, y)) = game.world.fire_front(w.contains(&"house")) {
                (game.cam.x, game.cam.y, game.cam.zoom, game.cam.target_zoom) = (x, y, num(1, 0.6), num(1, 0.6));
            }
            game.paused = true;
            // (with `ui`, the notice of it too, and the card of an animal it has burnt)
            if w.contains(&"ui") {
                game.paused = false;
                game.tell();
                game.paused = true;
                game.view.selected = game.world.creatures.iter().filter(|c| c.burn > 0.0).max_by(|a, b| a.burn.total_cmp(&b.burn)).map(|c| c.id);
            }
            game.view.ui_all_hidden = !w.contains(&"ui");
            game.view.ui_hint_at = -100.0;
        }
    }

    // set when the new-island warning is confirmed; the island is replaced at the top of the loop
    let mut new_island = false;
    let mut splash_up = true;
    // the choice of modes, and The Spy's Tale while it is played; None on The Living Island
    // (ISLA_SPY=<scene> for a picture of it, see `Front::stage`)
    let mut front = match mode {
        Mode::Play => Some(spy_ui::Front::new(game.view.phone)),
        Mode::Screenshot => std::env::var("ISLA_SPY").ok().map(|v| spy_ui::Front::stage(&v, &mut game)),
        _ => None,
    };
    // (ISLA_FILM=<file> films a fight in the testing room instead: raw frames, see `Front::film`)
    #[cfg(not(target_arch = "wasm32"))]
    if let (Mode::Screenshot, Ok(to)) = (mode, std::env::var("ISLA_FILM")) {
        let mut f = spy_ui::Front::new(false);
        let mut out = std::io::BufWriter::new(std::fs::File::create(to).expect("the film"));
        while f.film(&mut game) {
            let img = get_screen_data();
            for px in img.bytes.chunks(4) {
                std::io::Write::write_all(&mut out, &px[..3]).expect("the film");
            }
            next_frame().await;
        }
        return;
    }
    loop {
        let dt = get_frame_time().min(0.1);
        // (closing the window in the middle of The Spy's Tale is leaving off, not giving up)
        #[cfg(not(target_arch = "wasm32"))]
        if mode == Mode::Play {
            prevent_quit();
            if is_quit_requested() {
                if let Some(f) = front.as_mut() {
                    f.keep(&mut game);
                    f.track.hand_over();
                }
                break;
            }
        }
        // (0, for trying fires out: a dry, windy spell, and the brush alight at the pointer)
        if mode == Mode::Play && is_key_pressed(KeyCode::Key0) {
            let (mx, my) = mouse_position();
            let at = game.cam.to_world(mx, my);
            game.world.trial_fire(at.x, at.y);
        }
        if let Some(f) = front.as_mut() {
            match f.frame(&mut game, &mut sound, dt) {
                spy_ui::Next::Stay => {}
                spy_ui::Next::Leave => front = None,
                spy_ui::Next::Track => {
                    show_mouse(true);
                    game.track_test();
                    front = None;
                }
                spy_ui::Next::Battle => {
                    show_mouse(true);
                    game.looks.small = game.view.phone;
                    game.view.phone_list &= !game.view.phone;
                    (game.cam.zoom, game.cam.target_zoom) = (0.9, 0.9);
                    game.battle_room(Setup::default());
                    front = None;
                }
                spy_ui::Next::Room => f.open_room(&mut game),
                spy_ui::Next::NewIsland { land } => {
                    show_mouse(true);
                    loading_frame(sound.as_mut()).await;
                    let phone = game.view.phone;
                    let (hunters, prints) = (game.world.killers_wanted, game.world.many_prints);
                    game = Game::new((game.t * 1000.0) as u32 ^ game.world.terrain.seed.wrapping_mul(2654435761));
                    (game.world.killers_wanted, game.world.many_prints) = (hunters, prints);
                    game.view.phone = phone;
                    splash_up = true;
                    if land {
                        f.land(&mut game);
                    } else {
                        f.menu();
                    }
                }
            }
            frame += 1;
            // (ISLA_FRAME=<n> takes the picture sooner or later: a pulse charges for only 1.5 seconds)
            if mode == Mode::Screenshot && frame >= std::env::var("ISLA_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(40) {
                save_screenshot(&out);
                break;
            }
            next_frame().await;
            if splash_up {
                splash(SPLASH_OFF);
                splash_up = false;
            }
            continue;
        }
        #[cfg(windows)]
        if background && frame == 3 {
            winwin::send_to_back(TITLE, prev as _);
        }
        let mut inp = Input::default();
        if mode == Mode::Play {
            if game.view.renaming.is_some() {
                game.typing();
            } else {
                inp = read_input(&mut drag, game.world.time_of_day());
            }
        }
        // A press on the Night light slider belongs to it until let go: it doesn't pan, zoom or click the map.
        if mode == Mode::Play && !game.view.confirm_new {
            let m = vec2(mouse_position().0, mouse_position().1);
            if is_mouse_button_pressed(MouseButton::Left) && game.view.night_slider.map_or(false, |r| r.contains(m)) {
                game.view.night_drag = true;
            }
            if game.view.night_drag {
                game.view.slide_night_light(m.x);
                inp.drag = Vec2::ZERO;
                inp.click = None;
                inp.zoom_steps = 0.0;
                inp.zoom_at = None;
                game.view.night_drag = is_mouse_button_down(MouseButton::Left);
            }
        } else {
            game.view.night_drag = false;
        }
        // F5 first warns that the island will be lost; F5 again (or Enter) goes ahead, Esc keeps it.
        // While the warning is up, only taps and clicks (for its buttons) get through.
        if game.view.confirm_new {
            if inp.new_island || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                game.view.confirm_new = false;
                new_island = true;
            } else if inp.escape {
                game.view.confirm_new = false;
            }
            inp = Input { click: inp.click, ..Input::default() };
        } else if inp.new_island {
            game.view.confirm_new = true;
            game.view.phone_stats = false;
            inp = Input::default();
        }
        if inp.hide_ui {
            game.view.ui_all_hidden = !game.view.ui_all_hidden;
            game.view.ui_hint_at = get_time();
            if game.view.ui_all_hidden {
                game.view.ui_menu = false;
            }
        }
        if inp.ui_menu {
            game.view.ui_all_hidden = false;
            game.view.ui_menu = !game.view.ui_menu;
        }
        if inp.night {
            if game.view.ui_all_hidden {
                game.view.ui_all_hidden = false;
                game.view.night_panel = false;
            }
            game.view.toggle_night_panel();
        }
        if new_island {
            new_island = false;
            loading_frame(sound.as_mut()).await;
            let seed = (game.t * 1000.0) as u32 ^ game.world.terrain.seed.wrapping_mul(2654435761);
            // the interface stays as the person has set it
            let (phone, phone_list, ui_hidden) = (game.view.phone, game.view.phone_list, game.view.ui_hidden);
            let hush = game.world.stories.hush;
            let (night_panel, night_light, night_hold) = (game.view.night_panel, game.view.night_light, game.view.night_hold);
            game = Game::new(seed);
            game.world.stories.hush = hush;
            game.view.night_panel = night_panel;
            game.view.night_light = night_light;
            game.view.night_hold = night_hold;
            game.view.phone = phone;
            game.view.phone_list = phone_list;
            game.view.ui_hidden = ui_hidden;
            inp = Input::default();
            splash_up = true;
        }

        if mode == Mode::SelfTest {
            match frame {
                5 => {
                    cam_start = vec2(game.cam.x, game.cam.y);
                    travel_start = game.world.creatures.iter().map(|c| c.travelled).sum();
                    food_start = game.world.stats.food_eaten;
                    inp.speed = Some(2);
                }
                6..=65 => inp.pan = vec2(1.0, 0.4),
                70 => {
                    let moved = (vec2(game.cam.x, game.cam.y) - cam_start).length();
                    let travelled: f32 = game.world.creatures.iter().map(|c| c.travelled).sum::<f32>() - travel_start;
                    steps.push(TestStep {
                        step: "move",
                        passed: moved > 200.0 && travelled > 100.0,
                        detail: format!("camera panned {:.0} units with the arrow keys; the dinosaurs walked {:.0} units in total", moved, travelled),
                    });
                    let ctr = game.cam.to_world(screen_width() * 0.5, screen_height() * 0.5);
                    // (a sturdy, young-ish plant-eater, so it is still alive to check after the skip ahead)
                    let sturdy = |c: &&Creature| matches!(c.sp, ANKY | BRACH | PARA) && c.is_adult() && c.life_frac() < 0.6 && c.health > c.max_health() * 0.8;
                    if let Some(c) = game.world.creatures.iter().filter(sturdy).min_by(|a, b| dist(a.x, a.y, ctr.x, ctr.y).partial_cmp(&dist(b.x, b.y, ctr.x, ctr.y)).unwrap()) {
                        game.cam.x = c.x;
                        game.cam.y = c.y;
                        clicked_id = Some(c.id);
                    }
                }
                71 => {
                    // click where that creature is now (it may have taken a step since)
                    let at = clicked_id.and_then(|id| game.world.get(id)).map(|c| game.cam.to_screen(c.x, c.y));
                    inp.click = Some(at.unwrap_or(vec2(screen_width() * 0.5, screen_height() * 0.5)));
                }
                74 => {
                    inp.bookmark = true;
                    if let Some(id) = game.view.selected {
                        game.world.names.insert(id, "Test Subject".into());
                    }
                }
                76 => inp.window = Some(Window::Elders),
                78 => inp.window = Some(Window::Elders),
                80 => {
                    day_before = game.world.day();
                    inp.skip = Some(render::SkipTo::Hours(24));
                }
                _ => {}
            }
        }

        let click = inp.click;
        let before = (game.paused, game.view.selected);
        game.update(&inp, dt);
        if game.paused != before.0 {
            game.cues.push(if game.paused { "ui_pause" } else { "ui_resume" });
        }
        if game.view.selected.is_some() && game.view.selected != before.1 {
            game.cues.push("ui_select");
        }
        // F7 switches recolonisation from the sea on or off (off: true extinction runs)
        if is_key_pressed(KeyCode::F7) {
            let on = !game.world.immigration;
            game.world.set_immigration(on);
            let msg = if on { "Recolonisation from the sea: on (F7 to switch it off)" } else { "Recolonisation from the sea: off - extinctions are final (F7 to switch it back on)" };
            game.world.push_log(msg.to_string(), (200, 220, 255));
        }
        // R switches between the person's parts art and the drawn shapes
        if is_key_pressed(KeyCode::R) {
            let msg = if parts::toggle() { "Dinosaur art: parts sheet (R for the drawn shapes)" } else { "Dinosaur art: drawn shapes (R for the parts sheet)" };
            game.world.push_log(msg.to_string(), (200, 220, 255));
        }
        if let Some(au) = sound.as_mut() {
            if inp.mute {
                au.muted = !au.muted;
                let msg = if au.muted { "Sound off (X to turn it back on)" } else { "Sound on" };
                game.world.push_log(msg.to_string(), (200, 220, 255));
            }
            au.at_end = false;
            au.at_menu = false;
            for name in game.cues.drain(..) {
                au.cue(name, 0.4);
            }
            let live = !game.paused && game.ff_left == 0;
            // (the Tracking Test: what the hunter killers do is heard from where the camera is)
            let theirs = game.world.spy.as_mut().map_or(Vec::new(), |s| std::mem::take(&mut s.cues));
            for c in theirs.iter().filter(|_| live) {
                match c.at {
                    Some((x, y, reach)) if c.name.starts_with("killer_") => au.cue_at(c.name, &game.world, x, y, reach, c.volume),
                    None if c.name.starts_with("radio_") => au.cue(c.name, c.volume),
                    _ => {}
                }
            }
            // (the battle room likewise)
            for c in game.world.squad.as_mut().and_then(|q| q.heard.as_mut()).map_or(Vec::new(), std::mem::take) {
                if let Some((x, y, reach)) = c.at.filter(|_| live) {
                    au.cue_at(c.name, &game.world, x, y, reach, c.volume);
                }
            }
            au.hunt_sounds(&game.world, dt, live);
            let cam = &game.cam;
            let (sw, sh, zoom) = (screen_width(), screen_height(), cam.zoom);
            au.update(
                &mut game.world,
                |x, y| {
                    let s = cam.to_screen(x, y);
                    (s.x, s.y)
                },
                sw,
                sh,
                zoom,
                dt,
                live,
                |x, y| {
                    let w = cam.to_world(x, y);
                    (w.x, w.y)
                },
            );
        }
        // (the Tracking Test: his first shard brings them, and Mission Control's word of it)
        if let Some(wire) = killer_ui::Wire::comes(&mut game.world) {
            game.wire = Some(wire);
        }
        let hud = game.draw(click);
        if let Some(q) = game.wire.as_mut().filter(|_| !game.view.ui_all_hidden) {
            q.draw(&mut game.world, killer_ui::PANEL_TOP, if game.paused { 0.0 } else { dt });
        }
        game.wire = game.wire.take().filter(|q| !q.over() && game.world.spy.is_some());
        if mode == Mode::Screenshot && std::env::var("ISLA_RUINS").is_ok() {
            ruins_art::draw_labels(&game.world, &game.cam);
        }
        game.apply(click, &hud);
        // (the warning's New island button; the island is replaced at the start of the next frame)
        new_island |= hud.new_island;
        if hud.last_run {
            front = spy_ui::Front::review(&mut game);
        }
        frame += 1;

        // ISLA_TIP=<0-6> draws that stat's tooltip into the picture (for checking it)
        if mode == Mode::Screenshot {
            if let Some(k) = std::env::var("ISLA_TIP").ok().and_then(|v| v.parse::<usize>().ok()) {
                if let Some(c) = game.view.selected.and_then(|id| game.world.get(id)) {
                    let title = if k < 6 { STAT_NAMES[k] } else { "Fearsomeness" };
                    draw_tooltip(title, &stat_tip(c, k.min(6)));
                }
            }
        }
        if mode == Mode::Screenshot && frame >= 120 {
            save_screenshot(&out);
            break;
        }
        if mode == Mode::SelfTest && frame > 82 && game.ff_left == 0 {
            while game.world.stats.up_samples < 300.0 && game.world.day() < day_before + 6 {
                game.world.step(DT);
            }
            let s = game.world.stats;
            // (it may well have died since: a day is a good part of a life)
            let selected_ok = clicked_id.is_some();
            let day_ok = game.world.day() > day_before;
            let ate = s.food_eaten - food_start;
            steps.push(TestStep {
                step: "act",
                passed: selected_ok && day_ok && ate > 0.0 && s.water_drunk > 0.0 && s.sleeps > 0 && s.fish_eaten > 0.0,
                detail: format!(
                    "clicked and selected creature #{}; skipped from day {} to day {}; the island ate {:.0} food ({:.0} of it fish and crabs) and drank {:.0} water; {} naps; {} kills, {} hatchlings, {} shoves over personal space",
                    clicked_id.unwrap_or(0),
                    day_before,
                    game.world.day(),
                    ate,
                    s.fish_eaten,
                    s.water_drunk,
                    s.sleeps,
                    s.kills,
                    s.births,
                    s.shoves
                ),
            });
            let up_speed = s.up_speed / s.up_samples.max(1.0);
            let flat_speed = s.flat_speed / s.flat_samples.max(1.0);
            let up_burn = s.up_burn / s.up_samples.max(1.0);
            let flat_burn = s.flat_burn / s.flat_samples.max(1.0);
            steps.push(TestStep {
                step: "uphill",
                passed: s.up_samples > 20.0 && s.flat_samples > 20.0 && up_speed < flat_speed && up_burn > flat_burn,
                detail: format!(
                    "uphill walkers reached {:.0}% of their intended pace vs {:.0}% on level ground; movement hunger cost x{:.2} uphill vs x{:.2} level",
                    up_speed * 100.0,
                    flat_speed * 100.0,
                    up_burn,
                    flat_burn
                ),
            });
            // stats, inheritance, bookmarks, elders and the forecast
            let all: Vec<f32> = game.world.creatures.iter().flat_map(|c| c.stats.iter().copied()).collect();
            let in_range = all.iter().all(|&v| (1.0..=10.0).contains(&v) && v.fract() == 0.0);
            let mean = all.iter().sum::<f32>() / all.len().max(1) as f32;
            let mut rng = noise::Rng::new(5);
            let m = [9.0; 6];
            let f = [9.0; 6];
            let kids: Vec<[f32; 6]> = (0..400).map(|_| inherit_stats(&mut rng, DRYO, &m, &f)).collect();
            let kid_mean = kids.iter().flat_map(|k| k.iter()).sum::<f32>() / (400.0 * 6.0);
            let marked = clicked_id.map_or(false, |id| game.world.is_bookmarked(id) && game.world.names.contains_key(&id));
            let elders = game.world.creatures.iter().filter(|c| c.is_elder()).count();
            let declined = game.world.creatures.iter().filter(|c| c.is_elder() && c.decline() > 0.0).count();
            let progress = Arc::new(AtomicU32::new(0));
            let fc = forecast(game.world.clone(), 2, 99, progress);
            let life_hours = SPECIES.iter().map(|d| d.lifespan_s()).sum::<f32>() / SPECIES.len() as f32 / 3600.0;
            steps.push(TestStep {
                step: "stats",
                passed: in_range && (4.5..6.5).contains(&mean) && kid_mean > 7.0 && marked && elders > 0 && declined > 0 && fc.len() >= 3 && game.view.hud_drawn.iter().all(|&b| b),
                detail: format!(
                    "{} creatures' stats are whole numbers 1-10 averaging {:.2}; children of two 9-stat parents average {:.2}; named and bookmarked creature #{}: {}; {} elders, {} showing age decline; forecast produced {} daily samples; mean lifespan {:.2} real hours at x1",
                    game.world.creatures.len(),
                    mean,
                    kid_mean,
                    clicked_id.unwrap_or(0),
                    marked,
                    elders,
                    declined,
                    fc.len(),
                    life_hours
                ),
            });
            // experience, injuries, blood and sounds
            let cs = &game.world.creatures;
            let remembering = cs.iter().filter(|c| c.spots.iter().any(|s| s.uses > 0)).count();
            let killers = cs.iter().filter(|c| c.total_kills() > 0).count();
            let injured = cs.iter().filter(|c| c.is_injured()).count();
            let phobic = cs.iter().filter(|c| c.phobia != 0).count();
            let (built, good, missing, idle, bassy) = audio::sound_check();
            steps.push(TestStep {
                step: "experience",
                passed: remembering > 0 && (killers > 0 || s.kills == 0) && good == built && missing.is_empty() && idle.is_empty() && bassy,
                detail: format!(
                    "{} creatures remember places they've fed, drunk, fished or hunted; {} hunters carry kill records; {} are injured, {} have a phobia; {} blood drops on the ground; {} of {} sounds decode, missing: {:?}, built in but never played: {:?}, giants' stomps bassier than small footfalls: {}",
                    remembering,
                    killers,
                    injured,
                    phobic,
                    game.world.blood.len(),
                    good,
                    built,
                    missing,
                    idle,
                    bassy
                ),
            });
            // saving: the whole island goes through the save format and comes back the same
            // (in memory, so a real save on this computer is never overwritten)
            let ties = game.world.ties_out();
            let ties_ok = !ties.is_empty() && bincode::serialize(&ties).ok().and_then(|b| bincode::deserialize::<Vec<(u32, sim::bonds::Ties)>>(&b).ok()).map_or(false, |t| t.len() == ties.len() && t.iter().zip(&ties).all(|(a, b)| a.0 == b.0 && a.1.iter().zip(&b.1).all(|(x, y)| x.id == y.id && x.s == y.s && x.tie == y.tie)));
            let meta = SaveMeta { version: SAVE_VERSION, cam: (game.cam.x, game.cam.y, game.cam.zoom), selected: game.view.selected, speed: game.speed };
            let save_ok = match bincode::serialize(&(&meta, &game.world)) {
                Ok(bytes) => match bincode::deserialize::<(SaveMeta, World)>(&bytes) {
                    Ok((m2, w2)) => {
                        let same = w2.creatures.len() == game.world.creatures.len()
                            && w2.day() == game.world.day()
                            && w2.creatures.iter().zip(&game.world.creatures).all(|(a, b)| a.id == b.id && a.stats == b.stats && a.x == b.x && a.kills_by == b.kills_by)
                            && w2.names == game.world.names
                            && w2.bookmarks.len() == game.world.bookmarks.len()
                            && m2.selected == meta.selected;
                        // and the loaded island keeps running
                        let mut w3 = w2.clone();
                        for _ in 0..40 {
                            w3.step(DT);
                        }
                        Some((bytes.len(), same, w3.creatures.len()))
                    }
                    Err(_) => None,
                },
                Err(_) => None,
            };
            steps.push(TestStep {
                step: "save",
                passed: ties_ok && save_ok.map_or(false, |(_, same, n)| same && n > 0),
                detail: match save_ok {
                    Some((n, same, alive)) => format!("the island saved to {:.1} MB and loaded back {} (animals, positions, stats, kills, names, bookmarks, day); the loaded island ran on with {} animals", n as f32 / 1_048_576.0, if same { "identical" } else { "DIFFERENT" }, alive),
                    None => "the island could not be saved and loaded".into(),
                },
            });
            let h = game.view.hud_drawn;
            steps.push(TestStep {
                step: "hud",
                passed: h.iter().all(|&b| b),
                detail: format!(
                    "top bar (day, season, weather, clock, wind, speed) {}, species census {}, creature panel (health, hunger, thirst, temper, 6 stats + fearsomeness) {}, minimap {}, elders window opened",
                    h[0], h[1], h[2], h[3]
                ),
            });
            write_results(&out, &steps);
            save_screenshot(&format!("{}.png", out.trim_end_matches(".json")));
            break;
        }
        next_frame().await;
        // the island has been drawn, so the page can take its splash away
        if splash_up {
            splash(SPLASH_OFF);
            splash_up = false;
        }
    }
}

/// Time the parts of a frame (simulation, map, panels, sound, the whole frame) at several zoom
/// levels on a lived-in island, without making any sound.
async fn bench() {
    let t0 = crate::clock::Instant::now();
    let mut game = Game::new(20261217);
    let memory = || std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).map(|l| l[6..].trim().to_string())).unwrap_or_default();
    println!("island {} x {}: made in {:.2} s, {} animals, {} trees, {} plants, peak memory {}", WORLD_W, WORLD_H, t0.elapsed().as_secs_f32(), game.world.creatures.len(), game.world.trees.len(), game.world.plants.len(), memory());
    let days: u32 = std::env::var("ISLA_BENCH_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
    while game.world.day() < days {
        game.world.step(DT);
    }
    game.world.prof = [0.0; 8];
    let t0 = crate::clock::Instant::now();
    let steps = std::env::var("ISLA_BENCH_STEPS").ok().and_then(|v| v.parse().ok()).unwrap_or((DAY_SECONDS / DT) as usize);
    for _ in 0..steps {
        game.world.step(DT);
    }
    println!("  animals: threats {:.3} ms, temper/nest/drink/food {:.3} ms, breeding..sleep {:.3} ms, movement {:.3} ms", game.world.prof[3] * 1000.0 / steps as f64, game.world.prof[4] * 1000.0 / steps as f64, game.world.prof[5] * 1000.0 / steps as f64, game.world.prof[6] * 1000.0 / steps as f64);
    println!("  per step: plants/trees/carcasses {:.3} ms, nests/herds {:.3} ms, animals {:.3} ms", game.world.prof[0] * 1000.0 / steps as f64, game.world.prof[1] * 1000.0 / steps as f64, game.world.prof[2] * 1000.0 / steps as f64);
    println!("day {}: {:.2} ms per simulation step ({} animals, {} blood drops)", days, t0.elapsed().as_secs_f64() * 1000.0 / steps as f64, game.world.creatures.len(), game.world.blood.len());
    let mut au = audio::Audio::load().await;
    au.muted = true;
    let (sx, sy) = (game.world.stage_x, game.world.stage_y);
    for zoom in [0.15f32, 0.3, 0.5, 0.9, 1.6] {
        game.cam.x = sx;
        game.cam.y = sy;
        game.cam.zoom = zoom;
        game.cam.target_zoom = zoom;
        let (mut sim, mut world_ms, mut hud, mut snd, mut frame) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let (mut worst_frame, mut worst_sim, mut worst_art) = (0.0f64, 0.0f64, 0.0f64);
        let n = 60;
        for k in 0..n + 10 {
            let f0 = crate::clock::Instant::now();
            let a = crate::clock::Instant::now();
            for _ in 0..4 {
                game.world.step(DT * 0.25);
            }
            let sim_t = a.elapsed().as_secs_f64();
            let a = crate::clock::Instant::now();
            game.art.update(&game.world, 1.0 / 60.0);
            worst_art = worst_art.max(a.elapsed().as_secs_f64());
            let a = crate::clock::Instant::now();
            draw_world(&game.world, &game.art, &game.cam, &game.view, game.t);
            let world_t = a.elapsed().as_secs_f64();
            let a = crate::clock::Instant::now();
            let _ = game.draw_hud_only();
            let hud_t = a.elapsed().as_secs_f64();
            let a = crate::clock::Instant::now();
            let cam = &game.cam;
            au.update(&mut game.world, |x, y| { let s = cam.to_screen(x, y); (s.x, s.y) }, screen_width(), screen_height(), cam.zoom, 1.0 / 60.0, true, |x, y| { let w = cam.to_world(x, y); (w.x, w.y) });
            let snd_t = a.elapsed().as_secs_f64();
            next_frame().await;
            if k >= 10 {
                sim += sim_t;
                world_ms += world_t;
                hud += hud_t;
                snd += snd_t;
                frame += f0.elapsed().as_secs_f64();
                worst_frame = worst_frame.max(f0.elapsed().as_secs_f64());
                worst_sim = worst_sim.max(sim_t);
            }
        }
        let ms = |v: f64| v * 1000.0 / n as f64;
        println!(
            "zoom {:.2}: sim {:.2} ms, map {:.2} ms, panels {:.2} ms, sound {:.2} ms, whole frame {:.2} ms (worst frame {:.1} ms, worst sim {:.1} ms, worst map-texture refresh {:.1} ms)",
            zoom,
            ms(sim),
            ms(world_ms),
            ms(hud),
            ms(snd),
            ms(frame),
            worst_frame * 1000.0,
            worst_sim * 1000.0,
            worst_art * 1000.0
        );
    }
}
/// Run the island and count behaviours that look unnatural, per species: flip-flopping between two
/// actions, sharp spins on the move, standing stuck while meant to be going somewhere, bodies piled on
/// top of each other, walking into the sea, impossible speeds, endless chases, sleeping or grazing while
/// being chased. Prints rates and the worst cases.
fn audit(days: u32) {
    use std::collections::HashMap;
    struct Track {
        x: f32,
        y: f32,
        heading: f32,
        state: State,
        last_change: f32,
        prev_state: State,
        hist: std::collections::VecDeque<(f32, f32)>,
        hunt: Option<(u32, f32)>,
    }
    let mut w = World::new(20261217);
    let mut tracks: HashMap<u32, Track> = HashMap::new();
    let n_sp = SPECIES.len();
    let mut alive_s = vec![0.0f32; n_sp]; // creature-seconds
    let mut flips: HashMap<(usize, String), u32> = HashMap::new();
    let mut spins = vec![0u32; n_sp];
    let mut stuck: HashMap<(usize, String), f32> = HashMap::new();
    let mut overlap = vec![0.0f32; n_sp];
    let mut ocean = vec![0.0f32; n_sp];
    let mut fast = vec![0u32; n_sp];
    let mut long_chase = vec![0u32; n_sp];
    let mut sleep_hunted = vec![0.0f32; n_sp];
    let mut graze_hunted = vec![0.0f32; n_sp];
    let mut changes = vec![0u32; n_sp];
    let mut examples: Vec<String> = Vec::new();
    let mut near = Vec::new();
    let mut step_i = 0u64;
    while w.day() <= days {
        w.step(DT);
        step_i += 1;
        let t = w.time;
        // who is being chased right now (by an animal in full pursuit within 160)
        let mut chased: HashMap<u32, f32> = HashMap::new();
        for c in &w.creatures {
            if c.state == State::Hunting {
                if let Some(tid) = c.target_id {
                    if let Some(p) = w.get(tid) {
                        let d = dist(c.x, c.y, p.x, p.y);
                        if d < 160.0 {
                            chased.insert(tid, d);
                        }
                    }
                }
            }
        }
        for c in &w.creatures {
            let sp = c.sp;
            alive_s[sp] += DT;
            let tr = tracks.entry(c.id).or_insert(Track { x: c.x, y: c.y, heading: c.heading, state: c.state, last_change: t, prev_state: c.state, hist: Default::default(), hunt: None });
            // flip-flop: A -> B -> A within 3 s
            if c.state != tr.state {
                changes[sp] += 1;
                if c.state == tr.prev_state && t - tr.last_change < 3.0 {
                    let mut pair = [format!("{:?}", tr.state), format!("{:?}", c.state)];
                    pair.sort();
                    *flips.entry((sp, format!("{}<->{}", pair[0], pair[1]))).or_insert(0) += 1;
                    if std::env::var("ISLA_AUDIT_SP").ok().and_then(|v| v.parse::<usize>().ok()) == Some(sp) && examples.len() < 12 {
                        examples.push(format!(
                            "{:?}->{:?} hunger {:.0} thirst {:.0} fatigue {:.0} water {} goal {:.0} away, speed {:.0}",
                            tr.state,
                            c.state,
                            c.hunger,
                            c.thirst,
                            c.fatigue,
                            w.terrain.water_at(c.x, c.y) != Water::None,
                            dist(c.x, c.y, c.tx, c.ty),
                            c.speed_now
                        ));
                    }
                }
                tr.prev_state = tr.state;
                tr.state = c.state;
                tr.last_change = t;
            }
            // sharp spin while moving
            let mut dh = (c.heading - tr.heading).rem_euclid(std::f32::consts::TAU);
            if dh > std::f32::consts::PI {
                dh = std::f32::consts::TAU - dh;
            }
            if c.speed_now > 8.0 && dh > 1.5 && c.lunge_t <= 0.0 {
                spins[sp] += 1;
            }
            // impossible speed
            let moved = dist(c.x, c.y, tr.x, tr.y);
            if moved / DT > c.def().max_speed * 1.6 + 5.0 {
                fast[sp] += 1;
            }
            // stuck while meant to be going somewhere
            tr.hist.push_back((t, moved));
            while tr.hist.front().map_or(false, |h| t - h.0 > 4.0) {
                tr.hist.pop_front();
            }
            let recent: f32 = tr.hist.iter().map(|h| h.1).sum();
            let goal_far = dist(c.x, c.y, c.tx, c.ty) > 60.0;
            if matches!(c.state, State::Hunting | State::Fleeing | State::SeekingWater | State::Migrating | State::SeekingMate | State::TrackingHerd | State::TrackingBlood | State::Foraging)
                && goal_far
                && recent < 3.0
                && tr.hist.len() >= 15
            {
                *stuck.entry((sp, format!("{:?}", c.state))).or_insert(0.0) += DT;
            }
            // in the sea
            if !w.terrain.is_land(c.x, c.y) {
                ocean[sp] += DT;
            }
            // endless chase of one target
            match (c.state == State::Hunting, c.target_id) {
                (true, Some(tid)) => match tr.hunt {
                    Some((id, since)) if id == tid => {
                        if t - since > 45.0 {
                            long_chase[sp] += 1;
                            tr.hunt = Some((tid, t)); // count once per 45 s
                        }
                    }
                    _ => tr.hunt = Some((tid, t)),
                },
                _ => tr.hunt = None,
            }
            if chased.contains_key(&c.id) {
                if c.state == State::Sleeping {
                    sleep_hunted[sp] += DT;
                }
                if matches!(c.state, State::Grazing | State::CalmGrazing | State::Drinking | State::Resting | State::Feeding) {
                    graze_hunted[sp] += DT;
                }
            }
            tr.x = c.x;
            tr.y = c.y;
            tr.heading = c.heading;
        }
        // bodies piled on top of each other (sampled once a second)
        if step_i % 4 == 0 {
            for c in &w.creatures {
                w.creature_grid.query(c.x, c.y, c.radius() * 2.0, &mut near);
                let r1 = c.radius();
                let piled = near.iter().any(|&j| {
                    let o = &w.creatures[j as usize];
                    o.id != c.id && o.alive && dist(c.x, c.y, o.x, o.y) < 0.5 * (r1 + o.radius()) && c.state != State::Hunting && o.state != State::Hunting && o.sp == c.sp
                });
                if piled {
                    overlap[c.sp] += 1.0;
                }
            }
        }
        tracks.retain(|id, _| w.get(*id).is_some());
    }
    let per_min = |v: f32, sp: usize| v / (alive_s[sp] / 60.0).max(1.0);
    println!("Per species, per animal-minute (lower is better):");
    println!("{:16} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8}", "species", "changes", "spins", "piled%", "sea s", "fast", "chase45", "sleepChs", "grazeChs", "stuck s");
    for sp in 0..n_sp {
        let stuck_s: f32 = stuck.iter().filter(|((s, _), _)| *s == sp).map(|(_, v)| *v).sum();
        println!(
            "{:16} {:>8.2} {:>8.2} {:>8.2} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>8.2}",
            SPECIES[sp].name,
            per_min(changes[sp] as f32, sp),
            per_min(spins[sp] as f32, sp),
            overlap[sp] * 4.0 * DT / alive_s[sp].max(1.0) * 100.0,
            per_min(ocean[sp], sp),
            per_min(fast[sp] as f32, sp),
            per_min(long_chase[sp] as f32, sp),
            per_min(sleep_hunted[sp], sp),
            per_min(graze_hunted[sp], sp),
            per_min(stuck_s, sp)
        );
    }
    let mut f: Vec<_> = flips.into_iter().collect();
    f.sort_by(|a, b| b.1.cmp(&a.1));
    println!("Most frequent flip-flops (A->B->A within 3 s), per animal-minute:");
    for ((sp, pair), n) in f.iter().take(14) {
        println!("  {:16} {:32} {:.3}", SPECIES[*sp].name, pair, per_min(*n as f32, *sp));
    }
    for e in &examples {
        println!("  example: {}", e);
    }
    let mut s: Vec<_> = stuck.into_iter().collect();
    s.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("Stuck (not moving though its goal is far), seconds per animal-minute:");
    for ((sp, st), v) in s.iter().take(10) {
        println!("  {:16} {:20} {:.3}", SPECIES[*sp].name, st, per_min(*v, *sp));
    }
}
#[cfg(test)]
mod save_tests {
    use super::*;

    fn meta() -> SaveMeta {
        SaveMeta { version: SAVE_VERSION, cam: (0.0, 0.0, 1.0), selected: None, speed: 1 }
    }

    #[test]
    fn buildings_and_favourite_beds_survive_a_save() {
        let mut w = World::new(5);
        for _ in 0..40 {
            w.step(0.25);
        }
        let b = w.nav.as_ref().unwrap().ruins.buildings[0].clone();
        w.creatures[0].den = (b.x, b.y);
        w.creatures[0].den_n = 3;
        let id = w.creatures[0].id;
        let (_, mut back) = island_from(&island_bytes(&meta(), &w).unwrap()).unwrap();
        let (n, m) = (w.nav.clone().unwrap(), back.nav.clone().unwrap());
        assert_eq!(n.ruins.buildings.len(), m.ruins.buildings.len());
        assert_eq!(n.fits, m.fits);
        assert_eq!(n.walls, m.walls);
        assert!(!n.ruins.piers.is_empty());
        assert_eq!(n.ruins.piers, m.ruins.piers);
        assert_eq!(w.terrain.decks, back.terrain.decks);
        assert!(!n.ruins.planes.is_empty());
        assert_eq!(n.ruins.planes, m.ruins.planes);
        assert!(n.ruins.portal.is_some());
        assert_eq!(n.ruins.portal, m.ruins.portal);
        let c = back.creatures.iter().find(|c| c.id == id).unwrap();
        assert_eq!((c.den, c.den_n), ((b.x, b.y), 3));
        for _ in 0..40 {
            back.step(0.25);
        }
    }

    #[test]
    fn an_island_from_before_piers_loads_without_one() {
        let w = World::new(5);
        let whole = island_bytes(&meta(), &w).unwrap();
        let n = w.nav.as_ref().unwrap();
        let tail = bincode::serialize(&n.ruins.piers).unwrap().len() + bincode::serialize(&n.ruins.planes).unwrap().len() + bincode::serialize(&n.ruins.portal).unwrap().len();
        let (_, mut back) = island_from(&whole[..whole.len() - tail]).unwrap();
        let m = back.nav.clone().unwrap();
        assert!(m.ruins.piers.is_empty() && m.ruins.portal.is_none() && back.terrain.decks.is_empty());
        assert_eq!(n.ruins.buildings.len(), m.ruins.buildings.len());
        for _ in 0..40 {
            back.step(0.25);
        }
    }

    #[test]
    fn an_island_from_before_buildings_loads_without_them() {
        let mut w = World::new(5);
        w.nav = None;
        let whole = island_bytes(&meta(), &w).unwrap();
        let tail = bincode::serialize(&(None::<&ruins::Ruins>, w.dens_out())).unwrap().len() + bincode::serialize(&w.stories).unwrap().len() + bincode::serialize(&Vec::<ruins::Pier>::new()).unwrap().len() + bincode::serialize(&Vec::<ruins::Plane>::new()).unwrap().len() + bincode::serialize(&None::<ruins::Portal>).unwrap().len();
        let (_, mut back) = island_from(&whole[..whole.len() - tail]).unwrap();
        assert!(back.nav.is_none());
        assert_eq!(back.creatures.len(), w.creatures.len());
        for _ in 0..40 {
            back.step(0.25);
        }
    }

    #[test]
    fn life_stories_survive_a_save_and_older_saves_begin_them_afresh() {
        let mut w = World::new(5);
        for _ in 0..2400 {
            w.step(0.25);
        }
        w.stories.hush = true;
        let whole = island_bytes(&meta(), &w).unwrap();
        let (_, back) = island_from(&whole).unwrap();
        assert!(back.stories.hush && back.stories.lives.len() == w.stories.lives.len());
        for (id, l) in &w.stories.lives {
            let m = &back.stories.lives[id];
            assert_eq!((l.moments.len(), l.mother, l.young.len()), (m.moments.len(), m.mother, m.young.len()));
        }
        let tail = bincode::serialize(&w.stories).unwrap().len();
        let (_, mut old) = island_from(&whole[..whole.len() - tail]).unwrap();
        assert!(old.stories.lives.is_empty());
        for _ in 0..40 {
            old.step(0.25);
        }
        assert!(old.creatures.iter().all(|c| old.stories.lives.contains_key(&c.id)));
    }
}
