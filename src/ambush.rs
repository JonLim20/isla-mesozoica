// Raptors and patrols (Jon, 31 Dec 2026: "Have raptors a lot more wiling to ambush patrols, and make their sneak more
// undetectable to patrols specifically"). Only the commandos of the battle room: the Spy, the Poacher and the hunters notice
// raptors, and are hunted by them, as before.
use super::*;

/// They go for a patrol unless they are fuller than this.
pub const UNLESS_FULL: f32 = 94.0;
/// Hungrier than this it eats first, if there is meat about.
pub const EATS_FIRST: f32 = 30.0;
/// How much more a man of a patrol is worth to them than his distance costs; and from how far off they begin to want one.
pub const PRIZE: f32 = 700.0;
const WANTS: f32 = 1000.0;
/// How near one must be before a patrol can see or hear it while it sneaks or lies in wait, and while it stalks; and the share of that in cover.
const SHOWS: (f32, f32) = (80.0, 170.0);
const COVER: f32 = 0.65;
/// One seen a moment ago from so near can't vanish by crouching.
const KNOWN_FOR: f32 = 2.5;
const KNOWN_FROM: f32 = 260.0;
/// It breaks out so far from being able to bite; and creeps up at this share of its speed.
pub const BURSTS_AT: f32 = 60.0;
pub const CREEPS: f32 = 0.6;
/// Men who hadn't seen it coming need so much longer to take aim at it.
pub const STARTLED: f32 = 0.6;
/// Its nerve holds under fire down to this share of its health.
const HOLDS_TO: f32 = 0.4;

fn a_raptor(c: &Creature) -> bool {
    c.alive && pack_raptor(c.sp) && c.growth() > 0.6
}

impl World {
    /// Whether `id` is a man of a patrol, and `c` a raptor that would have him.
    pub(in crate::sim) fn of_a_patrol(&self, c: &Creature, id: u32) -> bool {
        !self.muster.places.is_empty() && self.muster.player != Some(id) && a_raptor(c) && !self.is_killer(c.id) && self.muster.ids.contains(&id)
    }

    /// There are men of a patrol about, and it is a raptor fit to go for them.
    pub(in crate::sim) fn wants_patrol(&self, c: &Creature) -> bool {
        !self.muster.places.is_empty() && a_raptor(c) && !self.is_killer(c.id) && c.health > c.max_health() * 0.6
            && self.muster.places.iter().any(|p| Some(p.1) != self.muster.player && dist(p.2, p.3, c.x, c.y) < WANTS)
    }

    /// The nearest man of a patrol that a raptor has wind of, where it sees none.
    pub(in crate::sim) fn scents_patrol(&self, c: &Creature) -> Option<u32> {
        if !self.wants_patrol(c) {
            return None;
        }
        let far = |p: &(usize, u32, f32, f32)| dist(p.2, p.3, c.x, c.y);
        self.muster.places.iter().filter(|p| Some(p.1) != self.muster.player && far(p) < WANTS && self.can_get_to(c, p.2, p.3)).min_by(|a, b| far(a).total_cmp(&far(b))).map(|p| p.1)
    }

    pub(in crate::sim) fn keeps_its_nerve(&self, c: &Creature) -> bool {
        c.health > c.max_health() * HOLDS_TO && c.target_id.or(c.committed_to).map_or(false, |id| self.of_a_patrol(c, id))
    }

    /// A raptor creeping about that somebody of a patrol at `at` has no idea of.
    pub(super) fn creeps_near(&self, c: &Creature, at: (f32, f32)) -> bool {
        let shows = match c.state {
            State::Sneaking | State::LyingInWait | State::Ambushing => SHOWS.0,
            State::Stalking => SHOWS.1,
            // (on its way to where it has wind of them)
            State::Searching | State::Investigating if c.target_id.map_or(false, |id| self.of_a_patrol(c, id)) => SHOWS.1,
            _ => return false,
        };
        a_raptor(c) && !self.is_killer(c.id) && dist(c.x, c.y, at.0, at.1) > c.radius() + shows * if self.in_cover(c.x, c.y) { COVER } else { 1.0 }
    }

    /// The same for the man in the world, if he is one of a patrol.
    pub(in crate::sim) fn creeps_unseen(&self, c: &Creature) -> bool {
        let Some(s) = self.spy.as_ref().filter(|s| self.muster.player != Some(s.id) && self.muster.ids.contains(&s.id)) else { return false };
        self.creeps_near(c, (s.x, s.y)) && self.unseen_by_him(c, dist(s.x, s.y, c.x, c.y))
    }

    /// Whether the man in the world, `d` away, has not had a good look at it just now.
    pub(in crate::sim) fn unseen_by_him(&self, c: &Creature, d: f32) -> bool {
        d > KNOWN_FROM || self.spy.as_ref().map_or(true, |s| !s.spotted.iter().any(|q| q.0 == c.id && self.time - q.1 < KNOWN_FOR))
    }
}
