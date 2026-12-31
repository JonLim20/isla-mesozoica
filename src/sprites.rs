// Sprite sheets from the person's pixel art pack. The sheets have transparent backgrounds with sprites
// laid out loosely in rows under a title banner, so each sprite is found by its outline (connected
// non-transparent pixels), and sprites are grouped into rows from top to bottom, left to right.

use macroquad::prelude::*;

pub struct Sheet {
    pub tex: Texture2D,
    pub rows: Vec<Vec<Rect>>,
}

impl Sheet {
    /// Load a sheet, ignoring everything above `top` (the banner).
    pub fn load(bytes: &[u8], top: u32) -> Sheet {
        Sheet::load_keep(bytes, top).0
    }

    /// Load a sheet and keep its pixels too (for building soft-edged tiles).
    pub fn load_keep(bytes: &[u8], top: u32) -> (Sheet, Image) {
        let img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("sprite sheet");
        let rows = find_sprites(&img, top);
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        (Sheet { tex, rows }, img)
    }

    /// Load a sheet laid out on a fixed grid of `cell` x `cell` pixel cells (the small-game sheets).
    pub fn load_grid(bytes: &[u8], cell: u32) -> Sheet {
        let img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("sprite sheet");
        let (cols, rows) = (img.width as u32 / cell, img.height as u32 / cell);
        let rows = (0..rows).map(|r| (0..cols).map(|c| Rect::new((c * cell) as f32, (r * cell) as f32, cell as f32, cell as f32)).collect()).collect();
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        Sheet { tex, rows }
    }

    /// Draw a sprite centred on (x, y), `size` across, turned by `rot` radians.
    pub fn draw_rotated(&self, r: Rect, x: f32, y: f32, size: f32, rot: f32, tint: Color) {
        draw_texture_ex(&self.tex, x - size * 0.5, y - size * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(size, size)), source: Some(r), rotation: rot, ..Default::default() });
    }

    /// Sprite `i` of row `r` (wrapping), or None if the row doesn't exist.
    pub fn get(&self, r: usize, i: usize) -> Option<Rect> {
        let row = self.rows.get(r)?;
        if row.is_empty() {
            return None;
        }
        Some(row[i % row.len()])
    }

    /// A pick from a range of a row (inclusive), by a hash.
    pub fn pick(&self, r: usize, from: usize, to: usize, h: u32) -> Option<Rect> {
        let row = self.rows.get(r)?;
        if row.is_empty() {
            return None;
        }
        let to = to.min(row.len() - 1);
        let from = from.min(to);
        Some(row[from + (h as usize) % (to - from + 1)])
    }

    /// Draw a sprite with its bottom centre at (x, y), `h` pixels tall.
    pub fn draw_standing(&self, r: Rect, x: f32, y: f32, h: f32, tint: Color) {
        let w = h * r.w / r.h;
        draw_texture_ex(&self.tex, x - w * 0.5, y - h, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(r), ..Default::default() });
    }

    /// Draw a sprite centred on (x, y), `size` pixels across its larger side.
    pub fn draw_centred(&self, r: Rect, x: f32, y: f32, size: f32, tint: Color) {
        let k = size / r.w.max(r.h);
        let (w, h) = (r.w * k, r.h * k);
        draw_texture_ex(&self.tex, x - w * 0.5, y - h * 0.5, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(r), ..Default::default() });
    }

    /// Draw the inner part of a ground tile (its drawn border trimmed off) into a square.
    pub fn draw_tile(&self, r: Rect, x: f32, y: f32, size: f32, tint: Color) {
        let inset = r.w.min(r.h) * 0.12;
        let src = Rect::new(r.x + inset, r.y + inset, r.w - inset * 2.0, r.h - inset * 2.0);
        draw_texture_ex(&self.tex, x, y, tint, DrawTextureParams { dest_size: Some(vec2(size, size)), source: Some(src), ..Default::default() });
    }
}

/// Row sizes of each sheet, without a window (for checking the cut-out).
pub fn report() -> String {
    let sheets: [(&str, &[u8], u32); 6] = [
        ("ground", include_bytes!("../assets/sprites/ground.png"), 212),
        ("grass", include_bytes!("../assets/sprites/grass.png"), 218),
        ("water", include_bytes!("../assets/sprites/water.png"), 218),
        ("trees", include_bytes!("../assets/sprites/trees.png"), 222),
        ("plants", include_bytes!("../assets/sprites/plants.png"), 212),
        ("rocks", include_bytes!("../assets/sprites/rocks.png"), 175),
    ];
    let mut s = String::new();
    for (name, bytes, top) in sheets {
        let img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("sheet");
        let rows = find_sprites(&img, top);
        s += &format!("{}: {} rows\n", name, rows.len());
        for (i, r) in rows.iter().enumerate() {
            let sizes: Vec<String> = r.iter().map(|q| format!("{:.0}x{:.0}@{:.0},{:.0}", q.w, q.h, q.x, q.y)).collect();
            s += &format!("  row {} ({}): {}\n", i, r.len(), sizes.join(" "));
        }
    }
    s
}

fn find_sprites(img: &Image, top: u32) -> Vec<Vec<Rect>> {
    let w = img.width as usize;
    let h = img.height as usize;
    let alpha = |x: usize, y: usize| img.bytes[(y * w + x) * 4 + 3];
    let mut seen = vec![false; w * h];
    let mut boxes: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut stack = Vec::new();
    for y0 in (top as usize)..h {
        for x0 in 0..w {
            let i = y0 * w + x0;
            if seen[i] || alpha(x0, y0) < 40 {
                continue;
            }
            // flood fill one connected shape
            let (mut minx, mut miny, mut maxx, mut maxy) = (x0, y0, x0, y0);
            let mut count = 0usize;
            seen[i] = true;
            stack.push((x0, y0));
            while let Some((x, y)) = stack.pop() {
                count += 1;
                minx = minx.min(x);
                maxx = maxx.max(x);
                miny = miny.min(y);
                maxy = maxy.max(y);
                let mut try_push = |nx: usize, ny: usize| {
                    let j = ny * w + nx;
                    if !seen[j] && alpha(nx, ny) >= 40 {
                        seen[j] = true;
                        stack.push((nx, ny));
                    }
                };
                if x > 0 {
                    try_push(x - 1, y);
                }
                if x + 1 < w {
                    try_push(x + 1, y);
                }
                if y > top as usize {
                    try_push(x, y - 1);
                }
                if y + 1 < h {
                    try_push(x, y + 1);
                }
            }
            if count >= 30 {
                boxes.push((minx, miny, maxx, maxy));
            }
        }
    }
    // merge pieces of the same sprite (leaves, petals) that sit close together
    let gap = 6usize;
    loop {
        let mut merged = false;
        'outer: for i in 0..boxes.len() {
            for j in (i + 1)..boxes.len() {
                let a = boxes[i];
                let b = boxes[j];
                if a.0 <= b.2 + gap && b.0 <= a.2 + gap && a.1 <= b.3 + gap && b.1 <= a.3 + gap {
                    boxes[i] = (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3));
                    boxes.remove(j);
                    merged = true;
                    break 'outer;
                }
            }
        }
        if !merged {
            break;
        }
    }
    let mut rects: Vec<Rect> = boxes
        .iter()
        .filter(|b| b.2 - b.0 >= 14 && b.3 - b.1 >= 14)
        .map(|b| Rect::new(b.0 as f32, b.1 as f32, (b.2 - b.0 + 1) as f32, (b.3 - b.1 + 1) as f32))
        .collect();
    // group into rows by vertical centre
    rects.sort_by(|a, b| (a.y + a.h * 0.5).partial_cmp(&(b.y + b.h * 0.5)).unwrap());
    let mut rows: Vec<Vec<Rect>> = Vec::new();
    let mut last_cy = f32::MIN;
    for r in rects {
        let cy = r.y + r.h * 0.5;
        if rows.is_empty() || cy - last_cy > 45.0 {
            rows.push(Vec::new());
            last_cy = cy;
        }
        rows.last_mut().unwrap().push(r);
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
    }
    rows
}

/// Ground tiles re-made with soft, irregular edges, so neighbouring tiles overlap and blend into each
/// other instead of meeting at straight seams. Same row/index layout as the sheets they come from.
pub struct SoftTiles {
    pub tex: Texture2D,
    /// [sheet 0 ground, 1 grass][row][index]
    pub rects: [Vec<Vec<Rect>>; 2],
}

/// Pixels per soft tile in the atlas.
const SOFT_PX: usize = 80;

impl SoftTiles {
    fn build(sheets: [(&Sheet, &Image); 2]) -> SoftTiles {
        let count: usize = sheets.iter().map(|(s, _)| s.rows.iter().map(|r| r.len()).sum::<usize>()).sum();
        let cols = 12usize;
        let rows_n = (count + cols - 1) / cols;
        let (aw, ah) = (cols * SOFT_PX, rows_n.max(1) * SOFT_PX);
        let mut bytes = vec![0u8; aw * ah * 4];
        let mut rects: [Vec<Vec<Rect>>; 2] = [Vec::new(), Vec::new()];
        let mut slot = 0usize;
        for (k, (sheet, img)) in sheets.iter().enumerate() {
            let iw = img.width as usize;
            for row in &sheet.rows {
                let mut out_row = Vec::new();
                for r in row {
                    let (ax, ay) = ((slot % cols) * SOFT_PX, (slot / cols) * SOFT_PX);
                    let inset = r.w.min(r.h) * 0.12;
                    let (sx0, sy0, sw, sh) = (r.x + inset, r.y + inset, r.w - inset * 2.0, r.h - inset * 2.0);
                    for j in 0..SOFT_PX {
                        for i in 0..SOFT_PX {
                            let u = (i as f32 + 0.5) / SOFT_PX as f32;
                            let v = (j as f32 + 0.5) / SOFT_PX as f32;
                            let sx = (sx0 + u * sw) as usize;
                            let sy = (sy0 + v * sh) as usize;
                            let si = (sy * iw + sx) * 4;
                            // a rounded-square blob whose rim wobbles, fading out towards the edge
                            let (du, dv) = ((2.0 * u - 1.0).abs(), (2.0 * v - 1.0).abs());
                            let d = (du.powf(3.0) + dv.powf(3.0)).powf(1.0 / 3.0);
                            let wobble = (value_noise(u * 5.0 + slot as f32 * 3.1, v * 5.0) - 0.5) * 0.22;
                            let t = ((d + wobble - 0.5) / 0.48).clamp(0.0, 1.0);
                            let feather = 1.0 - t * t * (3.0 - 2.0 * t);
                            let di = ((ay + j) * aw + ax + i) * 4;
                            bytes[di..di + 3].copy_from_slice(&img.bytes[si..si + 3]);
                            bytes[di + 3] = (img.bytes[si + 3] as f32 * feather) as u8;
                        }
                    }
                    out_row.push(Rect::new(ax as f32, ay as f32, SOFT_PX as f32, SOFT_PX as f32));
                    slot += 1;
                }
                rects[k].push(out_row);
            }
        }
        let tex = Texture2D::from_rgba8(aw as u16, ah as u16, &bytes);
        tex.set_filter(FilterMode::Nearest);
        SoftTiles { tex, rects }
    }

    /// Tile `i` of `row` from sheet 0 (ground) or 1 (grass), picked by a hash within [from, to].
    pub fn pick(&self, sheet: usize, row: usize, from: usize, to: usize, h: u32) -> Option<Rect> {
        let r = self.rects[sheet].get(row)?;
        if r.is_empty() {
            return None;
        }
        let to = to.min(r.len() - 1);
        let from = from.min(to);
        Some(r[from + (h as usize) % (to - from + 1)])
    }

    /// Draw a soft tile centred on (x, y), `size` across, optionally mirrored.
    pub fn draw(&self, r: Rect, x: f32, y: f32, size: f32, flip: (bool, bool), tint: Color) {
        draw_texture_ex(
            &self.tex,
            x - size * 0.5,
            y - size * 0.5,
            tint,
            DrawTextureParams { dest_size: Some(vec2(size, size)), source: Some(r), flip_x: flip.0, flip_y: flip.1, ..Default::default() },
        );
    }
}

/// Smooth 2-D value noise in 0..1 (for wobbly tile rims).
fn value_noise(x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let h = |a: f32, b: f32| (hash2(a as i32, b as i32) & 0xffff) as f32 / 65535.0;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b, c, d) = (h(x0, y0), h(x0 + 1.0, y0), h(x0, y0 + 1.0), h(x0 + 1.0, y0 + 1.0));
    let top = a + (b - a) * s(fx);
    let bot = c + (d - c) * s(fx);
    top + (bot - top) * s(fy)
}

/// All the sheets the map uses.
pub struct Sprites {
    pub ground: Sheet,
    pub grass: Sheet,
    pub water: Sheet,
    pub trees: Sheet,
    pub plants: Sheet,
    pub rocks: Sheet,
    pub soft: SoftTiles,
    /// (wave 1) Small game: the animals (64 px cells) and their homes (128 px cells).
    pub small_animals: Sheet,
    /// The broken portal (tools/cut_portal.py): the whole of it, and beside that its arch and pillars alone.
    pub portal: Texture2D,
    /// The same repaired and at work: the whole, its arch, and what shines on it.
    pub portal_on: Texture2D,
    pub small_homes: Sheet,
}

impl Sprites {
    pub fn load() -> Sprites {
        let (ground, ground_img) = Sheet::load_keep(include_bytes!("../assets/sprites/ground.png"), 212);
        let (grass, grass_img) = Sheet::load_keep(include_bytes!("../assets/sprites/grass.png"), 218);
        let soft = SoftTiles::build([(&ground, &ground_img), (&grass, &grass_img)]);
        Sprites {
            ground,
            grass,
            water: Sheet::load(include_bytes!("../assets/sprites/water.png"), 218),
            trees: Sheet::load(include_bytes!("../assets/sprites/trees.png"), 222),
            plants: Sheet::load(include_bytes!("../assets/sprites/plants.png"), 212),
            rocks: Sheet::load(include_bytes!("../assets/sprites/rocks.png"), 175),
            soft,
            small_animals: Sheet::load_grid(include_bytes!("../assets/sprites/small_game_animals.png"), 64),
            portal_on: {
                let tex = Texture2D::from_file_with_format(include_bytes!("../assets/sprites/portal_on.png"), Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Linear);
                tex
            },
            portal: {
                let tex = Texture2D::from_file_with_format(include_bytes!("../assets/sprites/portal.png"), Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Linear);
                tex
            },
            small_homes: Sheet::load_grid(include_bytes!("../assets/sprites/small_game_homes.png"), 128),
        }
    }

    pub fn summary(&self) -> String {
        let row_sizes = |s: &Sheet| s.rows.iter().map(|r| r.len().to_string()).collect::<Vec<_>>().join(",");
        format!(
            "ground [{}]  grass [{}]  water [{}]  trees [{}]  plants [{}]  rocks [{}]",
            row_sizes(&self.ground),
            row_sizes(&self.grass),
            row_sizes(&self.water),
            row_sizes(&self.trees),
            row_sizes(&self.plants),
            row_sizes(&self.rocks)
        )
    }
}

/// A small deterministic hash for picking tile and sprite variants.
pub fn hash2(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 12;
    h
}
