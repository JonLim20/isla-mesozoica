// Changing its tactics (Jon, 27 Dec 2026: "maybe have a rota of different attack patterns, that it tries when the situation demands. a fight
// that is not going well forces it to change its patterns ... I am feeling very comfortable fighting it, but would be discombobulated if it
// changed up its tactics").
//
// It fights by one pattern at a time (`Play`). Which one, it judges by what it senses: how near he is, whether there are houses, whether he
// seems to be out of rounds or keeps to one spot, its own health; by what has worked against him so far on this mission (`Book`, which the
// two of them share); and by some chance. Every few seconds it weighs the harm done against the harm taken. A pattern that costs it more
// than it brings is dropped, marked down and not taken up again at once, and it roars as it changes its mind. It keeps to each for a while,
// or it would only look confused.
//
// What it does at all times (leaping aside, vanishing when badly hurt, the last charge) goes on whatever the pattern: see killer_nerve.rs and
// killer_stalk.rs. `ISLA_PLAYS=off` leaves the patterns out. A child of killer_fight.rs. The numbers are mine.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Play {
    /// Round him at a distance, with rifle and green pulses (as it always fought until then).
    #[default]
    Skirmish,
    /// At him with its teeth, again and again.
    Rush,
    /// From corner to corner: out, a shot, and behind another.
    Corners,
    /// A grenade or green pulses to drive him from where he stands, and in after them.
    Flush,
    /// Out of his sight, and at him from behind (killer_stalk.rs).
    Stalk,
}

pub const ALL: [Play; 5] = [Play::Skirmish, Play::Rush, Play::Corners, Play::Flush, Play::Stalk];

impl Play {
    pub fn words(self) -> &'static str {
        match self {
            Play::Skirmish => "skirmish",
            Play::Rush => "rush",
            Play::Corners => "corner fight",
            Play::Flush => "flush out",
            Play::Stalk => "stalk",
        }
    }
}

/// How the pattern it is at has gone so far.
#[derive(Clone, Copy, Debug, Default)]
pub struct Played {
    /// Since when (0: it has none yet), and how things stood then: the harm done to him, and its own health.
    at: f32,
    harm: f32,
    health: f32,
    /// How far on it is with it, and since when; and when it last stepped out from a corner.
    step: u8,
    step_at: f32,
    /// Where it steps out to from its corner.
    out: (f32, f32),
    /// Where he stood when it last took note, and since when he has kept to that spot.
    spot: (f32, f32),
    spot_at: f32,
    /// When it last had him in sight. After some time without, the next sight of him is a new fight.
    seen: f32,
}

/// What they have learned of him on this mission. (Not saved: a run that is left off and opened again starts it afresh.)
#[derive(Clone, Debug, Default)]
pub struct Book {
    /// How well each pattern has worked, from -1 to 1.
    pub worth: [f32; ALL.len()],
    /// How often a burst of his has caught one of them.
    pub bursts: u32,
    /// How often one was caught in his smoke. (killer_learns.rs)
    pub smokes: u32,
    /// How often each was taken up, and how often one was dropped because it was losing.
    pub tried: [u32; ALL.len()],
    pub dropped: u32,
    /// How well skirmishing and hunting have worked, how often it chose each, and how often it turned from one to the other. (killer_choice.rs)
    pub styles: [f32; 2],
    pub chose: [u32; 2],
    pub turned: u32,
}

/// It keeps to a pattern for so long at least, and drops it when it has brought nothing after so long.
const KEEPS_TO: f32 = 6.0;
const NOTHING_FOR: f32 = 16.0;
/// It is losing when it has lost so much more health than twice what it has cost him.
const LOSING: f32 = 60.0;
/// How long after a bite it bites again in a rush.
pub const RUSH_BITES: f32 = 1.8;
/// He keeps to one spot if he has moved no further than this for so long.
const SPOT: (f32, f32) = (70.0, 5.0);
/// Two bursts, and it knows his opening: it keeps further off than a burst reaches, out of sight, until the gun is empty.
const KNOWS_BURSTS: u32 = 2;
const BURST_REACHES: f32 = 270.0;
/// If he comes round its corner this near it goes for him all the same; and after so long it steps out and fires from there.
const POUNCES: f32 = 130.0;
const HOLDS_OUT: f32 = 7.0;
const TOO_LATE: f32 = 120.0;
/// How long it shows itself at a corner.
const SHOWS_FOR: f32 = 6.0;
/// It steps out no further than this, and no nearer to him than this.
const STEPS: f32 = 170.0;
const NOT_NEARER: f32 = 110.0;
/// It steps out after him as long as it last heard or saw him so lately.
pub const AFTER_HIM: f32 = 15.0;
/// How long its pulses or grenade have to drive him out before it comes in after them.
const FLUSHED: f32 = 1.4;

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    stalk::on() && *ON.get_or_init(|| std::env::var("ISLA_PLAYS").map_or(true, |v| v != "off"))
}

impl World {
    /// Whether there are walls about `p` to fight round.
    pub(super) fn has_corners(&self, h: &mut Hunt, p: (f32, f32)) -> bool {
        let n = (0..10).filter(|_| {
            let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), h.rng.range(120.0, 300.0));
            self.view_share(p.0, p.1, p.0 + a.cos() * r, p.1 + a.sin() * r) <= 0.0
        });
        n.count() >= 3
    }

    /// Whether he has the revolver in his hand, loaded for all it knows: it hasn't heard him empty it.
    fn burst_ready(&self, k: &Killer) -> bool {
        k.arms.suspects < 0.8 && k.seen.map_or(false, |g| self.time - g.at < 8.0) && self.spy.as_ref().map_or(false, |s| s.tool == Tool::Revolver)
    }

    /// Which pattern suits best now, other than `not`.
    fn picks_play(&self, h: &mut Hunt, k: &Killer, c: &Creature, g: &Glimpse, not: Option<Play>) -> (Play, &'static str) {
        let (d, fit) = (dist(c.x, c.y, g.x, g.y), c.health / VIGOUR);
        let corners = self.has_corners(h, (g.x, g.y));
        // (his opening, which it has learned)
        if h.book.bursts >= KNOWS_BURSTS && self.burst_ready(k) && not != Some(Play::Corners) {
            // (too near to get away from it: at him before he has begun)
            return if d < TOO_LATE && !self.holds_off(h, k, g) { (Play::Rush, "it knows his opening burst, and is near") } else { (Play::Corners, "it knows his opening burst") };
        }
        let still = self.time - k.arms.played.spot_at > SPOT.1;
        let hunts = self.chooses(h);
        let mut best = (f32::MIN, (Play::Skirmish, "")) ;
        for (n, p) in ALL.into_iter().enumerate() {
            let (suits, why) = match p {
                // (it has chosen to hunt him: that is another matter)
                Play::Skirmish if hunts => (0.1, "nothing better"),
                Play::Skirmish => (0.45, "nothing better"),
                Play::Rush if fit < 0.4 || self.holds_off(h, k, g) => continue,
                Play::Rush => {
                    let low = k.arms.suspects.min(1.0);
                    (0.1 + 0.6 * low + if g.open || g.weak { 0.5 } else { 0.0 } + if d < 180.0 { 0.25 } else { 0.0 }, if g.open { "his hands are full" } else if g.weak { "he is badly hurt" } else if low > 0.6 { "he seems low on rounds" } else { "he is near" })
                }
                Play::Corners => (if corners { 0.4 + 0.25 * k.wits.habits.guns } else { -0.5 }, "there are houses, and he shoots well"),
                Play::Flush => (if still { 0.75 } else { 0.05 }, "he keeps to one spot"),
                Play::Stalk => (0.1 + if fit < 0.6 { 0.35 } else { 0.0 } + if !k.sees { 0.3 } else { 0.0 } + if corners { 0.1 } else { 0.0 }, if fit < 0.6 { "it is hurt" } else { "he has lost sight of it" }),
            };
            let v = suits + 0.8 * h.book.worth[n] + h.rng.range(0.0, 0.3) - if not == Some(p) { 5.0 } else { 0.0 };
            if v > best.0 {
                best = (v, (p, why));
            }
        }
        best.1
    }

    /// Takes up a pattern.
    fn takes_up(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, p: Play, why: &str) {
        let now = self.time;
        k.arms.play = p;
        k.arms.played = Played { at: now, harm: h.tally.harm, health: c.health, step: 0, step_at: now, ..k.arms.played };
        h.book.tried[p as usize] += 1;
        h.jot(now, c, "pattern", format!("{}: {why}", p.words()), (g.x, g.y));
        match p {
            Play::Rush if k.arms.truce <= 0.0 && k.arms.stalk.is_none() => self.strikes(h, k, c, "in a rush"),
            Play::Stalk if k.arms.stalk.is_none() => self.slips_off(h, k, c, g),
            // (a shot at him first, if it has him in sight and needn't fear his burst)
            Play::Corners if k.sees && !self.wary_of_burst(h, k, dist(c.x, c.y, g.x, g.y)) => (k.arms.played.step, k.arms.played.out) = (1, (c.x, c.y)),
            Play::Corners if k.arms.stalk.is_none() => self.slips_round(h, k, c, g),
            Play::Flush => (k.arms.green_t, k.arms.lob_t) = (k.arms.green_t.min(0.3), k.arms.lob_t.min(0.3)),
            _ => {}
        }
    }

    /// Its pattern goes on, or it takes up another.
    pub(super) fn plays(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        if self.keeps_off(k.id) {
            k.arms.play = Play::default();
            return;
        }
        if !on() || k.arms.melee_only || self.indoors(g.x, g.y) || self.indoors(c.x, c.y) {
            return;
        }
        // (hurt that badly, it is out of his sight first: killer_stalk.rs)
        if k.arms.stalk.is_none() && k.arms.bold <= 0.0 && k.arms.smart > stalk::VANISHES {
            return;
        }
        // (which of its two ways: killer_choice.rs)
        if self.chooses(h) {
            let turned = self.chooses_style(h, k, c, g);
            if self.skirmishes(h, k) {
                if turned || k.arms.play != Play::Skirmish {
                    self.takes_up(h, k, c, g, Play::Skirmish, "it keeps its distance");
                }
                k.arms.played.seen = self.time;
                return;
            }
            if turned {
                let (p, why) = self.picks_play(h, k, c, g, Some(Play::Skirmish));
                self.takes_up(h, k, c, g, p, why);
                k.arms.played.seen = self.time;
                return;
            }
        }
        let now = self.time;
        if dist(g.x, g.y, k.arms.played.spot.0, k.arms.played.spot.1) > SPOT.0 {
            (k.arms.played.spot, k.arms.played.spot_at) = ((g.x, g.y), now);
        }
        // (a new fight, or one it comes back to)
        let q = k.arms.played;
        if q.at <= 0.0 || now - q.seen > 8.0 {
            // (not before it has him in sight)
            if !k.sees {
                return;
            }
            k.arms.played.seen = now;
            // (round its corner it had him out of its sight: that is the same fight)
            if q.at > 0.0 && k.arms.play == Play::Corners && (q.step == 1 || k.arms.stalk.is_some()) {
                return self.goes_on(h, k, c, g);
            }
            let (p, why) = self.picks_play(h, k, c, g, None);
            self.takes_up(h, k, c, g, p, why);
            return;
        }
        if k.sees {
            k.arms.played.seen = now;
        }
        let (dealt, taken, t) = (h.tally.harm - q.harm, (q.health - c.health).max(0.0), now - q.at);
        // (in the middle of a rush or out of his sight it doesn't think again)
        let busy = k.arms.bold > 0.0 || k.arms.beam.is_some() || k.arms.gathers.is_some() || k.arms.stalk.map_or(false, |s| s.way == stalk::Way::Away);
        let losing = taken - 2.0 * dealt > LOSING;
        if t > KEEPS_TO && !busy && (losing || (t > NOTHING_FOR && dealt < 1.0) || t > 3.0 * NOTHING_FOR) {
            let n = k.arms.play as usize;
            let went = ((2.0 * dealt - taken) / 100.0).clamp(-1.0, 1.0);
            h.book.worth[n] = 0.5 * h.book.worth[n] + 0.5 * went;
            h.book.dropped += losing as u32;
            let (p, why) = self.picks_play(h, k, c, g, (went < 0.3).then_some(k.arms.play));
            if p != k.arms.play && k.arms.roar.is_none() && now - k.arms.roared > 4.0 {
                // (he is to hear that it has changed its mind)
                self.roars(h, k, c, FRIGHT_AT_HIM);
            }
            let why = if losing { format!("the last one was losing; {why}") } else { why.to_string() };
            self.takes_up(h, k, c, g, p, &why);
            return;
        }
        self.goes_on(h, k, c, g);
    }

    fn goes_on(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse) {
        let now = self.time;
        let d = dist(c.x, c.y, g.x, g.y);
        let free = k.arms.stalk.is_none() && k.arms.duck.is_none() && k.arms.bold <= 0.0 && k.arms.truce <= 0.0;
        match k.arms.play {
            Play::Rush => {
                if free && k.sees && k.arms.rush <= 0.0 && k.arms.bite_t <= 0.0 && d < 360.0 && !self.holds_off(h, k, g) {
                    self.strikes(h, k, c, "again");
                }
            }
            Play::Corners => {
                if k.arms.stalk.is_some() {
                    k.arms.played.step_at = now;
                } else if free && k.arms.beam.is_none() && k.arms.gathers.is_none() {
                    let q = k.arms.played;
                    if q.step == 0 && k.sees && k.arms.smart < 45.0 && k.arms.shoot_t < 1.2 && !self.wary_of_burst(h, k, d) {
                        // (it has him in sight already)
                        (k.arms.played.step, k.arms.played.step_at, k.arms.played.out) = (1, now, (c.x, c.y));
                    } else if q.step == 0 || k.arms.fired > q.step_at || now - q.step_at > SHOWS_FOR || k.arms.smart > 45.0 {
                        // (it has fired, or shown itself long enough: behind another corner)
                        k.arms.played.step = 0;
                        self.slips_round(h, k, c, g);
                    }
                }
            }
            Play::Flush => {
                if k.arms.played.step == 0 {
                    let had = h.tally.grenades + h.tally.greens;
                    if free && k.sees && k.arms.lob_t <= 0.0 && d < LOBS {
                        self.lobs(h, k, c, (g.x, g.y));
                    }
                    if h.tally.grenades + h.tally.greens > had || !h.show.greens.is_empty() {
                        (k.arms.played.step, k.arms.played.step_at) = (1, now);
                    }
                } else if free && now - k.arms.played.step_at > FLUSHED && k.arms.bite_t <= 0.0 && d < 360.0 {
                    k.arms.played.step = 0;
                    if !self.holds_off(h, k, g) {
                        self.strikes(h, k, c, "after its grenade or pulses");
                    }
                }
            }
            Play::Stalk => {
                if free && k.sees && now - k.arms.played.step_at > 4.0 {
                    k.arms.played.step_at = now;
                    self.slips_off(h, k, c, g);
                }
            }
            Play::Skirmish => {}
        }
    }

    /// Out from its corner to the nearest place from which it has a clear shot at where he is. False if there is none near.
    pub(super) fn steps_out(&self, h: &mut Hunt, k: &mut Killer, c: &Creature, him: (f32, f32)) -> bool {
        let wary = h.book.bursts >= KNOWS_BURSTS && self.burst_ready(k);
        let mut best: Option<(f32, (f32, f32))> = None;
        for _ in 0..24 {
            let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), h.rng.range(20.0, STEPS));
            let p = (c.x + a.cos() * r, c.y + a.sin() * r);
            let d = dist(p.0, p.1, him.0, him.1);
            if d < NOT_NEARER || !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.3 || self.indoors(p.0, p.1) || self.wall_between(c.x, c.y, p.0, p.1) || !self.shows_at(him, p, c.radius()) {
                continue;
            }
            let cost = r + if wary && d < BURST_REACHES { 150.0 } else { 0.0 };
            if best.map_or(true, |b| cost < b.0) {
                best = Some((cost, p));
            }
        }
        let Some((_, out)) = best else { return false };
        (k.arms.played.step, k.arms.played.step_at, k.arms.played.out) = (1, self.time, out);
        k.arms.stalk = None;
        k.arms.shoot_t = k.arms.shoot_t.min(0.3);
        k.arms.green_t = k.arms.green_t.min(0.8);
        k.arms.spot_t = 0.0;
        true
    }

    /// On its way out from a corner, not yet with him in sight.
    pub(super) fn looks_out(&self, k: &mut Killer, c: &Creature) -> bool {
        let q = k.arms.played;
        if !on() || k.arms.play != Play::Corners || q.step != 1 || k.arms.rush > 0.0 || self.time - q.step_at > SHOWS_FOR || dist(c.x, c.y, q.out.0, q.out.1) < 12.0 {
            return false;
        }
        (k.goal, k.pace) = (q.out, CHARGE);
        true
    }

    /// Whether it lies at a corner only for a moment, to step out and fire; and whether it waits there for him to empty his gun first.
    pub(super) fn at_corners(&self, h: &Hunt, k: &Killer) -> (bool, bool) {
        let c = on() && k.arms.play == Play::Corners;
        (c, c && h.book.bursts >= KNOWS_BURSTS && self.burst_ready(k) && self.time - k.arms.played.at < HOLDS_OUT)
    }

    /// Whether he, at `d`, could give it a burst it has learned to keep out of.
    pub(super) fn wary_of_burst(&self, h: &Hunt, k: &Killer, d: f32) -> bool {
        on() && k.arms.play == Play::Corners && h.book.bursts >= KNOWS_BURSTS && d > POUNCES && d < BURST_REACHES && self.burst_ready(k)
    }
}
