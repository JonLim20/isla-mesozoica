// The testing room (Jon, 27 Dec 2026): "create a testing room with some buildings and a hunter in combat with me ... give it enough space
// to run off to recover". The edge of a settlement on the island at hand, cleared of its animals, with a hunter killer already in a fight
// with him. Round about, well out of sight, are small animals and a few bodies, for it eats to heal. Nothing here is saved, and the
// hunter's own rules are the same as in a mission. (The keys and the choice of music are in spy_ui.rs.)

use super::killer::{Glimpse, Plan, VIGOUR};
use super::*;

/// What he has in it: rounds for the revolver and for the rifle, those in them included, arrows and bandages. He sets them before it opens*
/// ("let me define my ammo numbers", Jon, 27 Dec 2026); at first 5/5 and 30/0*.
pub const PACK: [u32; 4] = [10, 30, kit::MOST_ARROWS, MOST_BANDAGES];
/// The most of each he can carry on a mission.
pub const PACK_MOST: [u32; 4] = [GUNS[0].most, GUNS[1].most, kit::MOST_ARROWS, MOST_BANDAGES];

/// Whom he fights in it: a hunter killer, the commando (commando.rs), or both.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Foes {
    #[default]
    Hunter,
    Commando,
    Both,
}

thread_local! {
    static FOES: std::cell::Cell<Foes> = const { std::cell::Cell::new(Foes::Hunter) };
    /// Whether the hunter's pulses burst and come sooner (Jon, 30 Dec 2026: "let me test it with the spy in the testing room").
    static STRONGER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The player is the Poacher in here, not the spy.
    static POACHER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CHOSEN: std::cell::Cell<[u32; 4]> = const { std::cell::Cell::new(PACK) };
    /// What the hunters of the last fight in here had learned of him: the next one knows it, until the game is closed. (None: not wanted.)
    static LEARNED: std::cell::RefCell<Option<killer::fight::plays::Book>> = const { std::cell::RefCell::new(None) };
}

/// What he is to have from now on.
pub fn stock(pack: [u32; 4]) {
    CHOSEN.set(std::array::from_fn(|k| pack[k].min(PACK_MOST[k])));
}

pub fn against(foes: Foes) {
    FOES.set(foes);
}

pub fn pulses(stronger: bool) {
    STRONGER.set(stronger);
}

pub fn plays_poacher(yes: bool) {
    POACHER.set(yes);
}

pub fn stronger() -> bool {
    STRONGER.get()
}

pub fn foes() -> Foes {
    FOES.get()
}

/// The fight in here is being left, or begun again: what they have learned is kept for the next.
pub fn remembers(w: &World) {
    if let Some(h) = &w.hunt {
        LEARNED.with(|l| *l.borrow_mut() = Some(h.book.clone()));
    }
}
/// How far off the hunter begins, and between where its food is.
const BEGINS: f32 = 250.0;
/// It has given up when it has been looking for him for so long and not fought.
const GIVEN_UP: f32 = 1.0;
const LARDER: (f32, f32) = (900.0, 1900.0);
const PREY: usize = 16;
const BODIES: usize = 4;
/// The hours of the day it can be there (N).
const NOON: f32 = 11.0;
const DARK: f32 = 22.5;

impl World {
    /// Clears the island and sets the two of them down. False on an island that has no place for it.
    pub fn open_room(&mut self) -> bool {
        let Some(at) = self.room_spot() else { return false };
        self.killers_leave();
        self.commando = None;
        // (he may lie dead from the last fight)
        if let Some(s) = self.spy.take() {
            self.creatures.retain(|c| c.id != s.id);
            self.rebuild_index();
        }
        if !self.land_spy() {
            return false;
        }
        let me = self.spy.as_ref().unwrap().id;
        self.creatures.retain(|c| c.id == me);
        self.groups.clear();
        self.carcasses.clear();
        self.nests.clear();
        self.immigration = false;
        self.weather = Weather::Mild;
        self.rebuild_index();
        self.puts(me, at);
        self.room_clock(false);
        self.room_refill();
        self.stock_larder(at);
        if let Some(s) = self.spy.as_mut() {
            s.notes.clear();
            // ("in the game he should start with the bow", Jon)
            s.tool = Tool::Revolver;
            if POACHER.get() {
                s.be_poacher();
            }
        }
        // (with snares and meat to try)
        self.room_snares();
        if FOES.get() == Foes::Commando {
            self.send_commando();
            return self.commando.is_some();
        }
        // (one is enough to try things on; the menu's choice is left as it was)
        let wanted = std::mem::replace(&mut self.killers_wanted, 1);
        self.begin_hunt();
        self.killers_wanted = wanted;
        if let (Some(h), Some(b)) = (self.hunt.as_mut(), LEARNED.with(|l| l.borrow().clone())) {
            h.book = b;
        }
        self.room_hunter();
        if FOES.get() == Foes::Both {
            self.send_commando();
        }
        !self.killer_ids.is_empty()
    }

    fn puts(&mut self, id: u32, at: (f32, f32)) {
        if let Some(&i) = self.index.get(&id) {
            (self.creatures[i].x, self.creatures[i].y) = at;
            self.creatures[i].depth = self.terrain.depth_at(at.0, at.1);
        }
        if let Some(s) = self.spy.as_mut().filter(|s| s.id == id) {
            (s.x, s.y) = at;
        }
        self.rebuild_index();
    }

    /// Out of doors on dry, open ground.
    pub(super) fn roomy(&self, x: f32, y: f32, r: f32) -> bool {
        self.terrain.is_land(x, y)
            && self.terrain.depth_at(x, y) <= 0.0
            && !self.indoors(x, y)
            && !self.rock_grid.any(x, y, r + 60.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + r)
            && [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().all(|q| !self.wall_between(x, y, x + q.0, y + q.1))
    }

    /// The place with the most houses about it that has open ground on one side and land far round.
    fn room_spot(&self) -> Option<(f32, f32)> {
        let nav = self.nav.clone()?;
        let mut rng = Rng::new(self.terrain.seed as u64 ^ 0x7e57);
        let mut best: Option<(f32, (f32, f32))> = None;
        for _ in 0..3000 {
            let b = &nav.ruins.buildings[rng.below(nav.ruins.buildings.len())];
            let (a, d) = (rng.range(0.0, 6.28), rng.range(70.0, 220.0));
            let (x, y) = (b.x + a.cos() * d, b.y + a.sin() * d);
            if !self.roomy(x, y, 24.0) {
                continue;
            }
            let near = nav.ruins.buildings.iter().filter(|q| dist(q.x, q.y, x, y) < 380.0).count().min(8) as f32;
            let ring = |r: f32, n: usize, ok: &dyn Fn(f32, f32) -> bool| (0..n).filter(|k| { let a = *k as f32 * 6.283 / n as f32; ok(x + a.cos() * r, y + a.sin() * r) }).count() as f32 / n as f32;
            let sees = ring(BEGINS, 16, &|p, q| self.roomy(p, q, 16.0) && self.view_share(x, y, p, q) >= 1.0 && self.line_of_sight(x, y, p, q));
            let land = (ring(900.0, 16, &|p, q| self.terrain.is_land(p, q)) + ring(1700.0, 16, &|p, q| self.terrain.is_land(p, q))) * 0.5;
            // (houses to go round and into, but room to fight in too)
            if near < 3.0 || !(0.2..0.8).contains(&sees) {
                continue;
            }
            let v = near * 0.35 + land * 3.0 - (sees - 0.5).abs() * 2.0;
            if best.map_or(true, |b| v > b.0) {
                best = Some((v, (x, y)));
            }
        }
        best.map(|b| b.1)
    }

    pub(super) fn stock_larder(&mut self, at: (f32, f32)) {
        let mut rng = Rng::new(self.terrain.seed as u64 ^ 0xf00d);
        for n in 0..PREY + BODIES {
            let spot = (0..400).map(|_| { let (a, r) = (rng.range(0.0, 6.28), rng.range(LARDER.0, LARDER.1)); (at.0 + a.cos() * r, at.1 + a.sin() * r) }).find(|p| self.roomy(p.0, p.1, 20.0));
            let Some((x, y)) = spot else { continue };
            let sp = [DRYO, PSIT, PROTO][n % 3];
            let mut c = self.new_creature(sp, x, y, 1.0, true, false);
            c.age = c.def().growth_s() * 1.3;
            c.health = c.max_health();
            if n < PREY {
                self.creatures.push(c);
            } else {
                let meat = c.def().max_health * c.size() * 0.8;
                self.carcasses.push(Carcass { x, y, meat, max: meat, sp, age: 0.0, heading: rng.range(0.0, 6.28), charred: false, scale: c.size() * c.draw_scale() });
            }
        }
        self.rebuild_index();
    }

    /// Those he chose to fight are back, unhurt.
    pub fn room_foes(&mut self) {
        if FOES.get() != Foes::Commando {
            self.room_hunter();
        }
        if FOES.get() != Foes::Hunter {
            self.send_commando();
        }
    }

    /// A hunter in full health, just round a corner from him, and coming for him (in the open it would be shot before it had begun): the one that is out there, or a new one.
    pub fn room_hunter(&mut self) {
        if self.hunt.is_none() {
            return;
        }
        if self.killer_ids.is_empty() || self.hunt.as_ref().map_or(true, |h| h.killers.is_empty()) {
            let wanted = std::mem::replace(&mut self.killers_wanted, 1);
            // (the next one knows what the last one learned of him)
            let book = self.hunt.as_ref().map(|h| h.book.clone());
            self.killers_leave();
            self.begin_hunt();
            self.land_killers();
            self.killers_wanted = wanted;
            if let (Some(h), Some(b)) = (self.hunt.as_mut(), book) {
                h.book = b;
            }
        }
        let (Some(&id), Some((x, y, aim))) = (self.killer_ids.first(), self.spy.as_ref().map(|s| (s.x, s.y, s.aim))) else { return };
        let ways: Vec<(f32, f32)> = (0..48).map(|k| { let (a, r) = (aim + 0.6 + k as f32 * 2.4, BEGINS + 40.0 * ((k % 5) as f32 - 2.0)); (x + a.cos() * r, y + a.sin() * r) }).filter(|p| self.roomy(p.0, p.1, 16.0)).collect();
        let hidden = |p: &&(f32, f32)| self.view_share(x, y, p.0, p.1) <= 0.0;
        let Some(&at) = ways.iter().find(hidden).or(ways.first()) else { return };
        self.puts(id, at);
        let now = self.time;
        let to = (y - at.1).atan2(x - at.0);
        if let Some(&i) = self.index.get(&id) {
            let c = &mut self.creatures[i];
            (c.health, c.heading) = (VIGOUR, to);
            (c.wound_minor, c.wound_serious, c.broken_leg, c.bleed_t) = (0.0, 0.0, 0.0, 0.0);
            (c.lame, c.lost_limb, c.eyes_lost) = (false, false, 0);
        }
        self.room_pulses();
        if let Some(h) = self.hunt.as_mut() {
            h.first.get_or_insert(now - 10.0);
            if let Some(k) = h.killers.iter_mut().find(|k| k.id == id) {
                k.arms = Default::default();
                k.arms.shoot_t = killer::fight::SIZES_UP;
                k.seen = Some(Glimpse { x, y, vx: 0.0, vy: 0.0, aim, at: now, open: false, weak: false });
                (k.plan, k.notice, k.sees, k.lull, k.since, k.nap, k.owed, k.hunger) = (Plan::Fight, 1.0, false, 0.0, 0.0, 0.0, 0.0, 80.0);
                k.wits.gaze = to;
                (k.noted, k.wits.nap_at) = (h.struck, now + 900.0);
            }
        }
    }

    /// The hunter's pulses as he has chosen them.
    pub fn room_pulses(&mut self) {
        if let Some(h) = self.hunt.as_mut() {
            h.stronger = STRONGER.get();
        }
    }

    /// Tells him when the hunter has really given up the fight and looks for him again (Jon, 28 Dec 2026, for trying things out), not when it only
    /// gets out of his sight or goes to eat. `quiet`: for how long it hasn't fought, or None if it hasn't since the last time he was told.
    pub fn room_tells(&mut self, quiet: &mut Option<f32>, dt: f32) {
        use killer::Plan;
        let first = self.hunt.as_ref().and_then(|h| h.killers.first());
        let roused = first.map_or(false, |k| k.arms.press.is_some() || matches!(k.plan, Plan::Trail(..)) && k.keen() > 0.0);
        match first.map(|k| k.plan) {
            Some(Plan::Fight) => *quiet = Some(0.0),
            // (it is still hot on his heels)
            Some(_) if roused => *quiet = quiet.map(|_| 0.0),
            Some(Plan::Search | Plan::House(_) | Plan::Trail(..)) => {
                *quiet = quiet.map(|t| t + dt);
                if quiet.map_or(false, |t| t > GIVEN_UP) {
                    *quiet = None;
                    if let Some(s) = self.spy.as_mut() {
                        s.note("Testing room: the hunter has given up the fight and is searching for you.");
                    }
                }
            }
            _ => {}
        }
    }

    /// He is whole again, and his pack is full.
    pub fn room_refill(&mut self) {
        let pack = CHOSEN.get();
        let Some(id) = self.spy.as_ref().map(|s| s.id) else { return };
        if let Some(&i) = self.index.get(&id) {
            self.creatures[i].health = HEALTH;
        }
        let Some(s) = self.spy.as_mut() else { return };
        (s.health, s.bleeding, s.stamina) = (HEALTH, 0.0, s.breath());
        for g in 0..GUNS.len() {
            s.loaded[g] = pack[g].min(GUNS[g].holds);
            s.spare[g] = pack[g] - s.loaded[g];
        }
        s.bandages = pack[3];
        let k = &mut s.kit;
        (k.bow, k.arrows, k.rations, k.food, k.wet, k.owed, k.ill, k.lamp) = (true, pack[2], kit::MOST_FOOD, 1.0, 1.0, 0.0, 0.0, 1.0);
        k.smoke_t = 0.0;
        self.room_snares();
    }

    fn room_snares(&mut self) {
        let Some(s) = self.spy.as_mut() else { return };
        if let Some(g) = s.kit.bag.as_mut() {
            g.snares = poach::MOST_SNARES;
            s.kit.raw = poach::MOST_RAW;
        }
    }

    /// The middle of the day, or the night.
    pub fn room_clock(&mut self, night: bool) {
        self.room_hour(if night { DARK } else { NOON });
    }

    pub fn room_hour(&mut self, hour: f32) {
        // (a day begins at six; always onwards, for much goes by the clock)
        let day = (self.time / DAY_SECONDS).floor();
        let to = (day + ((hour - 6.0) / 24.0).rem_euclid(1.0)) * DAY_SECONDS;
        let by = if to < self.time { to + DAY_SECONDS } else { to } - self.time;
        self.time += by;
        // (what the hunters know keeps its age)
        if let Some(h) = self.hunt.as_mut() {
            h.first = h.first.map(|t| t + by);
            for k in &mut h.killers {
                (k.lull, k.cam_t, k.wits.nap_at) = (k.lull + by, k.cam_t + by, k.wits.nap_at + by);
                if let Some(g) = k.seen.as_mut() {
                    g.at += by;
                }
            }
        }
        let dark = sleep::night_depth(self.time_of_day()) > 0.5;
        for s in self.spy.as_mut().into_iter().chain(self.commando.as_mut().and_then(|k| k.other.as_mut())) {
            s.kit.lamp_on = dark;
        }
    }
}
