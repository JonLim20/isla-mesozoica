// The commandos track the player as a hunter killer does (Jon, 30 Dec 2026: "they use the same tracking logic as the hunter but move as slow
// as the player"). So each group of them has a hunter's mind (killer.rs, killer_guess.rs): the same guesses at where he may be, the same
// clues, footprints followed one by one, houses gone through. Only the searching part of it is asked: a man's fights are his own
// (squad.rs), and it never eats, sleeps or sets up cameras. The battle room only.
use super::*;

/// A group of men thinks through this.
#[derive(Clone)]
pub struct Tracker {
    h: Box<Hunt>,
}

/// A long way across country, by the map.
#[derive(Clone, Default)]
pub struct Route {
    way: Vec<(f32, f32)>,
    to: (f32, f32),
    t: f32,
}

impl Tracker {
    /// From a hunt just begun and one of its hunters.
    pub(in crate::sim) fn new(h: &Hunt, dice: u64) -> Option<Tracker> {
        let mut k = h.killers.first()?.clone();
        (k.lead, k.seen, k.sees, k.notice, k.cams, k.owed, k.hunger, k.lull, k.lost_trail) = (None, None, false, 0.0, 0, 0.0, 100.0, 0.0, -1e9);
        k.arms = Arms::default();
        k.wits.nap_at = f32::MAX;
        let mut h = Box::new(Hunt { killers: vec![k], prints: Vec::new(), steps: Vec::new(), show: Default::default(), files: Vec::new(), ..h.clone() });
        h.rng = Rng::new(dice);
        Some(Tracker { h })
    }

    fn k(&self) -> &Killer {
        &self.h.killers[0]
    }
    pub fn goal(&self) -> (f32, f32) {
        self.k().goal
    }
    /// It stands and looks about, or waits for him.
    pub fn stands(&self) -> bool {
        self.k().pause > 0.0
    }
    pub fn on_trail(&self) -> bool {
        matches!(self.k().plan, Plan::Trail(..))
    }
    /// The house it is going through.
    pub fn house(&self) -> Option<usize> {
        match self.k().plan {
            Plan::House(b) => Some(b),
            _ => None,
        }
    }
    /// How old the last clue is.
    pub fn news(&self, now: f32) -> f32 {
        self.k().lead.map_or(1e9, |l| now - l.at)
    }
    /// Where it was last sure of him, and when.
    pub fn lead(&self) -> Option<(f32, f32, f32, &'static str)> {
        self.k().lead.map(|l| (l.x, l.y, l.at, l.what.words()))
    }
    pub fn guesses(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.k().guesses.iter().map(|g| (g.x, g.y))
    }
    pub fn words(&self, now: f32) -> &'static str {
        let k = self.k();
        match k.plan {
            Plan::Trail(..) => "following footprints",
            Plan::House(_) => "searching houses",
            _ if k.pause > 0.0 && k.wits.waits => "lying in wait",
            _ if k.pause > 0.0 => "looking about",
            _ if self.news(now) < 240.0 => "on his heels",
            _ => "searching",
        }
    }
}

/// What a group is told of him: by one of its own who sees him, over the radio, or by its ears.
#[derive(Clone, Copy, PartialEq)]
pub enum Word {
    Seen,
    Radio,
    Shot,
}

impl World {
    /// Another one is to be looked for, who may be anywhere: what a mind had of the last one goes.
    pub(super) fn starts_afresh(&self, k: &mut Killer, rng: &mut Rng) {
        k.guesses = (0..GUESSES).map(|_| self.anywhere(rng)).collect();
        (k.lead, k.lost_trail) = (None, -1e9);
        if matches!(k.plan, Plan::Trail(..) | Plan::House(_)) {
            (k.plan, k.since, k.pause) = (Plan::Search, 0.0, 0.0);
        }
    }

    pub(in crate::sim) fn tracker_afresh(&self, t: &mut Tracker, rng: &mut Rng) {
        t.h.prints.clear();
        self.starts_afresh(&mut t.h.killers[0], rng);
    }

    /// The hunters that were after `man`, or are after nobody they know of.
    pub(in crate::sim) fn pack_afresh(&mut self, man: u32, rng: &mut Rng) {
        let Some(mut h) = self.hunt.take() else { return };
        for k in &mut h.killers {
            if self.muster.after.iter().any(|a| *a == (k.id, man)) {
                self.starts_afresh(k, rng);
            }
        }
        self.hunt = Some(h);
    }

    pub(in crate::sim) fn tracker_hears(&mut self, t: &mut Tracker, word: Word, at: (f32, f32), err: f32, head: Option<f32>) {
        let what = match word {
            Word::Seen => Sign::Seen,
            Word::Radio => Sign::Called,
            Word::Shot => Sign::Shot,
        };
        let c = Clue { what, x: at.0, y: at.1, err, at: self.time, head };
        self.learn(&mut t.h, 0, c);
    }

    /// Half a second of thought (`dt` says how much exactly): the men of the group are `men`, the first of them leads. `marks`: the player's prints.
    pub(in crate::sim) fn tracker_thinks(&mut self, t: &mut Tracker, men: &[(u32, f32)], marks: &mut pack::Track, dt: f32) {
        let had = self.spy.take();
        let all: Vec<(Creature, f32)> = men.iter().filter_map(|m| self.get(m.0).map(|c| (Creature { health: VIGOUR, heading: m.1, ..*c }, m.1))).collect();
        if let Some(&(c, gaze)) = all.first() {
            let h = &mut t.h;
            marks.lends(h);
            h.killers[0].id = c.id;
            let mut k = h.killers[0].clone_out();
            (k.hunger, k.owed, k.lull, k.seen, k.sees) = (100.0, 0.0, 0.0, None, false);
            k.arms.truce = 0.0;
            k.since += dt;
            k.pause = (k.pause - dt).max(0.0);
            if h.land.is_none() {
                h.land = self.hunt.as_ref().and_then(|g| g.land.clone());
            }
            self.guess_on(h, &mut k, dt);
            // (what any of them looks over, they all know of)
            for &(m, gaze) in &all {
                k.wits.gaze = gaze;
                self.crosses_off(h, &mut k, &m);
            }
            k.wits.gaze = gaze;
            self.weighs_clues(&mut k, &c);
            // (and whoever comes upon his prints calls the others)
            if !matches!(k.plan, Plan::Trail(..)) && self.time - k.lost_trail > 6.0 {
                for (m, _) in all.iter().skip(1) {
                    if self.finds_trail(h, &mut k, m) {
                        break;
                    }
                }
            }
            self.decide(h, &mut k, &c, None);
            h.killers[0] = k;
            h.show = Default::default();
            h.diary = Default::default();
            marks.lends(h);
        }
        self.spy = had;
    }

    /// The next place to make for on the way to `goal`: across country by the map.
    pub(in crate::sim) fn route_next(&mut self, r: &mut Route, at: (f32, f32), goal: (f32, f32), dt: f32) -> (f32, f32) {
        let left = dist(at.0, at.1, goal.0, goal.1);
        if left < 420.0 {
            r.way.clear();
            r.t = 0.0;
            return goal;
        }
        r.t -= dt;
        if r.t <= 0.0 || dist(r.to.0, r.to.1, goal.0, goal.1) > 200.0 + left * 0.1 {
            r.way = self.long_way(at, goal).unwrap_or_default();
            (r.to, r.t) = (goal, 25.0);
        }
        while r.way.len() > 1 && dist(r.way[0].0, r.way[0].1, at.0, at.1) < SQUARE * 1.1 {
            r.way.remove(0);
        }
        r.way.first().copied().unwrap_or(goal)
    }

    /// The player's steps, when no hunter is after him to take note of them.
    pub(in crate::sim) fn marks_steps(&mut self, marks: &mut pack::Track, dt: f32) {
        if let Some(mut h) = self.hunt.take() {
            marks.lends(&mut h);
            self.leave_prints(&mut h, dt);
            marks.lends(&mut h);
            self.hunt = Some(h);
        }
    }

    /// One of the men's grenades goes off: it hurts whatever is near, them as well.
    pub(in crate::sim) fn mans_grenade(&mut self, h: &mut Hunt, x: f32, y: f32, by: u32) {
        self.says("grenade_blast", 1.0, x, y, 3500.0);
        let mut near = Vec::new();
        self.creature_grid.query(x, y, fight::BLAST + 30.0, &mut near);
        for j in near {
            let j = j as usize;
            let q = self.creatures[j];
            let d = dist(q.x, q.y, x, y);
            if !q.alive || d >= fight::BLAST || self.view_share(x, y, q.x, q.y) <= 0.0 {
                continue;
            }
            let share = 1.0 - 0.6 * d / fight::BLAST;
            let angle = (q.y - y).atan2(q.x - x);
            if self.is_a_man(q.id) {
                self.man_loses(j, MANS_BLAST.1 * share, angle, "a commando's grenade", "commando's grenade");
                continue;
            }
            let dmg = MANS_BLAST.0 * share;
            let q = &mut self.creatures[j];
            q.health -= dmg;
            q.hurt_t = 0.45;
            if q.health <= 0.0 {
                (q.alive, q.cause) = (false, "a commando's grenade");
            }
            let q = *q;
            self.fx_as(Fx::BloodSpray, q.x, q.y, q.sp, angle, q.radius(), None);
            if let Some(k) = h.killers.iter_mut().find(|k| k.id == q.id) {
                k.arms.flinch = true;
                k.nap = 0.0;
                self.muster.shots.push((q.id, by, x, y, dmg));
            }
        }
        if let Some(mut s) = self.spy.take() {
            self.gunshot(&mut s, x, y, 900.0, 2600.0, None, false);
            self.spy = Some(s);
        }
    }
}

/// The most a commando's grenade does: to a hunter or a dinosaur, and to a man.
const MANS_BLAST: (f32, f32) = (75.0, 52.0);
