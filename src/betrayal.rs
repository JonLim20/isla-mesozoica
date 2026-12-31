// The second half of the Poacher's Tale (Jon, 30 and 31 Dec 2026): the Company's camp at the portal, the handover, the betrayal, the two days of
// the manhunt, Sarah's calls and the smuggler's boat.
//   Eggs     he looks for them. A dozen commandos tinker with the portal behind a repulsor fence; one by it tells him to come back with the eggs.
//   Deliver  he has them all: he knows where the portal is, and shows them there.
//   Drawn    the fence is down, the patrols have landed, and the men come at him with their guns drawn.
//   Run      hunter killers come upon them. For ten seconds neither side has eyes for him.
//   Hunted   both look for him, for two days. Sarah calls once he has got away, and again on the second afternoon: the port, after dark.
// The men and the hunters are those of the battle room (squad.rs), and the player is one of the squad: he takes the world's place for a man as
// they do, from `player_in` to `player_out`, but moves by his own orders. A child of squad.rs. Numbers with a * are guesses to be tuned in play.
use super::*;
use crate::sim::spy::REACH;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Default, Debug, Serialize, Deserialize)]
pub enum Act {
    #[default]
    Eggs,
    Deliver,
    Drawn,
    Run,
    Hunted,
}

/// Something is said, and the game stands still for it. (The words are in assets/poacher_dialogue.json.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Scene {
    Early,
    Again,
    Handover,
    /// Sarah: lie low.
    First,
    /// Sarah: the port, tonight.
    Port,
    /// Sarah: he comes once more.
    Missed,
}

/// A gun a dead commando has dropped, 0 the revolver and 1 the rifle, and the rounds in it (Jon, 31 Dec 2026: "to be picked up for ammo, and the
/// guns themselves if not already equipped").
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dropped {
    pub x: f32,
    pub y: f32,
    pub gun: usize,
    pub rounds: u32,
}

/// How far the tale has come. Kept with the run, so anything new here needs a usual value.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Plot {
    pub act: Act,
    /// When this act began, and when they turned on him.
    pub since: f32,
    pub betrayed: f32,
    pub met: bool,
    pub scene: Option<Scene>,
    /// For how long nobody has been after him.
    calm: f32,
    pub told: bool,
    pub port_told: bool,
    /// Between these times the boat can be called; how often it has gone without him.
    pub opens: f32,
    pub closes: f32,
    pub missed: u32,
    /// His light has just gone out over the sea; and patrols still to land by the port.
    flashed: bool,
    more: u32,
    /// The guns he has taken: revolver, rifle.
    pub owns: [bool; 2],
    /// The wrecks he has come upon.
    pub seen: Vec<usize>,
}

/// What the squad must know of the tale. None in the battle room.
#[derive(Clone, Default)]
pub struct Endgame {
    pub(super) drawn: bool,
    truce: bool,
    /// The groups that keep to the port, and which of the places to sweep that is.
    pub holds: Vec<usize>,
    port: Option<usize>,
}

/// The Company's camp and what else belongs to the tale only. Worked out from the island, never saved.
#[derive(Clone)]
pub struct Camp {
    pub at: (f32, f32),
    pub up: bool,
    /// (only pictures: they are no part of the island until they turn on him)
    pub men: Vec<Box<Spy>>,
    pub guard: usize,
    pub wrecks: Vec<Wreck>,
}

#[derive(Clone, Copy)]
pub struct Wreck {
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub boat: bool,
}

/// What E does for him here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does {
    Talk,
    Signal,
}

/// The fence round the portal*, and how near the man by it he can speak to him*.
pub const FENCE: f32 = 215.0;
const SPEAKS: f32 = 75.0;
const MEN: usize = 12;
/// The commandos come at him for so long*, and stop so far off*; then he has ten seconds (Jon).
pub const DRAWS: f32 = 3.5;
const STOPS: f32 = 105.0;
pub const TO_RUN: f32 = 10.0;
/// Hunters that come upon them, and from the far sides (as in the battle room).
/// As the ten seconds end, a commando this near who has him in the open saw where he went*.
const SIGHT: f32 = 450.0;
const HUNTERS: (usize, usize) = (2, LATE);
/// Sarah calls once nobody has been after him for so long*, so far from the portal*.
const UNSEEN: f32 = 6.0;
const AWAY: f32 = 800.0;
/// Her second call: in the afternoon (a day begins at six), at the soonest so long after the betrayal; and in any case so long later.
const AFTERNOON: f32 = (15.0 - 6.0) / 24.0;
const LIES_LOW: f32 = DAY_SECONDS * 20.0 / 24.0;
const AT_LAST: f32 = DAY_SECONDS * 3.0 / 24.0;
/// Dark enough for the boat, which comes so long after his signal and waits so long; and how far off his light draws who is after him.
const DARK: f32 = 0.4;
pub const BOAT_TAKES: f32 = 90.0;
pub const BOAT_WAITS: f32 = 60.0;
const LIGHT_SHOWS: f32 = 1500.0;
/// The boat comes this often.
pub const TRIES: u32 = 2;
/// What a dead commando still has in his guns: revolver, rifle.
const LEFT: [(u32, u32); 2] = [(1, 3), (3, 10)];
const MOST_LEFT: usize = 80;

fn dawn_after(t: f32) -> f32 {
    ((t / DAY_SECONDS).floor() + 1.0) * DAY_SECONDS
}

impl Plot {
    fn turns(&mut self, act: Act, now: f32) {
        (self.act, self.since) = (act, now);
    }
    /// The boat has gone, or was never called: the next night, if there is one.
    pub(in crate::sim) fn misses(&mut self, now: f32) {
        self.missed += 1;
        self.opens = self.closes.max(now);
        self.closes = dawn_after(self.opens + 1.0);
        if self.missed < TRIES {
            (self.scene, self.more) = (Some(Scene::Missed), 2);
        }
    }
}

impl Spy {
    pub fn plot(&self) -> Option<&Plot> {
        self.tale().map(|t| &t.plot)
    }
    pub(in crate::sim) fn plot_mut(&mut self) -> Option<&mut Plot> {
        self.kit.bag.as_mut()?.tale.as_mut().map(|t| &mut t.plot)
    }
}

impl Squad {
    /// Neither side has eyes for him yet.
    pub(super) fn truce(&self) -> bool {
        self.tale.as_ref().map_or(false, |t| t.truce)
    }
    /// Whether man `i` is the player himself.
    pub(super) fn is_player(&self, i: usize) -> bool {
        self.tale.is_some() && self.men[i].player.is_some()
    }
}

impl World {
    /// A battle to be looked on at, and not the end of the Poacher's Tale.
    pub fn battle_room(&self) -> bool {
        self.squad.as_ref().map_or(false, |q| q.tale.is_none())
    }

    // ---------------------------------------------------------------- the player among them

    /// He joins them for their part of a step, with what is the island's.
    pub(in crate::sim) fn player_in(&mut self) {
        if !self.squad.as_ref().map_or(false, |q| q.tale.is_some()) {
            return;
        }
        let Some(mut s) = self.spy.take() else { return self.end_battle() };
        let q = self.squad.as_mut().unwrap();
        hand_over(&mut q.common, &mut s);
        let p = q.player().unwrap();
        q.men[p].body = Some(s);
    }

    pub(in crate::sim) fn player_out(&mut self) {
        let Some(q) = self.squad.as_mut().filter(|q| q.tale.is_some()) else { return };
        let p = q.player().unwrap();
        let Some(mut s) = q.men[p].body.take() else { return };
        hand_over(&mut q.common, &mut s);
        s.cues.extend(q.heard.as_mut().map_or(Vec::new(), std::mem::take));
        self.spy = Some(s);
    }

    /// The player's part of the squad's step: he has moved already.
    pub(super) fn player_acts(&mut self, q: &mut Squad, i: usize, dt: f32) {
        let id = q.men[i].id;
        self.man_in(q, i);
        let s = self.spy.as_ref().unwrap();
        if s.dodge_t > 0.0 {
            self.muster.rolls.push(id);
        }
        if s.missed_by() > 0.0 {
            self.muster.low.push((id, s.missed_by()));
        }
        for d in &s.dazed {
            if self.stunned.iter().all(|z| z.0 != d.0) {
                self.stunned.push(*d);
            }
        }
        self.marks_steps(q.pack.track(id), dt);
        self.man_out(q, i);
        self.treads_on(q, id);
    }

    /// Spiteful animals go on tracking him, as without the men.
    pub(in crate::sim) fn player_resented(&mut self, q: &mut Squad, dt: f32) {
        let Some(p) = q.player().filter(|&p| q.tale.is_some() && !q.truce() && q.men[p].body.as_ref().map_or(false, |s| s.end.is_none())) else { return };
        let Some(mut h) = self.hunt.take() else { return };
        let id = q.men[p].id;
        self.man_in(q, p);
        q.pack.track(id).lends(&mut h);
        self.bears_grudges(&mut h, dt);
        q.pack.track(id).lends(&mut h);
        self.man_out(q, p);
        self.hunt = Some(h);
    }

    /// The fence is down and they come at him, guns drawn. They don't shoot.
    pub(super) fn men_draw_near(&mut self, q: &mut Squad, dt: f32) {
        let Some(him) = q.player().and_then(|p| self.get(q.men[p].id)).map(|c| (c.x, c.y)) else { return };
        for i in 0..q.men.len() {
            if q.men[i].player.is_some() || q.men[i].body.as_ref().map_or(true, |s| s.end.is_some()) {
                continue;
            }
            let near = q.men[i].team < q.watch.portal;
            self.man_in(q, i);
            let s = self.spy.as_ref().unwrap();
            let (d, a) = (dist(s.x, s.y, him.0, him.1), (him.1 - s.y).atan2(him.0 - s.x));
            let mut o = Orders { tool: Some(Tool::Rifle), ..Default::default() };
            if near {
                o.look = Some(him);
                if d > STOPS {
                    o.go = (a.cos(), a.sin());
                }
            }
            self.move_spy(&o, dt);
            self.man_out(q, i);
        }
    }

    // ---------------------------------------------------------------- the camp

    /// Where the camp stands and the wrecks lie, for this island.
    fn lays_camp(&mut self) {
        let (Some(p), Some(me)) = (self.nav.as_ref().and_then(|n| n.ruins.portal), self.spy.as_deref().cloned()) else { return };
        let mut rng = Rng::new(self.terrain.seed as u64 * 71 + 1231);
        let act = me.plot().map_or(Act::Hunted, |t| t.act);
        let up = act <= Act::Deliver;
        // (the one he can speak to stands by the fence, to the south if there is room)
        let by = (0..24).map(|k| std::f32::consts::FRAC_PI_2 + (k + 1) as f32 / 2.0 * 0.26 * if k % 2 == 0 { 1.0 } else { -1.0 }).find(|a| [FENCE - 26.0, FENCE + 14.0, FENCE + 45.0].iter().all(|r| self.roomy(p.x + a.cos() * r, p.y + a.sin() * r, 12.0))).unwrap_or(std::f32::consts::FRAC_PI_2);
        let mut spots = vec![(p.x + by.cos() * (FENCE - 26.0), p.y + by.sin() * (FENCE - 26.0))];
        for _ in 0..4000 {
            let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.range(62.0, 175.0));
            let at = (p.x + a.cos() * r, p.y + a.sin() * r);
            if spots.len() < MEN && self.roomy(at.0, at.1, 10.0) && spots.iter().all(|q| dist(q.0, q.1, at.0, at.1) > 30.0) {
                spots.push(at);
            }
        }
        let men = if !up { Vec::new() } else { spots.iter().enumerate().map(|(n, &at)| {
            let from = (at.1 - p.y).atan2(at.0 - p.x);
            // (half of them work at the portal, the rest look out)
            let works = n > 0 && n % 2 == 0;
            let mut s = me.copy_of_him(0xC000_0000 + n as u32, at, if works { from + std::f32::consts::PI } else { from });
            s.kit.bag = None;
            s.tool = Tool::Rifle;
            s.stance = if works && n % 4 == 0 { Stance::Crouched } else { Stance::Standing };
            (s.end, s.fate) = (None, String::new());
            s
        }).collect() };
        let mut wrecks: Vec<Wreck> = Vec::new();
        for _ in 0..20000 {
            let boat = wrecks.len() >= 3;
            if wrecks.len() == 5 {
                break;
            }
            let (x, y) = (rng.range(500.0, WORLD_W - 500.0), rng.range(500.0, WORLD_H - 500.0));
            let shore = || (0..8).any(|k| { let a = k as f32 * 0.785; !self.terrain.is_land(x + a.cos() * 110.0, y + a.sin() * 110.0) });
            if self.roomy(x, y, 45.0) && self.terrain.depth_at(x, y) <= 0.0 && !self.drinkable_at(x, y) && dist(x, y, p.x, p.y) > 1200.0 && wrecks.iter().all(|w| dist(w.x, w.y, x, y) > 2200.0) && (!boat || shore()) {
                wrecks.push(Wreck { x, y, a: rng.range(0.0, std::f32::consts::TAU), boat });
            }
        }
        self.camp = Some(Box::new(Camp { at: (p.x, p.y), up, men, guard: 0, wrecks }));
        if up {
            // (whatever was there before: nests and eggs to the outside of the fence)
            let out = |x: &mut f32, y: &mut f32| {
                let d = dist(*x, *y, p.x, p.y);
                if d < FENCE + 20.0 {
                    let a = (*y - p.y).atan2(*x - p.x);
                    (*x, *y) = (p.x + a.cos() * (FENCE + 25.0), p.y + a.sin() * (FENCE + 25.0));
                }
            };
            self.nests.iter_mut().for_each(|n| out(&mut n.x, &mut n.y));
            if let Some(t) = self.spy.as_mut().and_then(|s| s.kit.bag.as_mut()?.tale.as_mut()) {
                t.eggs.iter_mut().for_each(|e| out(&mut e.x, &mut e.y));
            }
        }
    }

    /// The fence turns away whatever comes to it, him too; and the men go about their work.
    fn camp_stands(&mut self) {
        let Some(mut k) = self.camp.take() else { return };
        if k.up {
            let (x, y) = k.at;
            let mut near = Vec::new();
            self.creature_grid.query(x, y, FENCE + 70.0, &mut near);
            for &j in &near {
                let c = &mut self.creatures[j as usize];
                let (r, d) = (FENCE + c.radius(), dist(c.x, c.y, x, y));
                if d >= r {
                    continue;
                }
                let a = (c.y - y).atan2(c.x - x);
                (c.x, c.y) = (x + a.cos() * r, y + a.sin() * r);
                // (whatever it wanted on the other side: round it)
                let (gx, gy) = (c.tx - c.x, c.ty - c.y);
                if gx * a.cos() + gy * a.sin() < 0.0 {
                    let side = if a.cos() * gy - a.sin() * gx >= 0.0 { 1.0 } else { -1.0 };
                    let b = a + side * 0.45;
                    (c.tx, c.ty) = (x + b.cos() * (r + 40.0), y + b.sin() * (r + 40.0));
                }
                let c = *c;
                if let Some(s) = self.spy.as_mut().filter(|s| s.id == c.id) {
                    (s.x, s.y) = (c.x, c.y);
                }
            }
            // (nothing to eat for them in there, so that none starves at the fence)
            if self.step_count % 300 == 0 {
                self.plants.iter_mut().filter(|q| dist(q.x, q.y, x, y) < FENCE).for_each(|q| q.food = 0.0);
            }
            let him = self.spy.as_ref().map_or((0.0, 0.0), |s| (s.x, s.y));
            for (n, m) in k.men.iter_mut().enumerate() {
                let from = (m.y - y).atan2(m.x - x);
                let d = dist(m.x, m.y, him.0, him.1);
                m.aim = if d < if n == k.guard { 420.0 } else { 190.0 } { (him.1 - m.y).atan2(him.0 - m.x) } else if n > 0 && n % 2 == 0 { from + std::f32::consts::PI } else { from + 0.7 * (self.time * 0.21 + n as f32 * 1.7).sin() };
            }
        }
        self.camp = Some(k);
    }

    /// How far a shot in direction `a` flies before the fence stops it.
    pub(in crate::sim) fn fence_stops(&self, x: f32, y: f32, a: f32) -> Option<f32> {
        let k = self.camp.as_ref().filter(|k| k.up)?;
        let (dx, dy) = (k.at.0 - x, k.at.1 - y);
        let along = dx * a.cos() + dy * a.sin();
        let off = dy * a.cos() - dx * a.sin();
        (along > 0.0 && off.abs() < FENCE).then(|| (along - (FENCE * FENCE - off * off).sqrt()).max(0.0))
    }

    // ---------------------------------------------------------------- what he does

    /// What E would do for the tale where he stands.
    pub fn tale_does(&self, s: &Spy) -> Option<Does> {
        let t = s.plot()?;
        if s.end.is_some() || s.kit.asleep || s.kit.up.is_some() || s.swimming {
            return None;
        }
        if t.act <= Act::Deliver {
            let k = self.camp.as_ref().filter(|k| k.up)?;
            return k.men.get(k.guard).filter(|m| dist(m.x, m.y, s.x, s.y) < SPEAKS).map(|_| Does::Talk);
        }
        (self.at_dock(s) && self.boat_hears(t) && s.boat.is_none()).then_some(Does::Signal)
    }

    fn at_dock(&self, s: &Spy) -> bool {
        self.berth().map_or(false, |b| dist(b.0 .0, b.0 .1, s.x, s.y) < 60.0)
    }

    fn boat_hears(&self, t: &Plot) -> bool {
        t.port_told && (t.opens..t.closes).contains(&self.time) && sleep::night_depth(self.time_of_day()) > DARK
    }

    pub fn tale_prompt(&self, s: &Spy) -> Option<String> {
        match self.tale_does(s) {
            Some(Does::Talk) => Some(if s.plot()?.act == Act::Deliver { "[E] Show him the eggs" } else { "[E] Speak to the commando" }.into()),
            Some(Does::Signal) => Some("[E] Flash your light out to sea".into()),
            None => (s.plot()?.port_told && s.boat.is_none() && self.at_dock(s)).then(|| "Too light yet. Signal the boat after dark.".into()),
        }
    }

    pub fn tale_focus(&self, s: &Spy) -> Option<(Vec<(f32, f32, f32)>, &'static str)> {
        Some(match self.tale_does(s)? {
            Does::Talk => { let k = self.camp.as_ref()?; let m = &k.men[k.guard]; (vec![(m.x, m.y, 16.0)], "Commando") }
            Does::Signal => { let b = self.berth()?.0; (vec![(b.0, b.1, 24.0)], "Signal") }
        })
    }

    pub(in crate::sim) fn tale_hands(&mut self, s: &mut Spy, o: &mut Orders) {
        if !o.interact || s.plot().is_none() {
            return;
        }
        let Some(does) = self.tale_does(s) else { return };
        o.interact = false;
        let now = self.time;
        match does {
            Does::Talk => {
                let t = s.plot_mut().unwrap();
                t.scene = Some(if t.act == Act::Deliver { Scene::Handover } else if t.met { Scene::Again } else { Scene::Early });
            }
            Does::Signal => {
                s.boat = Some(Boat { air: false, comes: now + BOAT_TAKES, leaves: now + BOAT_TAKES + BOAT_WAITS, told: 0 });
                s.plot_mut().unwrap().flashed = true;
                s.cue("weapon_switch", 0.5);
                s.note("You flash your light out to sea. Somewhere out there an engine starts.");
            }
        }
    }

    /// He takes up a dropped gun as he passes, if he has none like it, or its rounds as far as he has room for them. Only the player does, or his stand-in.
    pub(in crate::sim) fn takes_guns(&mut self, s: &mut Spy) {
        if self.dropped.is_empty() || s.kit.asleep || s.kit.up.is_some() || !(s.tale().is_some() || self.muster.player == Some(s.id) || self.commando.as_ref().map_or(false, |k| k.id != s.id)) {
            return;
        }
        let owns = |s: &Spy, g: usize| s.plot().map_or(true, |p| p.owns[g]);
        let wants = |s: &Spy, d: &Dropped| !owns(s, d.gun) || s.ammo_for(d.gun) < GUNS[d.gun].most;
        let Some(k) = self.dropped.iter().position(|d| wants(s, d) && dist(d.x, d.y, s.x, s.y) < REACH && !self.wall_between(d.x, d.y, s.x, s.y)) else { return };
        let d = self.dropped[k];
        let (g, name) = (d.gun, GUNS[d.gun].name.to_lowercase());
        let n = d.rounds.min(GUNS[g].most.saturating_sub(s.ammo_for(g)));
        if owns(s, g) {
            s.spare[g] += n;
            s.note(format!("{n} {name} round{} from a dropped {name}.", if n == 1 { "" } else { "s" }));
        } else {
            s.plot_mut().unwrap().owns[g] = true;
            s.loaded[g] += n;
            s.note(format!("You take the {name}, with {n} round{} in it. [{}] to hold it.", if n == 1 { "" } else { "s" }, if g == 0 { 9 } else { 0 }));
        }
        s.cue("ammo_pickup", 0.7);
        // (an empty gun that he has already is of no use to him)
        if n == d.rounds { self.dropped.remove(k); } else { self.dropped[k].rounds -= n; }
    }

    /// The last word of a scene has been said.
    pub fn scene_over(&mut self) {
        let now = self.time;
        let Some(t) = self.spy.as_mut().and_then(|s| s.plot_mut()) else { return };
        match t.scene.take() {
            Some(Scene::Early | Scene::Again) => t.met = true,
            Some(Scene::Handover) => self.betrays(),
            Some(Scene::First) => t.told = true,
            Some(Scene::Port) => {
                t.port_told = true;
                // (tonight: until the dawn after the coming dark)
                (t.opens, t.closes, t.more) = (now, dawn_after(now), 1);
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- how it goes on

    /// The tale's part of a step, before he moves.
    pub(in crate::sim) fn tale_step(&mut self, dt: f32) {
        let Some(t) = self.spy.as_ref().filter(|s| s.end.is_none()).and_then(|s| s.plot()).cloned() else { return };
        if self.camp.is_none() {
            self.lays_camp();
        }
        self.camp_stands();
        self.comes_upon_wrecks();
        let now = self.time;
        let gone = now - t.since;
        match t.act {
            Act::Eggs | Act::Deliver => return,
            Act::Drawn if gone >= DRAWS => self.hunters_land(),
            Act::Run if gone >= TO_RUN => self.hue_and_cry(),
            Act::Hunted => self.lies_low(t, dt),
            _ => {}
        }
        // (what the squad has to know of it)
        let act = self.spy.as_ref().and_then(|s| s.plot()).map_or(Act::Hunted, |t| t.act);
        let him = self.spy.as_ref().map(|s| s.id);
        if let Some(e) = self.squad.as_mut().and_then(|q| q.tale.as_mut()) {
            (e.drawn, e.truce) = (act == Act::Drawn, act < Act::Hunted);
            self.muster.spared = him.filter(|_| e.truce);
        }
    }

    fn comes_upon_wrecks(&mut self) {
        let (Some(k), Some(s)) = (self.camp.as_ref(), self.spy.as_ref()) else { return };
        let seen = &s.plot().unwrap().seen;
        let Some(n) = (0..k.wrecks.len()).find(|n| !seen.contains(n) && dist(k.wrecks[*n].x, k.wrecks[*n].y, s.x, s.y) < 260.0 && self.spy_sees(k.wrecks[*n].x, k.wrecks[*n].y, 20.0)) else { return };
        let boat = k.wrecks[n].boat;
        let s = self.spy.as_mut().unwrap();
        s.plot_mut().unwrap().seen.push(n);
        s.note(if boat { "A wrecked boat, with the Company's mark on it. Something tore the hull open." } else { "A wrecked helicopter, with the Company's mark on it. Something brought it down." });
    }

    /// Nobody has him in sight, or is on his heels.
    fn unpursued(&self) -> bool {
        let Some(s) = self.spy.as_ref() else { return false };
        let men = self.squad.as_ref().map_or(false, |q| q.men.iter().any(|m| m.body.as_ref().map_or(false, |b| b.end.is_none()) && m.mind.foes.iter().any(|f| f.id == s.id && m.mind.t - f.at < 4.0)));
        !men && !self.killer_on_him() && !self.killer_in_touch() && s.strikes.is_empty() && !s.aware && !s.kit.asleep && s.hurt > 4.0
    }

    fn lies_low(&mut self, t: Plot, dt: f32) {
        let now = self.time;
        let at = self.spy.as_ref().map_or((0.0, 0.0), |s| (s.x, s.y));
        let calm = if self.unpursued() { t.calm + dt } else { 0.0 };
        let far = self.nav.as_ref().and_then(|n| n.ruins.portal).map_or(true, |p| dist(p.x, p.y, at.0, at.1) > AWAY);
        // the first afternoon that is late enough
        let first = t.betrayed + LIES_LOW;
        let due = first + (AFTERNOON - (first / DAY_SECONDS).fract()).rem_euclid(1.0) * DAY_SECONDS;
        let boat = self.spy.as_ref().and_then(|s| s.boat);
        let missed = t.port_told && boat.is_none() && t.missed < TRIES && now >= t.closes;
        let calls = if t.scene.is_some() { None } else if !t.told { (calm > UNSEEN && far).then_some(Scene::First) } else if !t.port_told { (now > due && (calm > UNSEEN || now > due + AT_LAST)).then_some(Scene::Port) } else { None };
        {
            let s = self.spy.as_mut().unwrap();
            if calls.is_some() && std::mem::take(&mut s.kit.asleep) {
                s.cue("sleep_wake", 0.6);
            }
            let p = s.plot_mut().unwrap();
            p.calm = calm;
            if missed {
                p.misses(now);
            }
            if calls.is_some() {
                p.scene = calls;
            }
            if calls.is_some() || missed {
                s.cue("radio_call", 0.6);
            }
        }
        if t.flashed {
            self.spy.as_mut().unwrap().plot_mut().unwrap().flashed = false;
            self.light_shows(at);
        }
        if t.more > 0 && self.port_patrol(at) {
            self.spy.as_mut().unwrap().plot_mut().unwrap().more -= 1;
        }
        self.keeps_port();
        if self.spy.as_ref().and_then(|s| s.plot()).map_or(false, |p| p.missed >= TRIES) {
            let s = self.spy.as_mut().unwrap();
            let id = s.id;
            s.boat = None;
            s.end = Some(End::Left);
            s.fate = "Left behind on the island".into();
            self.creatures.retain(|c| c.id != id);
            self.rebuild_index();
        }
    }

    /// Whoever is after him and near enough sees his light.
    fn light_shows(&mut self, at: (f32, f32)) {
        let Some(mut q) = self.squad.take() else { return };
        let troops = q.troops(self);
        for g in 0..q.watch.groups.len() {
            let near = troops.iter().any(|&i| q.men[i].team == g && self.get(q.men[i].id).map_or(false, |c| dist(c.x, c.y, at.0, at.1) < LIGHT_SHOWS));
            if let Some(mut t) = if near { q.watch.groups[g].tracker.take() } else { None } {
                self.tracker_hears(&mut t, killer::tracks::Word::Radio, at, 80.0, None);
                q.watch.groups[g].tracker = Some(t);
            }
        }
        if let Some(id) = q.player().map(|p| q.men[p].id) {
            self.pack_sees_fire(&mut q, id, at, LIGHT_SHOWS);
        }
        self.squad = Some(q);
    }

    /// A patrol comes down near the port, out of his sight, and keeps to it.
    fn port_patrol(&mut self, him: (f32, f32)) -> bool {
        let Some(b) = self.berth().map(|b| b.0) else { return true };
        let Some(mut q) = self.squad.take() else { return true };
        let place = (0..600).map(|_| { let (a, r) = (q.rng.range(0.0, std::f32::consts::TAU), q.rng.range(350.0, 1300.0)); (b.0 + a.cos() * r, b.1 + a.sin() * r) })
            .find(|p| self.roomy(p.0, p.1, 60.0) && !self.drinkable_at(p.0, p.1) && dist(p.0, p.1, him.0, him.1) > 1400.0);
        let came = place.map_or(false, |p| self.patrol_lands(&mut q, p)) || self.patrol_drops(&mut q);
        if came {
            let g = q.watch.groups.len() - 1;
            q.tale.as_mut().unwrap().holds.push(g);
        }
        self.squad = Some(q);
        came
    }

    /// When those that held the port are dead, the nearest group takes their place.
    fn keeps_port(&mut self) {
        if self.step_count % 600 != 0 || !self.spy.as_ref().and_then(|s| s.plot()).map_or(false, |p| p.port_told) {
            return;
        }
        let (Some(b), Some(mut q)) = (self.berth().map(|b| b.0), self.squad.take()) else { return };
        let on: Vec<(usize, f32)> = q.troops(self).into_iter().filter(|&i| !q.men[i].nerve.runs).filter_map(|i| self.get(q.men[i].id).map(|c| (q.men[i].team, dist(c.x, c.y, b.0, b.1)))).collect();
        let e = q.tale.as_mut().unwrap();
        e.holds.retain(|g| on.iter().any(|o| o.0 == *g));
        if e.holds.is_empty() {
            e.holds.extend(on.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|o| o.0));
        }
        self.squad = Some(q);
    }

    /// Where group `g` keeps to, if it holds the port: which of the places to sweep.
    pub(super) fn port_beat(&self, q: &mut Squad, g: usize) -> Option<usize> {
        let e = q.tale.as_ref().filter(|e| e.holds.contains(&g))?;
        if let Some(b) = e.port {
            return Some(b);
        }
        let at = self.berth()?.0;
        // (on land by the dock)
        let near = (0..240).map(|k| { let (a, r) = (k as f32 * 2.4, 60.0 + k as f32 * 2.5); (at.0 + a.cos() * r, at.1 + a.sin() * r) }).find(|p| self.roomy(p.0, p.1, 20.0) && !self.drinkable_at(p.0, p.1))?;
        q.watch.beats.push((near, -1e4));
        let b = q.watch.beats.len() - 1;
        q.tale.as_mut().unwrap().port = Some(b);
        Some(b)
    }

    // ---------------------------------------------------------------- they turn on him

    /// A squad with nobody in it but him.
    fn a_squad(&mut self) -> Option<Box<Squad>> {
        let p = self.nav.as_ref().and_then(|n| n.ruins.portal)?;
        self.commando = None;
        self.muster = Muster::default();
        let s = self.spy.as_mut()?;
        let (id, at) = (s.id, (s.x, s.y));
        let mut common = s.copy_of_him(id, at, 0.0);
        common.kit.bag = None;
        common.shocked = 0.0;
        let mut rng = Rng::new(self.terrain.seed as u64 * 977 ^ self.time.to_bits() as u64);
        let him = Man { id, body: None, team: 0, mind: Mind::new(id as u64, &[]), nerve: Nerve::new(&mut rng, 0.0), player: Some(Default::default()) };
        self.muster.ids.push(id);
        self.muster.player = Some(id);
        self.muster.packs = true;
        let setup = Setup { men: MEN, near: HUNTERS.0, late: HUNTERS.1, beasts: false, wild: true, patrols: true, player: true, smart: (true, true), night: false };
        let mut pack = Pack::default();
        pack.smart = true;
        // (his footprints so far are among those the squad keeps)
        if self.hunt.is_none() {
            self.begin_hunt();
        }
        if let Some(h) = self.hunt.as_mut() {
            pack.track(id).lends(h);
        }
        let mut watch = Watch::default();
        watch.portal = MEN.div_ceil(MOST);
        Some(Box::new(Squad { men: vec![him], pack, smart: true, setup, told: Vec::new(), known: Default::default(), relief: Default::default(), paths: Vec::new(), path_t: 0.0, returns: false, dead_t: 0.0, poachers: 1, heard: Some(Vec::new()), common, calls: Vec::new(), watch, first: Vec::new(), from: (p.x, p.y), began: self.time, rng, tale: Some(Endgame::default()) }))
    }

    /// One more of them: a new man at `at`, or the one that animal `id` is.
    fn joins(&mut self, q: &mut Squad, id: Option<u32>, at: (f32, f32), aim: f32, team: usize, owed: f32) -> usize {
        let id = id.unwrap_or_else(|| {
            let c = self.a_mans_body(at);
            self.creatures.push(c);
            self.rebuild_index();
            c.id
        });
        self.names.insert(id, format!("Commando {}", q.men.len()));
        self.muster.ids.push(id);
        let mut body = q.common.copy_of_him(id, at, aim);
        (body.end, body.fate) = (None, String::new());
        let him = self.spy.replace(body);
        self.room_refill();
        let mut body = std::mem::replace(&mut self.spy, him);
        if let Some(s) = body.as_mut() {
            // (whatever was chosen for the testing room)
            for g in 0..GUNS.len() {
                (s.loaded[g], s.spare[g]) = (GUNS[g].holds, GUNS[g].most - GUNS[g].holds);
            }
        }
        let mut mind = Mind::new(id as u64 * 7919, &[]);
        mind.aim = aim;
        q.men.push(Man { id, body, team, mind, nerve: Nerve::new(&mut q.rng, owed), player: None });
        q.men.len() - 1
    }

    /// The eggs shown, his services no longer required: the fence goes down and the men at the portal come at him; and the patrols have landed.
    fn betrays(&mut self) {
        let now = self.time;
        if self.camp.is_none() {
            self.lays_camp();
        }
        let Some(mut q) = self.a_squad() else { return };
        let men: Vec<((f32, f32), f32)> = self.camp.as_mut().map_or(Vec::new(), |k| { k.up = false; std::mem::take(&mut k.men).iter().map(|m| ((m.x, m.y), m.aim)).collect() });
        let from = q.from;
        for (n, (at, aim)) in men.into_iter().enumerate() {
            let owed = q.rng.range(0.5, 2.5);
            self.joins(&mut q, None, at, aim, n / MOST, owed);
        }
        self.patrols_land(&mut q, from);
        self.squad = Some(q);
        if let Some(s) = self.spy.as_mut() {
            let p = s.plot_mut().unwrap();
            p.turns(Act::Drawn, now);
            p.betrayed = now;
            s.cue("locator_on", 0.8);
        }
    }

    fn patrols_land(&mut self, q: &mut Squad, from: (f32, f32)) {
        let mut rng = Rng::new(q.rng.below(1 << 30) as u64);
        let portal = q.watch.portal;
        for (g, at) in self.patrol_places(from, &mut rng).into_iter().enumerate() {
            let mut spots: Vec<(f32, f32)> = Vec::new();
            for _ in 0..600 {
                let p = (at.0 + rng.range(-110.0, 110.0), at.1 + rng.range(-110.0, 110.0));
                if spots.len() < PATROL && self.roomy(p.0, p.1, 10.0) && spots.iter().all(|o| dist(o.0, o.1, p.0, p.1) > 26.0) {
                    spots.push(p);
                }
            }
            let owed = rng.range(1.0, 3.8);
            for p in spots {
                self.joins(q, None, p, rng.range(0.0, std::f32::consts::TAU), portal + g, owed);
            }
        }
        let groups = q.men.iter().map(|m| m.team + 1).max().unwrap_or(0).max(portal);
        q.watch.groups = vec![Default::default(); groups];
    }

    /// Hunter killers come upon them from the far side of the portal, and more from the far sides of the island.
    fn hunters_land(&mut self) {
        let now = self.time;
        let (Some(mut q), Some(him)) = (self.squad.take(), self.spy.as_ref().map(|s| (s.x, s.y))) else { return };
        let p = q.from;
        let a = (p.1 - him.1).atan2(p.0 - him.0);
        let mut first: Vec<(f32, f32)> = Vec::new();
        for k in 0..1500 {
            let wide = if k < 700 { 1.2 } else { 1.9 };
            let (a, r) = (a + q.rng.range(-wide, wide), q.rng.range(390.0, 540.0));
            let at = (p.0 + a.cos() * r, p.1 + a.sin() * r);
            if first.len() < HUNTERS.0 && self.roomy(at.0, at.1, 16.0) && first.iter().all(|f| dist(f.0, f.1, at.0, at.1) > 260.0) {
                first.push(at);
            }
        }
        self.pack_lands(HUNTERS.0 + HUNTERS.1, p, &first, q.rng.below(1 << 30) as u64);
        q.first = self.killer_ids[..first.len().min(self.killer_ids.len())].to_vec();
        q.known.1 = self.killer_ids.clone();
        q.began = now;
        // (the men have heard it: that is where they turn)
        for (id, at) in q.first.iter().zip(&first) {
            q.calls.push((*id, at.0, at.1, now));
        }
        for g in 0..q.watch.groups.len() {
            q.watch.groups[g] = self.a_group(&mut q);
        }
        self.squad = Some(q);
        let s = self.spy.as_mut().unwrap();
        s.plot_mut().unwrap().turns(Act::Run, now);
    }

    /// Ten seconds on: everybody is after him.
    fn hue_and_cry(&mut self) {
        let now = self.time;
        let Some(c) = self.spy.as_ref().and_then(|s| self.get(s.id)).copied() else { return };
        self.spy.as_mut().unwrap().plot_mut().unwrap().turns(Act::Hunted, now);
        let Some(mut q) = self.squad.take() else { return };
        // (whoever still has him before his eyes tells the rest; else they know where he stood, and which way he ran)
        let from = q.from;
        let seen = q.troops(self).into_iter().filter_map(|i| self.get(q.men[i].id)).any(|m| dist(m.x, m.y, c.x, c.y) < SIGHT && !self.wall_between(m.x, m.y, c.x, c.y));
        let (at, head, about) = if seen { ((c.x, c.y), c.vy.atan2(c.vx), 200.0) } else {
            let a = (c.y - from.1).atan2(c.x - from.0);
            ((from.0 + a.cos() * FENCE, from.1 + a.sin() * FENCE), a, 500.0)
        };
        for g in 0..q.watch.portal.min(q.watch.groups.len()) {
            if let Some(mut t) = q.watch.groups[g].tracker.take() {
                self.tracker_hears(&mut t, killer::tracks::Word::Radio, at, about, Some(head));
                q.watch.groups[g].tracker = Some(t);
            }
        }
        q.watch.last = Some((at, now));
        self.squad = Some(q);
    }

    /// A commando who has died has dropped his guns beside him.
    pub(in crate::sim) fn drops_guns(&mut self, x: f32, y: f32) {
        let mut rng = Rng::new(((x.to_bits() as u64) << 32 | y.to_bits() as u64) ^ self.step_count);
        for (gun, (least, most)) in LEFT.into_iter().enumerate() {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let at = (x + a.cos() * 19.0, y + a.sin() * 19.0);
            let (x, y) = if self.terrain.is_land(at.0, at.1) && !self.wall_between(x, y, at.0, at.1) { at } else { (x, y) };
            if self.dropped.len() >= MOST_LEFT {
                self.dropped.remove(0);
            }
            self.dropped.push(Dropped { x, y, gun, rounds: least + rng.below((most - least + 1) as usize) as u32 });
        }
    }
}

impl World {
    /// For pictures (ISLA_SPY=tale-<what>): the camp early on (`camp`), the handover (`eggs`), the men with guns drawn (`drawn`), RUN (`run`),
    /// the hunt a while later (`hunt`), dropped guns (`guns`), Sarah's calls (`first`, `port`, `missed`), his light (`signal`), the boat (`boat`), the
    /// map with the port (`map`), and a wreck (`wreck`, `wreck-boat`).
    pub fn stage_tale(&mut self, what: &str) {
        let still = Orders::default();
        let steps = |w: &mut World, secs: f32| (0..(secs * 60.0) as usize).for_each(|_| w.spy_frame(&still, 1.0 / 60.0, || false));
        steps(self, 0.1);
        let Some(k) = self.camp.clone() else { return };
        let put = |w: &mut World, x: f32, y: f32| {
            let s = w.spy.as_mut().unwrap();
            (s.x, s.y) = (x, y);
            s.notes.clear();
            let id = s.id;
            if let Some(&i) = w.index.get(&id) {
                (w.creatures[i].x, w.creatures[i].y) = (x, y);
            }
        };
        let set = |w: &mut World, scene: Scene| w.spy.as_mut().unwrap().plot_mut().unwrap().scene = Some(scene);
        if let Some(q) = what.strip_prefix("wreck") {
            if let Some(q) = k.wrecks.iter().find(|w| w.boat == !q.is_empty()) {
                put(self, q.x + 90.0, q.y + 50.0);
                self.spy.as_mut().unwrap().aim = std::f32::consts::PI + 0.5;
            }
            return;
        }
        let g = &k.men[k.guard];
        let a = (g.y - k.at.1).atan2(g.x - k.at.0);
        put(self, k.at.0 + a.cos() * (FENCE + 26.0), k.at.1 + a.sin() * (FENCE + 26.0));
        self.spy.as_mut().unwrap().aim = a + std::f32::consts::PI;
        if what == "camp" {
            return steps(self, 0.3);
        }
        let t = self.spy.as_mut().unwrap().kit.bag.as_mut().unwrap().tale.as_mut().unwrap();
        t.got = 6;
        t.blood = t.wants.iter().flat_map(|w| (0..w.1).map(|_| crate::sim::spy::poach::Blood { sp: w.0, ..Default::default() })).collect();
        steps(self, 0.2);
        set(self, Scene::Handover);
        if what == "eggs" {
            return;
        }
        self.scene_over();
        let secs = std::env::var("ISLA_SECS").ok().and_then(|v| v.parse().ok());
        match what {
            "drawn" => return steps(self, secs.unwrap_or(2.5)),
            "run" => return steps(self, DRAWS + secs.unwrap_or(3.0)),
            "hunt" | "guns" => {
                steps(self, DRAWS + secs.unwrap_or(if what == "hunt" { 8.0 } else { 9.5 }));
                if what == "guns" {
                    // (away from the fight, by a wreck)
                    let q = k.wrecks[0];
                    put(self, q.x + 100.0, q.y + 60.0);
                    self.dropped = [(-50.0, -8.0, 1), (-42.0, 22.0, 0), (-75.0, 30.0, 1)].map(|d| Dropped { x: q.x + 100.0 + d.0, y: q.y + 60.0 + d.1, gun: d.2, rounds: 3 }).to_vec();
                    let s = self.spy.as_mut().unwrap();
                    s.aim = 3.0;
                    s.plot_mut().unwrap().owns = [true; 2];
                    (s.loaded, s.tool) = ([2, 7], Tool::Rifle);
                }
                return;
            }
            _ => {}
        }
        steps(self, DRAWS + 0.2);
        let now = self.time;
        let t = self.spy.as_mut().unwrap().plot_mut().unwrap();
        t.turns(Act::Hunted, now);
        (t.told, t.port_told) = (what != "first", !matches!(what, "first" | "port"));
        (t.opens, t.closes, t.missed) = (now - 1.0, now + DAY_SECONDS, (what == "missed") as u32);
        if let Some(b) = self.berth().map(|b| b.0) {
            put(self, b.0, b.1);
        }
        // (ten in the evening)
        self.time = (self.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.66;
        let now = self.time;
        match what {
            "first" => set(self, Scene::First),
            "port" => set(self, Scene::Port),
            "missed" => set(self, Scene::Missed),
            "signal" => {
                self.spy.as_mut().unwrap().boat = Some(Boat { air: false, comes: now + BOAT_TAKES + 1.0, leaves: now + BOAT_TAKES + BOAT_WAITS, told: 0 });
            }
            "boat" => self.spy.as_mut().unwrap().boat = Some(Boat { air: false, comes: now - 10.0, leaves: now + 50.0, told: 1 }),
            _ => {}
        }
    }
}

// -------------------------------------------------------------------- the manhunt in a saved run

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    id: u32,
    team: usize,
    aim: f32,
    owed: f32,
    panic: f32,
    grenades: u32,
    loaded: [u32; 2],
    spare: [u32; 2],
    bandages: u32,
    bleeding: f32,
}

/// Who is after him, as it is written down: who they are and what they carry. (What each of them had in mind isn't kept: they look for him afresh.)
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Manhunt {
    men: Vec<Kept>,
    hunters: Vec<u32>,
    split: bool,
    holds: Vec<usize>,
    dropped: Vec<Dropped>,
}

impl World {
    pub fn manhunt_out(&self) -> Option<Manhunt> {
        let q = self.squad.as_ref()?;
        let e = q.tale.as_ref()?;
        let men = q.men.iter().filter(|m| m.player.is_none()).filter_map(|m| {
            let s = m.body.as_ref().filter(|s| s.end.is_none())?;
            Some(Kept { id: m.id, team: m.team, aim: s.aim, owed: m.nerve.owed, panic: m.nerve.panic, grenades: m.nerve.grenades(), loaded: s.loaded, spare: s.spare, bandages: s.bandages, bleeding: s.bleeding })
        }).collect();
        Some(Manhunt { men, hunters: self.killer_ids.clone(), split: q.watch.split, holds: e.holds.clone(), dropped: self.dropped.clone() })
    }

    /// Takes a manhunt from a saved run up again, once he is on the island. Without one (or none that can be read) they land anew.
    pub fn manhunt_in(&mut self, m: Option<Manhunt>) {
        let Some(act) = self.spy.as_ref().and_then(|s| s.plot()).map(|t| t.act) else { return };
        self.squad = None;
        if act < Act::Drawn {
            return;
        }
        let mut m = m.unwrap_or_default();
        self.dropped = std::mem::take(&mut m.dropped);
        self.begin_hunt();
        let Some(mut q) = self.a_squad() else { return };
        for k in &m.men {
            let Some(c) = self.get(k.id).copied().filter(|c| c.alive) else { continue };
            let i = self.joins(&mut q, Some(k.id), (c.x, c.y), k.aim, k.team, k.owed);
            let n = &mut q.men[i];
            n.nerve.panic = k.panic.min(0.9);
            n.nerve.set_grenades(k.grenades);
            let b = n.body.as_mut().unwrap();
            (b.loaded, b.spare, b.bandages, b.bleeding, b.health) = (k.loaded, k.spare, k.bandages, k.bleeding, c.health);
            // (`joins` has made him whole)
            if let Some(&j) = self.index.get(&k.id) {
                self.creatures[j].health = c.health;
            }
        }
        let groups = m.men.iter().map(|k| k.team + 1).max().unwrap_or(0).max(q.watch.portal);
        q.watch.groups = vec![Default::default(); groups];
        if m.men.is_empty() {
            let from = q.from;
            self.patrols_land(&mut q, from);
        }
        // (hunters that nobody knows of any more go)
        self.creatures.retain(|c| !killer::outsized(c) || m.hunters.contains(&c.id));
        self.rebuild_index();
        q.watch.split = m.split || act == Act::Hunted;
        q.tale.as_mut().unwrap().holds = m.holds;
        if act > Act::Drawn {
            self.minds_again(&m.hunters);
            if self.killer_ids.is_empty() {
                self.pack_lands(HUNTERS.1, q.from, &[], 5);
            }
            q.known.1 = self.killer_ids.clone();
            for g in 0..q.watch.groups.len() {
                q.watch.groups[g] = self.a_group(&mut q);
            }
        }
        self.squad = Some(q);
    }
}
