// Grudges between dinosaurs (Jon, 2 Jan 2027: "add grudges to all game modes, not just against players but other dinos", "by grudges I
// mean the enraged stalking mode where they track. Improve the tracking. In living island tell me when someone has a grudge"). What one
// animal did to another is remembered already (bonds.rs). Any animal minds an old enemy from further off and loses patience with it
// sooner (wary.rs). About one in three of the aggressive, plant-eaters too, is vindictive: it remembers four times as long, and when an
// enemy has hurt it or got away from it, it follows the trail, enraged, and goes for it again. It knows only what it can see and the
// trail itself, which fades and which water washes out. Those who bear the player a grudge are in spite.rs.
//
// No dice are thrown. ISLA_GRUDGE=off leaves it out. The figures are mine.

use super::*;

const FIERCE: f32 = 6.0;
const RARE: u32 = 3;
/// How much more slowly a vindictive animal forgets.
pub const REMEMBERS: f32 = 0.25;
/// It gives up after so long on the trail (as with the player), or under this much food or water and health, or so far from its herd; and
/// then lets things be for a while.
const LASTS: f32 = 420.0;
const HUNGRY: f32 = 25.0;
const HURT: f32 = 0.45;
const LEASH: f32 = 2200.0;
const RESTS: f32 = 400.0;
/// How far off it picks up the trail, and further with the wind blowing from there. A trail has a mark every `GAP`, and keeps so long.
const SCENT: f32 = 170.0;
const UPWIND: f32 = 130.0;
const GAP: f32 = 40.0;
const KEEPS: f32 = 300.0;
/// Where it gives out: this many places in a ring so wide round the last mark, and as many again in one twice as wide.
const RING: u32 = 8;
const WIDE: f32 = 220.0;
/// An enemy that hurt it no longer ago than this many beats, and is no further off, it sets out after when it has pulled itself together.
const FRESH: u8 = 3;
const NEAR: f32 = 1200.0;

/// The trail of an animal that somebody is after: where it trod, and when.
#[derive(Clone, Default)]
pub struct Trail {
    id: u32,
    marks: Vec<(f32, f32, f32)>,
}

#[cfg(test)]
impl Trail {
    pub fn walked(id: u32, marks: Vec<(f32, f32, f32)>) -> Trail {
        Trail { id, marks }
    }
}

/// One that has set out after an enemy: for the notices of The Living Island.
#[derive(Clone, Copy)]
pub struct Rage {
    pub id: u32,
    pub foe: u32,
    pub t: f32,
}

/// Where on the trail an avenger is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hound {
    pub foe: Option<u32>,
    /// Whom the time below counts for, and for how long it has been after it in all.
    whom: u32,
    gone_t: f32,
    /// Until when it lets things be.
    rest: f32,
    /// The last mark it came to (when that was made), the way it pointed, and how often it has cast about since.
    mark: (f32, f32, f32),
    way: f32,
    cast: u32,
    goal: (f32, f32),
    leg: f32,
}

fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_GRUDGE").as_deref() == Ok("off"))
}

impl Creature {
    /// One that doesn't let things go.
    pub fn vindictive(&self) -> bool {
        let lot = self.id.wrapping_mul(0xC2B2_AE3D).rotate_left(11).wrapping_mul(0x9E37_79B1) >> 16;
        !off() && self.stats[AGG] >= FIERCE && lot % RARE == 0
    }
    /// What it holds against this very animal, 0 to 1.
    pub fn grudge(&self, id: u32) -> f32 {
        if off() {
            return 0.0;
        }
        let did = self.tie_of(id, Tie::Rival).max(self.tie_of(id, Tie::Quarry)).max(self.tie_of(id, Tie::Attacker));
        // (and a vindictive one has not accepted that it lost)
        let did = if self.vindictive() { did.max(self.tie_of(id, Tie::Better)) } else { did };
        if did <= 0.0 {
            return 0.0;
        }
        let own = ((self.stat(AGG) - 1.0) / 9.0).clamp(0.0, 1.0);
        ((did * 2.0).min(1.0) * (0.4 + 0.6 * own) * if self.vindictive() { 1.5 } else { 1.0 }).min(1.0)
    }
}

impl World {
    /// Whether it thinks it can win: not against a mightier side, and not when it is worn or hungry.
    pub(super) fn would_take_on(&self, c: &Creature, o: &Creature) -> bool {
        o.alive && c.health > c.max_health() * HURT && c.hunger > HUNGRY && c.thirst > HUNGRY && c.injury_speed() > 0.7 && !gives_way(c, self.side_of(c), self.side_of(o)) && (!weighs_fights(c.sp) || fight_cost(c, o) <= stake(c))
    }

    /// It goes for its enemy in earnest.
    pub(super) fn has_it_out(&mut self, c: &mut Creature, o: &Creature) {
        (c.state, c.irate_at, c.irate) = (State::Vendetta, Some(o.id), 10.0);
        (c.target_id, c.committed_to, c.flee_t, c.chase_t) = (None, None, 0.0, 0.0);
        c.hound.foe = None;
        c.mind.drop_it();
        self.fx(Fx::Roar, c.x, c.y, c.sp, (o.y - c.y).atan2(o.x - c.x), c.radius() * 3.5);
        self.probe.wary.met += 1;
        self.note_vendetta(c.id, c.sp, o.id, o.sp);
    }

    /// `o` has got away from `c`, or has hurt it: does it go after it?
    pub(super) fn wont_let_go(&mut self, c: &mut Creature, o: &Creature) -> bool {
        let person = self.is_spy(o.id) || self.is_killer(o.id);
        let again = c.hound.whom == o.id && c.hound.gone_t < LASTS;
        let friend = c.dear(o.id) || (c.group.is_some() && c.group == o.group);
        if person || friend || !c.vindictive() || aquatic(c.sp) || aquatic(o.sp) || c.growth() < 0.7 || (self.time < c.hound.rest && !again) || !self.would_take_on(c, o) {
            return false;
        }
        let way = o.vy.atan2(o.vx);
        c.hound = Hound { foe: Some(o.id), whom: o.id, gone_t: if again { c.hound.gone_t } else { 0.0 }, rest: if again { c.hound.rest } else { 0.0 }, mark: (c.x, c.y, self.time - KEEPS), way, cast: 0, goal: (c.x, c.y), leg: 0.0 };
        if !self.trails.iter().any(|t| t.id == o.id) {
            // (what it has left behind it these last seconds)
            let marks = (0..TRAIL_LEN).rev().map(|k| (o.trail[(o.trail_head + TRAIL_LEN - k) % TRAIL_LEN], self.time - 2.0 * k as f32)).map(|(p, t)| (p.0, p.1, t)).collect();
            self.trails.push(Trail { id: o.id, marks });
        }
        if !again {
            self.probe.wary.grudges += 1;
            self.stories.grudge(c.id, o);
            self.rages.push(Rage { id: c.id, foe: o.id, t: self.time });
            let msg = format!("{} won't let {} go, and follows its trail", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
            self.push_log(msg, (240, 150, 90));
        }
        true
    }

    /// Those who are followed leave a trail; it fades, and there is none in water.
    pub(super) fn trails_step(&mut self) {
        if self.rages.len() > 40 {
            self.rages.drain(..20);
        }
        if self.trails.is_empty() {
            return;
        }
        let now = self.time;
        let mut trails = std::mem::take(&mut self.trails);
        if self.step_count % 60 == 0 {
            trails.retain(|t| self.index.contains_key(&t.id) && self.creatures.iter().any(|c| c.hound.foe == Some(t.id) || (c.state == State::Vendetta && c.irate_at == Some(t.id))));
        }
        for t in &mut trails {
            t.marks.retain(|m| now - m.2 < KEEPS);
            let Some(o) = self.get(t.id).filter(|o| o.depth < 0.4) else { continue };
            if t.marks.last().map_or(true, |m| dist(m.0, m.1, o.x, o.y) > GAP) {
                t.marks.push((o.x, o.y, now));
            }
        }
        self.trails = trails;
    }

    /// The freshest mark of `id`'s trail within reach of its nose that is fresher than `than`, and the way it points.
    fn sniffs(&self, c: &Creature, id: u32, than: f32) -> Option<((f32, f32, f32), f32)> {
        let t = self.trails.iter().find(|t| t.id == id)?;
        let (wx, wy) = self.wind_now;
        let (k, m) = t.marks.iter().enumerate().rev().take_while(|(_, m)| m.2 > than).find(|(_, m)| {
            let d = dist(m.0, m.1, c.x, c.y);
            // (the wind brings it from there)
            let from = ((c.x - m.0) * wx + (c.y - m.1) * wy) / d.max(1.0);
            d < SCENT + UPWIND * from.max(0.0) && !self.wall_between(m.0, m.1, c.x, c.y)
        })?;
        let back = t.marks[k.saturating_sub(2)];
        Some((*m, (m.1 - back.1).atan2(m.0 - back.0)))
    }

    /// One step along its enemy's trail. False if it has nothing (more) of the sort to do.
    pub(super) fn after_its_foe(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let Some(id) = c.hound.foe else { return false };
        c.hound.gone_t += dt;
        c.hound.leg += dt;
        let strayed = c.group.and_then(|g| self.group_idx(g)).map_or(false, |g| self.groups[g].count > 1 && dist(self.groups[g].cx, self.groups[g].cy, c.x, c.y) > LEASH);
        let foe = self.get(id).copied().filter(|o| c.hound.gone_t < LASTS && !strayed && self.would_take_on(c, o));
        let on = match foe {
            None => false,
            Some(o) if self.can_see(c, &o, c.vision() * self.vision_mult()) && self.can_get_to(c, o.x, o.y) => {
                self.has_it_out(c, &o);
                (c.tx, c.ty, *frac) = (o.x, o.y, 1.0);
                return true;
            }
            Some(_) => self.next_mark(c, id),
        };
        if !on {
            (c.hound.foe, c.hound.whom, c.hound.rest) = (None, 0, self.time + RESTS);
            if c.state == State::Avenging {
                c.state = State::Wandering;
            }
            if self.index.contains_key(&id) {
                self.probe.wary.lost += 1;
            }
            return false;
        }
        c.state = State::Avenging;
        (c.sleep_t, c.rest_t) = (0.0, 0.0);
        (c.tx, c.ty) = c.hound.goal;
        // (fast on a clear trail, slower when it casts about)
        *frac = if c.hound.cast > 0 { 0.5 } else { 0.7 };
        if c.vocal_cd <= 0.0 {
            c.vocal_cd = 14.0 + (c.id % 9) as f32;
            if !self.holds_its_tongue(c, None) {
                self.fx_as(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 3.0, Some(heard::THREAT));
            }
        }
        true
    }

    /// Where to next: along the trail, straight to its freshest mark in reach; or round the last one until it finds more. False if it has lost it.
    fn next_mark(&mut self, c: &mut Creature, id: u32) -> bool {
        if let Some((m, way)) = self.sniffs(c, id, c.hound.mark.2) {
            (c.hound.mark, c.hound.way, c.hound.cast, c.hound.goal, c.hound.leg) = (m, way, 0, (m.0, m.1), 0.0);
            return true;
        }
        if dist(c.x, c.y, c.hound.goal.0, c.hound.goal.1) > 20.0 + c.radius() * 0.5 && c.hound.leg < 9.0 {
            return true;
        }
        c.hound.leg = 0.0;
        while c.hound.cast < 2 * RING {
            let (k, wide) = (c.hound.cast % RING, if c.hound.cast < RING { WIDE } else { 2.0 * WIDE });
            c.hound.cast += 1;
            // (ahead first, then to one side and the other, and behind last)
            let a = c.hound.way + ((k + 1) / 2) as f32 * std::f32::consts::TAU / RING as f32 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let to = (c.hound.mark.0 + a.cos() * wide, c.hound.mark.1 + a.sin() * wide);
            if self.terrain.is_land(to.0, to.1) && self.terrain.depth_at(to.0, to.1) < 0.4 && self.can_get_to(c, to.0, to.1) {
                c.hound.goal = to;
                return true;
            }
        }
        false
    }

    /// One that was hurt a little while ago and has pulled itself together goes after whoever did it.
    pub(super) fn broods(&mut self, c: &mut Creature) {
        if c.hound.foe.is_some() || self.time < c.hound.rest || !c.vindictive() {
            return;
        }
        let did = c.ties.iter().filter(|b| matches!(b.tie, Tie::Rival | Tie::Quarry | Tie::Attacker | Tie::Better) && b.days <= FRESH).max_by(|a, b| a.s.total_cmp(&b.s)).map(|b| b.id);
        let Some(o) = did.and_then(|id| self.get(id)).copied().filter(|o| dist(o.x, o.y, c.x, c.y) < NEAR) else { return };
        self.wont_let_go(c, &o);
    }

    /// For the notices: what one that has set out is up to.
    pub fn rage_news(&self, r: &Rage) -> Option<(String, f32, f32)> {
        let (c, o) = (self.get(r.id).filter(|c| c.alive)?, self.get(r.foe).filter(|o| o.alive)?);
        let why = if let Some(b) = c.tie_to(o.id) {
            match b.tie {
                Tie::Attacker => "which bit it",
                Tie::Quarry => "which struck back at it",
                Tie::Rival => "which traded blows with it",
                Tie::Better => "which got the better of it",
                _ => "which got away from it",
            }
        } else {
            "which got away from it"
        };
        Some((format!("{} has a grudge against {}, {}, and is tracking it down.", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp), why), c.x, c.y))
    }
}
