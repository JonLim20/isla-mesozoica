// The Poacher (Jon, 31 Dec 2026), so far in the testing room only: he goes and stands as the spy does, begins with the bow in hand, has no
// smoke (the plan for his tale), and fights with his machete as that plan has it: two short strokes from either side, a heavy blow, and the
// kata, "fearsome and flashy" (Jon). Any stroke that lands breaks off a bite, as the spy's does. How it all looks is in poacher_ui.rs.

use super::*;

/// What only he has; a man without it is the spy or a commando. Never saved: the testing room isn't.
#[derive(Clone, Copy)]
pub struct Blades {
    /// The stroke he made last: 0 down, 1 back up, 2 the heavy blow.
    pub stroke: usize,
    /// How far into the kata he is, how many of its strokes have fallen, and which way he goes.
    pub kata: Option<f32>,
    pub fallen: usize,
    pub way: f32,
    /// Only for the look of the heavy blow (its way is in `way`): where he stood, and whom it struck: from where, to where, how big.
    pub at: (f32, f32),
    pub struck: [Option<(f32, f32, f32, f32, f32)>; 5],
}

impl Default for Blades {
    fn default() -> Blades {
        Blades { stroke: 2, kata: None, fallen: 0, way: 0.0, at: (0.0, 0.0), struck: [None; 5] }
    }
}

/// The three strokes: harm (35, 35 and 60 in the plan*, enough for an average Deinonychus) and seconds until the next.
const STROKES: [(f32, f32); 3] = [(35.0, 0.34), (35.0, 0.34), (60.0, 0.75)];
/// A stroke within so long of the one before goes on from it.
const GOES_ON: f32 = 1.0;
/// The heavy blow and the end of the kata throw back what is no bigger than a Utahraptor, by so much at most*.
const THROWS: f32 = 16.0;

pub const KATA_SECS: f32 = 1.25;
/// What it costs: 15% of his breath (the plan).
const KATA_COSTS: f32 = 0.15;
/// How far it takes him*, and until when he moves.
const KATA_FAR: f32 = 95.0;
const KATA_GOES: f32 = 0.86;
/// Its four strokes*: when, how far they reach, how far to either side of where he goes (radians), and the harm.
pub const KATA: [(f32, f32, f32, f32); 4] = [(0.22, 32.0, 1.3, 35.0), (0.40, 36.0, 4.0, 35.0), (0.56, 36.0, 4.0, 35.0), (0.86, 42.0, 4.0, 60.0)];

impl Blades {
    /// How fast the kata carries him just now.
    pub fn speed(&self) -> Option<f32> {
        self.kata.map(|t| if t > 0.08 && t < KATA_GOES { KATA_FAR / (KATA_GOES - 0.08) } else { 0.0 })
    }
}

impl World {
    /// His machete this step. Whether there is nothing left for the spy's own rules to do with it.
    pub(super) fn poacher_blade(&mut self, s: &mut Spy, c: &Creature, o: &Orders, dt: f32) -> bool {
        let Some(mut b) = s.kit.blades else { return false };
        if let Some(t) = b.kata {
            let t = t + dt;
            while b.fallen < KATA.len() && t >= KATA[b.fallen].0 {
                let (_, reach, wide, harm) = KATA[b.fallen];
                b.fallen += 1;
                let last = b.fallen == KATA.len();
                self.blade_falls(s, c, b.way, reach, wide, harm, last, false);
            }
            b.kata = (t < KATA_SECS).then_some(t);
            s.kit.blades = Some(b);
            return true;
        }
        if s.swimming || s.stance == Stance::Prone || s.kit.job.is_some() || s.kit.up.is_some() {
            return false;
        }
        if o.kata {
            if s.stamina < s.breath() * KATA_COSTS || s.winded {
                s.note("Out of breath: no kata yet.");
                return true;
            }
            s.stamina -= s.breath() * KATA_COSTS;
            s.stance = Stance::Standing;
            s.reload_t = 0.0;
            (b.kata, b.fallen, b.way, b.stroke) = (Some(0.0), 0, s.aim, 2);
            s.kit.blades = Some(b);
            s.kit.blade_rests(KATA_SECS + 0.1);
            return true;
        }
        if !o.machete || !s.kit.blade_ready() {
            return false;
        }
        // (over a body, with nothing to strike at, he butchers it as the spy does)
        if self.meat_at(c.x, c.y).is_some() && !s.moving && self.in_reach(s, c, s.aim, kit::BLADE_REACH, 1.1).is_empty() {
            return false;
        }
        b.stroke = if s.kit.swung < GOES_ON { (b.stroke + 1) % 3 } else { 0 };
        let (harm, gap) = STROKES[b.stroke];
        s.kit.blade_rests(gap);
        s.kit.swung = 0.0;
        let heavy = b.stroke == 2;
        (b.at, b.struck) = ((c.x, c.y), [None; 5]);
        if heavy {
            b.way = s.aim;
        }
        s.kit.blades = Some(b);
        self.blade_falls(s, c, s.aim, kit::BLADE_REACH, 1.1, harm, heavy, !heavy);
        true
    }

    /// Who is within `reach` of his blade, the nearest first, up to `wide` to either side of `way`.
    fn in_reach(&self, s: &Spy, c: &Creature, way: f32, reach: f32, wide: f32) -> Vec<u32> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, reach + 60.0, &mut near);
        let mut hit: Vec<(f32, u32)> = near.iter().map(|&j| &self.creatures[j as usize]).filter_map(|q| {
            let d = dist(q.x, q.y, c.x, c.y) - q.radius();
            (q.alive && q.id != s.id && d < reach && (d < 4.0 || turn_between((q.y - c.y).atan2(q.x - c.x), way).abs() < wide) && !self.wall_between(c.x, c.y, q.x, q.y)).then_some((d, q.id))
        }).collect();
        hit.sort_by(|a, b| a.0.total_cmp(&b.0));
        hit.into_iter().map(|h| h.1).collect()
    }

    /// One stroke lands on all it reaches, or only on the nearest.
    fn blade_falls(&mut self, s: &mut Spy, c: &Creature, way: f32, reach: f32, wide: f32, harm: f32, throws: bool, one: bool) {
        let mut hit = self.in_reach(s, c, way, reach, wide);
        if one {
            hit.truncate(1);
        }
        s.cue("machete_swing", if throws { 0.8 } else { 0.6 });
        if !hit.is_empty() {
            s.cue("machete_hit", 0.8);
            s.kit.reek = s.kit.reek.max(30.0);
        }
        for id in hit {
            let Some(&j) = self.index.get(&id) else { continue };
            let q = self.creatures[j];
            let a = (q.y - c.y).atan2(q.x - c.x);
            self.shoot(s, c, j, harm, a, false, Hit::Blade);
            let Some(&j) = self.index.get(&id) else { continue };
            self.jolts(s, j);
            self.hunt_shot(j);
            let mut to = (q.x, q.y);
            if throws && self.creatures[j].alive && q.radius() <= kit::JOLTS && !self.is_killer(id) && !self.is_a_man(id) {
                // (a Utahraptor only a little)
                let by = THROWS * (1.25 - q.radius() / kit::JOLTS).clamp(0.25, 1.0);
                let (x, y) = (q.x + a.cos() * by, q.y + a.sin() * by);
                if self.footing(x, y) && !self.wall_between(q.x, q.y, x, y) {
                    (self.creatures[j].x, self.creatures[j].y) = (x, y);
                    to = (x, y);
                }
            }
            if let Some(room) = s.kit.blades.as_mut().filter(|_| throws).and_then(|b| b.struck.iter_mut().find(|k| k.is_none())) {
                *room = Some((q.x, q.y, to.0, to.1, q.radius()));
            }
        }
    }
}
