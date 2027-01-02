// Spiteful animals (Jon, 26 Dec 2026): a rare trait of the aggressive hunters. One that has been after the spy and loses him doesn't
// shrug it off as the others do: it follows his footprints, by the very rules the hunter killers go by (a lone print here and there on
// grass, all of them on mud and sand, none on roads, rock, floors or in water), and goes for him again if it catches up. It gives up
// once it is hungry or thirsty*, in a bad position (hurt, up against something mightier, or far from its pack), or has come far
// enough, and of course where the prints give out. (* Jon's; the figures are mine.)
//
// It takes no throw of the island's dice, and nobody but the spy is ever tracked: The Living Island is as it was. ISLA_SPITE=off
// leaves it out.
use super::*;
use crate::sim::stories::{Kind, NOBODY};

/// What stands in `heed_id` of an animal that is following his tracks. (It goes by the same road as one that has heard a cry.)
pub const TRACKS: u32 = u32::MAX;
/// One in so many of the aggressive is born with it, and how aggressive that is.
const RARE: u32 = 2;
const FIERCE: f32 = 7.0;
/// It gives up under this much food or water (of 100), or this share of its health; after so long; and once it has walked so far on his
/// track, and further for each point of aggression over 7. (1500 and 300 until 28 Dec 2026, which is half a minute's walk.)
/// (More persistent since 1 Jan 2027, as Jon asked: until then 30, 25, 0.55, 240 s, 5000 and 1000, and one ring.)
const HUNGRY: f32 = 20.0;
const THIRSTY: f32 = 18.0;
const HURT: f32 = 0.45;
const LASTS: f32 = 420.0;
const FAR: (f32, f32) = (9000.0, 1500.0);
/// Where the prints stop it goes on the way the last one pointed, as a hunter killer does (`CASTS`), and then so many legs in a ring this
/// far round that print, and as many again in a ring twice as wide, before it owns that it has lost him. It takes up prints left from this long before it last saw him.
const RINGS: u32 = 8;
const RING: f32 = 240.0;
const JUST_BEFORE: f32 = 4.0;
/// On his track it calls out as it sets out and then now and again (Jon, 29 Dec 2026): so many seconds apart, and up to so many more.
/// Every third time it is its threat, not its call.
const CALLS: (f32, f32) = (12.0, 10.0);
/// A Deinosuchus (Jon, 29 Dec 2026: some are spiteful too; how is mine) goes after him no further from fresh water than this: more than
/// twice as far as after any other prey. Water is no bar to it. Where his trail goes further inland, or gives out, it goes back
/// to the water nearest there and lies in wait for him, silent, for the rest of its rage.
pub(in crate::sim) const SHORE: f32 = 450.0;
/// (what stands in `cast` of one that lies in wait)
const WAITS: u32 = 1000;
/// A pack animal goes no further than this from its pack.
const LEASH: f32 = 2200.0;
/// (Since 2 Jan 2027, Jon: "improve the tracking": it goes straight to his freshest print in reach instead of print by print, casts
/// about in a third ring, and where the prints give out it has wind of him from this near, and further when the wind comes from him.)
const WINDS_HIM: (f32, f32) = (110.0, 130.0);
/// It smells where he trod this near, further with the wind from there, for so many seconds (not in water).
const NOSE: (f32, f32, f32) = (55.0, 45.0, 60.0);
/// How much faster than a hunter killer it follows.
const HOTFOOT: f32 = 1.25;
/// It minds a mightier animal, awake, within so far.
const MINDS: f32 = 300.0;
/// One that caught up with him and has had no eye for him for so long has let him go.
const IDLE: f32 = 25.0;

fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_SPITE").as_deref() == Ok("off"))
}

impl Creature {
    pub fn spiteful(&self) -> bool {
        let lot = self.id.wrapping_mul(0x9E37_79B1).rotate_left(15).wrapping_mul(0x85EB_CA77) >> 16;
        self.def().diet == Diet::Carn && self.stat(AGG) >= FIERCE && lot % RARE == 0
    }
}

/// One that won't let it go.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Grudge {
    pub id: u32,
    /// The last of his prints it came to, which way that pointed, and how often it has cast about since.
    n: u32,
    a: f32,
    cast: u32,
    pub goal: (f32, f32),
    /// Since when, how long it has been making for this spot, and how far it has come.
    pub since: f32,
    leg_t: f32,
    gone: f32,
    at: (f32, f32),
    /// Where the last print was, or where it last saw him, to search round.
    #[serde(skip)]
    round: (f32, f32),
}

/// When one that is after him last had him in sight, where he was, and which way he was going.
#[derive(Clone, Copy)]
pub struct Sight {
    pub id: u32,
    pub at: (f32, f32),
    pub t: f32,
    pub a: f32,
}

impl World {
    pub fn tracks_him(&self, c: &Creature) -> bool {
        c.heed == Heed::Meal && c.heed_id == TRACKS
    }

    /// Whether a spiteful animal would go there after him: a Deinosuchus only so far from the water.
    fn in_its_reach(&self, c: &Creature, x: f32, y: f32) -> bool {
        c.sp != DSUC || self.nearest_water(x, y, false).map_or(false, |w| w.2 <= SHORE)
    }

    /// (Deinosuchus) It has followed him as far as it will: to the water nearest where his trail went. False if it has been, or there is none.
    fn lies_in_wait(&self, g: &mut Grudge, c: &Creature) -> bool {
        if c.sp != DSUC || g.cast == WAITS {
            return false;
        }
        let Some((x, y, _)) = self.nearest_water(g.goal.0, g.goal.1, false).filter(|w| dist(w.0, w.1, c.x, c.y) < 1500.0) else { return false };
        (g.cast, g.goal) = (WAITS, (x, y));
        true
    }

    /// Whether it lies in the water now, waiting for him to come back.
    pub fn lies_in_wait_for_him(&self, c: &Creature) -> bool {
        self.tracks_him(c) && c.state == State::LyingInWait
    }

    /// Why it would let him go now.
    fn lets_go(&self, c: &Creature, g: &Grudge) -> Option<&'static str> {
        if c.hunger < HUNGRY || c.thirst < THIRSTY {
            return Some("hunger");
        }
        if c.health < c.max_health() * HURT || c.wound_serious > 0.0 || c.broken_leg > 0.0 || c.flee_t > 0.0 {
            return Some("hurt");
        }
        if g.gone > FAR.0 + FAR.1 * (c.stat(AGG) - FIERCE) || self.time - g.since > LASTS {
            return Some("far");
        }
        if c.group.and_then(|q| self.group_idx(q)).map_or(false, |q| self.groups[q].count > 1 && dist(self.groups[q].cx, self.groups[q].cy, c.x, c.y) > LEASH) {
            return Some("pack");
        }
        let own = self.side_of(c);
        let mightier = self.creature_grid.any(c.x, c.y, MINDS, |j| {
            let q = &self.creatures[j];
            let foe = q.is_carn() || q.irate_at == Some(c.id) || self.is_killer(q.id);
            q.alive && q.id != c.id && foe && q.state != State::Sleeping && (q.group.is_none() || q.group != c.group) && (self.is_killer(q.id) || gives_way(c, own, self.side_of(q))) && dist(q.x, q.y, c.x, c.y) < MINDS
        });
        mightier.then_some("mightier")
    }

    /// Who has just lost him and won't have it, and how those on his track get on.
    pub(in crate::sim) fn bears_grudges(&mut self, h: &mut Hunt, dt: f32) {
        if off() || self.decoy.is_some() {
            return;
        }
        let Some(him) = self.spy.as_ref().map(|s| s.id) else { return };
        let now = self.time;
        // those after him now, and those that were a moment ago
        for j in 0..self.creatures.len() {
            let q = self.creatures[j];
            if !(q.alive && (q.target_id == Some(him) || q.state == State::Vendetta && q.irate_at == Some(him))) || !q.spiteful() || self.is_killer(q.id) {
                continue;
            }
            h.after.retain(|a| a.0 != q.id);
            if let Some(r) = h.raged.iter_mut().find(|r| r.0 == q.id) {
                r.1 = now;
            }
            h.after.push((q.id, now, q.last_seen_x, q.last_seen_y));
            // (it goes on looking for him for 20 s and more after he is out of its sight: his trail begins where it saw him last, not
            // where he is by the time it stops)
            let at = (q.last_seen_x, q.last_seen_y);
            let old = h.sights.iter().find(|s| s.id == q.id).copied();
            let new = old.map_or_else(|| self.get(him).map_or(false, |m| dist(m.x, m.y, at.0, at.1) < 60.0), |s| s.at != at);
            // (none is known of, and he isn't there: it is from before a save, and there is no telling how old it is)
            if q.state == State::Vendetta || new {
                let a = old.filter(|s| dist(s.at.0, s.at.1, at.0, at.1) > 0.5).map_or_else(|| self.get(him).map_or(0.0, |m| m.heading), |s| (at.1 - s.at.1).atan2(at.0 - s.at.0));
                h.sights.retain(|s| s.id != q.id);
                h.sights.push(Sight { id: q.id, at, t: now, a });
            }
        }
        let lost: Vec<_> = h.after.iter().copied().filter(|a| now - a.1 > dt * 1.5).collect();
        h.after.retain(|a| now - a.1 <= dt * 1.5);
        for (id, _, x, y) in lost {
            let Some(c) = self.get(id).copied().filter(|c| c.alive && c.heed != Heed::Meal && !matches!(c.state, State::Feeding | State::Fleeing) && !(c.state == State::Sleeping && c.sleep_need > sleep::TOO_TIRED)) else { continue };
            // (one in a vendetta has him in sight all along, so where it last was is as good)
            let at = if (x, y) == (0.0, 0.0) || dist(x, y, c.x, c.y) > 700.0 { (c.x, c.y) } else { (x, y) };
            let a = h.sights.iter().find(|s| s.id == id).map_or((at.1 - c.y).atan2(at.0 - c.x), |s| s.a);
            let g = Grudge { id, n: 0, a, cast: 0, goal: at, since: now, leg_t: 0.0, gone: 0.0, at: (c.x, c.y), round: at };
            if self.lets_go(&c, &g).is_some() {
                continue;
            }
            h.grudges.retain(|q| q.id != id);
            h.grudges.push(g);
            h.tally.grudges += 1;
            let q = &mut self.creatures[self.index[&id]];
            (q.heed, q.heed_id, q.heed_at, q.heed_t, q.hunt_rest) = (Heed::Meal, TRACKS, at, 8.0, 0.0);
            // (it had him in its mind a moment ago: if it has just lain down for its day's or night's sleep, it gets up again)
            if matches!(q.state, State::Sleeping | State::SeekingShelter) {
                (q.state, q.sleep_t, q.has_bed) = (State::Investigating, 0.0, false);
            }
            self.tell_him(&c, "won't let you go: it is following your tracks");
            h.raged.retain(|r| r.0 != id);
            h.raged.push((id, now, true));
            self.stories.rage(id, Kind::Rage, "");
        }
        for mut g in std::mem::take(&mut h.grudges) {
            let Some(c) = self.get(g.id).copied().filter(|c| c.alive) else { continue };
            if !self.tracks_him(&c) {
                if c.target_id == Some(him) {
                    h.tally.caught_up += 1;
                    self.stories.rage(c.id, Kind::RageMet, "");
                }
                continue;
            }
            g.gone += dist(c.x, c.y, g.at.0, g.at.1);
            g.at = (c.x, c.y);
            g.leg_t += dt;
            let there = dist(c.x, c.y, g.goal.0, g.goal.1) < 26.0 + c.radius() * 0.5;
            let mut why = self.lets_go(&c, &g);
            if g.cast == WAITS {
                // (it waits until its rage has burned out)
                why = why.map(|w| if w == "far" { "trail" } else { w });
            } else if why.is_none() && !self.in_its_reach(&c, g.goal.0, g.goal.1) {
                why = (!self.lies_in_wait(&mut g, &c)).then_some("trail");
            } else if why.is_none() && (there || g.leg_t > 9.0) {
                let on = self.next_print_for(h, &mut g, &c) && self.in_its_reach(&c, g.goal.0, g.goal.1);
                why = (!on && !self.lies_in_wait(&mut g, &c)).then_some("trail");
                g.leg_t = 0.0;
            }
            if let Some(r) = h.raged.iter_mut().find(|r| r.0 == g.id) {
                r.1 = now;
            }
            let q = &mut self.creatures[self.index[&g.id]];
            let Some(why) = why else {
                (q.heed_at, q.heed_t) = (g.goal, 8.0);
                if q.vocal_cd <= 0.0 && g.cast != WAITS {
                    // (no throw of the island's dice: by its number and the time)
                    let lot = q.id.wrapping_mul(0x9E37_79B1).wrapping_add(now as u32).wrapping_mul(0x85EB_CA77) >> 16;
                    q.vocal_cd = CALLS.0 + CALLS.1 * (lot % 1000) as f32 / 1000.0;
                    let voice = if lot % 3 == 0 { heard::THREAT } else { heard::CALL };
                    self.fx_as(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 4.0, Some(voice));
                }
                h.grudges.push(g);
                continue;
            };
            (q.heed, q.heed_t) = (Heed::None, 0.0);
            q.hunt_rest = 8.0;
            self.tell_him(&c, "has given up on you");
            h.let_go.push((g.id, now - g.since, why));
            self.let_go(h, g.id, why);
        }
        // (and those that came up with him, and have turned to something else since)
        let idle: Vec<u32> = h.raged.iter().filter(|r| r.2 && now - r.1 > IDLE).map(|r| r.0).collect();
        for id in idle {
            let c = self.get(id).copied().filter(|c| c.alive);
            let why = c.map_or("", |c| if c.hunger < HUNGRY || c.thirst < THIRSTY { "hunger" } else if c.health < c.max_health() * HURT || c.is_injured() { "hurt" } else { "other" });
            if c.is_some() {
                self.let_go(h, id, why);
            } else {
                h.raged.iter_mut().filter(|r| r.0 == id).for_each(|r| r.2 = false);
            }
        }
    }

    /// The end of a rage, for the animal's story.
    fn let_go(&mut self, h: &mut Hunt, id: u32, why: &str) {
        if let Some(r) = h.raged.iter_mut().find(|r| r.0 == id && r.2) {
            r.2 = false;
            self.stories.rage(id, Kind::RageOver, why);
        }
    }

    /// He is dead or away: how that is for those still in a rage at him.
    pub(super) fn rages_end(&mut self) {
        let Some(mut h) = self.hunt.take() else { return };
        let (won, by) = self.spy.as_ref().map_or((false, NOBODY), |s| (s.end == Some(End::Extracted), s.by_id));
        for r in h.raged.iter_mut().filter(|r| r.2) {
            r.2 = false;
            if self.index.contains_key(&r.0) {
                let done = r.0 == by && !won;
                self.stories.rage(r.0, if done { Kind::RageKilled } else { Kind::RageOver }, if won { "gone" } else { "robbed" });
            }
        }
        self.hunt = Some(h);
    }

    /// Those that have been in a rage at him.
    pub fn raged(&self) -> Vec<u32> {
        self.hunt.as_ref().map_or(Vec::new(), |h| h.raged.iter().map(|r| r.0).collect())
    }

    /// The next of his prints on from the last one, or a leg further the way that one pointed. False when it has lost them.
    fn next_print_for(&self, h: &Hunt, g: &mut Grudge, c: &Creature) -> bool {
        let across = |p: &Print| if g.n == 0 || p.n <= g.n + 2 { 150.0 } else if self.many_prints { PRINT_ACROSS } else { PRINT_NEXT };
        // (where it lost him, only what he has left since it saw him last)
        let saw = h.sights.iter().find(|s| s.id == g.id).map_or(g.since - 20.0, |s| s.t - JUST_BEFORE);
        let fresh = |p: &&Print| if g.n == 0 { p.t > saw } else { p.n > g.n };
        let next = h.prints.iter().filter(fresh).filter(|p| dist(p.x, p.y, c.x, c.y) < across(p) && !self.wall_between(p.x, p.y, c.x, c.y));
        // (a Deinosuchus takes print by print, so that it stops where the trail leaves the shore)
        let next = if g.n == 0 || c.sp != DSUC { next.max_by_key(|p| p.n) } else { next.min_by_key(|p| p.n) };
        if let Some(p) = next {
            (g.n, g.a, g.cast, g.goal, g.round) = (p.n, p.a, 0, (p.x, p.y), (p.x, p.y));
            return true;
        }
        // where there is no print it still smells where he trod, if that was not long ago and is close by
        let upwind = |p: &Print| ((c.x - p.x) * self.wind_now.0 + (c.y - p.y) * self.wind_now.1) / dist(p.x, p.y, c.x, c.y).max(1.0);
        let smells = |p: &&Print| fresh(p) && self.time - p.t < NOSE.2 && dist(p.x, p.y, c.x, c.y) < NOSE.0 + NOSE.1 * upwind(p).max(0.0) && !self.wall_between(p.x, p.y, c.x, c.y);
        if let Some(p) = h.steps.iter().filter(smells).max_by_key(|p| p.n).filter(|_| c.sp != DSUC) {
            (g.n, g.a, g.cast, g.goal, g.round) = (p.n, p.a, 0, (p.x, p.y), (p.x, p.y));
            return true;
        }
        if let Some(at) = self.has_wind_of_him(c).filter(|_| c.sp != DSUC) {
            g.goal = at;
            return true;
        }
        if g.round == (0.0, 0.0) {
            g.round = (c.x, c.y); // (from a save)
        }
        let dry = |to: (f32, f32)| self.terrain.is_land(to.0, to.1) && if c.sp == DSUC { self.in_its_reach(c, to.0, to.1) } else { self.terrain.depth_at(to.0, to.1) < 0.4 };
        // (a road takes no prints, nor does water: it doesn't go on over those blindly, but looks for where he came off them)
        if g.cast >= CASTS || self.road_near(c.x, c.y, 60.0).is_some() {
            return self.rings_round(g, if c.sp == DSUC { 2 } else { 3 }, dry);
        }
        let side = if g.cast % 2 == 0 { 1.0 } else { -1.0 } * if g.cast == 0 { 1.0 } else { 2.0 };
        let to = (c.x + g.a.cos() * CAST.0 - g.a.sin() * CAST.1 * side, c.y + g.a.sin() * CAST.0 + g.a.cos() * CAST.1 * side);
        g.cast += 1;
        g.goal = to;
        dry(to) || self.rings_round(g, if c.sp == DSUC { 2 } else { 3 }, dry)
    }

    /// Where he is, if its nose tells it: not through walls, nor in the water, nor up a tree, nor over smoke.
    fn has_wind_of_him(&self, c: &Creature) -> Option<(f32, f32)> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none() && !s.swimming && s.kit.up.is_none() && s.kit.clouds.is_empty())?;
        let d = dist(s.x, s.y, c.x, c.y);
        let from = ((c.x - s.x) * self.wind_now.0 + (c.y - s.y) * self.wind_now.1) / d.max(1.0);
        (d < WINDS_HIM.0 + WINDS_HIM.1 * from.max(0.0) && !self.wall_between(s.x, s.y, c.x, c.y)).then_some((s.x, s.y))
    }

    /// The next leg of the ring round the last print: ahead first, then to one side and the other, and behind last. False after the last.
    fn rings_round(&self, g: &mut Grudge, rings: u32, dry: impl Fn((f32, f32)) -> bool) -> bool {
        g.cast = g.cast.max(CASTS);
        while g.cast < CASTS + rings * RINGS {
            let (k, wide) = ((g.cast - CASTS) % RINGS, RING * (1 + (g.cast - CASTS) / RINGS) as f32);
            g.cast += 1;
            let a = g.a + ((k + 1) / 2) as f32 * std::f32::consts::TAU / RINGS as f32 * if k % 2 == 0 { 1.0 } else { -1.0 };
            g.goal = (g.round.0 + a.cos() * wide, g.round.1 + a.sin() * wide);
            if dry(g.goal) {
                return true;
            }
        }
        false
    }

    /// A line for the player, if he can know: it is in his sight or near enough to be heard.
    fn tell_him(&mut self, c: &Creature, what: &str) {
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none() && !s.kit.asleep) else { return };
        let d = dist(s.x, s.y, c.x, c.y);
        if d < 260.0 || d < 900.0 && self.spy_sees(c.x, c.y, c.radius()) {
            let line = format!("The {} {what}", c.def().name);
            self.spy.as_mut().unwrap().note(line);
        }
    }

    /// One step of an animal on his track (instead of its own hunting). It goes for him as soon as it sees him again.
    pub(in crate::sim) fn on_his_track(&mut self, c: &mut Creature, frac: &mut f32) -> bool {
        c.heed_t = c.heed_t.max(0.0);
        let him = self.spy.as_ref().filter(|s| s.end.is_none()).and_then(|s| self.get(s.id)).copied();
        let Some(him) = him.filter(|_| c.heed_t > 0.0) else {
            c.heed = Heed::None;
            return false;
        };
        if self.can_see(c, &him, c.vision() * self.vision_mult()) && self.can_get_to(c, him.x, him.y) && self.in_its_reach(c, him.x, him.y) {
            c.heed = Heed::None;
            (c.target_id, c.committed_to) = (Some(him.id), Some(him.id));
            (c.last_seen_x, c.last_seen_y) = (him.x, him.y);
            (c.search_t, c.chase_t, c.hunt_rest) = (12.0, 0.0, 0.0);
            c.state = State::Hunting;
            return false;
        }
        (c.tx, c.ty) = c.heed_at;
        let waits = c.sp == DSUC && self.hunt.as_ref().map_or(false, |h| h.grudges.iter().any(|g| g.id == c.id && g.cast == WAITS));
        if waits && dist(c.x, c.y, c.tx, c.ty) < 26.0 + c.radius() * 0.5 {
            c.state = State::LyingInWait;
            (c.tx, c.ty) = (c.x, c.y);
            *frac = 0.0;
            return true;
        }
        c.state = State::Investigating;
        // (nose to the ground: no faster than a hunter killer on a trail)
        *frac = if dist(c.x, c.y, c.tx, c.ty) < 12.0 { 0.0 } else { (TRAILING * if c.sp == DSUC { 1.0 } else { HOTFOOT } / (c.def().max_speed * c.speed_mult()).max(1.0)).min(0.65) };
        true
    }

    /// A Carnotaurus on his track, for a picture (`ISLA_SPY=spiteful`): on the spot `hunter-gear` uses, the hunters sent away.
    pub fn stage_spite(&mut self) {
        self.stage_hunt("hunter-gear");
        let Some(s) = self.spy.as_ref().map(|s| (s.x, s.y)) else { return };
        let ids = self.killer_ids.clone();
        self.creatures.retain(|c| !ids.contains(&c.id));
        let mut c = self.new_creature(CARN, s.0 + 235.0, s.1 - 20.0, 1.0, true, false);
        c.age = c.def().growth_s() * 1.3;
        c.stats[AGG] = 9.0;
        (c.hunger, c.thirst, c.heading) = (60.0, 90.0, std::f32::consts::PI);
        (c.heed, c.heed_id, c.heed_at, c.heed_t) = (Heed::Meal, TRACKS, (s.0 + 190.0, s.1), 8.0);
        c.state = State::Investigating;
        let (id, now) = (c.id, self.time);
        self.creatures.push(c);
        self.rebuild_index();
        if let Some(s) = self.spy.as_mut() {
            s.stance = Stance::Prone;
        }
        self.tell_him(&c, "won't let you go: it is following your tracks");
        if let Some(h) = self.hunt.as_mut() {
            (h.cams, h.show, h.prints) = (Vec::new(), Show::default(), Vec::new());
            for n in 0..4u32 {
                h.prints.push(Print { n: n + 1, x: s.0 + 235.0 - 45.0 * n as f32, y: s.1 + 6.0 * (n as f32 * 1.7).sin(), t: now, age: 20.0, life: PRINT_GRASS, a: std::f32::consts::PI, blood: false });
            }
            h.grudges.push(Grudge { id, n: 1, a: std::f32::consts::PI, cast: 0, goal: (s.0 + 190.0, s.1), since: now, leg_t: 0.0, gone: 0.0, at: (c.x, c.y), round: (s.0 + 190.0, s.1) });
        }
    }
}
