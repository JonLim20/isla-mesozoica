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
/// Against several guns it fights in sorties (Jon: "skirmish multiple targets"): in, a blow or a shot, and out of all their sight again, then at another
/// of them from another side. So long at most in their sight, so much harm at most, and with so little left it goes away to heal.
const SORTIE: f32 = 4.5;
const SORTIE_COSTS: f32 = 55.0;
const LEAVES_AT: f32 = 0.42;
/// One that has left with less than so much of its health stays away until it has so much again (Jon, 31 Dec 2026: "the hunters return to combat too
/// soon without healing"): it eats, and out of their sight for so long it gets back so much a second besides.
const MENDS_UNDER: f32 = 0.6;
const MENDED: f32 = 0.9;
const OUT_OF_SIGHT: f32 = 8.0;
const RESTS_WELL: f32 = 0.6;
const FIT_AGAIN: f32 = 0.7;
/// Among many men it eats for its wounds' sake under this share of its health, once it has got away.
pub(super) const HEALS_UNDER: f32 = 0.62;
/// (while it mends)
pub(super) const EATS_UNDER: f32 = 0.9;
/// Those that came upon them at the portal stay until they have so little left; and they come nearer to shoot.
pub(super) const FIERCE_LEAVES: f32 = 0.12;
const FIERCE_KEEPS: (f32, f32) = (230.0, 420.0);
const FIERCE_TAKES: f32 = 60.0;
/// Among many men the rifle that bursts rests so many times as long as against one (`fight::SOON`): 12 men are to win at the portal, but to lose 3 to 5 (Jon).
pub(super) const MANY_REST: f32 = 1.0;
const BETWEEN: f32 = 0.6;
const HEALS_FOR: f32 = 110.0;
/// It is up against many when so many others are so near to its quarry, as far as it knows; near the enemy it stays in sight no longer than this
/// as long as it keeps its distance.
const MANY: usize = 2;
const TOGETHER: f32 = 380.0;
const FAR_SORTIE: f32 = 9.0;
/// How it fights many from range (Jon: "the hunter needs to engage from range to fight that many people"): it stays between so near and so far of
/// them, uses its teeth only for one who comes this near, risks a shot from nearer if it has taken no more than this in the last seconds, gets to its
/// places at this pace, and looks for them afresh when it has seen nothing for so long.
const KEEPS: (f32, f32) = (520.0, 780.0);
const UPON: f32 = 80.0;
const TAKES: f32 = 12.0;
const GETS_THERE: f32 = 120.0;
const LOST_AFTER: f32 = 9.0;
/// For so long the word of a man is good enough to go by, if he is no further off than this.
/// It is after a man it knows to be alone, or with one other, for so long after the last sign of him; and it takes itself for the stronger with this
/// share of its health, or when he is badly hurt. His gun is on it within this angle (radians).
const STAYS_ON: f32 = 60.0;
const STRONGER: f32 = 0.5;
const FACED: f32 = 0.6;
const REMEMBERS_PLACE: f32 = 25.0;
const NEAR_ENOUGH: f32 = 1500.0;
/// How far from the men each takes its own side when they go in.
const SIDES: f32 = 620.0;
/// It lies low for no longer than this after a bite.
const LIES_LOW: f32 = 20.0;
/// Word of the men is worth going after for so long.
const WORD: f32 = 240.0;
/// Men so close together are worth a grenade, from so near to so far.
const HUDDLE: f32 = 70.0;
/// Among so many footprints (Jon, 30 Dec 2026: "how to stop them getting distracted by so many trails?") it takes up one trail and keeps to it until it
/// sees or hears somebody or has had no print of it for so long. It chooses among those this near by how fresh and how near they are, and how many
/// made them (each man counts for so many seconds; if it is badly hurt, against them).
const TRAIL_COLD: f32 = 25.0;
const TRAIL_NEAR: f32 = 160.0;
const HEADS: (f32, f32) = (15.0, 60.0);
const LONE_UNDER: f32 = 0.6;
/// It runs round a group of men (Jon, 30 Dec 2026: "try to make the hunters circle the group of commandos more, when faced with multiple enemies"): so far
/// outside the distance it keeps from them, this far ahead at a time, at this pace, and slower with another hunter this close before it on the ring
/// (radians), so that they come from different sides. Only when it has taken this much in the last seconds does it go behind something instead.
const RING: f32 = 160.0;
const AHEAD: f32 = 120.0;
const ROUND_PACE: f32 = 150.0;
const BEHIND_IT: f32 = 1.3;
const TOO_HOT: f32 = 40.0;
/// And there it would rather finish the man it has hit than turn to one this much nearer.
const FINISHES: f32 = 400.0;
/// A man's print hides another's this near to it.
const TREADS: f32 = 26.0;
const THROWS: (f32, f32) = (110.0, 300.0);

/// What a man leaves behind him: `Hunt` has room for one man's only.
#[derive(Clone, Default)]
pub(in crate::sim) struct Track {
    prints: Vec<Print>,
    steps: Vec<Print>,
    next_print: u32,
    last_print: (f32, f32),
    second_t: f32,
    struck: f32,
    noises: Vec<Noise>,
}

impl Track {
    /// It is the hunt's for a while; and the same again to have it back.
    pub(in crate::sim) fn lends(&mut self, h: &mut Hunt) {
        std::mem::swap(&mut self.prints, &mut h.prints);
        std::mem::swap(&mut self.steps, &mut h.steps);
        std::mem::swap(&mut self.noises, &mut h.noises);
        std::mem::swap(&mut self.next_print, &mut h.next_print);
        std::mem::swap(&mut self.last_print, &mut h.last_print);
        std::mem::swap(&mut self.second_t, &mut h.second_t);
        std::mem::swap(&mut self.struck, &mut h.struck);
    }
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
    /// How long it has been in their sight in this sortie, its health when it began, and whether it has struck.
    shown: f32,
    had: f32,
    hit: bool,
    /// The trail it is on: whose (a squad's prints are one trail, `Man::team`), when it last had a print of it before it, and those it is done with, since when.
    trail: Option<(usize, f32)>,
    /// It has left to heal.
    mends: bool,
    done: Vec<(usize, f32)>,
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
    /// Trails taken up, and those that went cold.
    pub trails: u32,
    pub cold: u32,
    pub huddles: u32,
    /// Sorties ended by going out of sight, and how often one went off to heal.
    pub sorties: u32,
    pub mends: u32,
    pub retreats: u32,
    /// They go in together until then; since when the first of them has been waiting for the rest, and where.
    go: f32,
    waits: Option<f32>,
    meet: Option<(f32, f32)>,
    /// How often they went in together.
    pub charges: u32,
}

impl Pack {
    pub(in crate::sim) fn track(&mut self, man: u32) -> &mut Track {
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

/// `ISLA_CIRCLE=off`: they don't circle, to compare.
fn alone_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_ALONE").map_or(false, |v| v == "off"))
}

pub(super) fn circles_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_CIRCLE").map_or(false, |v| v == "off"))
}

/// A hunter for a battle. (No trail cams: they look for one man only.)
pub(in crate::sim) fn knows_many(k: &mut Killer, now: f32) {
    (k.cams, k.owed) = (0, 0.0);
    k.wits.nap_at = now + 1e6;
}

impl World {
    /// `many` of them come to the island, on the far sides of it from `him` and apart from each other; those that come upon him at once are put down at `first`, the first of them roaring.
    pub(in crate::sim) fn pack_lands(&mut self, many: usize, him: (f32, f32), first: &[(f32, f32)], dice: u64) {
        if let Some(h) = self.hunt.as_mut() {
            h.wanted = many;
        }
        self.killers_come(him);
        for (n, f) in first.iter().enumerate() {
            if let Some(&i) = self.killer_ids.get(n).and_then(|id| self.index.get(id)) {
                let c = &mut self.creatures[i];
                (c.x, c.y, c.heading) = (f.0, f.1, (him.1 - f.1).atan2(him.0 - f.0));
                c.depth = self.terrain.depth_at(f.0, f.1);
            }
        }
        self.rebuild_index();
        let Some(h) = self.hunt.as_mut() else { return };
        h.reroll(dice);
        for k in &mut h.killers {
            knows_many(k, self.time);
        }
        for (n, f) in first.iter().enumerate() {
            if let Some(k) = h.killers.get_mut(n) {
                (k.goal, k.wits.gaze) = (him, (him.1 - f.1).atan2(him.0 - f.0));
                k.arms.answers = n == 0;
                self.muster.fierce.push(k.id);
            }
        }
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
                q.pack.eyes.push(Eye { id, quarry: 0, marks: Vec::new(), look_t: 0.0, weigh_t: 0.0, struck: 0.0, shown: 0.0, had: VIGOUR, hit: false, trail: None, mends: false, done: Vec::new() });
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
                // (one that is badly hurt stays away until it is better)
                let hurt = self.get(k.id).map_or(false, |c| c.health < VIGOUR * FIT_AGAIN) && k.arms.grim > 0.0;
                k.lull = k.lull.min(now + if hurt { HEALS_FOR } else if far { 0.0 } else { LIES_LOW });
                let Some(e) = q.pack.eyes.iter_mut().find(|e| e.id == k.id) else { continue };
                let Some(&i) = self.index.get(&k.id) else { continue };
                let c = &mut self.creatures[i];
                if !e.mends && c.health < VIGOUR * MENDS_UNDER && k.plan == Plan::Break && k.arms.stalk.is_none() {
                    e.mends = true;
                    q.pack.mends += 1;
                } else if e.mends && c.health >= VIGOUR * MENDED {
                    e.mends = false;
                    k.lull = now;
                }
                if e.mends {
                    k.lull = k.lull.max(now + 20.0);
                    if !k.sees && k.seen.map_or(true, |g| now - g.at > OUT_OF_SIGHT) {
                        c.health = (c.health + RESTS_WELL * dt).min(VIGOUR);
                        k.arms.last = c.health;
                    }
                }
            }
            self.muster.mends = q.pack.eyes.iter().filter(|e| e.mends).map(|e| e.id).collect();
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
        self.hunt = Some(h);
        self.all_leave_prints(q, &living, &prey, dt);
        let Some(mut h) = self.hunt.take() else { return };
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
            shown.rings.extend(s.rings);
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
        t.lends(h);
        if let Some(s) = &self.spy {
            h.him_at = (s.x, s.y);
            h.fast.clear();
            h.fast.extend(s.kit.doors.iter().filter(|d| d.strong || d.barricade).map(|d| (d.b, d.k)));
        }
        // (the player's steps have been taken note of: patrol.rs)
        if q.men[i].player.is_none() {
            self.leave_prints(h, dt);
        }
        self.hunt_senses(h, dt);
        let him = self.spy.take();
        h.him = man;
        self.hunt_thinks(h, dt);
        self.spy = him;
        self.hunt_acts(h, dt);
        q.pack.track(man).lends(h);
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
        let nobody = self.muster.word.iter().all(|w| w.0 != k.id) && !marks.iter().any(|m| sees(m));
        if !nobody {
            // (it has somebody: no more nose to the ground)
            q.pack.eyes[x].trail = None;
        }
        let trail = if smart && nobody { self.keeps_to_trail(q, k, &c, living, x, alive.then_some(was)) } else { None };
        let taken = |man: u32| q.pack.eyes.iter().filter(|e| e.id != k.id && e.quarry == man).count() as f32;
        let mine = marks.iter().find(|m| m.man == was).copied();
        // (round a group it stays on the man it has begun on: the nearest changes all the time)
        let finishes = self.keeps_off(k.id) && !circles_off() || self.muster.alone.contains(&k.id);
        let next = if let Some(on) = trail {
            let Some(man) = on else { return };
            Some(man)
        } else if smart {

            let v = |m: &Mark| {
                let friends = marks.iter().filter(|o| o.man != m.man && now - o.at < 8.0 && dist(o.x, o.y, m.x, m.y) < FRIENDS_NEAR).count() as f32;
                let g = m.seen.filter(|g| now - g.at < 1.0);
                dist(m.x, m.y, c.x, c.y) + FRIENDS * friends.min(4.0) + TAKEN * taken(m.man) + if sees(m) { 0.0 } else { UNSEEN + 25.0 * (now - m.at) } - if g.map_or(false, |g| g.open) { OPEN } else { 0.0 } - if g.map_or(false, |g| g.weak) { WEAK } else { 0.0 }
                    - if m.man == was { if finishes { FINISHES } else if struck { -STICKS } else { STICKS } } else { 0.0 }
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
            q.pack.eyes[x].hit = true;
        }
        // (with no word of anyone: whichever it was, or any)
        // (it is the player they were sent for: Jon, 31 Dec 2026, "individual hunters roam the island looking for the poacher")
        let him = q.player().map(|p| q.men[p].id).filter(|&id| smart && living.iter().any(|&i| q.men[i].id == id));
        let next = next.or(him).or(alive.then_some(was)).unwrap_or_else(|| q.men[living[h.rng.below(living.len())]].id);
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
        if mark.at < 0.0 && Some(next) == him {
            // (it has never had word of him: he may be anywhere)
            let mut rng = Rng::new(h.rng.below(1 << 30) as u64);
            self.starts_afresh(&mut h.killers[n], &mut rng);
        }
        if now - mark.at < REMEMBERS {
            self.learn(h, n, Clue { what: if fresh { Sign::Seen } else { Sign::Called }, x: mark.x, y: mark.y, err: mark.err, at: mark.at, head: None });
        }
    }

    /// Nobody seen or heard of late: whose footprints it follows. `Some(None)`: those it is on already; `None`: none.
    fn keeps_to_trail(&self, q: &mut Squad, k: &Killer, c: &Creature, living: &[usize], x: usize, was: Option<u32>) -> Option<Option<u32>> {
        let now = self.time;
        let near: Vec<(usize, u32, Print)> = living.iter().filter_map(|&i| {
            let m = &q.men[i];
            let t = &q.pack.tracks.iter().find(|t| t.0 == m.id)?.1;
            let p = t.prints.iter().rev().find(|p| dist(p.x, p.y, c.x, c.y) < TRAIL_NEAR && !self.wall_between(p.x, p.y, c.x, c.y))?;
            Some((if m.player.is_some() { usize::MAX } else { m.team }, m.id, *p))
        }).collect();
        if let (Some((team, _)), Some(was)) = (q.pack.eyes[x].trail, was) {
            let on = matches!(k.plan, Plan::Trail(..));
            // (the man it followed leaves no more prints: those of one who goes with him will do)
            let mate = near.iter().filter(|n| n.0 == team && n.1 != was).max_by(|a, b| a.2.t.total_cmp(&b.2.t));
            if on || near.iter().any(|n| n.1 == was) && now - q.pack.eyes[x].trail.unwrap().1 < TRAIL_COLD {
                if on {
                    q.pack.eyes[x].trail = Some((team, now));
                }
                return Some(None);
            }
            if let Some(n) = mate.filter(|n| q.pack.eyes[x].done.iter().all(|d| d.0 != team || n.2.t > d.1)) {
                return Some(Some(n.1));
            }
            if now - q.pack.eyes[x].trail.unwrap().1 < TRAIL_COLD {
                return Some(None);
            }
            q.pack.cold += 1;
            let e = &mut q.pack.eyes[x];
            e.trail = None;
            e.done.retain(|d| d.0 != team);
            e.done.push((team, now));
        }
        let (e, together) = (&q.pack.eyes[x], now < q.pack.go);
        let heads = if c.health < VIGOUR * LONE_UNDER { HEADS.1 } else { -HEADS.0 };
        let best = near.iter()
            .filter(|n| e.done.iter().all(|d| d.0 != n.0 || n.2.t > d.1))
            .filter(|n| together || q.pack.eyes.iter().all(|o| o.id == k.id || o.trail.map_or(true, |t| t.0 != n.0)))
            .map(|n| ((now - n.2.t) + dist(n.2.x, n.2.y, c.x, c.y) * 0.3 + heads * near.iter().filter(|o| o.0 == n.0).count() as f32, n))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|b| (b.1 .0, b.1 .1));
        let (team, man) = best?;
        q.pack.trails += 1;
        q.pack.eyes[x].trail = Some((team, now));
        Some(Some(man))
    }

    /// Everybody leaves footprints, whether or not a hunter is after him. (Those of the player: see `treads_on`.)
    fn all_leave_prints(&mut self, q: &mut Squad, living: &[usize], after: &[usize], dt: f32) {
        for &i in living.iter().filter(|i| !after.contains(i)) {
            if q.men[i].player.is_none() {
                self.man_in(q, i);
                let id = q.men[i].id;
                self.marks_steps(q.pack.track(id), dt);
                self.man_out(q, i);
            }
        }
    }

    /// The player's newest print is lost if he set it down where somebody else had trodden lately.
    pub(in crate::sim) fn treads_on(&self, q: &mut Squad, player: u32) {
        let Some(p) = q.pack.track(player).prints.last().copied().filter(|p| p.t >= self.time - 0.1) else { return };
        if q.pack.tracks.iter().any(|t| t.0 != player && t.1.prints.iter().any(|o| dist(o.x, o.y, p.x, p.y) < TREADS)) {
            q.pack.track(player).prints.pop();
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
        let fit: Vec<(u32, f32, f32, bool)> = h.killers.iter().filter(|k| now >= k.lull && !matches!(k.plan, Plan::Break | Plan::Feed | Plan::Prey(_) | Plan::Sleep)).filter_map(|k| self.get(k.id).filter(|c| c.health > VIGOUR * LEAVES_AT).map(|c| (k.id, c.x, c.y, k.sees || k.plan == Plan::Fight))).collect();
        // (the first comes upon them alone, and one that is the last has nobody to wait for)
        if fit.len() < 2 && now >= q.pack.go {
            return;
        }
        // (where the fewest are together, of what they know: rather six on their own than twelve)
        let marks: Vec<Mark> = q.pack.eyes.iter().flat_map(|e| &e.marks).filter(|m| m.at > 0.0).copied().collect();
        let n = fit.len().max(1) as f32;
        let mid = (fit.iter().map(|f| f.1).sum::<f32>() / n, fit.iter().map(|f| f.2).sum::<f32>() / n);
        let many = |m: &Mark| { let mut ids: Vec<u32> = marks.iter().filter(|o| now - o.at < 60.0 && dist(o.x, o.y, m.x, m.y) < 350.0).map(|o| o.man).collect(); ids.sort(); ids.dedup(); ids.len() as f32 };
        let cost = |m: &Mark| (now - m.at) * 4.0 + many(m) * 60.0 + dist(m.x, m.y, mid.0, mid.1) * 0.08;
        let word = marks.iter().map(|m| (cost(m), m)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, m)| (m.x, m.y, now - m.at));
        let old = word.map_or(true, |w| w.2 > WORD);
        let at = word.map_or(self.nav.as_ref().and_then(|n| n.ruins.portal).map_or((0.0, 0.0), |p| (p.x, p.y)), |w| (w.0, w.1));
        let far = |f: &(u32, f32, f32, bool)| dist(f.1, f.2, at.0, at.1);
        if now < q.pack.go {
            // (in they go: those that don't see any to where the men are)
            if !old {
                // (each from its own side)
                let mut order: Vec<(f32, &(u32, f32, f32, bool))> = fit.iter().map(|f| ((f.2 - at.1).atan2(f.1 - at.0), f)).collect();
                order.sort_by(|a, b| a.0.total_cmp(&b.0));
                let a0 = (mid.1 - at.1).atan2(mid.0 - at.0);
                let step = (std::f32::consts::TAU / n).min(1.6);
                self.muster.rally = order.iter().enumerate().filter(|(_, f)| !f.1 .3).map(|(i, f)| { let a = a0 + (i as f32 - (n - 1.0) * 0.5) * step; (f.1 .0, (at.0 + a.cos() * SIDES, at.1 + a.sin() * SIDES)) }).filter(|r| self.get(r.0).map_or(false, |c| dist(c.x, c.y, r.1 .0, r.1 .1) > 70.0)).collect();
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

    /// A camp fire at `at` in the dark, by which `man` sits: a hunter within `far` that has nothing better to go by sees it.
    pub(in crate::sim) fn pack_sees_fire(&self, q: &mut Squad, man: u32, at: (f32, f32), far: f32) {
        let now = self.time;
        for e in &mut q.pack.eyes {
            let Some(c) = self.get(e.id) else { continue };
            if dist(c.x, c.y, at.0, at.1) < far && now - e.mark(man).at > 10.0 && self.view_share(c.x, c.y, at.0, at.1) > 0.0 {
                e.hears(man, at, 70.0, now);
            }
        }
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

    /// It faces one or two of them only, thinks itself the stronger, and nobody can shoot at it now: his gun isn't on it, or he has none ready, and nor
    /// is another's (Jon, 30 Dec 2026: "the hunter goes into melee when it feels it has an advantage and the player does not pose a ranged threat").
    pub(super) fn has_the_upper_hand(&self, k: &Killer, c: &Creature, g: &Glimpse) -> bool {
        if !k.sees || !self.muster.alone.contains(&k.id) {
            return false;
        }
        let others = self.muster.guns.iter().any(|q| q.0 == k.id && dist(q.1, q.2, g.x, g.y) > 30.0);
        let armed = self.spy.as_ref().map_or(false, |s| (s.gun().is_some() || s.tool == Tool::Bow) && s.stunned <= 0.0);
        let faced = turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < FACED;
        (g.weak || c.health > VIGOUR * STRONGER) && !others && (g.open || !armed || !faced)
    }

    /// One moment of a fight with many, from range: a shot from as far off as it sees them, then out of the sight of all of them until the rifle is ready
    /// again, and on to another place to shoot from. When they come near it runs, much faster than they can. `None`: it fights as ever (one is upon it,
    /// or it isn't up against many).
    pub(super) fn snipes(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, d: f32, to: f32) -> Option<bool> {
        if !self.keeps_off(k.id) || k.arms.frenzy > 0.0 || self.indoors(c.x, c.y) {
            return None;
        }
        let (near_far, near_at) = self.muster.eyes.iter().copied().chain([(g.x, g.y)]).map(|p| (dist(p.0, p.1, c.x, c.y), p)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        if near_far < UPON {
            return None;
        }
        (k.arms.stalk, k.arms.duck, k.arms.rush, k.arms.bold) = (None, None, 0.0, 0.0);
        let word = self.muster.word.iter().find(|w| w.0 == k.id).copied();
        let (mut g, mut d, mut to) = (*g, d, to);
        if let Some(w) = word.filter(|w| !k.sees && w.3 > g.at + 2.0) {
            g = Glimpse { x: w.1, y: w.2, vx: 0.0, vy: 0.0, at: w.3, ..g };
            k.seen = Some(g);
            (d, to) = (dist(c.x, c.y, g.x, g.y), (g.y - c.y).atan2(g.x - c.x));
        }
        let g = &g;
        let ago = self.time - g.at;
        if ago > if word.is_some() { REMEMBERS_PLACE } else { LOST_AFTER } {
            (k.plan, k.since, k.pause) = (Plan::Search, 0.0, 0.0);
            return Some(false);
        }
        let ready = k.arms.shoot_t <= 0.0 && k.arms.truce <= 0.0;
        let fierce = self.muster.fierce.contains(&k.id);
        let keeps = if fierce { FIERCE_KEEPS } else { KEEPS };
        let circles = !circles_off() && k.arms.smart < TOO_HOT;
        let off = near_far >= keeps.0;
        // the green pulses, to any side as it runs, or the rifle, for which it has to stop and face him: whichever it means to use next (killer_choice.rs)
        let rifle = ready && k.arms.choice.rifle;
        if !rifle {
            self.fires_green(h, k, c, g);
        }
        if ready && k.sees && k.arms.gathers.is_none() && (rifle || k.arms.green_t > BETWEEN) && d > UPON && d < self.reach(k.id) * 0.97 && (off || k.arms.smart < if fierce { FIERCE_TAKES } else { TAKES }) && self.view_share(c.x, c.y, g.x, g.y) > 0.0 && self.nothing_between(c, to, d) {
            self.starts_charge(k, c, None, to);
            return Some(false);
        }
        if rifle {
            self.fires_green(h, k, c, g);
        }
        if circles && self.circles(k, c, g, keeps) {
            return Some(false);
        }
        let away = (c.y - near_at.1).atan2(c.x - near_at.0);
        let there = dist(c.x, c.y, k.goal.0, k.goal.1) < 24.0;
        if !off {
            // (they come: out of there)
            if k.arms.spot_t <= 0.0 || there || !k.arms.off {
                k.arms.off = true;
                k.arms.spot_t = 2.5;
                let hidden = self.cover_within(h, c, near_at, away, (200.0, 520.0)).filter(|p| dist(p.0, p.1, near_at.0, near_at.1) > near_far + 90.0);
                k.goal = hidden.unwrap_or_else(|| self.steps_back(h, c, away));
            }
            k.pace = fight::stalk::FLEES;
            return Some(false);
        }
        k.arms.off = false;
        if !ready {
            // (behind something until the rifle is ready)
            let shown = self.others_see((c.x, c.y), c.radius()) || d < 640.0 && self.shows_at((g.x, g.y), (c.x, c.y), c.radius());
            if !shown {
                k.pace = 0.0;
                return Some(true);
            }
            if k.arms.spot_t <= 0.0 || there {
                k.arms.spot_t = 2.5;
                k.goal = self.cover_within(h, c, (g.x, g.y), away, (30.0, 420.0)).unwrap_or_else(|| self.steps_back(h, c, away));
            }
            k.pace = fight::stalk::FLEES;
            return Some(false);
        }
        // to where it sees him from afar
        if k.arms.spot_t <= 0.0 || there {
            k.arms.spot_t = 3.0;
            let mut best = (f32::MIN, None);
            for _ in 0..30 {
                let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), h.rng.range(keeps.0 + 40.0, keeps.1));
                let p = (g.x + a.cos() * r, g.y + a.sin() * r);
                if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.3 || self.indoors(p.0, p.1) || self.muster.eyes.iter().any(|e| dist(e.0, e.1, p.0, p.1) < keeps.0) {
                    continue;
                }
                let open = self.view_share(p.0, p.1, g.x, g.y) > 0.0 && self.line_of_sight(p.0, p.1, g.x, g.y) && !self.view_blocked(p.0, p.1, g.x, g.y, 8.0);
                let v = -dist(p.0, p.1, c.x, c.y) + if open { 700.0 } else { 0.0 } + h.rng.range(0.0, 120.0);
                if v > best.0 {
                    best = (v, Some(p));
                }
            }
            if let Some(p) = best.1 {
                k.goal = p;
            }
        }
        k.pace = GETS_THERE;
        Some(false)
    }

    /// Round the men it knows of about its quarry, at a distance, always the same way as long as the ground lets it. False: it can't go on either way.
    pub(super) fn circles(&mut self, k: &mut Killer, c: &Creature, g: &Glimpse, keeps: (f32, f32)) -> bool {
        let men: Vec<(f32, f32)> = self.muster.eyes.iter().copied().filter(|e| dist(e.0, e.1, g.x, g.y) < TOGETHER).chain([(g.x, g.y)]).collect();
        let n = men.len() as f32;
        let mid = (men.iter().map(|m| m.0).sum::<f32>() / n, men.iter().map(|m| m.1).sum::<f32>() / n);
        let wide = men.iter().map(|m| dist(m.0, m.1, mid.0, mid.1)).fold(0.0, f32::max);
        let r = wide + keeps.0 + RING;
        let (now_r, at) = (dist(c.x, c.y, mid.0, mid.1), (c.y - mid.1).atan2(c.x - mid.0));
        if now_r > r + 500.0 {
            return false; // (it has to get there first)
        }
        if k.arms.side == 0.0 {
            k.arms.side = if k.id % 2 == 0 { 1.0 } else { -1.0 };
        }
        let step = AHEAD / now_r.max(150.0);
        let to = now_r + (r - now_r).clamp(-90.0, 90.0);
        let fits = |p: (f32, f32)| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 && !self.indoors(p.0, p.1) && !self.wall_between(c.x, c.y, p.0, p.1) && men.iter().all(|m| dist(m.0, m.1, p.0, p.1) > (keeps.0 * 0.8).min(now_r * 0.8));
        let next = [k.arms.side, -k.arms.side].into_iter().find_map(|side| {
            [0.0f32, 90.0, -70.0, 180.0, 270.0].into_iter().map(|e| { let (a, q) = (at + side * step, to + e); (mid.0 + a.cos() * q, mid.1 + a.sin() * q) }).find(|p| fits(*p)).map(|p| (side, p))
        });
        let Some((side, p)) = next else { return false };
        let follows = self.killer_ids.iter().filter(|&&id| id != k.id).filter_map(|id| self.get(*id)).filter(|o| dist(o.x, o.y, mid.0, mid.1) < r + 300.0).any(|o| (0.0..BEHIND_IT).contains(&(side * turn_between((o.y - mid.1).atan2(o.x - mid.0), at))));
        (k.arms.side, k.goal, k.pace) = (side, p, ROUND_PACE * if follows { 0.65 } else { 1.0 });
        k.arms.off = false;
        true
    }

    /// Away from them, over ground it can run on.
    fn steps_back(&self, h: &mut Hunt, c: &Creature, away: f32) -> (f32, f32) {
        let turn = h.rng.range(-0.5, 0.5);
        [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5].into_iter().map(|e| away + turn + e).map(|a| (c.x + a.cos() * 340.0, c.y + a.sin() * 340.0)).find(|p| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 && !self.indoors(p.0, p.1)).unwrap_or((c.x + away.cos() * 200.0, c.y + away.sin() * 200.0))
    }

    /// Before the hunters' step: a grenade where men stand close together, and out from among too many guns.
    pub(in crate::sim) fn pack_schemes(&mut self, q: &mut Squad, dt: f32) {
        if !q.pack.smart {
            return;
        }
        let now = self.time;
        let Some(mut h) = self.hunt.take() else { return };
        self.muster.ranged = q.pack.eyes.iter().filter(|e| e.marks.iter().find(|m| m.man == e.quarry).map_or(false, |a| e.marks.iter().filter(|m| m.man != e.quarry && now - m.at < 15.0 && dist(m.x, m.y, a.x, a.y) < TOGETHER).count() >= MANY)).map(|e| e.id).collect();
        // (one or two men by themselves: it hunts them as it does the one man of a mission)
        self.muster.alone = q.pack.eyes.iter().filter(|e| !alone_off() && !self.muster.ranged.contains(&e.id) && e.marks.iter().any(|m| m.man == e.quarry && now - m.at < STAYS_ON)).map(|e| e.id).collect();
        self.muster.word.clear();
        for e in &q.pack.eyes {
            let Some(c) = self.get(e.id) else { continue };
            // (the freshest word of any of them near enough, and of those the nearest)
            let word = q.pack.eyes.iter().flat_map(|o| &o.marks).filter(|m| now - m.at < REMEMBERS_PLACE && m.err < 90.0 && dist(m.x, m.y, c.x, c.y) < NEAR_ENOUGH && q.men.iter().any(|o| o.id == m.man && o.body.as_ref().map_or(false, |b| b.end.is_none()))).map(|m| ((now - m.at) * 25.0 + dist(m.x, m.y, c.x, c.y) * 0.3, m)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, m)) = word {
                self.muster.word.push((e.id, m.x, m.y, m.at));
            } else if now - q.began() < 10.0 && self.muster.fierce.contains(&e.id) {
                // (they were sent there, and know whom they will find)
                let man = q.men.iter().filter(|m| m.player.is_none()).filter_map(|m| self.get(m.id)).map(|m| (dist(m.x, m.y, c.x, c.y), m.x, m.y)).min_by(|a, b| a.0.total_cmp(&b.0));
                self.muster.word.extend(man.map(|m| (e.id, m.1, m.2, now)));
            }
        }
        // (they know where the men are: no searching for them then)
        for k in h.killers.iter_mut().filter(|k| matches!(k.plan, Plan::Search | Plan::Trail(..)) && now >= k.lull && k.arms.truce <= 0.0) {
            if self.muster.alone.contains(&k.id) || self.muster.rally.iter().any(|r| r.0 == k.id) && !self.muster.fierce.contains(&k.id) {
                continue;
            }
            if let Some(w) = self.muster.word.iter().find(|w| w.0 == k.id) {
                (k.plan, k.since, k.pause) = (Plan::Fight, 0.0, 0.0);
                k.seen = Some(Glimpse { x: w.1, y: w.2, vx: 0.0, vy: 0.0, aim: 0.0, at: w.3, open: false, weak: false });
            }
        }
        self.muster.guns.clear();
        for e in &q.pack.eyes {
            let Some(c) = self.get(e.id).copied() else { continue };
            let on_it = e.marks.iter().filter(|m| m.seen.map_or(false, |g| now - g.at < 1.5) || m.man == e.quarry).filter_map(|m| q.men.iter().find(|o| o.id == m.man)).filter_map(|o| o.body.as_ref()).filter(|s| s.gun().is_some() && s.reload_t <= 0.0 && s.bandage_t <= 0.0 && !s.kit.asleep);
            let near = on_it.map(|s| (dist(s.x, s.y, c.x, c.y), s)).filter(|(d, s)| *d < 720.0 && turn_between((c.y - s.y).atan2(c.x - s.x), s.aim).abs() < 0.2).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, s)) = near {
                self.muster.guns.push((e.id, s.x, s.y));
            }
        }
        for n in 0..h.killers.len() {
            if self.muster.alone.contains(&h.killers[n].id) {
                // (it fights as ever, to its last charge)
                continue;
            }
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
                let e = q.pack.eyes.iter_mut().find(|e| e.id == k.id).unwrap();
                if k.arms.stalk.is_some() || near.len() < 2 && k.seen.map_or(true, |g| now - g.at > 1.0) {
                    (e.shown, e.had, e.hit) = (0.0, c.health, false);
                } else {
                    e.shown += dt;
                }
                let several = near.iter().filter(|m| m.man != e.quarry).count() >= 1;
                let busy = k.arms.beam.is_some() || k.arms.gathers.is_some() || k.arms.frenzy > 0.0;
                let enough = e.hit || e.shown > if self.keeps_off(k.id) { FAR_SORTIE } else { SORTIE } || e.had - c.health > SORTIE_COSTS || guns >= TOO_MANY && k.arms.smart > HAD_ENOUGH;
                let done = c.health < VIGOUR * if self.muster.fierce.contains(&k.id) { FIERCE_LEAVES } else { LEAVES_AT };
                // (from range it sees to that itself)
                let enough = enough && !self.muster.ranged.contains(&k.id);
                if several && k.arms.stalk.is_none() && (done && k.arms.frenzy <= 0.0 || enough && !busy) {
                    if let Some(g) = k.seen {
                        // (out of the sight of all of them)
                        self.muster.eyes = near.iter().filter(|m| m.man != e.quarry).map(|m| (m.x, m.y)).collect();
                        if done {
                            q.pack.retreats += 1;
                            if self.keeps_off(k.id) { self.steals_away(&mut h, &mut k, &c) } else { self.leaves(&mut h, &mut k, &c) }
                        } else {
                            q.pack.sorties += 1;
                            // (and next somebody else)
                            e.weigh_t = 0.0;
                            self.vanishes(&mut h, &mut k, &c, &g);
                        }
                        self.muster.eyes.clear();
                        (e.shown, e.had, e.hit) = (0.0, c.health, false);
                    }
                }
            }
            h.killers[n] = k;
        }
        self.hunt = Some(h);
    }
}
