// It learns his trick (Jon, 28 Dec 2026: "I just killed the hunter the exact same way a few times in a row"). His way, by his recordings: he
// lets it come, fans the revolver, and as it charges him for it he rolls with smoke, which holds it for 2 s with its plates open to his
// rifle; and its last charge then comes straight at the muzzle.
//
// - *His smoke*: once it has been caught in it, it takes him to have more until it has seen a cloud go up. As long as he may have some it
//   answers a burst by getting out of his sight and never with a charge, and keeps further off than the smoke reaches, unless his hands
//   are full, he is badly hurt, he looks the other way or he seems to have nothing left to fire. The first time works as it always did.
// - *Its last charge* doesn't start in front of a gun it takes for loaded: it gets out of his sight and comes from there.
//
// What it learns is kept with the rest of what it knows of him (`Book`). Its health, its damage and how long things stun it are untouched.
// `ISLA_LEARNS=off` leaves all this out. A child of killer_fight.rs. The numbers are mine.
use super::*;

/// It takes it that he has smoke again so long after a cloud.
const SMOKE_BACK: f32 = crate::sim::spy::kit::SMOKE_AGAIN;
/// It sees a cloud go up from so far off.
const SEES_CLOUD: f32 = 600.0;
/// How near it lets him come while he may have smoke, and how soon it gives ground for that again.
const TOO_NEAR: f32 = 130.0;
const GIVES_AGAIN: f32 = 9.0;
/// Nearer than this it bites all the same.
const UPON_HIM: f32 = 50.0;
/// His gun points at it if it is no further off than this (radians).
const FACES: f32 = 0.9;
/// So long it tries to get out of his sight before it makes its last charge from where it is, and with so little health it doesn't try.
const TRIES: f32 = 2.5;
const NO_TIME: f32 = 0.1;
/// With its last charge still in it, it breaks from hiding at him from so near.
const BREAKS_OUT: f32 = 190.0;

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    stalk::on() && *ON.get_or_init(|| std::env::var("ISLA_LEARNS").map_or(true, |v| v != "off"))
}

impl World {
    /// It is caught in his smoke, or sees it go up.
    pub(super) fn notes_smoke(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let Some(s) = self.spy.as_ref() else { return };
        let caught = s.dazed.iter().any(|d| d.0 == c.id && d.1 > 1.0);
        if caught && !k.arms.in_smoke {
            h.book.smokes += 1;
        }
        k.arms.in_smoke = caught;
        if caught || s.kit.clouds.iter().any(|q| q.age < 2.0 && dist(q.x, q.y, c.x, c.y) < SEES_CLOUD && (k.sees || self.line_of_sight(c.x, c.y, q.x, q.y))) {
            k.arms.smoked = Some(self.time);
        }
    }

    /// Whether it seems to have nothing to fear from his guns: it takes them for empty, and he has been silent.
    fn seems_empty(&self, k: &Killer) -> bool {
        k.arms.suspects >= 1.0 && self.time - k.arms.shot_at > QUIET
    }

    /// Whether it keeps out of the reach of his smoke.
    pub(super) fn wary_of_smoke(&self, h: &Hunt, k: &Killer) -> bool {
        on() && h.book.smokes > 0 && k.arms.smoked.map_or(true, |t| self.time - t > SMOKE_BACK) && !self.seems_empty(k)
    }

    /// The same, unless this is a moment at which he can't well use it.
    pub(super) fn holds_off(&self, h: &Hunt, k: &Killer, g: &Glimpse) -> bool {
        !g.open && !g.weak && self.wary_of_smoke(h, k)
    }

    /// Whether it holds off biting him from `d` away.
    pub(super) fn holds_bite(&self, h: &Hunt, k: &Killer, g: &Glimpse, d: f32) -> bool {
        d > UPON_HIM && self.holds_off(h, k, g)
    }

    /// He is so near that his smoke would reach it: it gives ground. True if it does.
    pub(super) fn shuns_smoke(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, d: f32) -> bool {
        if !k.sees || d > TOO_NEAR || d < UPON_HIM || k.arms.rush > 0.0 || self.time < k.arms.clear_at || self.indoors(c.x, c.y) || self.indoors(g.x, g.y) || !self.holds_off(h, k, g) {
            return false;
        }
        k.arms.clear_at = self.time + GIVES_AGAIN;
        h.jot(self.time, c, "keeps clear", "of your smoke", (c.x, c.y));
        self.slips_off(h, k, c, g);
        true
    }

    /// Whether its last charge would go straight into a gun it takes for loaded, and it has time to come from elsewhere.
    pub(super) fn waits_with_last(&self, k: &Killer, c: &Creature, g: &Glimpse) -> bool {
        if !on() || c.health < VIGOUR * NO_TIME || g.open || self.indoors(c.x, c.y) || self.indoors(g.x, g.y) || self.seems_empty(k) || dist(c.x, c.y, g.x, g.y) < UPON_HIM {
            return false;
        }
        let armed = self.spy.as_ref().map_or(false, |s| s.gun().is_some());
        let faced = turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < FACES;
        armed && faced && k.arms.stalk.map_or(true, |s| s.way != stalk::Way::Away || self.time - s.began() < TRIES)
    }

    /// Whether it breaks from its hiding place now, for its last charge.
    pub(super) fn out_at_last(&self, k: &Killer, c: &Creature, d: f32) -> bool {
        on() && !k.arms.spent && c.health < VIGOUR * ENOUGH && d < BREAKS_OUT
    }
}
