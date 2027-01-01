// The temper of a hunter killer (Jon, 26 Dec 2026). It doesn't always do what is wise. Now and then, and the more often the longer it
// has gone without a sight of him, it acts on a whim: it tries a house there is next to nothing to say he is in, turns back to where
// it has been, goes off to another settlement on a hunch, or drops the search and lies in wait. It may even batter down a door that is
// shut fast, seldom, and the likelier the more vexed it is. And it roars, so that he can hear how it is with it.
//
// A whim is thrown with the hunters' own dice and goes by what it knows. If it finds him that way it is luck, and rare luck.
use super::*;

/// It keeps its temper for so long after it last had him in sight (or came to the island), and has quite lost it after so long.
const CALM: f32 = 240.0;
const FURIOUS: f32 = 1200.0;
/// How patient each is: these seconds go by so much faster for the one than for the other.
const PATIENCE: (f32, f32) = (0.8, 1.25);
/// Every so often it may act on a whim: how likely that is while it is calm, and how much likelier when it is furious.
const EVERY: f32 = 45.0;
const WHIMS: (f32, f32) = (0.04, 0.30);
/// Not while it has news this fresh to go on.
/// (60 until 1 Jan 2027.)
const NEWS: f32 = 150.0;
/// How far off a house may be that it tries at random, and how likely it is to break into one that is shut fast: calm, and furious.
/// (Few houses are, so it is seldom* all the same: it takes time*.)
const A_HOUSE: f32 = 900.0;
const BATTERS: (f32, f32) = (0.1, 0.4);
/// So many of the houses are picked for a door that is shut fast, if there is one so near, whoever made it so: it tries that door first,
/// though there may be another way in. (Nearly every house has one, so it would never come to such a door otherwise.)
const SHUT_FAST: f32 = 0.25;
/// How long it lies in wait; and how long it holds to any other whim at the most.
const LIES: (f32, f32) = (40.0, 90.0);
const HOLDS_TO: f32 = 110.0;
const GOES_FAR: f32 = 260.0;
/// So vexed, it roars as it changes its mind half the time.
const ROARS_AT: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// Into a house: which, and whether it would break a door down that is shut fast.
    Door(usize, bool),
    /// Back to somewhere it has been.
    Back,
    /// Off to another settlement.
    Away,
    /// In wait beside a road.
    Lurk,
}

impl What {
    pub fn words(self) -> &'static str {
        match self {
            What::Door(..) => "trying a house at random",
            What::Back => "doubling back on a hunch",
            What::Away => "off to another settlement on a hunch",
            What::Lurk => "lying in wait",
        }
    }

    fn tale(self) -> &'static str {
        match self {
            What::Door(..) => "Picked a house at random and went to look inside.",
            What::Back => "Doubled back to where it had been, for no good reason.",
            What::Away => "Gave up on that part of the island and went off on a hunch.",
            What::Lurk => "Gave up searching for a while and lay in wait.",
        }
    }

    pub(super) fn house(self) -> Option<usize> {
        match self { What::Door(b, _) => Some(b), _ => None }
    }

    pub fn nth(self) -> usize {
        match self { What::Door(..) => 0, What::Back => 1, What::Away => 2, What::Lurk => 3 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Whim {
    pub what: What,
    pub at: (f32, f32),
    /// Where it looks from there.
    from: (f32, f32),
    /// The door that is shut fast that it wants to try first.
    pub(super) door: Option<usize>,
    began: f32,
    until: f32,
}

impl Killer {
    /// How far it has lost its patience, 0 to 1: the longer since it last saw him. (`came`: when it was put down.)
    pub fn vexed(&self, now: f32, came: f32) -> f32 {
        let own = PATIENCE.0 + (PATIENCE.1 - PATIENCE.0) * (self.id as f32 * 0.618_034).fract();
        let since = (now - self.seen.map_or(came, |g| g.at.max(came))) * own;
        ((since - CALM) / (FURIOUS - CALM)).clamp(0.0, 1.0)
    }

    pub fn mood(&self, now: f32, came: f32) -> &'static str {
        match self.vexed(now, came) {
            v if v < 0.1 => "calm",
            v if v < 0.45 => "restless",
            v if v < 0.85 => "frustrated",
            _ => "furious",
        }
    }

    /// (For the tests: it has taken it into its head to try that door.)
    pub(in crate::sim) fn takes_up(&mut self, b: usize, i: usize, breaks: bool, now: f32) {
        self.wits.whim = Some(Whim { what: What::Door(b, breaks), at: self.goal, from: self.goal, door: Some(i), began: now, until: now + HOLDS_TO });
        (self.plan, self.since, self.wits.door) = (Plan::House(b), 0.0, None);
        self.rooms.clear();
    }

    /// Whether it means to go through house `b` whatever the odds; and whether it would break in.
    pub(super) fn set_on(&self, b: usize) -> (bool, bool) {
        match self.wits.whim.map(|w| w.what) {
            Some(What::Door(a, breaks)) if a == b => (true, breaks),
            _ => (false, false),
        }
    }
}

impl World {
    /// It follows a whim, or has a new one. True if that is what it is about now.
    pub(in crate::sim) fn on_a_whim(&self, h: &mut Hunt, k: &mut Killer, c: &Creature, other: Option<Other>, news: f32) -> bool {
        let now = self.time;
        if let Some(w) = k.wits.whim {
            let told = k.lead.map_or(false, |l| l.at > w.began && news < NEWS);
            let there = dist(c.x, c.y, w.at.0, w.at.1) < 80.0;
            if told || now > w.until || matches!(w.what, What::Door(..)) || there && w.what != What::Lurk {
                k.wits.whim = None;
                if there && !told {
                    (k.goal, k.since) = ((c.x, c.y), 0.0);
                    k.pause = h.rng.range(2.0, 4.0);
                    return true;
                }
            } else {
                k.goal = w.at;
                if there {
                    k.pause = k.pause.max(1.0);
                    (k.wits.waits, k.wits.from) = (true, w.from);
                }
                return true;
            }
        }
        if now < k.wits.whim_t || news < NEWS || k.pause > 0.0 || k.wits.odd.is_some() {
            return false;
        }
        k.wits.whim_t = now + EVERY;
        let vexed = k.vexed(now, h.first.unwrap_or(now));
        if !h.rng.chance(WHIMS.0 + WHIMS.1 * vexed) {
            return false;
        }
        let Some((what, at, from)) = self.takes_a_whim(h, k, c, other, vexed) else { return false };
        let (what, at, door) = match what { What::Door(b, breaks) => self.or_a_fast_door(h, k, c, b, breaks, at), _ => (what, at, None) };
        let until = now + match what { What::Lurk => h.rng.range(LIES.0, LIES.1), What::Away => GOES_FAR, _ => HOLDS_TO };
        k.wits.whim = Some(Whim { what, at, from, door, began: now, until });
        k.wits.waits = false;
        (k.goal, k.since) = (at, 0.0);
        h.tally.whims[what.nth()] += 1;
        h.jot(now, c, "whim", format!("{} ({:.0}% vexed)", what.words(), vexed * 100.0), at);
        h.tell(now, c.id, what.tale().into());
        if vexed > ROARS_AT && h.rng.chance(0.5) {
            k.arms.roar_t = 0.0; // (as soon as it is on its way: roars_by_itself)
        }
        match what {
            What::Door(b, _) => {
                k.plan = Plan::House(b);
                k.rooms.clear();
                k.wits.door = None;
                k.pause = h.rng.range(1.0, 3.0);
                k.goal = door.map_or_else(|| self.before_door(c, b), |i| self.before_that(b, i));
            }
            What::Away => {
                // (and it means it: a good part of its guesses go there too)
                for g in k.guesses.iter_mut() {
                    if h.rng.chance(0.25) {
                        *g = Guess { x: at.0 + gauss(&mut h.rng) * 260.0, y: at.1 + gauss(&mut h.rng) * 260.0, a: h.rng.range(0.0, 6.28), pace: 0.4, aim: Aim::Drift };
                    }
                }
            }
            _ => {}
        }
        true
    }

    /// The house it has picked, or now and then one near by with a street door that is shut fast, and which door that is.
    fn or_a_fast_door(&self, h: &mut Hunt, k: &Killer, c: &Creature, b: usize, breaks: bool, at: (f32, f32)) -> (What, (f32, f32), Option<usize>) {
        let nav = self.nav.as_ref().unwrap();
        let wide = indoors::shoulder(c) * 2.0;
        // (one door of each house, so that one with three such doors is no likelier than one with one)
        let mut fast: Vec<(usize, usize)> = h.fast.iter().copied().filter(|&(b, i)| {
            let (p, o) = (&nav.ruins.buildings[b], &nav.ruins.buildings[b].openings[i]);
            o.b.is_none() && !o.open && !o.breach && o.width > wide && dist(p.x, p.y, c.x, c.y) < A_HOUSE && k.combed.iter().all(|w| w.0 != b)
        }).collect();
        fast.sort_unstable();
        fast.dedup_by_key(|d| d.0);
        if fast.is_empty() || !h.rng.chance(SHUT_FAST) {
            return (What::Door(b, breaks), at, None);
        }
        let (b, i) = fast[h.rng.below(fast.len())];
        let p = &nav.ruins.buildings[b];
        (What::Door(b, breaks), (p.x, p.y), Some(i))
    }

    fn takes_a_whim(&self, h: &mut Hunt, k: &Killer, c: &Creature, other: Option<Other>, vexed: f32) -> Option<(What, (f32, f32), (f32, f32))> {
        let nav = self.nav.as_ref()?;
        let theirs = |p: (f32, f32)| other.map_or(false, |o| dist(o.x, o.y, p.0, p.1) < APART);
        // (the first that can be done, from where it stands)
        let first = h.rng.below(4);
        for n in 0..4 {
            match (first + n) % 4 {
                0 => {
                    let near: Vec<usize> = (0..nav.ruins.buildings.len()).filter(|&b| {
                        let p = &nav.ruins.buildings[b];
                        dist(p.x, p.y, c.x, c.y) < A_HOUSE && k.combed.iter().all(|w| w.0 != b) && nav.fits[b].iter().any(|&w| w >= indoors::shoulder(c) || w <= 0.0)
                    }).collect();
                    if !near.is_empty() {
                        let b = near[h.rng.below(near.len())];
                        let breaks = h.rng.chance(BATTERS.0 + (BATTERS.1 - BATTERS.0) * vexed);
                        let p = &nav.ruins.buildings[b];
                        return Some((What::Door(b, breaks), (p.x, p.y), (p.x, p.y)));
                    }
                }
                1 => {
                    let been: Vec<(f32, f32)> = k.wits.looked.iter().filter(|q| self.time - q.2 > 60.0 && dist(q.0, q.1, c.x, c.y) > 500.0).map(|q| (q.0, q.1)).filter(|p| !theirs(*p)).collect();
                    if !been.is_empty() {
                        let p = been[h.rng.below(been.len())];
                        return Some((What::Back, p, p));
                    }
                }
                2 => {
                    let far: Vec<(f32, f32)> = nav.ruins.settlements.iter().map(|s| (s.x, s.y)).filter(|p| (1200.0..6000.0).contains(&dist(p.0, p.1, c.x, c.y)) && !theirs(*p) && self.terrain.is_land(p.0, p.1)).collect();
                    if !far.is_empty() {
                        let p = far[h.rng.below(far.len())];
                        return Some((What::Away, p, p));
                    }
                }
                _ => {
                    // beside a road, a little way off it, looking along it; or, if there is none, wherever it is, looking to where he may come from
                    for n in 0..16 {
                        let (a, r) = (h.rng.range(0.0, 6.28), h.rng.range(60.0, 420.0));
                        let p = (c.x + a.cos() * r, c.y + a.sin() * r);
                        if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.1 || self.indoors(p.0, p.1) {
                            continue;
                        }
                        match self.road_near(p.0, p.1, 260.0) {
                            Some((_, _, d)) if d < 90.0 => {}
                            Some((road, i, _)) => {
                                let (q, t) = (nav.ruins.roads[road].pts[i], nav.ruins.roads[road].pts[i + 1]);
                                return Some((What::Lurk, p, ((q.0 + t.0) * 0.5, (q.1 + t.1) * 0.5)));
                            }
                            None if n >= 12 => {
                                let g = k.guesses[h.rng.below(k.guesses.len())];
                                return Some((What::Lurk, p, (g.x, g.y)));
                            }
                            None => {}
                        }
                    }
                }
            }
        }
        None
    }
}
