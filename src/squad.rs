// A dozen commandos (Jon, 30 Dec 2026, for the Poacher's Tale: the Company's men at the portal, one hunter killer that comes upon them there
// and four that come from the far sides of the island). Test battles only: `--spy-test battle`. The Poacher isn't in it: he is far off by then.
//
// Each man is the commando of the testing room (commando.rs): a whole `Spy` moved by `move_spy`, with Jon's habits and aim. They take the
// world's one place for a man in turn. `Squad::smart` off: each fights as if he were alone. On, they fight as a squad:
//   - they call out where they see one, and those within earshot of the call come;
//   - nobody fires with a friend in the line of it, and nobody fans the revolver among friends;
//   - they stand apart from each other, on different sides of it; the one it goes for gives ground, the others stand still and shoot;
//   - they bandage while it is busy with somebody else;
//   - when it is gone they go on looking for the Poacher in groups (patrol.rs).
// A child of commando.rs. The numbers are mine.
use super::*;
use killer::pack::Pack;
#[path = "patrol.rs"]
pub mod patrol;
#[path = "relief.rs"]
pub mod relief;
#[path = "betrayal.rs"]
pub mod betrayal;
use betrayal::Endgame;
use patrol::{Nerve, Runner, Watch, MOST, PATROL};

/// What the rest of the game must know of a battle. Empty in the game itself.
#[derive(Clone, Default)]
pub struct Muster {
    /// The hunters that came upon them at the portal: they are there to finish it, and don't leave to eat. (killer_pack.rs)
    pub fierce: Vec<u32>,
    /// For each hunter the last word its pack has of a man near its quarry: its id, where, when.
    pub word: Vec<(u32, f32, f32, f32)>,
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
    /// The hunters that face many men and keep their distance.
    pub ranged: Vec<u32>,
    /// Which hunters see a gun on them, and where the nearest such man stands.
    pub guns: Vec<(u32, f32, f32)>,
    /// Those in the middle of a roll: what flies by or bursts beside them does them no harm.
    pub rolls: Vec<u32>,
    /// Those who crouch or lie, and how often a shot at them misses (spy.rs, `MISSES`).
    pub low: Vec<(u32, f32)>,
    /// The hunters that have found one man or two by themselves, and go after them as after the one man of a mission. (killer_pack.rs)
    pub alone: Vec<u32>,
    /// The hunters that have left to heal.
    pub mends: Vec<u32>,
    /// The dinosaurs the groups have made up their minds to shoot, being in their way. (patrol.rs)
    pub mows: Vec<u32>,
    /// The big carnivores drawn in by the shooting.
    pub beasts: Vec<u32>,
    /// The island's own dinosaurs that a man has to reckon with just now: gone for one, or a big hunter close by.
    pub menaces: Vec<u32>,
    /// The player's stand-in, if there is one.
    pub player: Option<u32>,
    /// The player for as long as nothing the men or the hunters do harms him. (betrayal.rs)
    pub spared: Option<u32>,
    /// The living men as the dinosaurs' part of a step begins: which, who, where. (A thousand animals each look for the nearest.)
    pub places: Vec<(usize, u32, f32, f32)>,
}

/// What a battle is made of. The dinosaurs are a T. rex and a Carnotaurus, some way off; `near`: hunters that come upon
/// them at the portal; `late`: those from the far sides of the island.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Setup {
    pub men: usize,
    pub near: usize,
    pub late: usize,
    pub beasts: bool,
    /// The island has its dinosaurs, some 1,100 (Jon, 31 Dec 2026), and not only food here and there.
    pub wild: bool,
    /// Eight groups of six more, elsewhere on the island; and a stand-in for the player, for them all to look for.
    pub patrols: bool,
    pub player: bool,
    /// Whether the men, and the hunters, fight as many against many (else each as if alone, as in the game itself).
    pub smart: (bool, bool),
    /// It begins as it gets dark, not at the time of day it is.
    pub night: bool,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup { men: 12, near: 2, late: LATE, beasts: true, wild: true, patrols: true, player: true, smart: (true, true), night: false }
    }
}

#[derive(Clone)]
pub struct Man {
    pub id: u32,
    pub body: Option<Box<Spy>>,
    pub team: usize,
    mind: Mind,
    pub nerve: Nerve,
    /// He is no commando but the one they are after.
    pub player: Option<Box<Runner>>,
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
    /// The groups and their search for the player. (patrol.rs)
    pub watch: Watch,
    /// The hunters that come upon them at the portal.
    first: Vec<u32>,
    from: (f32, f32),
    began: f32,
    rng: Rng,
    pub setup: Setup,
    /// What has happened, and when, for the screen; and who was alive when it was last told.
    pub told: Vec<(f32, String)>,
    known: (Vec<u32>, Vec<u32>, Vec<u32>),
    /// Where the hunters, the groups and the player have been, for the screen.
    pub paths: Vec<Path>,
    /// New patrols and hunters for those that are lost. (relief.rs)
    pub relief: relief::Relief,
    path_t: f32,
    /// The player comes back by himself, so long after his death; and how many there have been.
    pub returns: bool,
    dead_t: f32,
    pub poachers: u32,
    /// Somebody looks on: what the men and the hunters let be heard, with its place.
    pub heard: Option<Vec<Cue>>,
    /// The end of the Poacher's Tale, with the player among them. None: a test battle. (betrayal.rs)
    pub tale: Option<Endgame>,
}

/// A dinosaur that could turn on a man: every hunter of some size, and the big ones that stand their ground.
pub fn could_turn(c: &Creature) -> bool {
    c.alive && (c.is_carn() && c.def().base_radius > 6.2 || c.def().fearsome >= 6.5 && c.stat(AGG) >= 6.0)
}

/// Whose way it is that is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Whose {
    Hunter(u32),
    Group(usize),
    Player(u32),
}

/// A way somebody has come, oldest first.
#[derive(Clone)]
pub struct Path {
    pub whose: Whose,
    pub at: Vec<(f32, f32)>,
}

/// A place of a way is noted so often, if it is so far from the last; and so many are kept of each.
const NOTES_WAY: f32 = 2.0;
const NEXT_PLACE: f32 = 70.0;
const PLACES: usize = 260;
/// A new player starts so far from everybody, if there is such a place; and comes by himself so long after the last one's death.
const FAR_FROM_ALL: f32 = 3500.0;
/// How many hunters come from the far sides of the island.
pub const LATE: usize = 6;
/// How many dinosaurs live on the island (Jon), none of them so near the portal when it begins; and how big a hunter is that the men shoot at before
/// it has gone for anybody (radius), and so near.
const DINOSAURS: usize = 1100;
const ROUND_PORTAL: f32 = 1300.0;
const ROUND_HIM: f32 = 700.0;
const BIG: f32 = 12.0;
const CLOSE_BY: f32 = 130.0;
/// One that has gone for a man, or that they mean to shoot, is a foe from so near.
const GOES_FOR: f32 = 560.0;
const COMES_AFTER: f32 = 8.0;

/// How near an animal must be to a man for him to shoot at it before it has gone for anybody.
const TOO_NEAR: f32 = 380.0;

/// Animals and bodies in so many places besides the portal.
const LARDERS: usize = 14;
/// How far a call brings the others; 
const COMES: f32 = 1100.0;
/// How far he strays from his place when they hold their ground.
const STRAY: f32 = 35.0;
/// How far they stand from it, the one it is after and the others; how far from each other.
const STANDS: (f32, f32) = (280.0, 185.0);
const ELBOW: f32 = 85.0;
/// How wide a friend in the way is: this, and so much more for each step of distance.
const LANE: (f32, f32) = (13.0, 0.06);
const FAN_LANE: f32 = 0.5;
/// How often he sees through the pulse in time, as Jon does now and then; and how often he rolls out of a bite.
const SEES_IT_COMING: f32 = 0.6;
const ROLLS_OUT: f32 = 0.35;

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
        let truce = self.truce();
        (0..self.men.len()).filter(|&i| !(truce && self.men[i].player.is_some())).filter(|&i| self.men[i].body.as_ref().map_or(false, |s| s.end.is_none()) && w.get(self.men[i].id).map_or(false, |c| c.alive)).collect()
    }
}

fn hand_over(a: &mut Spy, b: &mut Spy) {
    std::mem::swap(&mut a.ammo, &mut b.ammo);
    std::mem::swap(&mut a.kit.loot, &mut b.kit.loot);
    std::mem::swap(&mut a.kit.doors, &mut b.kit.doors);
    std::mem::swap(&mut a.kit.before, &mut b.kit.before);
    std::mem::swap(&mut a.kit.clouds, &mut b.kit.clouds);
}

/// How far gunfire is heard, by the player's ears (Jon, 31 Dec 2026: "make gunfire hearable from a considerable distance"): some 330 m. What the
/// hunters, the men and the animals make of a shot is as before (`Gun::draws`).
pub const GUNFIRE: f32 = 10_000.0;

/// How far each of a man's own sounds carries; None for those that are only for the player's ear.
fn carries(name: &str) -> Option<f32> {
    match name {
        n if n == GUNS[0].fire || n == GUNS[1].fire => Some(GUNFIRE),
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
        if q.is_player(i) {
            q.men[i].body = Some(s);
            return;
        }
        for c in s.cues.drain(..) {
            let Some(all) = q.heard.as_mut().filter(|l| l.len() < 200) else { continue };
            if let Some(reach) = c.at.map(|_| 0.0).or(carries(c.name)) {
                all.push(Cue { at: c.at.or(Some((s.x, s.y, reach))), ..c });
            }
        }
        s.notes.clear();
        q.men[i].body = Some(s);
    }

    pub(in crate::sim) fn men_stand(&mut self) {
        self.player_in();
        let Some(q) = self.squad.take() else { return };
        self.muster.player = q.player().map(|p| q.men[p].id);
        self.muster.places = q.living(self).into_iter().filter_map(|i| self.get(q.men[i].id).map(|m| (i, m.id, m.x, m.y))).collect();
        self.squad = Some(q);
    }

    /// A dinosaur's part of a step in a battle: the man it is after, or else the nearest, is the man of the world for it.
    pub(in crate::sim) fn beast_acts(&mut self, n: usize, dt: f32) {
        let c = self.creatures[n];
        if !c.alive || self.is_killer(c.id) || self.is_a_man(c.id) {
            return;
        }
        let Some(mut q) = self.squad.take() else { return };
        let after = [c.target_id, c.irate_at, c.committed_to];
        let far = |p: &&(usize, u32, f32, f32)| dist(p.2, p.3, c.x, c.y);
        let places = &self.muster.places;
        // (meat he has thrown is in his bag: only with him in the world do they find it)
        let baited = q.player().filter(|&p| c.heed == Heed::Bait && q.is_player(p) && q.men[p].body.is_some());
        let man = baited.or(places.iter().find(|p| after.contains(&Some(p.1))).or(places.iter().min_by(|a, b| far(a).total_cmp(&far(b)))).map(|p| p.0));
        // (killed in this very step)
        let man = man.filter(|&i| baited == Some(i) || self.get(q.men[i].id).map_or(false, |m| m.alive)).or_else(|| q.living(self).first().copied());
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
        self.muster.beasts.iter().copied().filter(|&id| self.get(id).map_or(false, |c| c.alive && (dist(c.x, c.y, x, y) < TOO_NEAR || (a_man(c.target_id) || a_man(c.irate_at)) && dist(c.x, c.y, x, y) < COMES))).chain(self.muster.menaces.iter().copied().filter(|&id| self.get(id).map_or(false, |c| c.alive && (dist(c.x, c.y, x, y) < CLOSE_BY || a_man(c.target_id) || a_man(c.irate_at) || self.muster.mows.contains(&id)) && dist(c.x, c.y, x, y) < GOES_FOR))).collect()
    }

    /// Which of the island's own dinosaurs the men have to reckon with.
    fn menaces(&mut self, places: &[(f32, f32)]) {
        self.muster.menaces.clear();
        if places.is_empty() {
            return;
        }
        let ids = &self.muster.ids;
        let a_man = |id: Option<u32>| id.map_or(false, |id| ids.contains(&id));
        let near = |c: &Creature, r: f32| places.iter().any(|p| dist(p.0, p.1, c.x, c.y) < r);
        let all: Vec<u32> = self.creatures.iter().filter(|c| c.alive && !self.killer_ids.contains(&c.id) && !ids.contains(&c.id) && !self.muster.beasts.contains(&c.id))
            .filter(|c| (a_man(c.target_id) || a_man(c.irate_at)) && near(c, GOES_FOR) || self.muster.mows.contains(&c.id) && near(c, GOES_FOR) || c.is_carn() && c.radius() > BIG && near(c, CLOSE_BY)).map(|c| c.id).collect();
        self.muster.menaces = all;
    }

    /// The island's dinosaurs: as at the start of a game, group by group until there are enough of them, and none by the portal.
    fn wild_island(&mut self, portal: (f32, f32)) {
        let far = |c: &Creature| dist(c.x, c.y, portal.0, portal.1) > ROUND_PORTAL;
        for _ in 0..6 {
            self.populate_fauna();
            self.creatures.retain(far);
            if self.creatures.len() >= DINOSAURS {
                break;
            }
        }
        while self.creatures.len() > DINOSAURS {
            // (whole groups, so that no herd is cut in two)
            let n = self.rng.below(self.creatures.len());
            let (id, group) = (self.creatures[n].id, self.creatures[n].group);
            let all = self.creatures.iter().filter(|c| c.group == group).count();
            let whole = group.is_some() && all <= self.creatures.len() - DINOSAURS;
            self.creatures.retain(|c| if whole { c.group != group } else { c.id != id });
        }
        self.rebuild_index();
    }

    /// Who has died since the last step.
    pub(in crate::sim) fn battle_tells(&mut self, q: &mut Squad) {
        let t = self.time - q.began;
        for i in 0..q.men.len() {
            let id = q.men[i].id;
            if let Some(s) = q.men[i].body.as_ref().filter(|s| s.end.is_some() && !q.known.0.contains(&id)) {
                let how = s.fate.clone();
                q.known.0.push(id);
                let name = q.name(i);
                q.told.push((t, format!("{name}: {}", match how.to_lowercase() { w if w.starts_with("killed") || w.starts_with("bled") || w.starts_with("drowned") => w, w if w == "gunshot" => "killed by a gunshot".into(), w => format!("killed by {w}") })));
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

    /// Notes where everybody has got to, and brings the player back if that is wanted.
    pub(in crate::sim) fn battle_goes_on(&mut self, q: &mut Squad, dt: f32) {
        let dead = q.poachers > 0 && q.player().map_or(false, |p| q.men[p].body.as_ref().map_or(false, |s| s.end.is_some()));
        q.dead_t = if dead { q.dead_t + dt } else { 0.0 };
        if q.returns && q.dead_t > COMES_AFTER {
            q.dead_t = 0.0;
            self.poacher_lands(q);
        }
        self.relief_comes(q, dt);
        q.path_t -= dt;
        if q.path_t > 0.0 {
            return;
        }
        q.path_t = NOTES_WAY;
        let mut now: Vec<(Whose, (f32, f32))> = self.killer_ids.iter().filter_map(|&id| self.get(id)).filter(|c| c.alive).map(|c| (Whose::Hunter(c.id), (c.x, c.y))).collect();
        for i in q.living(self) {
            let Some(c) = self.get(q.men[i].id) else { continue };
            let whose = if q.men[i].player.is_some() { Whose::Player(c.id) } else if q.men[i].nerve.runs { continue } else { Whose::Group(q.men[i].team) };
            // (the first of a group stands for all of it)
            if now.iter().all(|n| n.0 != whose) {
                now.push((whose, (c.x, c.y)));
            }
        }
        q.paths.retain(|p| now.iter().any(|n| n.0 == p.whose));
        for (whose, at) in now {
            let i = q.paths.iter().position(|p| p.whose == whose).unwrap_or_else(|| {
                q.paths.push(Path { whose, at: Vec::new() });
                q.paths.len() - 1
            });
            let p = &mut q.paths[i].at;
            if p.last().map_or(true, |l| dist(l.0, l.1, at.0, at.1) > NEXT_PLACE) {
                p.push(at);
                if p.len() > PLACES {
                    p.remove(0);
                }
            }
        }
    }

    /// No dangerous dinosaur stands right where he lands.
    fn clears_ground(&mut self, at: (f32, f32)) {
        let known: Vec<u32> = self.muster.ids.iter().chain(&self.muster.beasts).chain(&self.killer_ids).copied().collect();
        self.creatures.retain(|c| known.contains(&c.id) || !could_turn(c) || dist(c.x, c.y, at.0, at.1) > ROUND_HIM);
        self.rebuild_index();
    }

    /// A new player on the island (Jon, 31 Dec 2026: "give me the option to respawn the poacher who moves randomly in the landscape"): somewhere far from
    /// everybody, who don't know where. One who is still alive is taken away. False if there is no place for him.
    pub fn poacher_again(&mut self) -> bool {
        let Some(mut q) = self.squad.take() else { return false };
        let lands = self.poacher_lands(&mut q);
        self.squad = Some(q);
        lands
    }

    /// The animal that a man is to the island.
    fn a_mans_body(&mut self, at: (f32, f32)) -> Creature {
        let mut c = self.new_creature(DRYO, at.0, at.1, 0.875, true, false);
        c.age = c.def().growth_s() * 1.2;
        c.breed_cd = f32::MAX;
        c.stats = [5.0, 5.0, 5.0, 5.0, 1.0, 5.0];
        c.temper = [5.0; 3];
        c.health = HEALTH;
        c
    }

    fn poacher_lands(&mut self, q: &mut Squad) -> bool {
        let old = q.player();
        let others: Vec<(f32, f32)> = self.muster.ids.iter().chain(&self.killer_ids).chain(&self.muster.beasts).filter(|&&id| old.map_or(true, |p| q.men[p].id != id)).filter_map(|&id| self.get(id)).filter(|c| c.alive).map(|c| (c.x, c.y)).collect();
        let mut best: Option<(f32, (f32, f32))> = None;
        for _ in 0..400 {
            let at = (q.rng.range(900.0, WORLD_W - 900.0), q.rng.range(900.0, WORLD_H - 900.0));
            if !self.roomy(at.0, at.1, 14.0) || self.drinkable_at(at.0, at.1) {
                continue;
            }
            let far = others.iter().map(|o| dist(o.0, o.1, at.0, at.1)).fold(f32::MAX, f32::min).min(FAR_FROM_ALL);
            if best.map_or(true, |b| far > b.0) {
                best = Some((far, at));
            }
            if far >= FAR_FROM_ALL {
                break;
            }
        }
        let Some((_, at)) = best else { return false };
        self.clears_ground(at);
        let was = old.map(|p| q.men[p].id);
        if let Some(id) = was {
            // (a dead one's body stays where it fell)
            self.creatures.retain(|c| c.id != id || !c.alive);
            self.muster.ids.retain(|&i| i != id);
        }
        let c = self.a_mans_body(at);
        let id = c.id;
        self.creatures.push(c);
        self.names.insert(id, "The Poacher".into());
        self.muster.ids.push(id);
        self.rebuild_index();
        let aim = q.rng.range(0.0, std::f32::consts::TAU);
        let mut body = q.common.copy_of_him(id, at, aim);
        (body.end, body.fate) = (None, Default::default());
        self.spy = Some(body);
        self.room_refill();
        let mut body = self.spy.take();
        if let Some(b) = body.as_mut() {
            // (he begins with his bow in hand: Jon)
            (b.kit.blades, b.tool) = (Some(Default::default()), Tool::Bow);
        }
        let mind = Mind::new(id as u64 * 7919, &[]);
        let mut runner = Box::<Runner>::default();
        runner.reseed(id as u64 * 131 + q.poachers as u64);
        let man = Man { id, body, team: 0, mind, nerve: Nerve::new(&mut q.rng, 0.0), player: Some(runner) };
        match old {
            Some(p) => q.men[p] = man,
            None => q.men.push(man),
        }
        // (nobody knows where he is: they have all of the island to look through again)
        let mut rng = Rng::new(id as u64 * 17 + 3);
        for g in 0..q.watch.groups.len() {
            if let Some(mut t) = q.watch.groups[g].tracker.take() {
                self.tracker_afresh(&mut t, &mut rng);
                q.watch.groups[g].tracker = Some(t);
            }
        }
        if let Some(was) = was {
            self.pack_afresh(was, &mut rng);
        }
        q.watch.found = None;
        q.watch.last = None;
        q.setup.player = true;
        q.poachers += 1;
        q.told.push((self.time - q.began, if q.poachers > 1 { format!("Poacher number {} is on the island", q.poachers) } else { "The Poacher is on the island".into() }));
        true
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
        self.dropped.clear();
        self.muster = Muster::default();
    }

    /// The men's part of a step.
    pub(in crate::sim) fn squad_acts(&mut self, q: &mut Squad, dt: f32) {
        if let Some(id) = q.player().filter(|&p| q.is_player(p)).map(|p| q.men[p].id) {
            // (what he has done was before the island's part of the step)
            self.pack_notes_noise(q, id);
        }
        if q.tale.as_ref().map_or(false, |t| t.drawn) {
            return self.men_draw_near(q, dt);
        }
        let living = q.living(self);
        let now = self.time;
        q.calls.retain(|c| now - c.3 < 3.0);
        let places: Vec<(f32, f32)> = living.iter().filter_map(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)).collect();
        self.menaces(&places);
        self.patrols_think(q, dt);
        // (his step has aged the smoke already)
        let mut first = q.tale.is_none();
        self.muster.rolls.clear();
        self.muster.low.clear();
        for &i in &living {
            // (shot by a friend a moment ago)
            if self.get(q.men[i].id).map_or(true, |c| !c.alive) {
                continue;
            }
            if q.is_player(i) {
                self.player_acts(q, i, dt);
                continue;
            }
            let friends: Vec<(f32, f32)> = living.iter().filter(|&&j| j != i && q.men[j].player.is_none()).filter_map(|&j| self.get(q.men[j].id)).filter(|c| c.alive).map(|c| (c.x, c.y)).collect();
            self.man_in(q, i);
            self.man_keeps(q, i, dt);
            q.men[i].nerve.falls -= dt;
            if q.men[i].nerve.falls > 0.0 {
                // (still in the air)
                self.man_out(q, i);
                continue;
            }
            let mut m = q.men[i].mind.clone();
            let mut runner = q.men[i].player.take();
            let o = if let Some(r) = runner.as_mut() { self.runner_wants(r, dt) } else if self.spy.as_ref().unwrap().kit.asleep { m.t += dt; Orders::default() } else if q.smart { self.fights_in_squad(q, i, &mut m, &friends, dt) } else { self.fights_like_jon(&mut m, None, dt) };
            if let Some(f) = m.foes.iter().find(|f| f.since.is_some()).filter(|_| q.smart) {
                q.calls.retain(|c| c.0 != f.id);
                q.calls.push((f.id, f.x, f.y, now));
            }
            q.men[i].mind = m;
            let runs = runner.is_some();
            q.men[i].player = runner;
            if !runs {
                self.gives_word(q, i, dt);
            }
            self.move_spy(&o, dt);
            self.muster.rolls.extend(self.spy.as_ref().filter(|s| s.dodge_t > 0.0).map(|s| s.id));
            self.muster.low.extend(self.spy.as_ref().filter(|s| s.missed_by() > 0.0).map(|s| (s.id, s.missed_by())));
            if runs {
                self.marks_steps(q.pack.track(q.men[i].id), dt);
                let id = q.men[i].id;
                self.treads_on(q, id);
            }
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
        self.pack_schemes(q, dt);
    }

    /// The dead are taken off the island as the player is.
    pub(super) fn bury_men(&mut self) {
        self.player_in();
        let Some(mut q) = self.squad.take() else { return };
        for i in 0..q.men.len() {
            if q.is_player(i) {
                continue; // (`bury_spy` sees to him)
            }
            let id = q.men[i].id;
            let dead = self.index.get(&id).map(|&j| self.creatures[j]).filter(|c| !c.alive);
            if let Some(c) = dead.filter(|_| q.men[i].body.as_ref().map_or(false, |s| s.end.is_none())) {
                self.man_in(&mut q, i);
                self.bury_spy();
                if let Some(s) = self.spy.as_mut().filter(|_| !c.cause.is_empty()) {
                    s.fate = c.cause.into();
                }
                self.man_out(&mut q, i);
                if q.men[i].player.is_none() {
                    self.drops_guns(c.x, c.y);
                }
            }
        }
        self.squad = Some(q);
        self.player_out();
    }

    // ---------------------------------------------------------------- his mind, among the others

    fn fights_in_squad(&mut self, q: &mut Squad, i: usize, m: &mut Mind, friends: &[(f32, f32)], dt: f32) -> Orders {
        let mut rng = m.rng.clone();
        m.t += dt;
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        m.radio = Some(q.calls.iter().filter(|c| dist(c.1, c.2, x, y) < COMES).map(|c| (c.0, c.1, c.2, self.time - c.3)).collect());
        let him = q.player().filter(|&p| !q.truce() && q.men[p].body.as_ref().map_or(false, |s| s.end.is_none())).map(|p| (q.men[p].id, q.men[p].body.as_ref().map_or(0.0, |s| s.kit.heard())));
        self.commando_looks(m, &mut rng, him, dt);
        // (what has gone out of sight nobody runs after: they hold, and go forward together. patrol.rs)
        let mut o = if q.men[i].nerve.runs {
            self.man_runs(q, i, m, &mut rng, friends, dt)
        } else if m.foes.iter().any(|f| m.t - f.at < FOLLOWS) {
            // (a dinosaur is no reason to hold their ground, nor to go after it: he shoots from where he is)
            let dino = m.foes.iter().filter(|f| m.t - f.at < FOLLOWS).all(|f| !self.is_killer(f.id) && him.map_or(true, |h| h.0 != f.id));
            let post = self.man_post(q, i).or(dino.then_some((x, y)));
            self.squad_wants(m, &mut rng, friends, post, dt)
        } else if let Some(o) = self.man_holds(q, i, m, &mut rng, dt) {
            o
        } else {
            self.squad_seeks(q, i, m, &mut rng, dt)
        };
        self.man_throws(q, i, m, &mut rng, friends, &mut o, dt);
        self.rolls_clear(m, &mut rng, &mut o);
        self.man_lies(q, i, m, friends, &mut o, dt);
        m.rng = rng;
        o
    }

    /// Whether a friend is within the line of a shot in direction `a`; and on which side of it he is.
    pub(super) fn friend_in_way(&self, at: (f32, f32), a: f32, friends: &[(f32, f32)], reach: f32, fans: bool) -> Option<f32> {
        friends.iter().find_map(|p| {
            let (dx, dy) = (p.0 - at.0, p.1 - at.1);
            let (along, off) = (dx * a.cos() + dy * a.sin(), dy * a.cos() - dx * a.sin());
            let wide = if fans { along.max(20.0) * FAN_LANE } else { LANE.0 + along * LANE.1 };
            (along > -10.0 && along < reach && off.abs() < wide).then_some(off)
        })
    }

    fn squad_wants(&self, m: &mut Mind, rng: &mut Rng, friends: &[(f32, f32)], post: Option<(f32, f32)>, dt: f32) -> Orders {
        if post.is_some() {
            // (no running at it with the revolver either)
            m.opened = true;
        }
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
        let push: f32 = if d > wants + 45.0 { 1.0 } else if d < wants - 35.0 { -1.0 } else { 0.0 };
        // (he holds his place: he gives way to what is upon him, but doesn't go to meet it)
        let push = if post.is_some() { push.min(0.0) } else { push };
        (vx, vy) = (vx + to.cos() * push, vy + to.sin() * push);
        if let Some(p) = post {
            let e = dist(p.0, p.1, x, y);
            if e > STRAY {
                let k = (e / 90.0).min(1.6);
                (vx, vy) = (vx + (p.0 - x) / e * k, vy + (p.1 - y) / e * k);
            }
        }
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

    // ---------------------------------------------------------------- the battle

    /// Clears the island and sets the battle up at the broken portal: `men` commandos about it, one hunter just off, the rest far away.
    pub fn open_battle(&mut self, setup: Setup, dice: u64) -> bool {
        let men = setup.men;
        let hunters = setup.near + setup.late;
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
        if setup.wild {
            self.wild_island((p.x, p.y));
        }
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
        // (groups of six, each on its own side of the portal)
        spots.sort_by(|a, b| (a.1 - p.y).atan2(a.0 - p.x).total_cmp(&(b.1 - p.y).atan2(b.0 - p.x)));
        let mut places: Vec<((f32, f32), usize)> = spots.iter().enumerate().map(|(n, &p)| (p, n / MOST)).collect();
        let portal = spots.len().div_ceil(MOST);
        if setup.patrols {
            for (g, at) in self.patrol_places((p.x, p.y), &mut rng).into_iter().enumerate() {
                let mut got = 0;
                for _ in 0..600 {
                    let q = (at.0 + rng.range(-110.0, 110.0), at.1 + rng.range(-110.0, 110.0));
                    if got < PATROL && self.roomy(q.0, q.1, 10.0) && places.iter().all(|o| dist(o.0 .0, o.0 .1, q.0, q.1) > 26.0) {
                        places.push((q, portal + g));
                        got += 1;
                    }
                }
            }
        }
        // (the player has a start on them)
        if setup.player {
            let at = (0..400).map(|_| { let (a, r) = (gone + rng.range(-0.8, 0.8), rng.range(1300.0, 1700.0)); (p.x + a.cos() * r, p.y + a.sin() * r) }).find(|q| self.roomy(q.0, q.1, 14.0));
            if let Some(at) = at {
                self.clears_ground(at);
            }
            places.extend(at.map(|q| (q, usize::MAX)));
        }
        let teams = places.iter().map(|p| p.1).filter(|&t| t != usize::MAX).max().unwrap_or(0) + 1;
        let tired: Vec<f32> = (0..teams).map(|_| rng.range(1.0, 3.8)).collect();
        for (n, &(at, team)) in places.iter().enumerate() {
            let him = team == usize::MAX;
            let c = self.a_mans_body(at);
            let id = c.id;
            self.creatures.push(c);
            self.names.insert(id, if him { "The Poacher".into() } else { format!("Commando {}", n + 1) });
            self.muster.ids.push(id);
            let mut mind = Mind::new(id as u64 * 7919 ^ dice, &[]);
            mind.aim = gone + rng.range(-0.7, 0.7);
            let mut body = me.copy_of_him(id, at, mind.aim);
            if him {
                // (the Poacher begins with his bow in hand: Jon)
                (body.kit.blades, body.tool) = (Some(Default::default()), Tool::Bow);
            }
            squad.push(Man { id, body: Some(body), team: if him { 0 } else { team }, mind, nerve: Nerve::new(&mut rng, tired.get(team).copied().unwrap_or(0.0)), player: him.then(|| { let mut r = Box::<Runner>::default(); r.reseed(dice * 53 + 11); r }) });
        }
        self.names.remove(&him);
        self.rebuild_index();
        self.room_clock(false);
        if setup.night {
            // (at dusk)
            let day = |t: f32| (t / DAY_SECONDS).fract();
            let to = (0..400).map(|n| n as f32 * DAY_SECONDS / 400.0).find(|t| (0.3..0.5).contains(&sleep::night_depth(day(self.time + t))) && day(self.time + t) > 0.5).unwrap_or(0.0);
            self.time += to;
        }
        if !setup.wild {
            self.stock_larder((p.x, p.y));
        }
        if !setup.wild && (setup.patrols || setup.late > 0) {
            // (and food all over the island, as there is in the game: a hunter heals by eating)
            for _ in 0..LARDERS {
                if let Some(at) = (0..60).map(|_| (rng.range(900.0, WORLD_W - 900.0), rng.range(900.0, WORLD_H - 900.0))).find(|q| self.roomy(q.0, q.1, 40.0)) {
                    self.stock_larder(at);
                }
            }
        }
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
        let mut first: Vec<(f32, f32)> = Vec::new();
        for _ in 0..600 {
            // (two of them from two sides)
            let (a, r) = (gone + std::f32::consts::PI + rng.range(-1.3, 1.3), rng.range(430.0, 560.0));
            let q = (p.x + a.cos() * r, p.y + a.sin() * r);
            if first.len() < setup.near && self.roomy(q.0, q.1, 16.0) && first.iter().all(|f| dist(f.0, f.1, q.0, q.1) > 300.0) {
                first.push(q);
            }
        }
        if first.is_empty() {
            return false;
        }
        self.spy = squad[0].body.take();
        self.begin_hunt();
        squad[0].body = self.spy.take();
        self.pack_lands(hunters, (p.x, p.y), &first, dice * 7 + 1);
        if setup.beasts {
            // (a T. rex and a Carnotaurus, within earshot of the guns but out of sight, and not on the side the Poacher runs to; neither starving nor full)
            for sp in [TREX, CARN] {
                let at = (0..400).map(|_| { let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.range(750.0, 1150.0)); (p.x + a.cos() * r, p.y + a.sin() * r) }).find(|q| self.roomy(q.0, q.1, 30.0) && (!setup.player || turn_between((q.1 - p.y).atan2(q.0 - p.x), gone).abs() > 1.3));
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
        if let Some(at) = squad.iter().find(|m| m.player.is_some()).and_then(|m| self.get(m.id)).map(|c| (c.x, c.y)).filter(|_| setup.wild) {
            // (nor any other in his way at the start)
            for ahead in [0.0, 600.0, 1200.0] {
                self.clears_ground((at.0 + gone.cos() * ahead, at.1 + gone.sin() * ahead));
            }
        }
        let known = (Vec::new(), self.killer_ids.clone(), self.muster.beasts.clone());
        let first = self.killer_ids[..first.len().min(self.killer_ids.len())].to_vec();
        let mut q = Box::new(Squad { men: squad, pack: { let mut k = Pack::default(); k.smart = setup.smart.1; k }, smart: setup.smart.0, setup, told: Vec::new(), known, relief: Default::default(), paths: Vec::new(), path_t: 0.0, returns: false, dead_t: 0.0, poachers: setup.player as u32, heard: None, tale: None, common, calls: Vec::new(), watch: { let mut w = Watch::default(); w.portal = portal; w.last = Some(((p.x + gone.cos() * 500.0, p.y + gone.sin() * 500.0), now)); w }, first, from: (p.x, p.y), began: now, rng });
        for g in 0..teams {
            let mut group = self.a_group(&mut q);
            // (those at the portal have seen which way he went; the rest have only heard that he is to be looked for)
            if let Some(t) = group.tracker.as_mut().filter(|_| g < portal && setup.player) {
                self.tracker_hears(t, killer::tracks::Word::Radio, (p.x + gone.cos() * 500.0, p.y + gone.sin() * 500.0), 200.0, Some(gone));
            }
            q.watch.groups.push(group);
        }
        self.squad = Some(q);
        self.muster.friendly = 0;
        self.muster.packs = setup.smart.1;
        true
    }
}

fn told<T: std::str::FromStr>(name: &str, or: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}

/// `--spy-test battle`: ISLA_MEN commandos (12) against ISLA_HUNTERS (1; ISLA_NEAR of them, 2, at the portal, the rest from afar), ISLA_TRIES battles of ISLA_SECS seconds at most,
/// ISLA_SMART=none|men|hunters|both (which side fights as a team), ISLA_PATROLS=1 with the three groups about the island, ISLA_POACHER=1 with the stand-in for the player, ISLA_WILD=0 without the island's dinosaurs, ISLA_RETURNS=1 who comes back when he is dead, ISLA_FROM the first number for the dice. ISLA_SHOW=1 tells it
/// as it goes. One line a battle, and a summary.
pub fn main(seed: u32) {
    const STEP: f32 = 1.0 / 60.0;
    let (men, hunters, tries, from) = (told("ISLA_MEN", 12usize), told("ISLA_HUNTERS", 1usize), told("ISLA_TRIES", 12u32), told("ISLA_FROM", 1u32));
    let (patrols, player) = (told("ISLA_PATROLS", 0u32) == 1, told("ISLA_POACHER", 0u32) == 1);
    let near = told("ISLA_NEAR", 2usize).min(hunters);
    let at_portal = men;
    let men = men + if patrols { PATROL * patrol::PATROLS } else { 0 };
    let secs: f32 = told("ISLA_SECS", if hunters > 1 { 900.0 } else { 300.0 });
    let smart = std::env::var("ISLA_SMART").unwrap_or("both".into());
    let beasts = told("ISLA_BEASTS", 0u32) == 1;
    let show = std::env::var("ISLA_SHOW").is_ok();
    let base = World::new(seed);
    let mut spent = [0.0f64; 8];
    let all = std::time::Instant::now();
    for n in from..from + tries {
        let mut w = base.clone();
        let setup = Setup { men: at_portal, near, late: hunters - near, beasts, wild: told("ISLA_WILD", 1u32) == 1, patrols, player, smart: (smart == "men" || smart == "both", smart == "hunters" || smart == "both"), night: told("ISLA_DUSK", 0u32) == 1 };
        if !w.open_battle(setup, n as u64) {
            println!("no battle on island {seed}");
            return;
        }
        w.squad.as_mut().unwrap().returns = told("ISLA_RETURNS", 0u32) == 1;
        let wild0 = w.creatures.iter().filter(|c| c.alive).count();
        let first = w.killer_ids[0];
        let t0 = w.time;
        let (mut idle, mut idled) = (HashMap::<u32, (f32, f32, f32)>::new(), (0u32, 0.0f32));
        let mut raids: HashMap<u32, [bool; 3]> = HashMap::new();
        let (mut close, mut least, mut strength) = ([0.0f32; 7], (usize::MAX, usize::MAX), Vec::<(usize, usize)>::new());
        let (mut t, mut first_dead, mut men_then, mut quiet, mut slow) = (0.0f32, None::<f32>, 0usize, 0.0f32, 0.0f32);
        let mut deaths: Vec<(f32, String)> = Vec::new();
        let mut fell: Vec<f32> = Vec::new();
        let mut last = (men, hunters);
        // (what the groups away from the portal do with their time, in group-seconds: hold their ground, rest, look about, walk; how far they come; and the squares of 500 the groups and hunters see)
        let (mut does, mut went, mut wanted) = ([0.0f32; 4], 0.0f32, HashMap::<usize, (f32, f32)>::new());
        let mut trod: std::collections::HashSet<(i32, i32)> = Default::default();
        // (seconds that hunters below half their health are within 900 of a man, and at less than 90% after having left)
        let mut unhealed = 0.0f32;
        // (how far round the men near them the hunters run, in turns, and for how many seconds they are near many)
        let (mut round, mut near_s, mut was_at) = (0.0f32, 0.0f32, HashMap::<u32, f32>::new());
        while t < secs {
            let clock = std::time::Instant::now();
            w.weather = Weather::Mild;
            w.step(STEP);
            slow = slow.max(clock.elapsed().as_secs_f32() * 1000.0);
            t = w.time - t0;
            let q = w.squad.as_ref().unwrap();
            let alive = q.troops(&w).len();
            let left = w.killer_ids.len();
            for &id in &w.killer_ids {
                let Some(c) = w.get(id) else { continue };
                let by: Vec<(f32, f32)> = q.troops(&w).iter().filter_map(|&i| w.get(q.men[i].id)).filter(|m| dist(m.x, m.y, c.x, c.y) < 900.0).map(|m| (m.x, m.y)).collect();
                if by.len() < 3 {
                    was_at.remove(&id);
                    continue;
                }
                let n = by.len() as f32;
                let a = (c.y - by.iter().map(|m| m.1).sum::<f32>() / n).atan2(c.x - by.iter().map(|m| m.0).sum::<f32>() / n);
                near_s += STEP;
                if let Some(b) = was_at.insert(id, a) {
                    let e = turn_between(a, b).abs();
                    // (not when a man comes or goes, which shifts the middle)
                    round += if e < 0.02 { e / std::f32::consts::TAU } else { 0.0 };
                }
            }
            if (t / STEP) as u32 % 60 == 0 {
                for (g, of) in q.watch.groups.iter().enumerate() {
                    let Some(&i) = q.troops(&w).iter().find(|&&i| q.men[i].team == g && !q.men[i].nerve.runs) else { continue };
                    let c = w.get(q.men[i].id).unwrap();
                    trod.insert(((c.x / 500.0) as i32, (c.y / 500.0) as i32));
                    if t < 60.0 && g < q.watch.portal { continue }
                    does[if of.stand.is_some() { 0 } else if of.rest.is_some() { 1 } else if of.tracker.as_ref().map_or(true, |t| t.stands()) { 2 } else { 3 }] += 1.0;
                    if let Some(p) = wanted.insert(g, (c.x, c.y)) { went += dist(p.0, p.1, c.x, c.y).min(200.0) }
                }
                for &id in &w.killer_ids {
                    let Some(c) = w.get(id) else { continue };
                    trod.insert(((c.x / 500.0) as i32, (c.y / 500.0) as i32));
                    if c.health < c.max_health() * 0.5 && q.troops(&w).iter().filter_map(|&i| w.get(q.men[i].id)).any(|m| dist(m.x, m.y, c.x, c.y) < 700.0) { unhealed += 1.0 }
                }
            }
            if std::env::var("ISLA_GROUP").is_ok() && (t / STEP) as u32 % 600 == 0 {
                let q = w.squad.as_ref().unwrap();
                for g in 4..8 {
                    let of: Vec<usize> = q.troops(&w).into_iter().filter(|&i| q.men[i].team == g && !q.men[i].nerve.runs).collect();
                    let Some(&i) = of.first() else { continue };
                    let c = w.get(q.men[i].id).unwrap();
                    let m = &q.watch.groups[g];
                    let foes: Vec<String> = of.iter().flat_map(|&i| q.men[i].mind.foes.iter().filter(move |f| q.men[i].mind.t - f.at < 6.0).map(|f| f.id)).collect::<std::collections::BTreeSet<u32>>().into_iter().filter_map(|id| w.get(id)).map(|o| format!("{}{} {:.0}/{:.0} at {:.0}", if w.muster.mows.contains(&o.id) { "MOW " } else { "" }, o.def().name, o.health, o.max_health(), dist(o.x, o.y, c.x, c.y))).collect();
                    println!("  {t:.0} group {} ({:.0},{:.0}) speed {:.0} beat {:?} goal {:.0} off, stand {}, skirts {}, rest {}, foes {foes:?}", g + 1, c.x, c.y, c.speed_now, m.beat.map(|b| (b.0, b.2.is_some())), m.beat.map_or(0.0, |b| dist(q.watch.beats[b.0].0 .0, q.watch.beats[b.0].0 .1, c.x, c.y)), m.stand.is_some(), m.skirts.is_some(), m.rest.is_some());
                }
            }
            if let Some(p) = w.squad.as_ref().and_then(|q| q.player().filter(|&p| q.men[p].body.as_ref().map_or(false, |s| s.end.is_none())).and_then(|p| w.get(q.men[p].id))) {
                let q = w.squad.as_ref().unwrap();
                let of = |ids: Vec<u32>| ids.into_iter().filter_map(|id| w.get(id)).filter(|c| c.alive).map(|c| dist(c.x, c.y, p.x, p.y)).fold(f32::MAX, f32::min);
                let (m, h) = (of(q.troops(&w).iter().map(|&i| q.men[i].id).collect()), of(w.killer_ids.clone()));
                for (k, r) in [600.0, 1200.0, 2500.0].into_iter().enumerate() {
                    close[k] += (m < r) as u32 as f32 * STEP;
                    close[k + 3] += (h < r) as u32 as f32 * STEP;
                }
                close[6] += STEP;
            }
            // (hunters that want to get away but stand still close to a man: Jon, 31 Dec 2026)
            for k in &w.hunt.as_ref().unwrap().killers {
                let Some(c) = w.get(k.id) else { continue };
                let q = w.squad.as_ref().unwrap();
                let shy = c.health < killer::VIGOUR * 0.75 || k.plan == killer::Plan::Break || w.time < k.lull;
                let men = q.living(&w).iter().filter_map(|&i| w.get(q.men[i].id)).map(|m| dist(m.x, m.y, c.x, c.y)).fold(f32::MAX, f32::min);
                let beast = w.creatures.iter().filter(|o| could_turn(o) && !w.is_killer(o.id) && (o.target_id == Some(k.id) || o.irate_at == Some(k.id) || o.committed_to == Some(k.id))).map(|m| dist(m.x, m.y, c.x, c.y)).fold(f32::MAX, f32::min);
                let near = men.min(beast);
                let e = idle.entry(k.id).or_insert((0.0f32, c.x, c.y));
                if !shy || near > 400.0 || dist(c.x, c.y, e.1, e.2) > 45.0 {
                    if e.0 > 2.0 {
                        idled.0 += 1;
                        idled.1 += e.0;
                    }
                    *e = (0.0, c.x, c.y);
                    continue;
                }
                e.0 += STEP;
            }
            // (raptors after the men of the patrols)
            for c in w.creatures.iter().filter(|c| c.alive && pack_raptor(c.sp) && !w.is_killer(c.id) && c.target_id.map_or(false, |id| w.of_a_patrol(c, id))) {
                let r = raids.entry(c.id).or_insert([false; 3]);
                r[0] = true;
                r[1] |= matches!(c.state, State::Sneaking);
                r[2] |= c.lunge_t > 0.0 && w.get(c.target_id.unwrap()).map_or(false, |m| dist(m.x, m.y, c.x, c.y) < 60.0);
            }
            if t > 600.0 {
                least = (least.0.min(alive), least.1.min(left));
            }
            if (t / STEP) as u32 % 18000 == 0 {
                strength.push((alive, left));
            }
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
            if show && (t / STEP) as u32 % 600 == 0 {
                let q = w.squad.as_ref().unwrap();
                for &i in q.troops(&w).iter().filter(|&&i| q.men[i].nerve.runs) {
                    let (c, m) = (w.get(q.men[i].id).unwrap(), &q.men[i]);
                    println!("  {t:.0} {} runs, {:.0} from the meeting place, health {:.0}, saw a foe {:.0} s ago", q.name(i), q.watch.refuge.map_or(-1.0, |r| dist(c.x, c.y, r.0 .0, r.0 .1)), c.health, m.mind.foes.iter().map(|f| m.mind.t - f.at).fold(9999.0, f32::min));
                }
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
        spent.iter_mut().zip(w.prof).for_each(|(a, b)| *a += b);
        let q = w.squad.as_ref().unwrap();
        if show {
            q.told.iter().for_each(|l| println!("  told {:.0} s: {}", l.0, l.1));
        }
        let mut causes: HashMap<String, u32> = HashMap::new();
        for d in &deaths {
            *causes.entry(d.1.split_once(' ').unwrap().1.to_string()).or_insert(0) += 1;
        }
        let h = w.hunt.as_ref().unwrap();
        let y = &h.tally;
        let at: Vec<i32> = deaths.iter().map(|d| d.0 as i32).collect();
        let felled: Vec<i32> = fell.iter().map(|d| *d as i32).collect();
        let v = &q.watch;
        let caught = q.men.iter().filter(|m| m.player.is_some()).find_map(|m| m.body.as_ref().filter(|s| s.end.is_some()).map(|s| s.fate.clone()));
        if q.poachers > 1 || q.returns {
            // (each of them: when he came, when he was seen, how he ended)
            let of: Vec<String> = q.told.iter().filter(|t| t.1.contains("oacher") && !t.1.starts_with("They split")).map(|t| format!("{:.0} {}", t.0, t.1)).collect();
            println!("POACHERS {of:?}");
        }
        println!("CLOSE to the Poacher for {:.0} s of his {:.0}: men within 600 / 1200 / 2500 {:.0} / {:.0} / {:.0}, hunters {:.0} / {:.0} / {:.0}", close[..6].iter().copied().fold(0.0, f32::max), close[6], close[0], close[1], close[2], close[3], close[4], close[5]);
        println!("STOOD {} times hunters that wanted to get away stood still within 450 of a man, {:.0} s in all", idled.0, idled.1);
        println!("RAPTORS {} went for a patrol, {} crept up, {} bit", raids.len(), raids.values().filter(|r| r[1]).count(), raids.values().filter(|r| r[2]).count());
        println!("RELIEF {} patrols and {} hunters came; at least {} men and {} hunters after the first 10 minutes; every 5 minutes {strength:?}", q.relief.patrols, q.relief.hunters, least.0, least.1);
        println!("GROUPS hold {:.0} rest {:.0} look about {:.0} walk {:.0} (group-seconds); {:.0} a minute; {} squares of 500 trodden; hunters under half health near men {unhealed:.0} s", does[0], does[1], does[2], does[3], went * 60.0 / does.iter().sum::<f32>().max(1.0), trod.len());
        let when = q.told.iter().find(|t| t.1.starts_with("The Poacher:")).map_or("null".into(), |t| format!("{:.0}", t.0));
        let watch = format!("\"stands\":{},\"forward\":{},\"thrown\":{},\"ran\":{},\"formed\":{},\"slept\":{:.1},\"pressed\":{},\"lain\":{:.0},\"back\":{},\"houses\":{},\"combed\":{},\"skirted\":{},\"mown\":{},\"rounds_left\":{},\"camps\":{},\"meals\":{},\"watched\":{:.1},\"found\":{},\"in_sight\":{:.0},\"trailed\":{:.0},\"caught_at\":{when},\"caught\":{:?}", v.stands, v.forward, v.thrown, v.ran, v.formed, v.slept, v.pressed, v.lain, v.back, v.houses, v.combed, v.skirted, v.mown, q.troops(&w).iter().filter_map(|&i| q.men[i].body.as_ref()).map(|s| (s.loaded[1] + s.spare[1]) as usize).sum::<usize>() / q.troops(&w).len().max(1), v.camps, v.meals, v.watched, v.found.map_or("null".into(), |t| format!("{t:.0}")), v.in_sight, v.trailed, caught.unwrap_or_default());
        let rounds: u32 = q.men.iter().map(|m| m.body.as_ref().unwrap().shots).sum();
        println!(
            "BATTLE {{\"round\":{round:.2},\"near_s\":{near_s:.0},\"seed\":{seed},\"n\":{n},\"smart\":\"{smart}\",\"men\":{men},\"hunters\":{hunters},\"t\":{t:.0},\"men_left\":{},\"hunters_left\":{},\"first_dead\":{},\"men_then\":{},\"men_at\":{at:?},\"hunters_at\":{felled:?},\"friendly\":{},\"rounds\":{rounds},\"turns\":{},\"trails\":{},\"cold\":{},\"charges\":{},\"huddles\":{},\"sorties\":{},\"retreats\":{},\"mends\":{},\"pulses\":[{},{}],\"greens\":[{},{},{}],\"bites\":{},\"vanished\":{},\"beasts\":[{}],\"wild\":[{wild0},{}],\"slow\":{slow:.1},{watch},\"causes\":{causes:?}}}",
            q.troops(&w).len(), w.killer_ids.len(), first_dead.map_or("null".into(), |v| format!("{v:.0}")), if first_dead.is_some() { men_then } else { q.troops(&w).len() }, w.muster.friendly, q.pack.turns, q.pack.trails, q.pack.cold, q.pack.charges, q.pack.huddles, q.pack.sorties, q.pack.retreats, q.pack.mends, y.pulse_hits, y.pulses, y.green_hits, y.near_hits, y.greens, y.bites, y.vanished,
            w.muster.beasts.iter().map(|&id| w.get(id).map_or("0".into(), |c| format!("{:.2}", c.health / c.max_health()))).collect::<Vec<String>>().join(","),
            w.creatures.iter().filter(|c| c.alive).count()
        );
    }
    println!("STEP parts (s): {:?}", spent.map(|p| p as i32));
    println!("{tries} battles in {:.0} s", all.elapsed().as_secs_f32());
}
