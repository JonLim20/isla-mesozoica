// Doors for the spy: opening and shutting them, barricades across doorways that have none, making either stronger, and the
// animals that batter them to get at him. Without a spy no door on the island ever moves.

use super::kit::Work;
use super::*;

/// Blows a door or a barricade takes, and a reinforced one.*
const HOLDS: u32 = 4;
const HOLDS_MORE: u32 = 8;
/// How often an animal strikes it before giving up*: more often the more aggressive it is*, and only the fiercest go on until a
/// reinforced one breaks* (Aggression 9 and 10; 5 blows at 5, 6 at 6 and 7, 7 at 8). And how long between blows.
const GIVES_UP: (u32, f32, f32) = (4, 4.0, 0.8);
const BLOW_GAP: f32 = 1.6;
/// How near a battered door has to be to wake him and be told of.
const HEARS_BLOWS: f32 = 900.0;
/// How far off hunters hear a door open or shut.
const DOOR_HEARD: f32 = 130.0;
/// How long one shut in rests before it tries the door again.
const TRIES_AGAIN: f32 = 20.0;
/// Twigs for a barricade, for making a door or barricade stronger, and what each of the two gives back taken down.*
const TWIGS: u32 = 3;
const TWIGS_MORE: u32 = 2;
const TWIGS_BACK: u32 = 1;
const BARRICADES: &str = "[E] Barricade the doorway";
const BUILD_SECS: f32 = 5.0;
const REINFORCE_SECS: f32 = 5.0;
const UNDO_SECS: [f32; 2] = [10.0, 15.0];
/// He can bash a door in that somebody else made fast*, from outside: so many seconds*, heard so far off. (What he made fast himself
/// he undoes. Animals can only break either down.)
pub const BASH_SECS: f32 = 2.0;
pub const BASH_HEARD: f32 = 400.0;
/// The share of the street doors that were made fast before he came.*
const FAST_BEFORE: f32 = 0.1;
/// The widest doorway a barricade fits: an ordinary one, not a hall's or a dry dock's.
const NARROW: f32 = crate::ruins::DOOR_M;

/// A door that isn't as the island was made: which, the blows it has had, and what he has done to it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Door {
    pub b: usize,
    pub k: usize,
    pub hits: u32,
    pub strong: bool,
    pub barricade: bool,
}

impl Door {
    pub fn holds(&self) -> u32 {
        if self.strong { HOLDS_MORE } else { HOLDS }
    }
}

/// An animal at a door: which, the door, how often it has struck, and until the next blow.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Batter {
    id: u32,
    pub at: (f32, f32),
    n: u32,
    cd: f32,
}

/// How many blows this animal has in it.
pub(in crate::sim) fn blows_of(q: &Creature) -> u32 {
    (GIVES_UP.0 + ((q.stat(AGG) - GIVES_UP.1).max(0.0) * GIVES_UP.2).round() as u32).min(HOLDS_MORE)
}

impl World {
    /// Half the shut doors of this island have gone altogether*: his mode has some to open, and some to barricade. And one street door
    /// in ten* was made fast by whoever was here last, so that one of his is nothing out of the ordinary: those are returned.
    pub(super) fn unhinge_doors(&mut self) -> Vec<Door> {
        let Some(nav) = self.nav.clone() else { return Vec::new() };
        let mut gone = Vec::new();
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            for (k, o) in h.openings.iter().enumerate() {
                if !o.open && !o.breach && self.rng.chance(0.5) {
                    gone.push((b, k));
                }
            }
        }
        // (with dice of their own, so that nothing else on the island falls out otherwise)
        let mut dice = Rng::new(self.terrain.seed as u64 ^ 0x646f_6f72_73);
        let street: Vec<(usize, usize, bool)> = nav.ruins.buildings.iter().enumerate().flat_map(|(b, h)| h.openings.iter().enumerate().filter(|(_, o)| o.b.is_none() && !o.breach).map(move |(k, o)| (b, k, !o.open))).collect();
        let mut shut: Vec<(usize, usize)> = street.iter().filter(|d| d.2 && !gone.contains(&(d.0, d.1))).map(|d| (d.0, d.1)).collect();
        let many = (street.iter().filter(|d| !gone.contains(&(d.0, d.1))).count() as f32 * FAST_BEFORE).round() as usize;
        let fast = (0..many.min(shut.len())).map(|_| { let (b, k) = shut.swap_remove(dice.below(shut.len())); Door { b, k, hits: 0, strong: true, barricade: false } }).collect();
        drop(nav);
        self.set_doors(&gone, false, true);
        fast
    }

    /// The opening he faces, within reach.
    pub(super) fn door_faced(&self, s: &Spy, x: f32, y: f32) -> Option<(usize, usize)> {
        let nav = self.nav.as_ref()?;
        let mut best: Option<(f32, usize, usize)> = None;
        for (b, h) in nav.ruins.buildings.iter().enumerate().filter(|(_, h)| dist(h.x, h.y, x, y) < (h.w + h.h) * 0.6 + 60.0) {
            for (k, o) in h.openings.iter().enumerate() {
                let (gx, gy) = h.to_world(o.x, o.y);
                let d = dist(gx, gy, x, y);
                if d < REACH + 10.0 + o.width * 0.25 && (d < 10.0 || turn_between((gy - y).atan2(gx - x), s.aim).abs() < 1.0) && best.map_or(true, |q| d < q.0) {
                    best = Some((d, b, k));
                }
            }
        }
        // (a window he faces that is nearer comes first)
        let window = best.and_then(|_| self.window_faced(s, x, y));
        let door = best.filter(|q| window.map_or(true, |w| q.0 <= w.2)).map(|q| (q.1, q.2))?;
        let o = &nav.ruins.buildings[door.0].openings[door.1];
        let at = nav.ruins.buildings[door.0].to_world(o.x, o.y);
        // (and a fire he faces more squarely)
        (!self.faces_fire(s, x, y, at)).then_some(door)
    }

    /// The doorway a barricade would go in if he pressed E now, or is going in: which, whether nothing is in the way, and how
    /// far on the work is.
    pub fn barricade_here(&self) -> Option<(usize, usize, bool, f32)> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none())?;
        if let Some(j) = &s.kit.job {
            return if let Work::Barricade(b, k) = j.work { Some((b, k, true, 1.0 - j.left / j.total)) } else { None };
        }
        if !self.spy_prompt().map_or(false, |p| p.starts_with(BARRICADES)) {
            return None;
        }
        let (b, k) = self.door_faced(s, s.x, s.y)?;
        Some((b, k, self.doorway_clear(self.get(s.id)?, b, k).is_ok(), 0.0))
    }

    /// Whether he stands outside a door that was made fast before he came: he can bash it in.
    fn bashable(&self, s: &Spy, b: usize, k: usize) -> bool {
        s.kit.before.contains(&(b, k)) && Self::door_known(s, b, k).map_or(false, |i| s.kit.doors[i].strong) && self.nav.as_ref().and_then(|n| n.room_at(s.x, s.y)).map(|r| r.0) != Some(b)
    }

    fn door_known(s: &Spy, b: usize, k: usize) -> Option<usize> {
        s.kit.doors.iter().position(|d| (d.b, d.k) == (b, k))
    }

    pub(super) fn know_door(s: &mut Spy, b: usize, k: usize) -> &mut Door {
        let i = Self::door_known(s, b, k).unwrap_or_else(|| {
            s.kit.doors.push(Door { b, k, hits: 0, strong: false, barricade: false });
            s.kit.doors.len() - 1
        });
        &mut s.kit.doors[i]
    }

    /// Whether anything stands in the doorway.
    fn doorway_clear(&self, c: &Creature, b: usize, k: usize) -> Result<(), &'static str> {
        let nav = self.nav.as_ref().unwrap();
        let h = &nav.ruins.buildings[b];
        let o = &h.openings[k];
        let (hw, away) = (o.width * 0.5 + 4.0, |x: f32, y: f32| {
            let (u, v) = h.to_local(x, y);
            if o.vertical { ((u - o.x).abs(), (v - o.y).abs()) } else { ((v - o.y).abs(), (u - o.x).abs()) }
        });
        let q = away(c.x, c.y);
        if q.0 < c.radius() * 0.6 + 2.0 && q.1 < hw {
            return Err("Step out of the doorway first.");
        }
        let blocked = self.creatures.iter().any(|q| {
            let d = away(q.x, q.y);
            q.alive && q.id != c.id && d.0 < q.radius() * 0.7 + 3.0 && d.1 < hw + q.radius() * 0.7
        });
        if blocked { Err("Something is in the doorway.") } else { Ok(()) }
    }

    /// E, held E and F at a door, and whatever is battering one.
    pub(super) fn spy_doors(&mut self, s: &mut Spy, c: &Creature, o: &mut Orders, dt: f32) {
        self.battered(s, c, dt);
        if o.take_apart && self.blood_at(s).is_some() {
            // (Jon, 31 Dec 2026: over a body the Company wants blood from, that is what F is for, at a door or a fire too)
            o.take_apart = false;
            s.kit.start(Work::Blood, super::poach::BLOOD_SECS);
            s.cue("bandage", 0.5);
            return;
        }
        if !(o.interact || o.hold || o.take_apart) || s.kit.job.is_some() || s.kit.asleep || s.bandage_t > 0.0 {
            return;
        }
        let Some((b, k)) = self.door_faced(s, c.x, c.y) else { return };
        let op = self.nav.as_ref().unwrap().ruins.buildings[b].openings[k];
        let known = Self::door_known(s, b, k).map(|i| s.kit.doors[i]);
        let built = known.filter(|d| d.strong || d.barricade);
        let (at, shut) = (self.nav.as_ref().unwrap().ruins.buildings[b].to_world(op.x, op.y), !op.open && !op.breach);
        if (o.interact || o.take_apart) && shut && self.bashable(s, b, k) {
            (o.interact, o.take_apart) = (false, false);
            s.kit.start(Work::Bash(b, k), BASH_SECS);
            return;
        }
        if o.interact {
            // (what else is at hand in a doorway he can't fill comes first)
            if op.breach && (op.width > NARROW || s.kit.twigs < TWIGS) && self.kit_prompt(s).is_some() {
                return;
            }
            o.interact = false;
            if op.breach {
                if op.width > NARROW {
                    s.note("Too wide to barricade.");
                } else if s.kit.twigs < TWIGS {
                    s.note("A barricade takes 3 sticks.");
                } else if let Err(why) = self.doorway_clear(c, b, k) {
                    s.note(why);
                } else {
                    s.kit.start(Work::Barricade(b, k), BUILD_SECS);
                }
            } else if let Some(d) = built {
                s.note(if d.barricade { "Barricaded. F takes it down." } else { "Reinforced shut. F undoes it." });
            } else if shut {
                Self::know_door(s, b, k);
                self.set_door(b, k, true, false);
                s.cue_at("door_open", 0.8, at.0, at.1, 700.0);
                s.kit.sounds(DOOR_HEARD, 0.8);
                self.hunters_hear(at.0, at.1, DOOR_HEARD);
            } else {
                match self.doorway_clear(c, b, k) {
                    Err(why) => s.note(why),
                    Ok(()) => {
                        Self::know_door(s, b, k);
                        self.set_door(b, k, false, false);
                        s.cue_at("door_close", 0.8, at.0, at.1, 700.0);
                        s.kit.sounds(DOOR_HEARD, 0.8);
                        self.hunters_hear(at.0, at.1, DOOR_HEARD);
                    }
                }
            }
        } else if o.hold {
            o.hold = false;
            if !shut {
                s.note(if op.breach { "No door here. Tap E to barricade it." } else { "Shut it first." });
            } else if known.map_or(false, |d| d.strong && d.hits == 0) {
                s.note("Already reinforced.");
            } else if s.kit.twigs < TWIGS_MORE {
                s.note("Reinforcing takes 2 sticks.");
            } else {
                s.kit.start(Work::Reinforce(b, k), REINFORCE_SECS);
            }
        } else if let Some(d) = built.filter(|_| !(s.kit.air.here > smoke::HAZE && self.can_douse(s, c.x, c.y))) {
            // (in the smoke of his fire, F is for the fire)
            o.take_apart = false;
            s.kit.start(Work::Dismantle(b, k), UNDO_SECS[d.strong as usize]);
        }
    }

    pub(super) fn door_done(&mut self, s: &mut Spy, c: &Creature, what: Work, b: usize, k: usize) {
        // (whatever he does to it, it is his from now on)
        s.kit.before.retain(|d| *d != (b, k));
        match what {
            Work::Bash(..) => {
                let o = &self.nav.as_ref().unwrap().ruins.buildings[b];
                let at = o.to_world(o.openings[k].x, o.openings[k].y);
                *Self::know_door(s, b, k) = Door { b, k, hits: 0, strong: false, barricade: false };
                self.set_door(b, k, false, true);
                s.cue_at("door_break", 0.8, at.0, at.1, 900.0);
                s.kit.sounds(BASH_HEARD, 0.8);
                self.hunters_hear(at.0, at.1, BASH_HEARD);
                s.note("The door gives way.");
            }
            Work::Barricade(..) => {
                if s.kit.twigs < TWIGS || self.doorway_clear(c, b, k).is_err() {
                    s.note("Something is in the way.");
                    return;
                }
                s.kit.twigs -= TWIGS;
                *Self::know_door(s, b, k) = Door { b, k, hits: 0, strong: false, barricade: true };
                self.set_door(b, k, false, false);
                s.note("Barricaded. Hold E to make it stronger.");
            }
            Work::Reinforce(..) => {
                if s.kit.twigs < TWIGS_MORE {
                    return;
                }
                s.kit.twigs -= TWIGS_MORE;
                let d = Self::know_door(s, b, k);
                (d.strong, d.hits) = (true, 0);
                s.note("Reinforced.");
            }
            _ => {
                let d = Self::know_door(s, b, k);
                let gone = d.barricade;
                let back = TWIGS_BACK * (d.barricade as u32 + d.strong as u32);
                *d = Door { b, k, hits: 0, strong: false, barricade: false };
                if gone {
                    self.set_door(b, k, false, true);
                }
                s.kit.twigs = (s.kit.twigs + back).min(s.kit.most(kit::Find::Twig));
                s.cue("pickup_twig", 0.6);
                s.note(format!("{} {back} stick{} back.", if gone { "The barricade is down." } else { "An ordinary door again." }, if back == 1 { "" } else { "s" }));
            }
        }
    }

    pub(super) fn door_prompt(&self, s: &Spy) -> Option<String> {
        if s.kit.job.is_some() || s.kit.asleep || s.kit.up.is_some() {
            return None;
        }
        let (b, k) = self.door_faced(s, s.x, s.y)?;
        let op = self.nav.as_ref()?.ruins.buildings[b].openings[k];
        let d = Self::door_known(s, b, k).map(|i| s.kit.doors[i]);
        let worn = d.filter(|d| d.hits > 0).map_or(String::new(), |d| format!("  ({} of {} blows)", d.hits, d.holds()));
        if op.breach {
            return (op.width <= NARROW && s.kit.twigs >= TWIGS).then(|| format!("{BARRICADES} (3 sticks)"));
        }
        if op.open {
            return Some("[E] Shut the door".into());
        }
        if self.bashable(s, b, k) {
            return Some("Made fast from inside.   [E] Bash it in".into());
        }
        Some(match d {
            Some(d) if d.strong && d.hits == 0 => "[F] Undo the reinforcing".into(),
            Some(d) if d.strong || d.barricade => format!("Hold [E] {} (2 sticks)   [F] Take it down{worn}", if d.strong { "Mend" } else { "Reinforce" }),
            _ if s.kit.twigs >= TWIGS_MORE => format!("[E] Open the door   Hold [E] Reinforce it (2 sticks){worn}"),
            _ => format!("[E] Open the door{worn}"),
        })
    }

    /// Where an animal is going to batter a door, if it is.
    pub(in crate::sim) fn batters_at(&self, id: u32) -> Option<(f32, f32)> {
        let q = self.spy.as_ref()?.kit.batters.iter().find(|q| q.id == id)?;
        (q.n < blows_of(self.get(id)?)).then_some(q.at)
    }

    /// Whether an animal shut in a room has somewhere else to be: it is running from something, hungry or thirsty, or on its way
    /// to a place (or after an animal) outside. One at rest stays where it is, door or no door.
    fn wants_out(nav: &indoors::Nav, q: &Creature, own: (usize, usize)) -> bool {
        match q.state {
            State::Fleeing => true,
            State::Sleeping | State::Resting | State::Roused | State::Sheltering | State::HoldingOut | State::GuardingNest | State::Feeding | State::Besieging => false,
            State::Hunting | State::Stalking | State::Sneaking | State::Vendetta | State::Defending | State::Duelling => nav.room_at(q.tx, q.ty) != Some(own),
            _ => q.thirst < 50.0 || q.hunger < 45.0 || (dist(q.tx, q.ty, q.x, q.y) > 30.0 && nav.room_at(q.tx, q.ty) != Some(own)),
        }
    }

    /// The door an animal shut in is making for, to break it down.
    pub(in crate::sim) fn breaks_out(&self, c: &Creature) -> Option<(f32, f32)> {
        if c.state == State::Besieging {
            return None;
        }
        self.batters_at(c.id)
    }

    /// Hunters shut out from him, plant-eaters he has angered, and animals he has shut in, all go for the nearest door in
    /// their way. (The cunning ones lie in wait outside instead: see `besiege`.)
    fn battered(&mut self, s: &mut Spy, c: &Creature, dt: f32) {
        let Some(nav) = self.nav.as_ref() else { return };
        let here = nav.room_at(c.x, c.y);
        let mut blows: Vec<(usize, usize, usize, (f32, f32))> = Vec::new();
        let mut now: Vec<Batter> = Vec::new();
        // (among many men, of whom each comes here: only those near by, which is all that counts but for smoke)
        let mut close = Vec::new();
        if !self.muster.ids.is_empty() {
            self.creature_grid.query(c.x, c.y, 1200.0, &mut close);
            close.sort_unstable();
        }
        let all = if self.muster.ids.is_empty() { self.creatures.len() } else { close.len() };
        for j in (0..all).map(|n| close.get(n).map_or(n, |&j| j as usize)) {
            let q = &self.creatures[j];
            if !q.alive || q.id == s.id || (((q.x - c.x).abs() > 1200.0 || (q.y - c.y).abs() > 1200.0) && !(q.state == State::Fleeing && s.kit.air.fill(nav.room_at(q.x, q.y).unwrap_or((usize::MAX, 0))) >= smoke::CHOKES)) {
                continue;
            }
            let own = nav.room_at(q.x, q.y);
            let after = here.filter(|_| (q.siege.left > 0.0 && !q.siege.hidden && !q.siege.vigil && q.target_id == Some(s.id)) || (q.state == State::Vendetta && q.irate_at == Some(s.id))).filter(|_| !nav.can_get_to(q, c.x, c.y)).map(|h| h.0);
            // (shut in, and wanting out)
            let trapped = own.filter(|&h| Self::wants_out(nav, q, h) && nav.way_out(q).is_none()).map(|h| h.0);
            let leaving = after.is_none();
            let Some(b) = after.or(trapped) else { continue };
            let h = &nav.ruins.buildings[b];
            let inside = own.filter(|o| o.0 == b);
            let door = h.openings.iter().enumerate().filter(|(_, o)| !o.open && !o.breach && match inside {
                Some((_, r)) => o.a == r || o.b == Some(r),
                None => o.b.is_none(),
            } && (!leaving || o.width * 0.5 - 2.0 >= indoors::shoulder(q))).map(|(k, o)| {
                let (x, y) = h.to_world(o.x, o.y);
                // (rather one to the open air, if it wants out)
                (k, (x, y), dist(x, y, q.x, q.y) + if leaving && o.b.is_some() { 150.0 } else { 0.0 })
            }).min_by(|p, r| p.2.total_cmp(&r.2));
            let Some((k, at, _)) = door else { continue };
            let mut m = s.kit.batters.iter().find(|m| m.id == q.id).copied().unwrap_or(Batter { id: q.id, at, n: 0, cd: 0.6 });
            m.at = at;
            m.cd -= dt;
            let most = blows_of(q);
            // (shut in, it tries again when it has got its breath back, and in a panic it doesn't stop)
            if leaving && m.n >= most && (q.state == State::Fleeing || m.cd < -TRIES_AGAIN) {
                m.n = 0;
            }
            if m.n < most && m.cd <= 0.0 && dist(q.x, q.y, at.0, at.1) < q.radius() + 34.0 && !s.dazed.iter().any(|d| d.0 == q.id) {
                m.cd = BLOW_GAP;
                m.n += 1;
                blows.push((j, b, k, at));
            }
            now.push(m);
        }
        s.kit.batters = now;
        for (j, b, k, at) in blows {
            let shut = { let o = &self.nav.as_ref().unwrap().ruins.buildings[b].openings[k]; !o.open && !o.breach };
            if !shut {
                continue;
            }
            let big = self.creatures[j].radius() > 14.0;
            let small = self.creatures[j].radius() < 7.0;
            self.creatures[j].lunge_t = 0.35;
            self.creatures[j].heading = (at.1 - self.creatures[j].y).atan2(at.0 - self.creatures[j].x);
            s.cue_at(if big { "door_hit_large" } else if small { "door_scratch" } else { "door_hit_small" }, 1.0, at.0, at.1, 1600.0);
            let near = dist(at.0, at.1, c.x, c.y) < HEARS_BLOWS;
            s.kit.alarm |= near;
            let d = Self::know_door(s, b, k);
            d.hits += 1;
            if d.hits >= d.holds() {
                *d = Door { b, k, hits: 0, strong: false, barricade: false };
                self.set_door(b, k, false, true);
                s.cue_at("door_break", 1.0, at.0, at.1, 2200.0);
                if near {
                    s.note("The door is down!");
                }
                // those that wanted in can come in now; one too big for the doorway, or tired of doors, stands over it
                let nav = self.nav.clone().unwrap();
                let half = nav.ruins.buildings[b].openings[k].width * 0.5 - 2.0;
                for q in self.creatures.iter_mut().filter(|q| q.target_id == Some(s.id) && q.siege.left > 0.0) {
                    let tired = s.kit.batters.iter().any(|m| m.id == q.id && m.n >= blows_of(q));
                    if nav.can_get_to(q, c.x, c.y) || (half >= indoors::shoulder(q) && !tired) {
                        q.siege.left = 0.0;
                    } else if !q.siege.hidden && q.siege.b == b {
                        q.siege.stand_over(at, q.stats[AGG]);
                        q.vocal_cd = 0.0;
                    }
                }
            }
        }
        // one that has had enough soon leaves
        for m in s.kit.batters.iter().filter(|m| m.cd <= 0.0) {
            if let Some(&j) = self.index.get(&m.id).filter(|&&j| m.n >= blows_of(&self.creatures[j])) {
                let q = &mut self.creatures[j];
                if q.siege.vigil && q.siege.left > 0.0 {
                    continue;
                }
                if q.siege.left > 0.0 {
                    q.siege.left = q.siege.left.min(2.0);
                } else if q.state == State::Vendetta && q.irate_at == Some(s.id) {
                    q.state = State::Wandering;
                    q.irate = 0.0;
                    q.irate_at = None;
                }
            }
        }
    }
}
