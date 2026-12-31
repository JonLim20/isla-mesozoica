// Which of its two ways to fight him (Jon, 30 Dec 2026: "have them be unpredictable when fighting the spy, using intelligent reasoning to decide which of
// the two attack patterns to use"): to skirmish, round him at a distance with green pulses and the rifle; or to hunt him, close, by the patterns of
// killer_plays.rs, with its teeth in the end.
//
// It weighs what it senses: whether his hands are full, his gun is empty or points its way, how near he is, what there is to hide behind, its own
// health; and what each way has cost and brought it on this mission. That gives a chance, not an order: the better way is the likelier one, never
// the certain one, and the longer it has kept to one the likelier it turns. How long it keeps to it is chance as well. Only an opening it would be a
// fool to miss makes it think again at once.
//
// Only with the stronger weapons (missions have them since 31 Dec 2026), against the one man of a mission (`chooses`). `ISLA_CHOICE=off` leaves it out. The numbers are mine.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Style {
    #[default]
    Skirmish,
    Hunt,
}

/// How it goes with the one it is at: since when (0: none yet), until when, the harm done to him and its own health at the start, how often running.
#[derive(Clone, Copy, Debug, Default)]
pub struct Choice {
    pub style: Style,
    at: f32,
    until: f32,
    harm: f32,
    health: f32,
    times: u32,
    /// Not before this does it look for an opening again.
    opening_at: f32,
    /// Which gun comes first when both are ready: thrown afresh after every shot, among many men as well.
    pub rifle: bool,
}

/// So long it keeps to one, and how sharply it goes by its reasons (less: more by them, more: more by chance).
const KEEPS: (f32, f32) = (4.0, 9.0);
const DOUBT: f32 = 0.35;
/// It is never surer than this; but for an opening.
const SUREST: f32 = 0.86;
const TAKES_IT: f32 = 0.9;
const KEEPS_OFF: f32 = 0.35;
/// How much likelier it turns for each time that it has kept to the same.
const TIRES: f32 = 0.22;
/// It skirmishes at this distance from him (`circles` adds `RING`), and turns about now and then so that he can't lead it.
const ROUND_HIM: (f32, f32) = (130.0, 330.0);
const TURNS_ABOUT: f32 = 0.22;
/// How often the rifle comes before the green pulses.
pub const RIFLE_FIRST: f32 = 0.5;

fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_CHOICE").map_or(false, |v| v == "off"))
}

impl World {
    /// Whether it chooses at all.
    pub(super) fn chooses(&self, h: &Hunt) -> bool {
        h.stronger && self.muster.after.is_empty() && plays::on() && !off()
    }

    pub(super) fn skirmishes(&self, h: &Hunt, k: &Killer) -> bool {
        self.chooses(h) && k.arms.choice.at > 0.0 && k.arms.choice.style == Style::Skirmish
    }

    /// What speaks for hunting him rather than keeping off, as it sees things; and the weightiest reason.
    fn weighs(&self, h: &mut Hunt, k: &Killer, c: &Creature, g: &Glimpse) -> (f32, &'static str) {
        let (d, fit) = (dist(c.x, c.y, g.x, g.y), c.health / VIGOUR);
        let aimed = turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < 0.5;
        let up = self.spy.as_ref().map_or(false, |s| s.treed());
        let corners = self.has_corners(h, (g.x, g.y));
        let empty = k.arms.suspects.min(1.0);
        let all = [
            (if g.open { 0.8 } else { 0.0 }, "his hands are full"),
            (if g.weak { 0.5 } else { 0.0 }, "he is badly hurt"),
            (0.6 * empty, "he seems low on rounds"),
            (if d < 170.0 { 0.35 } else if d > 330.0 { -0.3 } else { 0.0 }, if d < 170.0 { "he is near" } else { "he is far off" }),
            // (from afar it can't get at one who has walls about him; in the open it has all the room it wants)
            (if corners { 0.35 } else { -0.3 }, if corners { "he has walls to hide behind" } else { "he stands in the open" }),
            (if aimed && !g.open && empty < 0.6 { -0.25 - 0.2 * k.wits.habits.guns } else { 0.1 }, if aimed { "his gun is on it" } else { "he looks the other way" }),
            (if self.holds_off(h, k, g) { -0.7 } else { 0.0 }, "it fears his smoke"),
            (if fit < 0.5 { -0.45 } else { 0.0 }, "it is hurt"),
            (if up { -3.0 } else { 0.0 }, "he is up a tree"),
            (0.9 * (h.book.styles[1] - h.book.styles[0]), if h.book.styles[1] > h.book.styles[0] { "hunting has worked better" } else { "keeping off has worked better" }),
        ];
        // (all else being equal it would rather not risk its skin)
        let sum: f32 = all.iter().map(|a| a.0).sum::<f32>() - KEEPS_OFF;
        let why = all.iter().max_by(|a, b| (a.0 * sum.signum()).total_cmp(&(b.0 * sum.signum()))).unwrap().1;
        (sum, why)
    }

    /// Makes up its mind, when it is time to. True if it has changed it.
    pub(super) fn chooses_style(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) -> bool {
        let now = self.time;
        let q = k.arms.choice;
        let busy = k.arms.bold > 0.0 || k.arms.rush > 0.0 || k.arms.beam.is_some() || k.arms.gathers.is_some() || k.arms.stalk.is_some();
        // (an opening: his hands are full, or it hears an empty gun; one look at each)
        let opening = q.style == Style::Skirmish && k.sees && now > q.opening_at && (g.open || k.arms.suspects >= 1.0) && dist(c.x, c.y, g.x, g.y) < CLOSES;
        let upon = q.style == Style::Skirmish && k.sees && dist(c.x, c.y, g.x, g.y) < 90.0;
        if q.at > 0.0 && (busy || !(now > q.until || opening || upon && now - q.at > 2.0)) {
            return false;
        }
        if q.at > 0.0 {
            // (what this one has brought)
            let went = ((2.0 * (h.tally.harm - q.harm) - (q.health - c.health).max(0.0)) / 100.0).clamp(-1.0, 1.0);
            let w = &mut h.book.styles[q.style as usize];
            *w = 0.6 * *w + 0.4 * went;
        }
        let (sum, why) = self.weighs(h, k, c, g);
        let bored = TIRES * q.times as f32 * if q.style == Style::Hunt { -1.0 } else { 1.0 };
        let up = self.spy.as_ref().map_or(false, |s| s.treed());
        let hunts = if opening && !up { TAKES_IT } else { (1.0 / (1.0 + (-(sum + bored) / DOUBT).exp())).clamp(if up { 0.0 } else { 1.0 - SUREST }, SUREST) };
        let style = if h.rng.chance(hunts) { Style::Hunt } else { Style::Skirmish };
        let same = q.at > 0.0 && style == q.style;
        // (against its reasons: that is what he can't foresee)
        let odd = (style == Style::Hunt) != (sum > 0.0);
        let why = if odd { "to surprise him" } else { why };
        k.arms.choice = Choice { style, at: now, until: now + h.rng.range(KEEPS.0, KEEPS.1), harm: h.tally.harm, health: c.health, times: if same { q.times + 1 } else { 0 }, opening_at: now + 4.0, ..q };
        h.book.chose[style as usize] += 1;
        h.book.turned += (q.at > 0.0 && !same) as u32;
        if !same {
            h.jot(now, c, if style == Style::Hunt { "hunts" } else { "skirmishes" }, why, (g.x, g.y));
        }
        !same
    }

    /// Skirmishing, with the rifle ready and nothing between them.
    pub(super) fn has_a_line(&self, h: &Hunt, k: &Killer, c: &Creature, g: &Glimpse, d: f32, to: f32) -> bool {
        let other = h.killers.iter().any(|q| q.id != k.id && q.arms.beam.map_or(false, |b| b.at.is_none()));
        self.skirmishes(h, k) && k.sees && !other && k.arms.gathers.is_none() && k.arms.beam.is_none() && k.arms.shoot_t <= 0.0 && (110.0..PULSE_FAR * 0.95).contains(&d) && self.view_share(c.x, c.y, g.x, g.y) > 0.0 && self.nothing_between(c, to, d)
    }

    /// One moment of a skirmish with him: round him at a run, the green pulses as often as they come, and the rifle in between, to catch him as he gets
    /// out of their way. `None`: it can't here, or has better things to do.
    pub(super) fn skirmish_on(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, d: f32, to: f32, dt: f32) -> Option<bool> {
        if !self.skirmishes(h, k) || self.time - g.at > 1.0 || self.indoors(g.x, g.y) || self.indoors(c.x, c.y) || k.arms.rush > 0.0 || nerve::on() && k.arms.smart > TOO_HOT {
            return None;
        }
        // (a clear line to him is rare, and the green ones can do without: the rifle first)
        if self.has_a_line(h, k, c, g, d, to) {
            self.starts_charge(k, c, None, to);
            let feint = !k.arms.feinted && k.wits.habits.rolls > FEINTS_AT && h.rng.chance(k.wits.habits.rolls * 0.6);
            if let Some(b) = k.arms.beam.as_mut() {
                b.feint = feint;
            }
            return Some(true);
        }
        self.fires_green(h, k, c, g);
        if h.rng.chance(TURNS_ABOUT * dt) {
            k.arms.side = -k.arms.side;
        }
        self.circles(k, c, g, ROUND_HIM).then_some(false)
    }
}
