// The island stays dangerous (Jon, 31 Dec 2026: "always a dangerous population of hunters and patrols on the island for those 2
// days if one gets depleted, but not overwhelming for the poacher"). When there are too few men a new patrol comes down by
// parachute; when there are too few hunters a new one comes from a far side of the island. Never near the Poacher, one at a
// time, and never to more than the island needs to be dangerous, which is fewer than it began with.
use super::*;

/// Below so many men, or hunters, more come.
pub const LEAST: (usize, usize) = (36, 5);
/// So long after the last (and after the beginning) at the soonest, for each of the two.
const PACE: (f32, f32) = (75.0, 100.0);
/// How far from the player they come down, and from the other side.
const FROM_HIM: f32 = 4500.0;
const FROM_FOES: f32 = 2000.0;
/// How long a man hangs under his parachute, and how much later the last of them is down.
pub const FALLS: f32 = 5.0;
const APART: f32 = 2.5;

#[derive(Clone, Default)]
pub struct Relief {
    men_t: f32,
    hunters_t: f32,
    /// How many patrols and hunters have come.
    pub patrols: u32,
    pub hunters: u32,
}

impl World {
    pub(super) fn relief_comes(&mut self, q: &mut Squad, dt: f32) {
        // (the portal fight is what it is; and each side is only kept up if it is in this battle)
        if !q.watch.split {
            return;
        }
        q.relief.men_t += dt;
        q.relief.hunters_t += dt;
        if q.setup.patrols && q.relief.men_t > PACE.0 {
            q.relief.men_t = PACE.0 - 5.0;
            if q.troops(self).len() < LEAST.0 && self.patrol_drops(q) {
                q.relief.men_t = 0.0;
                q.relief.patrols += 1;
            }
        }
        if q.setup.late > 0 && q.relief.hunters_t > PACE.1 {
            q.relief.hunters_t = PACE.1 - 5.0;
            if self.killer_ids.len() < LEAST.1 && self.hunter_comes(q) {
                q.relief.hunters_t = 0.0;
                q.relief.hunters += 1;
            }
        }
    }

    /// A place for newcomers: far from the player and from those they would have to fight, the farther from friends the better.
    fn far_place(&self, q: &mut Squad, foes: &[(f32, f32)], friends: &[(f32, f32)], room: f32) -> Option<(f32, f32)> {
        let him = q.player().and_then(|p| self.get(q.men[p].id)).filter(|c| c.alive).map(|c| (c.x, c.y));
        let from = |all: &[(f32, f32)], p: (f32, f32)| all.iter().map(|o| dist(o.0, o.1, p.0, p.1)).fold(9000.0, f32::min);
        let beasts: Vec<(f32, f32)> = self.creatures.iter().filter(|c| could_turn(c)).map(|c| (c.x, c.y)).collect();
        (0..200).map(|_| (q.rng.range(900.0, WORLD_W - 900.0), q.rng.range(900.0, WORLD_H - 900.0)))
            .filter(|&p| self.roomy(p.0, p.1, room) && !self.drinkable_at(p.0, p.1) && him.map_or(true, |h| dist(h.0, h.1, p.0, p.1) > FROM_HIM) && from(foes, p) > FROM_FOES && from(&beasts, p) > 420.0)
            .max_by(|a, b| from(friends, *a).total_cmp(&from(friends, *b)))
    }

    fn places_of(&self, ids: &[u32]) -> Vec<(f32, f32)> {
        ids.iter().filter_map(|&id| self.get(id)).filter(|c| c.alive).map(|c| (c.x, c.y)).collect()
    }

    pub(super) fn patrol_drops(&mut self, q: &mut Squad) -> bool {
        let men: Vec<u32> = q.troops(self).iter().map(|&i| q.men[i].id).collect();
        let (foes, friends) = (self.places_of(&self.killer_ids), self.places_of(&men));
        let Some(at) = self.far_place(q, &foes, &friends, 60.0) else { return false };
        self.patrol_lands(q, at)
    }

    /// A new patrol comes down about `at`.
    pub(super) fn patrol_lands(&mut self, q: &mut Squad, at: (f32, f32)) -> bool {
        let g = q.watch.groups.len();
        let mut spots: Vec<(f32, f32)> = Vec::new();
        for _ in 0..600 {
            let p = (at.0 + q.rng.range(-110.0, 110.0), at.1 + q.rng.range(-110.0, 110.0));
            if spots.len() < PATROL && self.roomy(p.0, p.1, 10.0) && spots.iter().all(|o| dist(o.0, o.1, p.0, p.1) > 30.0) {
                spots.push(p);
            }
        }
        if spots.len() < PATROL {
            return false;
        }
        let group = self.a_group(q);
        q.watch.groups.push(group);
        // (whoever is in the world just now keeps his place)
        let kept = self.spy.take();
        let owed = q.rng.range(0.5, 2.5);
        for (n, p) in spots.into_iter().enumerate() {
            let c = self.a_mans_body(p);
            let id = c.id;
            self.creatures.push(c);
            self.names.insert(id, format!("Commando {}", q.men.len() + 1));
            self.muster.ids.push(id);
            self.rebuild_index();
            let aim = q.rng.range(0.0, std::f32::consts::TAU);
            let mut body = q.common.copy_of_him(id, p, aim);
            (body.end, body.fate) = (None, Default::default());
            self.spy = Some(body);
            self.room_refill();
            let body = self.spy.take();
            let mut mind = Mind::new(id as u64 * 7919, &[]);
            mind.aim = aim;
            let mut nerve = Nerve::new(&mut q.rng, owed);
            nerve.falls = FALLS + APART * n as f32 / PATROL as f32;
            q.men.push(Man { id, body, team: g, mind, nerve, player: None });
        }
        self.spy = kept;
        q.told.push((self.time - q.began, format!("Group {} has come down by parachute", g + 1)));
        true
    }

    /// For a picture: a patrol comes now, and `on` seconds pass. Where it lands.
    pub fn patrol_jumps(&mut self, on: f32) -> Option<(f32, f32)> {
        let mut q = self.squad.take()?;
        let came = self.patrol_drops(&mut q);
        q.men.iter_mut().for_each(|m| m.nerve.falls -= on);
        let at = came.then(|| q.men.last().and_then(|m| self.get(m.id)).map(|c| (c.x, c.y))).flatten();
        self.squad = Some(q);
        at
    }

    fn hunter_comes(&mut self, q: &mut Squad) -> bool {
        let men: Vec<u32> = q.troops(self).iter().map(|&i| q.men[i].id).collect();
        let (foes, friends) = (self.places_of(&men), self.places_of(&self.killer_ids));
        let Some(at) = self.far_place(q, &foes, &friends, 40.0) else { return false };
        let mut rng = Rng::new(q.rng.below(1 << 30) as u64 + 1);
        let n = q.relief.hunters as usize + q.setup.near + q.setup.late;
        let mut k = self.a_killer(at, (WORLD_W * 0.5, WORLD_H * 0.5), n, &mut rng);
        (k.think_t, k.look_t) = (0.3, 0.1);
        killer::pack::knows_many(&mut k, self.time);
        q.known.1.push(k.id);
        self.rebuild_index();
        if let Some(h) = self.hunt.as_mut() {
            h.killers.push(k);
        }
        q.told.push((self.time - q.began, "A new hunter killer is on the island".into()));
        true
    }
}
