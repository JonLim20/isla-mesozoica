// Meat that is there for the taking (Jon, 28 Dec 2026): a meat- or egg-eater that comes on a body eats from it unless it
// is full, however it was killed and by whom, and a killer stays to eat what it killed. Before, one looked at a body only
// when hungry enough to hunt: the first gulp of a kill (+30) was often enough to send the killer away from the rest of it,
// and one worn out or starving never looked at all.

use super::*;

/// One fuller than this walks past a body; one already eating goes on until it is full.
pub const TEMPTED: f32 = 92.0;
pub const FULL: f32 = 98.0;
/// How far it will go for a body, in lengths of its sight: hardly out of its way when nearly full, and at
/// `KEEN` or hungrier as far as it always has.
const NEAR: f32 = 0.35;
const FAR: f32 = 1.5;
const KEEN: f32 = 60.0;
/// A Deinosuchus takes bodies only this near water, unless it is hungry enough to hunt.
const BY_WATER: f32 = 160.0;

/// Kept for the tests: what becomes of the dead.
#[derive(Clone, Default)]
pub struct CarrionTally {
    /// Those that made a kill and haven't eaten from it yet.
    waiting: HashMap<u32, f32>,
    pub kills: [u32; NSP],
    pub ate_kill: [u32; NSP],
    pub eaten: [f32; NSP],
    pub meat: f32,
    /// Looked at now and then: meat- and egg-eaters not yet full, awake, close to a body they could have; how many of
    /// those were eating, and what the others were doing.
    near: u32,
    near_eating: u32,
    near_else: HashMap<State, u32>,
}

impl CarrionTally {
    pub fn eats(&mut self, c: &Creature, take: f32) {
        self.eaten[c.sp] += take;
        if self.waiting.remove(&c.id).is_some() {
            self.ate_kill[c.sp] += 1;
        }
    }
    pub fn report(&self, tag: impl Fn(usize) -> String) -> String {
        let each: Vec<String> = (0..NSP).filter(|&s| self.kills[s] > 0 || self.eaten[s] > 0.0).map(|s| format!("{} {}/{}/{:.0}", tag(s), self.kills[s], self.ate_kill[s], self.eaten[s])).collect();
        format!("CARRION {:.0} of {:.0} meat eaten ({:.0}%); kills / killer ate from it / meat eaten: {}", self.eaten.iter().sum::<f32>(), self.meat, 100.0 * self.eaten.iter().sum::<f32>() / self.meat.max(1.0), each.join("  "))
    }
    pub fn passed_by(&self) -> String {
        let mut v: Vec<_> = self.near_else.iter().collect();
        v.sort_by_key(|(s, n)| (std::cmp::Reverse(**n), format!("{s:?}")));
        let v: Vec<String> = v.iter().take(12).map(|(s, n)| format!("{s:?} {n}")).collect();
        format!("CARRION near a body, awake and with room for it: {} looks, eating {:.0}%; the rest: {}", self.near, 100.0 * self.near_eating as f32 / self.near.max(1) as f32, v.join(", "))
    }
}

/// ISLA_CARRION=off is how they fed before 28 Dec 2026 (for comparisons).
pub fn on() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !*OFF.get_or_init(|| matches!(std::env::var("ISLA_CARRION").ok().as_deref(), Some("off" | "0" | "no")))
}

/// A killer's hunger after the first gulp of its kill (+30, as in the original), which fills it no further than
/// `GULP_TO`: the rest it has to eat from the body, where it can be seen to and where others can come for it.
pub fn first_gulp(hunger: f32) -> f32 {
    if on() { (hunger + 30.0).min(GULP_TO).max(hunger) } else { (hunger + 30.0).min(100.0) }
}
const GULP_TO: f32 = 75.0;

impl World {
    /// The hunger below which it goes looking for a meal of its own accord.
    pub(super) fn peckish(&self, c: &Creature) -> f32 {
        if self.wants_patrol(c) {
            return spy::commando::ambush::UNLESS_FULL;
        }
        let mark = match c.sp {
            // Deinonychus hunt whenever peckish (original isHungry: hunger < 78), others below 60
            DEINO => 78.0,
            UTAH => 70.0,
            // (wave 2) a cold-blooded giant: it waits until it is properly hungry
            DSUC => 50.0,
            // (an Oviraptor keeps an eye out for eggs whenever it isn't full)
            OVI => 82.0,
            _ if c.def().diet == Diet::Omni => 65.0,
            _ => 60.0,
        };
        // (Jon, 22 Dec 2026) by night a pack takes its chances sooner, while its prey sleeps and sees badly
        if c.is_carn() && self.prowling(c.sp) { f32::max(mark + 12.0, 78.0) } else { mark }
    }

    /// It has just killed `prey`, in a hunt or in anger: the meal comes next. (Its own kind it eats only when hungry.)
    pub(super) fn stays_to_eat(&mut self, c: &mut Creature, prey: usize) {
        if c.def().diet == Diet::Herb {
            return;
        }
        self.probe.carrion.kills[c.sp] += 1;
        let now = self.time;
        self.probe.carrion.waiting.insert(c.id, now);
        if on() && prey != c.sp && c.hunger < FULL {
            c.state = State::Feeding;
        }
    }

    /// Whether another it won't stand up to is feeding at this carcass: a T. rex is left to its meal by everything but
    /// another T. rex.
    pub(super) fn carcass_taken(&self, c: &Creature, ci: usize) -> bool {
        let k = self.carcasses[ci];
        let agg = c.stat(AGG);
        let mut near = Vec::new();
        self.creature_grid.query(k.x, k.y, 250.0, &mut near);
        near.iter().map(|&j| &self.creatures[j as usize]).any(|o| {
            o.alive
                && o.id != c.id
                && o.is_carn()
                && o.group.map_or(true, |g| Some(g) != c.group)
                && o.state == State::Feeding
                && dist(o.x, o.y, k.x, k.y) < 250.0
                && if o.sp == c.sp { o.might() >= c.might() && agg < 8.0 } else { gives_way(c, self.side_of(c), self.side_of(o)) }
        })
    }

    /// Go to this carcass, `d` away, and eat from it. (`hunting`: a desperate Troodon turned hunter eats like one.)
    pub(super) fn feed_on(&mut self, c: &mut Creature, ci: usize, d: f32, dt: f32, frac: &mut f32, hunting: bool) {
        let k = self.carcasses[ci];
        let radius = c.radius();
        c.target_id = None;
        if c.heed == Heed::Meal {
            self.found_meal(c, k.x, k.y);
        }
        c.state = State::Feeding;
        if d >= radius + 18.0 {
            c.tx = k.x;
            c.ty = k.y;
            *frac = 0.6;
            return;
        }
        // (a carcass is a far bigger meal for a little Velociraptor: each mouthful fills it 1.4x as much, so a pack
        // sharing one kill isn't left starving; the egg-eaters take small bites, as they always have)
        let (rate, fill) = match c.sp {
            VELO => (4.0 + c.def().base_radius * 0.3, 1.4),
            _ if c.is_carn() || hunting => (4.0 + c.def().base_radius * 0.3, 1.0),
            _ => (4.0, 1.2),
        };
        let take = (rate * dt).min(self.carcasses[ci].meat);
        self.carcasses[ci].meat -= take;
        if self.rng.chance(1.4 * dt) {
            let a = (k.y - c.y).atan2(k.x - c.x);
            self.fx(Fx::BloodSpray, k.x, k.y, c.sp, a, radius);
        }
        c.hunger = (c.hunger + take * fill).min(100.0);
        // (meat holds water too: a dry-country hunter gets much of what it needs from it)
        c.thirst = (c.thirst + take * fill * c.food_quench()).min(100.0);
        self.stats.food_eaten += take;
        self.probe.carrion.eats(c, take);
        c.tx = c.x;
        c.ty = c.y;
        c.chase_t = 0.0;
    }

    /// For the tests: who is near a body now, and are they eating.
    pub fn watch_carrion(&mut self) {
        for i in 0..self.creatures.len() {
            let c = self.creatures[i];
            if !c.alive || c.def().diet == Diet::Herb || c.hunger >= TEMPTED || c.state == State::Sleeping {
                continue;
            }
            let Some((ci, _)) = self.nearest_carcass_for(&c, 200.0) else { continue };
            if self.carcass_taken(&c, ci) {
                continue;
            }
            let t = &mut self.probe.carrion;
            t.near += 1;
            if c.state == State::Feeding {
                t.near_eating += 1;
            } else {
                *t.near_else.entry(c.state).or_insert(0) += 1;
            }
        }
    }

    /// Not hungry enough to look for a meal, perhaps, but here is one: eat from a body near by unless full. The
    /// hungrier it is the further it goes for it. True if it does.
    pub(super) fn scavenge(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        if c.hunger > spy::commando::ambush::EATS_FIRST && c.target_id.is_some() && self.wants_patrol(c) {
            return false;
        }
        let feeding = c.state == State::Feeding;
        if !on() || c.def().diet == Diet::Herb || c.hunger >= if feeding { FULL } else { TEMPTED } {
            return false;
        }
        // (busy with something it sees through: a quarry it has bled, a cry or a trail it follows, a nest, a mate)
        if c.committed_to.is_some() || c.heed != Heed::None || self.under_tree(c.id) || c.state == State::RaidingNest || (matches!(c.state, State::SeekingMate | State::Courting) && c.hunger > KEEN) {
            return false;
        }
        // (nor when it needs water more, by the marks it goes to drink by, or has a nest to guard)
        let dry = c.thirst < 35.0 || (c.thirst < 55.0 && c.hunger > 40.0) || (c.state == State::SeekingWater && c.hunger > 12.0) || c.state == State::Drinking;
        if c.thirst <= 18.0 || (dry && !feeding) || (c.nest.is_some() && c.hunger > 25.0) {
            return false;
        }
        let need = ((TEMPTED - c.hunger) / (TEMPTED - KEEN)).clamp(0.0, 1.0);
        let range = c.vision() * self.vision_mult() * (NEAR + (FAR - NEAR) * need);
        let peckish = self.peckish(c);
        let found = self.nearest_carcass_for(c, range).filter(|&(ci, _)| {
            let k = self.carcasses[ci];
            let wet = c.sp != DSUC || c.hunger < peckish || self.terrain.water_at(k.x, k.y) != Water::None || self.nearest_water(k.x, k.y, false).map_or(false, |w| w.2 < BY_WATER);
            wet && !self.carcass_taken(c, ci)
        });
        if let Some((ci, d)) = found {
            self.feed_on(c, ci, d, dt, frac, false);
            return true;
        }
        // (the body is finished, or taken from it: one that isn't hungry leaves it at that, rather than go hunting)
        if feeding && c.hunger >= peckish {
            c.state = State::Wandering;
            c.wander_t = 0.0;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Open, dry ground away from buildings, with only these grown animals on the island (30 apart).
    fn scene(kinds: &[usize]) -> World {
        let mut w = World::new(3);
        w.immigration = false;
        w.creatures.clear();
        w.groups.clear();
        w.carcasses.clear();
        w.nests.clear();
        w.weather = Weather::Mild;
        w.weather_timer = 1e9;
        w.time = DAY_SECONDS * 2.3;
        w.last_beat = (w.time / BEAT) as u32;
        w.last_hour = w.hour();
        let (x, y) = (0..GRID_W * GRID_H)
            .map(|i| (((i % GRID_W) as f32 + 0.5) * CELL_SIZE, ((i / GRID_W) as f32 + 0.5) * CELL_SIZE))
            .find(|&(x, y)| w.terrain.biome_at(x, y) == Biome::Plains && w.nearest_water(x, y, false).map_or(true, |n| n.2 > 300.0) && w.site_clear(x, y))
            .unwrap();
        for (i, &sp) in kinds.iter().enumerate() {
            w.spawn(sp, x + 60.0 * i as f32, y, 1.0, true, None);
            let c = w.creatures.last_mut().unwrap();
            c.stats = [5.5; 6];
            c.age = c.def().breed_min_s().max(c.def().growth_s()) * 1.05;
            c.health = c.max_health();
            (c.hunger, c.thirst, c.fatigue, c.sleep_need) = (75.0, 100.0, 0.0, 0.0);
        }
        w.rebuild_index();
        w
    }

    impl World {
        fn site_clear(&self, x: f32, y: f32) -> bool {
            self.nav.as_ref().map_or(true, |n| n.ruins.buildings.iter().all(|b| dist(b.x, b.y, x, y) > 600.0))
        }
    }

    fn body(w: &World, sp: usize, d: f32) -> Carcass {
        let c = w.creatures[0];
        Carcass { x: c.x + d, y: c.y, meat: 80.0, max: 80.0, sp, age: 0.0, heading: 0.0, scale: 1.0, charred: false }
    }

    /// Jon's case: a T. rex that isn't hungry kills a Deinonychus in anger, and eats it.
    #[test]
    fn an_angry_rex_eats_what_it_kills() {
        let mut w = scene(&[TREX, DEINO]);
        let foe = w.creatures[1].id;
        w.creatures[1].health = 1.0;
        let c = &mut w.creatures[0];
        (c.state, c.irate_at, c.irate, c.target_id) = (State::Vendetta, Some(foe), 10.0, None);
        for _ in 0..1200 {
            w.step(1.0 / 30.0);
        }
        let fed = w.probe.carrion.eaten[TREX];
        assert_eq!(w.probe.vendetta_won[TREX], 1);
        assert_eq!(w.probe.carrion.ate_kill[TREX], 1);
        assert!(fed > 15.0 && w.creatures[0].hunger > 90.0, "ate {fed:.0}, hunger {:.0}", w.creatures[0].hunger);
    }

    #[test]
    fn a_body_near_by_is_eaten_unless_full() {
        for sp in [TREX, UTAH, DEINO, CARN, BARY, VELO, TROO, OVI, STRU] {
            for (hunger, eats, steps) in [(85.0, true, 450), (99.0, false, 90)] {
                let mut w = scene(&[sp]);
                w.creatures[0].hunger = hunger;
                let k = body(&w, PARA, 60.0);
                w.carcasses.push(k);
                for _ in 0..steps {
                    w.step(1.0 / 30.0);
                }
                assert_eq!(w.probe.carrion.eaten[sp] > 0.0, eats, "{} at {hunger}", SPECIES[sp].name);
            }
        }
    }

    #[test]
    fn it_leaves_its_own_kind_and_plant_eaters_leave_meat() {
        for (sp, dead) in [(TREX, TREX), (DRYO, PARA)] {
            let mut w = scene(&[sp]);
            let k = body(&w, dead, 60.0);
            w.carcasses.push(k);
            for _ in 0..450 {
                w.step(1.0 / 30.0);
            }
            assert_eq!(w.probe.carrion.eaten[sp], 0.0);
        }
    }

    #[test]
    fn a_starving_or_worn_out_hunter_still_eats() {
        for (hunger, fatigue) in [(8.0, 0.0), (45.0, 95.0)] {
            let mut w = scene(&[CARN]);
            (w.creatures[0].hunger, w.creatures[0].fatigue) = (hunger, fatigue);
            let k = body(&w, PARA, 60.0);
            w.carcasses.push(k);
            for _ in 0..450 {
                w.step(1.0 / 30.0);
            }
            assert!(w.probe.carrion.eaten[CARN] > 0.0, "hunger {hunger}, fatigue {fatigue}");
        }
    }
}
