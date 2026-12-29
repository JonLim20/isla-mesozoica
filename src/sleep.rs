// Day and night (Jon, 22 Dec 2026): who is awake when, how well each kind sees in the dark, the need for sleep,
// bedding down in shelter, taking turns to watch, and waking in the night.
//
// Two needs work together. Fatigue is stamina: it builds with exertion and a short rest clears it. Sleep need
// builds slowly all the time an animal is awake and only sleep clears it. Overdue sleep makes an animal tire
// faster and see less well.

use super::*;

/// When a kind is up and about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Habit {
    Day,
    Night,
    /// Dawn and dusk above all, and part of the night; it lies up through the middle of the day.
    Twilight,
    /// Day and night, sleeping in short naps, more of them after dark.
    Both,
}

impl Habit {
    pub fn describe(self) -> &'static str {
        match self {
            Habit::Day => "Active by day",
            Habit::Night => "Active by night",
            Habit::Twilight => "Active at dawn and dusk",
            Habit::Both => "Active day and night, in naps",
        }
    }
}

/// Fossil eye sockets point to small hunters such as Velociraptor being nocturnal and big plant-eaters being
/// active round the clock (Schmitz & Motani 2011). The rest are estimates from relatives and way of life.
pub fn habit(sp: usize) -> Habit {
    match sp {
        VELO | TROO | OVI | DSUC => Habit::Night,
        DEINO | UTAH | PROTO | BARY => Habit::Twilight,
        BRACH | TRIC | PARA | STEG | ANKY | TREX => Habit::Both,
        _ => Habit::Day,
    }
}

/// Hours of sleep a kind needs in 24 (estimated: giants sleep little, hunters and small animals more).
pub fn sleep_hours(sp: usize) -> f32 {
    match sp {
        BRACH => 4.0,
        TRIC | PARA | STEG => 5.0,
        ANKY => 7.0,
        TREX => 8.0,
        DEINO | UTAH | PROTO | BARY => 9.0,
        VELO | TROO | OVI | DSUC => 9.5,
        _ => 8.0,
    }
}

/// How much of its daylight sight a kind keeps in full night.
pub fn night_eyes(sp: usize) -> f32 {
    match habit(sp) {
        Habit::Night => 0.95,
        Habit::Twilight => 0.75,
        Habit::Both => 0.55,
        Habit::Day => 0.4,
    }
}

/// Dusk and dawn each last this share of the day (about 1 h 25 min of the island's clock), centred on sunset
/// and sunrise.
const TWILIGHT: f32 = 0.06;
/// Sunset: 20 minutes of the 30-minute day after sunrise at 06:00 (`tod` 0), so 22:00.
pub const SUNSET: f32 = 2.0 / 3.0;

/// How far into night it is at `tod` (0 = 06:00): 0 by day, 1 in full night, in between at dusk and dawn.
pub fn night_depth(tod: f32) -> f32 {
    let dusk = ((tod - SUNSET) / TWILIGHT + 0.5).clamp(0.0, 1.0);
    // (dawn straddles tod 0)
    let from_sunrise = if tod > 0.5 { tod - 1.0 } else { tod };
    let dawn = (from_sunrise / TWILIGHT + 0.5).clamp(0.0, 1.0);
    if tod > 0.5 { dusk * (1.0 - dawn) } else { 1.0 - dawn }
}

fn ramp(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// How strongly a kind's body clock keeps it awake at `tod`, 0 (fast asleep by habit) to 1.
pub fn wakefulness(sp: usize, tod: f32) -> f32 {
    let night = night_depth(tod);
    match habit(sp) {
        Habit::Day => 1.0 - night,
        // (stirring from late afternoon, back in shelter an hour or so after sunrise)
        Habit::Night => night.max(ramp(tod, 0.52, 0.62) * f32::from(tod < 0.8)).max(1.0 - ramp(tod, 0.03, 0.08)).max(0.05),
        // (up at dusk and dawn; a long lie-up over midday and a short one in the depth of night)
        Habit::Twilight => {
            let midday = ramp(tod, 0.10, 0.16) * (1.0 - ramp(tod, 0.48, 0.54));
            let deep = ramp(tod, 0.78, 0.81) * (1.0 - ramp(tod, 0.90, 0.93));
            // (the packs among them keep going through the night and sleep it off over midday)
            1.0 - (0.85 * midday).max(if pack_raptor(sp) { 0.1 } else { 0.6 } * deep)
        }
        Habit::Both => 0.75 - 0.4 * night,
    }
}

/// An animal beds down when its sleep need, plus this much when its body clock says sleep, passes SLEEPY.
const CLOCK_PULL: f32 = 45.0;
const SLEEPY: f32 = 75.0;
/// Above this need sleep is overdue: it tires up to 1.6x as fast and its sight dulls by up to 15%.
pub const OVERDUE: f32 = 80.0;
/// Sleeping animals burn food and water at this share of their resting rate.
pub const SLEEP_BURN: f32 = 0.2;
/// A herd takes turns to watch: one in WATCHES members at a time, each turn WATCH_SECS long.
const WATCHES: u64 = 5;
const WATCH_SECS: f32 = 120.0;
/// A sleeper disturbed in the night starts the next day this much more tired; one that wakes on its own, less.
const FRIGHT_FATIGUE: f32 = 12.0;
const STIR_FATIGUE: f32 = 4.0;

/// So short of sleep it can hardly keep its eyes open.
pub const TOO_TIRED: f32 = 96.0;

/// How long sleep has been overdue, 0-1.
pub fn overdue(c: &Creature) -> f32 {
    ((c.sleep_need - OVERDUE) / (100.0 - OVERDUE)).clamp(0.0, 1.0)
}

/// Seconds (at x1) in an hour of the island's clock.
pub const HOUR: f32 = DAY_SECONDS / 24.0;

/// The need for sleep after `dt` more seconds: H hours asleep clear what 24 - H hours awake build up (75).
pub fn need_after(c: &Creature, dt: f32) -> f32 {
    let h = sleep_hours(c.sp);
    let span = 75.0 / HOUR;
    let d = if c.state == State::Sleeping { -span / h } else { span / (24.0 - h) };
    (c.sleep_need + d * dt).clamp(0.0, 100.0)
}

/// The sleep need a kind usually has at `tod`, for the island's first animals and newcomers.
pub fn usual_need(sp: usize, tod: f32) -> f32 {
    match habit(sp) {
        Habit::Day => 75.0 * (tod / SUNSET).min(1.0),
        Habit::Night => 75.0 * (1.0 - (tod - 0.05) / 0.4).clamp(0.0, 1.0),
        Habit::Twilight => 35.0,
        Habit::Both => 35.0,
    }
}

impl World {
    pub fn night(&self) -> f32 {
        night_depth(self.time_of_day())
    }

    /// Seeing down from high ground: up to 25% further than on the level, from about 100 above.
    pub fn vantage(&self, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        1.0 + 0.25 * ((self.terrain.height_at(ax, ay) - self.terrain.height_at(bx, by)) / 100.0).clamp(0.0, 1.0)
    }

    /// Whether `c` wants to bed down.
    pub fn sleepy(&self, c: &Creature) -> bool {
        // (a pack hunts together, so it sleeps together: with most of the others down it soon lies down too, and with
        // most of them up it stays up longer)
        let pack = self.pack_asleep(c).map_or(0.0, |a| (a - 0.4) * 40.0);
        let want = c.sleep_need + pack + CLOCK_PULL * (1.0 - wakefulness(c.sp, self.time_of_day()));
        // (once it has set off for bed it doesn't change its mind over a point or two)
        want > if c.state == State::SeekingShelter || c.state == State::Roused { SLEEPY - 5.0 } else { SLEEPY }
    }

    /// Whether it is this member's turn to keep watch over its sleeping herd (0.8 of the herd's nights are its own).
    /// The share of a hunting pack that is asleep (None for a loner or any other herd).
    fn pack_asleep(&self, c: &Creature) -> Option<f32> {
        let g = &self.groups[self.group_idx(c.group.filter(|_| pack_raptor(c.sp))?)?];
        (g.count >= 2).then(|| g.asleep as f32 / g.count as f32)
    }
    fn on_watch(&self, c: &Creature, group: Option<usize>) -> bool {
        let Some(gi) = group else { return false };
        if self.groups[gi].count < 3 || c.growth() < 0.7 || c.sleep_need > 92.0 {
            return false;
        }
        let me = (c.id as u64).wrapping_mul(2_654_435_761) >> 9;
        me.wrapping_add((self.time / WATCH_SECS) as u64) % WATCHES == 0
    }

    /// How good a place (x, y) is for `c` to sleep, from what it can see of the ground: cover, height above the
    /// land around, remembered danger, water, and neighbours already bedded there.
    pub(super) fn shelter_score(&self, c: &Creature, x: f32, y: f32) -> f32 {
        if !self.terrain.is_land(x, y) || self.terrain.water_at(x, y) != Water::None {
            return -10.0;
        }
        let r = c.radius();
        // (undergrowth hides a small animal; nothing much hides a giant, which relies on its size and its herd)
        let hides = (1.0 - (r - 9.0) / 12.0).clamp(0.15, 1.0);
        let day_sleeper = matches!(habit(c.sp), Habit::Night | Habit::Twilight);
        let mut s = self.roof_score(c, x, y);
        let mut out = Vec::new();
        if self.in_cover(x, y) {
            s += 1.4 * hides;
        }
        self.tree_grid.query(x, y, 90.0, &mut out);
        let shade = out.iter().filter(|&&i| { let t = &self.trees[i as usize]; dist(x, y, t.x, t.y) < t.r + 40.0 }).count().min(3) as f32;
        s += shade * if day_sleeper { 0.35 } else { 0.2 };
        self.rock_grid.query(x, y, 90.0, &mut out);
        // (tucked in behind a boulder: near it, not on it)
        if out.iter().any(|&i| { let k = &self.rocks[i as usize]; let d = dist(x, y, k.x, k.y); d > k.r && d < k.r + 45.0 }) {
            s += 0.6;
        }
        s += self.prominence(x, y) * if day_sleeper { 0.4 } else { 1.0 };
        if in_danger(c, x, y) {
            s -= 1.5;
        }
        // (drinking places draw hunters)
        if let Some((_, _, d)) = self.nearest_water(x, y, false) {
            if d < 160.0 {
                s -= 0.6 * (1.0 - d / 160.0);
            }
        }
        // (a spot already taken)
        self.creature_grid.query(x, y, 40.0 + r * 2.0, &mut out);
        s -= 0.5 * out.iter().filter(|&&j| { let o = &self.creatures[j as usize]; o.alive && o.id != c.id && dist(x, y, o.x, o.y) < r + o.radius() + 14.0 }).count().min(3) as f32;
        s
    }

    /// How far a place stands above the land within 250 of it, -0.5 to 1 (1: 60 or more above).
    fn prominence(&self, x: f32, y: f32) -> f32 {
        let h = self.terrain.height_at(x, y);
        let around = [(250.0, 0.0), (-250.0, 0.0), (0.0, 250.0), (0.0, -250.0)].iter().map(|(dx, dy)| self.terrain.height_at(x + dx, y + dy)).sum::<f32>() * 0.25;
        ((h - around) / 60.0).clamp(-0.5, 1.0)
    }

    /// Each animal picks its own bed: the best shelter it can see within reach, less the walk to it. A herd member
    /// looks only round its herd; a youngster beds down by its mother; a place it slept well in draws it back.
    fn choose_bed(&mut self, c: &Creature, group: Option<usize>) -> (f32, f32) {
        if aquatic(c.sp) && self.terrain.water_at(c.x, c.y) != Water::None {
            return (c.x, c.y);
        }
        let by_mother = self.mother_near(c).filter(|m| group.map_or(true, |gi| dist(m.0, m.1, self.groups[gi].cx, self.groups[gi].cy) < self.leash(gi)));
        if let Some((mx, my, _)) = by_mother {
            return (mx + c.slot_x * 0.4, my + c.slot_y * 0.4);
        }
        let (ox, oy, reach) = match group {
            Some(gi) => (self.groups[gi].cx, self.groups[gi].cy, 170f32.min(self.leash(gi) * 0.6)),
            None => (c.x, c.y, 700.0),
        };
        let mut cands = vec![(c.x, c.y)];
        for _ in 0..10 {
            let (a, r) = (self.rng.range(0.0, std::f32::consts::TAU), reach * self.rng.f().sqrt());
            cands.push((ox + a.cos() * r, oy + a.sin() * r));
        }
        let mut near = Vec::new();
        self.cover_grid.query(ox, oy, reach, &mut near);
        for _ in 0..near.len().min(8) {
            let k = &self.cover[near[(self.rng.f() * near.len() as f32) as usize % near.len()] as usize];
            if dist(k.x, k.y, ox, oy) < reach {
                cands.push((k.x + (self.rng.f() - 0.5) * k.r, k.y + (self.rng.f() - 0.5) * k.r));
            }
        }
        if c.good_nights > 0 && dist(c.bed.0, c.bed.1, ox, oy) < reach * 1.5 {
            cands.push(c.bed);
        }
        cands.extend(self.roofed_spots(c, ox, oy, reach));
        // (a herd member keeps to its herd, wherever its own favourite place is)
        let den = self.den_pull(c).filter(|_| group.is_none() || dist(c.den.0, c.den.1, ox, oy) < reach * 1.5);
        if den.is_some() {
            cands.push(c.den);
        }
        let mut best = (c.x, c.y);
        let mut top = f32::MIN;
        for (x, y) in cands {
            let mut s = self.shelter_score(c, x, y) - 0.8 * dist(x, y, c.x, c.y) / 700.0;
            if (x, y) == c.den {
                s += den.unwrap_or(0.0);
            }
            if (x, y) == c.bed {
                s += 0.2 * c.good_nights.min(4) as f32;
            }
            if s > top {
                top = s;
                best = (x, y);
            }
        }
        best
    }

    /// Where a herd settles for its main sleep: raised ground with cover near by, away from places its members
    /// fear and from other herds, not too far to walk. Its last good roost is among the places it weighs.
    pub(super) fn choose_roost(&mut self, gi: usize) -> (f32, f32) {
        let (gid, cx, cy, sp, old) = { let g = &self.groups[gi]; (g.id, g.cx, g.cy, g.sp, g.roost) };
        let fears = if SPECIES[sp].diet == Diet::Herb { self.herd_lore(gid).0 } else { Vec::new() };
        let day_sleeper = matches!(habit(sp), Habit::Night | Habit::Twilight);
        let mut best = (cx, cy);
        let mut top = f32::MIN;
        let mut out = Vec::new();
        for k in 0..22 {
            let (x, y) = match k {
                0 => (cx, cy),
                1 if old.is_some() => old.unwrap(),
                _ => {
                    let (a, r) = (self.rng.range(0.0, std::f32::consts::TAU), self.rng.range(150.0, 1300.0));
                    (cx + a.cos() * r, cy + a.sin() * r)
                }
            };
            let d = dist(x, y, cx, cy);
            if !self.terrain.is_land(x, y) || self.terrain.water_at(x, y) != Water::None || d > 1800.0 {
                continue;
            }
            self.cover_grid.query(x, y, 170.0, &mut out);
            let cover = (out.len() as f32 / 6.0).min(1.0);
            let small = (1.0 - (SPECIES[sp].base_radius - 9.0) / 12.0).clamp(0.15, 1.0);
            let mut s = cover * 1.2 * small + self.prominence(x, y) * if day_sleeper { 0.5 } else { 1.2 } + self.habitat_at(sp, x, y) * 0.4 - d / 1300.0;
            for &(fx, fy, u) in &fears {
                if dist(x, y, fx, fy) < danger_r(u) {
                    s -= 0.15 * u.min(10) as f32;
                }
            }
            if self.groups.iter().any(|o| o.id != gid && dist(x, y, o.cx, o.cy) < 500.0) {
                s -= 0.6;
            }
            if Some((x, y)) == old {
                s += 0.8;
            }
            if s > top {
                top = s;
                best = (x, y);
            }
        }
        best
    }

    /// Whether a herd of this kind is due to settle for its main sleep around now.
    /// Whether a pack of this kind is on the prowl: raptors, in the dark.
    pub(super) fn prowling(&self, sp: usize) -> bool {
        pack_raptor(sp) && self.night() > 0.5
    }
    pub(super) fn settling_time(&self, sp: usize) -> bool {
        let t = self.time_of_day();
        match habit(sp) {
            Habit::Day | Habit::Both => (0.59..0.68).contains(&t),
            Habit::Night => (0.0..0.06).contains(&t),
            Habit::Twilight => (0.08..0.15).contains(&t),
        }
    }

    /// Whether a herd of this kind is mostly in bed: it stays where it settled unless frightened off.
    pub(super) fn bedded_time(&self, sp: usize) -> bool {
        habit(sp) != Habit::Both && wakefulness(sp, self.time_of_day()) < 0.3
    }

    /// A sleeper scared awake: it loses the sleep, starts more tired, and thinks less of the spot.
    pub(super) fn startled(&mut self, c: &mut Creature) {
        if c.state == State::Sleeping {
            c.fatigue = (c.fatigue + FRIGHT_FATIGUE).min(100.0);
            c.good_nights = 0;
            indoors::slept_badly(c);
            // (it takes a moment to scramble up, longer from a deep sleep)
            c.stumble_t = c.stumble_t.max(0.4 + 0.008 * c.sleep_need);
            c.wakings = c.wakings.saturating_add(1);
            self.stats.startled += 1;
        }
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        c.rouse_t = 0.0;
        c.has_bed = false;
    }

    /// Something big moving past, or a chase or a fight close by (the herd's own comings and goings don't count).
    fn noise_near(&self, c: &Creature) -> bool {
        let reach = 110.0 + 12.0 * c.stat(ALE);
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, reach, &mut near);
        near.iter().any(|&j| {
            let o = &self.creatures[j as usize];
            let loud = matches!(o.state, State::Hunting | State::Fleeing | State::Vendetta | State::Duelling | State::Mobbing) || (o.radius() > 15.0 && o.speed_now > 12.0);
            loud && o.alive && o.id != c.id && (o.group.is_none() || o.group != c.group) && dist(c.x, c.y, o.x, o.y) < reach * (o.radius() / 14.0).clamp(0.5, 1.3) * self.noticed(c, o)
        })
    }

    /// Sleep, from the first yawn to getting up. Returns whether it has settled what `c` does this step.
    pub(super) fn sleep_or_watch(&mut self, c: &mut Creature, dt: f32, frac: &mut f32, group: Option<usize>) -> bool {
        let stay = |c: &mut Creature| {
            c.tx = c.x;
            c.ty = c.y;
        };
        // (a pack's call to the hunt gets up a member that isn't very sleepy, and keeps it up)
        let called = pack_raptor(c.sp) && c.growth() > 0.5 && c.hunger < 80.0 && c.sleep_need < if close_pack(c.sp) { 60.0 } else { 75.0 } && group.map_or(false, |gi| self.groups[gi].hunt_target.is_some() && !self.out_of_call(c, gi));
        if c.state == State::Sleeping && c.sleep_t > 0.0 {
            let clock = wakefulness(c.sp, self.time_of_day());
            // (and once most of its pack is up, it gets up with them unless it is still very short of sleep)
            let up = clock > 0.6 && c.sleep_need < 45.0 && self.pack_asleep(c).map_or(false, |a| a < 0.5);
            let rested = c.sleep_need <= 3.0 || (clock > 0.6 && c.sleep_need < 22.0) || up;
            // (hunger or thirst gets it up; when it is worn out for want of sleep, only a sharper need does)
            let pang = if c.sleep_need > 85.0 { 7.0 } else { 16.0 };
            if rested || called || c.hunger < pang || c.thirst < pang {
                if rested {
                    c.good_nights = c.good_nights.saturating_add(1);
                    indoors::slept_well(c);
                    c.wakings = 0;
                    c.has_bed = false;
                }
                c.sleep_t = 0.0;
                c.state = State::Resting;
                return false;
            }
            if !self.on_watch(c, group) {
                // the more it needs its sleep, the less wakes it
                let deep = 1.0 - 0.6 * c.sleep_need / 100.0;
                let disturbed = (c.id as u64 + self.step_count) % 4 == 0 && (c.unease > cries::WAKES || self.noise_near(c)) && self.rng.chance((0.1 + 0.05 * c.stat(ALE)) * deep * 4.0 * dt);
                c.sleep_t -= dt;
                let mut own = false;
                if c.sleep_t <= 0.0 && !disturbed {
                    // between one spell of sleep and the next it may wake on its own: more likely when it is
                    // hungry, thirsty or nearly slept out
                    let p = (0.05 + 0.12 * f32::from(c.hunger < 40.0) + 0.12 * f32::from(c.thirst < 40.0) + 0.1 * clock) * deep;
                    own = self.rng.chance(p);
                    if !own {
                        c.sleep_t = self.rng.range(25.0, 60.0);
                    }
                }
                if disturbed || own {
                    c.sleep_t = 0.0;
                    c.rouse_t = self.rng.range(5.0, 12.0);
                    c.fatigue = (c.fatigue + if disturbed { FRIGHT_FATIGUE } else { STIR_FATIGUE }).min(100.0);
                    c.wakings = c.wakings.saturating_add(1);
                    if disturbed {
                        self.stats.disturbed += 1;
                    } else {
                        self.stats.stirred += 1;
                    }
                    c.state = State::Roused;
                }
                stay(c);
                return true;
            }
            c.sleep_t = 0.0;
        }
        // awake in the night: it looks round for a moment, then settles again (or gets up, if it needs to)
        if c.rouse_t > 0.0 {
            c.rouse_t -= dt;
            c.state = State::Roused;
            stay(c);
            return true;
        }
        // (nor does one in a rage at the player lie down on his track, unless it can hardly keep its eyes open: spite.rs)
        let raging = self.tracks_him(c) && c.sleep_need <= TOO_TIRED;
        if called || raging || !self.sleepy(c) {
            if c.state == State::SeekingShelter {
                c.has_bed = false;
            }
            return false;
        }
        // with a hunter about it doesn't settle: it stays up and watches until the hunter has moved on
        if c.state == State::Wary {
            c.rouse_t = self.rng.range(4.0, 9.0);
            c.has_bed = false;
            c.state = State::Roused;
            stay(c);
            return true;
        }
        // hunger and thirst come first, unless it can hardly keep its eyes open
        let dropping = c.sleep_need > TOO_TIRED;
        // (a hunter hunts before it sleeps: it can't count on a meal when it wakes)
        let empty = if c.is_carn() && !aquatic(c.sp) { if c.sleep_need < 90.0 { 58.0 } else { 45.0 } } else { 35.0 };
        if (c.hunger < empty || c.thirst < 38.0) && !(dropping && c.hunger > 12.0 && c.thirst > 12.0) {
            return false;
        }
        if c.committed_to.is_some() || matches!(c.state, State::Courting | State::Feeding | State::Hunting | State::Stalking | State::Sneaking | State::Searching | State::Besieging | State::TrackingBlood | State::Drinking) && !dropping {
            let busy = c.committed_to.or(c.target_id).and_then(|id| self.get(id)).map_or(false, |p| p.alive && dist(c.x, c.y, p.x, p.y) < c.vision() * 3.0);
            if busy || (c.state == State::Feeding && c.hunger < 90.0) || (c.state == State::Drinking && c.thirst < 95.0) {
                return false;
            }
        }
        c.committed_to = None;
        c.target_id = None;
        if self.on_watch(c, group) {
            // the watch: from the highest ground close to the sleepers
            let gi = group.unwrap();
            if c.state != State::Sentry {
                let (gx, gy) = (self.groups[gi].cx, self.groups[gi].cy);
                let mut post = (c.x, c.y);
                let mut top = self.terrain.height_at(c.x, c.y) + if dist(c.x, c.y, gx, gy) > 220.0 { -500.0 } else { 6.0 };
                for k in 0..12 {
                    let a = (k as f32 + (c.id % 7) as f32 * 0.14) * std::f32::consts::TAU / 12.0;
                    let r = if k % 2 == 0 { 90.0 } else { 160.0 };
                    let (x, y) = (gx + a.cos() * r, gy + a.sin() * r);
                    let h = self.terrain.height_at(x, y);
                    if h > top && self.terrain.is_land(x, y) && self.terrain.water_at(x, y) == Water::None {
                        top = h;
                        post = (x, y);
                    }
                }
                c.bed = post;
                c.has_bed = false;
            }
            c.state = State::Sentry;
            (c.tx, c.ty) = c.bed;
            *frac = if dist(c.x, c.y, c.tx, c.ty) > 20.0 { 0.4 } else { 0.0 };
            return true;
        }
        // a herd member goes back to the others before it beds down
        if let Some(gi) = group.filter(|_| !dropping) {
            let (gx, gy) = (self.groups[gi].cx, self.groups[gi].cy);
            // (a herd still on its way to its roost sleeps when it gets there)
            if self.groups[gi].state == GroupState::Migrating && c.sleep_need < 85.0 {
                return false;
            }
            let leash = self.leash(gi);
            // (one already on its way to a bed among them carries on)
            if dist(c.x, c.y, gx, gy) > leash && !(c.has_bed && dist(c.bed.0, c.bed.1, gx, gy) < leash * 2.0) {
                c.has_bed = false;
                c.state = State::Migrating;
                c.tx = gx + c.slot_x * 0.5;
                c.ty = gy + c.slot_y * 0.5;
                *frac = 0.45;
                return true;
            }
        }
        if !c.has_bed {
            c.bed = match c.nest.and_then(|nid| self.nests.iter().find(|n| n.id == nid)) {
                Some(n) if dist(c.x, c.y, n.x, n.y) < 300.0 => (n.x, n.y),
                _ if dropping => (c.x, c.y),
                _ => self.choose_bed(c, group),
            };
            c.has_bed = true;
            c.bed_t = 60.0;
        }
        c.bed_t -= dt;
        if dist(c.x, c.y, c.bed.0, c.bed.1) > 12.0 + c.radius() * 0.5 && c.bed_t > 0.0 {
            c.state = State::SeekingShelter;
            (c.tx, c.ty) = c.bed;
            *frac = 0.45;
            return true;
        }
        c.bed = (c.x, c.y);
        c.sleep_t = self.rng.range(25.0, 60.0);
        c.state = State::Sleeping;
        self.stats.sleeps += 1;
        self.probe.beds[c.sp].0 += 1;
        self.probe.beds_in[c.sp] += u32::from(self.indoors(c.x, c.y));
        self.probe.beds[c.sp].1 += u32::from(self.in_cover(c.x, c.y));
        self.probe.beds[c.sp].2 += u32::from(self.prominence(c.x, c.y) > 0.2);
        stay(c);
        true
    }
}
