// Art and HUD: painted-map island, varied top-down dinosaurs with fight / takedown / call / courtship
// animations, overgrazing overlay, windows for elders, bookmarks and the population forecast.

use crate::history::*;
use crate::sim::*;
use crate::species::*;
use crate::sprites::*;
use crate::terrain::*;
use macroquad::prelude::*;

#[path = "hurt.rs"]
pub mod hurt;

#[path = "stories_ui.rs"]
mod stories_ui;

// ---- See-through drawing. A sneaking hunter is drawn a little translucent. These stand in for
// macroquad's own draw calls everywhere in this file (a module's own functions take precedence over
// the prelude's glob import) and scale each colour's opacity by FADE, which is 1 (solid) except while
// such a creature is being drawn.
thread_local! {
    static FADE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}
fn faded(c: Color) -> Color {
    let f = FADE.with(|f| f.get());
    if f >= 1.0 {
        c
    } else {
        Color::new(c.r, c.g, c.b, c.a * f)
    }
}
/// Draws everything translucent (opacity x`f`) until it is dropped.
struct FadeGuard;
impl FadeGuard {
    fn new(f: f32) -> FadeGuard {
        FADE.with(|c| c.set(f));
        FadeGuard
    }
}
impl Drop for FadeGuard {
    fn drop(&mut self) {
        FADE.with(|c| c.set(1.0));
    }
}
/// How solid a creature is drawn: a sneaking hunter is a little see-through.
pub const SNEAK_OPACITY: f32 = 0.5;
/// And a Deinosuchus sunk in a river or lake is very faint (where it swims, parts of it are fainter still).
const SUNK_OPACITY: f32 = 0.12;
fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
    macroquad::shapes::draw_line(x1, y1, x2, y2, thickness, faded(color))
}
fn draw_circle(x: f32, y: f32, r: f32, color: Color) {
    macroquad::shapes::draw_circle(x, y, r, faded(color))
}
fn draw_circle_lines(x: f32, y: f32, r: f32, thickness: f32, color: Color) {
    macroquad::shapes::draw_circle_lines(x, y, r, thickness, faded(color))
}
fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
    macroquad::shapes::draw_rectangle(x, y, w, h, faded(color))
}
fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
    macroquad::shapes::draw_rectangle_lines(x, y, w, h, thickness, faded(color))
}
fn draw_ellipse(x: f32, y: f32, w: f32, h: f32, rotation: f32, color: Color) {
    macroquad::shapes::draw_ellipse(x, y, w, h, rotation, faded(color))
}
fn draw_triangle(v1: Vec2, v2: Vec2, v3: Vec2, color: Color) {
    macroquad::shapes::draw_triangle(v1, v2, v3, faded(color))
}
fn draw_poly(x: f32, y: f32, sides: u8, radius: f32, rotation: f32, color: Color) {
    macroquad::shapes::draw_poly(x, y, sides, radius, rotation, faded(color))
}
#[allow(clippy::too_many_arguments)]
fn draw_arc(x: f32, y: f32, sides: u8, radius: f32, rotation: f32, thickness: f32, arc: f32, color: Color) {
    macroquad::shapes::draw_arc(x, y, sides, radius, rotation, thickness, arc, faded(color))
}
fn draw_texture_ex(texture: &Texture2D, x: f32, y: f32, color: Color, params: DrawTextureParams) {
    macroquad::texture::draw_texture_ex(texture, x, y, faded(color), params)
}
/// (Meshes carry their colour in each corner: the bending tails and Stegosaurus' torso.)
fn draw_mesh(mesh: &Mesh) {
    if FADE.with(|f| f.get()) >= 1.0 {
        return macroquad::models::draw_mesh(mesh);
    }
    let vertices = mesh.vertices.iter().map(|v| Vertex { color: faded(Color::from(v.color)).into(), ..*v }).collect();
    macroquad::models::draw_mesh(&Mesh { vertices, indices: mesh.indices.clone(), texture: mesh.texture.clone() })
}

/// The light of the portal at work, over the dark that lies on what the player can't see; and whoever stands before it, over that again.
pub fn draw_portal_light(world: &World, art: &Art, cam: &Cam, t: f32) {
    let (Some(on), Some(p)) = (world.portal_on(), world.nav.as_ref().and_then(|n| n.ruins.portal)) else { return };
    let Some(s) = &world.spy else { return };
    let night = night_depth(world.time_of_day());
    // (from far off at night, as long as he isn't in a building)
    let far = (1.0 - dist(s.x, s.y, p.x, p.y) / 1600.0).clamp(0.0, 1.0) * night;
    let much = if world.spy_sees(p.x, p.y - 20.0, 40.0) { 0.12 + 0.8 * night } else if world.indoors(s.x, s.y) { 0.0 } else { 0.8 * far };
    if much <= 0.02 {
        return;
    }
    crate::ruins_art::portal_light(&art.sprites, cam, &p, on, t, much);
    let before = |x: f32, y: f32, r: f32| y > p.y - 6.0 && y < p.y + 60.0 && (x - p.x).abs() < 45.0 + r;
    for c in world.creatures.iter().filter(|c| c.alive && !world.is_spy(c.id) && before(c.x, c.y, c.radius()) && !world.lies_hidden(c) && world.spy_sees(c.x, c.y, c.radius() * c.draw_scale())) {
        draw_creature(c, cam, t, false, false, head_turn(world, c, t), world.sunk_share(c));
    }
    if before(s.x, s.y, 8.0) {
        crate::spy_ui::draw_spy(world, cam, t);
    }
}

pub struct Cam {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub target_zoom: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Cam {
    pub fn new() -> Cam {
        // original camera: centre (0.52, 0.50), zoom 0.72 (0.065..2.4)
        Cam { x: WORLD_W * 0.52, y: WORLD_H * 0.50, zoom: 0.72, target_zoom: 0.72, min_zoom: 0.053, max_zoom: 2.4, vx: 0.0, vy: 0.0 }
    }
    pub fn to_screen(&self, x: f32, y: f32) -> Vec2 {
        vec2((x - self.x) * self.zoom + screen_width() * 0.5, (y - self.y) * self.zoom + screen_height() * 0.5)
    }
    pub fn to_world(&self, sx: f32, sy: f32) -> Vec2 {
        vec2((sx - screen_width() * 0.5) / self.zoom + self.x, (sy - screen_height() * 0.5) / self.zoom + self.y)
    }
}

pub fn rgb(c: (u8, u8, u8)) -> Color {
    Color::from_rgba(c.0, c.1, c.2, 255)
}
fn shade(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}
fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Shift a colour's hue (in turns) and brightness.
fn vary(c: Color, hue: f32, light: f32) -> Color {
    let (r, g, b) = (c.r, c.g, c.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let mut h = if d < 1e-5 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    let s = if max < 1e-5 { 0.0 } else { d / max };
    let v = (max * light).min(1.0);
    h = (h + hue).rem_euclid(1.0);
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r2, g2, b2) = match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color::new(r2, g2, b2, c.a)
}

pub const VEG_CELL: f32 = 200.0;

pub struct Art {
    pub terrain: Texture2D,
    /// The same picture, smaller, as bytes (width, height, red-green-blue): the end screen of The Spy's Tale keeps it.
    pub small: (u16, u16, Vec<u8>),
    pub veg: Texture2D,
    veg_img: Image,
    veg_timer: f32,
    /// Resource areas: food plants (green), tree foliage (teal) and drinking water (blue).
    pub res: Texture2D,
    res_img: Image,
    /// The person's pixel-art sprite pack (terrain tiles, trees, plants, rocks).
    pub sprites: Sprites,
    /// Scenery only: rocks in the highlands, mushrooms and flowers on the jungle floor and plains.
    pub decor: Vec<Decor>,
}

#[derive(Clone, Copy)]
pub struct Decor {
    pub x: f32,
    pub y: f32,
    pub sheet: u8, // 0 rocks, 1 plants
    pub row: u8,
    pub idx: u8,
    pub size: f32,
}

/// Scatter scenery over the island (looks only; nothing interacts with it).
fn make_decor(world: &World) -> Vec<Decor> {
    let t = &world.terrain;
    let mut rng = crate::noise::Rng::new(t.seed as u64 * 7 + 3);
    let mut out = Vec::new();
    // `rows` lists (row, first, last) ranges of sprites to choose from
    let place = |rng: &mut crate::noise::Rng, out: &mut Vec<Decor>, n: usize, want: &dyn Fn(f32, f32) -> bool, sheet: u8, rows: &[(u8, u8, u8)], size: (f32, f32)| {
        let mut placed = 0;
        let mut guard = 0;
        while placed < n && guard < n * 30 {
            guard += 1;
            let x = rng.range(300.0, WORLD_W - 300.0);
            let y = rng.range(300.0, WORLD_H - 300.0);
            if !want(x, y) {
                continue;
            }
            let (row, a, b) = rows[rng.below(rows.len())];
            let idx = a + rng.below((b - a + 1) as usize) as u8;
            out.push(Decor { x, y, sheet, row, idx, size: rng.range(size.0, size.1) });
            placed += 1;
        }
    };
    let highland = |x: f32, y: f32| t.biome_at(x, y) == Biome::Highlands;
    let peak = |x: f32, y: f32| t.biome_at(x, y) == Biome::Highlands && t.elev_at(x, y) > 0.68;
    let jungle = |x: f32, y: f32| t.biome_at(x, y) == Biome::Jungle;
    let plains = |x: f32, y: f32| t.biome_at(x, y) == Biome::Plains;
    // small rocks and boulders on the hills, big formations on the peaks
    // (only pebbles now: the big boulders are real obstacles in the simulation, drawn separately)
    place(&mut rng, &mut out, by_area(700), &highland, 0, &[(1, 0, 7), (3, 0, 8)], (20.0, 42.0));
    let _ = peak;
    // mushrooms and berries on the jungle floor; flowers on the plains
    place(&mut rng, &mut out, by_area(700), &jungle, 1, &[(3, 0, 10), (4, 0, 5), (5, 6, 10)], (18.0, 30.0));
    place(&mut rng, &mut out, by_area(500), &plains, 1, &[(1, 0, 10)], (20.0, 30.0));
    out
}

impl Art {
    pub fn new(world: &World) -> Art {
        let (w, h, buf) = world.terrain.render_rgba();
        let tex = Texture2D::from_rgba8(w as u16, h as u16, &buf);
        tex.set_filter(FilterMode::Linear);
        let (sw, sh) = (w.min(900), w.min(900) * h / w);
        let small = (sw as u16, sh as u16, (0..sw * sh).flat_map(|i| { let p = ((i / sw * h / sh) * w + i % sw * w / sw) * 4; [buf[p], buf[p + 1], buf[p + 2]] }).collect());
        let vw = (WORLD_W / VEG_CELL) as u16;
        let vh = (WORLD_H / VEG_CELL) as u16;
        let veg_img = Image::gen_image_color(vw, vh, Color::new(0.0, 0.0, 0.0, 0.0));
        let veg = Texture2D::from_image(&veg_img);
        veg.set_filter(FilterMode::Linear);
        let res_img = Image::gen_image_color(vw, vh, Color::new(0.0, 0.0, 0.0, 0.0));
        let res = Texture2D::from_image(&res_img);
        res.set_filter(FilterMode::Linear);
        let sprites = Sprites::load();
        crate::parts::init();
        let mut decor = make_decor(world);
        if let Some(n) = &world.nav {
            decor.retain(|d| !n.ruins.built_on(d.x, d.y, 14.0));
        }
        let mut a = Art { terrain: tex, small, veg, veg_img, veg_timer: 0.0, res, res_img, sprites, decor };
        a.refresh_vegetation(world);
        a
    }

    /// Overgrazed ground shows as bare brown patches; refreshed about once a second.
    pub fn update(&mut self, world: &World, dt: f32) {
        self.veg_timer -= dt;
        if self.veg_timer <= 0.0 {
            self.veg_timer = 1.0;
            self.refresh_vegetation(world);
        }
    }

    fn refresh_vegetation(&mut self, world: &World) {
        let vw = self.veg_img.width as usize;
        let vh = self.veg_img.height as usize;
        let mut sum = vec![0.0f32; vw * vh];
        let mut cnt = vec![0u16; vw * vh];
        for p in world.plants.iter().filter(|p| p.kind < FISH) {
            let cx = ((p.x / VEG_CELL) as usize).min(vw - 1);
            let cy = ((p.y / VEG_CELL) as usize).min(vh - 1);
            let health = 0.5 * (p.food / p.max) + 0.5 * p.vigor;
            sum[cy * vw + cx] += health;
            cnt[cy * vw + cx] += 1;
        }
        for i in 0..vw * vh {
            let c = if cnt[i] == 0 {
                Color::new(0.0, 0.0, 0.0, 0.0)
            } else {
                let h = sum[i] / cnt[i] as f32;
                let t = ((0.62 - h) / 0.45).clamp(0.0, 1.0);
                Color::new(0.50, 0.38, 0.22, t * 0.62)
            };
            self.veg_img.set_pixel((i % vw) as u32, (i / vw) as u32, c);
        }
        self.veg.update(&self.veg_img);

        // resource areas
        let mut food = vec![0.0f32; vw * vh];
        let mut foliage = vec![0.0f32; vw * vh];
        let mut water = vec![false; vw * vh];
        let mut fish = vec![0.0f32; vw * vh];
        let cell = |x: f32, y: f32| ((y / VEG_CELL) as usize).min(vh - 1) * vw + ((x / VEG_CELL) as usize).min(vw - 1);
        for p in &world.plants {
            if p.kind >= FISH {
                fish[cell(p.x, p.y)] += p.food;
            } else {
                food[cell(p.x, p.y)] += p.food;
            }
        }
        for t in &world.trees {
            foliage[cell(t.x, t.y)] += t.foliage;
        }
        let ponds = world.ponds_active();
        for wp in &world.terrain.water_points {
            if wp.permanent || ponds {
                water[cell(wp.x, wp.y)] = true;
            }
        }
        for i in 0..vw * vh {
            let fk = (fish[i] / 80.0).min(1.0);
            let c = if water[i] {
                // brighter, whiter water where fish are plentiful
                Color::new(0.25 + 0.6 * fk, 0.62 + 0.33 * fk, 1.0, 0.6 + 0.3 * fk)
            } else if fk > 0.05 {
                // crabs on the shore
                Color::new(1.0, 0.55, 0.3, 0.3 + 0.5 * fk)
            } else {
                let f = (food[i] / 45.0).min(1.0);
                let g = (foliage[i] / 160.0).min(1.0);
                let rich = f.max(g);
                if rich < 0.03 {
                    Color::new(0.0, 0.0, 0.0, 0.0)
                } else {
                    // yellow-green for ground plants, teal for tree foliage
                    let mix = g / (f + g).max(0.001);
                    Color::new(0.75 - 0.55 * mix - 0.2 * f, 0.85, 0.25 + 0.45 * mix, 0.12 + 0.45 * rich)
                }
            };
            self.res_img.set_pixel((i % vw) as u32, (i / vw) as u32, c);
        }
        self.res.update(&self.res_img);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Window {
    None,
    Elders,
    Bookmarks,
    Forecast,
    History,
    /// The life story of one animal (`View::life`), and the stories told at dawn (see stories_ui.rs).
    Life,
    Stories,
}

/// Where a tap on a story leads: to an animal (or where it was, if it has died), its life, or the stories.
#[derive(Clone, Copy, PartialEq)]
pub enum Go {
    Animal(u32, f32, f32),
    Life(u32),
    Stories,
    /// The wildfire, wherever its flames are by then.
    Fire,
}

/// The storyteller's quiet notice.
#[derive(Clone)]
pub struct Notice {
    pub head: String,
    pub text: String,
    pub go: Go,
    /// When it came up and how long it stays (seconds of play).
    pub at: f32,
    pub stay: f32,
}

pub struct View {
    pub show_scent: bool,
    pub show_resources: bool,
    pub show_herds: bool,
    pub show_territories: bool,
    pub selected: Option<u32>,
    pub follow: bool,
    pub hud_drawn: [bool; 4],
    pub window: Window,
    pub renaming: Option<String>,
    pub scroll: usize,
    /// History window: which tab is open, which species' lines are hidden, and a log scale.
    pub hist_tab: usize,
    pub hist_hide: [bool; NSP],
    pub hist_log: bool,
    /// Parts of the interface the person has hidden (see UI_PART_NAMES), and everything at once (I).
    pub ui_hidden: [bool; UI_PARTS],
    pub ui_all_hidden: bool,
    /// The Interface menu (O): a checklist of the parts to show.
    pub ui_menu: bool,
    /// When the whole interface was last hidden or shown (for the brief reminder of how to undo it).
    pub ui_hint_at: f64,
    /// Phone view: the rest of the interface gives way to a collapsible species list with the
    /// population (for small touch screens); `phone_list` is whether that list is open.
    pub phone: bool,
    pub phone_list: bool,
    /// Phone view: the selected creature's stats card is open.
    pub phone_stats: bool,
    /// The "start a new island?" warning is showing (F5, or Reset island in the phone view).
    pub confirm_new: bool,
    /// The Night light panel (Q): how much light is left in the depth of night, from 0 (pitch dark) to
    /// 1 (as bright as day), and whether the picture is held at full night whatever the time.
    /// Only the drawing uses these; the animals' own senses don't.
    pub night_panel: bool,
    pub night_light: f32,
    pub night_hold: bool,
    /// Where the panel's slider was last drawn (None while it isn't showing), and whether it is being dragged.
    pub night_slider: Option<Rect>,
    pub night_drag: bool,
    /// Whose life story is open, how far down its page (or the stories') is scrolled, and how far it can be.
    pub life: Option<u32>,
    pub page: f32,
    pub page_max: f32,
    pub notice: Option<Notice>,
}

/// The light left at night unless the person changes it.
pub const NIGHT_LIGHT: f32 = 0.55;

pub use crate::sim::sleep::night_depth;

/// The time of day as a 24-hour clock.
pub fn clock_text(tod: f32) -> String {
    let hours = (tod * 24.0 + 6.0) % 24.0;
    format!("{:02}:{:02}", hours as u32, (hours.fract() * 60.0) as u32)
}

pub const UI_PARTS: usize = 7;
pub const UI_PART_NAMES: [&str; UI_PARTS] = ["Top bar", "Species census", "Creature panel", "Island events", "Buttons and overlays", "Minimap", "Key help bar"];
/// The parts hidden until the person turns them on (O): the island events (messages) and the minimap.
pub const UI_HIDDEN_AT_START: [bool; UI_PARTS] = [false, false, false, true, false, true, false];

impl View {
    /// The light on the island in the picture now, 0 (pitch dark) to 1 (day).
    pub fn light_now(&self, tod: f32) -> f32 {
        let depth = if self.night_hold { 1.0 } else { night_depth(tod) };
        1.0 - (1.0 - self.night_light) * depth
    }
    /// Sets the night light from a press or drag at `x` on the panel's slider, in steps of 1%.
    pub fn slide_night_light(&mut self, x: f32) {
        if let Some(r) = self.night_slider {
            self.night_light = (((x - r.x - NIGHT_KNOB) / (r.w - NIGHT_KNOB * 2.0)).clamp(0.0, 1.0) * 100.0).round() / 100.0;
        }
    }
    /// Opens or closes the Night light panel (the phone view's list and stats card make way for it).
    pub fn toggle_night_panel(&mut self) {
        self.night_panel = !self.night_panel;
        if self.night_panel {
            self.phone_list = false;
            self.phone_stats = false;
        }
    }
    /// Whether part `k` of the interface is showing.
    pub fn ui_shows(&self, k: usize) -> bool {
        !self.ui_all_hidden && !self.ui_hidden[k]
    }
}

/// The steps the time buttons take (Jon, 22 Dec 2026).
#[derive(Clone, Copy, PartialEq)]
pub enum SkipTo {
    /// The next full daylight, soon after sunrise.
    Daytime,
    /// The next full night, soon after sunset.
    Nighttime,
    /// This many hours of the island's clock (24: the same time tomorrow).
    Hours(u32),
}

/// The time buttons at `tod`: the first goes to nighttime by day, and to daytime from sunset to sunrise.
pub fn skips(tod: f32) -> [SkipTo; 4] {
    let other = if tod < crate::sim::sleep::SUNSET { SkipTo::Nighttime } else { SkipTo::Daytime };
    [other, SkipTo::Hours(24), SkipTo::Hours(6), SkipTo::Hours(1)]
}

impl SkipTo {
    pub fn label(self) -> &'static str {
        match self {
            SkipTo::Daytime => "To daytime",
            SkipTo::Nighttime => "To nighttime",
            SkipTo::Hours(24) => "+1 day",
            SkipTo::Hours(6) => "+6 hours",
            _ => "+1 hour",
        }
    }
    fn short(self) -> &'static str {
        match self {
            SkipTo::Hours(6) => "+6 h",
            SkipTo::Hours(1) => "+1 h",
            s => s.label(),
        }
    }
    fn doing(self) -> &'static str {
        match self {
            SkipTo::Daytime => "Skipping to daytime...",
            SkipTo::Nighttime => "Skipping to nighttime...",
            SkipTo::Hours(24) => "Skipping 1 day...",
            SkipTo::Hours(6) => "Skipping 6 hours...",
            _ => "Skipping 1 hour...",
        }
    }
    /// How many seconds of the island's life that is from `time`.
    pub fn seconds(self, time: f32) -> f32 {
        match self {
            SkipTo::Hours(h) => h as f32 * crate::sim::sleep::HOUR,
            SkipTo::Daytime | SkipTo::Nighttime => {
                // (0.03 of a day past sunrise or sunset, when the twilight is over)
                let goal = if self == SkipTo::Daytime { 0.03 } else { crate::sim::sleep::SUNSET + 0.03 };
                let left = (goal - (time / DAY_SECONDS).fract()).rem_euclid(1.0) * DAY_SECONDS;
                if left < 1.0 { left + DAY_SECONDS } else { left }
            }
        }
    }
}

#[derive(Default)]
pub struct HudOut {
    pub consumed: bool,
    pub select: Option<u32>,
    pub jump_species: Option<usize>,
    pub jump_to: Option<Vec2>,
    pub rename: bool,
    pub bookmark: bool,
    pub save: bool,
    pub close: bool,
    pub forecast_days: Option<u32>,
    pub open: Option<Window>,
    /// 0 resources, 1 scent, 2 herds, 3 territories
    pub toggle: Option<u8>,
    pub save_game: bool,
    pub load_game: bool,
    /// Hand over the recording of the player's last runs as a file.
    pub save_track: bool,
    /// Open the end screen of the last run of The Spy's Tale again.
    pub last_run: bool,
    /// Skip ahead (the time buttons), or stop a skip under way.
    pub skip: Option<SkipTo>,
    pub stop_skip: bool,
    /// The person confirmed the new-island warning: replace this island with a new one.
    pub new_island: bool,
    /// A tap on a story, a life story or the stories page to open, and nudges turned off (true) or on.
    pub go: Option<Go>,
    pub life: Option<u32>,
    pub stories: bool,
    pub hush: Option<bool>,
}

/// What the forecast window shows.
pub struct ForecastView<'a> {
    pub running: Option<(u32, u32)>,
    pub runs: &'a [Vec<DaySample>],
    pub days: u32,
    /// How many copies of the island a forecast runs (one per CPU core, 3 to 8).
    pub n_runs: usize,
}

const TILE: f32 = 110.0;

/// Pixel-art ground tiles laid over the painted island when zoomed in. Each tile is a soft-edged
/// blob, drawn larger than its grid cell, nudged off the grid and mirrored at random, so neighbours
/// overlap and blend into one surface; tiles also fade where their neighbours are another biome,
/// letting the painted blend shape the edges.
fn draw_tiles(world: &World, art: &Art, cam: &Cam) {
    let z = cam.zoom;
    let fade = ((z - 0.22) / 0.2).clamp(0.0, 1.0);
    if fade <= 0.0 {
        return;
    }
    let t = &world.terrain;
    let soft = &art.sprites.soft;
    let a = cam.to_world(0.0, 0.0);
    let b = cam.to_world(screen_width(), screen_height());
    let tx0 = ((a.x / TILE).floor() as i32 - 1).max(0);
    let ty0 = ((a.y / TILE).floor() as i32 - 1).max(0);
    let tx1 = ((b.x / TILE).ceil() as i32 + 1).min((WORLD_W / TILE) as i32);
    let ty1 = ((b.y / TILE).ceil() as i32 + 1).min((WORLD_H / TILE) as i32);
    let dry = world.weather == Weather::Dry;
    let ponds_full = world.pond_level > 0.3;
    // what a spot looks like: 0 skip (open water keeps its painted look), 10+ a land biome
    let class = |x: f32, y: f32| -> u8 {
        match t.water_at(x, y) {
            Water::Lake | Water::River => return 0,
            // a seasonal pond is open water while it's full
            Water::Seasonal if ponds_full => return 0,
            _ => {}
        }
        match t.biome_at(x, y) {
            Biome::Ocean | Biome::River => 0,
            Biome::Coast => 10,
            Biome::Plains => 11,
            Biome::Jungle => 12,
            Biome::Highlands => 13,
        }
    };
    let size = TILE * 1.7 * z;
    for ty in ty0..ty1 {
        for tx in tx0..tx1 {
            let h = hash2(tx, ty);
            // off the grid by up to a fifth of a tile either way
            let jx = (((h >> 3) & 255) as f32 / 255.0 - 0.5) * 0.4 * TILE;
            let jy = (((h >> 11) & 255) as f32 / 255.0 - 0.5) * 0.4 * TILE;
            let cx = (tx as f32 + 0.5) * TILE + jx;
            let cy = (ty as f32 + 0.5) * TILE + jy;
            let k = class(cx, cy);
            if k == 0 {
                continue;
            }
            let mut same = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if class(cx + dx as f32 * TILE * 0.6, cy + dy as f32 * TILE * 0.6) == k {
                        same += 1;
                    }
                }
            }
            let purity = ((same as f32 / 9.0 - 0.2) / 0.8).clamp(0.0, 1.0);
            if purity <= 0.0 {
                continue;
            }
            let v = (h >> 19) as usize;
            let e = t.elev_at(cx, cy);
            // mostly plain tiles so the ground reads as one surface; a decorated one now and then
            let plain = v % 7 != 0;
            const PLAIN_GRASS: [(usize, usize); 6] = [(0, 0), (0, 1), (0, 8), (0, 9), (1, 1), (1, 9)];
            let (rect, base) = match k {
                10 => (soft.pick(0, 2, 0, if plain { 3 } else { 9 }, h), 0.4),
                11 => {
                    if dry {
                        (soft.pick(1, 4, 0, 9, h), 0.45)
                    } else if plain {
                        let (r, i) = PLAIN_GRASS[v % PLAIN_GRASS.len()];
                        (soft.pick(1, r, i, i, 0), 0.45)
                    } else {
                        (soft.pick(1, 1, 0, 9, h), 0.45)
                    }
                }
                12 => (soft.pick(1, if plain { 2 } else { 3 }, 0, 9, h), 0.48),
                _ => {
                    if e > 0.78 {
                        (soft.pick(0, 3, 0, 9, h), 0.46)
                    } else if v % 3 == 0 {
                        (soft.pick(0, 0, 0, 9, h), 0.42)
                    } else {
                        (soft.pick(0, 4, 0, 9, h), 0.42)
                    }
                }
            };
            let Some(r) = rect else { continue };
            // a little of the painted hillshade: higher ground a touch brighter
            let light = (0.82 + 0.3 * e).min(1.05);
            let s = cam.to_screen(cx, cy);
            soft.draw(r, s.x, s.y, size, (h & 1 == 1, h & 2 == 2), Color::new(light, light, light, base * fade * purity));
        }
    }
}
fn rot(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}

pub fn draw_world(world: &World, art: &Art, cam: &Cam, view: &View, t: f32) {
    clear_background(Color::from_rgba(14, 38, 66, 255));
    let tl = cam.to_screen(0.0, 0.0);
    let full = vec2(GRID_W as f32 * CELL_SIZE * cam.zoom, GRID_H as f32 * CELL_SIZE * cam.zoom);
    draw_texture_ex(&art.terrain, tl.x, tl.y, WHITE, DrawTextureParams { dest_size: Some(full), ..Default::default() });
    draw_tiles(world, art, cam);
    let vsize = vec2(art.veg.width() * VEG_CELL * cam.zoom, art.veg.height() * VEG_CELL * cam.zoom);
    draw_texture_ex(&art.veg, tl.x, tl.y, WHITE, DrawTextureParams { dest_size: Some(vsize), ..Default::default() });
    if view.show_resources {
        draw_texture_ex(&art.res, tl.x, tl.y, WHITE, DrawTextureParams { dest_size: Some(vsize), ..Default::default() });
    }
    let z = cam.zoom;
    let view_min = cam.to_world(-80.0, -80.0);
    let view_max = cam.to_world(screen_width() + 80.0, screen_height() + 80.0);
    let visible = |x: f32, y: f32| x > view_min.x && x < view_max.x && y > view_min.y && y < view_max.y;

    // seasonal ponds (fixed hollows that fill and empty with the weather) and rain ponds (which fill
    // now and then and dry up over about 20 days): (centre, radius when full, how full, damp margin)
    let pond_list = world
        .terrain
        .ponds
        .iter()
        .map(|p| (p.x, p.y, p.r * (0.35 + 0.75 * world.pond_level), world.pond_level))
        .chain(world.pools.iter().map(|p| (p.x, p.y, p.radius(), p.level())));
    for (px, py, pr, lvl) in pond_list {
        if !visible(px, py) {
            continue;
        }
        let s = cam.to_screen(px, py);
        if lvl > 0.02 {
            // soft-edged water: a damp margin, then layers that deepen towards the middle, each a
            // little off-centre and turned so the outline isn't a perfect oval
            let r = pr * z;
            let a = lvl.sqrt();
            let seed = px * 0.013 + py * 0.007;
            draw_ellipse(s.x, s.y, r * 1.25, r * 1.08, seed.to_degrees() % 180.0, Color::new(0.30, 0.36, 0.22, 0.18 * a));
            for k in 0..5 {
                let f = 1.0 - k as f32 * 0.17;
                let ox = (seed * 3.1 + k as f32 * 1.7).sin() * r * 0.06;
                let oy = (seed * 2.3 + k as f32 * 2.1).cos() * r * 0.05;
                let rot_deg = (seed * 57.0 + k as f32 * 31.0) % 180.0;
                let depth = k as f32 / 4.0;
                draw_ellipse(s.x + ox, s.y + oy, r * f, r * f * (0.84 + 0.04 * k as f32), rot_deg, Color::new(0.30 - 0.08 * depth, 0.55 - 0.08 * depth, 0.58, (0.3 + 0.18 * depth) * a));
            }
        }
    }

    crate::wildfire_art::draw_scars(world, cam);
    crate::ruins_art::draw_ground(world, cam);

    // Scenery, undergrowth and plants are drawn grouped by picture sheet (shadows, then rocks, then the
    // plant sheet, then the tree sheet, then plain shapes), so the graphics card gets a handful of
    // large batches instead of switching pictures thousands of times a frame.
    let sp = &art.sprites;
    let rocks_on = z > 0.3;
    let cover_on = z > 0.3;
    let plants_on = z > 0.45;
    // (scenery, undergrowth and plants under a rain pond are hidden while it holds water)
    let flooded = |x: f32, y: f32| world.pools.iter().any(|p| p.wet() && dist(p.x, p.y, x, y) < p.radius() * 0.92);
    let decor: Vec<&Decor> = if rocks_on { art.decor.iter().filter(|d| visible(d.x, d.y) && !flooded(d.x, d.y)).collect() } else { Vec::new() };
    let cover: Vec<&Cover> = if cover_on { world.cover.iter().filter(|c| visible(c.x, c.y) && !flooded(c.x, c.y) && world.wild.scar_at(c.x, c.y, world.time) < 0.5).collect() } else { Vec::new() };
    let plants: Vec<&Plant> = if plants_on { world.plants.iter().filter(|p| visible(p.x, p.y) && !flooded(p.x, p.y)).collect() } else { Vec::new() };
    let trees: Vec<&Tree> = {
        let mut v: Vec<&Tree> = world.trees.iter().filter(|tr| visible(tr.x, tr.y)).collect();
        v.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());
        v
    };
    // the sprite for a food plant: (true = tree sheet, rect)
    let plant_sprite = |p: &Plant| -> Option<(bool, Rect)> {
        let h = hash2(p.x as i32, p.y as i32);
        match p.kind {
            P_JUNGLE => sp.plants.pick(0, 0, 4, h).map(|r| (false, r)),
            P_PLAINS => sp.plants.pick(0, 5, 10, h).map(|r| (false, r)),
            P_BANK => sp.plants.pick(2, 0, 4, h).map(|r| (false, r)),
            P_HIGHLAND => sp.trees.pick(4, 0, 11, h).map(|r| (true, r)),
            // (wave 1 plant kinds)
            P_FERN => sp.trees.pick(3, 7, 11, h).map(|r| (true, r)),
            P_HORSETAIL => sp.plants.pick(2, 6, 9, h).map(|r| (false, r)),
            P_CYCAD => sp.plants.pick(2, 5, 5, h).map(|r| (false, r)),
            P_FRUIT => sp.plants.pick(5, 6, 9, h).map(|r| (false, r)),
            _ => sp.trees.pick(2, 0, 11, h).map(|r| (true, r)),
        }
    };
    let plant_tint = |p: &Plant| {
        let v = p.vigor.clamp(0.0, 1.0);
        Color::new(0.85 + 0.15 * v, 0.62 + 0.38 * v, 0.42 + 0.58 * v, 0.95)
    };

    // 1. ground shadows: rocks, undergrowth and trees
    for d in decor.iter().filter(|d| d.sheet == 0) {
        let s = cam.to_screen(d.x, d.y);
        let h = d.size * z;
        draw_ellipse(s.x + h * 0.1, s.y, h * 0.55, h * 0.18, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
    }
    for cv in &cover {
        let s = cam.to_screen(cv.x, cv.y);
        let r = cv.r * z;
        draw_ellipse(s.x + r * 0.15, s.y + r * 0.2, r * 0.9, r * 0.8, 0.0, Color::new(0.05, 0.12, 0.05, 0.22));
    }
    if z > 0.2 {
        for tr in &trees {
            let s = cam.to_screen(tr.x, tr.y);
            let r = (tr.r * z).max(1.2);
            let foot = s.y + r * 1.5;
            draw_ellipse(s.x + r * 0.3, foot - r * 0.1, r * 1.0, r * 0.38, 0.0, Color::new(0.0, 0.05, 0.02, 0.3));
        }
    }
    // 2. boulders (solid, and they block sight), then pebbles
    let rocks: Vec<&Rock> = world.rocks.iter().filter(|r| r.kind < crate::ruins::PORTAL && visible(r.x, r.y)).collect();
    for rk in &rocks {
        let s = cam.to_screen(rk.x, rk.y);
        let r = rk.r * z;
        draw_ellipse(s.x + r * 0.25, s.y + r * 0.45, r * 1.15, r * 0.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    }
    for rk in &rocks {
        let (row, from, to) = if rk.r < 24.0 { if rk.kind % 2 == 0 { (1, 0, 7) } else { (3, 0, 8) } } else if rk.kind % 2 == 0 { (0, 0, 7) } else { (2, 0, 6) };
        if let Some(rc) = sp.rocks.pick(row, from, to, (rk.kind as u32).wrapping_mul(2654435761)) {
            let s = cam.to_screen(rk.x, rk.y);
            let r = rk.r * z;
            sp.rocks.draw_standing(rc, s.x, s.y + r * 0.6, (r * 2.3).max(3.0), WHITE);
        }
    }
    for d in decor.iter().filter(|d| d.sheet == 0) {
        if let Some(r) = sp.rocks.get(d.row as usize, d.idx as usize) {
            let s = cam.to_screen(d.x, d.y);
            let h = d.size * z;
            sp.rocks.draw_standing(r, s.x, s.y + h * 0.1, h, WHITE);
        }
    }
    let portal = world.nav.as_ref().and_then(|n| n.ruins.portal);
    if let Some(p) = portal {
        crate::ruins_art::portal(sp, cam, &p, false, world.portal_on(), t);
    }
    // 3. the plant sheet: mushrooms and flowers, then food plants (sized by the food left on them,
    //    browning as their roots weaken)
    for d in decor.iter().filter(|d| d.sheet != 0) {
        if let Some(r) = sp.plants.get(d.row as usize, d.idx as usize) {
            let s = cam.to_screen(d.x, d.y);
            sp.plants.draw_centred(r, s.x, s.y, d.size * z, Color::new(1.0, 1.0, 1.0, 0.9));
        }
    }
    for p in plants.iter().filter(|p| p.kind < FISH && p.food / p.max > 0.08) {
        if let Some((false, rc)) = plant_sprite(p) {
            let s = cam.to_screen(p.x, p.y);
            sp.plants.draw_centred(rc, s.x, s.y, (12.0 + 22.0 * (p.food / p.max).clamp(0.0, 1.0)) * z, plant_tint(p));
        }
    }
    // 4. the tree sheet: fern clumps where small animals hide, then fern-like food plants
    for cv in &cover {
        let s = cam.to_screen(cv.x, cv.y);
        let r = cv.r * z;
        let h = hash2(cv.x as i32, cv.y as i32);
        let row = 2 + (h % 3) as usize;
        if let Some(a) = sp.trees.pick(row, 0, 11, h >> 3) {
            sp.trees.draw_centred(a, s.x, s.y, r * 1.7, Color::new(1.0, 1.0, 1.0, 0.95));
        }
        if let Some(b) = sp.trees.pick(4, 0, 11, h >> 7) {
            sp.trees.draw_centred(b, s.x - r * 0.45, s.y + r * 0.3, r * 1.0, Color::new(0.9, 0.95, 0.9, 0.95));
        }
    }
    for p in plants.iter().filter(|p| p.kind < FISH && p.food / p.max > 0.08) {
        if let Some((true, rc)) = plant_sprite(p) {
            let s = cam.to_screen(p.x, p.y);
            sp.trees.draw_centred(rc, s.x, s.y, (12.0 + 22.0 * (p.food / p.max).clamp(0.0, 1.0)) * z, plant_tint(p));
        }
    }
    // 4b. (wave 1) small game: colony homes (busy or quiet), and the animals bursting out of them
    if z > 0.3 {
        for col in world.colonies.iter().filter(|c| visible(c.x, c.y) && !flooded(c.x, c.y)) {
            let s = cam.to_screen(col.x, col.y);
            let col_i = if col.busy() { 0 } else { 1 };
            if let Some(rc) = sp.small_homes.get(col.home as usize, col_i) {
                let a = if col.count < 0.5 { 0.7 } else { 0.95 };
                sp.small_homes.draw_centred(rc, s.x, s.y, 54.0 * z, Color::new(1.0, 1.0, 1.0, a));
            }
        }
    }
    if z > 0.25 {
        for r in world.runners.iter().filter(|r| visible(r.x, r.y) && world.spy.as_ref().map_or(true, |s| s.end.is_some() || world.watching() || world.spy_sees(r.x, r.y, 4.0))) {
            let s = cam.to_screen(r.x, r.y);
            // alert pose while it freezes, then three running frames
            let frame = if r.age < crate::smallgame::SG_ALERT { 0 } else { 1 + ((r.age * 12.0) as usize) % 3 };
            if let Some(rc) = sp.small_animals.get(r.animal as usize, frame) {
                let size = match r.animal {
                    0..=3 => 22.0,
                    4 | 5 => 18.0,
                    _ => 14.0,
                } * z;
                // (the sheet's animals face up the picture)
                sp.small_animals.draw_rotated(rc, s.x, s.y, size, r.heading + std::f32::consts::FRAC_PI_2, WHITE);
            }
        }
    }
    // 5. shapes: fish shoals, crabs and grazed-down stubs
    for p in &plants {
        let s = cam.to_screen(p.x, p.y);
        let full = (p.food / p.max).clamp(0.0, 1.0);
        if p.kind == FISH {
            // a little shoal circling; more fish the fuller the stock
            let n = (1.0 + full * 3.0) as i32;
            for k in 0..n {
                let a = t * 0.9 + k as f32 * 1.7 + p.x * 0.03;
                let fx = s.x + a.cos() * 9.0 * z;
                let fy = s.y + a.sin() * 6.0 * z;
                draw_ellipse(fx, fy, 4.0 * z, 1.6 * z, (a + 1.57).to_degrees(), Color::new(0.85, 0.92, 0.95, 0.85));
            }
        } else if p.kind == CRAB {
            if full > 0.15 {
                let r = 3.0 * z;
                for leg in -1..=1 {
                    let lx = leg as f32 * r * 0.8;
                    draw_line(s.x + lx, s.y, s.x + lx * 1.4, s.y - r * 1.3, 1.0, Color::new(0.9, 0.4, 0.2, 0.9));
                    draw_line(s.x + lx, s.y, s.x + lx * 1.4, s.y + r * 1.3, 1.0, Color::new(0.9, 0.4, 0.2, 0.9));
                }
                draw_ellipse(s.x, s.y, r * 1.3, r, 0.0, Color::new(0.95, 0.45, 0.22, 0.95));
            }
        } else if full <= 0.08 {
            // eaten to the ground: a small stub, greyer when the roots are weak
            let v = p.vigor.clamp(0.0, 1.0);
            draw_circle(s.x, s.y, 3.0 * z, Color::new(0.55 - 0.15 * v, 0.45 + 0.15 * v, 0.30, 0.8));
        }
    }
    for n in &world.nests {
        if !visible(n.x, n.y) {
            continue;
        }
        let s = cam.to_screen(n.x, n.y);
        let r = (10.0 * z).max(3.0);
        draw_circle(s.x, s.y, r * 1.4, Color::new(0.45, 0.33, 0.18, 0.9));
        draw_circle(s.x, s.y, r, Color::new(0.33, 0.24, 0.12, 1.0));
        for e in 0..n.eggs {
            let a = e as f32 * 2.4;
            let wob = if n.timer < 10.0 { (t * 20.0 + e as f32).sin() * 0.15 } else { 0.0 };
            draw_ellipse(s.x + a.cos() * r * 0.4, s.y + a.sin() * r * 0.4, r * 0.38, r * 0.3, (a + wob).to_degrees(), Color::new(0.95, 0.92, 0.82, 1.0));
        }
    }

    // Carcasses: a fallen body that is picked to the bone
    crate::killer_ui::new_frame(world);
    if let Some(tale) = world.spy.as_ref().and_then(|s| s.tale()) {
        // (the remains there are in the Poacher's Tale go to bones by the end)
        for k in tale.remains.iter().filter(|k| visible(k.x, k.y)) {
            draw_carcass(&Carcass { meat: k.meat * (1.0 - k.age / crate::sim::spy::poach::REMAINS_LAST).max(0.0), ..*k }, cam, t);
        }
    }
    for k in &world.carcasses {
        if !visible(k.x, k.y) {
            continue;
        }
        draw_carcass(k, cam, t);
        crate::killer_ui::body_light(world, k, cam, t, 1.6 - 0.6 * crate::sim::sleep::night_depth(world.time_of_day()));
    }

    // Blood: drops left by bleeding animals, darkening and fading as they dry
    for d in &world.blood {
        if !visible(d.x, d.y) {
            continue;
        }
        let s = cam.to_screen(d.x, d.y);
        let k = (d.age / BLOOD_LIFE).clamp(0.0, 1.0);
        let r = (d.size * z * 1.3).max(1.6);
        let col = Color::new(0.62 - 0.32 * k, 0.03, 0.03, 0.95 * (1.0 - k * k));
        draw_circle(s.x, s.y, r, col);
        if r > 2.5 {
            // (no two splashes alike)
            let a = d.x * 0.37 + d.y * 0.11;
            for (i, f) in [0.5, 0.35, 0.25].into_iter().enumerate() {
                let a = a + i as f32 * 2.2;
                draw_circle(s.x + a.cos() * r * (1.2 + 0.25 * i as f32), s.y + a.sin() * r * (1.2 + 0.25 * i as f32), r * f, col);
            }
        }
    }

    if view.show_scent {
        for c in &world.creatures {
            if !visible(c.x, c.y) {
                continue;
            }
            let sc = c.def().scent;
            for k in 0..TRAIL_LEN {
                let idx = (c.trail_head + TRAIL_LEN - k) % TRAIL_LEN;
                let (px, py) = c.trail[idx];
                let s = cam.to_screen(px, py);
                let fade = 1.0 - k as f32 / TRAIL_LEN as f32;
                draw_circle(s.x, s.y, (c.radius() * 0.8 * z).max(1.5) * (0.6 + fade), Color::new(sc.0 as f32 / 255.0, sc.1 as f32 / 255.0, sc.2 as f32 / 255.0, sc.3 * fade * 0.6));
            }
        }
    }

    if world.squad.is_some() && world.spy.is_none() {
        crate::killer_ui::draw_ground(world, cam, t);
    }
    if world.spy.is_some() {
        crate::spy_ui::draw_slopes(world, cam);
        crate::killer_ui::draw_ground(world, cam, t);
    }

    // Leaf litter: torn leaves on the ground where animals have been eating (under the animals)
    for e in world.effects.iter().filter(|e| e.kind == Fx::LeafLitter) {
        if visible(e.x, e.y) {
            draw_leaf_litter(e, cam);
        }
    }

    let mut order: Vec<usize> = (0..world.creatures.len()).filter(|&i| visible(world.creatures[i].x, world.creatures[i].y)).collect();
    // (on foot one sees only what is in front of one, and the player isn't drawn as an animal)
    let on_foot = world.spy.as_ref().filter(|s| s.end.is_none() && !world.watching());
    if let Some(s) = &world.spy {
        order.retain(|&i| {
            let c = &world.creatures[i];
            !world.is_spy(c.id) && !world.lies_hidden(c) && on_foot.map_or(true, |s| s.recalls(c.id, world.time) || world.spy_sees(c.x, c.y, c.radius() * c.draw_scale()))
        });
    }
    if world.squad.is_some() {
        order.retain(|&i| !world.is_spy(world.creatures[i].id));
    }
    order.sort_by(|&a, &b| world.creatures[a].radius().partial_cmp(&world.creatures[b].radius()).unwrap());
    let pointed = hurt::pointed(order.iter().map(|&i| &world.creatures[i]), cam);
    // (the arch of the portal goes over whatever is behind it, and what is before it over the arch)
    let mut before = Vec::new();
    if let Some(p) = portal {
        (before, order) = order.into_iter().partition(|&i| { let c = &world.creatures[i]; c.y > p.y && c.y < p.y + 200.0 && (c.x - p.x).abs() < 200.0 });
    }
    let arch = |spy_too: bool| {
        if spy_too {
            crate::spy_ui::draw_spy(world, cam, t);
        }
        if let Some(p) = portal {
            crate::ruins_art::portal(sp, cam, &p, true, world.portal_on(), t);
        }
    };
    let spy_behind = portal.is_some_and(|p| world.spy.as_ref().is_some_and(|s| s.y < p.y - 6.0));
    let arch_at = order.len();
    order.extend(before);
    for (k, &i) in order.iter().enumerate() {
        if k == arch_at {
            arch(spy_behind);
        }
        let c = &world.creatures[i];
        let shown = c.radius() * c.draw_scale() * z >= 4.5;
        let turn = if shown { head_turn(world, c, t) } else { 0.0 };
        let selected = view.selected == Some(c.id);
        draw_creature(c, cam, t, selected, selected || pointed == Some(c.id), turn, world.sunk_share(c));
    }
    if world.spy.is_some() || world.squad.is_some() {
        crate::killer_ui::draw_metal(world, cam, t);
    }
    if order.len() == arch_at {
        arch(spy_behind);
    }
    crate::spy_ui::draw_tale(world, cam, t);
    crate::spy_ui::draw_squad(world, cam, t);
    if world.spy.is_some() && !spy_behind {
        crate::spy_ui::draw_spy(world, cam, t);
    }

    crate::ruins_art::draw_roofs(world, cam);

    // Trees go over the animals (they can hide under the canopy). One picture sheet, already sorted
    // so nearer trees overlap farther ones; their shadows were drawn with the ground.
    let canopy_alpha = if z > 0.9 { 0.72 } else { 0.92 };
    for tr in &trees {
        let s = cam.to_screen(tr.x, tr.y);
        let r = (tr.r * z).max(1.2);
        let lush = 0.55 + 0.45 * (tr.foliage / tr.max);
        let sway = (t * 0.8 + tr.x * 0.013).sin() * 0.06 * r;
        // lush rainforest giants in the jungle, palms on the coast and plains, smaller dark trees on
        // the hills; browsed-bare trees look duller
        let h = hash2(tr.x as i32, tr.y as i32);
        let rect = match tr.kind {
            0 => {
                if h & 1 == 0 {
                    sp.trees.pick(0, 4, 9, h >> 1)
                } else {
                    sp.trees.pick(1, 3, 9, h >> 1)
                }
            }
            1 => sp.trees.pick(1, 0, 2, h >> 1),
            2 => sp.trees.pick(0, 4, 7, h >> 1),
            // conifers (high browse): the pack has no conifer, so its tallest crowns, darkened
            T_CONIFER => sp.trees.pick(1, 4, 9, h >> 1),
            _ => sp.trees.pick(0, 0, 3, h >> 1),
        };
        if let Some(rc) = rect {
            let height = (r * if tr.kind == 2 { 2.8 } else { 3.3 }).max(4.0);
            let foot = s.y + r * 1.5;
            let l = 0.6 + 0.4 * lush;
            let tint = if tr.kind == 2 {
                Color::new(0.78 * l, 0.86 * l, 0.84 * l, canopy_alpha)
            } else if tr.kind == T_CONIFER {
                Color::new(0.55 * l, 0.72 * l, 0.68 * l, canopy_alpha)
            } else { Color::new(l, l, l * 0.95, canopy_alpha) };
            // (charred by a wildfire, until its leaves come back)
            let ch = world.wild.scar_at(tr.x, tr.y, world.time) * (1.0 - tr.foliage / tr.max);
            let tint = Color::new(tint.r * (1.0 - 0.76 * ch), tint.g * (1.0 - 0.84 * ch), tint.b * (1.0 - 0.82 * ch), tint.a);
            sp.trees.draw_standing(rc, s.x + sway, foot, height, tint);
        }
    }
    crate::spy_ui::draw_climber(world, cam, t);
    // Animations: bites, takedowns, calls, roars, alarms, courtship hearts, shoves, splashes
    for e in world.effects.iter().filter(|e| e.kind != Fx::LeafLitter) {
        if visible(e.x, e.y) && (on_foot.is_none() || world.spy_sees(e.x, e.y, 10.0)) {
            draw_effect(e, cam);
        }
    }

    // ---- Overlays
    if view.show_resources {
        // drinking spots, carcasses and nests as markers on top of the resource map
        let active = world.ponds_active();
        let step = if z < 0.2 { 4 } else { 1 };
        for (i, wp) in world.terrain.water_points.iter().enumerate() {
            if i % step != 0 || !visible(wp.x, wp.y) || (!wp.permanent && !active) {
                continue;
            }
            let s = cam.to_screen(wp.x, wp.y);
            draw_circle(s.x, s.y, (6.0 * z).max(1.5), Color::new(0.45, 0.8, 1.0, if wp.permanent { 0.8 } else { 0.5 }));
        }
        // rain ponds: a ring that empties as the pond dries up
        for p in world.pools.iter().filter(|p| p.wet() && visible(p.x, p.y)) {
            let s = cam.to_screen(p.x, p.y);
            let r = (p.r * z).max(6.0);
            draw_circle_lines(s.x, s.y, r, 2.0, Color::new(0.45, 0.8, 1.0, 0.8));
            draw_arc(s.x, s.y, 24, r + 3.0, -90.0, 3.0, 360.0 * (1.0 - p.age / p.life).clamp(0.0, 1.0), Color::new(0.7, 0.9, 1.0, 0.9));
        }
        for k in &world.carcasses {
            if !visible(k.x, k.y) {
                continue;
            }
            let s = cam.to_screen(k.x, k.y);
            let r = (40.0 * z).max(5.0);
            draw_circle_lines(s.x, s.y, r, 2.0, Color::new(1.0, 0.3, 0.25, 0.9));
            draw_arc(s.x, s.y, 20, r + 3.0, -90.0, 3.0, 360.0 * (k.meat / k.max).clamp(0.0, 1.0), Color::new(1.0, 0.55, 0.45, 0.9));
        }
        for n in &world.nests {
            if !visible(n.x, n.y) {
                continue;
            }
            let s = cam.to_screen(n.x, n.y);
            draw_circle_lines(s.x, s.y, (30.0 * z).max(5.0), 2.0, Color::new(1.0, 0.9, 0.55, 0.9));
        }
    }
    if view.show_territories {
        for c in &world.creatures {
            if !c.def().solitary || !c.is_adult() || !visible(c.x, c.y) {
                continue;
            }
            let s = cam.to_screen(c.x, c.y);
            let col = rgb(c.def().color);
            let r = c.personal_space() * z;
            draw_circle(s.x, s.y, r, alpha(col, 0.07));
            draw_circle_lines(s.x, s.y, r, 1.5, alpha(col, 0.45));
        }
    }
    if view.show_herds {
        for g in &world.groups {
            let col = rgb(SPECIES[g.sp].color);
            let s = cam.to_screen(g.cx, g.cy);
            let r = ((90.0 + g.count as f32 * 14.0) * z).max(8.0);
            draw_circle_lines(s.x, s.y, r, 2.0, alpha(col, 0.8));
            if g.state == GroupState::Migrating {
                let t = cam.to_screen(g.tx, g.ty);
                draw_line(s.x, s.y, t.x, t.y, 1.5, alpha(col, 0.45));
                draw_circle_lines(t.x, t.y, 6.0, 1.5, alpha(col, 0.7));
            }
            if let Some(p) = g.hunt_target.and_then(|id| world.get(id)) {
                let t = cam.to_screen(p.x, p.y);
                draw_line(s.x, s.y, t.x, t.y, 2.0, Color::new(1.0, 0.3, 0.2, 0.8));
                draw_circle_lines(t.x, t.y, (p.radius() * 2.5 * z).max(6.0), 2.0, Color::new(1.0, 0.3, 0.2, 0.9));
            }
            if g.alarm_t > 0.0 {
                draw_circle_lines(s.x, s.y, r + 6.0, 2.0, Color::new(1.0, 0.85, 0.2, 0.8));
            }
            let label = format!("{} ({})", g.label, g.count);
            let m = measure_text(&label, None, 16, 1.0);
            draw_rectangle(s.x - m.width * 0.5 - 3.0, s.y - r - 20.0, m.width + 6.0, 17.0, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_text(&label, s.x - m.width * 0.5, s.y - r - 7.0, 16.0, col);
        }
    }

    // Names over named or bookmarked creatures
    if z > 0.35 {
        for &i in &order {
            let c = &world.creatures[i];
            let named = world.names.contains_key(&c.id);
            let marked = world.is_bookmarked(c.id);
            if named || marked {
                let s = cam.to_screen(c.x, c.y);
                let label = format!("{}{}", if marked { "* " } else { "" }, world.name_of(c.id, c.sp));
                let m = measure_text(&label, None, 16, 1.0);
                let y = s.y - c.radius() * c.draw_scale() * z * 1.8 - 10.0;
                draw_rectangle(s.x - m.width * 0.5 - 3.0, y - 13.0, m.width + 6.0, 17.0, Color::new(0.0, 0.0, 0.0, 0.45));
                draw_text(&label, s.x - m.width * 0.5, y, 16.0, if marked { Color::new(1.0, 0.85, 0.4, 1.0) } else { WHITE });
            }
        }
    }

    if let Some(sel) = view.selected.and_then(|id| world.get(id)) {
        let a = cam.to_screen(sel.x, sel.y);
        let b = cam.to_screen(sel.tx, sel.ty);
        if (sel.tx - sel.x).abs() + (sel.ty - sel.y).abs() > 20.0 {
            draw_line(a.x, a.y, b.x, b.y, 1.5, Color::new(1.0, 1.0, 1.0, 0.35));
            draw_circle_lines(b.x, b.y, 5.0, 1.5, Color::new(1.0, 1.0, 1.0, 0.5));
        }
        // personal space ring
        let ps = sel.personal_space() * z;
        draw_circle_lines(a.x, a.y, ps, 1.0, Color::new(1.0, 0.6 + 0.4 * (1.0 - sel.irate / 10.0), 0.4, 0.25 + sel.irate * 0.05));
    }

    if !world.wild.quiet() || !world.wild.gutted.is_empty() {
        crate::wildfire_art::draw_flames(world, cam, t);
    }
    let dark = 1.0 - view.light_now(world.time_of_day());
    if dark > 0.0 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.03, 0.05, 0.16, dark));
    }
    crate::wildfire_art::draw_glow(world, cam, t);
    match world.weather {
        Weather::Monsoon => {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.2, 0.25, 0.32, 0.18));
            let (wx, _) = world.wind_dir();
            for k in 0..140 {
                let x = ((k as f32 * 97.3 + t * 260.0 * wx) .rem_euclid(screen_width() + 100.0)) - 50.0;
                let y = ((k as f32 * 151.7 + t * 900.0) % (screen_height() + 60.0)) - 30.0;
                draw_line(x, y, x + wx * 6.0, y + 14.0, 1.0, Color::new(0.75, 0.82, 0.95, 0.35));
            }
        }
        Weather::Dry => draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.55, 0.40, 0.15, 0.08)),
        Weather::Mild => {}
    }
    // the sky darkens as a storm gathers, and clears after it
    let gloom = match world.wild.storm {
        crate::sim::wildfire::Storm::Gathers(t) => 1.0 - t / crate::sleep::HOUR,
        crate::sim::wildfire::Storm::Passes(t) => t / crate::sleep::HOUR,
        crate::sim::wildfire::Storm::Rains => 1.0,
        crate::sim::wildfire::Storm::None => 0.0,
    };
    if gloom > 0.0 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.1, 0.12, 0.2, 0.2 * gloom.min(1.0)));
    }
}

fn draw_carcass(k: &Carcass, cam: &Cam, t: f32) {
    let z = cam.zoom;
    let s = cam.to_screen(k.x, k.y);
    let def = &SPECIES[k.sp];
    let r = (def.base_radius * k.scale * z).max(2.0);
    let frac = (k.meat / k.max).clamp(0.0, 1.0);
    // (Jon, 21 Dec 2026) the animal's own body from the parts art, made plainly dead
    if crate::parts::enabled() && r >= 4.5 {
        if let Some(row) = crate::parts::Parts::row(def.body) {
            if draw_parts_carcass(k, s, r, row, t) {
                return;
            }
        }
    }
    let h = k.heading + 1.4; // lying on its side
    let deg = h.to_degrees();
    let body = if k.charred { Color::new(0.11, 0.1, 0.1, 1.0) } else { shade(rgb(def.color), 0.55 + 0.25 * frac) };
    let fwd = vec2(h.cos(), h.sin());
    draw_ellipse(s.x + r * 0.2, s.y + r * 0.3, r * 1.4, r * 0.8, deg, Color::new(0.0, 0.0, 0.0, 0.2));
    // tail and neck
    let tail = s - fwd * r * 2.0;
    draw_line(s.x, s.y, tail.x, tail.y, (r * 0.35).max(1.0), body);
    let head = s + fwd * r * 1.5;
    draw_line(s.x, s.y, head.x, head.y, (r * 0.3).max(1.0), body);
    draw_circle(head.x, head.y, r * 0.35, body);
    if frac > 0.15 {
        draw_ellipse(s.x, s.y, r * 1.1 * (0.6 + 0.4 * frac), r * 0.65, deg, body);
        draw_ellipse(s.x, s.y, r * 0.6 * (1.0 - frac), r * 0.35 * (1.0 - frac), deg, Color::new(0.62, 0.15, 0.13, 0.9));
    }
    // legs in the air
    for side in [-0.4f32, 0.4] {
        let a = s + fwd * r * side;
        let b = a + rot(vec2(0.0, -r * 0.9), h);
        draw_line(a.x, a.y, b.x, b.y, (r * 0.15).max(1.0), shade(body, 0.8));
    }
    // ribs show as it's eaten
    let bones = Color::new(0.93, 0.89, 0.80, 0.9 * (1.0 - frac * 0.8));
    for rib in 0..5 {
        let o = s + fwd * ((rib as f32 - 2.0) * r * 0.3);
        let a = o + rot(vec2(0.0, -r * 0.55), h);
        let b = o + rot(vec2(0.0, r * 0.55), h);
        draw_line(a.x, a.y, b.x, b.y, (1.2 * z).max(1.0), bones);
    }
}

/// A carcass drawn from the dead animal's own parts art, made unmistakably dead: a dark pool of blood
/// spreading under it (drying browner with age), the body drained of colour and greyed, sprawled still
/// (the tail limp, the head flopped to one side), red flesh and then white ribs showing as it is eaten,
/// the parts fading as the meat goes, and flies circling over it. The versions of head, torso and tail
/// come from where it lies (a carcass keeps no look of its own).
fn draw_parts_carcass(k: &Carcass, s: Vec2, r: f32, row: usize, t: f32) -> bool {
    use crate::parts::*;
    let def = &SPECIES[k.sp];
    let frac = (k.meat / k.max).clamp(0.0, 1.0);
    let age = (k.age / (crate::sim::CARCASS_BEATS * crate::sim::BEAT)).clamp(0.0, 1.0);
    let seed = ((k.x * 0.37 + k.y * 0.71).abs() as u32).wrapping_mul(2_654_435_761);
    let killer = crate::killer_ui::remains(k);
    let row = if killer.is_some() { KILLER } else { row };
    let [hn, bn, tn] = killer.unwrap_or([(seed >> 7) as usize % 4, (seed >> 3) as usize % 4, (seed >> 11) as usize % 3]);
    let (bl, _bw, neck0, _head0, _tail0, _biped) = body_dims(def.body);
    let h = k.heading;
    let fwd = vec2(h.cos(), h.sin());
    let side = vec2(-h.sin(), h.cos());
    let flop = if seed & 1 == 0 { 1.0 } else { -1.0 };
    let body_len = 2.0 * bl * r;
    // the pool of blood under it: fresh red, drying to a dark brown, spreading as it ages
    let pool = Color::new(0.42 - 0.18 * age, 0.05 + 0.03 * age, 0.04 + 0.02 * age, 0.55 - 0.2 * age);
    // (or of ash, where fire has been at it)
    let pool = if k.charred { Color::new(0.05, 0.045, 0.04, 0.6 - 0.2 * age) } else { pool };
    draw_ellipse(s.x + side.x * r * 0.3 * flop, s.y + side.y * r * 0.3 * flop, body_len * (0.55 + 0.25 * age), r * (1.0 + 0.4 * age), h.to_degrees(), pool);
    let drawn = with(|pp| {
        let torso = pp.get(row, TORSO + bn)?;
        let head = pp.get(row, HEAD + hn)?;
        let tail = pp.get(row, TAIL + tn)?;
        let tex = |p: &Part| &pp.texs[p.tex];
        let k_ = body_len / torso.src.h;
        // drained of colour: greyed and darkened, more so as it ages; fading as it is eaten away
        let g = 0.78 - 0.18 * age;
        let alpha = 0.5 + 0.5 * frac;
        // (charred: nearly black, its markings just showing)
        let g = if k.charred { g * 0.3 } else { g };
        let tint = Color::new(g * 0.92, g * 0.86, g * 0.84, alpha);
        // the tail lies limp: no swing, a slight bend to one side
        draw_tail(tex(&tail), &tail, &torso, s, h, body_len, k_, k_ * 0.95, 1.2 * flop, false, killer.is_none() && !matches!(def.body, Body::Ankylosaurus | Body::Stegosaurus), if killer.is_some() { crate::killer_ui::TAIL_WIDE } else { 3.0 }, def.body == Body::Stegosaurus, tint);
        if def.body == Body::Stegosaurus {
            draw_torso_rounded(tex(&torso), &torso, s, k_, h, tint);
        } else {
            draw_part(tex(&torso), &torso, s, k_, h + std::f32::consts::FRAC_PI_2, false, tint);
        }
        // the head flopped over to one side
        let front = s + fwd * body_len * 0.4;
        let slump = h + 0.75 * flop;
        let sfwd = vec2(slump.cos(), slump.sin());
        let neck_end = if neck0 > 0.6 {
            let e = front + sfwd * neck0 * r * 0.9;
            let lift = |v: f32| (v * 1.3 + 0.04).min(1.0);
            let skin = Color::new(lift(torso.mean.r) * g, lift(torso.mean.g) * g, lift(torso.mean.b) * g, alpha);
            draw_textured_neck(front, e, torso.src.w * k_ * 0.42, torso.src.w * k_ * 0.22, skin, k.x * 0.01);
            e
        } else {
            s + fwd * body_len * 0.42
        };
        let hk = k_ * 0.78;
        let hc = neck_end + sfwd * head.src.h * hk * 0.38;
        draw_part(tex(&head), &head, hc, hk, slump - std::f32::consts::FRAC_PI_2, false, tint);
        Some(())
    })
    .flatten()
    .is_some();
    if !drawn {
        return false;
    }
    // torn flesh where it has been fed on, then the ribs as it is picked to the bone
    let eaten = 1.0 - frac;
    if eaten > 0.05 {
        draw_ellipse(s.x, s.y, body_len * 0.28 * eaten.min(0.8), r * 0.45 * eaten.min(0.8), h.to_degrees(), Color::new(0.55, 0.1, 0.09, 0.85));
    }
    let bones = Color::new(0.9, 0.86, 0.77, ((eaten - 0.45) * 1.4).clamp(0.0, 0.75));
    if bones.a > 0.0 {
        let spine_a = s - fwd * body_len * 0.4;
        let spine_b = s + fwd * body_len * 0.4;
        draw_line(spine_a.x, spine_a.y, spine_b.x, spine_b.y, (r * 0.1).max(1.0), bones);
        for rib in 0..6 {
            let o = s + fwd * ((rib as f32 - 2.5) * body_len * 0.1);
            for sgn in [-1.0f32, 1.0] {
                let b = o + side * sgn * r * 0.55 - fwd * r * 0.12;
                draw_line(o.x, o.y, b.x, b.y, (r * 0.05).max(1.0), bones);
            }
        }
    }
    // flies circling over it
    if r > 6.0 {
        for f in 0..4 {
            let ph = t * (2.2 + 0.4 * f as f32) + f as f32 * 1.7 + (seed % 100) as f32 * 0.1;
            let rr = r * (0.7 + 0.25 * (t * 0.9 + f as f32).sin());
            let p = s + vec2(ph.cos() * rr, (ph * 1.3).sin() * rr * 0.6);
            draw_circle(p.x, p.y, (r * 0.05).clamp(1.0, 2.2), Color::new(0.08, 0.08, 0.08, 0.85));
        }
    }
    true
}

fn heart(x: f32, y: f32, s: f32, col: Color) {
    draw_circle(x - s * 0.5, y, s * 0.55, col);
    draw_circle(x + s * 0.5, y, s * 0.55, col);
    draw_triangle(vec2(x - s * 1.02, y + s * 0.2), vec2(x + s * 1.02, y + s * 0.2), vec2(x, y + s * 1.4), col);
}

fn draw_effect(e: &Effect, cam: &Cam) {
    let z = cam.zoom;
    let s = cam.to_screen(e.x, e.y);
    let k = (e.age / e.dur).clamp(0.0, 1.0);
    let fade = 1.0 - k;
    let col = rgb(SPECIES[e.sp].color);
    let r = (e.r * z).max(3.0);
    match e.kind {
        Fx::Bite => {
            for i in -1..=1 {
                let a = e.angle + i as f32 * 0.35;
                let p = s + vec2(a.cos(), a.sin()) * r * (0.2 + k);
                let q = p + rot(vec2(0.0, r * 0.8), a);
                let p2 = p + rot(vec2(0.0, -r * 0.8), a);
                draw_line(p2.x, p2.y, q.x, q.y, 2.0, Color::new(1.0, 1.0, 1.0, fade));
            }
            draw_circle(s.x, s.y, r * 0.4 * fade, Color::new(0.85, 0.1, 0.1, 0.6 * fade));
        }
        Fx::Takedown => {
            draw_circle_lines(s.x, s.y, r * (1.0 + 3.0 * k), 3.0 * fade + 1.0, Color::new(0.65, 0.55, 0.40, 0.7 * fade));
            for i in 0..8 {
                let a = i as f32 * 0.785 + e.angle;
                let p = s + vec2(a.cos(), a.sin()) * r * (0.8 + 2.2 * k);
                draw_circle(p.x, p.y, r * 0.25 * fade, Color::new(0.70, 0.60, 0.45, 0.6 * fade));
            }
            for i in 0..5 {
                let a = i as f32 * 1.3 + e.angle;
                let p = s + vec2(a.cos(), a.sin()) * r * (0.5 + 0.6 * k);
                draw_circle(p.x, p.y, r * 0.18, Color::new(0.6, 0.05, 0.05, 0.8 * fade));
            }
        }
        Fx::Call => {
            for i in 0..3 {
                let kk = (k + i as f32 * 0.25) % 1.0;
                let rr = (e.r * z * kk).max(4.0);
                draw_circle_lines(s.x, s.y, rr, 2.0, alpha(col, 0.6 * (1.0 - kk)));
            }
        }
        Fx::Roar => {
            let deg = e.angle.to_degrees();
            for i in 0..3 {
                let kk = (k + i as f32 * 0.3) % 1.0;
                let rr = (e.r * z * (0.6 + kk * 1.6)).max(6.0);
                draw_arc(s.x, s.y, 24, rr, deg - 40.0, 3.0, 80.0, Color::new(1.0, 0.85, 0.6, 0.75 * (1.0 - kk)));
            }
        }
        Fx::Alarm => {
            let y = s.y - r * 0.6 - 14.0 * k;
            draw_text("!", s.x - 3.0, y, 26.0, Color::new(1.0, 0.85, 0.2, fade));
            draw_circle_lines(s.x, s.y, r * (0.5 + k), 1.5, Color::new(1.0, 0.9, 0.3, 0.6 * fade));
        }
        Fx::Dodge => {
            // two swept arcs on the side the blow came from, and the word drifting up
            let deg = e.angle.to_degrees() + 180.0;
            for i in 0..2 {
                draw_arc(s.x, s.y, 20, r * (1.2 + 0.35 * i as f32 + 0.5 * k), deg - 45.0, 3.0, 90.0, Color::new(0.72, 0.96, 1.0, (2.0 * fade).min(0.9)));
            }
            // (full strength for most of its time, with a dark edge, so it reads over bodies and plants)
            let show = (2.5 * fade).min(1.0);
            let m = measure_text("dodged", None, 24, 1.0);
            let (x, y) = (s.x - m.width * 0.5, s.y - (r * 1.6).max(22.0) - 18.0 * k);
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                draw_text("dodged", x + dx, y + dy, 24.0, Color::new(0.03, 0.08, 0.12, 0.85 * show));
            }
            draw_text("dodged", x, y, 24.0, Color::new(0.72, 0.96, 1.0, show));
        }
        Fx::Cry => {
            // short arcs, so it doesn't read as a mating or pack call
            for i in 0..3 {
                let kk = (k + i as f32 * 0.3) % 1.0;
                let rr = (e.r * z * kk).max(5.0);
                for j in 0..5 {
                    draw_arc(s.x, s.y, 12, rr, j as f32 * 72.0 + i as f32 * 24.0, 4.0, 38.0, Color::new(1.0, 0.5, 0.35, (1.3 * (1.0 - kk) * fade).clamp(0.0, 0.95)));
                }
            }
        }
        Fx::Hearts => {
            for i in 0..3 {
                let x = s.x + (i as f32 - 1.0) * 10.0 + (k * 8.0 + i as f32).sin() * 4.0;
                let y = s.y - 10.0 - k * 40.0 - i as f32 * 8.0;
                heart(x, y, 5.0, Color::new(1.0, 0.4, 0.55, fade));
            }
        }
        Fx::Shove => {
            for i in 0..5 {
                let a = e.angle + (i as f32 - 2.0) * 0.5;
                let p = s + vec2(a.cos(), a.sin()) * r * (1.0 + k * 1.5);
                draw_circle(p.x, p.y, r * 0.22 * fade, Color::new(0.75, 0.68, 0.52, 0.7 * fade));
            }
        }
        Fx::Splash => {
            draw_circle_lines(s.x, s.y, r * (0.5 + 1.5 * k), 2.0, Color::new(0.8, 0.93, 1.0, 0.8 * fade));
        }
        Fx::BloodSpray => {
            // droplets thrown out to the far side of the carcass, arcing and fading, and a fresh smear
            let seed = e.x * 0.31 + e.y * 0.17;
            for i in 0..7 {
                let spread = ((seed + i as f32 * 1.9).sin()) * 0.9;
                let a = e.angle + spread;
                let reach = (0.4 + 0.5 * ((seed * 2.0 + i as f32).cos() * 0.5 + 0.5)) * r * 1.6;
                let p = s + vec2(a.cos(), a.sin()) * reach * k + vec2(0.0, -r * 0.5 * (k * std::f32::consts::PI).sin());
                draw_circle(p.x, p.y, (r * 0.07 * (1.0 - 0.5 * k)).max(1.0), Color::new(0.62, 0.04, 0.04, 0.9 * fade));
            }
            draw_circle(s.x, s.y, r * 0.25 * (0.6 + 0.4 * k), Color::new(0.45, 0.03, 0.03, 0.35 * fade));
        }
        Fx::LeafLitter => draw_leaf_litter(e, cam),
        Fx::Leaves => {
            // a flurry of leaves torn loose: they flutter out, spin and drift down as they fade, with
            // a few chewed scraps among them
            let seed = e.x * 0.23 + e.y * 0.41;
            for i in 0..4 {
                let a = seed * 1.7 + i as f32 * 1.6;
                let out = r * (0.2 + 0.6 * k);
                let p = s + vec2(a.cos() * out, a.sin() * out * 0.6 + r * 0.8 * k * k);
                draw_circle(p.x, p.y, (r * 0.045).max(0.8), Color::new(0.35, 0.5 + 0.1 * (i % 2) as f32, 0.18, 0.85 * fade));
            }
            for i in 0..9 {
                let a = seed + i as f32 * 1.05;
                let out = r * (0.3 + 0.9 * k) * (0.6 + 0.4 * (seed + i as f32).sin().abs());
                let sway = (k * 9.0 + i as f32).sin() * r * 0.15;
                let p = s + vec2(a.cos() * out + sway, a.sin() * out * 0.6 + r * 0.6 * k * k);
                let spin = (a + k * 6.0 * if i % 2 == 0 { 1.0 } else { -1.0 }).to_degrees();
                // (spinning leaves foreshorten as they turn)
                let w = (r * 0.16).clamp(2.4, 8.0) * (0.55 + 0.45 * (k * 8.0 + i as f32).sin().abs());
                leaf(p.x, p.y, w, spin, leaf_colour(i as i32, 0.0, 0.95 * fade));
            }
        }
    }
}

/// One leaf, drawn with a dark edge so it shows against grass: `w` long, turned `deg` degrees.
fn leaf(x: f32, y: f32, w: f32, deg: f32, col: Color) {
    let h = w * 0.42;
    let edge = Color::new(col.r * 0.35, col.g * 0.4, col.b * 0.3, col.a * 0.9);
    draw_ellipse(x, y, w + 0.9, h + 0.9, deg, edge);
    draw_ellipse(x, y, w, h, deg, col);
    if w > 3.5 {
        // the midrib
        let a = deg.to_radians();
        let (dx, dy) = (a.cos() * w * 0.85, a.sin() * w * 0.85);
        draw_line(x - dx, y - dy, x + dx, y + dy, 0.8, Color::new(col.r * 0.55, col.g * 0.6, col.b * 0.45, col.a * 0.8));
    }
}

/// Fresh leaf colours: a few greens, a yellow-green and an autumn brown, picked by `i`.
fn leaf_colour(i: i32, brown: f32, a: f32) -> Color {
    let (r, g, b) = match i.rem_euclid(5) {
        0 => (0.42, 0.68, 0.2),
        1 => (0.3, 0.55, 0.16),
        2 => (0.66, 0.72, 0.24),
        3 => (0.5, 0.62, 0.18),
        _ => (0.62, 0.45, 0.2),
    };
    // browning as it ages
    Color::new(r + (0.55 - r) * brown, g + (0.4 - g) * brown, b + (0.18 - b) * brown, a)
}

/// Torn leaves lying where an animal has been eating: green at first, browning and fading as they
/// age; each patch is a little different (its position seeds it).
fn draw_leaf_litter(e: &Effect, cam: &Cam) {
    let z = cam.zoom;
    if z < 0.25 {
        return;
    }
    let s = cam.to_screen(e.x, e.y);
    let k = (e.age / e.dur).clamp(0.0, 1.0);
    // fully there for the first 60% of its life, then fading out
    let fade = if k < 0.6 { 1.0 } else { 1.0 - (k - 0.6) / 0.4 };
    let r = e.r * z;
    let seed = e.x * 0.17 + e.y * 0.29;
    let n = 4 + ((seed * 7.0).sin().abs() * 4.0) as i32;
    for i in 0..n {
        let a = e.angle + seed + i as f32 * 2.3;
        let d = r * (0.1 + 0.7 * ((seed + i as f32 * 0.9).sin() * 0.5 + 0.5));
        let p = s + vec2(a.cos() * d, a.sin() * d * 0.7);
        let deg = (a * 1.9 + i as f32).to_degrees();
        let w = (r * (0.22 + 0.08 * ((seed * 3.0 + i as f32).cos() * 0.5 + 0.5))).clamp(2.5, 9.0 * z.max(1.0));
        leaf(p.x, p.y, w, deg, leaf_colour(i + (seed * 10.0) as i32, (k * 1.3).min(1.0), 0.95 * fade));
    }
}

/// Draw one part of the parts art centred on `centre`, `k` screen pixels per atlas pixel, turned by `rot`.
pub(crate) fn draw_part(tex: &Texture2D, p: &crate::parts::Part, centre: Vec2, k: f32, rot: f32, flip_x: bool, tint: Color) {
    let (w, h) = (p.src.w * k, p.src.h * k);
    draw_texture_ex(
        tex,
        centre.x - w * 0.5,
        centre.y - h * 0.5,
        tint,
        DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(p.src), rotation: rot, flip_x, ..Default::default() },
    );
}

/// How much `draw_torso_rounded` narrows the torso at `f` (0 shoulders .. 1 hips).
fn torso_rounding(f: f32) -> f32 {
    let end = if f < 0.5 { 0.74 } else { 0.8 };
    1.0 - (1.0 - end) * (2.0 * f - 1.0).abs().powf(1.8)
}

/// (Jon, 21 Dec 2026) Draw a torso with a rounded outline instead of its cell's straight sides: the
/// picture is cut into slices from front to back and each slice is narrowed toward the shoulders (to 74%) and
/// the hips (to 80%), easing to full width over the middle of the back. Used for Stegosaurus, whose torso on
/// Jon's sheet reads as a block; the art itself is unchanged, only reshaped as it is drawn.
fn draw_torso_rounded(tex: &Texture2D, p: &crate::parts::Part, centre: Vec2, k: f32, h: f32, tint: Color) {
    const N: usize = 16;
    let (tw, th) = (tex.width(), tex.height());
    let u0 = (p.src.x + 0.5) / tw;
    let u1 = (p.src.x + p.src.w - 0.5) / tw;
    let len = p.src.h * k;
    let half_w = p.src.w * k * 0.5;
    let fwd = vec2(h.cos(), h.sin());
    let side = vec2(-h.sin(), h.cos());
    let mut verts = Vec::with_capacity((N + 1) * 2);
    let mut idx = Vec::with_capacity(N * 6);
    for i in 0..=N {
        let f = i as f32 / N as f32;
        let g = torso_rounding(f);
        let c = centre + fwd * (0.5 - f) * len;
        let v = (p.src.y + 0.5 + (p.src.h - 1.0) * f) / th;
        let (a, b) = (c - side * half_w * g, c + side * half_w * g);
        verts.push(Vertex::new(a.x, a.y, 0.0, u0, v, tint));
        verts.push(Vertex::new(b.x, b.y, 0.0, u1, v, tint));
        if i < N {
            let j = (i * 2) as u16;
            idx.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]);
        }
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: Some(tex.clone()) });
}

/// Where the tail starts, behind the body's centre (in body lengths): far enough forward that the torso
/// covers its root, so the tail appears to grow out of the torso's own outline.
const TAIL_ROOT: f32 = 0.3;
/// How the tail narrows from root to tip: width ~ (1 - f)^TAIL_TAPER. 1.0 is a straight-sided cone; above 1
/// the tail is fleshy where it leaves the body and thins into a long whip.
const TAIL_TAPER: f32 = 1.45;

/// Draw a parts-art tail as a strip of slices along a bending spine. The picture is widened slice by slice
/// where it is narrower than a smooth taper that starts at the torso's width where the tail leaves it (a
/// wide feather fan or tail club keeps its own width) and, for plain tapering tails, slimmed where it is
/// wider than that taper, so straight cone sides become a curve. The spine swings in a wave that grows toward
/// the tip as the animal walks. On a see-through animal the part of the tail under the torso is left out, or
/// it would show through the back (`widest`: how many times its own width a slice may become; `rounded`: the torso is drawn by `draw_torso_rounded`).
#[allow(clippy::too_many_arguments)]
fn draw_tail(tex: &Texture2D, tail: &crate::parts::Part, torso: &crate::parts::Part, s: Vec2, h: f32, body_len: f32, k: f32, tk: f32, phase: f32, moving: bool, narrow: bool, widest: f32, rounded: bool, tint: Color) {
    const N: usize = 18;
    // the tip ends where the old stiff tail's did; the extra length is the root hidden under the torso
    let len = tail.src.h * tk + (0.42 - TAIL_ROOT) * body_len;
    // the torso's width where the tail comes out from under it (a little in, so its edge covers the seam)
    // (a torso drawn with its legs or plates standing out - Deinosuchus, Stegosaurus - is measured at its
    // waist instead, so the tail isn't as wide as the leg span: plan section 8)
    let root_w = torso.body_w.unwrap_or_else(|| torso.width_at(0.5 + TAIL_ROOT + 0.04)) * torso.src.w * k * 0.9;
    let cell_w = tail.src.w * tk;
    let amp = if moving { 0.32 } else { 0.08 };
    let (tw, th) = (tex.width(), tex.height());
    let u0 = (tail.src.x + 0.5) / tw;
    let u1 = (tail.src.x + tail.src.w - 0.5) / tw;
    // spine points, root to tip
    let mut pts = [Vec2::ZERO; N + 1];
    let mut ang = [0.0f32; N + 1];
    pts[0] = s - vec2(h.cos(), h.sin()) * body_len * TAIL_ROOT;
    for i in 0..=N {
        let f = i as f32 / N as f32;
        ang[i] = h + amp * f * (phase - f * 2.2).sin();
        if i < N {
            let a = h + amp * (f + 0.5 / N as f32) * (phase - (f + 0.5 / N as f32) * 2.2).sin();
            pts[i + 1] = pts[i] - vec2(a.cos(), a.sin()) * len / N as f32;
        }
    }
    // the picture's width just below its rounded top edge
    let root_own = tail.width_at(0.1).max(tail.width_at(0.15)) * cell_w;
    // half the tail's drawn width at `f`
    let half_at = |f: f32| {
        // the picture's own width here and the smooth taper's
        let own = tail.width_at(f) * cell_w;
        let want = root_w * (1.0 - f).max(0.0).powf(TAIL_TAPER);
        // widen anywhere; narrow only where the picture is no wider than its root (a plain tapering tail),
        // never a feather fan or club that spreads wider than the root
        let lo = if narrow && own <= root_own { 0.72 } else { 1.0 };
        let g = if own > 0.6 { (want / own).clamp(lo, widest) } else { 1.0 };
        0.5 * cell_w * g
    };
    let v_at = |f: f32| (tail.src.y + 0.5 + (tail.src.h - 1.0) * f) / th;
    let mut verts: Vec<Vertex> = Vec::with_capacity((N + 1) * 2);
    let mut idx: Vec<u16> = Vec::with_capacity(N * 6);
    // join the last two pairs of corners into a slice
    let join = |idx: &mut Vec<u16>, j: u16| idx.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]);
    // the share of the tail that lies under the torso, left out when the animal is see-through
    // (all but a sliver: the measured outline runs a little wide of the painted one)
    const TUCK: f32 = 0.035;
    let hidden = ((0.5 - TUCK - TAIL_ROOT) * body_len / len).clamp(0.0, 1.0);
    let see_through = faded(tint).a < 0.999;
    // the spine's point and angle at any `f`
    let spine = |f: f32| {
        let x = f * N as f32;
        let i = (x as usize).min(N - 1);
        let t = x - i as f32;
        (pts[i].lerp(pts[i + 1], t), ang[i] + (ang[i + 1] - ang[i]) * t)
    };
    if see_through {
        // beside the torso, only the slivers of tail that stick out past its outline
        const M: usize = 24;
        let across = vec2(-h.sin(), h.cos());
        for sgn in [-1.0f32, 1.0] {
            for i in 0..=M {
                let f = hidden * i as f32 / M as f32;
                let (p, a) = spine(f);
                let side = vec2(-a.sin(), a.cos());
                let half = half_at(f);
                let tf = 0.5 + TAIL_ROOT + f * len / body_len;
                let cover = 0.5 * torso.width_at(tf + TUCK) * torso.src.w * k * if rounded { torso_rounding(tf) } else { 1.0 };
                // the torso's edge, measured out from the spine
                let from = (cover - sgn * (p - s).dot(across)).clamp(0.0, half);
                for d in [from, half] {
                    let q = p + side * sgn * d;
                    verts.push(Vertex::new(q.x, q.y, 0.0, u0 + (u1 - u0) * (0.5 + 0.5 * sgn * d / half), v_at(f), tint));
                }
                if i < M {
                    join(&mut idx, verts.len() as u16 - 2);
                }
            }
        }
    }
    let first = if see_through { hidden } else { 0.0 };
    let rows = std::iter::once(first).chain((1..=N).map(|i| i as f32 / N as f32).filter(|&f| f > first));
    for f in rows {
        let (p, a) = spine(f);
        let half = half_at(f);
        let side = vec2(-a.sin(), a.cos());
        let (a, b) = (p - side * half, p + side * half);
        verts.push(Vertex::new(a.x, a.y, 0.0, u0, v_at(f), tint));
        verts.push(Vertex::new(b.x, b.y, 0.0, u1, v_at(f), tint));
        if f < 1.0 {
            join(&mut idx, verts.len() as u16 - 2);
        }
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: Some(tex.clone()) });
}

/// Whether the parts art draws legs and arms (off: the person asked for them hidden).
const SHOW_LIMBS: bool = false;

/// How an animal's painted legs look: (two-legged, hind leg length and thickness, arm or foreleg length
/// and thickness - all in body radii - feathered arms, sickle claw).
fn leg_style(body: Body) -> (bool, f32, f32, f32, f32, bool, bool) {
    match body {
        Body::Dryosaurus => (true, 1.0, 0.3, 0.45, 0.12, false, false),
        // (four-legged animals stand over their legs: seen from above only the lower legs and feet show)
        Body::Parasaurolophus => (false, 0.72, 0.36, 0.6, 0.28, false, false),
        Body::Ankylosaurus => (false, 0.5, 0.44, 0.46, 0.4, false, false),
        Body::Brachiosaurus => (false, 0.58, 0.42, 0.62, 0.42, false, false),
        Body::Oviraptor => (true, 1.0, 0.27, 0.55, 0.12, true, false),
        Body::Troodon => (true, 1.05, 0.24, 0.5, 0.1, true, true),
        Body::Deinonychus => (true, 1.0, 0.3, 0.6, 0.13, true, true),
        Body::Baryonyx => (true, 0.95, 0.32, 0.62, 0.16, false, false),
        Body::Trex => (true, 0.95, 0.42, 0.26, 0.1, false, false),
        Body::Utahraptor => (true, 1.0, 0.34, 0.62, 0.15, true, true),
        Body::Velociraptor => (true, 1.05, 0.26, 0.6, 0.11, true, true),
        Body::Psittacosaurus => (true, 0.82, 0.32, 0.45, 0.14, false, false),
        Body::Triceratops => (false, 0.55, 0.44, 0.5, 0.42, false, false),
        Body::Protoceratops => (false, 0.6, 0.34, 0.5, 0.3, false, false),
        Body::Struthiomimus => (true, 1.15, 0.26, 0.5, 0.1, false, false),
        Body::Deinosuchus => (false, 0.55, 0.36, 0.5, 0.34, false, false),
        Body::Stegosaurus => (false, 0.6, 0.42, 0.45, 0.38, false, false),
        Body::Pachycephalosaurus => (true, 1.0, 0.32, 0.45, 0.12, false, false),
        Body::Carnotaurus => (true, 1.05, 0.38, 0.2, 0.08, false, false),
    }
}

/// A painted limb seen from above, in the style of the parts art: a dark outline, a muscled upper leg
/// tapering to a lower leg, a lighter highlight along it, and a foot with pale claws. `dir` points from
/// hip to foot; `w` is its thickness at the hip.
#[allow(clippy::too_many_arguments)]
fn draw_painted_limb(hip: Vec2, dir: Vec2, len: f32, w: f32, col: Color, toes: usize, sickle: bool, feather: Option<Color>) {
    let outline = Color::new(col.r * 0.32, col.g * 0.3, col.b * 0.32, col.a);
    let light = Color::new((col.r * 1.25 + 0.06).min(1.0), (col.g * 1.25 + 0.06).min(1.0), (col.b * 1.25 + 0.06).min(1.0), col.a * 0.8);
    let shadow = Color::new(col.r * 0.72, col.g * 0.7, col.b * 0.72, col.a);
    let perp = vec2(-dir.y, dir.x);
    // the knee bends back a little, so the leg reads as jointed
    let knee = hip + dir * len * 0.5 - perp * len * 0.06;
    let foot = hip + dir * len;
    let w2 = (w * 0.55).max(1.0);
    let deg = dir.y.atan2(dir.x).to_degrees();
    // feathers trailing a raptor's arm
    if let Some(fc) = feather {
        let back = knee - dir * len * 0.1 + perp * w * 1.6;
        let tip = foot + perp * w * 0.9;
        draw_triangle(hip, knee + perp * w * 0.3, back, fc);
        draw_triangle(knee, tip, back, Color::new(fc.r * 0.8, fc.g * 0.8, fc.b * 0.8, fc.a));
    }
    // outline first, then the fill over it
    let mid = (hip + knee) * 0.5;
    draw_ellipse(mid.x, mid.y, len * 0.3 + 1.2, w * 0.62 + 1.2, deg, outline);
    draw_line(knee.x, knee.y, foot.x, foot.y, w2 + 2.2, outline);
    draw_circle(foot.x, foot.y, w2 * 0.7 + 1.1, outline);
    draw_ellipse(mid.x, mid.y, len * 0.3, w * 0.62, deg, col);
    draw_line(knee.x, knee.y, foot.x, foot.y, w2, shadow);
    draw_circle(knee.x, knee.y, w2 * 0.62, col);
    draw_circle(foot.x, foot.y, w2 * 0.7, shadow);
    // highlight along the upper leg
    let ha = hip + dir * len * 0.12 + perp * w * 0.22;
    let hb = knee + perp * w * 0.12;
    draw_line(ha.x, ha.y, hb.x, hb.y, (w * 0.16).max(0.8), light);
    // toes and claws, splayed forward from the foot
    let claw = Color::new(0.93, 0.89, 0.78, col.a);
    let toe_len = (w2 * 1.3).max(1.5);
    for k in 0..toes {
        let spread = if toes > 1 { (k as f32 / (toes - 1) as f32 - 0.5) * 1.1 } else { 0.0 };
        let (cs, sn) = (spread.cos(), spread.sin());
        let d = vec2(dir.x * cs - dir.y * sn, dir.x * sn + dir.y * cs);
        let tip = foot + d * toe_len;
        draw_line(foot.x, foot.y, tip.x, tip.y, (w2 * 0.38).max(0.8), shadow);
        draw_circle(tip.x, tip.y, (w2 * 0.22).max(0.6), claw);
    }
    if sickle {
        // the raised killing claw on the inner toe
        let base = foot - perp * w2 * 0.4;
        let tip = base - perp * toe_len * 0.9 + dir * toe_len * 0.5;
        let hook = base + dir * toe_len * 0.8;
        draw_triangle(base, tip, hook, claw);
    }
}

/// A long neck between the torso and the head, painted to match the parts: tapering from the shoulders,
/// with a dark outline, skin folds across it, a darker underside, a lighter ridge down the middle and a
/// few mottled spots.
fn draw_textured_neck(from: Vec2, to: Vec2, w0: f32, w1: f32, col: Color, seed: f32) {
    let outline = Color::new(col.r * 0.32, col.g * 0.3, col.b * 0.32, col.a);
    let dark = Color::new(col.r * 0.74, col.g * 0.72, col.b * 0.7, col.a);
    let ridge = Color::new((col.r * 1.22 + 0.05).min(1.0), (col.g * 1.2 + 0.05).min(1.0), (col.b * 1.15 + 0.04).min(1.0), col.a * 0.85);
    let d = to - from;
    let len = d.length().max(1.0);
    let u = d / len;
    let perp = vec2(-u.y, u.x);
    let segs = ((len / 4.0) as usize).clamp(4, 14);
    let at = |f: f32| from + d * f;
    let width = |f: f32| w0 + (w1 - w0) * f;
    // outline, then body colour, then the shaded underside (one flank)
    for (extra, c) in [(2.4f32, outline), (0.0, col)] {
        for k in 0..segs {
            let (fa, fb) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
            let (a, b) = (at(fa), at(fb));
            draw_line(a.x, a.y, b.x, b.y, width(fa) + extra, c);
            draw_circle(b.x, b.y, (width(fb) + extra) * 0.5, c);
        }
    }
    for k in 0..segs {
        let (fa, fb) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
        let (a, b) = (at(fa) - perp * width(fa) * 0.24, at(fb) - perp * width(fb) * 0.24);
        draw_line(a.x, a.y, b.x, b.y, width(fa) * 0.42, dark);
    }
    // skin folds: curved creases across the neck
    let folds = ((len / 6.0) as usize).clamp(3, 12);
    for k in 1..folds {
        let f = k as f32 / folds as f32;
        let c0 = at(f);
        let wv = width(f) * 0.46;
        let bend = u * wv * 0.35;
        let a = c0 + perp * wv - bend;
        let m = c0;
        let b = c0 - perp * wv - bend;
        let crease = Color::new(col.r * 0.55, col.g * 0.52, col.b * 0.5, col.a * 0.75);
        draw_line(a.x, a.y, m.x, m.y, (wv * 0.12).max(0.7), crease);
        draw_line(m.x, m.y, b.x, b.y, (wv * 0.12).max(0.7), crease);
    }
    // a lighter ridge down the back of the neck
    let ra = at(0.05) + perp * w0 * 0.12;
    let rb = at(0.95) + perp * w1 * 0.12;
    draw_line(ra.x, ra.y, rb.x, rb.y, (w1 * 0.18).max(0.8), ridge);
    // mottling
    for k in 0..5 {
        let f = 0.12 + 0.18 * k as f32;
        let off = ((seed + k as f32 * 1.7).sin()) * 0.28;
        let p = at(f) + perp * width(f) * off;
        draw_circle(p.x, p.y, (width(f) * 0.11).max(0.7), Color::new(col.r * 0.62, col.g * 0.6, col.b * 0.55, col.a * 0.8));
    }
}

/// Which of the four tails an animal's inherited tail length picks (0 shortest .. 3).
fn look_tail_col(tail: f32) -> usize {
    (((tail - 0.85) / (1.2 - 0.85) * 4.0).floor() as i32).clamp(0, 3) as usize
}

/// Put an animal together from the person's parts art: tail, torso and head from the sheets (sized to its
/// body and turned to its heading, the tail swinging as it walks), with painted legs and arms in the
/// animal's own colours stepping in time, and a painted, textured neck for the long-necked. Each animal's
/// inherited look picks its versions (torso by pattern, head by crest, tail by tail length). Returns where
/// the head is and how big, for the marks drawn over it (sleep, panic...).
#[allow(clippy::too_many_arguments)]
fn draw_parts_body(c: &Creature, s: Vec2, r: f32, h: f32, bl: f32, neck: f32, moving: bool, step: f32, swimming: bool, row: usize, turn: f32) -> Option<(Vec2, f32)> {
    use crate::parts::*;
    if r < 4.5 {
        return None;
    }
    with(|pp| {
        let look = c.look;
        let bucket = |v: f32, lo: f32, hi: f32| (((v - lo) / (hi - lo) * 4.0).floor() as i32).clamp(0, 3) as usize;
        // (a hunter killer has parts of its own, and is no brighter or longer in the tail than Jon drew it)
        let killer = crate::killer_ui::build(c.id);
        let [hn, bn, tn] = killer.unwrap_or([bucket(look.crest, 0.7, 1.4), look.pattern as usize % 4, look_tail_col(look.tail)]);
        let row = if killer.is_some() { KILLER } else { row };
        let torso = pp.get(row, TORSO + bn)?;
        let head = pp.get(row, HEAD + hn)?;
        let tail = pp.get(row, TAIL + tn)?;
        let tex = |p: &Part| &pp.texs[p.tex];
        let fwd = vec2(h.cos(), h.sin());
        let side = vec2(-h.sin(), h.cos());
        // one scale for all of an animal's parts (keeping the sheet's proportions): the torso spans the body
        let body_len = 2.0 * bl * r;
        let k = body_len / torso.src.h;
        let lit = if killer.is_some() { 1.0 } else { (0.84 + 0.14 * (look.light - 0.78) / 0.44).clamp(0.8, 1.0) };
        let grey = if c.is_elder() { 0.9 } else { 1.0 };
        let alpha_k = if swimming { 0.6 } else { 1.0 };
        let pale = hurt::pallor(c);
        let tint = Color::new(lit * grey * pale.r, lit * grey * pale.g, lit * pale.b, alpha_k);
        let up_fwd = h + std::f32::consts::FRAC_PI_2; // sheet "up" turned to point forward
        let torso_w = torso.src.w * k;
        // the skin colour for the painted legs and neck: the torso's average, lifted (the average takes in
        // its dark stripes and outline, so on its own it reads too dark)
        let lift = |v: f32| (v * 1.3 + 0.04).min(1.0);
        let skin = Color::new(lift(torso.mean.r) * lit * grey, lift(torso.mean.g) * lit * grey, lift(torso.mean.b) * lit, alpha_k);
        // tail: a bending strip that starts well under the torso as wide as the torso is there and tapers
        // along a curve, so it flows out of the body instead of sticking out as a stiff cone
        let tk = k * 0.95 * if killer.is_some() { crate::killer_ui::TAIL_LONG } else { look.tail.clamp(0.9, 1.15) };
        // (Ankylosaurus' segmented club tail was never a cone: it is only widened, never narrowed; nor are
        // the spiky or feathered fourth tails on Jon's wave 2/3 sheet, rows 12 on, or the spikes get squeezed)
        let spiky = row >= 12 && (tn == 3 || killer.is_some());
        // (wave 3) nor any Stegosaurus tail: every one carries the thagomizer spikes
        let narrow = !matches!(c.def().body, Body::Ankylosaurus | Body::Stegosaurus) && !spiky;
        draw_tail(tex(&tail), &tail, &torso, s, h, body_len, k, tk, c.walk_phase, moving, narrow, if killer.is_some() { crate::killer_ui::TAIL_WIDE } else { 3.0 }, c.def().body == Body::Stegosaurus, tint);
        // painted legs and arms - hidden at the person's request (SHOW_LIMBS brings them back)
        if SHOW_LIMBS && !swimming {
            let (biped, hl, hw, fl, fw, feathered, sickle) = leg_style(c.def().body);
            let rot = |v: Vec2, a: f32| vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos());
            let feather = if feathered { Some(Color::new(skin.r * 0.62, skin.g * 0.6, skin.b * 0.66, alpha_k)) } else { None };
            for sgn in [-1.0f32, 1.0] {
                // hind legs: out and back
                let hip = s - fwd * body_len * 0.2 + side * sgn * torso_w * 0.34;
                let sw = if moving { step * 0.42 * sgn } else { 0.0 };
                let dir = rot((side * sgn * 0.82 - fwd * 0.55).normalize(), sw);
                draw_painted_limb(hip, dir, hl * r, hw * r, skin, 3, sickle, None);
                // forelegs (four-legged) out and a little forward; arms (two-legged) held forward
                let shoulder = s + fwd * body_len * if biped { 0.3 } else { 0.25 } + side * sgn * torso_w * if biped { 0.28 } else { 0.32 };
                let fsw = if moving { -step * if biped { 0.2 } else { 0.42 } * sgn } else { 0.0 };
                let fdir = if biped { (side * sgn * 0.55 + fwd * 0.8).normalize() } else { (side * sgn * 0.85 + fwd * 0.2).normalize() };
                draw_painted_limb(shoulder, rot(fdir, fsw), fl * r, fw * r, skin, if biped { 3 } else { 4 }, false, feather);
            }
        }
        if c.def().body == Body::Stegosaurus {
            draw_torso_rounded(tex(&torso), &torso, s, k, h, tint);
        } else {
            draw_part(tex(&torso), &torso, s, k, up_fwd, false, tint);
        }
        // neck, for the long-necked: painted and textured, tapering to the head
        let front = s + fwd * body_len * 0.4;
        let neck_end = if neck > 0.6 {
            // (a long neck swings part of the way with the head)
            let na = h + turn * 0.5;
            let e = front + vec2(na.cos(), na.sin()) * neck * r * 0.9;
            draw_textured_neck(front, e, torso_w * 0.42, torso_w * 0.22, skin, c.id as f32 * 0.37);
            e
        } else {
            s + fwd * body_len * 0.42
        };
        // head: snout forward (the sheets draw heads snout-down), bobbing while it grazes
        let hk = k * 0.78 * if killer.is_some() { 1.0 } else { look.head.clamp(0.9, 1.12) };
        let bob = if c.state == State::Grazing { (c.walk_phase * 0.5 + c.x).sin() * 0.06 * r } else { 0.0 };
        // (turned towards whatever has its attention: see head_turn)
        let ha = h + turn;
        let hc = neck_end + vec2(ha.cos(), ha.sin()) * (head.src.h * hk * 0.38 + bob);
        draw_part(tex(&head), &head, hc, hk, ha - std::f32::consts::FRAC_PI_2, false, tint);
        if killer.is_some() {
            crate::killer_ui::posed(c.id, [(TORSO + bn, s, k, up_fwd), (HEAD + hn, hc, hk, ha - std::f32::consts::FRAC_PI_2)]);
        }
        Some((hc, head.src.w * hk * 0.5))
    })
    .flatten()
}

/// An animal's drawn proportions: (body length, body width, neck, head, tail - in body radii - and
/// whether it walks on two legs).
fn body_dims(body: Body) -> (f32, f32, f32, f32, f32, bool) {
    match body {
        Body::Dryosaurus => (1.0, 0.62, 0.45, 0.38, 1.5, true),
        Body::Parasaurolophus => (1.15, 0.7, 0.5, 0.4, 1.4, false),
        Body::Ankylosaurus => (1.15, 0.95, 0.15, 0.38, 1.1, false),
        Body::Brachiosaurus => (1.05, 0.72, 1.55, 0.26, 1.2, false),
        Body::Oviraptor => (0.95, 0.6, 0.55, 0.36, 1.3, true),
        Body::Deinonychus => (1.0, 0.55, 0.45, 0.42, 1.6, true),
        Body::Baryonyx => (1.1, 0.6, 0.55, 0.42, 1.4, true),
        Body::Trex => (1.1, 0.72, 0.3, 0.62, 1.35, true),
        // heavy-set raptor: deep chest, big head
        Body::Utahraptor => (1.12, 0.66, 0.45, 0.52, 1.45, true),
        // slender runner: narrow body, long neck and very long tail
        Body::Troodon => (0.85, 0.46, 0.75, 0.34, 1.7, true),
        // the smallest raptor: slight body, low long head and a long stiff tail
        Body::Velociraptor => (0.9, 0.44, 0.5, 0.4, 1.75, true),
        // stocky little browser: round body, big beaked head, short bristled tail
        Body::Psittacosaurus => (0.95, 0.68, 0.32, 0.48, 1.1, true),
        // (wave 2) heavy horned grazer: broad body, huge frilled head, short thick tail
        Body::Triceratops => (1.1, 0.85, 0.15, 0.7, 1.0, false),
        Body::Protoceratops => (0.95, 0.7, 0.2, 0.55, 0.95, false),
        // ostrich-mimic: small body, long neck, long tail
        Body::Struthiomimus => (0.85, 0.5, 0.8, 0.3, 1.5, true),
        // the giant crocodylian: long low body, long snout, long heavy tail
        Body::Deinosuchus => (1.3, 0.62, 0.1, 0.65, 1.6, false),
        // (wave 3) plated browser: big body, small low head, long spiked tail
        Body::Stegosaurus => (1.15, 0.8, 0.3, 0.3, 1.3, false),
        // dome-head: compact body, thick domed head, stiff tail
        Body::Pachycephalosaurus => (0.95, 0.62, 0.4, 0.5, 1.35, true),
        // abelisaur: deep chest, short horned head, tiny arms, long stiff tail
        Body::Carnotaurus => (1.05, 0.62, 0.35, 0.5, 1.45, true),
}
}

/// How far an animal's head may turn from the line of its body (radians: about 60 degrees).
const HEAD_TURN_MAX: f32 = 1.05;

thread_local! {
    /// (Jon, 22 Dec 2026) Where each animal on screen has its head turned: the angle now, the angle it is
    /// turning to, and when it next picks something to look at. Kept with the drawing, not in the
    /// simulation, so watching an animal never changes what it does.
    static HEADS: std::cell::RefCell<std::collections::HashMap<u32, (f32, f32, f32)>> = Default::default();
}

/// The angle an animal's head is turned from its body, easing towards whatever it is attending to. What
/// that is gets worked out about four times a second per animal, and only for animals drawn close enough
/// to show a head.
fn head_turn(world: &World, c: &Creature, t: f32) -> f32 {
    HEADS.with(|h| {
        let mut h = h.borrow_mut();
        if h.len() > 3000 {
            h.clear();
        }
        let e = h.entry(c.id).or_insert((0.0, 0.0, 0.0));
        if t >= e.2 || e.2 - t > 1.0 {
            e.2 = t + 0.2 + (c.id % 7) as f32 * 0.02;
            // (a hunter killer's head shows where it looks: see killer_sense.rs)
            let gaze = world.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == c.id)).map(|k| (c.x + k.wits.gaze.cos() * 300.0, c.y + k.wits.gaze.sin() * 300.0));
            e.1 = gaze.or_else(|| world.attention(c)).map_or(0.0, |(x, y)| {
                let d = (y - c.y).atan2(x - c.x) - c.heading;
                let d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                // (something right underfoot is no direction at all)
                if (x - c.x).hypot(y - c.y) < c.radius() * 0.5 { 0.0 } else { d.clamp(-HEAD_TURN_MAX, HEAD_TURN_MAX) }
            });
        }
        // big heads swing slower
        let speed = (9.0 - c.radius() * 0.08).clamp(3.5, 8.5);
        e.0 += (e.1 - e.0) * (1.0 - (-speed * get_frame_time().min(0.1)).exp());
        e.0
    })
}

/// The animals the player on foot saw a moment ago but doesn't see now, over the shade.
pub fn draw_recalled(world: &World, cam: &Cam, t: f32) {
    let Some(s) = &world.spy else { return };
    let gone: Vec<&Creature> = s.spotted.iter().filter(|q| world.time - q.1 < crate::sim::spy::RECALLS).filter_map(|q| world.get(q.0)).filter(|c| c.alive && !world.is_spy(c.id) && !world.lies_hidden(c) && !world.spy_sees(c.x, c.y, c.radius() * c.draw_scale())).collect();
    let pointed = hurt::pointed(gone.iter().copied(), cam);
    for c in gone {
        draw_creature(c, cam, t, false, pointed == Some(c.id), head_turn(world, c, t), world.sunk_share(c));
        crate::killer_ui::glow(world, c.id, t, 1.0);
    }
}

/// `marked`: with the drops over it that say how badly it is hurt (see src/hurt.rs). `sunk`: how far it is hidden in the water (0-1).
fn draw_creature(c: &Creature, cam: &Cam, t: f32, selected: bool, marked: bool, turn: f32, sunk: f32) {
    // a sneaking hunter is drawn a little see-through (solid again the moment it charges)
    // (and a Deinosuchus in the water is barely there at all, attacking or not)
    let solid = if c.state == State::Sneaking { SNEAK_OPACITY } else { 1.0 };
    let solid = solid + (SUNK_OPACITY - solid) * sunk;
    let fade = (solid < 1.0).then(|| FadeGuard::new(solid));
    let marked = marked && sunk <= 0.5;
    let def = c.def();
    let z = cam.zoom;
    let look = c.look;
    let mut s = cam.to_screen(c.x, c.y);
    // (Deinonychus are drawn a little smaller than their body size in the simulation, at the person's request)
    // (a hunter killer isn't one of them)
    let killer = crate::killer_ui::build(c.id).is_some();
    let r = c.radius() * c.draw_scale() * z * if killer { crate::killer_ui::DRAWN } else if def.body == Body::Deinonychus { 0.86 } else { 1.0 };
    let mut body = vary(rgb(def.color), look.hue, look.light);
    let accent = vary(rgb(def.accent), look.hue * 0.5, look.light);
    let raptor = def.body == Body::Deinonychus;
    let utah = def.body == Body::Utahraptor;
    let troo = def.body == Body::Troodon;
    let velo = def.body == Body::Velociraptor;
    let psit = def.body == Body::Psittacosaurus;
    // the dromaeosaur family look: feathered arms, sickle claws, bared teeth on the hunt
    let sickle = raptor || utah || troo || velo;
    if raptor {
        // dusky, near-black hunters
        body = Color::new(body.r * 0.5 + 0.06, body.g * 0.45 + 0.05, body.b * 0.48 + 0.07, 1.0);
    }
    if killer {
        body = Color::new(0.50, 0.14, 0.12, 1.0);
    } else if c.is_elder() {
        body = Color::new(body.r * 0.85 + 0.1, body.g * 0.85 + 0.1, body.b * 0.85 + 0.1, 1.0); // greying
    }
    if r < 2.2 {
        let rr = (r * 1.4).max(2.6);
        draw_circle(s.x, s.y, rr + 0.8, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_circle(s.x, s.y, rr, body);
        if marked {
            hurt::draw_mark(c, s.x, s.y - rr - 9.0, z, t);
        }
        if selected {
            draw_circle_lines(s.x, s.y, rr + 5.0, 2.0, WHITE);
        }
        return;
    }
    if r < 4.5 {
        // far away: a simple silhouette (body, tail, head) instead of dozens of shapes
        let fwd = vec2(c.heading.cos(), c.heading.sin());
        let deg = c.heading.to_degrees();
        let tail = s - fwd * r * 2.2;
        let head = s + fwd * r * 1.25;
        draw_line(s.x, s.y, tail.x, tail.y, (r * 0.45).max(1.0), shade(body, 0.9));
        draw_ellipse(s.x, s.y, r * 1.05, r * 0.65, deg, body);
        draw_circle(head.x, head.y, r * 0.42, shade(body, 1.05));
        if marked {
            hurt::draw_mark(c, s.x, s.y - r * 1.6 - 5.0, z, t);
        }
        if selected {
            draw_circle_lines(s.x, s.y, r * 1.9 + 6.0, 2.0, WHITE);
        }
        return;
    }
    // a limp or a stagger throws the body about
    let (lurch, reel) = hurt::gait(c, t);
    let h = c.heading + reel;
    let fwd = vec2(h.cos(), h.sin());
    s += rot(vec2(0.0, lurch * r), h);
    // lunge forward when biting or shoving
    if c.lunge_t > 0.0 {
        let k = (c.lunge_t / 0.35 * std::f32::consts::PI).sin();
        s += fwd * r * 0.6 * k;
    }
    // stumbling: a lurch to one side and a puff of dust
    if c.stumble_t > 0.0 {
        let k = (c.stumble_t * 9.0).sin();
        s += rot(vec2(0.0, 1.0), c.heading) * r * 0.25 * k;
        for i in 0..4 {
            let a = c.heading + std::f32::consts::PI + (i as f32 - 1.5) * 0.6;
            let q = s + vec2(a.cos(), a.sin()) * r * (1.2 + 0.2 * i as f32);
            draw_circle(q.x, q.y, (r * 0.22).max(1.5), Color::new(0.72, 0.64, 0.5, 0.45));
        }
    }
    let p = |fx: f32, sx: f32| -> Vec2 { s + rot(vec2(fx, sx), h) * r };
    let deg = h.to_degrees();
    let moving = c.speed_now > 3.0;
    let step = if moving { (c.walk_phase * 2.0).sin() } else { 0.0 };
    let swimming = c.depth > 0.45;
    // (Jon, 27 Dec 2026) nothing that says what it is doing or how it fares is shown over one hidden in the water
    let hidden = sunk > 0.5;

    if hidden {
        // (nor a ring of ripples or a shadow)
    } else if swimming {
        draw_circle_lines(s.x, s.y, r * (1.6 + 0.2 * (t * 3.0).sin()), 1.5, Color::new(0.85, 0.95, 1.0, 0.5));
    } else {
        draw_ellipse(s.x + r * 0.25, s.y + r * 0.35, r * 1.5, r * 0.8, deg, Color::new(0.0, 0.0, 0.0, 0.25));
    }

    let (bl, bw, neck0, head0, tail0, biped) = body_dims(def.body);
    let neck = neck0 * look.neck;
    let head = head0 * look.head;
    let tail = tail0 * look.tail;
    let under = if swimming { 0.55 } else { 1.0 };

    // The person's parts art (R switches back to the drawn shapes below); Utahraptor has no parts.
    let parts_row = if crate::parts::enabled() { crate::parts::Parts::row(def.body) } else { None };
    let drawn = parts_row.and_then(|row| draw_parts_body(c, s, r, h, bl, neck, moving, step, swimming, row, turn));
    let (head_pos, hs, center, asleep) = if let Some((hp, hsz)) = drawn {
        (hp, hsz, s, c.state == State::Sleeping)
    } else {
    // tail
    let segs = 5;
    let mut prev = p(-bl * 0.8, 0.0);
    for k in 1..=segs {
        let f = k as f32 / segs as f32;
        let swing = (c.walk_phase + f * 2.0).sin() * 0.25 * f * if moving { 1.0 } else { 0.3 };
        let pt = p(-bl * 0.8 - tail * f, swing);
        let w = (bw * (1.0 - f * 0.85)) * r;
        draw_line(prev.x, prev.y, pt.x, pt.y, w.max(1.0), alpha(shade(body, 0.92), under));
        prev = pt;
    }
    if def.body == Body::Ankylosaurus {
        draw_circle(prev.x, prev.y, r * 0.32 * look.crest.max(0.8), accent);
    }
    if raptor {
        // a stiff tail ending in a fan of dark feathers
        let tip = prev + fwd * r * 0.35;
        for k in -2..=2 {
            let a = h + std::f32::consts::PI + k as f32 * 0.24;
            let q = tip + vec2(a.cos(), a.sin()) * r * 0.75;
            draw_line(tip.x, tip.y, q.x, q.y, (r * 0.12).max(1.0), if k % 2 == 0 { shade(accent, 0.55) } else { shade(body, 0.7) });
        }
    }
    if utah {
        // a thick tail ringed with dark bands, ending in a short dark plume
        for k in 1..=4 {
            let f = k as f32 / 5.0;
            let q = p(-bl * 0.8 - tail * f, 0.0);
            let w = bw * (1.0 - f * 0.85) * r * 1.05;
            let side = rot(vec2(0.0, w * 0.5), h);
            draw_line(q.x - side.x, q.y - side.y, q.x + side.x, q.y + side.y, (r * 0.1).max(1.0), Color::new(0.16, 0.1, 0.07, 0.9));
        }
        let tip = prev + fwd * r * 0.2;
        for k in -1..=1 {
            let a = h + std::f32::consts::PI + k as f32 * 0.3;
            let q = tip + vec2(a.cos(), a.sin()) * r * 0.5;
            draw_line(tip.x, tip.y, q.x, q.y, (r * 0.1).max(1.0), shade(accent, 0.8));
        }
    }
    if velo {
        // a long stiff tail with a fan of barred feathers along its last third
        for k in 3..=5 {
            let f = k as f32 / 5.0;
            let q = p(-bl * 0.8 - tail * f, 0.0);
            for side in [-1.0f32, 1.0] {
                let e = q + rot(vec2(-r * 0.12, side * r * 0.32 * f), h);
                draw_line(q.x, q.y, e.x, e.y, (r * 0.09).max(1.0), if k % 2 == 0 { shade(accent, 0.7) } else { Color::new(0.92, 0.88, 0.76, 0.9) });
            }
        }
    }
    if psit {
        // a row of stiff bristle-quills standing up along the top of the tail
        for k in 1..=5 {
            let f = k as f32 / 6.0;
            let q = p(-bl * 0.8 - tail * f, 0.0);
            let e = q + rot(vec2(-r * 0.18, -r * (0.42 - 0.05 * k as f32)), h);
            draw_line(q.x, q.y, e.x, e.y, (r * 0.07).max(1.0), Color::new(0.32, 0.22, 0.12, 0.9));
        }
    }
    if troo {
        // a pale feathery tuft at the end of the long tail
        for k in -2..=2 {
            let a = h + std::f32::consts::PI + k as f32 * 0.28;
            let q = prev + vec2(a.cos(), a.sin()) * r * 0.6;
            draw_line(prev.x, prev.y, q.x, q.y, (r * 0.1).max(1.0), Color::new(0.93, 0.9, 0.78, 0.9));
        }
    }

    if !swimming {
        let leg_col = shade(body, 0.75);
        let leg_pairs: &[(f32, f32)] = if biped { &[(-0.15, 0.0)] } else { &[(0.45, 0.0), (-0.45, 1.0)] };
        for (n, &(lx, phase)) in leg_pairs.iter().enumerate() {
            let sw = if phase == 0.0 { step } else { -step };
            let a = p(lx + sw * 0.18, bw * 0.95);
            let b = p(lx - sw * 0.18, -bw * 0.95);
            draw_ellipse(a.x, a.y, r * 0.24, r * 0.15, deg, leg_col);
            // a lost limb leaves a healed stump on that side
            if c.lost_limb && n == 0 {
                draw_circle(b.x, b.y, r * 0.08, Color::new(0.55, 0.3, 0.28, 1.0));
            } else {
                draw_ellipse(b.x, b.y, r * 0.24, r * 0.15, deg, if c.broken_leg > 0.0 { Color::new(0.75, 0.45, 0.4, 1.0) } else { leg_col });
            }
            if sickle && r > 4.0 {
                // the killing claw on each foot (Utahraptor's huge, Troodon's small)
                let k = if utah { 1.2 } else if troo { 0.6 } else if velo { 1.1 } else { 1.0 };
                for (foot, side) in [(a, 1.0f32), (b, -1.0)] {
                    if c.lost_limb && side < 0.0 {
                        continue;
                    }
                    let tip = foot + rot(vec2(r * 0.42 * k, side * r * 0.16 * k), h);
                    let back = foot + rot(vec2(r * 0.0, side * r * 0.02), h);
                    let hook = foot + rot(vec2(r * 0.26 * k, side * r * 0.3 * k), h);
                    draw_triangle(back, tip, hook, Color::new(0.95, 0.92, 0.82, 1.0));
                }
            }
        }
    }

    let center = p(0.0, 0.0);
    draw_ellipse(center.x, center.y, bl * r, bw * r, deg, body);
    // body pattern (inherited variation)
    match def.body {
        Body::Ankylosaurus => {
            draw_ellipse(center.x, center.y, bl * r * 0.92, bw * r * 0.85, deg, shade(body, 0.85));
            for i in -2..=2 {
                for j in -1..=1 {
                    let q = p(i as f32 * 0.32, j as f32 * 0.36);
                    draw_poly(q.x, q.y, 4, r * 0.13, deg + 45.0, accent);
                }
            }
            for side in [-1.0f32, 1.0] {
                for i in -2..=2 {
                    let q = p(i as f32 * 0.35, side * bw * 1.02);
                    draw_triangle(q, p(i as f32 * 0.35 + 0.1, side * bw * (1.2 + 0.1 * look.spikes as f32)), p(i as f32 * 0.35 - 0.1, side * bw * 0.95), shade(accent, 0.8));
                }
            }
        }
        _ => match look.pattern {
            1 => {
                for i in -2..=2 {
                    let a = p(i as f32 * 0.3, -bw * 0.7);
                    let b = p(i as f32 * 0.3, bw * 0.7);
                    draw_line(a.x, a.y, b.x, b.y, (r * 0.09).max(1.0), alpha(shade(accent, 0.9), 0.85));
                }
            }
            2 => {
                for i in 0..6 {
                    let q = p(-0.6 + (i % 3) as f32 * 0.5, if i < 3 { -0.25 } else { 0.25 } * bw * 1.4);
                    draw_circle(q.x, q.y, r * 0.1, alpha(accent, 0.9));
                }
            }
            3 => {
                draw_ellipse(center.x, center.y, bl * r * 0.6, bw * r * 0.55, deg, shade(accent, 0.8));
            }
            _ => {
                draw_ellipse(center.x, center.y, bl * r * 0.8, bw * r * 0.22, deg, shade(accent, 1.05));
            }
        },
    }
    if raptor {
        // bold tiger stripes over the back
        for i in -2..=3 {
            let x = i as f32 * 0.28;
            let a = p(x - 0.08, -bw * 0.85);
            let m = p(x + 0.1, 0.0);
            let b = p(x - 0.08, bw * 0.85);
            let col = Color::new(0.05, 0.04, 0.05, 0.85);
            draw_line(a.x, a.y, m.x, m.y, (r * 0.09).max(1.0), col);
            draw_line(m.x, m.y, b.x, b.y, (r * 0.09).max(1.0), col);
        }
    }
    if utah {
        // a dark saddle down the back, pale rosettes along the flanks and a pale chest
        let chest = p(bl * 0.45, 0.0);
        draw_ellipse(chest.x, chest.y, bl * r * 0.42, bw * r * 0.6, deg, Color::new(0.93, 0.84, 0.66, 0.9));
        draw_ellipse(center.x, center.y, bl * r * 0.85, bw * r * 0.38, deg, alpha(accent, 0.92));
        for i in 0..4 {
            for side in [-1.0f32, 1.0] {
                let q = p(-0.55 + i as f32 * 0.35, side * bw * 0.62);
                draw_circle(q.x, q.y, r * 0.09, Color::new(0.95, 0.86, 0.62, 0.85));
                draw_circle(q.x, q.y, r * 0.04, alpha(accent, 0.9));
            }
        }
    }
    if velo {
        // a dark speckled saddle over sandy flanks
        draw_ellipse(center.x, center.y, bl * r * 0.75, bw * r * 0.45, deg, alpha(shade(accent, 0.85), 0.75));
        for i in 0..8 {
            let q = p(-0.6 + (i % 4) as f32 * 0.38, if i < 4 { -0.32 } else { 0.32 } * bw * 1.6);
            draw_circle(q.x, q.y, r * 0.06, Color::new(0.18, 0.14, 0.1, 0.85));
        }
    }
    if psit {
        // mottled blotches on the back and a pale underside showing at the flanks
        for side in [-1.0f32, 1.0] {
            let q = p(0.0, side * bw * 0.72);
            draw_ellipse(q.x, q.y, bl * r * 0.7, bw * r * 0.18, deg, Color::new(0.9, 0.84, 0.64, 0.8));
        }
        for i in 0..5 {
            let q = p(-0.55 + i as f32 * 0.28, ((i as f32) * 1.7).sin() * 0.22);
            draw_circle(q.x, q.y, r * (0.12 + 0.03 * (i % 2) as f32), alpha(shade(accent, 0.9), 0.75));
        }
    }
    if troo {
        // fine dark speckles and a pale stripe along each flank
        for side in [-1.0f32, 1.0] {
            let a = p(-bl * 0.7, side * bw * 0.6);
            let b = p(bl * 0.7, side * bw * 0.6);
            draw_line(a.x, a.y, b.x, b.y, (r * 0.08).max(1.0), Color::new(0.95, 0.92, 0.8, 0.8));
        }
        for i in 0..9 {
            let q = p(-0.65 + (i % 5) as f32 * 0.32, if i < 5 { -0.18 } else { 0.18 } + (i as f32 * 0.7).sin() * 0.08);
            draw_circle(q.x, q.y, r * 0.05, Color::new(0.2, 0.18, 0.12, 0.85));
        }
    }
    // spine spikes / dorsal ridge variation
    for k in 0..look.spikes {
        for i in 0..3 {
            let q = p(-0.4 + i as f32 * 0.4 + k as f32 * 0.2, 0.0);
            draw_poly(q.x, q.y, 3, r * 0.11, deg, shade(accent, 0.75));
        }
    }
    let hl = p(0.2, -bw * 0.3);
    draw_ellipse(hl.x, hl.y, bl * r * 0.45, bw * r * 0.25, deg, Color::new(1.0, 1.0, 1.0, 0.12));

    let hunting = matches!(c.state, State::Hunting | State::Stalking | State::Sneaking | State::LyingInWait | State::TrackingBlood);
    if biped && def.body != Body::Dryosaurus && !swimming {
        let arm = if def.body == Body::Trex { 0.12 } else if utah { 0.36 } else if raptor || velo { 0.3 } else if troo { 0.24 } else if psit { 0.16 } else { 0.22 };
        let reach = if c.lunge_t > 0.0 { 0.15 } else { 0.0 };
        // raptors hold their feathered arms spread when closing in
        let spread = if (raptor || utah || velo) && (hunting || c.lunge_t > 0.0) { 0.45 } else if troo { 0.0 } else { 0.15 };
        for side in [-1.0f32, 1.0] {
            let a = p(bl * 0.6, side * bw * 0.55);
            let b = p(bl * 0.6 + arm * 1.5 + reach, side * bw * (0.7 + spread));
            draw_line(a.x, a.y, b.x, b.y, (r * 0.1).max(1.0), shade(body, 0.75));
            if utah {
                // broad dark arm feathers with white tips, and big hand claws
                let back = p(bl * 0.1, side * bw * (1.05 + spread));
                draw_triangle(a, b, back, alpha(accent, 0.95));
                draw_line(b.x, b.y, back.x, back.y, (r * 0.07).max(1.0), Color::new(0.96, 0.93, 0.86, 0.95));
                let claw = b + rot(vec2(r * 0.16, side * r * 0.06), h);
                draw_line(b.x, b.y, claw.x, claw.y, (r * 0.07).max(1.0), Color::new(0.95, 0.92, 0.82, 1.0));
            }
            if velo {
                // slate-blue wing feathers with pale tips trailing each arm
                let back = p(bl * 0.05, side * bw * (1.0 + spread));
                draw_triangle(a, b, back, alpha(accent, 0.95));
                draw_line(b.x, b.y, back.x, back.y, (r * 0.06).max(1.0), Color::new(0.93, 0.9, 0.82, 0.95));
            }
            if troo {
                // small pale feathered arms folded against the body
                let back = p(bl * 0.15, side * bw * 0.85);
                draw_triangle(a, b, back, Color::new(0.9, 0.86, 0.7, 0.85));
            }
            if raptor {
                // wing-like feather fan trailing the arm, and hooked hand claws
                let back = p(bl * 0.2, side * bw * (0.95 + spread));
                draw_triangle(a, b, back, alpha(shade(accent, 0.5), 0.9));
                let mid = p(bl * 0.4, side * bw * (0.85 + spread));
                draw_line(a.x, a.y, mid.x, mid.y, (r * 0.05).max(1.0), shade(accent, 0.8));
                let claw = b + rot(vec2(r * 0.12, side * r * 0.05), h);
                draw_line(b.x, b.y, claw.x, claw.y, (r * 0.05).max(1.0), Color::new(0.95, 0.92, 0.82, 1.0));
            }
        }
    }

    let bob = if c.state == State::Grazing { (t * 2.0 + c.x).sin() * 0.15 } else { 0.0 };
    // head up and jaws open while roaring or biting; raptors bare their teeth on the hunt
    let open = c.lunge_t > 0.0 || (c.state == State::Besieging && c.siege.pause > 0.0) || matches!(c.state, State::Irate | State::Defending | State::Duelling | State::Vendetta) || (c.mind.called < 1.1 && c.mind.stage == crate::sim::wary::Stage::Warns) || ((raptor || utah || velo) && hunting);
    let neck_base = p(bl * 0.75, 0.0);
    let head_pos = p(bl * 0.75 + neck, bob);
    if neck > 0.2 {
        draw_line(neck_base.x, neck_base.y, head_pos.x, head_pos.y, (r * bw * 0.55).max(1.0), body);
    }
    let hs = head * r;
    let head_col = if c.is_elder() { Color::new(body.r * 0.8 + 0.2, body.g * 0.8 + 0.2, body.b * 0.8 + 0.2, 1.0) } else { shade(body, 1.05) };
    draw_ellipse(head_pos.x, head_pos.y, hs * 1.25, hs * 0.85, deg, head_col);
    let snout_len = match def.body {
        Body::Baryonyx => 1.5,
        Body::Trex => 1.1,
        Body::Parasaurolophus => 0.8,
        Body::Utahraptor => 0.95,
        Body::Troodon => 0.85,
        Body::Velociraptor => 1.1,
        Body::Psittacosaurus => 0.4,
        Body::Deinosuchus => 1.5,
        Body::Struthiomimus => 0.9,
        Body::Carnotaurus => 0.9,
        Body::Pachycephalosaurus => 0.5,
        Body::Stegosaurus => 0.6,
        _ => 0.7,
    };
    if open {
        for side in [-1.0f32, 1.0] {
            let jaw = head_pos + rot(vec2(hs * snout_len * 1.3, side * hs * 0.45), h);
            draw_line(head_pos.x, head_pos.y, jaw.x, jaw.y, (hs * 0.35).max(1.0), shade(body, 0.95));
        }
        let mouth = head_pos + fwd * hs * snout_len * 0.8;
        draw_circle(mouth.x, mouth.y, hs * 0.25, Color::new(0.55, 0.12, 0.12, 1.0));
        if (raptor || utah || velo || def.body == Body::Trex || def.body == Body::Baryonyx) && hs > 3.0 {
            // rows of teeth along both jaws
            for side in [-1.0f32, 1.0] {
                for k in 1..=4 {
                    let f = k as f32 / 4.5;
                    let base = head_pos + rot(vec2(hs * snout_len * 1.3 * f, side * hs * 0.45 * f), h);
                    let tip = base + rot(vec2(0.0, -side * hs * 0.18), h);
                    draw_line(base.x, base.y, tip.x, tip.y, 1.0, Color::new(0.97, 0.95, 0.88, 1.0));
                }
            }
        }
    } else {
        let snout = head_pos + fwd * hs * snout_len;
        draw_ellipse(snout.x, snout.y, hs * snout_len * 0.75, hs * 0.5, deg, shade(body, 0.95));
    }
    match def.body {
        Body::Parasaurolophus => {
            let b = head_pos - fwd * hs * 2.4 * look.crest;
            draw_line(head_pos.x, head_pos.y, b.x, b.y, (hs * 0.45).max(1.0), accent);
        }
        Body::Oviraptor => draw_circle(head_pos.x, head_pos.y, hs * 0.45 * look.crest, accent),
        Body::Deinonychus => {
            // a spiky crest of quills raised at the back of the head
            for k in -2..=2 {
                let a = h + std::f32::consts::PI + k as f32 * 0.32;
                let base = head_pos - fwd * hs * 0.4;
                let q = base + vec2(a.cos(), a.sin()) * hs * (1.1 + 0.25 * (2 - (k as i32).abs()) as f32) * look.crest;
                draw_line(base.x, base.y, q.x, q.y, (hs * 0.14).max(1.0), if k % 2 == 0 { accent } else { shade(accent, 0.6) });
            }
            // dark brow ridges over the eyes
            for side in [-1.0f32, 1.0] {
                let a = head_pos + rot(vec2(hs * 0.45, side * hs * 0.4), h);
                let b = head_pos + rot(vec2(-hs * 0.05, side * hs * 0.72), h);
                draw_line(a.x, a.y, b.x, b.y, (hs * 0.14).max(1.0), Color::new(0.06, 0.05, 0.05, 1.0));
            }
        }
        Body::Utahraptor => {
            // a raised ridge along the snout and a short ruff of dark quills behind the head
            let a = head_pos + fwd * hs * 0.1;
            let b = head_pos + fwd * hs * snout_len * 1.1;
            draw_line(a.x, a.y, b.x, b.y, (hs * 0.18).max(1.0), shade(accent, 1.2));
            for k in -1..=1 {
                let ang = h + std::f32::consts::PI + k as f32 * 0.4;
                let base = head_pos - fwd * hs * 0.35;
                let q = base + vec2(ang.cos(), ang.sin()) * hs * 0.9 * look.crest;
                draw_line(base.x, base.y, q.x, q.y, (hs * 0.16).max(1.0), accent);
            }
        }
        Body::Velociraptor => {
            // a swept-back crest of slate-blue head feathers
            for k in -1..=1 {
                let ang = h + std::f32::consts::PI + k as f32 * 0.28;
                let base = head_pos - fwd * hs * 0.3;
                let q = base + vec2(ang.cos(), ang.sin()) * hs * (1.2 - 0.2 * (k as i32).abs() as f32) * look.crest;
                draw_line(base.x, base.y, q.x, q.y, (hs * 0.12).max(1.0), accent);
            }
        }
        Body::Psittacosaurus => {
            // a hooked parrot-like beak and a flaring cheek horn on each side of the face
            let tip = head_pos + fwd * hs * 1.15;
            let l = head_pos + rot(vec2(hs * 0.6, -hs * 0.32), h);
            let rr = head_pos + rot(vec2(hs * 0.6, hs * 0.32), h);
            draw_triangle(l, rr, tip, Color::new(0.22, 0.17, 0.12, 1.0));
            for side in [-1.0f32, 1.0] {
                let a = head_pos + rot(vec2(-hs * 0.05, side * hs * 0.7), h);
                let b = head_pos + rot(vec2(-hs * 0.3, side * hs * 1.15), h);
                let c2 = head_pos + rot(vec2(-hs * 0.45, side * hs * 0.6), h);
                draw_triangle(a, b, c2, shade(accent, 1.1));
            }
        }
        Body::Baryonyx | Body::Trex if look.crest > 1.15 => {
            for side in [-1.0f32, 1.0] {
                let e = head_pos + rot(vec2(-hs * 0.1, side * hs * 0.5), h);
                draw_circle(e.x, e.y, hs * 0.22, accent);
            }
        }
        _ => {}
    }
    let asleep = c.state == State::Sleeping;
    if r > 5.0 {
        for side in [-1.0f32, 1.0] {
            let e = head_pos + rot(vec2(hs * 0.2, side * hs * 0.55), h);
            // a lost eye is a scarred-over X (the left one goes first)
            if c.eyes_lost >= 2 || (c.eyes_lost == 1 && side < 0.0) {
                let d = (hs * 0.2).max(1.5);
                let col = Color::new(0.55, 0.2, 0.18, 1.0);
                draw_line(e.x - d, e.y - d, e.x + d, e.y + d, 1.2, col);
                draw_line(e.x - d, e.y + d, e.x + d, e.y - d, 1.2, col);
                continue;
            }
            if troo && !asleep {
                // Troodon's big forward-facing amber eyes
                let e = head_pos + rot(vec2(hs * 0.3, side * hs * 0.45), h);
                draw_circle(e.x, e.y, (hs * 0.34).max(1.4), Color::new(0.1, 0.08, 0.05, 1.0));
                draw_circle(e.x, e.y, (hs * 0.28).max(1.2), Color::new(0.98, 0.72, 0.2, 1.0));
                draw_circle(e.x, e.y, (hs * 0.12).max(0.8), Color::new(0.05, 0.03, 0.02, 1.0));
                continue;
            }
            if (raptor || utah) && !asleep {
                // yellow (Deinonychus) or orange (Utahraptor) eyes with a slit pupil
                let iris = if utah { Color::new(1.0, 0.5, 0.08, 1.0) } else { Color::new(1.0, 0.82, 0.1, 1.0) };
                draw_circle(e.x, e.y, (hs * 0.2).max(1.2), iris);
                let a = e + rot(vec2(-hs * 0.12, 0.0), h);
                let b = e + rot(vec2(hs * 0.12, 0.0), h);
                draw_line(a.x, a.y, b.x, b.y, 1.0, Color::new(0.05, 0.03, 0.02, 1.0));
                continue;
            }
            if asleep {
                // closed eyes
                let a = e + rot(vec2(-hs * 0.15, 0.0), h);
                let b = e + rot(vec2(hs * 0.15, 0.0), h);
                draw_line(a.x, a.y, b.x, b.y, 1.0, Color::new(0.08, 0.06, 0.04, 1.0));
            } else {
                draw_circle(e.x, e.y, (hs * 0.16).max(1.0), Color::new(0.08, 0.06, 0.04, 1.0));
            }
        }
    }
    (head_pos, hs, center, asleep)
    };
    if asleep && z > 0.5 && !hidden {
        // drifting z's
        for k in 0..2 {
            let ph = (t * 0.6 + k as f32 * 0.5 + c.x * 0.01).fract();
            let zx = head_pos.x + 6.0 + ph * 10.0;
            let zy = head_pos.y - 8.0 - ph * 22.0;
            draw_text("z", zx, zy, 14.0 + 6.0 * k as f32, Color::new(0.85, 0.9, 1.0, 0.85 * (1.0 - ph)));
        }
    }
    if c.panic > 55.0 && z > 0.45 && !hidden {
        // panic: trembling marks over the head, more of them the worse it gets
        let n = 1 + ((c.panic - 55.0) / 15.0) as i32;
        for k in 0..n.min(4) {
            let a = -std::f32::consts::FRAC_PI_2 + (k as f32 - (n.min(4) - 1) as f32 * 0.5) * 0.5 + (t * 20.0 + k as f32).sin() * 0.08;
            let p0 = head_pos + vec2(a.cos(), a.sin()) * (hs * 1.4 + 4.0);
            let p1 = head_pos + vec2(a.cos(), a.sin()) * (hs * 1.4 + 10.0);
            draw_line(p0.x, p0.y, p1.x, p1.y, 1.5, Color::new(1.0, 0.95, 0.55, 0.9));
        }
    }
    if c.state == State::Sentry && z > 0.5 && !hidden {
        // head up, watching: a faint ring of attention
        draw_circle_lines(head_pos.x, head_pos.y, hs * 2.2, 1.2, Color::new(1.0, 0.9, 0.4, 0.55));
    }
    if c.growth() < 1.0 && r > 4.0 && !hidden {
        for k in 0..3 {
            let q = p(-0.3 + k as f32 * 0.3, 0.2 * if k % 2 == 0 { 1.0 } else { -1.0 });
            draw_circle(q.x, q.y, r * 0.1, Color::new(1.0, 1.0, 0.9, 0.5));
        }
    }
    // wounds (src/hurt.rs)
    if !hidden {
        hurt::draw_wounds(c, s, h, bl * r, bw * r, t);
    }
    if drawn.is_some() && c.eyes_lost > 0 && !hidden {
        hurt::draw_lost_eyes(c, head_pos, h + turn, hs);
    }
    // hurt flash
    if c.hurt_t > 0.0 {
        draw_ellipse(center.x, center.y, bl * r * 1.1, bw * r * 1.1, deg, Color::new(1.0, 0.1, 0.05, 0.45 * c.hurt_t / 0.45));
    }

    if z > 0.9 && !hidden {
        let badge = match c.state {
            State::Hunting | State::Stalking | State::Sneaking | State::LyingInWait | State::TrackingBlood | State::Searching | State::Besieging | State::Investigating | State::Avenging => Some(Color::new(0.9, 0.25, 0.2, 0.9)),
            State::Fleeing | State::Wary => Some(Color::new(1.0, 0.85, 0.2, 0.9)),
            State::Drinking | State::SeekingWater => Some(Color::new(0.3, 0.6, 1.0, 0.9)),
            State::Sleeping => Some(Color::new(0.6, 0.75, 1.0, 0.9)),
            State::Sentry | State::Roused | State::Eyeing => Some(Color::new(1.0, 0.9, 0.4, 0.9)),
            State::Fishing => Some(Color::new(0.4, 0.9, 0.9, 0.9)),
            State::SeekingMate | State::Courting | State::GuardingNest => Some(Color::new(1.0, 0.5, 0.8, 0.9)),
            State::Defending | State::Irate | State::Duelling | State::Warning => Some(Color::new(1.0, 0.55, 0.1, 0.9)),
            State::Vendetta => Some(Color::new(0.95, 0.15, 0.1, 0.95)),
            _ => None,
        };
        if let Some(col) = badge {
            draw_circle(s.x, s.y - r * 1.6 - 4.0, 3.5, col);
        }
    }
    // (what the player picked out stays easy to see)
    drop(fade);
    if marked {
        hurt::draw_mark(c, s.x, s.y - r * 1.6 - 14.0, z, t);
    }
    if selected {
        let pulse = 1.0 + (t * 4.0).sin() * 0.08;
        draw_circle_lines(s.x, s.y, (r * 1.9 + 6.0) * pulse, 2.0, Color::new(1.0, 1.0, 1.0, 0.9));
    }
}

// --------------------------------------------------------------------- HUD

pub const PANEL_W: f32 = 280.0;

pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x + 3.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_rectangle(x, y, w, h, Color::new(0.07, 0.10, 0.09, 0.9));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.85, 0.75, 0.5, 0.35));
}

pub fn text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(s, x, y, size, col);
}

/// Break text into lines no wider than `w` pixels.
/// Its temperament: "Curiosity 7 Sociability 4 Nerve 6".
fn temper_line(c: &Creature) -> String {
    (0..3).map(|k| format!("{} {:.0}", temper::TEMPER_NAMES[k], c.temper[k])).collect::<Vec<_>>().join("  ")
}
const TEMPER_COLOR: Color = Color::new(0.93, 0.78, 0.62, 1.0);

/// Lines about the animals it knows.
const TIE_COLOR: Color = Color::new(0.62, 0.86, 0.72, 1.0);

pub fn wrap_px(s: &str, w: f32, size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split(' ') {
        let trial = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
        if measure_text(&trial, None, size, 1.0).width > w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

fn bar(x: f32, y: f32, w: f32, frac: f32, col: Color, label: &str) {
    draw_rectangle(x, y, w, 9.0, Color::new(1.0, 1.0, 1.0, 0.08));
    draw_rectangle(x, y, w * frac.clamp(0.0, 1.0), 9.0, col);
    text(label, x + w + 6.0, y + 9.0, 16.0, Color::new(0.85, 0.85, 0.8, 1.0));
}

fn button(r: Rect, label: &str, click: Option<Vec2>, out: &mut HudOut) -> bool {
    let m = vec2(mouse_position().0, mouse_position().1);
    let hover = r.contains(m);
    draw_rectangle(r.x, r.y, r.w, r.h, if hover { Color::new(0.35, 0.30, 0.18, 1.0) } else { Color::new(0.20, 0.18, 0.12, 1.0) });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::new(0.9, 0.78, 0.5, 0.6));
    let tm = measure_text(label, None, 16, 1.0);
    text(label, r.x + (r.w - tm.width) * 0.5, r.y + r.h * 0.5 + 5.0, 16.0, Color::new(0.97, 0.9, 0.75, 1.0));
    if let Some(p) = click {
        if r.contains(p) {
            out.consumed = true;
            return true;
        }
    }
    false
}

fn hovered(r: Rect) -> bool {
    r.contains(vec2(mouse_position().0, mouse_position().1))
}

/// Wrap text to lines of at most `width` characters.
fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            if !line.is_empty() && line.len() + 1 + word.len() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

/// A tooltip box next to the mouse, kept on screen.
pub fn draw_tooltip(title: &str, body: &str) {
    let lines = wrap(body, 52);
    let w = 400.0;
    let h = 30.0 + lines.len() as f32 * 17.0;
    let (mx, my) = mouse_position();
    let x = (mx - w - 16.0).max(6.0);
    let y = (my + 14.0).min(screen_height() - h - 6.0);
    draw_rectangle(x + 3.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(x, y, w, h, Color::new(0.12, 0.11, 0.08, 0.97));
    draw_rectangle_lines(x, y, w, h, 1.5, Color::new(0.96, 0.78, 0.40, 0.8));
    text(title, x + 10.0, y + 20.0, 18.0, Color::new(1.0, 0.85, 0.5, 1.0));
    for (i, l) in lines.iter().enumerate() {
        text(l, x + 10.0, y + 38.0 + i as f32 * 17.0, 15.0, Color::new(0.92, 0.9, 0.84, 1.0));
    }
}

/// What each stat does for this particular creature, with its current numbers.
pub fn stat_tip(c: &Creature, k: usize) -> String {
    // index 6 is fearsomeness, which is worked out from its kind, hardiness, strength and growth (not stored)
    let (born, now) = if k < 6 { (c.stats[k], c.stat(k)) } else { (c.fear_born(), c.fear()) };
    let aged_v = if k < 6 { c.aged_stat(k) } else { c.fear_aged() };
    let mut aged = if c.decline() > 0.05 { format!("\nAge has cost it {:.1} point(s) (born {:.0}).", born - aged_v, born) } else { String::new() };
    if aged_v - now > 0.05 {
        aged += &format!("\nWounds and weakness cost it {:.1} more right now (shown in red): {}.", aged_v - now, if c.injury_text().is_empty() { "low health".to_string() } else { c.injury_text() });
    }
    let s = now;
    let body = match k {
        HARD => format!(
            "Toughness. Max health x{:.2} ({:.0} HP). Slows the loss of stats in old age and lengthens life. Adds to fearsomeness. Creatures washed ashore are always hardy (6-10).",
            0.7 + 0.06 * s,
            c.max_health()
        ),
        STR => format!("Bite and shove damage x{:.2} (bite {:.0}). Strong prey hit back harder. Adds to fearsomeness.", 0.6 + 0.08 * s, c.damage()),
        AGI => format!("Top speed x{:.2} ({:.0} at full sprint on level ground).", 0.8 + 0.04 * s, c.def().max_speed * c.speed_mult()),
        INT => format!(
            "Smart choices. {:.0}% chance to stalk prey from downwind, out of sight; picks escape routes that avoid climbs, deep water and the sea and head for cover; prefers healthy grazing.",
            s / 10.0 * 90.0
        ),
        AGG => format!(
            "Bravery and persistence. Decides fight or flight when a predator comes (with size and herd). Chases last {:.0} s. 6+ guards its nest; 8+ attacks predators and tackles armoured prey. Shorter temper.",
            18.0 + 3.0 * s
        ),
        ALE => format!("Sight range {:.0} (x{:.2}); notices stalkers sooner; scent tracking range x{:.2}.", c.vision(), 0.75 + 0.05 * s, 0.7 + 0.06 * s),
        _ => format!(
            "How intimidating it is: {:.1} for its kind by nature (T. rex 9, Psittacosaurus 1.8), up to 20% more or less for its own Hardiness and Strength, less while young or hurt (to 55% near death) = {:.1}. With its weight ({} kg) it makes its might, {:.0}: what others go by when they choose whether to hunt it, stand up to it, or give way at a carcass. Heavy animals also shrug off part of a lighter one's blows.",
            c.def().fearsome,
            c.fear(),
            if c.mass() < 10.0 { format!("{:.1}", c.mass()) } else { format!("{:.0}", c.mass()) },
            c.might()
        ),
    };
    format!("{}{}", body, aged)
}

/// A stat bar: born value (dark brown shows what age took), then red for what wounds and weakness
/// take now, then the stat as it is.
fn stat_bar(x: f32, y: f32, label: &str, base: f32, aged: f32, eff: f32, col: Color) -> bool {
    let hover = hovered(Rect::new(x - 4.0, y - 2.0, 262.0, 15.0));
    if hover {
        draw_rectangle(x - 4.0, y - 2.0, 262.0, 15.0, Color::new(1.0, 1.0, 1.0, 0.07));
    }
    text(label, x, y + 9.0, 15.0, if hover { Color::new(1.0, 0.9, 0.6, 1.0) } else { Color::new(0.8, 0.8, 0.74, 1.0) });
    let bx = x + 92.0;
    let w = 120.0;
    draw_rectangle(bx, y + 1.0, w, 8.0, Color::new(1.0, 1.0, 1.0, 0.08));
    draw_rectangle(bx, y + 1.0, w * (base / 10.0).min(1.0), 8.0, Color::new(0.5, 0.35, 0.3, 0.8)); // lost to age
    draw_rectangle(bx, y + 1.0, w * (aged / 10.0).min(1.0), 8.0, Color::new(0.85, 0.15, 0.12, 0.9)); // lost to wounds
    draw_rectangle(bx, y + 1.0, w * (eff / 10.0).min(1.0), 8.0, col);
    let wounded = aged - eff > 0.05;
    let v = if (base - eff).abs() > 0.05 { format!("{:.1} ({:.0})", eff, base) } else { format!("{:.0}", base) };
    text(&v, bx + w + 6.0, y + 9.0, 15.0, if wounded { Color::new(1.0, 0.5, 0.45, 1.0) } else { Color::new(0.9, 0.9, 0.85, 1.0) });
    hover
}

fn days(age: f32) -> f32 {
    age / DAY_SECONDS
}

/// The phone view's whole interface: a species list that folds away behind a population header,
/// and a button back to the full view. Sized for fingers rather than a mouse.
fn draw_phone_hud(world: &World, view: &mut View, click: Option<Vec2>, ff: Option<(f32, SkipTo)>, out: &mut HudOut) {
    let sw = screen_width();
    let sh = screen_height();
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.72, 0.72, 0.66, 1.0);
    let in_rect = |r: Rect| click.map_or(false, |p| r.contains(p));
    let pad = 8.0;
    // back to the full view, top right, with Reset island under it
    let fb = Rect::new(sw - pad - 106.0, pad, 106.0, 36.0);
    if button(fb, "Full view", click, out) {
        view.phone = false;
    }
    let rb = Rect::new(fb.x, fb.y + fb.h + 6.0, fb.w, 36.0);
    if button(rb, "Reset island", click, out) {
        view.confirm_new = true;
        view.phone_stats = false;
    }
    let nb = Rect::new(fb.x, rb.y + rb.h + 6.0, fb.w, 36.0);
    if view.night_panel {
        draw_rectangle(nb.x - 1.0, nb.y - 1.0, nb.w + 2.0, nb.h + 2.0, Color::new(0.25, 0.7, 0.5, 0.9));
    }
    if button(nb, "Night light", click, out) {
        view.toggle_night_panel();
    }
    let tb = Rect::new(fb.x, nb.y + nb.h + 6.0, fb.w, 36.0);
    if button(tb, "Stories", click, out) {
        out.stories = true;
    }
    // the list sits top left, leaving room for that button
    let w = (sw - pad * 3.0 - fb.w).clamp(170.0, 300.0);
    let head_h = 40.0;
    let row_h = 32.0;
    let open = view.phone_list;
    let h = head_h + if open { SPECIES.len() as f32 * row_h + 6.0 } else { 0.0 };
    panel(pad, pad, w, h);
    // header: the population, with a chevron that shows whether the list is open
    let head = Rect::new(pad, pad, w, head_h);
    text("Population", pad + 12.0, pad + 26.0, 20.0, dim);
    let total = format!("{}", world.creatures.len());
    let tm = measure_text(&total, None, 22, 1.0);
    text(&total, pad + w - 40.0 - tm.width, pad + 27.0, 22.0, cream);
    let c = vec2(pad + w - 20.0, pad + head_h * 0.5);
    if open {
        draw_triangle(c + vec2(-6.0, -3.0), c + vec2(6.0, -3.0), c + vec2(0.0, 4.0), cream);
    } else {
        draw_triangle(c + vec2(-3.0, -6.0), c + vec2(-3.0, 6.0), c + vec2(4.0, 0.0), cream);
    }
    if in_rect(head) {
        view.phone_list = !open;
        view.night_panel = false;
    }
    if open {
        draw_line(pad + 8.0, pad + head_h, pad + w - 8.0, pad + head_h, 1.0, Color::new(0.85, 0.75, 0.5, 0.25));
        let biggest = (0..SPECIES.len()).map(|s| world.count(s)).max().unwrap_or(1).max(1);
        let mut y = pad + head_h + 3.0;
        for (i, d) in SPECIES.iter().enumerate() {
            let n = world.count(i);
            let row = Rect::new(pad + 2.0, y, w - 4.0, row_h);
            // a tap on a species goes to one of them and follows it, folding the list out of the way
            if in_rect(row) {
                out.jump_species = Some(i);
                view.phone_list = false;
                draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
            }
            draw_circle(pad + 18.0, y + 16.0, 7.0, rgb(d.color));
            draw_circle(pad + 21.0, y + 14.0, 2.5, rgb(d.accent));
            text(d.name, pad + 32.0, y + 21.0, 18.0, cream);
            let label = format!("{}", n);
            let m = measure_text(&label, None, 18, 1.0);
            let col = if n < 2 { Color::new(1.0, 0.55, 0.45, 1.0) } else { cream };
            text(&label, pad + w - 12.0 - m.width, y + 21.0, 18.0, col);
            let frac = n as f32 / biggest as f32;
            draw_rectangle(pad + 32.0, y + 28.0, w - 44.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.08));
            draw_rectangle(pad + 32.0, y + 28.0, (w - 44.0) * frac.min(1.0), 2.0, rgb(d.color));
            y += row_h;
        }
    }
    if in_rect(Rect::new(pad, pad, w, h)) || in_rect(fb) || in_rect(rb) {
        out.consumed = true;
    }

    // Bottom row: the time buttons on the left, the stats card's small button on the right
    let row_y = sh - pad - 40.0;
    if let Some((frac, d)) = ff {
        // while skipping ahead, its progress takes the place of the buttons
        let pw = (sw - pad * 2.0).min(360.0);
        let px = (sw - pw) * 0.5;
        panel(px, row_y - 8.0, pw, 48.0);
        text(d.doing(), px + 12.0, row_y + 12.0, 18.0, cream);
        draw_rectangle(px + 12.0, row_y + 22.0, pw - 96.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(px + 12.0, row_y + 22.0, (pw - 96.0) * frac, 10.0, Color::new(0.96, 0.78, 0.40, 1.0));
        if button(Rect::new(px + pw - 72.0, row_y - 3.0, 64.0, 38.0), "Stop", click, out) {
            out.stop_skip = true;
        }
        if in_rect(Rect::new(px, row_y - 8.0, pw, 48.0)) {
            out.consumed = true;
        }
    } else {
        let gap = 5.0;
        let room = (sw - pad * 2.0 - 64.0 - gap * 4.0).min(380.0);
        let mut bx = pad;
        for (k, share) in skips(world.time_of_day()).iter().zip([0.35, 0.25, 0.2, 0.2]) {
            let bw = room * share;
            if button(Rect::new(bx, row_y, bw, 40.0), k.short(), click, out) {
                out.skip = Some(*k);
            }
            bx += bw + gap;
        }
        // the day and the clock, above the buttons
        if !view.phone_stats && !view.night_panel {
            let day = format!("Day {}  {}  {}", world.day(), clock_text(world.time_of_day()), world.season().name());
            let m = measure_text(&day, None, 18, 1.0);
            panel(pad, row_y - 36.0, m.width + 16.0, 28.0);
            text(&day, pad + 8.0, row_y - 16.0, 18.0, cream);
        }
    }
    let sb = Rect::new(sw - pad - 64.0, row_y, 64.0, 40.0);
    if ff.is_none() {
        if view.phone_stats {
            draw_rectangle(sb.x - 1.0, sb.y - 1.0, sb.w + 2.0, sb.h + 2.0, Color::new(0.25, 0.7, 0.5, 0.9));
        }
        if button(sb, "Stats", click, out) {
            view.phone_stats = !view.phone_stats;
            view.night_panel = false;
        }
    }
    if view.phone_stats {
        draw_phone_stats(world, view, click, row_y - 8.0, out);
    }
    if view.night_panel {
        draw_night_panel(world, view, click, row_y - 16.0, out);
    }
}

/// The gap at each end of the Night light slider, so its knob stays inside the area that takes a press.
const NIGHT_KNOB: f32 = 14.0;

/// The Night light panel: a slider for how much light is left at night, with its value and the light on
/// screen now. Hold night shows full night at any hour (the picture only: the island's clock runs on).
/// `bottom` is where the panel's lower edge sits.
fn draw_night_panel(world: &World, view: &mut View, click: Option<Vec2>, bottom: f32, out: &mut HudOut) {
    let sw = screen_width();
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.72, 0.72, 0.66, 1.0);
    let gold = Color::new(0.96, 0.78, 0.40, 1.0);
    let w = (sw - 16.0).min(400.0);
    let h = 154.0;
    let x = (sw - w) * 0.5;
    let y = (bottom - h).max(8.0);
    panel(x, y, w, h);
    if button(Rect::new(x + w - 40.0, y + 6.0, 34.0, 30.0), "x", click, out) {
        view.night_panel = false;
    }

    // one row of buttons: finer steps, holding night, and back to the usual level
    let by = y + h - 44.0;
    let gap = 6.0;
    let small = 44.0;
    let bw = (w - 20.0 - small * 2.0 - gap * 3.0) * 0.5;
    let step = |v: f32, d: f32| ((v * 100.0).round() + d).clamp(0.0, 100.0) / 100.0;
    if button(Rect::new(x + 10.0, by, small, 36.0), "-1", click, out) {
        view.night_light = step(view.night_light, -1.0);
    }
    if button(Rect::new(x + 10.0 + small + gap, by, small, 36.0), "+1", click, out) {
        view.night_light = step(view.night_light, 1.0);
    }
    let hold = Rect::new(x + 10.0 + (small + gap) * 2.0, by, bw, 36.0);
    if view.night_hold {
        draw_rectangle(hold.x - 2.0, hold.y - 2.0, hold.w + 4.0, hold.h + 4.0, Color::new(0.25, 0.7, 0.5, 0.9));
    }
    if button(hold, if view.night_hold { "Holding night" } else { "Hold night" }, click, out) {
        view.night_hold = !view.night_hold;
    }
    if button(Rect::new(hold.x + bw + gap, by, bw, 36.0), &format!("Reset to {:.0}%", NIGHT_LIGHT * 100.0), click, out) {
        view.night_light = NIGHT_LIGHT;
    }

    let title = "Night light";
    text(title, x + 12.0, y + 27.0, 20.0, cream);
    let tm = measure_text(title, None, 20, 1.0);
    text(&format!("{:.0}%", view.night_light * 100.0), x + 24.0 + tm.width, y + 29.0, 28.0, gold);

    // the slider: the whole strip takes a press, so a finger needn't land on the knob
    let strip = Rect::new(x + 6.0, y + 38.0, w - 12.0, 40.0);
    view.night_slider = Some(strip);
    let (x0, x1, cy) = (strip.x + NIGHT_KNOB, strip.x + strip.w - NIGHT_KNOB, strip.y + strip.h * 0.5);
    let kx = x0 + (x1 - x0) * view.night_light;
    draw_rectangle(x0, cy - 4.0, x1 - x0, 8.0, Color::new(1.0, 1.0, 1.0, 0.14));
    draw_rectangle(x0, cy - 4.0, kx - x0, 8.0, gold);
    let usual = x0 + (x1 - x0) * NIGHT_LIGHT;
    draw_line(usual, cy - 10.0, usual, cy + 10.0, 1.5, dim);
    draw_circle(kx, cy, if view.night_drag { 13.0 } else { 11.0 }, cream);
    draw_circle_lines(kx, cy, if view.night_drag { 13.0 } else { 11.0 }, 1.5, Color::new(0.0, 0.0, 0.0, 0.6));

    let tod = world.time_of_day();
    let when = if view.night_hold {
        "night held"
    } else if night_depth(tod) >= 1.0 {
        "night"
    } else if night_depth(tod) > 0.0 {
        if tod < 0.8 { "dusk" } else { "dawn" }
    } else {
        "day"
    };
    text(&format!("On screen now: {:.0}% light   {} ({})", view.light_now(tod) * 100.0, clock_text(tod), when), x + 12.0, y + 96.0, 16.0, dim);

    if click.map_or(false, |p| Rect::new(x, y, w, h).contains(p)) {
        out.consumed = true;
    }
}

/// The phone view's stats card for the selected creature: condition, what it is doing, its six
/// stats and any injuries, in a card that sits just above the bottom row and closes with its x.
fn draw_phone_stats(world: &World, view: &mut View, click: Option<Vec2>, bottom: f32, out: &mut HudOut) {
    let sw = screen_width();
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.72, 0.72, 0.66, 1.0);
    let warn = Color::new(1.0, 0.6, 0.5, 1.0);
    let in_rect = |r: Rect| click.map_or(false, |p| r.contains(p));
    let pad = 8.0;
    let w = (sw - pad * 2.0).min(360.0);
    let x = pad;
    let Some(c) = view.selected.and_then(|id| world.get(id)) else {
        let h = 52.0;
        let y = bottom - h;
        panel(x, y, w, h);
        text("Tap a dinosaur to see its stats", x + 12.0, y + 32.0, 17.0, dim);
        if button(Rect::new(x + w - 38.0, y + 10.0, 32.0, 32.0), "x", click, out) {
            view.phone_stats = false;
        }
        if in_rect(Rect::new(x, y, w, h)) {
            out.consumed = true;
        }
        return;
    };
    let d = c.def();
    let mut tags = format!("{} {}", if c.male { "Male" } else { "Female" }, if c.growth() < 1.0 { "juvenile" } else if c.is_elder() { "elder" } else { "adult" });
    if c.generation > 0 {
        tags += &format!(", gen {}", c.generation);
    }
    if c.bleed_t > 0.0 {
        tags += ", BLEEDING";
    }
    if c.fracture_t > 0.0 {
        tags += ", fractured";
    }
    let tag_lines = wrap_px(&tags, w - 24.0, 14);
    let mut extra: Vec<(String, Color)> = Vec::new();
    // (how it came by them too: Jon, 2 Jan 2027)
    extra.extend(c.injury_lines().iter().flat_map(|l| wrap_px(l, w - 24.0, 14)).take(6).map(|l| (l, warn)));
    let k = c.total_kills();
    if k > 0 {
        extra.extend(wrap_px(&format!("Kills {}: {}", k, c.kill_list()), w - 24.0, 14).into_iter().take(1).map(|l| (l, Color::new(1.0, 0.75, 0.6, 1.0))));
    }
    extra.push((temper_line(c), TEMPER_COLOR));
    extra.push((format!("By nature: {}{}", c.temper_words(), if world.spy.is_some() && c.spiteful() { ", spiteful" } else { "" }), dim));
    extra.push((sleep::habit(c.sp).describe().to_string(), dim));
    for l in world.ties_text(c).into_iter().take(3) {
        extra.extend(wrap_px(&l, w - 24.0, 14).into_iter().take(1).map(|l| (l, TIE_COLOR)));
    }
    let mut why = wrap_px(&world.thought(c), w - 24.0, 14);
    why.retain(|l| !l.is_empty());
    let why = &why[..why.len().min(2)];
    let h = 40.0 + why.len() as f32 * 16.0 + tag_lines.len() as f32 * 16.0 + 6.0 * 16.0 + 46.0 + 3.0 * 22.0 + extra.len() as f32 * 16.0 + 10.0 + 44.0;
    let y = bottom - h;
    panel(x, y, w, h);
    if in_rect(Rect::new(x, y, w, h)) {
        out.consumed = true;
    }
    draw_circle(x + 18.0, y + 20.0, 9.0, vary(rgb(d.color), c.look.hue, c.look.light));
    let star = if world.is_bookmarked(c.id) { "* " } else { "" };
    text(&format!("{}{}", star, world.name_of(c.id, c.sp)), x + 34.0, y + 26.0, 20.0, Color::new(1.0, 0.88, 0.55, 1.0));
    if button(Rect::new(x + w - 38.0, y + 6.0, 32.0, 30.0), "x", click, out) {
        view.phone_stats = false;
    }
    let mut yy = y + 40.0;
    for l in &tag_lines {
        text(l, x + 12.0, yy + 6.0, 14.0, dim);
        yy += 16.0;
    }
    yy += 2.0;
    let bw = (w * 0.42).min(150.0);
    bar(x + 12.0, yy, bw, c.health / c.max_health(), Color::new(0.85, 0.3, 0.28, 1.0), &format!("Health {:.0}/{:.0}", c.health, c.max_health()));
    yy += 16.0;
    bar(x + 12.0, yy, bw, c.hunger / 100.0, Color::new(0.9, 0.7, 0.25, 1.0), &format!("Hunger {:.0}", c.hunger));
    yy += 16.0;
    bar(x + 12.0, yy, bw, c.thirst / 100.0, Color::new(0.3, 0.6, 0.95, 1.0), &format!("Thirst {:.0}", c.thirst));
    yy += 16.0;
    bar(x + 12.0, yy, bw, c.fatigue / 100.0, Color::new(0.65, 0.5, 0.95, 1.0), &format!("Fatigue {:.0}", c.fatigue));
    yy += 16.0;
    bar(x + 12.0, yy, bw, c.sleep_need / 100.0, Color::new(0.72, 0.76, 0.88, 1.0), &format!("Sleep need {:.0}", c.sleep_need));
    yy += 16.0;
    bar(x + 12.0, yy, bw, c.panic / 100.0, Color::new(0.95, 0.95, 0.4, 1.0), &format!("Panic {:.0}", c.panic));
    yy += 30.0;
    let doing = if c.stumble_t > 0.0 { format!("{} (stumbling)", c.state.name()) } else if c.panic > 75.0 { format!("{} (panicking)", c.state.name()) } else { c.state.name().to_string() };
    text(&format!("Doing: {}", doing), x + 12.0, yy, 17.0, Color::new(0.98, 0.85, 0.55, 1.0));
    yy += 16.0;
    for l in why {
        text(l, x + 12.0, yy, 14.0, cream);
        yy += 16.0;
    }
    text(&format!("Age {:.1} days ({:.0}% of its life)", days(c.age), c.life_frac() * 100.0), x + 12.0, yy, 14.0, dim);
    yy += 8.0;
    // the six stats, two to a row, each with its value and a small bar out of 10
    let cols = [
        Color::new(0.75, 0.45, 0.35, 1.0),
        Color::new(0.85, 0.35, 0.30, 1.0),
        Color::new(0.45, 0.75, 0.45, 1.0),
        Color::new(0.45, 0.6, 0.95, 1.0),
        Color::new(0.95, 0.55, 0.25, 1.0),
        Color::new(0.85, 0.8, 0.35, 1.0),
    ];
    let cw = (w - 24.0) / 2.0;
    for k in 0..6 {
        let cx = x + 12.0 + (k % 2) as f32 * cw;
        let cy = yy + (k / 2) as f32 * 22.0;
        text(STAT_NAMES[k], cx, cy + 14.0, 14.0, Color::new(0.8, 0.8, 0.74, 1.0));
        let v = format!("{:.1}", c.stat(k));
        let m = measure_text(&v, None, 14, 1.0);
        text(&v, cx + cw - 12.0 - m.width, cy + 14.0, 14.0, cream);
        draw_rectangle(cx, cy + 17.0, cw - 12.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.08));
        draw_rectangle(cx, cy + 17.0, (cw - 12.0) * (c.stat(k) / 10.0).clamp(0.0, 1.0), 2.0, cols[k]);
    }
    yy += 3.0 * 22.0;
    for (line, col) in &extra {
        yy += 16.0;
        text(line, x + 12.0, yy, 14.0, *col);
    }
    if button(Rect::new(x + 12.0, y + h - 44.0, w - 24.0, 36.0), "Life story", click, out) {
        out.life = Some(c.id);
    }
}

pub fn draw_hud(world: &World, art: &Art, cam: &Cam, view: &mut View, speed_label: &str, paused: bool, ff: Option<(f32, SkipTo)>, click: Option<Vec2>, fc: &ForecastView) -> HudOut {
    // while the new-island warning is up, it alone takes taps and clicks
    let modal = view.confirm_new;
    view.night_slider = None; // (set again if the Night light panel is drawn)
    // (the storyteller's notice lies on top, so a tap on it goes no further)
    let mut told = HudOut::default();
    let on_notice = stories_ui::notice_click(view, click, &mut told);
    let mut out = draw_hud_panels(world, art, cam, view, speed_label, paused, ff, if modal || on_notice { None } else { click }, fc);
    if on_notice {
        out.consumed = true;
        out.go = told.go;
        out.hush = told.hush;
    }
    stories_ui::draw_notice(view);
    if view.confirm_new {
        draw_confirm_new(view, if modal { click } else { None }, &mut out);
    }
    out
}

/// The warning before the island is replaced by a new one: everything on it, and its history, is
/// lost unless it was saved. F5 or Enter (or the button) goes ahead; Esc (or Cancel) keeps the island.
fn draw_confirm_new(view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let sw = screen_width();
    let sh = screen_height();
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.45));
    let w = (sw - 24.0).min(400.0);
    let body = if view.phone {
        "This island, its dinosaurs and its history will be lost for good."
    } else {
        "This island, its dinosaurs and its history will be lost for good. To keep it, press Cancel and save with F6 first."
    };
    let lines = wrap_px(body, w - 32.0, 17);
    let h = 56.0 + lines.len() as f32 * 21.0 + 64.0;
    let x = (sw - w) * 0.5;
    let y = ((sh - h) * 0.5).max(8.0);
    panel(x, y, w, h);
    draw_rectangle_lines(x, y, w, h, 2.0, Color::new(1.0, 0.55, 0.4, 0.8));
    text("Start a new island?", x + 16.0, y + 34.0, 24.0, Color::new(1.0, 0.7, 0.5, 1.0));
    let mut ty = y + 62.0;
    for l in &lines {
        text(l, x + 16.0, ty, 17.0, cream);
        ty += 21.0;
    }
    let bw = ((w - 16.0 * 2.0 - 10.0) * 0.5).min(170.0);
    let by = y + h - 56.0;
    let (yes, no) = if view.phone { ("New island", "Cancel") } else { ("New island [F5]", "Cancel [Esc]") };
    let cancel = Rect::new(x + w - 16.0 - bw, by, bw, 40.0);
    let go = Rect::new(cancel.x - 10.0 - bw, by, bw, 40.0);
    if button(go, yes, click, out) {
        out.new_island = true;
        view.confirm_new = false;
    }
    if button(cancel, no, click, out) {
        view.confirm_new = false;
    }
    // a tap anywhere else does nothing to the island underneath
    if click.is_some() {
        out.consumed = true;
    }
}

fn draw_hud_panels(world: &World, art: &Art, cam: &Cam, view: &mut View, speed_label: &str, paused: bool, ff: Option<(f32, SkipTo)>, click: Option<Vec2>, fc: &ForecastView) -> HudOut {
    let mut out = HudOut::default();
    let mut tooltip: Option<(String, String)> = None;
    let sw = screen_width();
    let sh = screen_height();
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.72, 0.72, 0.66, 1.0);
    let in_rect = |r: Rect| click.map_or(false, |p| r.contains(p));

    if view.phone {
        if view.window == Window::Life {
            stories_ui::draw_life(world, view, click, &mut out);
        } else if view.window == Window::Stories {
            stories_ui::draw_stories(world, view, click, &mut out);
        } else if !view.ui_all_hidden {
            draw_phone_hud(world, view, click, ff, &mut out);
        }
        return out;
    }

    // Hidden interface: nothing but a brief reminder of how to bring it back
    if view.ui_all_hidden {
        let since = get_time() - view.ui_hint_at;
        if since < 4.0 {
            let a = (1.0 - ((since - 3.0).max(0.0)) as f32).clamp(0.0, 1.0);
            text("Interface hidden - press I to show it", 12.0, sh - 12.0, 16.0, Color::new(0.95, 0.91, 0.80, 0.8 * a));
        }
    }
    // (with the top bar hidden, the panels below move up to the top of the screen)
    let top = if view.ui_shows(0) { 44.0 } else { 10.0 };

    // Top bar
    if view.ui_shows(0) {
    panel(0.0, 0.0, sw, 34.0);
    text("ISLA MESOZOICA", 12.0, 23.0, 24.0, Color::new(0.96, 0.78, 0.40, 1.0));
    let clock = clock_text(world.time_of_day());
    let info = format!(
        "Day {}   {}   {}   {}   Population {}",
        world.day(),
        world.season().name(),
        world.weather.name(),
        clock,
        world.creatures.len() - world.muster.ids.iter().filter(|&&id| world.get(id).is_some()).count()
    );
    text(&info, 210.0, 22.0, 20.0, cream);
    // wind arrow
    let m = measure_text(&info, None, 20, 1.0);
    let wx0 = 225.0 + m.width;
    text("Wind", wx0, 22.0, 18.0, dim);
    let (wx, wy) = world.wind_dir();
    let c0 = vec2(wx0 + 52.0, 16.0);
    let tip = c0 + vec2(wx, wy) * 10.0;
    let tail = c0 - vec2(wx, wy) * 10.0;
    draw_line(tail.x, tail.y, tip.x, tip.y, 2.0, cream);
    draw_triangle(tip + vec2(wx, wy) * 4.0, tip + vec2(-wy, wx) * 4.0, tip - vec2(-wy, wx) * 4.0, cream);
    let sp = if paused { "PAUSED".to_string() } else { speed_label.to_string() };
    let m = measure_text(&sp, None, 20, 1.0);
    text(&sp, sw - m.width - 14.0, 22.0, 20.0, if paused { Color::new(1.0, 0.6, 0.4, 1.0) } else { cream });
    // the Interface menu's button, left of the speed
    let ub = Rect::new(sw - m.width - 14.0 - 124.0, 5.0, 112.0, 24.0);
    if button(ub, "Interface [O]", click, &mut out) {
        view.ui_menu = !view.ui_menu;
    }
    // and left of that, the switch to the phone view
    if button(Rect::new(ub.x - 112.0, 5.0, 104.0, 24.0), "Phone view", click, &mut out) {
        view.phone = true;
        view.phone_list = false;
        view.ui_menu = false;
        view.window = Window::None;
    }
    if in_rect(Rect::new(0.0, 0.0, sw, 34.0)) {
        out.consumed = true;
    }
    view.hud_drawn[0] = true;
    }

    // Species census
    let px = sw - PANEL_W - 10.0;
    let mut y = top;
    let census = view.ui_shows(1);
    // with a creature selected the census shrinks to make room for its panel
    let compact = view.selected.and_then(|id| world.get(id)).is_some();
    // (rows packed closer as the species list grows: with a creature selected they share the height with
    // its panel, about 470 tall; otherwise they fill the height down to the key help bar)
    let n_sp = SPECIES.len() as f32;
    // (wave 3: with 19 species and a creature selected, the rows would be squeezed under 16 px on most
    // screens, so the compact census goes to two columns of short names instead)
    let room = (sh - top - 34.0 - 8.0 - 510.0 - 40.0) / n_sp;
    let two_col = compact && room < 16.0;
    let rows = if two_col { (SPECIES.len() + 1) / 2 } else { SPECIES.len() };
    let row_h = if two_col { 20.0 } else if compact { room.clamp(16.0, 21.0) } else { ((sh - top - 34.0 - 50.0) / n_sp).clamp(21.0, 34.0) };
    let ph = if census { 34.0 + rows as f32 * row_h } else { -8.0 };
    if census {
    panel(px, y, PANEL_W, ph);
    text("Species census", px + 12.0, y + 22.0, 20.0, cream);
    y += 30.0;
    let y_list = y;
    for (i, d) in SPECIES.iter().enumerate() {
        let n = world.count(i);
        if two_col {
            // a short name and the count in each half of the panel
            let col = i / rows;
            let cx = px + 4.0 + col as f32 * (PANEL_W - 8.0) * 0.5;
            let cy = y_list + (i % rows) as f32 * row_h;
            let cw = (PANEL_W - 8.0) * 0.5;
            let row = Rect::new(cx, cy, cw - 4.0, row_h - 2.0);
            if row.contains(vec2(mouse_position().0, mouse_position().1)) {
                draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.06));
            }
            if in_rect(row) {
                out.consumed = true;
                out.jump_species = Some(i);
            }
            draw_circle(cx + 12.0, cy + 9.0, 6.0, rgb(d.color));
            draw_circle(cx + 15.0, cy + 7.0, 2.5, rgb(d.accent));
            text(SHORT[i], cx + 24.0, cy + 14.0, 16.0, cream);
            let label = format!("{}", n);
            let m = measure_text(&label, None, 16, 1.0);
            let lc = if n < 2 { Color::new(1.0, 0.55, 0.45, 1.0) } else { cream };
            text(&label, cx + cw - m.width - 10.0, cy + 14.0, 16.0, lc);
            continue;
        }
        let row = Rect::new(px + 4.0, y, PANEL_W - 8.0, row_h - 2.0);
        if row.contains(vec2(mouse_position().0, mouse_position().1)) {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.06));
        }
        if in_rect(row) {
            out.consumed = true;
            out.jump_species = Some(i);
        }
        draw_circle(px + 22.0, y + if compact { 9.0 } else { 15.0 }, if compact { 7.0 } else { 9.0 }, rgb(d.color));
        draw_circle(px + 26.0, y + if compact { 7.0 } else { 13.0 }, 3.0, rgb(d.accent));
        text(d.name, px + 40.0, y + 14.0, 18.0, cream);
        if !compact && row_h >= 30.0 {
            text(d.role, px + 40.0, y + 28.0, 14.0, dim);
        }
        // no population caps: show the count; the bar compares with the most numerous species
        let label = format!("{}", n);
        let m = measure_text(&label, None, 18, 1.0);
        let col = if n < 2 { Color::new(1.0, 0.55, 0.45, 1.0) } else { cream };
        text(&label, px + PANEL_W - m.width - 12.0, y + 14.0, 18.0, col);
        let biggest = (0..SPECIES.len()).map(|s| world.count(s)).max().unwrap_or(1).max(1);
        let frac = n as f32 / biggest as f32;
        draw_rectangle(px + PANEL_W - 82.0, y + 18.0, 70.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(px + PANEL_W - 82.0, y + 18.0, 70.0 * frac.min(1.0), 3.0, rgb(d.color));
        y += row_h;
    }
    if in_rect(Rect::new(px, top, PANEL_W, ph)) {
        out.consumed = true;
    }
    view.hud_drawn[1] = true;
    }

    // Selected creature panel
    if let Some(c) = view.selected.and_then(|id| world.get(id)).filter(|_| view.ui_shows(2)) {
        let d = c.def();
        // experience: kills, injuries, fears and remembered places, wrapped to the panel
        let mut extra: Vec<(String, Color)> = Vec::new();
        let warn = Color::new(1.0, 0.6, 0.5, 1.0);
        // kill record for every animal: what it has killed, and the hunters it has driven off
        {
            let k = c.total_kills();
            let mut s = if k == 0 { "Kills: none yet".to_string() } else { format!("Kills {}: {}", k, c.kill_list()) };
            if c.drove_off > 0 {
                s.push_str(&format!("; drove off {} hunter{}", c.drove_off, if c.drove_off == 1 { "" } else { "s" }));
            }
            extra.extend(wrap_px(&s, PANEL_W - 24.0, 14).into_iter().take(2).map(|l| (l, Color::new(1.0, 0.75, 0.6, 1.0))));
        }
        // (how it came by them too: Jon, 2 Jan 2027)
        extra.extend(c.injury_lines().iter().flat_map(|l| wrap_px(l, PANEL_W - 24.0, 14)).take(6).map(|l| (l, warn)));
        let fear = c.phobia_text();
        if !fear.is_empty() {
            extra.push((format!("Phobia of {}", fear), Color::new(0.9, 0.7, 1.0, 1.0)));
        }
        let places: Vec<String> = c.spots.iter().filter(|s| s.uses > 0).map(|s| format!("{} (x{})", SPOT_NAMES[s.kind as usize], s.uses)).collect();
        if !places.is_empty() {
            extra.extend(wrap_px(&format!("Knows a {}", places.join(", ")), PANEL_W - 24.0, 14).into_iter().take(2).map(|l| (l, dim)));
        }
        extra.insert(0, (temper_line(c), TEMPER_COLOR));
        extra.insert(1, (format!("By nature: {}{}", c.temper_words(), if world.spy.is_some() && c.spiteful() { ", spiteful" } else { "" }), dim));
        extra.insert(2, (sleep::habit(c.sp).describe().to_string(), dim));
        for l in world.ties_text(c) {
            extra.extend(wrap_px(&l, PANEL_W - 24.0, 14).into_iter().take(1).map(|l| (l, TIE_COLOR)));
        }
        let mut why = wrap_px(&world.thought(c), PANEL_W - 24.0, 15);
        why.retain(|l| !l.is_empty());
        let why = &why[..why.len().min(2)];
        let h = 482.0 + (extra.len() + why.len()) as f32 * 16.0;
        let y0 = (top + ph + 8.0).min(sh - h - if view.ui_shows(6) { 34.0 } else { 6.0 });
        panel(px, y0, PANEL_W, h);
        if in_rect(Rect::new(px, y0, PANEL_W, h)) {
            out.consumed = true;
        }
        draw_circle(px + 20.0, y0 + 20.0, 10.0, vary(rgb(d.color), c.look.hue, c.look.light));
        let star = if world.is_bookmarked(c.id) { "* " } else { "" };
        text(&format!("{}{}", star, world.name_of(c.id, c.sp)), px + 36.0, y0 + 26.0, 20.0, Color::new(1.0, 0.88, 0.55, 1.0));
        let mut tags = format!("{} {} {}", if c.male { "Male" } else { "Female" }, d.name, if c.growth() < 1.0 { "juvenile" } else if c.is_elder() { "ELDER" } else { "adult" });
        if c.generation > 0 {
            tags += &format!(", gen {}", c.generation);
        }
        if c.washed {
            tags += ", washed ashore";
        }
        if c.bleed_t > 0.0 {
            tags += ", BLEEDING";
        }
        if c.fracture_t > 0.0 {
            tags += ", fractured";
        }
        text(&tags, px + 12.0, y0 + 44.0, 15.0, dim);
        let mut yy = y0 + 54.0;
        bar(px + 12.0, yy, 140.0, c.health / c.max_health(), Color::new(0.85, 0.3, 0.28, 1.0), &format!("Health {:.0}/{:.0}", c.health, c.max_health()));
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.hunger / 100.0, Color::new(0.9, 0.7, 0.25, 1.0), &format!("Hunger {:.0}", c.hunger));
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.thirst / 100.0, Color::new(0.3, 0.6, 0.95, 1.0), &format!("Thirst {:.0}", c.thirst));
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.fatigue / 100.0, Color::new(0.65, 0.5, 0.95, 1.0), &format!("Fatigue {:.0}", c.fatigue));
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.sleep_need / 100.0, Color::new(0.72, 0.76, 0.88, 1.0), &format!("Sleep need {:.0}", c.sleep_need));
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.irate / 10.0, Color::new(1.0, 0.5, 0.15, 1.0), "Temper");
        yy += 16.0;
        bar(px + 12.0, yy, 140.0, c.panic / 100.0, Color::new(0.95, 0.95, 0.4, 1.0), &format!("Panic {:.0}{}", c.panic, if c.stumble_t > 0.0 { " - stumbling!" } else { "" }));
        yy += 18.0;
        let cols = [
            Color::new(0.75, 0.45, 0.35, 1.0),
            Color::new(0.85, 0.35, 0.30, 1.0),
            Color::new(0.45, 0.75, 0.45, 1.0),
            Color::new(0.45, 0.6, 0.95, 1.0),
            Color::new(0.95, 0.55, 0.25, 1.0),
            Color::new(0.85, 0.8, 0.35, 1.0),
        ];
        for k in 0..6 {
            if stat_bar(px + 12.0, yy, STAT_NAMES[k], c.stats[k], c.aged_stat(k), c.stat(k), cols[k]) {
                tooltip = Some((STAT_NAMES[k].to_string(), stat_tip(c, k)));
            }
            yy += 15.0;
        }
        let base_fear = c.fear_born();
        let aged_fear = c.fear_aged();
        if stat_bar(px + 12.0, yy, "Fearsomeness", base_fear, aged_fear, c.fear(), Color::new(0.75, 0.3, 0.55, 1.0)) {
            tooltip = Some(("Fearsomeness".to_string(), stat_tip(c, 6)));
        }
        yy += 15.0;
        // calorie need and fight-or-flight, each with a tooltip
        let cal = c.calorie_mult();
        let row = Rect::new(px + 8.0, yy - 2.0, 262.0, 15.0);
        text(&format!("Calories x{:.2}  ({:.2} hunger/s at rest)", cal, d.hunger_burn * cal), px + 12.0, yy + 9.0, 15.0, if hovered(row) { Color::new(1.0, 0.9, 0.6, 1.0) } else { dim });
        if hovered(row) {
            tooltip = Some((
                "Calorie need".to_string(),
                format!(
                    "Big bodies burn more food and small ones less: (body radius / 14)^1.5 above radius 14, ^0.3 below. This one needs x{:.2} its species' listed hunger burn, more when moving, uphill or swimming. Adult Brachiosaurus need about 2x, T. rex about 1.7x, Psittacosaurus about 0.8x.",
                    cal
                ),
            ));
        }
        yy += 15.0;
        let herd = c.group.and_then(|g| world.groups.iter().find(|x| x.id == g)).map_or(1, |g| g.count);
        let brave = c.sp == ANKY || (c.sp == BRACH && c.growth() > 0.8) || (c.nest.is_some() && c.stat(AGG) >= 6.0);
        let vs_rex = nerve(c, typical_might(TREX), 1, herd, brave);
        let vs_pack = nerve(c, typical_might(DEINO), 4, herd, brave);
        let row = Rect::new(px + 8.0, yy - 2.0, 262.0, 15.0);
        text(&format!("Stance: {} vs T. rex, {} vs raptors", vs_rex.describe(), vs_pack.describe()), px + 12.0, yy + 9.0, 14.0, if hovered(row) { Color::new(1.0, 0.9, 0.6, 1.0) } else { dim });
        if hovered(row) {
            tooltip = Some((
                "Fight or flight".to_string(),
                format!(
                    "When a predator comes, each animal decides: courage = Aggression/10 x (0.5 + odds) + 0.03 per herd-mate (up to 8){}. Odds compare its own might (fearsomeness and weight) with the predator's (and the pack's size). Under 1 it flees with the herd; otherwise it stands its ground and closes ranks, and with Aggression 8+ it charges and strikes the predator. Here: Aggression {:.1}, herd of {}.",
                    if brave { " + 0.5 (armoured, giant or guarding a nest)" } else { "" },
                    c.stat(AGG),
                    herd
                ),
            ));
        }
        yy += 24.0;
        let doing = if c.stumble_t > 0.0 { format!("{} (stumbling)", c.state.name()) } else if c.panic > 75.0 { format!("{} (panicking)", c.state.name()) } else { c.state.name().to_string() };
        text(&format!("Doing: {}", doing), px + 12.0, yy, 18.0, Color::new(0.98, 0.85, 0.55, 1.0));
        yy += 18.0;
        for l in why {
            text(l, px + 12.0, yy, 15.0, cream);
            yy += 16.0;
        }
        text(&format!("Age {:.1} days ({:.0}% of a {:.1}-day life)", days(c.age), c.life_frac() * 100.0, days(d.lifespan_s())), px + 12.0, yy, 15.0, dim);
        yy += 17.0;
        let indoors = world.nav.as_ref().and_then(|n| n.place_name(c.x, c.y));
        let biome = indoors.as_deref().unwrap_or(world.terrain.biome_at(c.x, c.y).name());
        let ground = if c.depth > 0.02 { format!("{} - water depth {:.0}%", biome, c.depth * 100.0) } else { format!("{}  altitude {:.0} m", biome, world.terrain.height_at(c.x, c.y) * 0.1) };
        text(&format!("Ground: {}", ground), px + 12.0, yy, 15.0, dim);
        yy += 17.0;
        let slope = (c.grade * 100.0).round();
        let slope_txt = if c.speed_now < 2.0 {
            "standing".to_string()
        } else if slope > 1.0 {
            format!("uphill {:.0}% (slower, x{:.2} effort)", slope, c.effort)
        } else if slope < -1.0 {
            format!("downhill {:.0}%", -slope)
        } else {
            "level ground".to_string()
        };
        text(&format!("Slope: {}", slope_txt), px + 12.0, yy, 15.0, if slope > 1.0 { Color::new(1.0, 0.7, 0.45, 1.0) } else { dim });
        yy += 17.0;
        text(&format!("Speed {:.0}/{:.0}  Sight {:.0}  Bite {:.0}", c.speed_now, d.max_speed * c.speed_mult(), c.vision(), c.damage()), px + 12.0, yy, 15.0, dim);
        yy += 17.0;
        let grp = if d.solitary {
            "Solitary".to_string()
        } else {
            c.group.and_then(|g| world.groups.iter().find(|x| x.id == g)).map(|g| format!("Group of {}", g.count)).unwrap_or("No group".into())
        };
        text(&format!("{}   Personal space {:.0}", grp, c.personal_space()), px + 12.0, yy, 15.0, dim);
        for (line, col) in &extra {
            yy += 16.0;
            text(line, px + 12.0, yy, 14.0, *col);
        }
        yy += 10.0;
        let bw = (PANEL_W - 32.0) / 3.0;
        if button(Rect::new(px + 8.0, yy, bw, 24.0), "Name [E]", click, &mut out) {
            out.rename = true;
        }
        let bm = if world.is_bookmarked(c.id) { "Unmark [B]" } else { "Bookmark [B]" };
        if button(Rect::new(px + 16.0 + bw, yy, bw, 24.0), bm, click, &mut out) {
            out.bookmark = true;
        }
        if button(Rect::new(px + 24.0 + bw * 2.0, yy, bw, 24.0), "Save [K]", click, &mut out) {
            out.save = true;
        }
        if button(Rect::new(px + 8.0, yy + 28.0, PANEL_W - 16.0, 24.0), "Life story [Z]", click, &mut out) {
            out.life = Some(c.id);
        }
        view.hud_drawn[2] = true;
    }

    // Event log
    let lx = 10.0;
    let ly = top;
    let events = view.ui_shows(3);
    // as wide as the row of buttons below it (narrower only on a small screen, so it never runs under
    // the census panel); a message too long even for that wraps onto an indented second line
    let log_w = (screen_width() - PANEL_W - 40.0).clamp(400.0, 742.0);
    // (the font is fixed-width, so wrapping goes by character count: measuring every message each frame
    // made the font cache grow mid-frame, which the browser reports as drawing with a deleted texture)
    let char_w = measure_text("M", None, 15, 1.0).width.max(1.0);
    let mut lines: Vec<(String, f32, Color)> = Vec::new();
    for e in world.log.iter().take(7) {
        let day = format!("D{}  ", e.day);
        let indent = day.chars().count() as f32 * char_w;
        let room = ((log_w - 22.0 - indent) / char_w).max(10.0) as usize;
        for (n, line) in wrap(&e.text, room).into_iter().enumerate() {
            if n == 0 {
                lines.push((format!("{}{}", day, line), 0.0, rgb(e.color)));
            } else {
                lines.push((line, indent, rgb(e.color)));
            }
        }
        if lines.len() >= 10 {
            break;
        }
    }
    lines.truncate(10);
    if events {
        panel(lx, ly, log_w, 26.0 + lines.len() as f32 * 18.0);
        text("Island events", lx + 10.0, ly + 19.0, 18.0, cream);
        for (k, (s, indent, col)) in lines.iter().enumerate() {
            text(s, lx + 10.0 + indent, ly + 38.0 + k as f32 * 18.0, 15.0, *col);
        }
        if in_rect(Rect::new(lx, ly, log_w, 26.0 + lines.len() as f32 * 18.0)) {
            out.consumed = true;
        }
    }

    // Window launchers
    let bx = lx;
    let by = if events { ly + 32.0 + lines.len() as f32 * 18.0 } else { ly };
    if view.ui_shows(4) {
    if button(Rect::new(bx, by, 128.0, 24.0), "Elders [H]", click, &mut out) {
        out.open = Some(Window::Elders);
    }
    if button(Rect::new(bx + 136.0, by, 128.0, 24.0), "Bookmarks [L]", click, &mut out) {
        out.open = Some(Window::Bookmarks);
    }
    if button(Rect::new(bx + 272.0, by, 128.0, 24.0), "Forecast [G]", click, &mut out) {
        out.open = Some(Window::Forecast);
    }
    // Overlay toggles (like the original's Overlays panel)
    if button(Rect::new(bx + 408.0, by, 128.0, 24.0), "History [J]", click, &mut out) {
        out.open = Some(Window::History);
    }
    if button(Rect::new(bx + 544.0, by, 96.0, 24.0), "Save [F6]", click, &mut out) {
        out.save_game = true;
    }
    if button(Rect::new(bx + 646.0, by, 96.0, 24.0), "Load [F9]", click, &mut out) {
        out.load_game = true;
    }
    let oy = by + 30.0;
    text("Overlays", bx, oy + 16.0, 16.0, dim);
    let toggles = [("Resources [V]", view.show_resources), ("Scent [T]", view.show_scent), ("Herds [Y]", view.show_herds), ("Territory [U]", view.show_territories)];
    let mut ox = bx + 80.0;
    for (k, (label, on)) in toggles.iter().enumerate() {
        let w = measure_text(label, None, 16, 1.0).width + 14.0;
        let r = Rect::new(ox, oy, w, 22.0);
        if *on {
            draw_rectangle(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, Color::new(0.25, 0.7, 0.5, 0.9));
        }
        if button(r, label, click, &mut out) {
            out.toggle = Some(k as u8);
        }
        ox += w + 6.0;
    }
    let r = Rect::new(ox + 8.0, oy, 118.0, 22.0);
    if view.night_panel {
        draw_rectangle(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, Color::new(0.25, 0.7, 0.5, 0.9));
    }
    if button(r, "Night light [Q]", click, &mut out) {
        view.toggle_night_panel();
    }
    if button(Rect::new(ox + 134.0, oy, 100.0, 22.0), "Stories [C]", click, &mut out) {
        out.stories = true;
    }
    let ty = oy + 28.0;
    text("Time", bx, ty + 16.0, 16.0, dim);
    let mut tx = bx + 80.0;
    for (k, key) in skips(world.time_of_day()).iter().zip(["N", "M", ",", "."]) {
        let label = format!("{} [{}]", k.label(), key);
        // (the first button is as wide for daytime as for nighttime, so the others stay put)
        let widest = if key == "N" { "To nighttime [N]" } else { label.as_str() };
        let w = measure_text(widest, None, 16, 1.0).width + 14.0;
        if button(Rect::new(tx, ty, w, 22.0), &label, click, &mut out) {
            out.skip = Some(*k);
        }
        tx += w + 6.0;
    }
    // a run that ended here left its recording behind
    if crate::track::kept() && button(Rect::new(tx + 8.0, ty, 200.0, 22.0), "Save the play recording", click, &mut out) {
        out.save_track = true;
    }
    if crate::spy_ui::last_run() && button(Rect::new(tx + if crate::track::kept() { 216.0 } else { 8.0 }, ty, 120.0, 22.0), "Your last run", click, &mut out) {
        out.last_run = true;
    }
    let oy = ty;
    if view.show_resources {
        let ly2 = oy + 28.0;
        panel(bx, ly2, 400.0, 58.0);
        let items = [
            (Color::new(0.6, 0.85, 0.3, 1.0), "Ground plants"),
            (Color::new(0.2, 0.85, 0.7, 1.0), "Tree foliage"),
            (Color::new(0.75, 0.92, 1.0, 1.0), "Water / fish"),
            (Color::new(1.0, 0.55, 0.3, 1.0), "Crabs"),
            (Color::new(1.0, 0.35, 0.3, 1.0), "Carcass"),
            (Color::new(1.0, 0.9, 0.55, 1.0), "Nest"),
        ];
        for (i, (col, name)) in items.iter().enumerate() {
            let x = bx + 10.0 + (i % 3) as f32 * 130.0;
            let y = ly2 + 18.0 + (i / 3) as f32 * 22.0;
            draw_rectangle(x, y - 9.0, 12.0, 12.0, *col);
            text(name, x + 18.0, y + 2.0, 15.0, cream);
        }
    }
    }

    // Minimap
    let mw = 250.0;
    let mh = mw * WORLD_H / WORLD_W;
    let mx = 10.0;
    let my = sh - mh - if view.ui_shows(6) { 40.0 } else { 12.0 };
    if view.ui_shows(5) {
    panel(mx - 4.0, my - 4.0, mw + 8.0, mh + 8.0);
    draw_texture_ex(&art.terrain, mx, my, WHITE, DrawTextureParams { dest_size: Some(vec2(mw, mh)), ..Default::default() });
    draw_texture_ex(&art.veg, mx, my, WHITE, DrawTextureParams { dest_size: Some(vec2(art.veg.width() * VEG_CELL / WORLD_W * mw, art.veg.height() * VEG_CELL / WORLD_H * mh)), ..Default::default() });
    let k = mw / WORLD_W;
    // rain ponds (the terrain picture doesn't know them)
    for p in world.pools.iter().filter(|p| p.wet()) {
        draw_circle(mx + p.x * k, my + p.y * k, (p.radius() * k).max(2.6), Color::new(0.55, 0.85, 1.0, 0.95));
    }
    for c in &world.creatures {
        draw_rectangle(mx + c.x * k - 1.0, my + c.y * k - 1.0, 2.0, 2.0, rgb(c.def().color));
    }
    let a = cam.to_world(0.0, 0.0);
    let b = cam.to_world(sw, sh);
    let r = Rect::new(mx + a.x.max(0.0) * k, my + a.y.max(0.0) * k, (b.x.min(WORLD_W) - a.x.max(0.0)) * k, (b.y.min(WORLD_H) - a.y.max(0.0)) * k);
    draw_rectangle_lines(r.x, r.y, r.w.max(2.0), r.h.max(2.0), 1.5, WHITE);
    let mm = Rect::new(mx, my, mw, mh);
    if let Some(p) = click {
        if mm.contains(p) {
            out.consumed = true;
            out.jump_to = Some(vec2((p.x - mx) / mw * WORLD_W, (p.y - my) / mh * WORLD_H));
        }
    }
    view.hud_drawn[3] = true;
    }

    if view.ui_shows(6) {
        panel(0.0, sh - 28.0, sw, 28.0);
        text(
            "WASD/drag: pan  Wheel: zoom  Click: select  F: follow  Space: pause  1-4: speed  I: hide UI  O: UI parts  N: to day/night  M: +1 day  ,: +6 hours  .: +1 hour  Tab: next  E: name  B: bookmark  K: save  H: elders  Z: life story  C: stories  L: bookmarks  G: forecast  J: history  V/T/Y/U: overlays  Q: night light  X: sound  F6/F9: save/load  F5: new island",
            10.0,
            sh - 9.0,
            14.0,
            Color::new(0.78, 0.78, 0.7, 1.0),
        );
        if in_rect(Rect::new(0.0, sh - 28.0, sw, 28.0)) {
            out.consumed = true;
        }
    }

    // The Night light panel (a pop-up window takes its place while one is open)
    if view.night_panel && !view.ui_all_hidden && view.window == Window::None {
        draw_night_panel(world, view, click, sh - if view.ui_shows(6) { 40.0 } else { 12.0 }, &mut out);
    }

    // The Interface menu: tick the parts to show
    if view.ui_menu && !view.ui_all_hidden {
        let w = 250.0;
        let h = 44.0 + UI_PARTS as f32 * 26.0 + 30.0;
        let x = (sw - PANEL_W - 10.0 - w - 10.0).max(10.0);
        let y = top;
        panel(x, y, w, h);
        text("Interface", x + 12.0, y + 22.0, 20.0, cream);
        let close = Rect::new(x + w - 30.0, y + 6.0, 24.0, 22.0);
        if button(close, "x", click, &mut out) {
            view.ui_menu = false;
        }
        for k in 0..UI_PARTS {
            let r = Rect::new(x + 10.0, y + 36.0 + k as f32 * 26.0, w - 20.0, 22.0);
            let on = !view.ui_hidden[k];
            if r.contains(vec2(mouse_position().0, mouse_position().1)) {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.06));
            }
            draw_rectangle_lines(r.x + 4.0, r.y + 4.0, 14.0, 14.0, 1.5, cream);
            if on {
                draw_rectangle(r.x + 7.0, r.y + 7.0, 8.0, 8.0, Color::new(0.45, 0.85, 0.6, 1.0));
            }
            text(UI_PART_NAMES[k], r.x + 26.0, r.y + 16.0, 16.0, if on { cream } else { dim });
            if in_rect(r) {
                out.consumed = true;
                view.ui_hidden[k] = !view.ui_hidden[k];
            }
        }
        let note = if view.ui_hidden[0] { "Top bar hidden: O reopens this menu" } else { "I hides everything at once" };
        text(note, x + 12.0, y + h - 12.0, 14.0, dim);
        if in_rect(Rect::new(x, y, w, h)) {
            out.consumed = true;
        }
    }

    if let Some((frac, d)) = ff {
        let w = 360.0;
        let x = (sw - w) * 0.5;
        let y = sh * 0.45;
        panel(x - 10.0, y - 34.0, w + 20.0, 64.0);
        text(d.doing(), x, y - 10.0, 20.0, cream);
        if button(Rect::new(x + w - 60.0, y - 29.0, 60.0, 24.0), "Stop", click, &mut out) {
            out.stop_skip = true;
        }
        draw_rectangle(x, y, w, 12.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(x, y, w * frac, 12.0, Color::new(0.96, 0.78, 0.40, 1.0));
    }

    match view.window {
        Window::Elders => draw_elders(world, view, click, &mut out),
        Window::Bookmarks => draw_bookmarks(world, view, click, &mut out),
        Window::Forecast => draw_forecast(world, fc, click, &mut out),
        Window::History => draw_history(world, view, click, &mut out),
        Window::Life => stories_ui::draw_life(world, view, click, &mut out),
        Window::Stories => stories_ui::draw_stories(world, view, click, &mut out),
        Window::None => {}
    }

    if let Some(buf) = &view.renaming {
        let w = 420.0;
        let x = (sw - w) * 0.5;
        let y = sh * 0.4;
        panel(x, y, w, 80.0);
        text("Name this creature (Enter to keep, Esc to cancel)", x + 12.0, y + 24.0, 18.0, cream);
        draw_rectangle(x + 12.0, y + 36.0, w - 24.0, 30.0, Color::new(0.0, 0.0, 0.0, 0.5));
        let caret = if (get_time() * 2.0) as i64 % 2 == 0 { "_" } else { "" };
        text(&format!("{}{}", buf, caret), x + 20.0, y + 58.0, 22.0, WHITE);
        out.consumed = out.consumed || click.is_some();
    }
    if view.window == Window::None && view.renaming.is_none() {
        if let Some((title, body)) = tooltip {
            draw_tooltip(&title, &body);
        }
    }
    out
}

/// General meaning of each stat column (for the window headers).
fn generic_tip(k: usize) -> (&'static str, &'static str) {
    match k {
        0 => ("Hardiness", "Toughness: more health (x0.76 at 1 to x1.30 at 10), slower decline in old age, longer life. Adds to fearsomeness."),
        1 => ("Strength", "Bite and shove damage (x0.68 at 1 to x1.40 at 10). Adds to fearsomeness."),
        2 => ("Agility", "Top speed (x0.84 at 1 to x1.20 at 10)."),
        3 => ("Intelligence", "Stalking from downwind and out of sight, smarter escape routes, better grazing choices."),
        4 => ("Aggression", "Bravery and persistence: fight or flight, longer chases, nest defence, attacking predators at 8+, temper."),
        5 => ("Alertness", "How far it sees (x0.80 at 1 to x1.25 at 10), how soon it spots stalkers, how far it tracks scent."),
        _ => ("Fearsomeness", "How intimidating it is: its kind by nature, then its Hardiness and Strength; less while young or hurt. With its weight it decides who hunts, faces or gives way to whom."),
    }
}

fn window_frame(title: &str, w: f32, h: f32, click: Option<Vec2>, out: &mut HudOut) -> (f32, f32) {
    let x = (screen_width() - w) * 0.5;
    let y = ((screen_height() - h) * 0.5).max(40.0);
    panel(x, y, w, h);
    draw_rectangle(x, y, w, 30.0, Color::new(0.25, 0.20, 0.12, 0.95));
    text(title, x + 12.0, y + 21.0, 22.0, Color::new(1.0, 0.85, 0.5, 1.0));
    if button(Rect::new(x + w - 34.0, y + 4.0, 26.0, 22.0), "X", click, out) {
        out.close = true;
    }
    if let Some(p) = click {
        if Rect::new(x, y, w, h).contains(p) {
            out.consumed = true;
        }
    }
    (x, y)
}

fn stat_cells(x: f32, y: f32, vals: &[f32; 6], fear: f32) {
    for k in 0..6 {
        let v = vals[k];
        let col = Color::new(1.0 - v / 12.0, 0.45 + v / 22.0, 0.35, 1.0);
        text(&format!("{:.0}", v), x + k as f32 * 34.0, y, 17.0, col);
    }
    text(&format!("{:.1}", fear), x + 6.0 * 34.0, y, 17.0, Color::new(0.9, 0.6, 0.85, 1.0));
}

/// Column headers; returns the one under the mouse (for its tooltip).
fn stat_header(x: f32, y: f32) -> Option<usize> {
    let dim = Color::new(0.7, 0.7, 0.62, 1.0);
    let mut hover = None;
    for (k, n) in ["Hrd", "Str", "Agi", "Int", "Agg", "Alr", "Fear"].iter().enumerate() {
        let r = Rect::new(x + k as f32 * 34.0 - 3.0, y - 14.0, 33.0, 19.0);
        let h = hovered(r);
        if h {
            hover = Some(k);
        }
        text(n, x + k as f32 * 34.0, y, 15.0, if h { Color::new(1.0, 0.9, 0.6, 1.0) } else { dim });
    }
    hover
}

fn draw_elders(world: &World, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let mut elders: Vec<&Creature> = world.creatures.iter().filter(|c| c.is_elder()).collect();
    elders.sort_by(|a, b| b.life_frac().partial_cmp(&a.life_frac()).unwrap());
    let rows = 20usize;
    let h = 110.0 + rows as f32 * 22.0;
    let (x, y) = window_frame(&format!("Hall of Honoured Elders  ({} in the late stage of life)", elders.len()), 760.0, h, click, out);
    let dim = Color::new(0.7, 0.7, 0.62, 1.0);
    text("Name", x + 14.0, y + 52.0, 15.0, dim);
    text("Species", x + 200.0, y + 52.0, 15.0, dim);
    text("Age (days)", x + 330.0, y + 52.0, 15.0, dim);
    text("Life", x + 418.0, y + 52.0, 15.0, dim);
    let tip = stat_header(x + 480.0, y + 52.0);
    if view.scroll > elders.len().saturating_sub(rows) {
        view.scroll = elders.len().saturating_sub(rows);
    }
    for (k, c) in elders.iter().skip(view.scroll).take(rows).enumerate() {
        let ry = y + 62.0 + k as f32 * 22.0;
        let row = Rect::new(x + 6.0, ry, 748.0, 21.0);
        let hover = row.contains(vec2(mouse_position().0, mouse_position().1));
        if hover {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.06));
        }
        if click.map_or(false, |p| row.contains(p)) {
            out.select = Some(c.id);
        }
        let star = if world.is_bookmarked(c.id) { "* " } else { "" };
        let name: String = format!("{}{}", star, world.name_of(c.id, c.sp)).chars().take(24).collect();
        draw_circle(x + 10.0, ry + 10.0, 4.0, rgb(c.def().color));
        text(&name, x + 18.0, ry + 15.0, 16.0, WHITE);
        text(&format!("{} {}", if c.male { "M" } else { "F" }, c.def().name), x + 200.0, ry + 15.0, 15.0, Color::new(0.85, 0.85, 0.8, 1.0));
        text(&format!("{:.1}", days(c.age)), x + 340.0, ry + 15.0, 16.0, WHITE);
        text(&format!("{:.0}%", c.life_frac() * 100.0), x + 418.0, ry + 15.0, 16.0, Color::new(1.0, 0.8, 0.6, 1.0));
        let eff: [f32; 6] = std::array::from_fn(|k| c.stat(k));
        stat_cells(x + 480.0, ry + 15.0, &eff, c.fear());
    }
    if elders.is_empty() {
        text("No elders yet. Creatures join the hall at 75% of their lifespan.", x + 14.0, y + 84.0, 18.0, WHITE);
    }
    text("Click a name to follow it. Mouse wheel scrolls. Stats shown after age decline. Hover a column for its meaning.", x + 14.0, y + h - 14.0, 15.0, dim);
    if let Some(k) = tip {
        let (t, b) = generic_tip(k);
        draw_tooltip(t, b);
    }
}

fn draw_bookmarks(world: &World, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let rows = 18usize;
    let h = 100.0 + rows as f32 * 22.0;
    let (x, y) = window_frame(&format!("Bookmarked creatures ({})", world.bookmarks.len()), 780.0, h, click, out);
    let dim = Color::new(0.7, 0.7, 0.62, 1.0);
    text("Name", x + 14.0, y + 52.0, 15.0, dim);
    text("Species", x + 200.0, y + 52.0, 15.0, dim);
    text("Status", x + 330.0, y + 52.0, 15.0, dim);
    let tip = stat_header(x + 520.0, y + 52.0);
    if view.scroll > world.bookmarks.len().saturating_sub(rows) {
        view.scroll = world.bookmarks.len().saturating_sub(rows);
    }
    for (k, b) in world.bookmarks.iter().skip(view.scroll).take(rows).enumerate() {
        let ry = y + 62.0 + k as f32 * 22.0;
        let row = Rect::new(x + 6.0, ry, 768.0, 21.0);
        if row.contains(vec2(mouse_position().0, mouse_position().1)) {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.06));
        }
        if b.alive && click.map_or(false, |p| row.contains(p)) {
            out.select = Some(b.id);
        }
        let live = world.get(b.id);
        let (eff, age) = match live {
            Some(c) => (std::array::from_fn(|k| c.stat(k)), c.age),
            None => (b.eff, b.age),
        };
        let fear = (eff[HARD] + eff[STR]) * 0.5;
        let name: String = world.name_of(b.id, b.sp).chars().take(24).collect();
        draw_circle(x + 10.0, ry + 10.0, 4.0, rgb(SPECIES[b.sp].color));
        text(&name, x + 18.0, ry + 15.0, 16.0, if b.alive { WHITE } else { Color::new(0.6, 0.6, 0.6, 1.0) });
        text(&format!("{} {}", if b.male { "M" } else { "F" }, SPECIES[b.sp].name), x + 200.0, ry + 15.0, 15.0, Color::new(0.85, 0.85, 0.8, 1.0));
        let status = if b.alive { format!("alive, {:.1} days old", days(age)) } else { b.death.clone() };
        text(&status, x + 330.0, ry + 15.0, 15.0, if b.alive { Color::new(0.6, 0.95, 0.6, 1.0) } else { Color::new(0.9, 0.6, 0.6, 1.0) });
        stat_cells(x + 520.0, ry + 15.0, &eff, fear);
    }
    if world.bookmarks.is_empty() {
        text("Select a creature and press B (or the Bookmark button) to keep track of it.", x + 14.0, y + 84.0, 18.0, WHITE);
    }
    text("Click a living creature to follow it. K saves the selected creature's stats to a file.", x + 14.0, y + h - 14.0, 15.0, dim);
    if let Some(k) = tip {
        let (t, b) = generic_tip(k);
        draw_tooltip(t, b);
    }
}

fn draw_forecast(world: &World, fc: &ForecastView, click: Option<Vec2>, out: &mut HudOut) {
    let w = 980.0;
    let h = 600.0;
    let (x, y) = window_frame("Population forecast", w, h, click, out);
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.7, 0.7, 0.62, 1.0);
    text(&format!("Simulate copies of today's island into the future ({} separate runs, averaged):", fc.n_runs), x + 14.0, y + 52.0, 17.0, cream);
    for (k, d) in [1u32, 2, 4].iter().enumerate() {
        if button(Rect::new(x + 600.0 + k as f32 * 120.0, y + 36.0, 110.0, 26.0), &format!("{} day{}", d, if *d == 1 { "" } else { "s" }), click, out) {
            out.forecast_days = Some(*d);
        }
    }
    if let Some((done, total)) = fc.running {
        let bw = w - 28.0;
        draw_rectangle(x + 14.0, y + 80.0, bw, 14.0, Color::new(1.0, 1.0, 1.0, 0.1));
        draw_rectangle(x + 14.0, y + 80.0, bw * done as f32 / total.max(1) as f32, 14.0, Color::new(0.96, 0.78, 0.40, 1.0));
        text(&format!("Simulating... {:.0}%", done as f32 * 100.0 / total.max(1) as f32), x + 14.0, y + 116.0, 17.0, cream);
        return;
    }
    if fc.runs.is_empty() {
        text("Pick a horizon. The island keeps playing while the forecast runs.", x + 14.0, y + 100.0, 17.0, dim);
        return;
    }
    let len = fc.runs.iter().map(|r| r.len()).min().unwrap_or(0);
    if len < 2 {
        return;
    }
    // chart
    let cx = x + 50.0;
    let cy = y + 90.0;
    let cw = 560.0;
    let ch = 300.0;
    draw_rectangle(cx, cy, cw, ch, Color::new(0.0, 0.0, 0.0, 0.3));
    let max_v = fc.runs.iter().flat_map(|r| r.iter()).flat_map(|s| s.counts.iter()).copied().max().unwrap_or(1).max(10) as f32;
    for g in 0..=4 {
        let gy = cy + ch - ch * g as f32 / 4.0;
        draw_line(cx, gy, cx + cw, gy, 1.0, Color::new(1.0, 1.0, 1.0, 0.08));
        text(&format!("{:.0}", max_v * g as f32 / 4.0), cx - 36.0, gy + 5.0, 14.0, dim);
    }
    let px = |i: usize| cx + cw * i as f32 / (len - 1) as f32;
    let py = |v: f32| cy + ch - ch * v / max_v;
    for sp in 0..SPECIES.len() {
        let col = rgb(SPECIES[sp].color);
        for run in fc.runs {
            for i in 1..len {
                draw_line(px(i - 1), py(run[i - 1].counts[sp] as f32), px(i), py(run[i].counts[sp] as f32), 1.0, alpha(col, 0.25));
            }
        }
        let mean = |i: usize| fc.runs.iter().map(|r| r[i].counts[sp] as f32).sum::<f32>() / fc.runs.len() as f32;
        for i in 1..len {
            draw_line(px(i - 1), py(mean(i - 1)), px(i), py(mean(i)), 2.5, col);
        }
    }
    text("today", cx - 10.0, cy + ch + 18.0, 14.0, dim);
    text(&format!("+{} hours", len - 1), cx + cw - 50.0, cy + ch + 18.0, 14.0, dim);

    // table
    let tx = cx + cw + 30.0;
    let mut ty = cy + 10.0;
    text("Species       now   projected (range)", tx, ty, 16.0, dim);
    ty += 22.0;
    for sp in 0..SPECIES.len() {
        let now = world.count(sp);
        let vals: Vec<u32> = fc.runs.iter().map(|r| r[len - 1].counts[sp]).collect();
        let mean = vals.iter().sum::<u32>() as f32 / vals.len() as f32;
        let lo = *vals.iter().min().unwrap();
        let hi = *vals.iter().max().unwrap();
        draw_circle(tx + 5.0, ty - 5.0, 5.0, rgb(SPECIES[sp].color));
        let name: String = SPECIES[sp].name.chars().take(12).collect();
        text(&name, tx + 14.0, ty, 16.0, cream);
        text(&format!("{:3}", now), tx + 120.0, ty, 16.0, cream);
        let col = if mean < 2.0 { Color::new(1.0, 0.5, 0.45, 1.0) } else { Color::new(0.7, 0.95, 0.7, 1.0) };
        text(&format!("{:.0}  ({}-{})", mean, lo, hi), tx + 170.0, ty, 16.0, col);
        ty += 22.0;
    }
    ty += 10.0;
    let avg = |f: &dyn Fn(&DaySample) -> f32, i: usize| fc.runs.iter().map(|r| f(&r[i])).sum::<f32>() / fc.runs.len() as f32;
    text("Demographics      today  ->  projected", tx, ty, 16.0, dim);
    ty += 22.0;
    for (label, f) in [
        ("Juveniles", &(|s: &DaySample| s.juv as f32) as &dyn Fn(&DaySample) -> f32),
        ("Adults", &|s: &DaySample| s.adult as f32),
        ("Elders", &|s: &DaySample| s.elder as f32),
    ] {
        text(&format!("{:10} {:6.0}  ->  {:.0}", label, avg(f, 0), avg(f, len - 1)), tx, ty, 16.0, cream);
        ty += 20.0;
    }
    let births = avg(&|s| s.births as f32, len - 1) - avg(&|s| s.births as f32, 0);
    let deaths = avg(&|s| s.deaths as f32, len - 1) - avg(&|s| s.deaths as f32, 0);
    let kills = avg(&|s| s.kills as f32, len - 1) - avg(&|s| s.kills as f32, 0);
    text(&format!("Births {:.0}   Deaths {:.0}   Kills {:.0}", births, deaths, kills), tx, ty, 16.0, cream);
    ty += 26.0;
    text("Mean stats   today -> projected", tx, ty, 16.0, dim);
    ty += 20.0;
    for k in 0..6 {
        let a = avg(&|s| s.mean_stats[k], 0);
        let b = avg(&|s| s.mean_stats[k], len - 1);
        let arrow = if b > a + 0.1 { "up" } else if b < a - 0.1 { "down" } else { "" };
        text(&format!("{:12} {:.2} -> {:.2} {}", STAT_NAMES[k], a, b, arrow), tx, ty, 15.0, cream);
        ty += 18.0;
    }
    text("Each run is one possible future; the faint lines show how far they spread.", x + 14.0, y + h - 14.0, 15.0, dim);
}

// ------------------------------------------------------------------ history window

/// Short species names for table headings.
const SHORT: [&str; NSP] = ["Dryosaur", "Parasaur", "Ankylo", "Brachio", "Oviraptor", "Deinony", "Baryonyx", "T. rex", "Utahrap", "Troodon", "Velocir", "Psittaco", "Tricera", "Protoc", "Struthio", "Deinosu", "Stego", "Pachy", "Carnot"];

/// A round number at or above `v`, for graph scales.
fn nice_max(v: f32) -> f32 {
    let v = v.max(5.0);
    let mag = 10f32.powf(v.log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * mag >= v {
            return m * mag;
        }
    }
    10.0 * mag
}

fn right_text(s: &str, x: f32, y: f32, size: f32, col: Color) {
    let w = measure_text(s, None, size as u16, 1.0).width;
    text(s, x - w, y, size, col);
}

/// The island's past: head counts per species up to today, and how its animals died.
fn draw_history(world: &World, view: &mut View, click: Option<Vec2>, out: &mut HudOut) {
    let w = (screen_width() - 20.0).min(1180.0);
    let h = (screen_height() - 70.0).min(720.0);
    let hist = &world.history;
    let now_day = world.time / DAY_SECONDS + 1.0;
    let title = if hist.started { format!("Island history  (day {} to day {})", hist.start_day / 24, now_day as u32) } else { "Island history".to_string() };
    let (x, y) = window_frame(&title, w, h, click, out);
    let cream = Color::new(0.95, 0.91, 0.80, 1.0);
    let dim = Color::new(0.7, 0.7, 0.62, 1.0);
    let grid = Color::new(1.0, 1.0, 1.0, 0.08);
    if !hist.started {
        text("Nothing recorded yet: the record starts once the island is running.", x + 14.0, y + 60.0, 18.0, cream);
        return;
    }
    let mouse = vec2(mouse_position().0, mouse_position().1);
    let live = world.head_counts();

    // ---- species list (click to show or hide a line)
    let lw = 236.0;
    let lx = x + w - lw - 12.0;
    let ly = y + 44.0;
    text("Species       now  (click: show/hide)", lx, ly + 10.0, 14.0, dim);
    let mut hover_sp = None;
    for sp in 0..NSP {
        let r = Rect::new(lx - 4.0, ly + 18.0 + sp as f32 * 21.0, lw, 20.0);
        if r.contains(mouse) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 1.0, 1.0, 0.07));
            hover_sp = Some(sp);
        }
        if click.map_or(false, |p| r.contains(p)) {
            view.hist_hide[sp] = !view.hist_hide[sp];
            out.consumed = true;
        }
        let on = !view.hist_hide[sp];
        let col = rgb(SPECIES[sp].color);
        let ty = r.y + 15.0;
        if on {
            draw_rectangle(r.x + 4.0, r.y + 4.0, 14.0, 12.0, col);
        } else {
            draw_rectangle_lines(r.x + 4.0, r.y + 4.0, 14.0, 12.0, 1.5, col);
        }
        let name: String = SPECIES[sp].name.chars().take(17).collect();
        text(&name, r.x + 26.0, ty, 16.0, if on { cream } else { dim });
        let n = live[sp];
        let ncol = if n == 0 { Color::new(1.0, 0.45, 0.4, 1.0) } else if n < 2 { Color::new(1.0, 0.75, 0.45, 1.0) } else { cream };
        right_text(&format!("{}", n), r.x + lw - 10.0, ty, 16.0, ncol);
    }
    let by = ly + 18.0 + NSP as f32 * 21.0 + 6.0;
    if button(Rect::new(lx, by, 70.0, 22.0), "All", click, out) {
        view.hist_hide = [false; NSP];
    }
    if button(Rect::new(lx + 78.0, by, 70.0, 22.0), "None", click, out) {
        view.hist_hide = [true; NSP];
    }
    // a log scale lets a dozen T. rex be read beside a hundred Psittacosaurus
    if button(Rect::new(lx, by + 28.0, 148.0, 22.0), if view.hist_log { "Scale: log" } else { "Scale: linear" }, click, out) {
        view.hist_log = !view.hist_log;
    }
    let total: u32 = live.iter().sum();
    right_text(&format!("Total {}", total), lx + lw - 14.0, by + 16.0, 15.0, dim);

    // ---- population graph
    let gx = x + 58.0;
    let gy = y + 50.0;
    let gw = lx - gx - 26.0;
    let gh = 300.0;
    // (samples are taken by the hour; the graph counts in days)
    let d0 = hist.start_day as f32 / 24.0;
    let d1 = now_day.max(d0 + 0.25);
    // the samples, plus where things stand right now
    let mut pts: Vec<(f32, [u32; NSP])> = hist.points.iter().map(|p| (p.day as f32 / 24.0, p.counts)).collect();
    pts.push((now_day, live));
    let mut top = 0u32;
    for (_, c) in &pts {
        for sp in 0..NSP {
            if !view.hist_hide[sp] {
                top = top.max(c[sp]);
            }
        }
    }
    let ymax = nice_max(top as f32);
    let px = |d: f32| gx + (d - d0) / (d1 - d0) * gw;
    let log = view.hist_log;
    let py = |n: f32| if log { gy + gh - (1.0 + n).ln() / (1.0 + ymax).ln() * gh } else { gy + gh - n / ymax * gh };
    draw_rectangle(gx, gy, gw, gh, Color::new(0.0, 0.0, 0.0, 0.25));
    // four steps, or five where a quarter wouldn't be a whole number (50 -> 10s, not 12.5s)
    let steps = if (ymax / 4.0).fract() == 0.0 { 4 } else { 5 };
    let marks: Vec<f32> = if log {
        [0.0, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0].into_iter().filter(|&v| v <= ymax).collect()
    } else {
        (0..=steps).map(|k| ymax * k as f32 / steps as f32).collect()
    };
    for v in marks {
        let yy = py(v);
        draw_line(gx, yy, gx + gw, yy, 1.0, grid);
        right_text(&format!("{:.0}", v), gx - 6.0, yy + 5.0, 14.0, dim);
    }
    // day ticks at a round step
    let span = d1 - d0;
    let step = [0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0].into_iter().find(|s| span / s <= 8.0).unwrap_or(5000.0);
    let mut d = (d0 / step).ceil() * step;
    while d <= d1 {
        let xx = px(d);
        draw_line(xx, gy, xx, gy + gh, 1.0, grid);
        let lab = if step < 1.0 { format!("{}", d) } else { format!("{:.0}", d) };
        let tw = measure_text(&lab, None, 14, 1.0).width;
        if xx - tw * 0.5 > gx - 4.0 && xx + tw * 0.5 < gx + gw - 24.0 {
            text(&lab, xx - tw * 0.5, gy + gh + 16.0, 14.0, dim);
        }
        d += step;
    }
    right_text("now", gx + gw + 4.0, gy + gh + 16.0, 14.0, Color::new(1.0, 0.85, 0.5, 1.0));
    text("Day", gx - 46.0, gy + gh + 16.0, 14.0, dim);
    // a long record has more days than the graph has room for: draw averages over a few days each (about
    // one point per 3 pixels) so the lines read as trends instead of a jagged mass; the read-out under the
    // mouse still shows each day's own counts
    let per = ((pts.len() as f32 / (gw / 3.0)).ceil() as usize).max(1);
    let mut line: Vec<(f32, [f32; NSP])> = Vec::with_capacity(pts.len() / per + 2);
    for chunk in pts[..pts.len() - 1].chunks(per) {
        let n = chunk.len() as f32;
        let day = chunk.iter().map(|p| p.0).sum::<f32>() / n;
        let avg: [f32; NSP] = std::array::from_fn(|sp| chunk.iter().map(|p| p.1[sp] as f32).sum::<f32>() / n);
        line.push((if per == 1 { chunk[0].0 } else { day }, avg));
    }
    if per > 1 {
        // keep the true starting counts
        line[0].0 = pts[0].0;
    }
    line.push((now_day, std::array::from_fn(|sp| live[sp] as f32)));
    let order: Vec<usize> = (0..NSP).filter(|&sp| Some(sp) != hover_sp).chain(hover_sp).collect();
    for sp in order {
        if view.hist_hide[sp] {
            continue;
        }
        let mut col = rgb(SPECIES[sp].color);
        let thick = if hover_sp == Some(sp) { 3.5 } else { 2.0 };
        if hover_sp.is_some() && hover_sp != Some(sp) {
            col.a = 0.25;
        }
        if pts.len() == 1 {
            draw_circle(px(pts[0].0), py(pts[0].1[sp] as f32), 3.0, col);
        }
        for win in line.windows(2) {
            draw_line(px(win[0].0), py(win[0].1[sp]), px(win[1].0), py(win[1].1[sp]), thick, col);
        }
        // a dot where the line ends today
        draw_circle(px(now_day), py(live[sp] as f32), 3.0, col);
    }
    for e in &hist.events {
        if !view.hist_hide[e.sp] {
            let col = rgb(SPECIES[e.sp].color);
            let (ex, ey) = (px(e.day as f32 / 24.0), py(0.0));
            if e.extinct {
                draw_line(ex - 5.0, ey - 5.0, ex + 5.0, ey + 5.0, 2.0, col);
                draw_line(ex - 5.0, ey + 5.0, ex + 5.0, ey - 5.0, 2.0, col);
            } else {
                draw_triangle(vec2(ex, ey - 8.0), vec2(ex - 5.0, ey), vec2(ex + 5.0, ey), col);
            }
        }
    }
    if hist.points.len() < 2 {
        text("Lines grow as time passes (one sample an hour of the island's clock).", gx + 12.0, gy + 22.0, 16.0, dim);
    }
    // read-out under the mouse
    if Rect::new(gx, gy, gw, gh).contains(mouse) {
        let md = d0 + (mouse.x - gx) / gw * (d1 - d0);
        let (pd, pc) = pts.iter().min_by(|a, b| (a.0 - md).abs().partial_cmp(&(b.0 - md).abs()).unwrap()).copied().unwrap();
        let xx = px(pd);
        draw_line(xx, gy, xx, gy + gh, 1.0, Color::new(1.0, 0.85, 0.5, 0.6));
        let mut rows: Vec<usize> = (0..NSP).filter(|&sp| !view.hist_hide[sp]).collect();
        rows.sort_by(|a, b| pc[*b].cmp(&pc[*a]));
        let bw = 190.0;
        let bh = 30.0 + rows.len() as f32 * 17.0;
        let bx = if xx + 12.0 + bw < gx + gw { xx + 12.0 } else { xx - 12.0 - bw };
        let byy = gy + 8.0;
        draw_rectangle(bx, byy, bw, bh, Color::new(0.10, 0.09, 0.07, 0.95));
        draw_rectangle_lines(bx, byy, bw, bh, 1.0, Color::new(0.96, 0.78, 0.40, 0.7));
        let lab = if (pd - now_day).abs() < 0.01 { "Now".to_string() } else { format!("Day {}  {}", pd as u32, clock_text(pd.fract())) };
        text(&lab, bx + 8.0, byy + 19.0, 16.0, Color::new(1.0, 0.85, 0.5, 1.0));
        for (k, &sp) in rows.iter().enumerate() {
            let ry = byy + 37.0 + k as f32 * 17.0;
            draw_circle(bx + 12.0, ry - 5.0, 4.0, rgb(SPECIES[sp].color));
            text(SPECIES[sp].name, bx + 22.0, ry, 15.0, cream);
            right_text(&format!("{}", pc[sp]), bx + bw - 8.0, ry, 15.0, cream);
        }
    }

    // ---- tabs
    let ty = gy + gh + 30.0;
    let tabs = ["Causes of death", "Who killed whom", "Births & deaths", "Age at death"];
    let mut tx = x + 14.0;
    for (k, t) in tabs.iter().enumerate() {
        let tw = measure_text(t, None, 16, 1.0).width + 24.0;
        let r = Rect::new(tx, ty, tw, 24.0);
        if view.hist_tab == k {
            draw_rectangle(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, Color::new(0.96, 0.78, 0.40, 0.9));
        }
        if button(r, t, click, out) {
            view.hist_tab = k;
        }
        tx += tw + 8.0;
    }
    let cy = ty + 34.0;
    let cw = w - 28.0;
    let cx = x + 14.0;
    let bottom = y + h - 26.0;
    match view.hist_tab {
        0 => history_causes(hist, cx, cy, cw, cream, dim),
        1 => history_kills(hist, cx, cy, cw, cream, dim),
        2 => history_births(hist, cx, cy, cw, bottom - cy, cream, dim),
        _ => history_ages(hist, cx, cy, cw, cream, dim),
    }
    text(
        &if per > 1 {
            format!("Lines show {}-day averages; hover the graph to read a single day. Totals count from the start of the record; saves keep it (F6).", per)
        } else {
            "Hover the graph to read a day. Totals count from the start of the record; saves keep it (F6).".to_string()
        },
        x + 14.0,
        y + h - 10.0,
        14.0,
        dim,
    );
}

/// Draw a cell's number with a background as strong as its share.
fn share_cell(n: u32, share: f32, x: f32, y: f32, w: f32, col: Color, fg: Color) {
    if n == 0 {
        right_text("-", x + w - 8.0, y + 14.0, 15.0, Color::new(0.5, 0.5, 0.45, 1.0));
        return;
    }
    draw_rectangle(x + 2.0, y, w - 4.0, 18.0, Color::new(col.r, col.g, col.b, 0.12 + 0.6 * share));
    right_text(&format!("{}", n), x + w - 8.0, y + 14.0, 15.0, fg);
}

fn history_causes(hist: &History, x: f32, y: f32, w: f32, cream: Color, dim: Color) {
    let nw = 150.0;
    let tw = 64.0;
    let colw = (w - nw - tw) / NCAUSE as f32;
    text("Species", x, y + 12.0, 14.0, dim);
    right_text("Deaths", x + nw + tw - 8.0, y + 12.0, 14.0, dim);
    for (k, l) in CAUSE_LABELS.iter().enumerate() {
        right_text(l, x + nw + tw + (k + 1) as f32 * colw - 8.0, y + 12.0, 14.0, dim);
    }
    let red = Color::new(0.95, 0.45, 0.35, 1.0);
    let mut sums = [0u32; NCAUSE];
    let mut row = 0;
    for sp in 0..NSP {
        let tot = hist.total_deaths(sp);
        let ry = y + 18.0 + row as f32 * 19.0;
        row += 1;
        draw_circle(x + 5.0, ry + 9.0, 4.0, rgb(SPECIES[sp].color));
        text(SPECIES[sp].name, x + 14.0, ry + 14.0, 15.0, if tot > 0 { cream } else { dim });
        right_text(&format!("{}", tot), x + nw + tw - 8.0, ry + 14.0, 15.0, cream);
        let worst = (0..NCAUSE).max_by_key(|&k| hist.deaths[sp][k]).unwrap_or(0);
        for k in 0..NCAUSE {
            let n = hist.deaths[sp][k];
            sums[k] += n;
            let fg = if k == worst && n > 0 { Color::new(1.0, 0.9, 0.6, 1.0) } else { cream };
            share_cell(n, n as f32 / tot.max(1) as f32, x + nw + tw + k as f32 * colw, ry, colw, red, fg);
        }
    }
    let ry = y + 22.0 + row as f32 * 19.0;
    let all: u32 = sums.iter().sum();
    draw_line(x, ry - 2.0, x + w, ry - 2.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.2));
    text("Whole island", x + 14.0, ry + 14.0, 15.0, Color::new(1.0, 0.85, 0.5, 1.0));
    right_text(&format!("{}", all), x + nw + tw - 8.0, ry + 14.0, 15.0, cream);
    for k in 0..NCAUSE {
        let pct = if all > 0 { format!("{:.0}%", sums[k] as f32 * 100.0 / all as f32) } else { "-".into() };
        right_text(&pct, x + nw + tw + (k + 1) as f32 * colw - 8.0, ry + 14.0, 15.0, Color::new(1.0, 0.85, 0.5, 1.0));
    }
}

fn history_kills(hist: &History, x: f32, y: f32, w: f32, cream: Color, dim: Color) {
    let nw = 150.0;
    let tw = 60.0;
    let colw = (w - nw - tw) / NSP as f32;
    let mut killers: Vec<usize> = (0..NSP).filter(|&k| hist.kills[k].iter().any(|&n| n > 0)).collect();
    killers.sort_by_key(|&k| std::cmp::Reverse(hist.kills[k].iter().sum::<u32>()));
    if killers.is_empty() {
        text("No kills recorded yet.", x, y + 20.0, 17.0, cream);
        return;
    }
    text("Killer  \\  killed", x, y + 12.0, 14.0, dim);
    for v in 0..NSP {
        let cx = x + nw + v as f32 * colw;
        draw_rectangle(cx + colw * 0.5 - 4.0, y - 2.0, 8.0, 4.0, rgb(SPECIES[v].color));
        right_text(SHORT[v], cx + colw - 6.0, y + 12.0, 14.0, dim);
    }
    right_text("Total", x + w - 8.0, y + 12.0, 14.0, dim);
    let mut col_tot = [0u32; NSP];
    for (row, &k) in killers.iter().take(11).enumerate() {
        let ry = y + 18.0 + row as f32 * 19.0;
        let tot: u32 = hist.kills[k].iter().sum();
        let best = hist.kills[k].iter().copied().max().unwrap_or(1).max(1);
        draw_circle(x + 5.0, ry + 9.0, 4.0, rgb(SPECIES[k].color));
        text(SPECIES[k].name, x + 14.0, ry + 14.0, 15.0, cream);
        for v in 0..NSP {
            let n = hist.kills[k][v];
            col_tot[v] += n;
            share_cell(n, n as f32 / best as f32, x + nw + v as f32 * colw, ry, colw, rgb(SPECIES[v].color), cream);
        }
        right_text(&format!("{}", tot), x + w - 8.0, ry + 14.0, 15.0, cream);
    }
    let ry = y + 22.0 + killers.len().min(11) as f32 * 19.0;
    let gold = Color::new(1.0, 0.85, 0.5, 1.0);
    draw_line(x, ry - 2.0, x + w, ry - 2.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.2));
    text("Times killed", x + 14.0, ry + 14.0, 15.0, gold);
    for v in 0..NSP {
        if col_tot[v] > 0 {
            right_text(&format!("{}", col_tot[v]), x + nw + (v + 1) as f32 * colw - 8.0, ry + 14.0, 15.0, gold);
        }
    }
    right_text(&format!("{}", col_tot.iter().sum::<u32>()), x + w - 8.0, ry + 14.0, 15.0, gold);
    text(
        "Counts each killing blow: hunts, T. rex killing rivals, and prey that killed the hunter attacking it. Animals that later died of their wounds count under Wounds instead.",
        x,
        ry + 38.0,
        14.0,
        dim,
    );
}

fn history_births(hist: &History, x: f32, y: f32, w: f32, h: f32, cream: Color, dim: Color) {
    // left: births and deaths per day across the whole island
    let gw = w * 0.5 - 80.0;
    let gx = x + 34.0;
    let gh = h - 54.0;
    let mid = y + 14.0 + gh * 0.5;
    let pts = &hist.points[1.min(hist.points.len())..];
    let group_hours = ((pts.len() as f32 / 120.0).ceil() as usize).max(1) as u32 * hist.span.max(1);
    let title = if group_hours > 1 { format!("Births (up) and deaths (down) per hour, whole island ({}-hour averages)", group_hours) } else { "Births (up) and deaths (down) per hour, whole island".to_string() };
    text(&title, x, y + 6.0, 14.0, dim);
    draw_rectangle(gx, y + 14.0, gw, gh, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_line(gx, mid, gx + gw, mid, 1.0, Color::new(1.0, 1.0, 1.0, 0.25));
    // at most about 120 bars: a long record is shown as averages over several days each
    let group = ((pts.len() as f32 / 120.0).ceil() as usize).max(1);
    let mut top = 1.0f32;
    let mut prev = hist.start_day;
    let mut series: Vec<(f32, f32)> = Vec::new();
    for chunk in pts.chunks(group) {
        let last = chunk[chunk.len() - 1];
        let hours = (last.day - prev).max(1) as f32;
        let b = chunk.iter().map(|p| p.births.iter().sum::<u32>()).sum::<u32>() as f32 / hours;
        let d = chunk.iter().map(|p| p.deaths.iter().sum::<u32>()).sum::<u32>() as f32 / hours;
        top = top.max(b).max(d);
        series.push((b, d));
        prev = last.day;
    }
    let top = nice_max(top);
    if series.is_empty() {
        text("The first hour isn't over yet.", gx + 10.0, mid - 10.0, 15.0, dim);
    } else {
        let bw = gw / series.len() as f32;
        for (i, (b, d)) in series.iter().enumerate() {
            let bx = gx + i as f32 * bw;
            let hb = b / top * gh * 0.5;
            let hd = d / top * gh * 0.5;
            draw_rectangle(bx, mid - hb, (bw - 1.0).max(1.0), hb, Color::new(0.55, 0.85, 0.45, 0.9));
            draw_rectangle(bx, mid, (bw - 1.0).max(1.0), hd, Color::new(0.95, 0.45, 0.35, 0.9));
        }
    }
    right_text(&format!("{:.0}", top), gx - 4.0, y + 26.0, 13.0, dim);
    right_text("0", gx - 4.0, mid + 4.0, 13.0, dim);
    right_text(&format!("{:.0}", top), gx - 4.0, y + 14.0 + gh, 13.0, dim);
    text(&format!("Day {}", hist.start_day / 24), gx, y + 30.0 + gh, 13.0, dim);
    right_text("now", gx + gw, y + 30.0 + gh, 13.0, dim);
    // extinctions and returns
    let ev: Vec<String> = hist
        .events
        .iter()
        .rev()
        .take(4)
        .map(|e| format!("day {}: {} {}", e.day / 24, SPECIES[e.sp].name, if e.extinct { "died out" } else { "returned" }))
        .collect();
    let line = if ev.is_empty() { "No species has died out since the record began.".to_string() } else { ev.join(";  ") };
    text(&line, x, y + h - 4.0, 15.0, if ev.is_empty() { dim } else { Color::new(1.0, 0.6, 0.5, 1.0) });

    // right: totals and records per species
    let tx = x + w * 0.5;
    let cols = [(120.0, "Species"), (56.0, "Born"), (66.0, "Arrived"), (56.0, "Died"), (56.0, "Net"), (108.0, "Peak (day)"), (108.0, "Low (day)")];
    let mut cx = tx;
    for (k, (cw, lab)) in cols.iter().enumerate() {
        if k == 0 {
            text(lab, cx, y + 6.0, 14.0, dim);
        } else {
            right_text(lab, cx + cw - 6.0, y + 6.0, 14.0, dim);
        }
        cx += cw;
    }
    for sp in 0..NSP {
        let ry = y + 24.0 + sp as f32 * 19.0;
        let born = hist.births[sp];
        let died = hist.total_deaths(sp);
        let arrived = hist.arrivals[sp];
        let net = born as i64 + arrived as i64 - died as i64;
        draw_circle(tx + 5.0, ry - 5.0, 4.0, rgb(SPECIES[sp].color));
        text(SHORT[sp], tx + 14.0, ry, 15.0, cream);
        let mut cx = tx + cols[0].0;
        let vals = [
            (format!("{}", born), cream),
            (format!("{}", arrived), if arrived > 0 { Color::new(0.75, 0.85, 1.0, 1.0) } else { cream }),
            (format!("{}", died), cream),
            (format!("{:+}", net), if net < 0 { Color::new(1.0, 0.6, 0.5, 1.0) } else if net > 0 { Color::new(0.6, 0.95, 0.6, 1.0) } else { cream }),
            (format!("{} ({})", hist.peak[sp].0, hist.peak[sp].1 / 24), cream),
            (format!("{} ({})", hist.low[sp].0, hist.low[sp].1 / 24), if hist.low[sp].0 == 0 { Color::new(1.0, 0.6, 0.5, 1.0) } else { cream }),
        ];
        for (k, (v, col)) in vals.iter().enumerate() {
            let cw = cols[k + 1].0;
            right_text(v, cx + cw - 6.0, ry, 15.0, *col);
            cx += cw;
        }
    }
    text("Arrived: washed ashore. A species that needs many arrivals isn't holding on by breeding alone.", tx + 14.0, y + 24.0 + NSP as f32 * 19.0 + 2.0, 13.0, dim);
}

fn history_ages(hist: &History, x: f32, y: f32, w: f32, cream: Color, dim: Color) {
    let cols = [(160.0, "Species"), (70.0, "Deaths"), (130.0, "Avg age at death"), (110.0, "Life span"), (0.0, ""), (110.0, "Died young"), (130.0, "Reached old age")];
    let bar_w = w - cols.iter().map(|c| c.0).sum::<f32>() - 20.0;
    let mut cx = x;
    for (k, (cw, lab)) in cols.iter().enumerate() {
        let cw = if k == 4 { bar_w } else { *cw };
        if k == 0 {
            text(lab, cx, y + 12.0, 14.0, dim);
        } else if k == 4 {
            text("Average share of a full life lived", cx + 14.0, y + 12.0, 14.0, dim);
        } else {
            right_text(lab, cx + cw - 6.0, y + 12.0, 14.0, dim);
        }
        cx += cw;
    }
    for sp in 0..NSP {
        let ry = y + 18.0 + sp as f32 * 19.0;
        let n = hist.total_deaths(sp);
        let col = rgb(SPECIES[sp].color);
        draw_circle(x + 5.0, ry + 9.0, 4.0, col);
        text(SPECIES[sp].name, x + 14.0, ry + 14.0, 15.0, if n > 0 { cream } else { dim });
        let life = SPECIES[sp].lifespan_s() / DAY_SECONDS;
        let mut cx = x + cols[0].0;
        right_text(&format!("{}", n), cx + cols[1].0 - 6.0, ry + 14.0, 15.0, cream);
        cx += cols[1].0;
        if n == 0 {
            right_text("-", cx + cols[2].0 - 6.0, ry + 14.0, 15.0, dim);
        } else {
            right_text(&format!("{:.1} days", hist.age_days[sp] / n as f64), cx + cols[2].0 - 6.0, ry + 14.0, 15.0, cream);
        }
        cx += cols[2].0;
        right_text(&format!("{:.1} days", life), cx + cols[3].0 - 6.0, ry + 14.0, 15.0, dim);
        cx += cols[3].0;
        let bx = cx + 14.0;
        let bw = bar_w - 24.0;
        draw_rectangle(bx, ry + 4.0, bw, 11.0, Color::new(1.0, 1.0, 1.0, 0.08));
        if n > 0 {
            let f = (hist.age_frac[sp] / n as f64).clamp(0.0, 1.2) as f32;
            draw_rectangle(bx, ry + 4.0, bw * f.min(1.0), 11.0, col);
            text(&format!("{:.0}%", f * 100.0), bx + bw * f.min(1.0) + 4.0, ry + 14.0, 13.0, cream);
        }
        cx += bar_w;
        let pct = |v: u32| if n == 0 { "-".to_string() } else { format!("{:.0}%", v as f32 * 100.0 / n as f32) };
        right_text(&pct(hist.juv_deaths[sp]), cx + cols[5].0 - 6.0, ry + 14.0, 15.0, cream);
        cx += cols[5].0;
        right_text(&pct(hist.deaths[sp][OLD_AGE]), cx + cols[6].0 - 6.0, ry + 14.0, 15.0, cream);
    }
    text("Died young: before reaching adult size. Includes the island's first animals, which start at many ages.", x, y + 22.0 + NSP as f32 * 19.0 + 14.0, 14.0, dim);
}

#[cfg(test)]
mod skip_tests {
    use super::*;
    use crate::sim::sleep::night_depth;

    #[test]
    fn the_first_time_button_swaps_day_and_night() {
        for i in 0..1000 {
            let time = (3.0 + i as f32 / 1000.0) * DAY_SECONDS;
            let to = skips((time / DAY_SECONDS).fract())[0];
            let left = to.seconds(time);
            assert!(left > 0.0 && left < DAY_SECONDS * 0.7, "{i}: {left}");
            let there = ((time + left) / DAY_SECONDS).fract();
            // it lands in full day or full night, and then offers the other
            let night = to == SkipTo::Nighttime;
            assert!((night_depth(there) - f32::from(night)).abs() < 0.01, "{i}: {there}");
            assert!((skips(there)[0] == SkipTo::Daytime) == night);
        }
    }
}
