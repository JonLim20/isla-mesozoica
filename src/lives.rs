// The register of lives: every birth, clutch and death on the island, written to a file for studies of who gets to
// reproduce (`ISLA_LIVES=<file>` with `--soak`; read with `tools/selection_study.py`). It only watches: it rolls no
// dice and no animal reads it, so an island runs exactly the same with it as without.

use super::*;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

static BOOK: OnceLock<Option<Mutex<std::io::BufWriter<std::fs::File>>>> = OnceLock::new();

fn write(line: impl FnOnce() -> String) {
    let book = BOOK.get_or_init(|| std::env::var("ISLA_LIVES").ok().map(|p| Mutex::new(std::io::BufWriter::new(std::fs::File::create(p).expect("ISLA_LIVES: can't write there")))));
    if let Some(b) = book {
        writeln!(b.lock().unwrap(), "{}", line()).ok();
    }
}

/// B: an animal's life begins on the island. `how` is F (one of the first), W (washed ashore) or H (hatched, from `nest`).
pub fn begins(t: f32, c: &Creature, how: char, nest: u32) {
    write(|| {
        let s = c.stats.map(|v| v.to_string()).join(",");
        let m = c.temper.map(|v| v.to_string()).join(",");
        let l = &c.look;
        format!("B,{t},{},{},{how},{nest},{},{},{},{},{s},{m},{},{},{},{},{},{},{},{}", c.id, c.sp, c.male as u8, c.age, c.generation, c.adult_scale, l.hue, l.light, l.tail, l.head, l.neck, l.crest, c.x, c.y)
    });
}

/// C: a clutch is laid.
pub fn clutch(t: f32, nest: u32, father: &Creature, mother: &Creature, eggs: usize) {
    write(|| format!("C,{t},{nest},{},{},{},{eggs},{},{}", father.sp, mother.id, father.id, mother.age, father.age));
}

/// D: a life ends.
pub fn ends(t: f32, c: &Creature) {
    write(|| format!("D,{t},{},{},{},{},{}", c.id, c.sp, c.age, c.growth(), c.cause));
}

impl World {
    /// The first animals.
    pub fn register_first(&self) {
        for c in &self.creatures {
            begins(self.time, c, 'F', 0);
        }
    }
    /// S: once an hour, each grown animal young enough to breed: which of the things breeding needs it has.
    /// Fields: time, id, species, male, in season, rested since its last clutch, fed (over 55, or 52 for a female), room.
    pub fn register_hour(&self) {
        for c in self.creatures.iter().filter(|c| c.alive && c.is_adult() && c.age <= c.def().breed_max_s()) {
            write(|| {
                let fed = c.hunger > if c.male { 55.0 } else { 52.0 };
                format!("S,{},{},{},{},{},{},{},{}", self.time, c.id, c.sp, c.male as u8, self.breeding_season_ok(c.sp) as u8, (c.breed_cd <= 0.0 && c.nest.is_none()) as u8, fed as u8, self.breeding_room(c) as u8)
            });
        }
    }
    /// E: the end of the run.
    pub fn register_close(&self) {
        write(|| format!("E,{}", self.time));
        if let Some(Some(b)) = BOOK.get() {
            b.lock().unwrap().flush().ok();
        }
    }
}
