// The person's dinosaur parts art (newmodelparts.png, utahraptor.png for Utahraptor, and new_species_parts.png for the wave 2/3 species): for 12 species, four versions each of head,
// torso, forelimb, hindlimb and tail, seen from above. tools/cut_parts.ps1 cut them out of the sheet
// into assets/sprites/dino_parts.png with an index (dino_parts.txt); the game puts each animal
// together from its parts. Press R in the game to switch between this art and the drawn shapes
// (the drawn shapes are kept as they were; a copy of the code before this art is in
// backup/art-before-model-parts/).

use crate::species::Body;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

/// 12 rows on the first two sheets, then rows 12-18 on Jon's wave 2/3 sheet (dino_parts_new.png), then his hunter killer.
pub const ROWS: usize = 21;
/// The hunter killer's parts, and the light of its green lamps on the same middles (hunter_killer.png).
pub const KILLER: usize = 19;
pub const KILLER_LIGHT: usize = 20;
pub const COLS: usize = 20;
pub const HEAD: usize = 0;
pub const TORSO: usize = 4;
pub const FORE: usize = 8;
pub const HIND: usize = 12;
pub const TAIL: usize = 16;

#[derive(Clone, Copy)]
pub struct Part {
    /// Which sheet it is on (0 the big parts sheet, 1 the Utahraptor sheet, 2 Jon's wave 2/3 sheet, 3 his hunter killer).
    pub tex: usize,
    pub src: Rect,
    /// Average colour (for drawing necks between the parts).
    pub mean: Color,
    /// How wide the drawn part is (opaque width as a share of its cell's width) in PROF_N bands from its
    /// top edge to its bottom edge, so tails can be reshaped to flow out of the torso.
    pub prof: [f32; PROF_N],
    /// For a torso drawn with its legs or plates standing out (Deinosuchus, Stegosaurus): the share of
    /// its cell's width that is body alone, which the tail's root is sized from (plan section 8).
    pub body_w: Option<f32>,
}

pub const PROF_N: usize = 32;

impl Part {
    /// The part's opaque width (share of its cell width) at `f` (0 top edge .. 1 bottom edge).
    pub fn width_at(&self, f: f32) -> f32 {
        let x = (f.clamp(0.0, 1.0) * (PROF_N - 1) as f32).min((PROF_N - 1) as f32 - 0.001);
        let i = x as usize;
        let t = x - i as f32;
        self.prof[i] * (1.0 - t) + self.prof[i + 1] * t
    }
}

/// Measure a part's width band by band from its sheet's pixels.
fn profile(img: &Image, src: Rect) -> [f32; PROF_N] {
    let mut prof = [0.0; PROF_N];
    let (iw, ih) = (img.width as i32, img.height as i32);
    let data = img.get_image_data();
    let (x0, y0, w, h) = (src.x as i32, src.y as i32, src.w as i32, src.h as i32);
    if w <= 0 || h <= 0 {
        return prof;
    }
    for (b, slot) in prof.iter_mut().enumerate() {
        // the widest row in the band
        let ya = y0 + (b as i32 * h) / PROF_N as i32;
        let yb = (y0 + ((b as i32 + 1) * h) / PROF_N as i32).max(ya + 1);
        let mut best = 0;
        for y in ya..yb.min(y0 + h) {
            if y < 0 || y >= ih {
                continue;
            }
            let (mut l, mut r) = (i32::MAX, -1);
            for x in x0..(x0 + w).min(iw) {
                if x >= 0 && data[(y * iw + x) as usize][3] > 90 {
                    l = l.min(x);
                    r = r.max(x);
                }
            }
            if r >= l {
                best = best.max(r - l + 1);
            }
        }
        *slot = best as f32 / w as f32;
    }
    prof
}

pub struct Parts {
    pub texs: Vec<Texture2D>,
    cells: Vec<Option<Part>>,
}

/// Whether the parts art is used (R switches it; ISLA_ART=classic starts with the drawn shapes).
pub static PARTS_ON: AtomicBool = AtomicBool::new(true);

thread_local! {
    static PARTS: RefCell<Option<Parts>> = RefCell::new(None);
}

impl Parts {
    fn load() -> Parts {
        let sheets: [(&[u8], &str); 4] = [
            (include_bytes!("../assets/sprites/dino_parts.png"), include_str!("../assets/sprites/dino_parts.txt")),
            (include_bytes!("../assets/sprites/dino_parts_utah.png"), include_str!("../assets/sprites/dino_parts_utah.txt")),
            // Jon's wave 2/3 sheet (tools/cut_new_parts.py cuts it from assets/sprites/source/new_species_parts.png)
            (include_bytes!("../assets/sprites/dino_parts_new.png"), include_str!("../assets/sprites/dino_parts_new.txt")),
            // Jon's hunter killer (tools/cut_hunter_parts.py cuts it from assets/sprites/source/hunter_killer_parts.png)
            (include_bytes!("../assets/sprites/hunter_killer.png"), include_str!("../assets/sprites/hunter_killer.txt")),
        ];
        let mut texs = Vec::new();
        let mut cells = vec![None; ROWS * COLS];
        for (ti, (png, index)) in sheets.iter().enumerate() {
        let tex = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
        let img = Image::from_file_with_format(png, Some(ImageFormat::Png)).ok();
        tex.set_filter(FilterMode::Linear);
        texs.push(tex);
        for line in index.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let v: Vec<&str> = line.split_whitespace().collect();
            if v.len() < 7 {
                continue;
            }
            let n = |i: usize| v[i].parse::<f32>().unwrap_or(0.0);
            let (row, col) = (n(0) as usize, n(1) as usize);
            if row >= ROWS || col >= COLS {
                continue;
            }
            let rgb = u32::from_str_radix(v[6], 16).unwrap_or(0x808080);
            let mean = Color::new(((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0, 1.0);
            let src = Rect::new(n(2), n(3), n(4), n(5));
            let prof = img.as_ref().map_or([1.0; PROF_N], |im| profile(im, src));
            let body_w = v.get(7).and_then(|b| b.parse::<f32>().ok());
            cells[row * COLS + col] = Some(Part { tex: ti, src, mean, prof, body_w });
        }
        }
        Parts { texs, cells }
    }

    /// The parts row for a body (Utahraptor's come from its own sheet, utahraptor.png).
    pub fn row(body: Body) -> Option<usize> {
        Some(match body {
            Body::Dryosaurus => 0,
            Body::Parasaurolophus => 1,
            Body::Oviraptor => 2,
            Body::Troodon => 3,
            Body::Ankylosaurus => 4,
            Body::Baryonyx => 5,
            Body::Brachiosaurus => 6,
            Body::Deinonychus => 7,
            Body::Trex => 8,
            Body::Velociraptor => 9,
            Body::Psittacosaurus => 10,
            Body::Utahraptor => 11,
            // (wave 2 and 3, Jon's new sheet)
            Body::Triceratops => 12,
            Body::Stegosaurus => 13,
            Body::Pachycephalosaurus => 14,
            Body::Struthiomimus => 15,
            Body::Carnotaurus => 16,
            Body::Deinosuchus => 17,
            Body::Protoceratops => 18,
        })
    }

    pub fn get(&self, row: usize, col: usize) -> Option<Part> {
        self.cells.get(row * COLS + col).copied().flatten()
    }
}

/// Load the parts once (call after the window is up).
pub fn init() {
    if std::env::var("ISLA_ART").map_or(false, |v| v == "classic") {
        PARTS_ON.store(false, Ordering::Relaxed);
    }
    PARTS.with(|p| *p.borrow_mut() = Some(Parts::load()));
}

pub fn enabled() -> bool {
    PARTS_ON.load(Ordering::Relaxed)
}

pub fn toggle() -> bool {
    let on = !enabled();
    PARTS_ON.store(on, Ordering::Relaxed);
    on
}

/// Run `f` with the loaded parts, if any.
pub fn with<R>(f: impl FnOnce(&Parts) -> R) -> Option<R> {
    PARTS.with(|p| p.borrow().as_ref().map(f))
}
