// The island's recorded past, for the History window (J): head counts per species once per in-game day,
// births and deaths between those samples, and running tallies of how and when animals died and who
// killed whom.
//
// It is kept outside the main save body: `save_game` writes it after the (meta, world) pair, so saves made
// before this existed still load (their history simply starts on the day they are loaded), and older
// builds can still load new saves (bincode ignores the extra bytes at the end).

use crate::species::NSP;
use serde::{Deserialize, Serialize};

/// Causes of death, in the order the History window shows them. Anything not listed counts as "other".
pub const CAUSES: [&str; NCAUSE] = ["predation", "starvation", "thirst", "wounds", "old age", "a rival T. rex", "killed by its prey", "other"];
pub const CAUSE_LABELS: [&str; NCAUSE] = ["Predation", "Starvation", "Thirst", "Wounds", "Old age", "Rival rex", "By prey", "Other"];
pub const NCAUSE: usize = 8;
pub const OLD_AGE: usize = 4;

/// Above this many samples, neighbouring samples are merged in pairs (each then covers twice as many
/// days), so a long game's history stays small in memory and in the save.
const MAX_POINTS: usize = 1200;

pub fn cause_index(cause: &str) -> usize {
    CAUSES.iter().position(|&c| c == cause).unwrap_or(NCAUSE - 1)
}

/// One sample: head counts on `day`, and births and deaths since the previous sample.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct DayPoint {
    pub day: u32,
    pub counts: [u32; NSP],
    pub births: [u32; NSP],
    pub deaths: [u32; NSP],
}

/// A species dying out or coming back (migrants can return a lost species to the island).
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Event {
    pub day: u32,
    pub sp: usize,
    pub extinct: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct History {
    pub started: bool,
    pub start_day: u32,
    /// Days per sample (1, then 2, 4, ... as a long history is compacted).
    pub span: u32,
    pub points: Vec<DayPoint>,
    /// Births and deaths since the last sample.
    pend_births: [u32; NSP],
    pend_deaths: [u32; NSP],
    /// Deaths by species and cause.
    pub deaths: [[u32; NCAUSE]; NSP],
    /// Kills: [killer species][victim species]. Counts kills by hunters, rival T. rex fights, and prey
    /// that killed the hunter attacking it.
    pub kills: [[u32; NSP]; NSP],
    /// Deaths before reaching adult size.
    pub juv_deaths: [u32; NSP],
    /// Sums of age at death (days) and of age as a share of the species' lifespan, per species.
    pub age_days: [f64; NSP],
    pub age_frac: [f64; NSP],
    pub births: [u32; NSP],
    /// Animals that washed ashore (migrants), per species.
    pub arrivals: [u32; NSP],
    /// Highest and lowest head counts seen, with the day.
    pub peak: [(u32, u32); NSP],
    pub low: [(u32, u32); NSP],
    pub events: Vec<Event>,
}

impl History {
    /// Start recording from `day` (a new island, or a save loaded without history).
    pub fn begin(&mut self, day: u32, counts: [u32; NSP]) {
        *self = History { started: true, start_day: day, span: 1, ..Default::default() };
        self.points.push(DayPoint { day, counts, ..Default::default() });
        for sp in 0..NSP {
            self.peak[sp] = (counts[sp], day);
            self.low[sp] = (counts[sp], day);
        }
    }

    pub fn on_birth(&mut self, sp: usize) {
        self.births[sp] += 1;
        self.pend_births[sp] += 1;
    }

    pub fn on_death(&mut self, sp: usize, cause: &str, juvenile: bool, age_days: f32, life_frac: f32) {
        self.deaths[sp][cause_index(cause)] += 1;
        self.pend_deaths[sp] += 1;
        if juvenile {
            self.juv_deaths[sp] += 1;
        }
        self.age_days[sp] += age_days as f64;
        self.age_frac[sp] += life_frac as f64;
    }

    pub fn on_arrival(&mut self, sp: usize, n: u32) {
        self.arrivals[sp] += n;
    }

    pub fn on_kill(&mut self, killer: usize, victim: usize) {
        self.kills[killer][victim] += 1;
    }

    /// A new day has begun: take the day's sample.
    pub fn new_day(&mut self, day: u32, counts: [u32; NSP]) {
        if !self.started {
            self.begin(day, counts);
            return;
        }
        let prev = self.points.last().map_or([0; NSP], |p| p.counts);
        for sp in 0..NSP {
            let n = counts[sp];
            if n > self.peak[sp].0 {
                self.peak[sp] = (n, day);
            }
            if n < self.low[sp].0 {
                self.low[sp] = (n, day);
            }
            if n == 0 && prev[sp] > 0 {
                self.events.push(Event { day, sp, extinct: true });
            } else if n > 0 && prev[sp] == 0 && self.events.iter().any(|e| e.sp == sp) {
                self.events.push(Event { day, sp, extinct: false });
            }
        }
        let last_day = self.points.last().map_or(0, |p| p.day);
        if day < last_day + self.span {
            return; // (only once compacted: wait for this sample's whole span)
        }
        self.points.push(DayPoint { day, counts, births: self.pend_births, deaths: self.pend_deaths });
        self.pend_births = [0; NSP];
        self.pend_deaths = [0; NSP];
        if self.points.len() > MAX_POINTS {
            self.compact();
        }
    }

    /// Merge samples in pairs (keeping the first, which marks where the record begins).
    fn compact(&mut self) {
        let mut out = Vec::with_capacity(self.points.len() / 2 + 2);
        out.push(self.points[0]);
        let mut i = 1;
        while i < self.points.len() {
            let mut p = self.points[i];
            if let Some(q) = self.points.get(i + 1) {
                for sp in 0..NSP {
                    p.births[sp] += q.births[sp];
                    p.deaths[sp] += q.deaths[sp];
                }
                p.day = q.day;
                p.counts = q.counts;
            }
            out.push(p);
            i += 2;
        }
        self.points = out;
        self.span *= 2;
    }

    pub fn total_deaths(&self, sp: usize) -> u32 {
        self.deaths[sp].iter().sum()
    }

    /// A balance summary for test runs: per species, the lowest count, average counts early and late,
    /// the share of days below its minimum and below a quarter of it (near extinction), and births,
    /// deaths and arrivals.
    pub fn report(&self, min_pop: &[usize; NSP], names: &[&str; NSP]) -> String {
        let mut o = String::from("species          min  mean(first 200d) mean(last 200d)  days<min  days<min/4  births deaths arrived\n");
        let n = self.points.len().max(1);
        for sp in 0..NSP {
            let s: Vec<u32> = self.points.iter().map(|p| p.counts[sp]).collect();
            let mean = |v: &[u32]| v.iter().sum::<u32>() as f32 / v.len().max(1) as f32;
            let k = s.len().min(200);
            let below = s.iter().filter(|&&c| (c as usize) < min_pop[sp]).count();
            let crit = s.iter().filter(|&&c| (c as f32) < min_pop[sp] as f32 * 0.25).count();
            o += &format!(
                "SUMMARY {:14} {:4} {:8.1} {:8.1} {:6.0}% {:6} {:7} {:6} {:5}\n",
                names[sp],
                s.iter().copied().min().unwrap_or(0),
                mean(&s[..k]),
                mean(&s[s.len() - k..]),
                below as f32 * 100.0 / n as f32,
                crit,
                self.births[sp],
                self.total_deaths(sp),
                self.arrivals[sp]
            );
        }
        o
    }
}
