// The animal the Poacher is after (Jon, 31 Dec 2026): marked with E from as far off as he can see it, it leaves tracks he can follow, until
// he holds E to let it be or comes upon its body. One at a time. It only watches: the island goes on just as it would without.
// Numbers with a * are guesses to be tuned in play. How it looks is in quarry_ui.rs.

use super::*;

/// How long a track lasts*, and how much sooner rain washes it out.
pub const LASTS: f32 = DAY_SECONDS * 0.5;
const WASH: f32 = 3.0;
/// The most that are kept.
const MOST: usize = 900;
/// How near the mouse must be to an animal, past its body.
const POINTS: f32 = 22.0;
/// So near to its body he has found it.
const FOUND: f32 = 80.0;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Track {
    pub x: f32,
    pub y: f32,
    /// Which way it was going.
    pub a: f32,
    #[serde(default)]
    pub age: f32,
    #[serde(default)]
    pub blood: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Quarry {
    pub id: u32,
    pub sp: usize,
    /// Its radius, for the size of its feet.
    #[serde(default)]
    pub r: f32,
    /// Where it was last.
    #[serde(default)]
    pub at: (f32, f32),
    #[serde(default)]
    pub tracks: Vec<Track>,
}

impl Quarry {
    /// From one track to the next.
    fn stride(&self) -> f32 {
        16.0 + self.r * 1.3
    }
}

impl World {
    /// The animal at a place he points to, if he can see it and it can be marked: any but men and hunter killers.
    pub fn pointed_at(&self, x: f32, y: f32) -> Option<u32> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none() && !s.kit.asleep && s.bag().is_some())?;
        let mut near = Vec::new();
        self.creature_grid.query(x, y, 140.0, &mut near);
        near.iter()
            .filter_map(|&j| self.creatures.get(j as usize))
            .filter(|c| c.alive && c.id != s.id && !self.is_a_man(c.id) && !self.is_killer(c.id))
            .map(|c| (dist(c.x, c.y, x, y) - c.radius(), c))
            .filter(|q| q.0 < POINTS && !self.lies_hidden(q.1) && self.spy_sees(q.1.x, q.1.y, q.1.radius() * q.1.draw_scale()))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|q| q.1.id)
    }

    /// A step of the hunt: E's part in it, and the tracks.
    pub(super) fn tend_quarry(&mut self, s: &mut Spy, c: &Creature, o: &Orders, dt: f32) {
        let Some(g) = s.kit.bag.as_mut() else { return };
        let mut said = None;
        if o.unmark {
            if let Some(q) = g.quarry.take() {
                said = Some(("weapon_switch", format!("You let the {} go.", SPECIES[q.sp].name)));
            }
        } else if let Some(q) = o.mark.filter(|&id| g.quarry.as_ref().map_or(true, |q| q.id != id)).and_then(|id| self.get(id)) {
            g.quarry = Some(Quarry { id: q.id, sp: q.sp, r: q.radius(), at: (q.x, q.y), tracks: vec![Track { x: q.x, y: q.y, a: q.heading, age: 0.0, blood: q.bleed_t > 0.0 }] });
            said = Some(("locator_lock", format!("{} marked. You can follow its tracks. Hold [E] to stop.", SPECIES[q.sp].name)));
        }
        if let Some(q) = g.quarry.as_mut() {
            let wash = if self.weather == Weather::Monsoon { WASH } else { 1.0 };
            q.tracks.iter_mut().for_each(|t| t.age += dt * wash);
            // (they lie in order of age)
            let old = q.tracks.iter().take_while(|t| t.age > LASTS).count().max(q.tracks.len().saturating_sub(MOST));
            q.tracks.drain(..old);
            if let Some(b) = self.get(q.id) {
                (q.at, q.r) = ((b.x, b.y), b.radius());
                let last = q.tracks.last().map(|t| (t.x, t.y));
                if last.map_or(true, |l| dist(l.0, l.1, b.x, b.y) > q.stride()) && self.terrain.is_land(b.x, b.y) && self.terrain.depth_at(b.x, b.y) <= 0.08 {
                    let a = last.filter(|l| dist(l.0, l.1, b.x, b.y) < q.stride() * 3.0).map_or(b.heading, |l| (b.y - l.1).atan2(b.x - l.0));
                    q.tracks.push(Track { x: b.x, y: b.y, a, age: 0.0, blood: b.bleed_t > 0.0 });
                }
            } else if dist(q.at.0, q.at.1, c.x, c.y) < FOUND && !self.wall_between(q.at.0, q.at.1, c.x, c.y) {
                said = Some(("scan_found", format!("The {} you were after is dead. Its tracks end here.", SPECIES[q.sp].name)));
                g.quarry = None;
            }
        }
        if let Some((cue, words)) = said {
            s.cue(cue, 0.4);
            s.note(words);
        }
    }

    /// For pictures (`ISLA_SPY=quarry`): a Triceratops that he marked and that has walked on, hurt, over the last stretch.
    pub fn stage_quarry(&mut self) {
        self.stage_poacher("egg");
        let Some((x, y)) = self.spy.as_ref().map(|s| (s.x, s.y)) else { return };
        self.creatures.retain(|c| c.sp != UTAH || dist(c.x, c.y, x, y) > 400.0);
        self.rebuild_index();
        let id = self.spawn(TRIC, x + 330.0, y + 70.0, 1.0, true, None);
        let c = self.creatures.last_mut().unwrap();
        c.age = c.def().growth_s() * 1.4;
        c.health = c.max_health();
        let r = c.radius();
        self.rebuild_index();
        let Some(s) = self.spy.as_mut() else { return };
        s.aim = 0.2;
        let mut q = Quarry { id, sp: TRIC, r, at: (x + 330.0, y + 70.0), tracks: Vec::new() };
        let place = |k: f32| (x - 130.0 + 460.0 * k, y + 70.0 + 50.0 * (k * 6.3).sin());
        let n = (470.0 / q.stride()) as usize;
        for j in 0..n {
            let (a, b) = (place(j as f32 / n as f32), place((j + 1) as f32 / n as f32));
            q.tracks.push(Track { x: a.0, y: a.1, a: (b.1 - a.1).atan2(b.0 - a.0), age: LASTS * 0.7 * (1.0 - j as f32 / n as f32), blood: j * 3 > n * 2 });
        }
        let g = s.kit.bag.as_mut().unwrap();
        g.quarry = Some(q);
        g.tale.iter_mut().for_each(|t| t.eggs.clear());
    }
}
