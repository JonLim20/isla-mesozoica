// It presses on (Jon, 28 Dec 2026: "Whenever I want to disengage, I just walk away"). In his last two fights a roll with smoke and a walk
// were enough: with no sight of him for five seconds it was as if there had been no fight. It stood and listened before a house that its
// guesses pointed to, or lay by a door he had long since left, while he walked off in plain hearing.
//
// So when it loses him in the middle of a fight it goes on after him, fast: to where it last saw or heard him, on the way he was going, along
// fresh prints if it comes on any, and from side to side ahead where there are none. Each new sight or sound of him sets it going afresh. It
// goes by nothing but those: a man who creeps, breaks his trail, turns off or goes to ground in a house can still be rid of it. Only the house
// he was last known to be in is searched meanwhile. `ISLA_PRESS=off` leaves this out. The numbers are mine.
use super::*;

/// It presses on for so long after the last word of him, at this pace, in so many legs of so far.
const PRESSES_FOR: f32 = 35.0;
pub(super) const PRESSING: f32 = 72.0;
const LEGS: u32 = 8;
const LEG: f32 = 130.0;
/// How far to either side a leg goes, in turn.
const SIDES: [f32; 8] = [0.0, 0.0, 0.6, -0.6, 0.0, -0.9, 0.9, 0.0];

/// How fast it takes him to go, and how far from where it last saw him it reckons with him: it makes for where he will be by the time it is there.
const HIS_PACE: f32 = 45.0;
const RECKONS: (f32, f32) = (90.0, 420.0);
/// So often it goes round to another way out of the house he went into, before it goes in.
const CUTS_OFF: f32 = 0.35;

/// The search it presses: since which word of him, where that was and which way he was going, and the legs gone since.
#[derive(Clone, Copy, Debug, Default)]
pub struct Press {
    at: f32,
    from: (f32, f32),
    head: f32,
    legs: u32,
    leg_at: f32,
    /// Where it stood when it last had word of him, and the way out of a house it makes for.
    stood: (f32, f32),
    out: Option<(f32, f32)>,
}

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("ISLA_PRESS").map_or(true, |v| v != "off"))
}

impl Killer {
    /// The prints it followed have given out.
    pub(super) fn ends_trail(&mut self, now: f32) {
        if let Plan::Trail(n, true) = self.plan {
            self.arms.trail_end = self.arms.trail_end.max(n);
        }
        self.lost_trail = now;
    }
}

impl World {
    /// It has lost him in a fight.
    pub(super) fn begins_press(&self, k: &mut Killer) {
        if on() && word_of(k).map_or(false, |w| self.time - w.2 < PRESSES_FOR) {
            k.arms.press = Some(Press::default());
        }
    }

    /// Where he must be by now if it lost him at `from`, going that way: somewhere it couldn't see him from where it stood, near enough for him
    /// to have got to, and far enough on that it meets him there. (From the lie of the land and the houses alone: not from where he is.)
    fn reckons(&self, h: &mut Hunt, p: &Press, c: &Creature) -> Option<(f32, f32)> {
        let mut best: Option<(f32, (f32, f32))> = None;
        for _ in 0..24 {
            let (turn, news) = (h.rng.range(-1.3, 1.3), self.time - p.at);
            let a = p.head + turn;
            let mut r = RECKONS.0;
            for _ in 0..3 {
                let q = (p.from.0 + a.cos() * r, p.from.1 + a.sin() * r);
                r = (HIS_PACE * (news + dist(c.x, c.y, q.0, q.1) / PRESSING)).clamp(RECKONS.0, RECKONS.1);
            }
            let q = (p.from.0 + a.cos() * r, p.from.1 + a.sin() * r);
            if !self.terrain.is_land(q.0, q.1) || self.terrain.depth_at(q.0, q.1) > 0.3 || self.indoors(q.0, q.1) || !self.can_get_to(c, q.0, q.1) {
                continue;
            }
            // (in view of where it stood he would still be in its sight; and men keep to the roads)
            let open = self.view_share(p.stood.0, p.stood.1, q.0, q.1) > 0.0 && self.line_of_sight(p.stood.0, p.stood.1, q.0, q.1);
            let cost = turn.abs() + if open { 1.2 } else { 0.0 } - if self.road_near(q.0, q.1, 40.0).is_some() { 0.4 } else { 0.0 };
            if best.map_or(true, |b| cost < b.0) {
                best = Some((cost, q));
            }
        }
        best.map(|b| b.1)
    }

    /// The way out of house `b` by which one who was at `from`, going that way, would leave it: not the one it stands at itself.
    fn way_out(&self, b: usize, from: (f32, f32), head: f32, me: (f32, f32)) -> Option<(f32, f32)> {
        let p = &self.nav.as_ref()?.ruins.buildings[b];
        (0..p.openings.len()).filter(|&i| p.openings[i].b.is_none() && p.openings[i].width > 14.0).map(|i| self.before_that(b, i)).filter(|o| dist(o.0, o.1, me.0, me.1) > 60.0).min_by(|q, r| {
            let off = |o: &(f32, f32)| turn_between((o.1 - from.1).atan2(o.0 - from.0), head).abs();
            off(q).total_cmp(&off(r))
        })
    }

    /// One thought of its search. False when it isn't pressing one, or leaves it to its search of a house.
    pub(super) fn presses(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) -> bool {
        let Some(mut p) = k.arms.press else { return false };
        let now = self.time;
        let word = word_of(k).filter(|w| now - w.2 < PRESSES_FOR && now >= k.lull);
        let Some((x, y, at)) = word else {
            k.arms.press = None;
            return false;
        };
        k.pause = 0.0;
        let fresh = at > p.at;
        if fresh {
            // which way he is going: as it saw him go, or from the last word of him to this one, or away from it
            let went = k.seen.filter(|g| g.at == at && g.vx.hypot(g.vy) > 5.0).map(|g| g.vy.atan2(g.vx));
            let moved = (p.at > 0.0 && dist(p.from.0, p.from.1, x, y) > 60.0).then(|| (y - p.from.1).atan2(x - p.from.0));
            let head = went.or(moved).unwrap_or(if p.at > 0.0 { p.head } else { (y - c.y).atan2(x - c.x) });
            p = Press { at, from: (x, y), head, legs: 0, leg_at: now, stood: (c.x, c.y), out: None };
            if let Some((b, _)) = self.nav.as_ref().and_then(|n| n.room_at(x, y)).filter(|_| k.keen() > 0.0 && h.rng.chance(CUTS_OFF)) {
                p.out = self.way_out(b, (x, y), head, (c.x, c.y));
            }
        }
        // (round to where he would come out of it)
        if let Some(o) = p.out {
            if dist(c.x, c.y, o.0, o.1) > 25.0 && now - at < 9.0 {
                if k.plan != Plan::Search {
                    (k.plan, k.since) = (Plan::Search, 0.0);
                }
                (k.goal, k.pace) = (o, PRESSING);
                k.arms.press = Some(p);
                return true;
            }
            p.out = None;
        }
        // he was last in a house: through that one, without standing before it first
        if let Some((b, _)) = self.nav.as_ref().and_then(|n| n.room_at(x, y)).filter(|r| !k.combed.iter().any(|q| q.0 == r.0 && q.1 > at)) {
            k.arms.press = Some(p);
            if k.plan != Plan::House(b) {
                (k.plan, k.since, k.pause) = (Plan::House(b), 0.0, 0.0);
                k.rooms.clear();
                k.wits.door = None;
                k.goal = self.before_door(c, b);
            }
            return false;
        }
        k.pace = PRESSING;
        // prints on the way
        if !matches!(k.plan, Plan::Trail(..)) && !fresh && now - k.lost_trail > 2.0 && self.finds_trail(h, k, c) {
            k.arms.press = Some(p);
            return true;
        }
        if let Plan::Trail(..) = k.plan {
            if !fresh && self.follows(h, k, c) {
                k.pace = PRESSING;
                k.arms.press = Some(p);
                return true;
            }
            k.ends_trail(now);
        }
        if k.plan != Plan::Search {
            (k.plan, k.since) = (Plan::Search, 0.0);
        }
        // to where that was, and on from there leg by leg
        let there = dist(c.x, c.y, k.goal.0, k.goal.1) < 40.0;
        if fresh && k.keen() > 0.0 {
            // (it knows the ground: to where he must be by now, out of its sight)
            k.goal = self.reckons(h, &p, c).unwrap_or((x, y));
        } else if fresh {
            k.goal = (x, y);
        } else if there || now - p.leg_at > 7.0 {
            let base = if there { (c.x, c.y) } else { p.from };
            // (over or round a house that is in the way)
            let next = (p.legs..LEGS).find_map(|n| {
                [(0.0, 1.0), (0.0, 1.7), (0.4, 1.3), (-0.4, 1.3)].iter().find_map(|(turn, far)| {
                    let a = p.head + SIDES[n as usize % SIDES.len()] + turn;
                    let to = (base.0 + a.cos() * LEG * far, base.1 + a.sin() * LEG * far);
                    (self.terrain.is_land(to.0, to.1) && self.terrain.depth_at(to.0, to.1) < 0.3 && !self.indoors(to.0, to.1) && self.can_get_to(c, to.0, to.1)).then_some((n, to))
                })
            });
            let Some((n, to)) = next else {
                k.arms.press = None;
                return false;
            };
            (p.legs, p.leg_at, k.goal) = (n + 1, now, to);
        }
        k.arms.press = Some(p);
        true
    }
}
