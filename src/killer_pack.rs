// Hunter killers against many men (Jon, 30 Dec 2026, for the Poacher's Tale: "optimising the AI for a large, multi target fight"). In the test
// battles only (squad.rs): with one man on the island none of this runs.
//
// A hunter still fights one man at a time, by the same rules as ever: its quarry. What is new is that it keeps in mind where it last saw or
// heard each of the others, and chooses between them. `Pack::smart` off: it goes for the nearest it sees and keeps to him. On:
//   - it would rather have a man who is alone, whose hands are full or who is badly hurt than one among his friends;
//   - once it has struck one it turns to another, where it would draw off to see what that did;
//   - it takes cover from all of them, not only from the one it fights;
//   - it throws a grenade where they stand close together;
//   - among too many guns it gets out of there sooner, and it lies low for seconds, not minutes;
//   - those that come from afar meet out of the men's sight and go in together.
// A child of killer.rs. The numbers are mine.
use super::super::commando::squad::Squad;
use super::*;

/// It keeps to a man it has lost sight of for so long, and remembers the others so long.
const KEEPS_TO: f32 = 3.0;
const REMEMBERS: f32 = 60.0;
/// How often it looks round for the others, and weighs them.
const LOOKS: f32 = 0.2;
const WEIGHS: f32 = 0.4;
/// What counts for or against a man, as so much distance.
const STICKS: f32 = 90.0;
const FRIENDS: f32 = 55.0;
const FRIENDS_NEAR: f32 = 190.0;
const OPEN: f32 = 130.0;
const WEAK: f32 = 140.0;
const UNSEEN: f32 = 160.0;
const TAKEN: f32 = 70.0;
/// Having struck one, it is ready for the next after so long: rifle, teeth.
const NEXT: (f32, f32) = (2.2, 0.9);
/// With so many guns in sight of it, so much harm in a few seconds is enough.
const TOO_MANY: usize = 3;
const HAD_ENOUGH: f32 = 45.0;
/// They meet so far from where the men were last known to be, wait for the others for so long at most, and go in for so long.
const MEETS: f32 = 1100.0;
const WAITS: f32 = 100.0;
const GOES: f32 = 75.0;
/// It lies low for no longer than this after a bite.
const LIES_LOW: f32 = 20.0;
/// Word of the men is worth going after for so long.
const WORD: f32 = 240.0;
/// Men so close together are worth a grenade, from so near to so far.
const HUDDLE: f32 = 70.0;
const THROWS: (f32, f32) = (110.0, 300.0);

/// What a man leaves behind him: `Hunt` has room for one man's only.
#[derive(Clone, Default)]
struct Track {
    prints: Vec<Print>,
    steps: Vec<Print>,
    next_print: u32,
    last_print: (f32, f32),
    second_t: f32,
    struck: f32,
    noises: Vec<Noise>,
}

/// What a hunter knows of one of them.
#[derive(Clone, Copy)]
struct Mark {
    man: u32,
    x: f32,
    y: f32,
    at: f32,
    err: f32,
    seen: Option<Glimpse>,
    notice: f32,
}

#[derive(Clone)]
struct Eye {
    id: u32,
    quarry: u32,
    marks: Vec<Mark>,
    look_t: f32,
    weigh_t: f32,
    /// The last blow to its quarry that it has taken note of.
    struck: f32,
}

impl Eye {
    fn mark(&mut self, man: u32) -> &mut Mark {
        let i = self.marks.iter().position(|m| m.man == man).unwrap_or_else(|| {
            self.marks.push(Mark { man, x: 0.0, y: 0.0, at: -1e9, err: 0.0, seen: None, notice: 0.0 });
            self.marks.len() - 1
        });
        &mut self.marks[i]
    }
    fn hears(&mut self, man: u32, at: (f32, f32), err: f32, now: f32) {
        let m = self.mark(man);
        if now - m.at > 1.0 {
            (m.x, m.y, m.at, m.err) = (at.0, at.1, now, err);
        }
    }
}

#[derive(Clone, Default)]
pub struct Pack {
    pub smart: bool,
    tracks: Vec<(u32, Track)>,
    eyes: Vec<Eye>,
    /// How often one turned from one man to another, and grenades at a huddle.
    pub turns: u32,
    pub huddles: u32,
    /// They go in together until then; since when the first of them has been waiting for the rest, and where.
    go: f32,
    waits: Option<f32>,
    meet: Option<(f32, f32)>,
    /// How often they went in together.
    pub charges: u32,
}

impl Pack {
    fn track(&mut self, man: u32) -> &mut Track {
        let i = self.tracks.iter().position(|t| t.0 == man).unwrap_or_else(|| {
            self.tracks.push((man, Track::default()));
            self.tracks.len() - 1
        });
        &mut self.tracks[i].1
    }
    pub fn quarry(&self, id: u32) -> Option<u32> {
        self.eyes.iter().find(|e| e.id == id).map(|e| e.quarry)
    }
}

impl World {
    /// `many` of them come to the island, on the far sides of it from `him` and apart from each other; the first is put down at `first`, roaring.
    pub(in crate::sim) fn pack_lands(&mut self, many: usize, him: (f32, f32), first: (f32, f32), dice: u64) {
        if let Some(h) = self.hunt.as_mut() {
            h.wanted = many;
        }
        self.killers_come(him);
        let id = self.killer_ids[0];
        let to = (him.1 - first.1).atan2(him.0 - first.0);
        if let Some(&i) = self.index.get(&id) {
            let c = &mut self.creatures[i];
            (c.x, c.y, c.heading) = (first.0, first.1, to);
            c.depth = self.terrain.depth_at(first.0, first.1);
        }
        self.rebuild_index();
        let Some(h) = self.hunt.as_mut() else { return };
        h.reroll(dice);
        for k in &mut h.killers {
            // (no trail cams: they look for one man only)
            (k.cams, k.owed) = (0, 0.0);
            k.wits.nap_at = self.time + 1e6;
        }
        let k = &mut h.killers[0];
        (k.goal, k.wits.gaze) = (him, to);
        k.arms.answers = true;
    }

    /// A man has done something that is heard, in his part of the step: whose noise it was.
    pub(in crate::sim) fn pack_notes_noise(&mut self, q: &mut Squad, man: u32) {
        if let Some(h) = self.hunt.as_mut() {
            q.pack.track(man).noises.append(&mut h.noises);
            // (these are for the animals he shoots: the men and the hunters are none)
            h.bodies.clear();
            h.wounds.clear();
        }
    }

    /// The hunters' part of a step of a battle.
    pub(in crate::sim) fn pack_step(&mut self, q: &mut Squad, dt: f32) {
        let Some(mut h) = self.hunt.take() else { return };
        if h.land.is_none() {
            h.land = Some(std::sync::Arc::new(Land::survey(self)));
        }
        let now = self.time;
        let living = q.living(self);
        for e in &mut q.pack.eyes {
            e.marks.retain(|m| living.iter().any(|&i| q.men[i].id == m.man));
        }
        let ids: Vec<u32> = h.killers.iter().map(|k| k.id).collect();
        q.pack.eyes.retain(|e| ids.contains(&e.id));
        for id in ids {
            if q.pack.eyes.iter().all(|e| e.id != id) {
                q.pack.eyes.push(Eye { id, quarry: 0, marks: Vec::new(), look_t: 0.0, weigh_t: 0.0, struck: 0.0 });
            }
        }
        if living.is_empty() {
            self.stunned.iter_mut().for_each(|s| s.1 -= dt);
            self.stunned.retain(|s| s.1 > 0.0);
            self.hunt = Some(h);
            return;
        }
        self.pack_hears(q, &mut h, now);
        self.pack_looks(q, &mut h, &living, dt);
        for n in 0..h.killers.len() {
            self.pack_picks(q, &mut h, &living, n, dt);
        }
        if q.pack.smart {
            // (with one man they lie low for minutes once he is hit; of many men there is always another, and one far off has no need to)
            for k in &mut h.killers {
                let far = q.pack.eyes.iter().find(|e| e.id == k.id).and_then(|e| self.get(e.quarry)).zip(self.get(k.id)).map_or(true, |(m, c)| dist(m.x, m.y, c.x, c.y) > 1500.0);
                k.lull = k.lull.min(now + if far { 0.0 } else { LIES_LOW });
            }
        }
        self.pack_gathers(q, &h);
        // each man that is after by any, with those that are after him
        let all = std::mem::take(&mut h.killers);
        let mut show = std::mem::take(&mut h.show);
        let after = |q: &Squad, k: &Killer| q.pack.quarry(k.id).unwrap_or(0);
        let mut prey: Vec<usize> = living.iter().copied().filter(|&i| all.iter().any(|k| after(q, k) == q.men[i].id)).collect();
        if prey.is_empty() {
            prey.push(living[0]);
        }
        let mut left = all;
        let mut done: Vec<Killer> = Vec::new();
        let mut shown = fight::Show::default();
        let blasts = show.thunder.len();
        let _ = blasts;
        for (n, &i) in prey.iter().enumerate() {
            let man = q.men[i].id;
            let (mine, rest): (Vec<Killer>, Vec<Killer>) = left.into_iter().partition(|k| after(q, k) == man);
            left = rest;
            // (what flies after him is his; all else goes on once)
            let greens = std::mem::take(&mut show.greens);
            let (its, other): (Vec<_>, Vec<_>) = greens.into_iter().partition(|g| mine.iter().any(|k| k.id == g.by) || n + 1 == prey.len());
            show.greens = other;
            if n == 0 {
                let rest = std::mem::take(&mut show.greens);
                h.show = std::mem::take(&mut show);
                show.greens = rest;
            } else {
                h.show = Default::default();
                // (`hunt_acts` counts these down each time)
                self.stunned.iter_mut().for_each(|s| s.1 += dt);
            }
            h.show.greens = its;
            h.killers = mine;
            if q.pack.smart {
                let us: Vec<u32> = h.killers.iter().map(|k| k.id).collect();
                self.muster.eyes = q.pack.eyes.iter().filter(|e| us.contains(&e.id)).flat_map(|e| e.marks.iter().filter(|m| m.man != man && now - m.at < 6.0 && m.err < 60.0).map(|m| (m.x, m.y))).collect();
                self.muster.eyes.sort_by(|a, b| a.0.total_cmp(&b.0));
                self.muster.eyes.dedup_by(|a, b| dist(a.0, a.1, b.0, b.1) < 25.0);
            }
            self.pack_goes_on(q, &mut h, i, dt);
            self.muster.eyes.clear();
            done.append(&mut h.killers);
            let s = std::mem::take(&mut h.show);
            shown.flares.extend(s.flares);
            shown.nades.extend(s.nades);
            shown.traps.extend(s.traps);
            shown.bolts.extend(s.bolts);
            shown.blasts.extend(s.blasts);
            shown.yells.extend(s.yells);
            shown.thunder.extend(s.thunder);
            shown.greens.extend(s.greens);
            shown.splashes.extend(s.splashes);
            shown.lasers.extend(s.lasers);
            shown.blows.extend(s.blows);
        }
        done.append(&mut left);
        done.sort_by_key(|k| k.id);
        h.killers = done;
        h.show = shown;
        h.steps.clear();
        self.pack_strays(q, &h, &living);
        self.pack_tells(q, &h, now);
        self.muster.after = q.pack.eyes.iter().map(|e| (e.id, e.quarry)).collect();
        self.hunt = Some(h);
    }

    /// The step of those that are after man `i`, as `hunt_step` does it for the one man of a mission.
    fn pack_goes_on(&mut self, q: &mut Squad, h: &mut Hunt, i: usize, dt: f32) {
        let man = q.men[i].id;
        self.man_in(q, i);
        let t = q.pack.track(man);
        let swap = |t: &mut Track, h: &mut Hunt| {
            std::mem::swap(&mut t.prints, &mut h.prints);
            std::mem::swap(&mut t.steps, &mut h.steps);
            std::mem::swap(&mut t.noises, &mut h.noises);
            std::mem::swap(&mut t.next_print, &mut h.next_print);
            std::mem::swap(&mut t.last_print, &mut h.last_print);
            std::mem::swap(&mut t.second_t, &mut h.second_t);
            std::mem::swap(&mut t.struck, &mut h.struck);
        };
        swap(t, h);
        if let Some(s) = &self.spy {
            h.him_at = (s.x, s.y);
            h.fast.clear();
            h.fast.extend(s.kit.doors.iter().filter(|d| d.strong || d.barricade).map(|d| (d.b, d.k)));
        }
        self.leave_prints(h, dt);
        self.hunt_senses(h, dt);
        let him = self.spy.take();
        h.him = man;
        self.hunt_thinks(h, dt);
        self.spy = him;
        self.hunt_acts(h, dt);
        swap(q.pack.track(man), h);
        self.man_out(q, i);
    }

    /// The shots that hit them, and the noises of the men they aren't after.
    fn pack_hears(&mut self, q: &mut Squad, h: &mut Hunt, now: f32) {
        for (id, man, x, y, _) in std::mem::take(&mut self.muster.shots) {
            let Some(c) = self.get(id).copied() else { continue };
            let d = dist(c.x, c.y, x, y);
            let at = (x + gauss(&mut h.rng) * d * 0.05, y + gauss(&mut h.rng) * d * 0.05);
            if let Some(e) = q.pack.eyes.iter_mut().find(|e| e.id == id) {
                e.hears(man, at, 15.0 + d * 0.05, now);
            }
        }
        let Pack { tracks, eyes, .. } = &mut q.pack;
        for (man, t) in tracks {
            let mut loud: Vec<Noise> = t.noises.clone();
            loud.sort_by(|a, b| b.reach.total_cmp(&a.reach));
            let Some(n) = loud.first() else { continue };
            for e in eyes.iter_mut().filter(|e| e.quarry != *man) {
                let Some(c) = self.get(e.id) else { continue };
                let d = dist(c.x, c.y, n.x, n.y);
                let (far, err) = if n.what == Sign::Shot { (HEARS_GUNS, 50.0 + d * 0.07) } else { (n.reach * KEEN * self.muffled(n.x, n.y, c.x, c.y), 15.0 + d * 0.25) };
                if d < far && now - e.mark(*man).at > 2.0 {
                    let at = (n.x + gauss(&mut h.rng) * err * 0.5, n.y + gauss(&mut h.rng) * err * 0.5);
                    e.hears(*man, at, err, now);
                }
            }
            if eyes.iter().all(|e| e.quarry != *man) {
                t.noises.clear();
            }
        }
    }

    /// The men about each that it isn't after: it makes them out as it does its quarry.
    fn pack_looks(&mut self, q: &mut Squad, h: &mut Hunt, living: &[usize], dt: f32) {
        let now = self.time;
        let dark = sleep::night_depth(self.time_of_day());
        for n in 0..h.killers.len() {
            let Some(c) = self.get(h.killers[n].id).copied() else { continue };
            let Some(x) = q.pack.eyes.iter().position(|e| e.id == c.id) else { continue };
            q.pack.eyes[x].look_t -= dt;
            if q.pack.eyes[x].look_t > 0.0 {
                continue;
            }
            q.pack.eyes[x].look_t += LOOKS;
            for &i in living {
                let man = q.men[i].id;
                let Some(m) = self.get(man).copied() else { continue };
                if q.pack.eyes[x].quarry == man || dist(m.x, m.y, c.x, c.y) > EYES * 1.6 {
                    continue;
                }
                let mut mark = *q.pack.eyes[x].mark(man);
                self.man_in(q, i);
                let had = std::mem::replace(&mut h.killers[n].seen, mark.seen);
                let sure = self.makes_him_out(&h.killers[n], &c, &m, dark, false);
                h.killers[n].seen = had;
                mark.notice = sure.map_or((mark.notice - LOOKS * FORGETS).max(0.0), |s| (mark.notice + LOOKS * s).min(1.0));
                if sure.is_some() && mark.notice >= 1.0 {
                    let s = self.spy.as_ref().unwrap();
                    let open = s.reload_t > 0.0 || s.bandage_t > 0.0;
                    mark.seen = Some(Glimpse { x: m.x, y: m.y, vx: m.vx, vy: m.vy, aim: s.aim, at: now, open, weak: s.health < 45.0 });
                    (mark.x, mark.y, mark.at, mark.err) = (m.x, m.y, now, 5.0);
                }
                self.man_out(q, i);
                *q.pack.eyes[x].mark(man) = mark;
            }
        }
    }

    /// Whom it goes for.
    fn pack_picks(&mut self, q: &mut Squad, h: &mut Hunt, living: &[usize], n: usize, dt: f32) {
        let now = self.time;
        let smart = q.pack.smart;
        let k = &h.killers[n];
        let Some(c) = self.get(k.id).copied() else { return };
        let Some(x) = q.pack.eyes.iter().position(|e| e.id == k.id) else { return };
        let was = q.pack.eyes[x].quarry;
        let alive = living.iter().any(|&i| q.men[i].id == was);
        // (what it has of its quarry goes with what it has of the others)
        if alive {
            let (seen, notice, word) = (k.seen, k.notice, word_of(k));
            let m = q.pack.eyes[x].mark(was);
            (m.seen, m.notice) = (seen, notice);
            if let Some(w) = word.filter(|w| w.2 > m.at) {
                (m.x, m.y, m.at, m.err) = (w.0, w.1, w.2, 20.0);
            }
        }
        let struck = alive && q.pack.track(was).struck > q.pack.eyes[x].struck;
        q.pack.eyes[x].weigh_t -= dt;
        if alive && !struck && q.pack.eyes[x].weigh_t > 0.0 {
            return;
        }
        q.pack.eyes[x].weigh_t = WEIGHS;
        // (in the middle of a shot, a charge or its last charge it doesn't change its mind)
        let k = &h.killers[n];
        if alive && (k.arms.beam.is_some() || k.arms.gathers.is_some() || k.arms.frenzy > 0.0 || k.arms.rush > 0.0 && !struck) {
            return;
        }
        let sees = |m: &Mark| m.seen.map_or(false, |g| now - g.at < 0.6);
        let marks = q.pack.eyes[x].marks.clone();
        let taken = |man: u32| q.pack.eyes.iter().filter(|e| e.id != k.id && e.quarry == man).count() as f32;
        let mine = marks.iter().find(|m| m.man == was).copied();
        let next = if smart {
            let v = |m: &Mark| {
                let friends = marks.iter().filter(|o| o.man != m.man && now - o.at < 8.0 && dist(o.x, o.y, m.x, m.y) < FRIENDS_NEAR).count() as f32;
                let g = m.seen.filter(|g| now - g.at < 1.0);
                dist(m.x, m.y, c.x, c.y) + FRIENDS * friends.min(4.0) + TAKEN * taken(m.man) + if sees(m) { 0.0 } else { UNSEEN + 25.0 * (now - m.at) } - if g.map_or(false, |g| g.open) { OPEN } else { 0.0 } - if g.map_or(false, |g| g.weak) { WEAK } else { 0.0 }
                    - if m.man == was { if struck { -STICKS } else { STICKS } } else { 0.0 }
            };
            marks.iter().filter(|m| now - m.at < REMEMBERS).min_by(|a, b| v(a).total_cmp(&v(b))).map(|m| m.man)
        } else if mine.map_or(false, |m| m.seen.map_or(false, |g| now - g.at < KEEPS_TO)) {
            Some(was)
        } else {
            let d = |m: &Mark| dist(m.x, m.y, c.x, c.y);
            marks.iter().filter(|m| sees(m)).min_by(|a, b| d(a).total_cmp(&d(b))).or(mine.as_ref().filter(|m| now - m.at < REMEMBERS)).or(marks.iter().filter(|m| now - m.at < REMEMBERS).max_by(|a, b| a.at.total_cmp(&b.at))).map(|m| m.man)
        };
        if struck {
            q.pack.eyes[x].struck = q.pack.track(was).struck;
        }
        // (with no word of anyone: whichever it was, or any)
        let next = next.or(alive.then_some(was)).unwrap_or_else(|| q.men[living[h.rng.below(living.len())]].id);
        if next == was {
            return;
        }
        q.pack.turns += alive as u32;
        let i = q.men.iter().position(|m| m.id == next).unwrap();
        let (shots, clicks) = q.men[i].body.as_ref().map_or((0, 0), |s| (s.shots, s.clicks));
        let track = q.pack.track(next).struck;
        let mark = *q.pack.eyes[x].mark(next);
        (q.pack.eyes[x].quarry, q.pack.eyes[x].struck) = (next, track);
        let k = &mut h.killers[n];
        k.arms.turns_to(shots, clicks, now);
        k.noted = track;
        k.seen = mark.seen;
        (k.sees, k.notice, k.lead, k.wits.odd) = (sees(&mark), mark.notice, None, None);
        if smart {
            (k.arms.shoot_t, k.arms.bite_t) = (k.arms.shoot_t.min(NEXT.0), k.arms.bite_t.min(NEXT.1));
        }
        let fresh = mark.seen.map_or(false, |g| now - g.at < 4.0);
        if matches!(k.plan, Plan::Trail(..) | Plan::House(_)) || k.plan == Plan::Fight && !fresh {
            (k.plan, k.since, k.pause) = (Plan::Search, 0.0, 0.0);
        }
        if now - mark.at < REMEMBERS {
            self.learn(h, n, Clue { what: if fresh { Sign::Seen } else { Sign::Called }, x: mark.x, y: mark.y, err: mark.err, at: mark.at, head: None });
        }
    }

    /// What the weapons do to the men who aren't their quarry: the hunters' own rules know one man. And, if they have learned it, a grenade among
    /// men who stand close together, and out of there when there are too many of them.
    fn pack_strays(&mut self, q: &mut Squad, h: &Hunt, living: &[usize]) {
        let now = self.time;
        let after: Vec<u32> = h.killers.iter().filter_map(|k| q.pack.quarry(k.id)).collect();
        let new: Vec<(f32, f32)> = h.show.thunder.iter().filter(|b| b.2 <= 0.0).map(|b| (b.0, b.1)).collect();
        for &i in living {
            let id = q.men[i].id;
            let Some(&j) = self.index.get(&id) else { continue };
            let (x, y) = (self.creatures[j].x, self.creatures[j].y);
            let Some(s) = q.men[i].body.as_mut() else { continue };
            // (a shock trap marks what it catches as stunned: him it holds for less, and hurts)
            if let Some(z) = self.stunned.iter().position(|z| z.0 == id) {
                self.stunned.remove(z);
                s.shocked = fight::TRAP_HOLDS;
                self.creatures[j].health -= 13.0;
            }
            if !after.contains(&id) && new.iter().any(|b| dist(b.0, b.1, x, y) < fight::THUNDER && !self.wall_between(b.0, b.1, x, y)) {
                s.stunned = fight::THUNDER_STUNS;
                (s.fanning, s.fan_t) = (false, 0.0);
            }
        }
        let _ = now;
    }

    /// One against a dozen is soon dead. So those that are fit for it meet first, out of the men's sight, and go in together.
    fn pack_gathers(&mut self, q: &mut Squad, h: &Hunt) {
        self.muster.rally.clear();
        if !q.pack.smart {
            return;
        }
        let now = self.time;
        let fit: Vec<(u32, f32, f32, bool)> = h.killers.iter().filter(|k| now >= k.lull && !matches!(k.plan, Plan::Break | Plan::Feed | Plan::Prey(_) | Plan::Sleep)).filter_map(|k| self.get(k.id).map(|c| (k.id, c.x, c.y, k.sees || k.plan == Plan::Fight))).collect();
        // (the first comes upon them alone, and one that is the last has nobody to wait for)
        if fit.len() < 2 && now >= q.pack.go {
            return;
        }
        let word = q.pack.eyes.iter().flat_map(|e| &e.marks).max_by(|a, b| a.at.total_cmp(&b.at)).map(|m| (m.x, m.y, now - m.at));
        let old = word.map_or(true, |w| w.2 > WORD);
        let at = word.map_or(self.nav.as_ref().and_then(|n| n.ruins.portal).map_or((0.0, 0.0), |p| (p.x, p.y)), |w| (w.0, w.1));
        let far = |f: &(u32, f32, f32, bool)| dist(f.1, f.2, at.0, at.1);
        if now < q.pack.go {
            // (in they go: those that don't see any to where the men are)
            if !old {
                self.muster.rally = fit.iter().filter(|f| !f.3 && far(f) > 260.0).map(|f| (f.0, at)).collect();
            }
            return;
        }
        if old && word.is_some() {
            // (no trail left: each looks for himself)
            (q.pack.waits, q.pack.meet) = (None, None);
            return;
        }
        let begin = q.pack.waits.map_or(false, |t| now - t > WAITS);
        // (the place moves with the men, though not with every step of theirs)
        if q.pack.meet.map_or(true, |m| !(MEETS * 0.6..MEETS * 1.6).contains(&dist(m.0, m.1, at.0, at.1))) {
            let n = fit.len().max(1) as f32;
            let (mx, my) = (fit.iter().map(|f| f.1).sum::<f32>() / n, fit.iter().map(|f| f.2).sum::<f32>() / n);
            let a0 = (my - at.1).atan2(mx - at.0);
            q.pack.meet = [0.0f32, 0.4, -0.4, 0.8, -0.8, 1.3, -1.3, 2.0, -2.0, 3.1].into_iter().map(|e| (at.0 + (a0 + e).cos() * MEETS, at.1 + (a0 + e).sin() * MEETS)).find(|p| self.roomy(p.0, p.1, 20.0));
        }
        let Some(m) = q.pack.meet else { return };
        let there = fit.iter().filter(|f| dist(f.1, f.2, m.0, m.1) < 260.0).count();
        if there > 0 && q.pack.waits.is_none() {
            q.pack.waits = Some(now);
        }
        // (all there, or waited long enough, or one is in a fight and enough are near to help)
        let near = fit.iter().filter(|f| far(f) < MEETS * 1.4).count();
        if there == fit.len() || begin && there >= 2 || fit.iter().any(|f| f.3) && near >= 2 {
            q.pack.charges += 1;
            (q.pack.go, q.pack.waits, q.pack.meet) = (now + GOES, None, None);
            return;
        }
        self.muster.rally = fit.iter().filter(|f| !f.3).enumerate().map(|(i, f)| (f.0, (m.0 + (i as f32 * 2.1).cos() * 70.0, m.1 + (i as f32 * 2.1).sin() * 70.0))).collect();
    }

    /// They tell each other whom they see.
    fn pack_tells(&mut self, q: &mut Squad, h: &Hunt, now: f32) {
        let mut seen: Vec<(u32, f32, f32)> = Vec::new();
        for k in &h.killers {
            if let (Some(g), Some(man)) = (k.seen.filter(|g| k.sees && now - g.at < 0.2), q.pack.quarry(k.id)) {
                seen.push((man, g.x, g.y));
            }
        }
        for e in &mut q.pack.eyes {
            for s in &seen {
                let m = e.mark(s.0);
                if now - m.at > 3.0 {
                    (m.x, m.y, m.at, m.err) = (s.1, s.2, now, 40.0);
                }
            }
        }
    }

    /// Before the hunters' step: a grenade where men stand close together, and out from among too many guns.
    pub(in crate::sim) fn pack_schemes(&mut self, q: &mut Squad) {
        if !q.pack.smart {
            return;
        }
        let now = self.time;
        let Some(mut h) = self.hunt.take() else { return };
        for n in 0..h.killers.len() {
            let mut k = h.killers[n].clone_out();
            let c = self.get(k.id).copied();
            if let (Some(c), Some(e)) = (c.filter(|_| k.plan == Plan::Fight), q.pack.eyes.iter().find(|e| e.id == k.id)) {
                let near: Vec<Mark> = e.marks.iter().filter(|m| m.seen.map_or(false, |g| now - g.at < 1.0)).copied().collect();
                if k.arms.grenades > 0 && k.arms.lob_t <= 0.0 && k.arms.beam.is_none() {
                    let huddle = near.iter().map(|m| (near.iter().filter(|o| dist(o.x, o.y, m.x, m.y) < HUDDLE).count(), (m.x, m.y))).filter(|p| p.0 >= 2 && (THROWS.0..THROWS.1).contains(&dist(p.1 .0, p.1 .1, c.x, c.y))).max_by_key(|p| p.0);
                    if let Some((_, at)) = huddle {
                        q.pack.huddles += self.lobs(&mut h, &mut k, &c, at) as u32;
                    }
                }
                let guns = near.iter().filter(|m| m.seen.map_or(false, |g| turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < 0.4)).count();
                if guns >= TOO_MANY && k.arms.smart > HAD_ENOUGH && k.arms.stalk.is_none() && k.arms.frenzy <= 0.0 {
                    if let Some(g) = k.seen {
                        self.vanishes(&mut h, &mut k, &c, &g);
                    }
                }
            }
            h.killers[n] = k;
        }
        self.hunt = Some(h);
    }
}
