// The Spy's Tale: what a hunter does about a man up a tree that it can't reach (Jon, 25 Dec 2026).
//
// It rages under the tree, roaring, staring up and clawing at the trunk; then it settles and watches in silence, a pack
// taking turns. At last it walks off, out of his sight. It may have given up. Or, the cleverer it is the more often, it
// goes round out of sight, creeps back into the undergrowth and waits for him to come down, and jumps him once he has
// left the trunk. Until it is out of sight the two look and sound the same. What gives a hidden one away: soft steps
// that come back, a rustle in the leaves now and then, and binoculars. Hurt from up there, it doesn't stand and take it: it runs
// out of range, with its pack.
//
// Nothing of this is saved: after loading, a hunter under his tree starts over.
use super::*;

/// How near its hunter must be when he gets away up a tree for it to stay under it.
const TREED_NEAR: f32 = 330.0;
/// Seconds of raging, and of quiet watching, and what Aggression and Intelligence add to them a point.
const RAGES: (f32, f32) = (9.0, 1.3);
const WATCHES: (f32, f32) = (12.0, 3.5);
/// Seconds one of a pack is on guard before the next takes over.
const GUARD: f32 = 12.0;
/// From a treetop he loses one that walks off among the trees at this share of his sight (his binoculars don't). It goes
/// just further than that, within these bounds.
const LOST_AT: f32 = 0.58;
const LEAVES: (f32, f32) = (330.0, 640.0);
/// Seconds it may take to get there, and to get back into hiding.
const LEAVE_SECS: f32 = 50.0;
const BACK_SECS: f32 = 75.0;
/// Seconds it lies hidden, and what Intelligence adds a point.
const HIDES: (f32, f32) = (20.0, 7.0);
/// How near the tree it hides.
const HIDES_NEAR: (f32, f32) = (90.0, 250.0);
/// Once he is down, it waits until he is this far from the trunk, or this near to it, or this long on the ground.
const LEFT_TRUNK: f32 = 75.0;
const TOO_NEAR: f32 = 80.0;
const DAWDLES: f32 = 12.0;
/// From hiding it goes for him at a run if he is within this; from further off it creeps up as on any other prey.
const JUMPS: f32 = 340.0;
/// How long after giving him up it leaves him alone as long as he is up a tree.
const SHUNS: f32 = 240.0;
/// Hurt from the tree: how long it runs, and the health below which it doesn't come back.
const RUNS: f32 = 7.0;
const COMES_BACK: f32 = 0.7;
/// How far one that he has hurt and driven off keeps from the tree.
const KEEPS_CLEAR: f32 = 620.0;
/// How many of a pack creep back to hide; the rest wait out of sight.
const HIDERS: usize = 3;
/// Of his sight up there, the share within which he notices one creeping in the open without binoculars.
const CREEP_SEEN: f32 = 0.45;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Party {
    Lone(u32),
    Pack(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Circling, roaring and clawing at the trunk.
    Rage,
    /// Sitting below, silent.
    Watch,
    /// Walking off, for good or not.
    Leave,
    /// Out of his sight, round and back into hiding.
    Back,
    Hidden,
}

/// One of them: where it is going, how long it stands, and when it was last at it.
#[derive(Clone, Copy, Debug)]
struct Member {
    id: u32,
    last: f32,
    to: (f32, f32),
    pause: f32,
    /// Where it hides, once it has chosen.
    lair: Option<(f32, f32)>,
    settled: bool,
    /// Hurt from the tree, it has yet to get out of range.
    runs: bool,
}

/// Those that have given him up, until when, and the tree they keep clear of if he hurt them.
#[derive(Clone, Copy, Debug)]
pub struct Shun {
    party: Party,
    until: f32,
    clear: Option<(f32, f32)>,
}

impl Shun {
    fn has(&self, c: &Creature) -> bool {
        self.party == Party::Lone(c.id) || c.group.map_or(false, |g| self.party == Party::Pack(g))
    }
}

/// A hunter, or a pack, that has him up a tree.
#[derive(Clone, Debug)]
pub struct Watch {
    pub party: Party,
    pub phase: Phase,
    pub tree: usize,
    pub at: (f32, f32),
    since: f32,
    lasts: f32,
    /// It only makes as if to leave.
    pub feint: bool,
    /// The wits of the cleverest of them.
    int: f32,
    /// Which way they leave, and how far.
    pub way: f32,
    far: f32,
    /// He has hurt one of them from up there.
    pub shot: bool,
    /// When he came down.
    down: Option<f32>,
    members: Vec<Member>,
    guard: usize,
}

impl Watch {
    fn to(&mut self, phase: Phase, now: f32, lasts: f32) {
        (self.phase, self.since, self.lasts) = (phase, now, lasts);
        for m in &mut self.members {
            m.pause = 0.0;
            m.settled = false;
        }
    }
    pub fn has(&self, id: u32) -> bool {
        self.members.iter().any(|m| m.id == id)
    }
    /// Whether to all appearances it has gone.
    fn feigns(&self) -> bool {
        matches!(self.phase, Phase::Leave | Phase::Back | Phase::Hidden)
    }
}

/// How far grown a Brachiosaurus must be to get its head up to him.
const TALL: f32 = 0.5;
/// What being knocked out of a tree costs him. It never kills him by itself.
const FALL_HURTS: f32 = 15.0;
/// How long a plant-eater, or a Deinosuchus, that is after him to the death fumes under his tree, and what Aggression adds a point.
const FUMES: (f32, f32) = (6.0, 1.0);

/// Whether this animal can get at him in a treetop: nothing but a Brachiosaurus (Jon, 29 Dec 2026; until then all hunters as big as Carnotaurus, by
/// their kind, so that even a hatchling T. rex could).
pub fn reaches_up(c: &Creature) -> bool {
    c.sp == BRACH && c.growth() >= TALL
}

/// One on its own bluffs this much less often than the same wits would in a pack: about one time in four*.
const ALONE: f32 = 0.625;

/// How likely hunters are to come back and hide, by the wits of the cleverest and how many they are.
pub fn cunning(int: f32, n: usize) -> f32 {
    ((int - 2.0) * 0.11).clamp(0.0, 0.65) * if n > 1 { 1.0 } else { ALONE }
}

impl Spy {
    /// Too high for all but the biggest.
    pub(super) fn treed(&self) -> bool {
        self.kit.up.map_or(false, |u| u.t > 0.4)
    }
}

impl World {
    fn watch_of(&self, id: u32) -> Option<&Watch> {
        self.spy.as_ref()?.watches.iter().find(|w| w.has(id))
    }

    /// Whether `o` is the spy, up a tree and out of `c`'s reach.
    pub(in crate::sim) fn treetop_from(&self, c: &Creature, o: &Creature) -> bool {
        self.spy.as_ref().map_or(false, |s| s.id == o.id && s.treed()) && !reaches_up(c)
    }

    /// One that was after him to the death, with him up a tree where it can't get at him: a hunter lays siege to the tree, any other fumes
    /// under it for a while and goes. False: it has left off.
    pub(in crate::sim) fn fumes(&mut self, c: &mut Creature, o: &Creature, dt: f32, frac: &mut f32) -> bool {
        if c.is_carn() && c.sp != DSUC {
            (c.state, c.irate_at, c.irate, c.chase_t) = (State::Hunting, None, 0.0, 0.0);
            (c.target_id, c.committed_to) = (Some(o.id), Some(o.id));
            (c.last_seen_x, c.last_seen_y) = (o.x, o.y);
            return false;
        }
        let d = dist(c.x, c.y, o.x, o.y);
        let near = d < c.radius() + 45.0;
        if near {
            c.chase_t += dt;
        }
        if c.chase_t > FUMES.0 + FUMES.1 * c.stat(AGG) || d > 700.0 {
            (c.state, c.irate_at, c.irate, c.chase_t) = (State::Wandering, None, 0.0, 0.0);
            let a = (c.y - o.y).atan2(c.x - o.x);
            let p = (c.x + a.cos() * 420.0, c.y + a.sin() * 420.0);
            if self.terrain.is_land(p.0, p.1) {
                (c.tx, c.ty, c.wander_t) = (p.0, p.1, 12.0);
            }
            return false;
        }
        (c.tx, c.ty) = if near { (c.x, c.y) } else { (o.x, o.y) };
        *frac = if near { 0.0 } else { 0.8 };
        c.heading = (o.y - c.y).atan2(o.x - c.x);
        true
    }

    /// A Brachiosaurus feeding on tree `ti` finds him in it: it starts, knocks him out of it, and goes for him (Jon, 29 Dec 2026). True if so.
    pub(in crate::sim) fn shakes_out(&mut self, c: &mut Creature, ti: usize) -> bool {
        let Some(id) = self.spy.as_ref().filter(|s| s.end.is_none() && s.treed() && s.kit.up.map_or(false, |u| u.tree == ti) && reaches_up(c)).map(|s| s.id) else { return false };
        let Some(&i) = self.index.get(&id) else { return false };
        let me = self.creatures[i];
        if !me.alive {
            return false;
        }
        let dmg = self.on_spy(id, c.sp, c.id, FALL_HURTS).min((me.health - 1.0).max(0.0));
        self.creatures[i].health -= dmg;
        self.creatures[i].hurt_t = 0.45;
        if let Some(s) = self.spy.as_mut() {
            s.kit.up = None;
            s.kit.asleep = false;
            s.kit.glasses = false;
            s.note("You startled a Brachiosaurus. It knocked you out of the tree!");
        }
        self.startled(c);
        self.enrage(c, &me);
        true
    }

    /// Whether this animal is one of those that have him up a tree.
    pub(in crate::sim) fn under_tree(&self, id: u32) -> bool {
        self.watch_of(id).is_some()
    }

    /// Whether one that had him up a tree is walking off, or has. (For the tips.)
    pub fn siege_lifts(&self) -> bool {
        self.spy.as_ref().map_or(false, |s| s.kit.aloft() && s.watches.iter().any(|w| w.phase == Phase::Leave))
    }

    /// For a picture: he is up a tree with the nearest hunter of this kind that has just chased him there.
    pub(super) fn stage_siege(&mut self, s: &mut Spy, sp: usize) -> (f32, f32) {
        let tree = (0..self.trees.len()).filter(|&i| self.trees[i].r >= kit::CLIMBABLE && self.terrain.biome_at(self.trees[i].x, self.trees[i].y) == Biome::Plains && !self.indoors(self.trees[i].x, self.trees[i].y)).min_by(|&a, &b| dist(self.trees[a].x, self.trees[a].y, s.x, s.y).total_cmp(&dist(self.trees[b].x, self.trees[b].y, s.x, s.y))).unwrap_or(0);
        let at = (self.trees[tree].x, self.trees[tree].y);
        s.kit.up = Some(kit::Climb { tree, t: 1.0, down: false });
        if let Some(j) = (0..self.creatures.len()).filter(|&j| self.creatures[j].sp == sp && self.creatures[j].is_adult()).min_by(|&a, &b| dist(self.creatures[a].x, self.creatures[a].y, at.0, at.1).total_cmp(&dist(self.creatures[b].x, self.creatures[b].y, at.0, at.1))) {
            let g = self.creatures[j].group;
            for (k, q) in self.creatures.iter_mut().filter(|q| q.sp == sp && q.is_adult() && g.is_some() && q.group == g).enumerate() {
                let a = k as f32 * 1.1;
                (q.x, q.y) = (at.0 + a.cos() * 80.0, at.1 + a.sin() * 80.0);
                (q.hunger, q.thirst, q.fatigue, q.target_id, q.state, q.hunt_rest) = (55.0, 90.0, 10.0, Some(s.id), State::Hunting, 0.0);
            }
            if let Some(gi) = g.and_then(|g| self.group_idx(g)) {
                (self.groups[gi].hunt_target, self.groups[gi].cx, self.groups[gi].cy) = (Some(s.id), at.0, at.1);
            }
        }
        at
    }

    /// Whether it wants him to think that it has gone.
    pub(super) fn feigns(&self, id: u32) -> bool {
        self.watch_of(id).map_or(false, |w| w.feigns())
    }

    /// Whether `c` has given up on him, as long as he stays up there.
    pub(in crate::sim) fn shuns_tree(&self, c: &Creature, o: &Creature) -> bool {
        self.spy.as_ref().map_or(false, |s| {
            s.id == o.id && s.treed() && !reaches_up(c) && s.shunned.iter().any(|q| q.until > self.time && q.has(c))
        })
    }

    /// One he has shot from a tree gives that tree a wide berth for a while.
    pub(in crate::sim) fn keeps_clear(&mut self, c: &mut Creature, frac: &mut f32) -> bool {
        let Some(s) = self.spy.as_ref().filter(|s| !s.shunned.is_empty()) else { return false };
        let Some(at) = s.shunned.iter().filter(|q| q.has(c)).filter_map(|q| q.clear).find(|p| dist(p.0, p.1, c.x, c.y) < KEEPS_CLEAR) else { return false };
        c.state = State::Wary;
        (c.fx, c.fy) = at;
        (c.target_id, c.committed_to) = (None, None);
        (c.tx, c.ty) = self.flee_point(c);
        *frac = 0.6;
        true
    }

    /// Whether he fails to make out this hunter although it is in his view: hidden in the leaves, or creeping far off. His binoculars find it.
    pub fn lies_hidden(&self, c: &Creature) -> bool {
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none()) else { return false };
        if s.watches.is_empty() && s.shunned.is_empty() {
            return false;
        }
        let d = dist(s.x, s.y, c.x, c.y);
        if d < 70.0 {
            return false;
        }
        // (gone for good or not, they are lost to sight alike)
        let far = s.treed() && d > self.sight_aloft() * LOST_AT;
        let lost = match self.watch_of(c.id).map(|w| w.phase) {
            Some(Phase::Back | Phase::Hidden) => self.in_cover(c.x, c.y) || far || d > self.spy_sight() * CREEP_SEEN,
            Some(Phase::Leave) => far,
            Some(_) => false,
            None => far && s.shunned.iter().any(|q| q.has(c)),
        };
        lost && !(s.glassing() && self.spy_sees(c.x, c.y, c.radius()))
    }

    /// Those that have been called away or killed have left the tree. (Each step, before the island's.)
    pub(super) fn tend_watches(&mut self) {
        let now = self.time;
        let Some(s) = self.spy.as_mut() else { return };
        if s.watches.is_empty() && s.shunned.is_empty() {
            return;
        }
        s.shunned.retain(|q| q.until > now);
        let mut over = Vec::new();
        for (k, w) in s.watches.iter_mut().enumerate() {
            w.members.retain(|m| now - m.last < 3.0);
            if w.members.is_empty() {
                over.push(k);
            }
        }
        for k in over.into_iter().rev() {
            let w = s.watches.remove(k);
            s.shunned.push(Shun { party: w.party, until: now + SHUNS, clear: None });
            let id = s.id;
            if let Party::Pack(g) = w.party {
                if let Some(g) = self.groups.iter_mut().find(|q| q.id == g && q.hunt_target == Some(id)) {
                    g.hunt_target = None;
                }
            }
        }
    }

    /// A hunter after him: what it does if he is up a tree and out of its reach. None: nothing of the sort, the hunt goes on.
    /// Some(false): it has given him up.
    pub(in crate::sim) fn at_the_tree(&mut self, c: &mut Creature, prey: &Creature, vision: f32, group: Option<usize>, dt: f32, frac: &mut f32) -> Option<bool> {
        let s = self.spy.as_ref().filter(|s| s.id == prey.id)?;
        if reaches_up(c) {
            return None;
        }
        // (no siege by a Deinosuchus: it goes back to its water)
        if c.sp == DSUC {
            if !s.treed() {
                return None;
            }
            (c.target_id, c.committed_to, c.hunt_rest, c.state) = (None, None, 45.0, State::Wandering);
            return Some(false);
        }
        let (up, now) = (s.treed(), self.time);
        let pack = group.filter(|&g| self.groups[g].hunt_target == Some(prey.id)).map(|g| self.groups[g].id);
        let party = pack.map_or(Party::Lone(c.id), Party::Pack);
        // (one that was there before its pack was called brings the pack to its watch)
        let k = s.watches.iter().position(|w| w.party == party || w.has(c.id));
        let mut w = match k {
            Some(k) => {
                let mut w = self.spy.as_mut().unwrap().watches.swap_remove(k);
                if pack.is_some() {
                    w.party = party;
                }
                w
            }
            None => {
                let tree = s.kit.up.filter(|_| up)?.tree;
                if dist(c.x, c.y, prey.x, prey.y) > TREED_NEAR {
                    return None;
                }
                let agg = c.stat(AGG);
                Watch { party, phase: Phase::Rage, tree, at: (prey.x, prey.y), since: now, lasts: RAGES.0 + RAGES.1 * agg, feint: false, int: c.stat(INT), way: 0.0, far: 0.0, shot: false, down: None, members: Vec::new(), guard: 0 }
            }
        };
        let i = w.members.iter().position(|m| m.id == c.id).unwrap_or_else(|| {
            w.int = w.int.max(c.stat(INT));
            w.members.push(Member { id: c.id, last: now, to: (c.x, c.y), pause: 0.0, lair: None, settled: false, runs: false });
            w.members.len() - 1
        });
        w.members[i].last = w.members[i].last.max(now);
        let does = self.keep_watch(&mut w, i, c, prey, up, vision, dt, frac);
        match does {
            Does::Stays => {
                c.chase_t = 0.0;
                (c.last_seen_x, c.last_seen_y) = (prey.x, prey.y);
                self.spy.as_mut().unwrap().watches.push(w);
                Some(true)
            }
            Does::Hunts => {
                // he is down, and within its reach: all of them go for him
                for m in &w.members {
                    let hiding = w.feigns();
                    let set = |q: &mut Creature| {
                        let jumps = !hiding || dist(q.x, q.y, prey.x, prey.y) < JUMPS;
                        q.state = if jumps { State::Hunting } else { State::Sneaking };
                        // (it has waited for this: no more creeping)
                        q.committed_to = (jumps && hiding).then_some(prey.id);
                        (q.chase_t, q.hunt_rest, q.target_id) = (0.0, 0.0, Some(prey.id));
                        (q.last_seen_x, q.last_seen_y) = (prey.x, prey.y);
                        q.search_t = 14.0 + 1.4 * q.stat(AGG);
                    };
                    if m.id == c.id {
                        set(c);
                    } else if let Some(&j) = self.index.get(&m.id) {
                        set(&mut self.creatures[j]);
                    }
                }
                None
            }
            Does::Goes => {
                // it has better things to do, and goes on the way it was going
                let on = |q: &Creature| (q.x + w.way.cos() * 420.0, q.y + w.way.sin() * 420.0);
                for m in &w.members {
                    let to = self.index.get(&m.id).map(|&j| on(&self.creatures[j])).filter(|p| self.terrain.is_land(p.0, p.1));
                    let set = |q: &mut Creature| {
                        (q.target_id, q.committed_to, q.hunt_rest) = (None, None, 45.0);
                        q.state = State::Wandering;
                        if let Some(p) = to {
                            (q.tx, q.ty, q.wander_t) = (p.0, p.1, 12.0);
                        }
                    };
                    if m.id == c.id {
                        set(c);
                    } else if let Some(&j) = self.index.get(&m.id) {
                        set(&mut self.creatures[j]);
                    }
                }
                if let Some(gi) = group {
                    if self.groups[gi].hunt_target == Some(prey.id) {
                        self.groups[gi].hunt_target = None;
                        let p = on(c);
                        if self.terrain.is_land(p.0, p.1) {
                            (self.groups[gi].tx, self.groups[gi].ty) = p;
                        }
                    }
                }
                self.spy.as_mut().unwrap().shunned.push(Shun { party: w.party, until: now + SHUNS, clear: None });
                Some(false)
            }
        }
    }

    /// Member `i`'s part in it for a step.
    fn keep_watch(&mut self, w: &mut Watch, i: usize, c: &mut Creature, prey: &Creature, up: bool, vision: f32, dt: f32, frac: &mut f32) -> Does {
        let now = self.time;
        let t = now - w.since;
        let (d_tree, d_him) = (dist(c.x, c.y, w.at.0, w.at.1), dist(c.x, c.y, prey.x, prey.y));
        let up_at = (w.at.1 - c.y).atan2(w.at.0 - c.x);
        c.siege.pause -= dt;
        w.members[i].pause -= dt;
        (c.tx, c.ty) = (c.x, c.y);
        *frac = 0.0;
        // ---- he comes down, or is up another tree
        if up {
            w.down = None;
            if dist(prey.x, prey.y, w.at.0, w.at.1) > 5.0 {
                (w.at, w.tree) = ((prey.x, prey.y), self.spy.as_ref().and_then(|s| s.kit.up).map_or(w.tree, |u| u.tree));
            }
        } else {
            let since = now - *w.down.get_or_insert(now);
            match w.phase {
                Phase::Rage | Phase::Watch => return Does::Hunts,
                // (it hasn't gone far: it turns round if it sees him)
                Phase::Leave => {
                    if since > 1.0 && self.can_see(c, prey, vision) {
                        return Does::Hunts;
                    }
                }
                // (patience: it lets him get away from the trunk first)
                Phase::Back | Phase::Hidden => {
                    let away = dist(prey.x, prey.y, w.at.0, w.at.1) > LEFT_TRUNK;
                    if away || d_him < TOO_NEAR || since > DAWDLES {
                        return Does::Hunts;
                    }
                }
            }
        }
        // ---- its own needs come first
        // (one lying in wait has its meal in view, and holds out longer)
        let needy = c.hunger < if w.feigns() { 14.0 } else { indoors::TOO_HUNGRY } || c.thirst < 22.0 || c.fatigue > 86.0;
        let n = w.members.len();
        match w.phase {
            Phase::Rage if t > w.lasts || (needy && t > 6.0) => w.to(Phase::Watch, now, WATCHES.0 + WATCHES.1 * w.int + if n > 1 { GUARD * n.min(3) as f32 } else { 0.0 }),
            Phase::Watch if t > w.lasts || (needy && t > 4.0) => {
                w.feint = !needy && self.rng.chance(cunning(w.int, n));
                self.set_off(w, c);
            }
            Phase::Leave if t > LEAVE_SECS || w.members[i].settled && (t > 14.0 || d_tree > w.far - 40.0) => {
                if !w.feint {
                    return Does::Goes;
                }
                w.to(Phase::Back, now, BACK_SECS);
            }
            Phase::Back if t > w.lasts || w.members.iter().all(|m| m.settled) => (w.phase, w.since, w.lasts) = (Phase::Hidden, now, HIDES.0 + HIDES.1 * w.int),
            Phase::Hidden if t > w.lasts || needy => {
                // it has had enough, and this time it goes
                w.feint = false;
                self.set_off(w, c);
            }
            _ => {}
        }
        let r = c.radius();
        match w.phase {
            Phase::Rage => {
                c.state = State::Besieging;
                if w.members[i].pause > 0.0 {
                    c.heading = up_at;
                    return Does::Stays;
                }
                // (it comes up to the trunk first, then round it, now and then the other way)
                let ring = self.trees.get(w.tree).map_or(12.0, |t| t.r * 0.4) + r + 22.0;
                if dist(c.x, c.y, w.members[i].to.0, w.members[i].to.1) < 16.0 || c.siege.pause < -4.0 {
                    c.siege.pause = 0.0;
                    let here = d_tree < ring + 40.0;
                    if here && self.rng.chance(0.6) {
                        w.members[i].pause = self.rng.range(1.2, 2.6);
                        c.heading = up_at;
                        if c.vocal_cd <= 0.0 {
                            c.vocal_cd = self.rng.range(4.0, 7.0);
                            c.siege.pause = 1.4;
                            self.fx_as(Fx::Roar, c.x, c.y, c.sp, up_at, r * 4.0, Some(heard::SHUT_OUT));
                        } else if d_tree < ring + 12.0 {
                            // claws on the bark
                            c.lunge_t = 0.35;
                            self.tell(c, "door_scratch", 0.8, 900.0);
                        }
                    }
                    if self.rng.chance(0.2) {
                        c.siege.turn = -c.siege.turn;
                    }
                    if c.siege.turn == 0.0 {
                        c.siege.turn = if c.id % 2 == 0 { 1.0 } else { -1.0 };
                    }
                    let a = (c.y - w.at.1).atan2(c.x - w.at.0) + if here { c.siege.turn * self.rng.range(0.7, 1.3) } else { 0.0 };
                    w.members[i].to = self.stand_by(c, w.at, a, ring).unwrap_or((c.x, c.y));
                }
                (c.tx, c.ty) = w.members[i].to;
                *frac = if d_tree > ring + 60.0 { 0.85 } else { 0.5 };
            }
            Phase::Watch => {
                // one sits under the tree and stares; the rest of a pack lie round about until it is their turn
                let on = (t / GUARD) as usize % n;
                let relief = on != w.guard;
                if relief {
                    w.guard = on;
                    for m in &mut w.members {
                        m.settled = false;
                    }
                    if n > 1 {
                        self.hear(heard::PACK, c.x, c.y, c.sp);
                    }
                }
                let guards = i == w.guard % n;
                if !w.members[i].settled {
                    let ring = self.trees.get(w.tree).map_or(12.0, |t| t.r * 0.4) + r + if guards { 34.0 } else { 115.0 };
                    if w.members[i].pause <= 0.0 {
                        let a = (c.y - w.at.1).atan2(c.x - w.at.0) + if guards || n == 1 { 0.0 } else { 0.5 * (i as f32 - n as f32 * 0.5) };
                        w.members[i].to = self.stand_by(c, w.at, a, ring).unwrap_or((c.x, c.y));
                        w.members[i].pause = 9.0;
                    }
                    let to = w.members[i].to;
                    if dist(c.x, c.y, to.0, to.1) < 14.0 || w.members[i].pause < 1.0 {
                        w.members[i].settled = true;
                        w.members[i].pause = self.rng.range(5.0, 9.0);
                    } else {
                        (c.state, c.tx, c.ty) = (State::Besieging, to.0, to.1);
                        *frac = 0.35;
                        return Does::Stays;
                    }
                }
                c.heading = up_at;
                // (one on its own lies down to it)
                c.state = if guards && n > 1 { State::Besieging } else { State::Resting };
                if guards && w.members[i].pause <= 0.0 {
                    // it sniffs at the trunk, growls low, or shifts to another side
                    w.members[i].pause = self.rng.range(5.0, 9.0);
                    match self.rng.below(3) {
                        0 => self.tell(c, "sniff", 0.7, 500.0),
                        1 => self.hear(heard::THREAT, c.x, c.y, c.sp),
                        _ if n == 1 => {
                            let a = up_at + std::f32::consts::PI + self.rng.range(-1.0, 1.0);
                            if let Some(p) = self.stand_by(c, w.at, a, d_tree) {
                                (w.members[i].to, w.members[i].settled) = (p, false);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Phase::Leave => {
                // (the same steps whether it means it or not)
                c.state = State::Searching;
                if w.members[i].settled {
                    return Does::Stays;
                }
                let a = w.way + 0.12 * (i as f32 - (n as f32 - 1.0) * 0.5);
                if w.members[i].pause <= 0.0 {
                    w.members[i].pause = 60.0;
                    w.members[i].to = (0..12).map(|k| w.far * (1.0 - 0.06 * k as f32)).find_map(|far| self.stand_at(c, w.at.0 + a.cos() * far, w.at.1 + a.sin() * far)).unwrap_or((c.x, c.y));
                }
                let to = w.members[i].to;
                if dist(c.x, c.y, to.0, to.1) < 24.0 {
                    w.members[i].settled = true;
                } else {
                    (c.tx, c.ty) = to;
                    *frac = 0.5;
                }
            }
            Phase::Back if w.members[i].runs => {
                // (out of range of his bow first)
                w.members[i].runs = d_tree < kit::BOW_RANGE + 40.0;
                c.state = State::Fleeing;
                (c.fx, c.fy) = w.at;
                (c.tx, c.ty) = self.flee_point(c);
                *frac = 0.9;
            }
            Phase::Back | Phase::Hidden => {
                if w.members[i].lair.is_none() && c.flee_t <= 0.0 {
                    let taken: Vec<_> = w.members.iter().filter_map(|m| m.lair).collect();
                    // (the rest of a big pack stay where they are, out of sight)
                    w.members[i].lair = Some(if taken.len() < HIDERS { self.lair(c, w, &taken) } else { (c.x, c.y) });
                }
                let lair = w.members[i].lair.unwrap_or((c.x, c.y));
                if w.phase == Phase::Hidden || w.members[i].settled || dist(c.x, c.y, lair.0, lair.1) < 12.0 {
                    if !w.members[i].settled {
                        w.members[i].settled = true;
                        w.members[i].pause = self.rng.range(9.0, 14.0);
                        self.rustle(c, 0.6);
                    }
                    c.state = State::LyingInWait;
                    c.heading = (prey.y - c.y).atan2(prey.x - c.x);
                    if w.members[i].pause <= 0.0 {
                        // (the cleverer, the longer it keeps still)
                        w.members[i].pause = self.rng.range(8.0, 12.0) + 1.2 * c.stat(INT);
                        self.rustle(c, 0.42);
                    }
                    return Does::Stays;
                }
                // round out of his sight until it is on the right side, then in, low and slow
                let (a, b) = ((c.y - w.at.1).atan2(c.x - w.at.0), (lair.1 - w.at.1).atan2(lair.0 - w.at.0));
                let off = (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let round = (off.abs() > 0.45 && d_tree > HIDES_NEAR.1 + 60.0)
                    .then(|| {
                        let a = a + off.signum() * 0.3;
                        let far = d_tree.max(w.far * 0.85);
                        self.stand_at(c, w.at.0 + a.cos() * far, w.at.1 + a.sin() * far)
                    })
                    .flatten();
                c.state = State::Sneaking;
                (c.tx, c.ty) = round.unwrap_or(lair);
                *frac = if round.is_some() || d_tree > w.far * 0.75 { 0.5 } else { 0.3 };
            }
        }
        Does::Stays
    }

    /// They leave: the way there is most room to go, and just out of his sight.
    fn set_off(&mut self, w: &mut Watch, c: &mut Creature) {
        w.far = (self.sight_aloft() * LOST_AT + 50.0).clamp(LEAVES.0, LEAVES.1);
        let from = (c.y - w.at.1).atan2(c.x - w.at.0);
        let room = |a: f32| (1..=8).take_while(|k| self.stand_at(c, w.at.0 + a.cos() * w.far * *k as f32 / 8.0, w.at.1 + a.sin() * w.far * *k as f32 / 8.0).is_some()).count() as f32;
        w.way = (0..12).map(|k| from + (k as f32 * 0.5).ceil() * if k % 2 == 0 { 0.52 } else { -0.52 }).map(|a| (a, room(a) - 0.4 * turn_between(a, from).abs())).max_by(|a, b| a.1.total_cmp(&b.1)).map_or(from, |q| q.0);
        for m in &mut w.members {
            m.lair = None;
        }
        w.to(Phase::Leave, self.time, LEAVE_SECS);
        // (a last snort, and off)
        self.hear(heard::THREAT, c.x, c.y, c.sp);
    }

    /// Undergrowth near the tree, not on the side it left by, and not where another of them hides; or, on open ground, where it is, out of sight.
    fn lair(&mut self, c: &Creature, w: &Watch, taken: &[(f32, f32)]) -> (f32, f32) {
        let mut near = Vec::new();
        self.cover_grid.query(w.at.0, w.at.1, HIDES_NEAR.1, &mut near);
        let mut best: Option<((f32, f32), f32)> = None;
        for &i in &near {
            let v = self.cover[i as usize];
            let d = dist(v.x, v.y, w.at.0, w.at.1);
            if !(HIDES_NEAR.0..HIDES_NEAR.1).contains(&d) || self.stand_at(c, v.x, v.y).is_none() || taken.iter().any(|t| dist(t.0, t.1, v.x, v.y) < 60.0) || self.wall_between(v.x, v.y, w.at.0, w.at.1) {
                continue;
            }
            let side = turn_between((v.y - w.at.1).atan2(v.x - w.at.0), w.way).abs();
            let score = -(d - 150.0).abs() + 70.0 * side.min(1.8) + self.rng.range(0.0, 60.0);
            if best.map_or(true, |b| score > b.1) {
                best = Some(((v.x, v.y), score));
            }
        }
        best.map_or((c.x, c.y), |b| b.0)
    }

    fn stand_at(&self, c: &Creature, x: f32, y: f32) -> Option<(f32, f32)> {
        let ok = x > 20.0 && y > 20.0 && x < WORLD_W - 20.0 && y < WORLD_H - 20.0 && self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) < 0.3 && !self.indoors(x, y) && self.can_get_to(c, x, y);
        (ok && !self.rock_grid.any(x, y, 80.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + c.radius() * 0.6)).then_some((x, y))
    }

    /// A place to stand `far` from the tree, towards `a` or as near that as there is.
    fn stand_by(&self, c: &Creature, at: (f32, f32), a: f32, far: f32) -> Option<(f32, f32)> {
        [0.0, 0.4, -0.4, 0.9, -0.9, 1.6, -1.6, 2.4, -2.4, 3.1].iter().find_map(|k| self.stand_at(c, at.0 + (a + k).cos() * far, at.1 + (a + k).sin() * far).filter(|p| !self.wall_between(p.0, p.1, at.0, at.1)))
    }

    /// A sound it makes, for him to place by ear.
    fn tell(&mut self, c: &Creature, name: &'static str, volume: f32, reach: f32) {
        if let Some(s) = self.spy.as_mut() {
            s.cue_at(name, volume, c.x, c.y, reach);
        }
    }

    fn rustle(&mut self, c: &Creature, volume: f32) {
        self.tell(c, if c.radius() > 11.0 { "brush_large" } else { "brush_small" }, volume, 900.0);
    }

    /// Hurt by him from up there, where it can't get at him: it runs, and so do those with it. One that is clever and not badly
    /// hurt may come back to hide, but only the first time (a second hit while it is still running counts as the same). (`s` is out of the world meanwhile.) False: nothing of the sort.
    pub(super) fn shot_from_tree(&mut self, s: &mut Spy, c: &Creature, q: &mut Creature) -> bool {
        if !s.treed() || !q.is_carn() || q.sp == DSUC || reaches_up(q) {
            return false;
        }
        let now = self.time;
        let k = s.watches.iter().position(|w| w.has(q.id));
        let mates: Vec<u32> = k.map_or(vec![q.id], |k| s.watches[k].members.iter().map(|m| m.id).collect());
        let back = k.map_or(false, |k| (!s.watches[k].shot || s.watches[k].since > now) && q.health > q.max_health() * COMES_BACK && self.rng.chance(cunning(s.watches[k].int, mates.len())));
        let run = |q: &mut Creature| {
            q.state = State::Fleeing;
            q.flee_t = RUNS;
            (q.fx, q.fy) = (c.x, c.y);
            q.target_id = back.then_some(s.id);
            q.hunt_rest = if back { 0.0 } else { 120.0 };
            (q.committed_to, q.irate_at) = (None, None);
        };
        run(q);
        for id in &mates {
            if let Some(&j) = self.index.get(id).filter(|_| *id != q.id) {
                if self.creatures[j].alive {
                    run(&mut self.creatures[j]);
                }
            }
        }
        let far = (self.sight_aloft() * LOST_AT + 50.0).clamp(LEAVES.0, LEAVES.1);
        if let Some(k) = k {
            if back {
                let w = &mut s.watches[k];
                (w.shot, w.feint, w.far) = (true, true, far);
                w.way = (q.y - w.at.1).atan2(q.x - w.at.0);
                w.to(Phase::Back, now + RUNS, BACK_SECS);
                for m in &mut w.members {
                    m.lair = None;
                    m.last = now + RUNS + 1.0;
                    m.runs = true;
                }
            } else {
                let w = s.watches.remove(k);
                s.shunned.push(Shun { party: w.party, until: now + SHUNS, clear: Some((c.x, c.y)) });
            }
        }
        if !back {
            s.shunned.push(Shun { party: Party::Lone(q.id), until: now + SHUNS, clear: Some((c.x, c.y)) });
            if let Some(gi) = q.group.and_then(|g| self.group_idx(g)) {
                if self.groups[gi].hunt_target == Some(s.id) {
                    self.groups[gi].hunt_target = None;
                }
            }
        }
        true
    }

    /// How far he sees from a treetop at this hour, near enough.
    fn sight_aloft(&self) -> f32 {
        (SIGHT + (SIGHT_NIGHT - SIGHT) * sleep::night_depth(self.time_of_day())) * TREETOP
    }
}

enum Does {
    Stays,
    Hunts,
    Goes,
}
