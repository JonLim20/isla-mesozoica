// Asleep in a room with a window, he half wakes when an animal goes by outside it with a lot of noise: the hours stop flying,
// so that the player can hear it, until it has gone, he sleeps on ([B]), or it has gone on for long enough. This only
// watches: it says how many steps are taken in a frame, and never touches the island.
// The smoke of a fire in the brush half wakes him too, wherever he sleeps: then he is asked whether to sleep on.

use super::*;
use crate::audio::{tread, voice_volume, weight_class, STEP_REACH};
use crate::spatial::Listener;

/// How near a window of his room an animal has to be.
const BY_WINDOW: f32 = 300.0;
/// How loud it has to be where he lies, before the wall muffles it: a grown T. rex walking within 8 m or so, a few big animals
/// passing together, one running, or most voices.
const LOUD: f32 = 0.35;
/// Seconds of play without a noise until the hours fly again, and the longest he is kept from it.
const HUSH: f32 = 5.0;
const LONGEST: f32 = 25.0;
/// A kind he has stirred for doesn't stir him again until it has been quiet for this long, in seconds of the island's clock.
const AGAIN: f32 = 150.0;
/// Seconds after the hours fly again in which another [B] doesn't get him up.
const GRACE: f32 = 1.0;
/// He smells smoke when flames are this near, and from this much further off with the wind blowing from them at its strongest.
const SMOKE_NEAR: f32 = 450.0;
const SMOKE_DOWN: f32 = 600.0;
/// Having slept on, he is asked again when the flames are this share as far off as they were then.
const CLOSER: f32 = 0.5;
/// What the hunter killers count as, among the species.
const METAL: usize = NSP;

/// Whether a noise has half woken him, and what he has heard. (Not saved.)
#[derive(Clone, Default)]
pub struct Stir {
    /// Seconds of play since the noise began, and since it was last heard.
    on: Option<(f32, f32)>,
    grace: f32,
    /// Kinds of animal, and when each was last heard.
    heard: Vec<(usize, f32)>,
    /// He smells smoke and hasn't chosen yet: how far off the flames are.
    smoke: Option<f32>,
    /// How far off they were when he chose to sleep on, and when he last smelled any.
    slept_on: Option<(f32, f32)>,
}

impl Stir {
    /// Half awake, listening.
    pub fn on(&self) -> bool {
        self.on.is_some() || self.smoke.is_some()
    }

    /// Half awake from the smell of smoke.
    pub fn smoke(&self) -> bool {
        self.smoke.is_some()
    }

    /// A step with flames `off` from him that he can smell, or none. The hours don't fly until he chooses, or the smoke is gone.
    /// Returns whether there is smoke about: then the noise of what runs from the fire is nothing new.
    pub(in crate::sim) fn smells(&mut self, off: Option<f32>, now: f32) -> bool {
        let Some(d) = off else {
            if self.smoke.take().is_some() {
                self.grace = GRACE;
            }
            self.slept_on = self.slept_on.filter(|s| now - s.1 < AGAIN);
            return false;
        };
        if let Some(s) = &mut self.slept_on {
            s.1 = now;
        }
        if self.smoke.is_some() || self.slept_on.map_or(true, |s| d < s.0 * CLOSER) {
            (self.smoke, self.on) = (Some(d), None);
        }
        true
    }

    fn over(&mut self) {
        if let Some(d) = self.smoke.take() {
            // (the next step sets the time)
            self.slept_on = Some((d, f32::MAX));
        }
        self.on = None;
        self.grace = GRACE;
    }

    /// A step in which these kinds were noisy outside the window.
    pub(super) fn hears(&mut self, kinds: &[usize], now: f32, dt: f32) {
        self.heard.retain(|h| now - h.1 < AGAIN);
        let new = kinds.iter().any(|k| self.heard.iter().all(|h| h.0 != *k));
        for &k in kinds {
            match self.heard.iter_mut().find(|h| h.0 == k) {
                Some(h) => h.1 = now,
                None => self.heard.push((k, now)),
            }
        }
        if new {
            self.on = Some((0.0, 0.0));
        } else if let Some((t, hush)) = &mut self.on {
            *t += dt;
            *hush = if kinds.is_empty() { *hush + dt } else { 0.0 };
            if *hush > HUSH || *t > LONGEST {
                self.over();
            }
        }
    }
}

impl World {
    /// What he asked for, before a frame's steps: half awake, B is for sleeping on, not for getting up.
    pub(super) fn sleeps_on(&mut self, o: &Orders, dt: f32) -> Orders {
        let mut o = *o;
        if let Some(s) = self.spy.as_mut() {
            let k = &mut s.kit;
            if !k.asleep {
                (k.stir.on, k.stir.grace, k.stir.smoke, k.stir.slept_on) = (None, 0.0, None, None);
            } else if o.bag && (k.stir.on() || k.stir.grace > 0.0) {
                o.bag = false;
                k.stir.over();
            }
            k.stir.grace = (k.stir.grace - dt).max(0.0);
        }
        o
    }

    /// After a step of his sleep: `since` is how many sounds there were before it.
    pub fn stirs(&mut self, since: usize, dt: f32) {
        if !self.spy.as_ref().map_or(false, |s| s.kit.asleep && s.end.is_none()) {
            return;
        }
        let kinds = self.noisy_outside(since);
        let (now, smoke) = (self.time, self.smoke_from());
        if let Some(s) = self.spy.as_mut() {
            if !s.kit.stir.smells(smoke, now) {
                s.kit.stir.hears(&kinds, now, dt);
            }
        }
    }

    /// How far off the flames are that he can smell in his sleep; 0 if the building he is in burns.
    fn smoke_from(&self) -> Option<f32> {
        let s = self.spy.as_ref().filter(|_| !self.wild.quiet())?;
        let inside = self.nav.as_ref().and_then(|n| n.room_at(s.x, s.y));
        if inside.map_or(false, |r| self.wild.houses.iter().any(|h| h.0 == r.0)) {
            return Some(0.0);
        }
        let (fx, fy, d) = self.wild.nearest(s.x, s.y, SMOKE_NEAR + SMOKE_DOWN)?;
        let wind = self.wind_now;
        let down = ((s.x - fx) * wind.0 + (s.y - fy) * wind.1) / d.max(1.0);
        (d < SMOKE_NEAR + SMOKE_DOWN * down.max(0.0) * (0.3 + 0.7 * self.gust())).then_some(d)
    }

    /// The kinds of animal making a lot of noise by a window of the room he is in.
    fn noisy_outside(&self, since: usize) -> Vec<usize> {
        let (Some(s), Some(nav)) = (&self.spy, &self.nav) else { return Vec::new() };
        let Some((b, r)) = nav.room_at(s.x, s.y) else { return Vec::new() };
        let (h, room) = (&nav.ruins.buildings[b], &nav.ruins.buildings[b].rooms[r]);
        // (just outside each window that looks out)
        let panes: Vec<(f32, f32)> = nav.windows[b]
            .iter()
            .filter(|o| o.out != 0 && o.x > room.x0 - 1.0 && o.x < room.x1 + 1.0 && o.y > room.y0 - 1.0 && o.y < room.y1 + 1.0)
            .map(|o| {
                let out = 8.0 * o.out as f32;
                if o.vertical { h.to_world(o.x + out, o.y) } else { h.to_world(o.x, o.y + out) }
            })
            .collect();
        if panes.is_empty() {
            return Vec::new();
        }
        let ears = Listener::on_foot(s.x, s.y);
        let passes = |x: f32, y: f32| !self.indoors(x, y) && panes.iter().any(|p| dist(p.0, p.1, x, y) < BY_WINDOW && !self.wall_between(p.0, p.1, x, y));
        let loud = |x: f32, y: f32, reach: f32, volume: f32| ears.hears(x, y, reach, false).map_or(0.0, |h| h.gain * volume);
        let mut kinds = Vec::new();
        // voices and blows
        for &(what, x, y, sp) in self.sound_events.iter().skip(since) {
            let volume = match what {
                _ if sp >= NSP => continue,
                _ if what < heard::VOICES => voice_volume(sp, what),
                heard::BLOW | heard::SHOVE | heard::FALL => if SPECIES[sp].base_radius >= 12.5 { 0.8 } else { 0.5 },
                _ => continue,
            };
            // (his stand-in's own squeals are not an animal's)
            if dist(x, y, s.x, s.y) > 3.0 && loud(x, y, 1500.0, volume) >= LOUD && passes(x, y) {
                kinds.push(sp);
            }
        }
        for (_, (x, y), ..) in self.killer_roars() {
            if passes(x, y) {
                kinds.push(METAL);
            }
        }
        // the tread of those going by, taken together; one that steals along makes none
        let (mut near, mut here) = (Vec::new(), Vec::new());
        for p in &panes {
            self.creature_grid.query(p.0, p.1, BY_WINDOW, &mut here);
            near.append(&mut here);
        }
        near.sort_unstable();
        near.dedup();
        let (mut sum, mut who) = (0.0, Vec::new());
        for &j in &near {
            let Some(q) = self.creatures.get(j as usize) else { continue };
            if !q.alive || q.id == s.id || q.speed_now < 3.0 || matches!(q.state, State::Sneaking | State::Stalking | State::Ambushing | State::LyingInWait) || !passes(q.x, q.y) {
                continue;
            }
            sum += loud(q.x, q.y, STEP_REACH[weight_class(q.radius())], tread(q)).powi(2);
            who.push(if self.killer_ids.contains(&q.id) { METAL } else { q.sp });
        }
        if sum.sqrt() >= LOUD {
            kinds.extend(who);
        }
        kinds.sort_unstable();
        kinds.dedup();
        kinds
    }
}
