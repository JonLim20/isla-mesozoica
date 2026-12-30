// What a hunter killer takes in: where it looks, how nearly it has noticed him, what its ears make of a sound, how much it still
// believes of a kind of clue that has led it nowhere, what it has learned of his ways, and what want of sleep does to all of it.
//
// It is meant to be fair (Jon, 26 Dec 2026: "utterly fair, it is still possible to sneak by them if you have your wits about you"):
//   - it sees only the way its head points, well ahead and poorly to the sides, and nothing behind it;
//   - it has to look at him for a while to be sure, and stops and calls before that, so there is time to get out of its sight;
//   - what hides him from any animal hides him from it: cover, stillness, creeping, the dark, walls, hills and smoke;
//   - it can be led astray by a noise, but learns if that is done too often;
//   - when it hasn't slept it is worse at everything.
use super::*;

/// Half the angle it sees well in, and half of all it sees. To the sides it makes him out from this share of the distance, and
/// takes longer over it.
pub const FOCUS: f32 = 0.62;
pub const EDGE: f32 = 1.35;
pub const ASIDE: f32 = 0.55;
const ASIDE_SLOW: f32 = 0.5;
/// A man who keeps still, crouched or flat, is made out from this share of the distance, and so much more slowly. (Standing in the open
/// he is plain enough.)
const STILL: f32 = 0.8;
const STILL_SLOW: f32 = 0.6;
/// So near it feels him there, whichever way it looks.
const TOUCH: f32 = 30.0;
/// How sure it grows in a second: at the edge of what it can see, and how much more close to. At `ODD` it stops and turns to look.
const SURE: f32 = 0.42;
const SURER: f32 = 1.5;
pub const ODD: f32 = 0.35;
/// From this on he is shown it, wherever it is.
pub const SHOWS: f32 = 0.08;
/// And how fast that goes again.
pub const FORGETS: f32 = 0.3;
/// It stands and looks for so long at what it half saw or heard, and then goes there.
const LOOKS_FOR: f32 = 1.7;
/// How fast its head turns, and how far from its body.
const TURNS: f32 = 3.4;
const NECK: f32 = 1.55;
/// Sleep: it needs 4 hours of it a day*, in fits (see `NAPS_AT` in killer.rs), and can owe twice that. Kept from it, its wits and legs begin
/// to go when it owes `WEARY`, after some 12 hours on its feet, and are at their worst when it owes `WORN_OUT`, after some 30.
pub const HOUR: f32 = DAY_SECONDS / 24.0;
pub const SLEEPS: f32 = 4.0 * HOUR;
pub(super) const OWES: f32 = 2.0 * SLEEPS;
const WEARY: f32 = 2.5 * HOUR;
const WORN_OUT: f32 = 6.0 * HOUR;
/// What it loses* when it is as tired as can be: eyes, sureness, ears, legs, and reading tracks; and what its aim strays more.
const TIRED_EYES: f32 = 0.3;
const TIRED_SURE: f32 = 0.45;
const TIRED_EARS: f32 = 0.35;
const TIRED_LEGS: f32 = 0.18;
const TIRED_TRACKS: f32 = 0.25;
const TIRED_AIM: f32 = 2.5;
/// The sight of him, or a shot of his that hits it, sharpens it* (Jon, 28 Dec 2026: "the adrenaline of being in a fight gives the hunter temporary hearing and sight boost", fading
/// "after a minute, or a time that you feel is right", at first "only ... if a shot from me lands", then also "when it has actually seen you"): all of it until `KEEN_FULL` seconds
/// after it last saw him or his last hit, bullet or arrow, then less and less until `KEEN_GONE`. Its eyes reach that much further and further round, it finds him again at once for longer, and its ears take in
/// more. (At first gone after 60 s; two minutes and sharper senses since Jon's "that last evasion was still too easy", 28 Dec 2026.) A man who creeps or lies flat gets the better of most of that: only `KEEN_SNEAK` of it counts against him.
const KEEN_FULL: f32 = 40.0;
const KEEN_SEEN: f32 = 0.5;
pub const KEEN_GONE: f32 = 120.0;
const KEEN_EYES: f32 = 0.5;
const KEEN_ROUND: f32 = 0.65;
const KEEN_QUICK: f32 = 12.0;
const KEEN_EARS: f32 = 1.1;
const KEEN_SNEAK: f32 = 0.3;
/// How much faster it goes after him with it, while it looks for him or follows his steps: not in the fight itself, which Jon wants as it is.
const KEEN_LEGS: f32 = 0.25;
/// And it goes on after him by ear alone, as long as it last heard him so lately.
pub(super) const BY_EAR: f32 = 3.0;
/// How much less it believes a kind of clue each time that led it nowhere, how little at most, and how long until that is forgotten.
const DOUBTS: f32 = 0.3;
const DOUBTS_MOST: f32 = 0.75;
const DOUBT_LASTS: f32 = 300.0;

/// What it has learned of his ways in this mission, each from 0 to 1.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Habits {
    /// That he keeps to roads, that he goes to ground in buildings, and that he rolls out of its pulses.
    pub roads: f32,
    pub rooms: f32,
    pub rolls: f32,
    /// How well he shoots: it keeps out of his sight between its pulses.
    pub guns: f32,
    /// When it last took note of where he goes.
    at: f32,
}

impl Default for Habits {
    fn default() -> Habits {
        Habits { roads: 0.4, rooms: 0.3, rolls: 0.3, guns: 0.2, at: -1e9 }
    }
}

/// Which way it looks, what has caught its eye or ear, and what it no longer trusts.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Wits {
    pub gaze: f32,
    /// Where it thinks it saw or heard something, since when, and whether by eye.
    pub odd: Option<(f32, f32, f32, bool)>,
    /// When it last stopped for something.
    pub(super) stopped: f32,
    doubts: Vec<(Sign, f32, f32)>,
    /// What it has been to see and found nothing at, and what it has seen and needn't be told again.
    been: Vec<(Sign, f32, f32)>,
    known: Vec<(Sign, f32, f32)>,
    pub habits: Habits,
    /// It stands where it thinks he will pass, and looks to where he should come from.
    pub waits: bool,
    pub from: (f32, f32),
    /// The settlements where he has already taken a shard: he has no more business there.
    pub done: Vec<usize>,
    /// Where it has lately looked about, and when.
    pub looked: Vec<(f32, f32, f32)>,
    /// How far it has gone on from the last print without finding another.
    pub(super) cast: u32,
    /// When it may lie down again.
    pub nap_at: f32,
    /// Whether its guesses have been given somewhere to go since the last clue.
    pub(super) sorted: bool,
    /// It had him in sight, and he hasn't been told yet that it has lost him.
    pub(super) had: bool,
    /// What it is about against all reason, and when it may next have such a whim. (killer_mood.rs)
    #[serde(skip)]
    pub whim: Option<mood::Whim>,
    /// The door that is shut fast at the house it is trying, and what it means to do about it.
    #[serde(skip)]
    pub(in crate::sim) door: Option<Fast>,
    #[serde(skip)]
    pub(in crate::sim) whim_t: f32,
}

/// A door that is shut fast, whether it has made up its mind to break it down, and the blows it has struck.
#[derive(Clone, Copy, Debug)]
pub struct Fast {
    pub house: usize,
    pub which: usize,
    pub breaks: bool,
    pub blows: u32,
}

impl Wits {
    /// How much less it believes such a clue now, 0 to 1.
    pub fn doubt(&self, what: Sign, now: f32) -> f32 {
        self.doubts.iter().find(|d| d.0 == what).map_or(0.0, |d| d.1 * (1.0 - (now - d.2) / DOUBT_LASTS).clamp(0.0, 1.0))
    }

    fn doubts_more(&mut self, what: Sign, now: f32) {
        let d = (self.doubt(what, now) + DOUBTS).min(DOUBTS_MOST);
        self.doubts.retain(|q| q.0 != what);
        self.doubts.push((what, d, now));
    }

    pub(super) fn knows(&self, what: Sign, x: f32, y: f32) -> bool {
        self.known.contains(&(what, x, y))
    }

    pub(super) fn notes(&mut self, what: Sign, x: f32, y: f32) {
        if self.known.len() >= 60 {
            self.known.remove(0);
        }
        self.known.push((what, x, y));
    }
}

impl Killer {
    /// How tired it is: 0 while it has had its naps, 1 when it can hardly stand.
    pub fn tired(&self) -> f32 {
        ((self.owed - WEARY) / (WORN_OUT - WEARY)).clamp(0.0, 1.0)
    }

    /// Its eyes fall shut for a moment as it stands: only when it is tired, and more and more often.
    pub fn nods(&self, now: f32) -> bool {
        let t = self.tired();
        t > 0.25 && self.pause > 0.0 && !self.sees && self.wits.odd.is_none() && (now / 6.0 + self.id as f32 * 0.37).fract() < 0.45 * t
    }

    pub fn legs(&self) -> f32 {
        let roused = if matches!(self.plan, Plan::Trail(..) | Plan::Search) { KEEN_LEGS * self.keen() } else { 0.0 };
        (1.0 - TIRED_LEGS * self.tired()) * (1.0 + roused)
    }

    pub(super) fn reads_right(&self, many: bool) -> f32 {
        (if many { READS_RIGHT } else { 1.0 }) - TIRED_TRACKS * self.tired()
    }

    pub fn strays(&self) -> f32 {
        1.0 + TIRED_AIM * self.tired()
    }

    /// What its ears are worth just now, against standing up and wide awake: it hears best when it stands and listens.
    pub(super) fn ears(&self, c: &Creature) -> f32 {
        (1.0 - TIRED_EARS * self.tired()) * if c.speed_now < 5.0 { 1.15 } else if c.speed_now > 60.0 { 0.75 } else { 1.0 }
    }

    /// How much his last hit has sharpened it, 1 at first and 0 two minutes after, or its last sight of him, half as much.
    pub fn keen(&self) -> f32 {
        if keen_off() { 0.0 } else { {
            let left = |t: f32| (t / (KEEN_GONE - KEEN_FULL)).clamp(0.0, 1.0);
            left(self.arms.hit_t).max(KEEN_SEEN * left(self.arms.keen_t))
        } }
    }

    /// What that is worth to its ears against a sound of his that carries so far (creeping is quieter than a walk).
    pub(super) fn keen_ears(&self, reach: f32) -> f32 {
        1.0 + KEEN_EARS * self.keen() * if reach < super::super::FOOTFALL { KEEN_SNEAK } else { 1.0 }
    }

    /// How nearly it has noticed him, for the sign over it: 0 to 1, and whether it only wonders at something.
    pub fn sign(&self, now: f32) -> f32 {
        if self.plan == Plan::Sleep {
            0.0
        } else if self.sees || self.plan == Plan::Fight {
            1.0
        } else if self.wits.odd.map_or(false, |o| now - o.2 < 4.0) {
            self.notice.clamp(ODD, 0.99)
        } else {
            self.notice.min(0.99)
        }
    }
}

pub fn keen_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ISLA_KEEN").map_or(false, |v| v == "off"))
}

/// How much of its keenness counts against him as he goes now.
fn keen_on(k: &Killer, s: &Spy) -> f32 {
    k.keen() * if s.keeps_low() { KEEN_SNEAK } else { 1.0 }
}

impl World {
    /// The way to one that he doesn't see but that is noticing him. (An arc beside him on the screen.)
    pub fn arc_of(&self, k: &Killer) -> Option<f32> {
        let c = self.get(k.id)?;
        self.way_to(k).filter(|_| !self.spy_sees(c.x, c.y, c.radius() * c.draw_scale()))
    }

    /// The way to one that is noticing him, whether he sees it or not: it may be past the edge of his screen.
    pub fn way_to(&self, k: &Killer) -> Option<f32> {
        let s = self.spy.as_ref().filter(|s| !s.kit.asleep)?;
        let c = self.get(k.id)?;
        (k.sign(self.time) > SHOWS && k.notice > SHOWS).then(|| (c.y - s.y).atan2(c.x - s.x))
    }

    /// How far a man as he now stands is made out by this one, looking straight at him, with nothing in between.
    pub fn killer_reach(&self, k: &Killer) -> f32 {
        let Some(s) = &self.spy else { return 0.0 };
        let Some(c) = self.get(s.id) else { return 0.0 };
        let lit = self.hunt.as_ref().map_or(false, |h| h.show.flares.iter().any(|f| f.lights(s.x, s.y)));
        self.reach_to(k, s, c, sleep::night_depth(self.time_of_day()), lit)
    }

    /// What keeping still, crouched or lying flat, takes off how far they see him.
    pub(in crate::sim) fn kept_from_killers(&self, s: &Spy) -> f32 {
        if s.keeps_low() && self.get(s.id).map_or(false, |c| c.speed_now < 3.0) { STILL } else { 1.0 }
    }

    fn reach_to(&self, k: &Killer, s: &Spy, him: &Creature, dark: f32, lit: bool) -> f32 {
        self.killer_sight(dark, lit) * s.seen_by_killers() * if self.in_cover(him.x, him.y) { 0.5 } else { 1.0 } * self.kept_from_killers(s) * (1.0 - TIRED_EYES * k.tired()) * (1.0 + KEEN_EYES * keen_on(k, s))
    }

    /// How sure it grows of him in a second as it stands now; none if it can't see him.
    pub(super) fn makes_him_out(&self, k: &Killer, c: &Creature, him: &Creature, dark: f32, lit: bool) -> Option<f32> {
        let s = self.spy.as_ref()?;
        let d = dist(c.x, c.y, him.x, him.y);
        if self.is_dazed(c.id) || k.nods(self.time) || d > EYES * 1.6 || self.smoke_hides(c, him) {
            return None;
        }
        let share = self.view_of(c, him);
        if share <= 0.0 {
            return None;
        }
        let off = turn_between((him.y - c.y).atan2(him.x - c.x), k.wits.gaze).abs();
        if d < TOUCH + him.radius() {
            return Some(4.0);
        }
        // (head down over its food it hardly looks about)
        let ahead = off < FOCUS && !(k.plan == Plan::Feed && c.speed_now < 5.0);
        let keen = keen_on(k, s);
        if off > EDGE + KEEN_ROUND * keen {
            return None;
        }
        let far = if self.keeps_off(k.id) { fight::FAR_EYES } else { 1.0 } * self.reach_to(k, s, him, dark, lit) * share.min(1.0) * self.noticed(c, him) * self.vantage(c.x, c.y, him.x, him.y) * if ahead { 1.0 } else { ASIDE };
        if d > far || !self.line_of_sight(c.x, c.y, him.x, him.y) || self.view_blocked(c.x, c.y, him.x, him.y, him.radius()) {
            return None;
        }
        let near = 1.0 - d / far;
        // (what it had in its eye just now it finds again at once)
        let quick = if k.seen.map_or(false, |g| self.time - g.at < 6.0 + KEEN_QUICK * keen) { 4.0 } else { 1.0 };
        Some((SURE + SURER * near * near) * quick * if ahead { 1.0 } else { ASIDE_SLOW } * if him.speed_now < 3.0 && s.keeps_low() { STILL_SLOW } else { 1.0 } * (1.0 - TIRED_SURE * k.tired()))
    }

    /// Something half seen or heard: it stops and turns to look. He hears it wonder.
    pub(super) fn wonders(&mut self, k: &mut Killer, c: &Creature, x: f32, y: f32, saw: bool) {
        let now = self.time;
        if k.sees || matches!(k.plan, Plan::Fight | Plan::Break) || now < k.lull {
            return;
        }
        // (what it saw weighs more than what it heard)
        if k.wits.odd.map_or(false, |o| o.3 && !saw) {
            return;
        }
        let new = k.wits.odd.is_none();
        k.wits.odd = Some((x, y, if new { now } else { k.wits.odd.unwrap().2 }, saw));
        if new && now - k.wits.stopped > 5.0 {
            k.wits.stopped = now;
            if !matches!(k.plan, Plan::Feed | Plan::Prey(_)) {
                k.pause = k.pause.max(LOOKS_FOR);
            }
            if let Some(s) = self.spy.as_mut() {
                s.cue_at("killer_wonder", 0.8, c.x, c.y, 900.0);
            }
        }
    }

    /// It has stood and looked long enough at what it half saw. Where it was, to go and see, if it was something seen.
    pub(super) fn done_wondering(&self, k: &mut Killer) -> Option<(f32, f32)> {
        let (x, y, at, saw) = k.wits.odd?;
        if k.sees {
            k.wits.odd = None;
            return None;
        }
        if self.time - at < LOOKS_FOR || k.notice >= ODD {
            return None;
        }
        k.wits.odd = None;
        saw.then_some((x, y))
    }

    /// Its head: towards him while it has him, or what it wonders at; else it looks about as it goes, further round when it stands.
    pub(super) fn looks_about(&self, k: &mut Killer, c: &Creature, dt: f32) {
        let t = self.time + k.id as f32 * 1.7;
        let to = |x: f32, y: f32| (y - c.y).atan2(x - c.x);
        let beam = k.arms.beam.map(|b| b.a);
        let word = word_of(k).filter(|_| fight::stalk::on() && k.plan == Plan::Fight);
        let had = k.seen.filter(|g| self.time - g.at < 3.0).map(|g| to(g.x, g.y));
        let had = word.filter(|w| self.time - w.2 < 6.0).map(|w| to(w.0, w.1)).or(had);
        let odd = k.wits.odd.map(|o| to(o.0, o.1));
        let want = if k.plan == Plan::Sleep { Some(c.heading) } else { beam.or(had.filter(|_| k.plan != Plan::Break || k.sees)).or(odd) };
        let want = want.unwrap_or_else(|| c.heading + match k.plan {
            // (nose to the ground)
            Plan::Trail(..) => 0.35 * (t * 1.1).sin(),
            Plan::Feed if c.speed_now < 5.0 => 0.25 * (t * 0.7).sin(),
            Plan::House(_) => 0.9 * (t * 1.6).sin(),
            _ if k.pause > 0.0 => 1.1 * (t * 1.1).sin(),
            _ => 0.7 * (t * 0.9).sin(),
        });
        let turn = TURNS * (1.0 - 0.4 * k.tired()) * dt;
        k.wits.gaze += turn_between(want, k.wits.gaze).clamp(-turn, turn);
        let off = turn_between(k.wits.gaze, c.heading);
        k.wits.gaze = c.heading + off.clamp(-NECK, NECK);
    }

    /// It has come to where a clue pointed and found nothing: it thinks less of such clues for a while. (And more of them again when one pays.)
    pub(super) fn weighs_clues(&self, k: &mut Killer, c: &Creature) {
        let now = self.time;
        let Some(l) = k.lead else { return };
        if !matches!(l.what, Sign::Noise | Sign::CamOff | Sign::Fire | Sign::Smoke | Sign::Wildfire | Sign::Barricade | Sign::Glimpse | Sign::Deino) {
            return;
        }
        if k.sees {
            k.wits.doubts.retain(|q| q.0 != l.what);
        } else if now - l.at > 3.5 && dist(c.x, c.y, l.x, l.y) < if l.what == Sign::Wildfire { fire::HAS_BEEN } else { 90.0 + l.err.min(60.0) } && !k.wits.been.iter().rev().take(3).any(|q| q.0 == l.what && dist(q.1, q.2, l.x, l.y) < 5.0) {
            if k.wits.been.len() >= 20 {
                k.wits.been.remove(0);
            }
            k.wits.been.push((l.what, l.x, l.y));
            k.wits.doubts_more(l.what, now);
        }
    }

    /// What it learns of his ways from knowing where he was: whether he keeps to the road, or indoors.
    pub(super) fn learns_ways(&self, k: &mut Killer, clue: &Clue) {
        if clue.err > 60.0 || clue.what.trust() < 0.8 || clue.at - k.wits.habits.at < 25.0 {
            return;
        }
        let road = self.road_near(clue.x, clue.y, 70.0).is_some();
        let room = self.indoors(clue.x, clue.y);
        let h = &mut k.wits.habits;
        h.at = clue.at;
        // (a shard is always in a building: that says nothing of him)
        if clue.what != Sign::Shard {
            h.rooms += 0.25 * (room as u8 as f32 - h.rooms);
        }
        if !room {
            h.roads += 0.25 * (road as u8 as f32 - h.roads);
        }
    }
}
