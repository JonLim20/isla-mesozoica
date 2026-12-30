// A dozen commandos (Jon, 30 Dec 2026, for the Poacher's Tale: the Company's men at the portal, one hunter killer that comes upon them there
// and four that come from the far sides of the island). Test battles only: `--spy-test battle`. The Poacher isn't in it: he is far off by then.
//
// Each man is the commando of the testing room (commando.rs): a whole `Spy` moved by `move_spy`, with Jon's habits and aim. They take the
// world's one place for a man in turn. `Squad::smart` off: each fights as if he were alone. On, they fight as a squad:
//   - they call out where they see one, and those within earshot of the call come;
//   - nobody fires with a friend in the line of it, and nobody fans the revolver among friends;
//   - they stand apart from each other, on different sides of it; the one it goes for gives ground, the others stand still and shoot;
//   - they bandage while it is busy with somebody else;
//   - when it is gone they go on looking for the Poacher in teams.
// A child of commando.rs. The numbers are mine.
use super::*;
use killer::pack::Pack;

/// What the rest of the game must know of a battle. Empty in the game itself.
#[derive(Clone, Default)]
pub struct Muster {
    pub ids: Vec<u32>,
    /// Which hunter is after whom.
    pub after: Vec<(u32, u32)>,
    /// Hits on hunters: which, by whom, from where, for how much.
    pub shots: Vec<(u32, u32, f32, f32, f32)>,
    /// Where the others are that the hunter whose turn it is should hide from.
    pub eyes: Vec<(f32, f32)>,
    /// How often one man hit another.
    pub friendly: u32,
    /// The hunters hunt as a pack: they don't keep away from each other. And where some of them are to go for now.
    pub packs: bool,
    pub rally: Vec<(u32, (f32, f32))>,
    /// The big carnivores drawn in by the shooting.
    pub beasts: Vec<u32>,
}

/// What a battle is made of. The dinosaurs are a T. rex and a Carnotaurus, some way off; `late`: hunters from the far sides of the island.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Setup {
    pub men: usize,
    pub late: usize,
    pub beasts: bool,
    pub team: usize,
    /// Whether the men, and the hunters, fight as many against many (else each as if alone, as in the game itself).
    pub smart: (bool, bool),
}

impl Default for Setup {
    fn default() -> Setup {
        Setup { men: 12, late: 4, beasts: true, team: 3, smart: (true, true) }
    }
}

#[derive(Clone)]
pub struct Man {
    pub id: u32,
    pub body: Option<Box<Spy>>,
    pub team: usize,
    mind: Mind,
}

#[derive(Clone)]
pub struct Squad {
    pub men: Vec<Man>,
    pub pack: Pack,
    pub smart: bool,
    /// What is the island's and no man's own (doors, things lying about, smoke) waits here between their turns.
    common: Box<Spy>,
    /// Sightings called out: which, where, when.
    calls: Vec<(u32, f32, f32, f32)>,
    /// Where each team is looking for the Poacher, since when, and how far out they have got.
    goals: Vec<((f32, f32), f32)>,
    from: (f32, f32),
    began: f32,
    rng: Rng,
    pub setup: Setup,
    /// What has happened, and when, for the screen; and who was alive when it was last told.
    pub told: Vec<(f32, String)>,
    known: (Vec<u32>, Vec<u32>, Vec<u32>),
    /// Somebody looks on: what the men and the hunters let be heard, with its place.
    pub heard: Option<Vec<Cue>>,
}

/// How near an animal must be to a man for him to shoot at it before it has gone for anybody.
const TOO_NEAR: f32 = 380.0;

/// How far a call brings the others; how long one goes on after a hunter that is gone.
const COMES: f32 = 1100.0;
const GIVES_UP: f32 = 22.0;
/// How far they stand from it, the one it is after and the others; how far from each other.
const STANDS: (f32, f32) = (280.0, 185.0);
const ELBOW: f32 = 85.0;
/// How wide a friend in the way is: this, and so much more for each step of distance.
const LANE: (f32, f32) = (13.0, 0.06);
const FAN_LANE: f32 = 0.5;
/// How often he sees through the pulse in time, as Jon does now and then; and how often he rolls out of a bite.
const SEES_IT_COMING: f32 = 0.6;
const ROLLS_OUT: f32 = 0.35;
/// How fast the search goes outwards, and how long a team keeps to one place to look at.
const OUTWARDS: f32 = 9.0;
const A_PLACE: f32 = 80.0;

impl Squad {
    pub fn began(&self) -> f32 {
        self.began
    }

    /// The smoke that hangs over the battle.
    pub fn smoke(&self) -> &[kit::Cloud] {
        &self.common.kit.clouds
    }

    /// Those still on their feet.
    pub fn living(&self, w: &World) -> Vec<usize> {
        (0..self.men.len()).filter(|&i| self.men[i].body.as_ref().map_or(false, |s| s.end.is_none()) && w.get(self.men[i].id).map_or(false, |c| c.alive)).collect()
    }
}

fn hand_over(a: &mut Spy, b: &mut Spy) {
    std::mem::swap(&mut a.ammo, &mut b.ammo);
    std::mem::swap(&mut a.kit.loot, &mut b.kit.loot);
    std::mem::swap(&mut a.kit.doors, &mut b.kit.doors);
    std::mem::swap(&mut a.kit.before, &mut b.kit.before);
    std::mem::swap(&mut a.kit.clouds, &mut b.kit.clouds);
}

/// How far each of a man's own sounds carries; None for those that are only for the player's ear.
fn carries(name: &str) -> Option<f32> {
    match name {
        n if n == GUNS[0].fire || n == GUNS[1].fire => Some(3000.0),
        n if n.starts_with("spy_step") => Some(320.0),
        "revolver_open" | "revolver_close" | "rifle_reload" | "weapon_switch" | "gun_empty" | "bandage" | "bow_fire" | "spy_dodge" => Some(420.0),
        "spy_hurt" | "spy_death" => Some(700.0),
        _ => None,
    }
}

impl World {
    /// Man `i` takes the world's place for a man, and leaves it again.
    pub(in crate::sim) fn man_in(&mut self, q: &mut Squad, i: usize) {
        let mut s = q.men[i].body.take().unwrap();
        hand_over(&mut q.common, &mut s);
        self.spy = Some(s);
    }

    pub(in crate::sim) fn man_out(&mut self, q: &mut Squad, i: usize) {
        let mut s = self.spy.take().unwrap();
        hand_over(&mut q.common, &mut s);
        for c in s.cues.drain(..) {
            let Some(all) = q.heard.as_mut().filter(|l| l.len() < 200) else { continue };
            if let Some(reach) = c.at.map(|_| 0.0).or(carries(c.name)) {
                all.push(Cue { at: c.at.or(Some((s.x, s.y, reach))), ..c });
            }
        }
        s.notes.clear();
        q.men[i].body = Some(s);
    }

    /// A dinosaur's part of a step in a battle: the man it is after, or else the nearest, is the man of the world for it.
    pub(in crate::sim) fn beast_acts(&mut self, n: usize, dt: f32) {
        let c = self.creatures[n];
        if !c.alive || self.is_killer(c.id) || self.is_a_man(c.id) {
            return;
        }
        let Some(mut q) = self.squad.take() else { return };
        let living = q.living(self);
        let after = [c.target_id, c.irate_at, c.committed_to];
        let far = |i: usize| self.get(q.men[i].id).map_or(f32::MAX, |m| dist(m.x, m.y, c.x, c.y));
        let man = living.iter().copied().find(|&i| after.contains(&Some(q.men[i].id))).or(living.iter().copied().min_by(|&a, &b| far(a).total_cmp(&far(b))));
        if let Some(i) = man {
            self.man_in(&mut q, i);
        }
        self.update_creature(n, dt);
        if let Some(i) = man {
            self.man_out(&mut q, i);
        }
        self.squad = Some(q);
    }

    /// The dinosaurs a man has to reckon with: those that have gone for one of them, and those that have come too near.
    pub(super) fn threats(&self, x: f32, y: f32) -> Vec<u32> {
        let a_man = |id: Option<u32>| id.map_or(false, |id| self.muster.ids.contains(&id));
        self.muster.beasts.iter().copied().filter(|&id| self.get(id).map_or(false, |c| c.alive && (dist(c.x, c.y, x, y) < TOO_NEAR || (a_man(c.target_id) || a_man(c.irate_at)) && dist(c.x, c.y, x, y) < COMES))).collect()
    }

    /// Who has died since the last step.
    pub(in crate::sim) fn battle_tells(&mut self, q: &mut Squad) {
        let t = self.time - q.began;
        for i in 0..q.men.len() {
            let id = q.men[i].id;
            if let Some(s) = q.men[i].body.as_ref().filter(|s| s.end.is_some() && !q.known.0.contains(&id)) {
                let how = s.fate.clone();
                q.known.0.push(id);
                q.told.push((t, format!("Commando {}: {}", i + 1, how.replace("Killed by", "killed by"))));
            }
        }
        for &id in &q.known.1.clone() {
            if self.get(id).map_or(true, |c| !c.alive) {
                q.known.1.retain(|&k| k != id);
                q.told.push((t, format!("A hunter killer is dead ({} left)", self.killer_ids.iter().filter(|&&k| self.get(k).map_or(false, |c| c.alive)).count())));
            }
        }
        for &id in &q.known.2.clone() {
            if self.get(id).map_or(true, |c| !c.alive) {
                q.known.2.retain(|&k| k != id);
                q.told.push((t, format!("The {} is dead", if self.muster.beasts.first() == Some(&id) { "T. rex" } else { "Carnotaurus" })));
            }
        }
    }

    /// Whether it is on its way to where it heard something that promises food.
    pub fn comes_to_guns(&self, c: &Creature) -> bool {
        c.heed == Heed::Meal
    }

    /// Where a battle is hottest, for somebody looking on: the hunter nearest to the man it is after, or an animal among the men, or the men.
    pub fn battle_heart(&self) -> Option<(f32, f32)> {
        let q = self.squad.as_ref()?;
        let men: Vec<(f32, f32)> = q.living(self).iter().filter_map(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)).collect();
        let near = |p: (f32, f32)| men.iter().map(|m| (dist(m.0, m.1, p.0, p.1), *m)).min_by(|a, b| a.0.total_cmp(&b.0));
        let foes = self.killer_ids.iter().chain(&self.muster.beasts).filter_map(|&id| self.get(id)).filter(|c| c.alive).filter_map(|c| near((c.x, c.y)).map(|(d, m)| (d, (c.x, c.y), m)));
        match foes.min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((d, a, b)) if d < 700.0 => Some(((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)),
            // (the first of them still alive, so that it doesn't swim about between the teams)
            Some((_, a, _)) => men.first().copied().or(Some(a)),
            None => men.first().copied(),
        }
    }

    /// The battle is over, or left: nothing of it stays.
    pub fn end_battle(&mut self) {
        if self.squad.take().is_some() {
            self.killers_leave();
            let ids = std::mem::take(&mut self.muster.ids);
            self.creatures.retain(|c| !ids.contains(&c.id));
            self.rebuild_index();
        }
        self.muster = Muster::default();
    }

    /// The men's part of a step.
    pub(in crate::sim) fn squad_acts(&mut self, q: &mut Squad, dt: f32) {
        let living = q.living(self);
        let now = self.time;
        q.calls.retain(|c| now - c.3 < 3.0);
        let mut first = true;
        for &i in &living {
            // (shot by a friend a moment ago)
            if self.get(q.men[i].id).map_or(true, |c| !c.alive) {
                continue;
            }
            let friends: Vec<(f32, f32)> = living.iter().filter(|&&j| j != i).filter_map(|&j| self.get(q.men[j].id)).filter(|c| c.alive).map(|c| (c.x, c.y)).collect();
            self.man_in(q, i);
            let mut m = q.men[i].mind.clone();
            let o = if q.smart { self.fights_in_squad(q, i, &mut m, &friends, dt) } else { self.fights_like_jon(&mut m, None, dt) };
            if let Some(f) = m.foes.iter().find(|f| f.since.is_some()).filter(|_| q.smart) {
                q.calls.retain(|c| c.0 != f.id);
                q.calls.push((f.id, f.x, f.y, now));
            }
            q.men[i].mind = m;
            self.move_spy(&o, dt);
            let s = self.spy.as_mut().unwrap();
            // (smoke ages once a step)
            if !std::mem::take(&mut first) {
                s.kit.clouds.iter_mut().for_each(|c| c.age = (c.age - dt).max(0.0));
            }
            s.slain.clear();
            s.struck.clear();
            // (what he has stunned is stunned for all of them)
            for d in s.dazed.iter() {
                if self.stunned.iter().all(|z| z.0 != d.0) {
                    self.stunned.push(*d);
                }
            }
            let id = s.id;
            self.man_out(q, i);
            self.pack_notes_noise(q, id);
        }
        self.pack_schemes(q);
    }

    /// The dead are taken off the island as the player is.
    pub(super) fn bury_men(&mut self) {
        let Some(mut q) = self.squad.take() else { return };
        for i in 0..q.men.len() {
            let id = q.men[i].id;
            let dead = self.index.get(&id).map(|&j| self.creatures[j]).filter(|c| !c.alive);
            if let Some(c) = dead.filter(|_| q.men[i].body.as_ref().map_or(false, |s| s.end.is_none())) {
                self.man_in(&mut q, i);
                self.bury_spy();
                if let Some(s) = self.spy.as_mut().filter(|_| !c.cause.is_empty()) {
                    s.fate = c.cause.into();
                }
                self.man_out(&mut q, i);
            }
        }
        self.squad = Some(q);
    }

    // ---------------------------------------------------------------- his mind, among the others

    fn fights_in_squad(&self, q: &mut Squad, i: usize, m: &mut Mind, friends: &[(f32, f32)], dt: f32) -> Orders {
        let mut rng = m.rng.clone();
        m.t += dt;
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        m.radio = Some(q.calls.iter().filter(|c| dist(c.1, c.2, x, y) < COMES).map(|c| (c.0, c.1, c.2, self.time - c.3)).collect());
        self.commando_looks(m, &mut rng, None, dt);
        let known = m.foes.iter().any(|f| m.t - f.at < GIVES_UP);
        let o = if known { self.squad_wants(m, &mut rng, friends, dt) } else { self.squad_seeks(q, i, m, &mut rng, dt) };
        m.rng = rng;
        o
    }

    /// Whether a friend is within the line of a shot in direction `a`; and on which side of it he is.
    fn friend_in_way(&self, at: (f32, f32), a: f32, friends: &[(f32, f32)], reach: f32, fans: bool) -> Option<f32> {
        friends.iter().find_map(|p| {
            let (dx, dy) = (p.0 - at.0, p.1 - at.1);
            let (along, off) = (dx * a.cos() + dy * a.sin(), dy * a.cos() - dx * a.sin());
            let wide = if fans { along.max(20.0) * FAN_LANE } else { LANE.0 + along * LANE.1 };
            (along > -10.0 && along < reach && off.abs() < wide).then_some(off)
        })
    }

    fn squad_wants(&self, m: &mut Mind, rng: &mut Rng, friends: &[(f32, f32)], dt: f32) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let (x, y, me) = (s.x, s.y, s.id);
        let (burst, shot_at) = (m.burst, m.shot_at);
        let mut o = self.commando_wants(m, rng, dt);
        let Some(f) = m.foes.iter().find(|f| f.id == m.after).copied() else { return o };
        let (d, to) = (dist(f.x, f.y, x, y), (f.y - y).atan2(f.x - x));
        let near = friends.iter().filter(|p| dist(p.0, p.1, x, y) < 320.0).count();
        if m.t - f.at >= FOLLOWS {
            // (after one that has gone he doesn't go alone)
            if near == 0 && m.t - f.at > 2.0 {
                if let Some(p) = friends.iter().copied().filter(|p| dist(p.0, p.1, x, y) < COMES).min_by(|a, b| dist(a.0, a.1, x, y).total_cmp(&dist(b.0, b.1, x, y))) {
                    let next = self.commando_way(m, rng, (x, y), p, dt);
                    let a = (next.1 - y).atan2(next.0 - x);
                    (o.go, o.crouch) = ((a.cos(), a.sin()), s.stance == Stance::Crouched);
                }
            }
            if near > 0 && s.bleeding > 0.0 && s.bandages > 0 && s.bandage_t <= 0.0 && s.reload_t <= 0.0 {
                (o.bandage, o.reload, o.tool) = (true, false, None);
            }
            return o;
        }
        let Some(c) = self.get(f.id).copied() else { return o };
        // (as he sees it: it comes at him, or its rifle glows and points his way)
        let bearing = (y - c.y).atan2(x - c.x);
        let beam = self.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == f.id)).and_then(|k| k.arms.beam).filter(|b| turn_between(b.a, bearing).abs() < 0.12);
        let comes = c.speed_now > 60.0 && turn_between(c.vy.atan2(c.vx), bearing).abs() < 0.5;
        let on_me = beam.is_some() || comes && d < 330.0 || d < 90.0;
        // no shot through a friend
        let fans = s.fanning || s.fan_t > 0.0 || o.aim && s.tool == Tool::Revolver;
        if !m.opened && m.opens && self.friend_in_way((x, y), to, friends, 270.0, true).is_some() && d < m.fans * 1.3 {
            m.opened = true;
        }
        let way = self.friend_in_way((x, y), m.aim, friends, 640.0, fans);
        if way.is_some() && (o.fire || o.aim) {
            (o.fire, o.aim) = (false, false);
            (m.burst, m.shot_at) = (burst, shot_at);
        }
        // his wounds, while it is busy elsewhere
        if !on_me && d > 150.0 && near > 1 && s.bandages > 0 && s.bandage_t <= 0.0 && s.reload_t <= 0.0 && (s.bleeding > 0.0 && s.health < 80.0) || !on_me && d > 110.0 && s.bandages > 0 && s.bandage_t <= 0.0 && s.reload_t <= 0.0 && s.bleeding > 0.0 && s.health < 40.0 {
            (o.bandage, o.fire, o.aim, o.reload, o.tool) = (true, false, false, false, None);
        }
        // out of the pulse, once it is set, and out of a bite
        if let Some(b) = beam {
            let n = self.hunt.as_ref().map_or(0, |h| h.tally.pulses);
            if m.dares.0 != f.id ^ (n << 8) {
                m.dares = (f.id ^ (n << 8), rng.chance(SEES_IT_COMING));
            }
            if m.dares.1 && b.t > killer::fight::LOCKED + 0.1 {
                let side = if turn_between(b.a, bearing) > 0.0 { -1.0 } else { 1.0 };
                let a = bearing + side * std::f32::consts::FRAC_PI_2;
                (o.go, o.sprint, o.aim, o.dodge) = ((a.cos(), a.sin()), false, false, b.t > 1.25);
                return o;
            }
        }
        if s.strikes.iter().any(|q| q.1 < dt * 1.5) && rng.chance(ROLLS_OUT) {
            o.dodge = true;
        }
        if !m.opened && m.opens && !on_me {
            return o;
        }
        // where he stands: on his own side of it, apart from the others, out of their way
        let wants = if on_me { STANDS.0 } else { STANDS.1 };
        let (mut vx, mut vy) = (0.0f32, 0.0f32);
        let push = if d > wants + 45.0 { 1.0 } else if d < wants - 35.0 { -1.0 } else { 0.0 };
        (vx, vy) = (vx + to.cos() * push, vy + to.sin() * push);
        for p in friends {
            let e = dist(p.0, p.1, x, y);
            if e < ELBOW {
                let k = 1.3 * (1.0 - e / ELBOW);
                (vx, vy) = (vx + (x - p.0) / e.max(1.0) * k, vy + (y - p.1) / e.max(1.0) * k);
            }
        }
        if let Some(off) = way {
            let a = m.aim - off.signum() * std::f32::consts::FRAC_PI_2;
            (vx, vy) = (vx + a.cos() * 1.2, vy + a.sin() * 1.2);
        }
        if on_me {
            let a = to + if me % 2 == 0 { 1.0 } else { -1.0 } * std::f32::consts::FRAC_PI_2;
            (vx, vy) = (vx + a.cos() * 0.6, vy + a.sin() * 0.6);
        }
        let go = vx.hypot(vy) > 0.35;
        o.go = (0.0, 0.0);
        o.sprint &= f.runs && push > 0.0;
        if go {
            let a = vy.atan2(vx);
            let free = [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].into_iter().map(|e| a + e).find(|a| self.walks_clear((x, y), (x + a.cos() * 32.0, y + a.sin() * 32.0)));
            o.go = free.map_or((0.0, 0.0), |a| (a.cos(), a.sin()));
        }
        let low = !go && !on_me && d > 120.0;
        o.crouch = low != (s.stance == Stance::Crouched) && s.up_t <= 0.0;
        o
    }

    /// Nothing to fight: on after the Poacher, with his team.
    fn squad_seeks(&self, q: &mut Squad, i: usize, m: &mut Mind, rng: &mut Rng, dt: f32) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let (x, y, now) = (s.x, s.y, self.time);
        let mut o = Orders::default();
        // (the last of his team joins whoever is nearest)
        let others: Vec<(usize, f32)> = (0..q.men.len()).filter(|&j| j != i && q.men[j].body.as_ref().map_or(false, |s| s.end.is_none())).filter_map(|j| self.get(q.men[j].id).map(|c| (q.men[j].team, dist(c.x, c.y, x, y)))).collect();
        if others.iter().all(|o| o.0 != q.men[i].team) {
            if let Some(o) = others.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
                q.men[i].team = o.0;
            }
        }
        let team = q.men[i].team;
        // (the first of them still alive leads)
        let mates: Vec<usize> = (0..q.men.len()).filter(|&j| q.men[j].team == team && (j == i || q.men[j].body.as_ref().map_or(false, |s| s.end.is_none()))).collect();
        let leads = mates[0] == i;
        let ((gx, gy), since) = q.goals[team];
        if leads && (dist(gx, gy, x, y) < 60.0 || now - since > A_PLACE) {
            let far = 350.0 + OUTWARDS * (now - q.began).max(0.0);
            let n = q.goals.len() as f32;
            let a0 = (team as f32 + 0.5) / n * std::f32::consts::TAU;
            let spot = (0..40).map(|_| { let (a, r) = (a0 + q.rng.range(-2.6, 2.6) / n.min(4.0), far.min(6000.0) * q.rng.range(0.6, 1.0)); (q.from.0 + a.cos() * r, q.from.1 + a.sin() * r) }).filter(|p| self.roomy(p.0, p.1, 14.0)).min_by(|a, b| (dist(a.0, a.1, x, y) - 500.0).abs().total_cmp(&(dist(b.0, b.1, x, y) - 500.0).abs()));
            q.goals[team] = (spot.unwrap_or(q.from), now);
        }
        let goal = if leads {
            q.goals[team].0
        } else {
            // (behind the leader, to either side)
            let at = self.get(q.men[mates[0]].id).map_or(q.goals[team].0, |c| (c.x, c.y));
            let k = mates.iter().position(|&j| j == i).unwrap_or(1) as f32;
            let a = (at.1 - gy).atan2(at.0 - gx) + if k as u32 % 2 == 0 { 0.8 } else { -0.8 };
            let r = 75.0 * ((k + 1.0) / 2.0).floor();
            (at.0 + a.cos() * r, at.1 + a.sin() * r)
        };
        let d = dist(goal.0, goal.1, x, y);
        if s.bleeding > 0.0 && s.bandages > 0 && s.bandage_t <= 0.0 || s.health < 70.0 && s.bandages > 0 && s.bandage_t <= 0.0 && s.healing <= 0.0 {
            o.bandage = true;
        } else if s.reload_t <= 0.0 && s.bandage_t <= 0.0 {
            if s.loaded[0] < GUNS[0].holds && s.spare[0] > 0 {
                if s.tool == Tool::Revolver { o.reload = true } else { o.tool = Some(Tool::Revolver) }
            } else if s.loaded[1] < 20 && s.spare[1] > 0 {
                if s.tool == Tool::Rifle { o.reload = true } else { o.tool = Some(Tool::Rifle) }
            }
        }
        if m.opened && s.loaded[0] == GUNS[0].holds {
            let mut r = rng.clone();
            m.readies(&mut r);
            *rng = r;
        }
        let mut a = m.aim;
        if d > if leads { 40.0 } else { 22.0 } {
            let next = self.commando_way(m, rng, (x, y), goal, dt);
            a = (next.1 - y).atan2(next.0 - x);
            o.go = (a.cos(), a.sin());
        }
        o.sprint = !leads && d > 160.0 && s.stamina > 4.0 && !s.winded && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        o.crouch = s.stance == Stance::Crouched;
        // (the last of them looks behind)
        let back = if !leads && mates.last() == Some(&i) { std::f32::consts::PI } else { 0.0 };
        let see = a + back + (m.t * 0.9 + i as f32).sin() * 0.6;
        m.aim += turn_between(see, m.aim) * (1.0 - (-dt * 6.0f32).exp());
        o.look = Some((x + m.aim.cos() * 100.0, y + m.aim.sin() * 100.0));
        m.door_t -= dt;
        if m.door_t <= 0.0 && s.kit.job.is_none() {
            m.door_t = 0.6;
            o.interact = self.spy_prompt().map_or(false, |p| p.starts_with("[E] Open the door") || p.starts_with("Made fast"));
        }
        o
    }

    // ---------------------------------------------------------------- the battle

    /// Clears the island and sets the battle up at the broken portal: `men` commandos about it, one hunter just off, the rest far away.
    pub fn open_battle(&mut self, setup: Setup, dice: u64) -> bool {
        let Setup { men, team, .. } = setup;
        let hunters = 1 + setup.late;
        let Some(p) = self.nav.as_ref().and_then(|n| n.ruins.portal) else { return false };
        self.end_battle();
        self.killers_leave();
        self.commando = None;
        self.decoy = None;
        self.spy = None;
        if !self.land_spy() {
            return false;
        }
        let him = self.spy.as_ref().unwrap().id;
        self.creatures.clear();
        self.groups.clear();
        self.carcasses.clear();
        self.nests.clear();
        self.effects.clear();
        self.blood.clear();
        self.stunned.clear();
        self.immigration = false;
        self.weather = Weather::Mild;
        self.rng = Rng::new(dice * 977 + 3);
        self.rebuild_index();
        let mut rng = Rng::new(dice * 131 + 7);
        let mut spots: Vec<(f32, f32)> = Vec::new();
        for _ in 0..4000 {
            let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.range(60.0, 170.0));
            let at = (p.x + a.cos() * r, p.y + a.sin() * r);
            if spots.len() < men && self.roomy(at.0, at.1, 10.0) && spots.iter().all(|q| dist(q.0, q.1, at.0, at.1) > 26.0) {
                spots.push(at);
            }
        }
        // (they all look the same way: after the Poacher)
        let gone = rng.range(0.0, std::f32::consts::TAU);
        let me = self.spy.take().unwrap();
        let mut squad = Vec::new();
        for (n, &at) in spots.iter().enumerate() {
            let mut c = self.new_creature(DRYO, at.0, at.1, 0.875, true, false);
            c.age = c.def().growth_s() * 1.2;
            c.breed_cd = f32::MAX;
            c.stats = [5.0, 5.0, 5.0, 5.0, 1.0, 5.0];
            c.temper = [5.0; 3];
            c.health = HEALTH;
            let id = c.id;
            self.creatures.push(c);
            self.names.insert(id, format!("Commando {}", n + 1));
            self.muster.ids.push(id);
            let mut mind = Mind::new(id as u64 * 7919 ^ dice, &[]);
            mind.aim = gone + rng.range(-0.7, 0.7);
            squad.push(Man { id, body: Some(me.copy_of_him(id, at, mind.aim)), team: n / team.max(1), mind });
        }
        self.names.remove(&him);
        self.rebuild_index();
        self.room_clock(false);
        self.stock_larder((p.x, p.y));
        let now = self.time;
        for i in 0..squad.len() {
            self.spy = squad[i].body.take();
            self.room_refill();
            squad[i].body = self.spy.take();
        }
        let mut common = me;
        for k in [&mut common] {
            k.kit.clouds.clear();
        }
        // the first comes from where they don't look
        let near = (0..300).map(|_| { let (a, r) = (gone + std::f32::consts::PI + rng.range(-1.3, 1.3), rng.range(330.0, 430.0)); (p.x + a.cos() * r, p.y + a.sin() * r) }).find(|q| self.roomy(q.0, q.1, 16.0));
        let Some(first) = near else { return false };
        self.spy = squad[0].body.take();
        self.begin_hunt();
        squad[0].body = self.spy.take();
        self.pack_lands(hunters, (p.x, p.y), first, dice * 7 + 1);
        if setup.beasts {
            // (a T. rex and a Carnotaurus, within earshot of the guns but out of sight; neither starving nor full)
            for sp in [TREX, CARN] {
                let at = (0..400).map(|_| { let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.range(750.0, 1150.0)); (p.x + a.cos() * r, p.y + a.sin() * r) }).find(|q| self.roomy(q.0, q.1, 30.0));
                if let Some(at) = at {
                    let id = self.spawn(sp, at.0, at.1, 1.0, rng.chance(0.5), None);
                    let c = self.creatures.last_mut().unwrap();
                    c.hunger = 55.0;
                    c.health = c.max_health();
                    self.muster.beasts.push(id);
                }
            }
            // (no meat close to them, or they would stay with it whatever they heard)
            let theirs: Vec<(f32, f32)> = self.muster.beasts.iter().filter_map(|&id| self.get(id)).map(|c| (c.x, c.y)).collect();
            let near = |x: f32, y: f32| theirs.iter().any(|b| dist(b.0, b.1, x, y) < 900.0);
            self.carcasses.retain(|k| !near(k.x, k.y));
            let keep: Vec<u32> = self.muster.ids.iter().chain(&self.muster.beasts).chain(&self.killer_ids).copied().collect();
            self.creatures.retain(|c| keep.contains(&c.id) || !near(c.x, c.y));
            self.rebuild_index();
        }
        let known = (Vec::new(), self.killer_ids.clone(), self.muster.beasts.clone());
        let teams = squad.last().map_or(1, |m| m.team + 1);
        self.squad = Some(Box::new(Squad { men: squad, pack: { let mut k = Pack::default(); k.smart = setup.smart.1; k }, smart: setup.smart.0, setup, told: Vec::new(), known, heard: None, common, calls: Vec::new(), goals: vec![((p.x, p.y), -1e9); teams], from: (p.x, p.y), began: now, rng }));
        self.muster.friendly = 0;
        self.muster.packs = setup.smart.1;
        true
    }
}

fn told<T: std::str::FromStr>(name: &str, or: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// `--spy-test battle`: ISLA_MEN commandos (12) against ISLA_HUNTERS (1; the rest come from afar), ISLA_TRIES battles of ISLA_SECS seconds at most,
/// ISLA_SMART=none|men|hunters|both (which side fights as a team), teams of ISLA_TEAM (3), ISLA_FROM the first number for the dice. ISLA_SHOW=1 tells it
/// as it goes. One line a battle, and a summary.
pub fn main(seed: u32) {
    const STEP: f32 = 1.0 / 60.0;
    let (men, hunters, tries, team, from) = (told("ISLA_MEN", 12usize), told("ISLA_HUNTERS", 1usize), told("ISLA_TRIES", 12u32), told("ISLA_TEAM", 3usize), told("ISLA_FROM", 1u32));
    let secs: f32 = told("ISLA_SECS", if hunters > 1 { 900.0 } else { 300.0 });
    let smart = std::env::var("ISLA_SMART").unwrap_or("both".into());
    let beasts = told("ISLA_BEASTS", 0u32) == 1;
    let show = std::env::var("ISLA_SHOW").is_ok();
    let base = World::new(seed);
    let all = std::time::Instant::now();
    for n in from..from + tries {
        let mut w = base.clone();
        let setup = Setup { men, late: hunters - 1, beasts, team, smart: (smart == "men" || smart == "both", smart == "hunters" || smart == "both") };
        if !w.open_battle(setup, n as u64) {
            println!("no battle on island {seed}");
            return;
        }
        let first = w.killer_ids[0];
        let t0 = w.time;
        let (mut t, mut first_dead, mut men_then, mut quiet, mut slow) = (0.0f32, None::<f32>, 0usize, 0.0f32, 0.0f32);
        let mut deaths: Vec<(f32, String)> = Vec::new();
        let mut fell: Vec<f32> = Vec::new();
        let mut last = (men, hunters);
        while t < secs {
            let clock = std::time::Instant::now();
            w.weather = Weather::Mild;
            w.step(STEP);
            slow = slow.max(clock.elapsed().as_secs_f32() * 1000.0);
            t = w.time - t0;
            let q = w.squad.as_ref().unwrap();
            let alive = q.living(&w).len();
            let left = w.killer_ids.len();
            if (alive, left) != last {
                for m in &q.men {
                    let s = m.body.as_ref().unwrap();
                    if s.end.is_some() && !deaths.iter().any(|d| d.1.starts_with(&format!("#{} ", m.id))) {
                        deaths.push((t, format!("#{} {}", m.id, s.fate)));
                    }
                }
                for _ in left..last.1 {
                    fell.push(t);
                }
                if show {
                    println!("  {t:.0} s: {alive} men, {left} hunters");
                }
                last = (alive, left);
            }
            if first_dead.is_none() && w.get(first).is_none() {
                first_dead = Some(t);
                men_then = alive;
            }
            if show && (t / STEP) as u32 % 300 == 0 {
                let q = w.squad.as_ref().unwrap();
                for k in &w.hunt.as_ref().unwrap().killers {
                    let c = w.get(k.id).unwrap();
                    println!("  {t:.0} hunter {} ({:.0},{:.0}) hp {:.0} {:?} after {:?} sees {} stalk {:?} pause {:.0} lull {:.0} pace {:.0} goal {:.0} off, waits {:?} rally {:?} hunger {:.0} truce {:.0}", k.id, c.x, c.y, c.health, k.plan, q.pack.quarry(k.id), k.sees, k.arms.stalk.map(|s| s.way), k.pause, k.lull - w.time, k.pace, dist(c.x, c.y, k.goal.0, k.goal.1), k.wits.waits, w.muster.rally.iter().find(|r| r.0 == k.id).map(|r| dist(r.1 .0, r.1 .1, c.x, c.y) as i32), k.hunger, k.arms.truce);
                }
                let line: Vec<String> = q.men.iter().map(|m| { let s = m.body.as_ref().unwrap(); if s.end.is_some() { "-".into() } else { format!("{:.0}{}", s.health, if m.mind.foes.iter().any(|f| f.since.is_some()) { "*" } else { "" }) } }).collect();
                println!("     men {}", line.join(" "));
            }
            if show && beasts && (t / STEP) as u32 % 120 == 0 {
                for c in w.muster.beasts.iter().filter_map(|&id| w.get(id)) {
                    let q = w.squad.as_ref().unwrap();
                    let near = q.living(&w).iter().filter_map(|&i| w.get(q.men[i].id)).map(|m| dist(m.x, m.y, c.x, c.y)).fold(f32::MAX, f32::min);
                    println!("  {t:.0} {} hp {:.0} {:?} heed {:?} {:.1} com {:?} flee {:.1} hunger {:.0} after {:?}, {near:.0} from a man", c.def().name, c.health, c.state, c.heed, c.heed_t, c.committed_to, c.flee_t, c.hunger, c.target_id);
                }
            }
            if alive == 0 || left == 0 && w.muster.beasts.iter().all(|&id| w.get(id).is_none()) || left == 0 && t > first_dead.unwrap_or(t) + if beasts { 120.0 } else { 0.0 } {
                quiet += STEP;
                if quiet > 1.0 { break }
            }
        }
        let q = w.squad.as_ref().unwrap();
        let mut causes: HashMap<String, u32> = HashMap::new();
        for d in &deaths {
            *causes.entry(d.1.split_once(' ').unwrap().1.to_string()).or_insert(0) += 1;
        }
        let h = w.hunt.as_ref().unwrap();
        let y = &h.tally;
        let at: Vec<i32> = deaths.iter().map(|d| d.0 as i32).collect();
        let felled: Vec<i32> = fell.iter().map(|d| *d as i32).collect();
        let rounds: u32 = q.men.iter().map(|m| m.body.as_ref().unwrap().shots).sum();
        println!(
            "BATTLE {{\"seed\":{seed},\"n\":{n},\"smart\":\"{smart}\",\"men\":{men},\"hunters\":{hunters},\"team\":{team},\"t\":{t:.0},\"men_left\":{},\"hunters_left\":{},\"first_dead\":{},\"men_then\":{},\"men_at\":{at:?},\"hunters_at\":{felled:?},\"friendly\":{},\"rounds\":{rounds},\"turns\":{},\"charges\":{},\"huddles\":{},\"pulses\":[{},{}],\"bites\":{},\"vanished\":{},\"beasts\":[{}],\"slow\":{slow:.1},\"causes\":{causes:?}}}",
            q.living(&w).len(), w.killer_ids.len(), first_dead.map_or("null".into(), |v| format!("{v:.0}")), if first_dead.is_some() { men_then } else { q.living(&w).len() }, w.muster.friendly, q.pack.turns, q.pack.charges, q.pack.huddles, y.pulse_hits, y.pulses, y.bites, y.vanished,
            w.muster.beasts.iter().map(|&id| w.get(id).map_or("0".into(), |c| format!("{:.2}", c.health / c.max_health()))).collect::<Vec<String>>().join(",")
        );
    }
    println!("{tries} battles in {:.0} s", all.elapsed().as_secs_f32());
}
