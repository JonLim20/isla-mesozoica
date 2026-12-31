// The Tracking Test (Jon, 25 Dec 2026): The Living Island with a decoy in the spy's place, who walks long ways across it and can't
// be hurt, so that one can watch how the hunter killers (killer.rs) go about finding him.
//
// He is a spy like any other to them: he leaves prints, is heard and seen, and may be told of by a Deinonychus. The other animals
// pay him no heed. When they would have killed him that is counted, and he walks on. Buttons (killer_ui.rs) take a shard for him, put
// him to sleep for a time, set him down far away, and change how many hunters there are.

use super::killer::Hunt;
use super::*;

#[derive(Clone, Default)]
pub struct Decoy {
    way: Vec<(f32, f32)>,
    pub to: (f32, f32),
    /// How much longer he sleeps (seconds of the island's time).
    pub sleep: f32,
    /// He stands and looks about for a moment now and then.
    rest: f32,
    stuck: f32,
    aside: f32,
    side: f32,
    /// What they have done to him since they last would have killed him, and how often they would have.
    pub harm: f32,
    pub caught: u32,
    /// Since when the hunt has gone on, for how long he has been out of all their sight, and how long it took them the last time.
    pub since: f32,
    pub took: Option<f32>,
    pub walked: f32,
    rng: Option<Rng>,
}

impl Decoy {
    /// (or every one of them would take the same ways)
    pub fn reseed(&mut self, dice: u64) {
        self.rng = Some(Rng::new(dice));
    }

    /// He makes for some other place.
    pub fn elsewhere(&mut self) {
        self.way.clear();
        self.rest = 0.0;
    }

    /// What is left of his way, from where he is.
    pub fn route(&self, w: &World) -> Vec<(f32, f32)> {
        w.spy.iter().map(|s| (s.x, s.y)).chain(self.way.iter().copied()).collect()
    }
}

impl World {
    /// Puts the decoy and the hunters down. False on an island without settlements.
    pub fn start_decoy(&mut self) -> bool {
        if !self.land_spy() {
            return false;
        }
        let s = self.spy.as_mut().unwrap();
        s.notes.clear();
        s.tool = Tool::Scanner;
        s.kit.lamp_on = false;
        self.decoy = Some(Box::new(Decoy { since: self.time, side: 1.0, rng: Some(Rng::new(self.terrain.seed as u64 * 13 + 1)), ..Default::default() }));
        self.begin_hunt();
        true
    }

    /// So many hunters: those out there now are taken off and `n` put down afresh, far from him. Before his first shard there are none
    /// yet, and `n` will come with it.
    pub fn decoy_hunters(&mut self, n: usize) {
        let out = self.hunt.as_ref().map_or(false, |h| h.first.is_some());
        self.killers_wanted = n;
        self.killers_leave();
        self.begin_hunt();
        if out {
            self.land_killers();
        }
        self.decoy_afresh();
    }

    fn decoy_afresh(&mut self) {
        let now = self.time;
        if let Some(d) = self.decoy.as_mut() {
            (d.since, d.harm, d.took) = (now, 0.0, None);
        }
    }

    /// He takes a shard, as it were: they all know where.
    pub fn decoy_shard(&mut self) {
        let Some((x, y)) = self.spy.as_ref().map(|s| (s.x, s.y)) else { return };
        self.hunt_shard(x, y);
        let now = self.time;
        if let Some(h) = self.hunt.as_mut() {
            h.scene(now, "he took a shard: they all know where he is".into());
        }
    }

    pub fn decoy_sleeps(&mut self, hours: f32) {
        if let Some(d) = self.decoy.as_mut() {
            d.sleep = hours * DAY_SECONDS / 24.0;
        }
    }

    /// Somewhere else altogether, as if he had got clean away.
    pub fn decoy_moves(&mut self) {
        let Some(mut d) = self.decoy.take() else { return };
        let mut rng = d.rng.take().unwrap_or_else(|| Rng::new(1));
        let from: Vec<(f32, f32)> = self.killer_ids.iter().filter_map(|i| self.get(*i)).map(|c| (c.x, c.y)).collect();
        let mut best = (f32::MIN, (self.stage_x, self.stage_y));
        for _ in 0..200 {
            let p = (rng.range(800.0, WORLD_W - 800.0), rng.range(800.0, WORLD_H - 800.0));
            if self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) <= 0.0 && !self.indoors(p.0, p.1) {
                let v = from.iter().map(|f| dist(f.0, f.1, p.0, p.1)).fold(9000.0, f32::min) + rng.range(0.0, 1500.0);
                if v > best.0 {
                    best = (v, p);
                }
            }
        }
        d.rng = Some(rng);
        d.way.clear();
        self.decoy = Some(d);
        let p = best.1;
        if let Some(i) = self.spy.as_ref().and_then(|s| self.index.get(&s.id).copied()) {
            (self.creatures[i].x, self.creatures[i].y) = p;
            let s = self.spy.as_mut().unwrap();
            (s.x, s.y) = p;
        }
        self.rebuild_index();
        self.decoy_afresh();
    }

    /// The island goes on for `dt`: with the decoy on it, if there is one.
    pub fn go_on(&mut self, dt: f32) {
        let Some(mut d) = self.decoy.take() else { return self.step(dt) };
        let o = self.decoy_walks(&mut d, dt);
        self.decoy = Some(d);
        {
            // (he wants for nothing, and nothing ails him)
            let s = self.spy.as_mut().unwrap();
            (s.kit.food, s.kit.wet, s.kit.ill, s.bleeding, s.kit.alarm) = (1.0, 1.0, 0.0, 0.0, false);
        }
        self.move_spy(&o, dt);
        let Some(mut d) = self.decoy.take() else { return };
        {
            let s = self.spy.as_mut().unwrap();
            s.kit.asleep = d.sleep > 0.0;
            s.kit.owed = d.sleep / (DAY_SECONDS / 24.0);
            s.notes.clear();
        }
        // what they do to him is only counted
        if d.harm >= 100.0 {
            d.harm = 0.0;
            d.caught += 1;
            d.took = Some(self.time - d.since);
            d.since = self.time;
            let now = self.time;
            let n = d.caught;
            if let Some(h) = self.hunt.as_mut() {
                h.scene(now, format!("he would be dead now ({n} so far)"));
            }
        }
        self.decoy = Some(d);
        self.step(dt);
        self.after_spy_step();
        let Some((id, i)) = self.spy.as_ref().and_then(|s| self.index.get(&s.id).map(|&i| (s.id, i))) else { return };
        self.creatures[i].health = 100.0;
        self.spy.as_mut().unwrap().health = 100.0;
        // (the other animals let him be)
        let ids = &self.killer_ids;
        for q in self.creatures.iter_mut().filter(|q| (q.target_id == Some(id) || q.irate_at == Some(id)) && !ids.contains(&q.id)) {
            (q.target_id, q.committed_to, q.irate_at, q.irate) = (None, None, None, 0.0);
            if matches!(q.state, State::Vendetta | State::Hunting | State::Sneaking) {
                q.state = State::Wandering;
            }
        }
    }

    /// One step of his walk: a long way to some far place, mostly between settlements, with a stop here and there.
    pub(super) fn decoy_walks(&mut self, d: &mut Decoy, dt: f32) -> Orders {
        if d.sleep > 0.0 {
            d.sleep -= dt;
            return Orders::default();
        }
        let Some(c) = self.spy.as_ref().and_then(|s| self.get(s.id)).copied() else { return Orders::default() };
        if d.rest > 0.0 {
            d.rest -= dt;
            return Orders::default();
        }
        let mut rng = d.rng.take().unwrap_or_else(|| Rng::new(1));
        if d.way.is_empty() {
            let places: Vec<(f32, f32)> = self.nav.as_ref().map_or(Vec::new(), |n| n.ruins.settlements.iter().map(|s| (s.x, s.y)).collect());
            for _ in 0..60 {
                let p = if !places.is_empty() && rng.chance(0.6) { places[rng.below(places.len())] } else { (rng.range(700.0, WORLD_W - 700.0), rng.range(700.0, WORLD_H - 700.0)) };
                let far = dist(p.0, p.1, c.x, c.y);
                if (3500.0..12000.0).contains(&far) && self.terrain.is_land(p.0, p.1) {
                    if let Some(w) = self.long_way((c.x, c.y), p) {
                        (d.way, d.to) = (w, p);
                        break;
                    }
                }
            }
        }
        while d.way.first().map_or(false, |p| dist(p.0, p.1, c.x, c.y) < 60.0) {
            d.way.remove(0);
            if rng.chance(0.03) {
                d.rest = rng.range(3.0, 14.0);
            }
        }
        let mut go = (0.0, 0.0);
        if let Some(&p) = d.way.first() {
            let me = Creature { tx: p.0, ty: p.1, ..c };
            let q = self.way_round(&me).unwrap_or(p);
            go = (q.0 - c.x, q.1 - c.y);
            // (a rock, or a corner: to one side of it for a moment, and on)
            d.stuck = if c.speed_now < 12.0 { d.stuck + dt } else { (d.stuck - dt).max(0.0) };
            if d.stuck > 1.0 {
                d.stuck = 0.0;
                d.aside = rng.range(0.6, 1.8);
                d.side = if rng.chance(0.5) { 1.4 } else { -1.4 };
                if rng.chance(0.15) {
                    d.way.clear();
                }
            }
            if d.aside > 0.0 {
                d.aside -= dt;
                go = (go.0 - go.1 * d.side, go.1 + go.0 * d.side);
            }
        }
        d.walked += c.speed_now * dt;
        d.rng = Some(rng);
        Orders { go, look: Some((c.x + go.0, c.y + go.1)), ..Default::default() }
    }

    /// Whether the player looks on from above, and sees everything.
    pub fn watching(&self) -> bool {
        // (during a step of a battle there is always a man in the world, and he sees only what he sees)
        self.decoy.is_some() || self.squad.is_some() && self.spy.is_none()
    }

    /// The decoy's hunt, for the screen.
    pub fn watched(&self) -> Option<(&Decoy, &Hunt)> {
        Some((self.decoy.as_deref()?, self.hunt.as_deref()?))
    }
}
