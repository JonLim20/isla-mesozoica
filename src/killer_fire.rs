// What fire is to a hunter killer (Jon, 27 Dec 2026: they fear it and burn). It keeps well clear of flames, breaks off a fight that they
// come near, goes round them if there is a way and waits if there is none. Its armour takes some of the heat and none of the fear. Where
// nothing burns this does nothing, and it throws none of the hunters' dice.
//
// And what a fire tells it (Jon, 28 Dec 2026): it sees a wildfire break out from anywhere on the island, and thinks that he may have lit
// it. If it is sure that he is somewhere else, it pays it no heed.

use super::*;
use crate::sim::wildfire::{Wildfire, BURN_HEALS};

/// How near it lets flames come, and how far ahead it looks for them on its way.
const KEEPS_FROM: f32 = 170.0;
const LOOKS_AHEAD: f32 = 270.0;
/// The share of a fire's harm that its armour lets through, and the worst its burns get.
const ARMOUR: f32 = 0.6;
const WORST_BURN: f32 = 0.6;
/// Its burns heal this many times as fast as an animal's.
const MENDS: f32 = 3.0;
/// How near to where a fire was lit he is thought to have been, and how near it must go to have been there to see (it can't go into it).
const LIT_FROM: f32 = 130.0;
pub(super) const HAS_BEEN: f32 = 300.0;
/// It is sure that he is elsewhere if this share of its guesses lie within `ABOUT` of one place, and the fire doesn't; or if it knew
/// where he was, and he can't have got to the fire since at `GETS_ABOUT` (a little over a walk: he can't run all the way).
const SURE: f32 = 0.5;
const ABOUT: f32 = 1500.0;
const GETS_ABOUT: f32 = 55.0;
const NOT_THERE: f32 = 600.0;

impl World {
    /// Flames have it: `share` of a creature's health, before its armour.
    pub(in crate::sim) fn sear_killer(&mut self, i: usize, share: f32) {
        let lost = VIGOUR * share * ARMOUR;
        let c = &mut self.creatures[i];
        c.health -= lost;
        c.burn = (c.burn + share * ARMOUR * 1.3).min(WORST_BURN);
        c.hurt_t = c.hurt_t.max(0.3);
        if c.health <= 0.0 {
            c.alive = false;
            c.cause = "fire";
        }
        let (c, now) = (*c, self.time);
        let Some(h) = self.hunt.as_mut() else { return };
        // (so that it isn't put down to a bite)
        let mut first = false;
        if let Some(k) = h.killers.iter_mut().find(|k| k.id == c.id) {
            k.arms.last -= lost;
            k.nap = 0.0;
            first = k.arms.voice_t <= 0.0;
            if first {
                k.arms.voice_t = 1.0;
            }
        }
        h.file(c.id).harmed(lost, false);
        if first {
            h.jot(now, &c, "burnt", format!("health {:.0}", c.health), (c.x, c.y));
            self.says("killer_hurt", 0.9, c.x, c.y, 1400.0);
        }
    }

    /// Once a second: has a wildfire broken out that hunter `k` hasn't thought about yet? However far off it is, it sees it, unless it
    /// sleeps; then it sees it when it wakes, if it still burns.
    pub(super) fn sees_blazes(&mut self, h: &mut Hunt, k: usize, c: &Creature) {
        if self.wild.quiet() {
            return;
        }
        for (x, y, at) in self.wild.lit.clone() {
            let q = &mut h.killers[k];
            if q.wits.knows(Sign::Wildfire, x, y) {
                continue;
            }
            q.wits.notes(Sign::Wildfire, x, y);
            // (it has heard of him since)
            if q.lead.map_or(false, |l| l.at > at + 2.0) {
                continue;
            }
            if self.sure_elsewhere(q, x, y, at) {
                h.jot(self.time, c, "ignores", "a wildfire: sure he is elsewhere", (x, y));
                h.tell(self.time, c.id, "Saw a wildfire break out, but was sure you were somewhere else.".into());
                continue;
            }
            self.learn(h, k, Clue { what: Sign::Wildfire, x, y, err: LIT_FROM, at, head: None });
        }
    }

    /// Whether it feels strongly that he wasn't at a place at a time. (By its own clues and guesses alone.)
    pub(in crate::sim) fn sure_elsewhere(&self, k: &Killer, x: f32, y: f32, at: f32) -> bool {
        let saw = k.seen.map(|g| (g.x, g.y, 0.0, g.at));
        let told = k.lead.filter(|l| l.what.trust() >= 0.9).map(|l| (l.x, l.y, l.err, l.at));
        if [saw, told].iter().flatten().any(|p| dist(p.0, p.1, x, y) > NOT_THERE + p.2 + (at - p.3).abs() * GETS_ABOUT) {
            return true;
        }
        let n = k.guesses.len() as f32;
        k.guesses.iter().step_by(6).any(|m| dist(m.x, m.y, x, y) > ABOUT && k.guesses.iter().filter(|g| dist(g.x, g.y, m.x, m.y) < ABOUT).count() as f32 >= n * SURE)
    }

    /// Whether flames lie on the straight way from `c` towards `a`, as far as `far`.
    fn fire_ahead(&self, c: &Creature, a: f32, far: f32) -> bool {
        (1..=(far / 30.0) as i32).any(|n| self.wild.flames_at(c.x + a.cos() * 30.0 * n as f32, c.y + a.sin() * 30.0 * n as f32))
    }

    /// Fire near it. True while it is getting away from flames, and does nothing else.
    pub(super) fn minds_fire(&mut self, k: &mut Killer, c: &mut Creature, dt: f32) -> bool {
        if c.burn > 0.0 {
            c.burn = (c.burn - dt * MENDS / BURN_HEALS).max(0.0);
        }
        if self.wild.quiet() {
            return false;
        }
        let makes_for = |k: &mut Killer, p: (f32, f32)| {
            (k.aside, k.arms.aside_t, k.pause) = (Some(p), 0.5, 0.0);
            (k.arms.beam, k.arms.rush, k.nap) = (None, 0.0, 0.0);
        };
        // out of a burning building
        if !self.wild.houses.is_empty() {
            if let Some(nav) = self.nav.clone() {
                if nav.room_at(c.x, c.y).map_or(false, |r| self.wild.houses.iter().any(|h| h.0 == r.0)) {
                    if let Some(out) = nav.way_out(c) {
                        makes_for(k, out);
                        return true;
                    }
                }
            }
        }
        // (walls of stone and deep water keep it from the flames)
        let safe = self.indoors(c.x, c.y) || c.depth > 0.3;
        if let Some((fx, fy, _)) = self.wild.nearest(c.x, c.y, KEEPS_FROM).filter(|_| !safe) {
            let away = (c.y - fy).atan2(c.x - fx);
            let mut best = (f32::MIN, (c.x + away.cos() * 200.0, c.y + away.sin() * 200.0));
            for n in 0..16 {
                let a = away + n as f32 * std::f32::consts::TAU / 16.0;
                let at = |r: f32| (c.x + a.cos() * r, c.y + a.sin() * r);
                let mut s = 60.0 * (a - away).cos();
                for r in [35.0f32, 80.0, 140.0, 210.0] {
                    let p = at(r);
                    if !self.terrain.is_land(p.0, p.1) || self.wall_between(c.x, c.y, p.0, p.1) {
                        s -= if r < 100.0 { 300.0 } else { 60.0 };
                        break;
                    }
                    if self.wild.flames_at(p.0, p.1) {
                        s -= 260.0 * (1.2 - r / 400.0);
                    } else if self.wild.scar_at(p.0, p.1, self.time) > 0.9 {
                        // (what has burnt can't burn again)
                        s += 40.0;
                    }
                }
                if s > best.0 {
                    best = (s, at(200.0));
                }
            }
            makes_for(k, best.1);
            return true;
        }
        // flames between it and where it is going: round them, or it waits for them to burn out
        let goal = k.aside.unwrap_or(k.goal);
        let left = dist(c.x, c.y, goal.0, goal.1);
        if k.pace <= 0.0 || left < 10.0 {
            return false;
        }
        let to = (goal.1 - c.y).atan2(goal.0 - c.x);
        if self.fire_ahead(c, to, LOOKS_AHEAD.min(left + KEEPS_FROM)) {
            let way = [0.6f32, -0.6, 1.1, -1.1, 1.6, -1.6].iter().map(|t| to + t).find(|a| {
                let p = (c.x + a.cos() * 120.0, c.y + a.sin() * 120.0);
                !self.fire_ahead(c, *a, LOOKS_AHEAD) && self.terrain.is_land(p.0, p.1) && !self.wall_between(c.x, c.y, p.0, p.1)
            });
            k.aside = Some(way.map_or((c.x, c.y), |a| (c.x + a.cos() * 120.0, c.y + a.sin() * 120.0)));
            k.arms.aside_t = 0.5;
        }
        false
    }
}

/// A test of the above can ask where the flames are nearest.
pub fn fire_from(w: &Wildfire, x: f32, y: f32) -> f32 {
    w.nearest(x, y, 2000.0).map_or(f32::MAX, |f| f.2)
}
