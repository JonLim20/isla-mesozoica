// The hunter killers of The Spy's Tale (Jon, 25 Dec 2026): two Deinonychus rebuilt for one purpose, to find the spy and kill
// him. This file is what they know, how they work out where he is, and how they get there; killer_fight.rs is what they do to him
// and to the animals in their way.
//
// Like the spy, each stands on the island as an animal (a Deinonychus to the others' eyes) that `update_creature` leaves alone.
//
// They never look up where he is. `hunt_senses` is the only part that may see the spy, and all it may do with that is hand a
// hunter a `Clue`: a place, how far out it may be, and when it was true. `hunt_thinks` works from the clues alone, and is called
// with the spy taken off the world, so that it can't read him by mistake (`--spy-test hunters` checks it as well).
// Each keeps a few hundred guesses of where he may be, which walk on as a man would, go when it looks and he isn't there, and
// gather where a clue puts him. It heads for where most of them will be by the time it gets there.
//
// Without them (The Living Island, or ISLA_KILLERS=off) none of this runs and no random number is drawn. They have dice of their own.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[path = "killer_file.rs"]
pub mod file;
#[path = "killer_fight.rs"]
pub mod fight;
#[path = "killer_tracks.rs"]
pub mod tracks;
#[path = "killer_pack.rs"]
pub mod pack;
#[path = "killer_fire.rs"]
pub mod fire;
#[path = "killer_press.rs"]
pub mod press;
#[path = "killer_sense.rs"]
pub mod sense;
#[path = "killer_guess.rs"]
pub mod guess;
#[path = "killer_mood.rs"]
pub mod mood;
#[path = "spite.rs"]
pub mod spite;
use fight::*;
use guess::*;
use sense::*;

/// How many there are.* (`World::killers_wanted` says how many a mission has: Jon is comparing one with two.)
pub const HOW_MANY: usize = 2;

/// Whether they have the stronger weapons: `ISLA_STRONGER=off` is how they were before 31 Dec 2026, to compare.
fn strong() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !*OFF.get_or_init(|| std::env::var("ISLA_STRONGER").map_or(false, |v| v == "off"))
}
/// (Jon, 25 Dec 2026: slightly bigger than a Utahraptor, but able to get into every building.) Its size, for a Deinonychus of 1: a
/// radius of 13.5, where the biggest Utahraptor has 13. Between walls it makes itself this
/// narrow (half its width; a Deinonychus is 7.5): the tightest way into any building found was 6.5.
pub const SIZE: f32 = 1.35;
pub const SQUEEZES: f32 = 6.0;
/// Health.* (What a bullet does to it: see `armour` in killer_fight.rs.)
/// (300, then 450, then "slightly reduce health": all Jon, 27 Dec 2026.)
pub const VIGOUR: f32 = 400.0;
/// Paces: crossing the island, with fresh news of him, on a trail (he walks at 45), and in a fight.
const CRUISE: f32 = 48.0;
const HASTE: f32 = 68.0;
const TRAILING: f32 = 55.0;
pub(super) const CHARGE: f32 = 94.0;
/// How far it sees by day and at night: nearly as far as he does*. (430 and 237 until 27 Dec 2026, when Jon found them short-sighted by
/// day. Which way it looks, and how soon it is sure: killer_sense.rs.)
pub(in crate::sim) const EYES: f32 = 0.92 * super::SIGHT;
pub(in crate::sim) const EYES_NIGHT: f32 = 0.95 * super::SIGHT_NIGHT;
/// How far a gunshot carries to it*, and how much better than an animal's its ears are otherwise.
const HEARS_GUNS: f32 = 7000.0;
const KEEN: f32 = 1.5;
/// Tracks: how long they last on mud and sand and on grass and leaves. None on roads*, floors, rock or in water. A print every so far.
const PRINT_SOFT: f32 = 600.0;
const PRINT_GRASS: f32 = 240.0;
const PRINT_GAP: f32 = 45.0;
/// How near it must come to one to notice it, how often it reads the direction right, and over how wide a gap it can pick them up again.
const PRINT_NEAR: f32 = 60.0;
/// Roused by a shot of his (`keen`), it finds his every step*, on paving and floors too (Jon, 28 Dec 2026: "maybe adrenaline gives ability to
/// track on pavement and concrete so its not as easy to lose in a big building"): this near, and as long as they are no older than this.
const STEPS_NEAR: f32 = 120.0;
const STEPS_LAST: f32 = 60.0;
const STEPS_FROM: f32 = 500.0;
/// One that saw him go into a house finds his steps in there without that* (Jon, 28 Dec 2026), for so long, and only those of his first
/// seconds inside: if he moves on it loses him.
const SAW_IN: f32 = 25.0;
const FIRST_STEPS: f32 = 6.0;
/// One that has really seen him* (Jon, 28 Dec 2026: "maybe adrenaline should kick in when it has actually seen you") finds the steps he took in
/// the next so many seconds, for so long after its last sight of him. Those he crept are gone after `CREPT`: that is how to break the trail.
const SAW_LAST: f32 = 40.0;
const NEXT_STEPS: f32 = 8.0;
const CREPT: f32 = 5.0;
/// What the rain leaves of its hearing. It wakes to a man walking up to within the first of these, or creeping up to within the second.
const IN_RAIN: f32 = 0.6;
const WAKES: (f32, f32) = (55.0, 24.0);
/// It sleeps in fits, not all at once*: a nap of so long (0.4 to 1 hour) whenever it owes half an hour or more, and up again for a while
/// between them. It lies down once it has had no news of him for `QUIET` seconds, and so much sooner when it is worn out.
const NAPS_AT: f32 = 0.5 * HOUR;
const NAP: (f32, f32) = (0.4 * HOUR, HOUR);
const BETWEEN: (f32, f32) = (45.0, 130.0);
/// (150 until 1 Jan 2027.)
const QUIET: f32 = 330.0;
const SOONER: f32 = 100.0;
/// For the music: a fight goes on for so long after its last sight of him while it only draws off, and so long after a blow on his door or
/// a grenade near him.
const DRAWS_OFF: f32 = 20.0;
/// While it means to leave him be, word of him so near and so fresh sends it off again; what says less well than this where he is doesn't
/// count. And neither its food nor the way there may be nearer than `SHY` to where it last knew him, if that was within `SHY_FOR`.
const COMES_NEAR: f32 = 450.0;
const JUST_NOW: f32 = 6.0;
const VAGUE: f32 = 220.0;
const SHY: f32 = 380.0;
const SHY_FOR: f32 = 60.0;
/// Badly hurt, it eats nothing so near to where it last knew him, nor in sight of there: it gets away first. (In Jon's fights of 27 Dec 2026
/// it stopped to eat 300 from him, and was shot at its meal.)
const EATS_AWAY: f32 = 900.0;
/// And it doesn't lie low nearer than this to where it last knew him, if that was within `SHY_FOR`: it goes on until it is so far off.
const WELL_AWAY: f32 = 1200.0;
pub(in crate::sim) const PRESSES: f32 = 5.0;
/// He is told that it has lost him when it has gone so long without a sight of him.
const LOST_AFTER: f32 = 5.0;
const READS_RIGHT: f32 = 0.8;
/// On grass and leaves only a print here and there*: this share of his steps leaves one, twice that at a run and half creeping. It shows
/// the right way to go, and no more. On mud and sand, and where he bleeds, they go on without a break. (`many_prints`: a print at every
/// step, as it was until 26 Dec 2026, when one trail in five was read the wrong way.) How far off it makes out the next one.
/// How near the pier it must be to think of it, how old its last news must be, and how likely it is each time it picks where to go
/// next (every 5 s or so): in about one search of the port in ten.
const PIER_NEAR: f32 = 1000.0;
const PIER_NEWS: f32 = 45.0;
const PIER_LOOK: f32 = 0.011;
/// The same smoke tells it something new only after so long.
const SMOKE_AGAIN: f32 = 20.0;
const ODD_PRINT: f32 = 0.14;
const PRINT_NEXT: f32 = 130.0;
/// From a lone print it goes on the way it points, from side to side, so many legs of so far, looking for another.
const CASTS: u32 = 4;
const CAST: (f32, f32) = (130.0, 25.0);
const PRINT_ACROSS: f32 = 260.0;
/// Guesses each keeps of where he is, and how fast he is thought to walk.
const GUESSES: usize = 240;
/// So many of those in one house send it in there; and where there are clues enough that he is about.
const LIKELY: (usize, usize) = (7, 4);
const HIS_WALK: f32 = 42.0;
/// Trail cams: at most so many each*, never sooner than this after the last, how far one sees and hears, half its angle, once round.
const CAMS: u32 = 5;
/// How wide one is to a shot of his, and how many arrows it takes*. (Any bullet breaks it*.)
pub const CAM_R: f32 = 11.0;
const CAM_ARROWS: u8 = 2;
const CAM_GAP: f32 = 420.0;
pub const CAM_SEES: f32 = 200.0;
const CAM_HEARS: f32 = 80.0;
pub const CAM_HALF: f32 = 0.52;
const CAM_ROUND: f32 = 20.0;
pub const CAM_SECS: f32 = 2.0;
/// Deinonychus: how far off it speaks to them, how long before it does again, and how long they remember seeing him (6 hours).
const SPEAKS: f32 = 320.0;
const SPEAKS_AGAIN: f32 = 150.0;
const DEINO_KNOWS: f32 = DAY_SECONDS * 0.25;
/// It grows hungry as any Deinonychus does.* Under this it goes for food when it has no fresh news of him; under the second, at once.
const HUNGRY: f32 = 45.0;
const STARVED: f32 = 12.0;
/// For this long after its last word of him, hunger alone doesn't take it off his track*. (25 until 27 Dec 2026, when one that had just been
/// told of him opened his door, grew hungry and left; 120 until 1 Jan 2027, when Jon asked for more persistent hunters: one that had found his
/// steps 27 s old was eating within two minutes and asleep within three, 35 m from him.)
const OVER_FOOD: f32 = 300.0;
/// News this old no longer hurries it.
/// (90 until 1 Jan 2027.)
const FRESH: f32 = 150.0;
/// They keep this far apart while they look for him*. When one comes upon him the other closes in*, for as long as that is no older than
/// this; if the one loses him so has the other*, and they part again.
pub const APART: f32 = 3500.0;
pub const JOINS: f32 = 60.0;
/// What wounds leave of its pace at worst: its legs are half machine.
const WOUNDED: f32 = 0.75;
/// The squares of the map it plans its way on.
const SQUARE: f32 = 120.0;

/// Where it last had him.
fn him_at(k: &Killer) -> (f32, f32) {
    k.seen.map_or((-1e6, -1e6), |g| (g.x, g.y))
}

/// Where it last knew him to be, and when: where it saw him or was shot from, or where it has heard him since, or was told he is.
/// (Getting away it went only by the first of these until 27 Dec 2026: it stood in its cover and let him walk up to it, though it heard
/// him come all the way.)
pub(super) fn word_of(k: &Killer) -> Option<(f32, f32, f32)> {
    let saw = k.seen.map(|g| (g.x, g.y, g.at));
    let heard = k.lead.filter(|l| l.err < VAGUE && matches!(l.what, Sign::Seen | Sign::Shot | Sign::Noise | Sign::Cam | Sign::Called | Sign::Shard)).map(|l| (l.x, l.y, l.at));
    [saw, heard].into_iter().flatten().max_by(|a, b| a.2.total_cmp(&b.2))
}

#[cfg(not(target_arch = "wasm32"))]
impl World {
    /// When hunter `id` last had word of where he is. (For the checks.)
    pub(in crate::sim) fn last_word(&self, id: u32) -> f32 {
        self.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == id)).and_then(word_of).map_or(-1e9, |w| w.2)
    }
}

/// What a clue came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sign {
    Seen,
    Shard,
    Shot,
    Noise,
    Print,
    Blood,
    Wound,
    Body,
    Deino,
    Cam,
    CamOff,
    Fire,
    /// (Not used any more: a door he has made fast tells them nothing.)
    Barricade,
    Called,
    /// Something it only half saw.
    Glimpse,
    /// Smoke coming out of a house, by a window or a door.*
    Smoke,
    /// The brush on fire, anywhere on the island*. (killer_fire.rs. `Fire` is a campfire of his.)
    Wildfire,
}

impl Sign {
    /// The share of its guesses it stakes on one.
    fn trust(self) -> f32 {
        match self {
            Sign::Seen | Sign::Shard => 1.0,
            Sign::Cam | Sign::Called => 0.95,
            Sign::Shot => 0.9,
            Sign::Deino | Sign::Print | Sign::Blood => 0.8,
            Sign::CamOff | Sign::Fire | Sign::Smoke => 0.75,
            Sign::Noise => 0.6,
            Sign::Glimpse => 0.55,
            // (lightning lights them too)
            Sign::Body | Sign::Barricade | Sign::Wildfire => 0.5,
            Sign::Wound => 0.3,
        }
    }
    pub fn words(self) -> &'static str {
        match self {
            Sign::Seen => "saw you",
            Sign::Shard => "a shard was taken",
            Sign::Shot => "a gunshot",
            Sign::Noise => "a noise",
            Sign::Print => "footprints",
            Sign::Blood => "your blood",
            Sign::Wound => "a wounded animal",
            Sign::Body => "something you shot",
            Sign::Deino => "a Deinonychus told it",
            Sign::Cam => "a trail cam",
            Sign::CamOff => "a trail cam went dark",
            Sign::Fire => "a fire",
            Sign::Barricade => "a barricade",
            Sign::Called => "the other one called",
            Sign::Glimpse => "half saw something",
            Sign::Smoke => "smoke from a house",
            Sign::Wildfire => "a wildfire",
        }
    }
    /// The same, as what led it to him.
    pub fn leads(self) -> &'static str {
        match self {
            Sign::Seen => "an earlier sighting",
            Sign::Shard => "a shard you took",
            Sign::Print => "your footprints",
            Sign::Body => "an animal you killed",
            Sign::Wound => "an animal you wounded",
            Sign::Deino => "a Deinonychus",
            Sign::Cam | Sign::CamOff => "a trail cam",
            Sign::Fire => "your fire",
            Sign::Called => "the other one's call",
            Sign::Glimpse => "a glimpse of you",
            Sign::Shot | Sign::Noise | Sign::Blood | Sign::Smoke | Sign::Barricade | Sign::Wildfire => self.words(),
        }
    }
}

/// Something that says he was at a place, give or take `err`, at time `at`, perhaps heading `head`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Clue {
    pub what: Sign,
    pub x: f32,
    pub y: f32,
    pub err: f32,
    pub at: f32,
    pub head: Option<f32>,
}

/// One place he may be, and the way he may be going: on, about, or nowhere.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Guess {
    pub x: f32,
    pub y: f32,
    a: f32,
    pace: f32,
    aim: Aim,
}

/// What it saw of him last.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Glimpse {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub aim: f32,
    pub at: f32,
    /// He was busy with his hands, or looked badly hurt.
    pub open: bool,
    pub weak: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Plan {
    /// To where he most likely is, or will be.
    Search,
    /// Along his tracks: the print it is making for, and whether the right way.
    Trail(u32, bool),
    /// Through a building.
    House(usize),
    Fight,
    /// Away from him, to live.
    Break,
    Feed,
    Prey(u32),
    Sleep,
}

/// The other hunter killer, as this one knows it: where it is, whether this one leaves the ground there to it, and whether it is on his heels.
#[derive(Clone, Copy)]
pub(in crate::sim) struct Other {
    x: f32,
    y: f32,
    first: bool,
    hot: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Killer {
    pub id: u32,
    pub hunger: f32,
    pub plan: Plan,
    pub guesses: Vec<Guess>,
    pub lead: Option<Clue>,
    pub seen: Option<Glimpse>,
    /// How sure it is of what it has half seen (1: that is him).
    pub notice: f32,
    /// Whether it had him in sight a moment ago.
    pub sees: bool,
    pub goal: (f32, f32),
    pub pace: f32,
    pub since: f32,
    pub think_t: f32,
    pub look_t: f32,
    pub way: Vec<(f32, f32)>,
    pub way_to: (f32, f32),
    pub way_t: f32,
    pub stuck: f32,
    pub aside: Option<(f32, f32)>,
    /// Where it stands watching, and for how much longer.
    pub pause: f32,
    pub rooms: Vec<usize>,
    pub combed: Vec<(usize, f32)>,
    /// Times it has lately misjudged a trail: seen the prints get older.
    pub back: u32,
    pub lost_trail: f32,
    pub owed: f32,
    pub nap: f32,
    pub cams: u32,
    pub cam_t: f32,
    pub called: f32,
    /// Until then it keeps away from him: it strikes, slips off, and comes back another way.
    pub lull: f32,
    /// The last blow to him that it has taken note of.
    pub noted: f32,
    pub arms: Arms,
    pub wits: Wits,
}

/// A footprint: when it was made, how long it lasts, which way it points, and whether there is blood in it.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Print {
    pub n: u32,
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub age: f32,
    pub life: f32,
    pub a: f32,
    pub blood: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct TrailCam {
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub owner: u32,
    pub off: bool,
    /// Seconds it still flashes after it has seen him; below nothing once it is shot to pieces. (So that a saved run keeps its shape.)
    pub alert: f32,
    /// Arrows in it that haven't broken it yet. (Not saved.)
    #[serde(skip)]
    pub arrows: u8,
}

impl TrailCam {
    pub fn new(x: f32, y: f32, a: f32, owner: u32) -> TrailCam {
        TrailCam { x, y, a, owner, off: false, alert: 0.0, arrows: 0 }
    }

    /// Shot to pieces: nothing hits what is left of it any more.
    pub fn wrecked(&self) -> bool {
        self.off && self.alert < 0.0
    }
}

/// Something heard: where, how far an ordinary ear hears it, and what it was.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(in crate::sim) struct Noise {
    x: f32,
    y: f32,
    reach: f32,
    what: Sign,
}

/// What happened, for the tests and the end of a run.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Tally {
    /// When one first had him in sight, how often one came upon him, and for how long he was in their sight.
    pub first: Option<f32>,
    pub met: u32,
    /// What it had to go on when it first came upon him.
    pub led: String,
    pub watched: f32,
    pub pulses: u32,
    pub pulse_hits: u32,
    pub bites: u32,
    pub harm: f32,
    pub broke_off: u32,
    pub fed: f32,
    pub kills: u32,
    pub yells: u32,
    /// Roars of all kinds, those yells among them.
    pub roars: u32,
    pub grenades: u32,
    pub flares: u32,
    pub cams: u32,
    pub cams_off: u32,
    pub told: u32,
    pub lost: u32,
    pub doors: u32,
    pub stuck: u32,
    pub traps: u32,
    pub zapped: u32,
    /// Thunderblasts as one fled, and those that caught him.
    #[serde(skip)]
    pub thunder: u32,
    #[serde(skip)]
    pub thunder_him: u32,
    /// Green pulses fired at him, and those that hit.
    #[serde(skip)]
    pub leaps: u32,
    #[serde(skip)]
    pub ducks: u32,
    /// How often it vanished, struck out of a stalk or at his burst, and made its last charge. (killer_stalk.rs)
    #[serde(default)]
    pub vanished: u32,
    #[serde(default)]
    pub strikes: u32,
    #[serde(default)]
    pub frenzies: u32,
    #[serde(skip)]
    pub greens: u32,
    /// Pulses that burst near enough to hurt him.
    #[serde(default)]
    pub near_hits: u32,
    #[serde(skip)]
    pub green_hits: u32,
    /// Those that died: when, and of what.
    pub died: Vec<(f32, String)>,
    /// T. rexes and Carnotauruses that took one on because they saw it fight.
    pub rivals: u32,
    /// What else came of it all: when, and what happened.
    pub scenes: Vec<(f32, String)>,
    /// Of those it killed, the ones it hunted to eat; the rest were in its way or came for it.
    pub for_food: u32,
    /// Times a spiteful animal set out on his track, and came up with him again.
    pub grudges: u32,
    pub caught_up: u32,
    /// Seconds both were looking for him with neither having met him just now, and how many of those they were far apart.
    pub both: f32,
    pub apart: f32,
    /// Seconds spent at each plan.
    pub time: [f32; 8],
    pub clues: Vec<(Sign, u32)>,
    #[serde(skip)]
    pub beasts: Beasts,
    /// What it did on a whim: tried a house, doubled back, went elsewhere, lay in wait. (killer_mood.rs)
    #[serde(skip)]
    pub whims: [u32; 4],
}

/// What it has had to do with other animals. (For the tests.)
#[derive(Clone, Default, Debug)]
pub struct Beasts {
    /// Pulses at prey, and at what was in its way or came for it. What animals have cost it in health.
    pub shots: [u32; 2],
    pub hurt: f32,
    /// Seconds with one after it, and seconds within 300 of a big hunter that is awake and not its prey.
    pub after: f32,
    pub near: f32,
    /// How often it got out of the way of one that was after it.
    pub dodged: u32,
    /// Animals it set out to kill, and those that came for it: once each time.
    pub hunts: u32,
    pub came: u32,
    /// What it killed that wasn't its prey, and what that was about.
    pub killed: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Hunt {
    /// When one of them last hurt him.
    pub struck: f32,
    /// His id. (They think with him taken off the world, but his body is still among the animals: it is no prey to be sensed.)
    pub him: u32,
    pub killers: Vec<Killer>,
    pub prints: Vec<Print>,
    /// Every step he took lately, on hard ground and floors too: only one whose blood is up finds these. (See `keen`.)
    #[serde(skip)]
    pub steps: Vec<Print>,
    pub next_print: u32,
    last_print: (f32, f32),
    pub cams: Vec<TrailCam>,
    pub(in crate::sim) noises: Vec<Noise>,
    /// Where he shot something dead, and animals that carry his bullets: which, where they were hit, when.
    bodies: Vec<(f32, f32, f32)>,
    wounds: Vec<(u32, f32, f32, f32)>,
    /// Deinonychus that have seen him: which, where, when.
    witnesses: Vec<(u32, f32, f32, f32)>,
    /// Those it has made its peace with, and when.
    truce: Vec<(u32, f32)>,
    /// Rivals it has just measured up: which animal, and when, so that each makes up its mind once in a while.
    rivals: Vec<(u32, f32)>,
    pub show: Show,
    /// Their pulses burst and come sooner, and they choose how to fight him: everywhere since 31 Dec 2026 (Jon: "put the damaging 3 pulse into the main
    /// game"); the testing room can still take them away. (killer_fight.rs, `BURST`; killer_choice.rs. Not saved: a run taken up again has them too.)
    #[serde(skip, default = "strong")]
    pub stronger: bool,
    /// What they have learned of how he fights. (killer_plays.rs)
    #[serde(skip)]
    pub book: fight::plays::Book,
    rng: Rng,
    second_t: f32,
    pub tally: Tally,
    /// How many are to come. When he took his first shard, and they came; and how many, until the screen has told him of them.
    pub wanted: usize,
    pub first: Option<f32>,
    #[serde(skip)]
    warning: Option<usize>,
    /// He has taken a shard and they scream over his radio, until the screen has told him.
    #[serde(skip)]
    scream: bool,
    /// One has died, and how many are left, until the screen has told him.
    #[serde(skip)]
    fell: Option<usize>,
    /// When one last went for him without having him in sight: a blow on a door of the building he is in, or a grenade near him.
    #[serde(skip)]
    pressed: Option<f32>,
    /// Spiteful animals on his track, and those after him just now: which, when, and where each last saw him. (spite.rs)
    pub grudges: Vec<spite::Grudge>,
    /// Every spiteful animal that has lost him and gone after him: since when it has had no eye for him, and whether that is still open.
    pub raged: Vec<(u32, f32, bool)>,
    after: Vec<(u32, f32, f32, f32)>,
    /// When each that is after him really last had him in sight, where he was, and which way he was going. (spite.rs)
    #[serde(skip)]
    pub sights: Vec<spite::Sight>,
    /// How each rage at him that has ended did: whose, how long it was on his track, and why it stopped (for the checks).
    #[serde(skip)]
    pub let_go: Vec<(u32, f32, &'static str)>,
    /// Where the dead ones lie, so that a body still looks like the one that died.
    #[serde(skip)]
    pub fallen: Vec<(f32, f32, u32)>,
    /// Where the animals they have killed lie: those glow green (Jon, 26 Dec 2026). (Saved after the rest: spy_ui::pack.)
    #[serde(skip)]
    pub lit: Vec<(f32, f32)>,
    /// What is kept about each, dead ones too, and what they have lately been about. (killer_file.rs; the files are saved after the rest.)
    #[serde(skip)]
    pub files: Vec<file::File>,
    #[serde(skip)]
    pub diary: file::Diary,
    /// Where he is, for the files; and the doors that are shut fast. (He is off the world while they think.)
    #[serde(skip)]
    him_at: (f32, f32),
    #[serde(skip)]
    pub(in crate::sim) fast: Vec<(usize, usize)>,
    #[serde(skip)]
    land: Option<std::sync::Arc<Land>>,
}

/// The island as squares to plan a way over: what each costs to cross (0: it can't be).
struct Land {
    w: i32,
    h: i32,
    cost: Vec<f32>,
}

impl Land {
    fn survey(w: &World) -> Land {
        let (gw, gh) = ((WORLD_W / SQUARE).ceil() as i32, (WORLD_H / SQUARE).ceil() as i32);
        let mut cost = vec![0.0; (gw * gh) as usize];
        for j in 0..gh {
            for i in 0..gw {
                let (x, y) = ((i as f32 + 0.5) * SQUARE, (j as f32 + 0.5) * SQUARE);
                let q = SQUARE * 0.3;
                let dry = [(0.0, 0.0), (q, 0.0), (-q, 0.0), (0.0, q), (0.0, -q)].iter().filter(|p| w.terrain.is_land(x + p.0, y + p.1)).count();
                if dry < 4 {
                    continue;
                }
                let steep = (w.terrain.height_at(x + q, y) - w.terrain.height_at(x - q, y)).hypot(w.terrain.height_at(x, y + q) - w.terrain.height_at(x, y - q)) / (2.0 * q);
                cost[(j * gw + i) as usize] = 1.0 + 2.0 * w.terrain.depth_at(x, y) + steep * 0.7 + if w.indoors(x, y) { 2.5 } else { 0.0 };
            }
        }
        Land { w: gw, h: gh, cost }
    }

    fn at(&self, x: f32, y: f32) -> (i32, i32) {
        (((x / SQUARE) as i32).clamp(0, self.w - 1), ((y / SQUARE) as i32).clamp(0, self.h - 1))
    }

    fn near(&self, p: (i32, i32)) -> Option<(i32, i32)> {
        (0..6i32).flat_map(|r| (-r..=r).flat_map(move |i| (-r..=r).map(move |j| (i, j))).filter(move |q| q.0.abs().max(q.1.abs()) == r)).map(|q| (p.0 + q.0, p.1 + q.1)).find(|q| self.free(*q))
    }

    fn free(&self, p: (i32, i32)) -> bool {
        p.0 >= 0 && p.1 >= 0 && p.0 < self.w && p.1 < self.h && self.cost[(p.1 * self.w + p.0) as usize] > 0.0
    }

    fn way(&self, a: (f32, f32), b: (f32, f32)) -> Option<Vec<(f32, f32)>> {
        let (s, g) = (self.near(self.at(a.0, a.1))?, self.near(self.at(b.0, b.1))?);
        let k = |p: (i32, i32)| (p.1 * self.w + p.0) as usize;
        let mut far = vec![f32::MAX; self.cost.len()];
        let mut from = vec![u32::MAX; self.cost.len()];
        let mut open = BinaryHeap::new();
        far[k(s)] = 0.0;
        open.push((Reverse(0u32), s));
        while let Some((_, p)) = open.pop() {
            if p == g {
                let mut way = vec![b];
                let mut q = from[k(g)];
                while q != u32::MAX && q as usize != k(s) {
                    way.push(((q as i32 % self.w) as f32 * SQUARE + SQUARE * 0.5, (q as i32 / self.w) as f32 * SQUARE + SQUARE * 0.5));
                    q = from[q as usize];
                }
                way.reverse();
                return Some(way);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = (p.0 + dx, p.1 + dy);
                if !self.free(n) || (dx != 0 && dy != 0 && !(self.free((p.0 + dx, p.1)) && self.free((p.0, p.1 + dy)))) {
                    continue;
                }
                let c = far[k(p)] + (dx as f32).hypot(dy as f32) * (self.cost[k(p)] + self.cost[k(n)]) * 0.5;
                if c < far[k(n)] {
                    far[k(n)] = c;
                    from[k(n)] = k(p) as u32;
                    let left = ((n.0 - g.0) as f32).hypot((n.1 - g.1) as f32);
                    open.push((Reverse(((c + left) * 256.0) as u32), n));
                }
            }
        }
        None
    }
}

/// How many to land, if that is set from outside (ISLA_KILLERS=off, 1 or 2: a check option, to compare them).
fn told_how_many() -> Option<usize> {
    let v = std::env::var("ISLA_KILLERS").ok()?;
    if v == "off" { Some(0) } else { v.parse().ok() }
}

/// Prints at every step, for comparison (ISLA_PRINTS=many, or the button on the Tracking Test).
pub fn many_prints() -> bool {
    std::env::var("ISLA_PRINTS").map_or(false, |v| v == "many")
}

pub fn how_many() -> usize {
    HOW_MANY
}

fn gauss(r: &mut Rng) -> f32 {
    normal(r, 0.0, 1.0)
}

impl Hunt {
    /// How brightly a flare lights a place: 0 to 1.
    pub fn flare_at(&self, x: f32, y: f32) -> f32 {
        self.show.flares.iter().map(|f| (1.6 - 1.6 * dist(f.x, f.y, x, y) / fight::FLARE_R).clamp(0.0, 1.0) * ((fight::FLARE_SECS - f.t) / 2.0).clamp(0.0, 1.0)).fold(0.0, f32::max)
    }

    /// Puts something down for the end of the run, unless it is what was put down last.
    pub(super) fn scene(&mut self, now: f32, what: String) {
        if self.tally.scenes.len() < 60 && self.tally.scenes.iter().rev().take(3).all(|s| s.1 != what || now - s.0 > 40.0) {
            self.tally.scenes.push((now, what));
        }
    }

    /// Other dice. (For the checks.)
    pub fn reroll(&mut self, n: u64) {
        self.rng = Rng::new(n.wrapping_mul(7919) + 3);
    }

    pub(super) fn count(&mut self, what: Sign) {
        match self.tally.clues.iter_mut().find(|c| c.0 == what) {
            Some(c) => c.1 += 1,
            None => self.tally.clues.push((what, 1)),
        }
    }
}

/// Whether this body is one of theirs, going by its size: no Deinonychus grows beyond 1.
pub fn outsized(c: &Creature) -> bool {
    c.sp == DEINO && c.adult_scale > 1.1
}

impl World {
    /// Whether this is one of the hunter killers.
    pub fn is_killer(&self, id: u32) -> bool {
        self.killer_ids.contains(&id)
    }

    /// A mission begins: there are none of them on the island until he takes his first shard*, but he leaves footprints from the start
    /// (for spiteful animals: spite.rs), and they may come upon those later.
    pub fn begin_hunt(&mut self) {
        let Some(s) = &self.spy else { return };
        let (rng, wanted) = (Rng::new(self.terrain.seed as u64 ^ 0x6b69_6c6c_6572), told_how_many().unwrap_or(self.killers_wanted).min(HOW_MANY));
        self.hunt = Some(Box::new(Hunt { book: Default::default(), struck: 0.0, him: 0, killers: Vec::new(), prints: Vec::new(), steps: Vec::new(), next_print: 0, last_print: (s.x, s.y), cams: Vec::new(), noises: Vec::new(), bodies: Vec::new(), wounds: Vec::new(), witnesses: Vec::new(), truce: Vec::new(), rivals: Vec::new(), show: Show::default(), stronger: strong(), rng, second_t: 0.0, tally: Tally::default(), wanted, first: None, warning: None, scream: false, fell: None, pressed: None, lit: Vec::new(), files: Vec::new(), diary: Default::default(), him_at: (s.x, s.y), fast: Vec::new(), grudges: Vec::new(), raged: Vec::new(), after: Vec::new(), sights: Vec::new(), let_go: Vec::new(), fallen: Vec::new(), land: None }));
    }

    /// Whether his first shard will bring them.
    pub fn killers_to_come(&self) -> bool {
        self.hunt.as_ref().map_or(false, |h| h.first.is_none() && h.wanted > 0)
    }

    /// Puts them down, on the far side of the island from him* and well apart from each other.
    pub fn land_killers(&mut self) {
        // (what has been going on without them goes on)
        if self.hunt.as_ref().map_or(true, |h| h.first.is_some()) {
            self.begin_hunt();
        }
        if let Some(at) = self.spy.as_ref().map(|s| (s.x, s.y)) {
            self.killers_come(at);
        }
    }

    /// Hunter killer number `n` (from 0), at `at`: the animal is on the island, what it has in mind is returned.
    pub(super) fn a_killer(&mut self, at: (f32, f32), him: (f32, f32), n: usize, rng: &mut Rng) -> Killer {
        let mut c = self.new_creature(DEINO, at.0, at.1, SIZE, true, false);
        c.age = c.def().growth_s() * 1.3;
        c.breed_cd = f32::MAX;
        c.stats = [10.0; 6];
        c.temper = [5.0; 3];
        c.health = VIGOUR;
        c.heading = (him.1 - at.1).atan2(him.0 - at.0);
        c.group = None;
        self.names.insert(c.id, format!("Hunter killer {}", n + 1));
        self.killer_ids.push(c.id);
        let k = self.a_mind(&c, n, rng);
        self.creatures.push(c);
        k
    }

    /// What a hunter that has just come has in mind.
    fn a_mind(&self, c: &Creature, n: usize, rng: &mut Rng) -> Killer {
        let at = (c.x, c.y);
        let mut k = Killer {
            id: c.id,
            hunger: rng.range(65.0, 95.0),
            plan: Plan::Search,
            guesses: Vec::new(),
            lead: None,
            seen: None,
            notice: 0.0,
            sees: false,
            goal: (at.0, at.1),
            pace: CRUISE,
            since: 0.0,
            think_t: 0.25 * n as f32,
            look_t: 0.1 * n as f32,
            way: Vec::new(),
            way_to: (0.0, 0.0),
            way_t: 0.0,
            stuck: 0.0,
            aside: None,
            pause: 0.0,
            rooms: Vec::new(),
            combed: Vec::new(),
            back: 0,
            lost_trail: -1e9,
            owed: SLEEPS * (0.05 + 0.2 * n as f32),
            nap: 0.0,
            cams: CAMS,
            cam_t: self.time + rng.range(60.0, 240.0),
            called: -1e9,
            lull: 0.0,
            noted: 0.0,
            arms: Arms::default(),
            wits: Wits::default(),
        };
        k.arms.roar_t = rng.range(20.0, 90.0);
        // (rested, and up and about for the first few minutes)
        k.wits.nap_at = self.time + 120.0 * (n + 1) as f32;
        k.guesses = (0..GUESSES).map(|_| self.anywhere(rng)).collect();
        k
    }

    /// Those of a saved manhunt, on the island already, take up looking for him afresh. (betrayal.rs)
    pub(in crate::sim) fn minds_again(&mut self, ids: &[u32]) {
        let mut rng = Rng::new(self.time.to_bits() as u64 + 11);
        let there: Vec<Creature> = ids.iter().filter_map(|&i| self.get(i)).filter(|c| c.alive).copied().collect();
        self.killer_ids = there.iter().map(|c| c.id).collect();
        let killers: Vec<Killer> = there.iter().enumerate().map(|(n, c)| {
            let mut k = self.a_mind(c, n, &mut rng);
            pack::knows_many(&mut k, self.time);
            k
        }).collect();
        let now = self.time;
        if let Some(h) = self.hunt.as_mut() {
            // (long since: their music has played)
            (h.killers, h.first) = (killers, Some(now - 1000.0));
        }
    }

    /// The same, with him at `him` (he is off the world for a moment while he picks a shard up).
    fn killers_come(&mut self, him: (f32, f32)) {
        let Some(many) = self.hunt.as_ref().map(|h| h.wanted) else { return };
        let mut rng = Rng::new(self.terrain.seed as u64 ^ 0x6b69_6c6c_6572);
        let mut down: Vec<(f32, f32)> = Vec::new();
        let mut killers = Vec::new();
        for n in 0..many {
            let mut best = (f32::MIN, 0.0, 0.0);
            for _ in 0..400 {
                let (x, y) = (rng.range(700.0, WORLD_W - 700.0), rng.range(700.0, WORLD_H - 700.0));
                if !self.terrain.is_land(x, y) || self.terrain.depth_at(x, y) > 0.0 || self.indoors(x, y) || self.rock_grid.any(x, y, 90.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 30.0) {
                    continue;
                }
                let apart = down.iter().map(|p| dist(p.0, p.1, x, y)).fold(9000.0, f32::min);
                let score = dist(x, y, him.0, him.1) + apart.min(APART * 1.4) * 0.8 + rng.range(0.0, 1500.0);
                if score > best.0 {
                    best = (score, x, y);
                }
            }
            down.push((best.1, best.2));
            let k = self.a_killer((best.1, best.2), him, n, &mut rng);
            killers.push(k);
        }
        self.rebuild_index();
        let now = self.time;
        if let Some(h) = self.hunt.as_mut() {
            (h.killers, h.first) = (killers, Some(now));
        }
    }

    /// The hunters of a mission saved before the last change to what they know: they are put down afresh.
    pub fn hunt_afresh(&mut self) {
        let n = self.creatures.iter().filter(|c| c.alive && outsized(c)).count();
        self.creatures.retain(|c| !outsized(c));
        self.rebuild_index();
        self.killer_ids.clear();
        self.killers_wanted = n.min(HOW_MANY);
        self.begin_hunt();
        if self.spy.as_ref().map_or(false, |s| !s.secured.is_empty()) {
            self.land_killers();
        }
    }

    /// Takes up a hunt from a saved run again.
    pub fn resume_hunt(&mut self, h: Option<Hunt>) {
        self.killer_ids = h.iter().flat_map(|h| h.killers.iter().map(|k| k.id)).collect();
        // (they were smaller in missions saved before Jon's pictures of them)
        for c in self.creatures.iter_mut().filter(|c| self.killer_ids.contains(&c.id)) {
            c.adult_scale = SIZE;
        }
        self.killers_wanted = h.as_ref().map_or(0, |h| h.wanted);
        self.hunt = h.map(Box::new);
    }

    /// Off the island, with the mission.
    pub(in crate::sim) fn killers_leave(&mut self) {
        self.hunt = None;
        self.stunned.clear();
        let ids = std::mem::take(&mut self.killer_ids);
        self.creatures.retain(|c| !ids.contains(&c.id));
        self.rebuild_index();
    }

    /// A guess with nothing to go on: he came for something in the buildings, so more likely near one.
    fn anywhere(&self, rng: &mut Rng) -> Guess {
        let a = rng.range(0.0, std::f32::consts::TAU);
        if let Some(n) = self.nav.as_ref().filter(|n| !n.ruins.buildings.is_empty() && rng.chance(0.55)) {
            let b = &n.ruins.buildings[rng.below(n.ruins.buildings.len())];
            return Guess { x: b.x, y: b.y, a, pace: 0.3, aim: Aim::Drift };
        }
        for _ in 0..40 {
            let (x, y) = (rng.range(400.0, WORLD_W - 400.0), rng.range(400.0, WORLD_H - 400.0));
            if self.terrain.is_land(x, y) {
                return Guess { x, y, a, pace: 0.7, aim: Aim::Drift };
            }
        }
        Guess { x: self.stage_x, y: self.stage_y, a, pace: 0.7, aim: Aim::Drift }
    }

    /// A long way over land from a to b, as they would plan it. (For the decoy.)
    pub(in crate::sim) fn long_way(&mut self, a: (f32, f32), b: (f32, f32)) -> Option<Vec<(f32, f32)>> {
        let had = self.hunt.as_ref().and_then(|h| h.land.clone());
        let land = had.unwrap_or_else(|| std::sync::Arc::new(Land::survey(self)));
        if let Some(h) = self.hunt.as_mut() {
            h.land = Some(land.clone());
        }
        land.way(a, b)
    }

    // ---------------------------------------------------------------- what others tell the hunt

    /// Something he did can be heard at (x, y): by an ordinary ear from as far as `reach`.
    pub(in crate::sim) fn hunt_hears(&mut self, x: f32, y: f32, reach: f32, what: Sign) {
        if let Some(h) = self.hunt.as_mut() {
            h.noises.push(Noise { x, y, reach, what });
        }
    }

    /// He has taken a shard: they all know where.* With the first one they come*, and Mission Control has word of it.
    pub(in crate::sim) fn hunt_shard(&mut self, x: f32, y: f32) {
        let first = self.hunt.as_ref().map_or(false, |h| h.first.is_none());
        if first {
            self.killers_come((x, y));
            let n = self.killer_ids.len();
            if let Some(h) = self.hunt.as_mut() {
                h.warning = (n > 0).then_some(n);
            }
        }
        self.hunt_hears(x, y, f32::MAX, Sign::Shard);
        // they scream over his radio*, but for the first, which has Mission Control's word of them and their music*; and each really roars
        // where it is*
        let about = self.killer_ids.iter().any(|i| self.get(*i).map_or(false, |c| c.alive));
        if let Some(h) = self.hunt.as_mut().filter(|_| about) {
            h.scream = !first;
            h.killers.iter_mut().for_each(|k| k.arms.answers = true);
        }
    }

    /// Whether they have just screamed over his radio, once for every shard but the first.
    pub fn killers_scream(&mut self) -> bool {
        self.hunt.as_mut().map_or(false, |h| std::mem::take(&mut h.scream))
    }

    /// How many of them have come, once, as he takes his first shard.
    pub fn killers_warning(&mut self) -> Option<usize> {
        self.hunt.as_mut()?.warning.take()
    }

    /// How many are left, once, when one of them has died.
    pub fn killer_fell(&mut self) -> Option<usize> {
        self.hunt.as_mut()?.fell.take()
    }

    /// When he took his first shard, if there are any of them to know of it.
    pub fn first_shard(&self) -> Option<f32> {
        self.hunt.as_ref().filter(|h| !h.killers.is_empty())?.first
    }

    /// Whether one of them is in a fight with him, for the music. It is from when it has him in sight until it goes back to looking for
    /// him*: while it only draws off to come again he is still in it. And it is when one batters the door of the building he is in, or
    /// throws a grenade at him, though it hasn't seen him.
    pub fn killer_on_him(&self) -> bool {
        let Some(h) = &self.hunt else { return false };
        let now = self.time;
        let has_him = |k: &Killer| match k.plan {
            Plan::Fight => true,
            Plan::Break => now < k.lull && k.seen.map_or(false, |g| now - g.at < DRAWS_OFF),
            _ => false,
        };
        // (among many men, only one that is after him)
        let me = self.spy.as_ref().map(|s| s.id).filter(|_| self.squad.as_ref().map_or(false, |q| q.tale.is_some()));
        let his = |k: &Killer| me.map_or(true, |id| self.muster.after.contains(&(k.id, id)));
        h.killers.iter().any(|k| his(k) && has_him(k) && self.get(k.id).map_or(false, |c| c.alive)) || h.pressed.map_or(false, |t| (0.0..PRESSES).contains(&(now - t)))
    }

    /// Whether a fight that has begun is still alive: one of them has him in sight, or he has it, or he has just hit it. (Only the music
    /// asks: see `HOLDS` in killer_music.rs. One that sleeps or eats isn't in it, though he may look on.)
    pub fn killer_in_touch(&self) -> bool {
        let (Some(h), Some(s)) = (&self.hunt, &self.spy) else { return false };
        let now = self.time;
        let many = self.squad.as_ref().map_or(false, |q| q.tale.is_some());
        h.killers.iter().any(|k| !matches!(k.plan, Plan::Sleep | Plan::Feed | Plan::Prey(_)) && (!many || self.muster.after.contains(&(k.id, s.id))) && (k.seen.map_or(false, |g| now - g.at < 1.0) || s.recalls(k.id, now)) && self.get(k.id).map_or(false, |c| c.alive))
    }

    /// How far off the nearest living one is. (For the music.)
    pub fn killer_gap(&self) -> f32 {
        let Some(s) = &self.spy else { return f32::MAX };
        self.killer_ids.iter().filter_map(|i| self.get(*i)).filter(|c| c.alive).map(|c| dist(c.x, c.y, s.x, s.y)).fold(f32::MAX, f32::min)
    }

    /// Notes when one goes for him unseen. (Only the music asks.)
    fn presses_him(&self, h: &mut Hunt) {
        let Some(s) = &self.spy else { return };
        let house = self.nav.as_ref().and_then(|n| n.room_at(s.x, s.y)).map(|r| r.0);
        let door = h.show.blows.iter().any(|b| Some(b.0) == house);
        let near = |x: f32, y: f32| dist(x, y, s.x, s.y) < fight::BLAST * 2.5;
        if door || h.show.nades.iter().any(|n| near(n.x, n.y)) {
            h.pressed = Some(self.time);
        }
    }

    /// The roars under way: whose, which, where, which recording, and how long since it began. And whether that one is just charging its
    /// rifle, which he should hear.
    pub fn killer_roars(&self) -> Vec<((u32, u32), (f32, f32), usize, f32, bool)> {
        let Some(h) = &self.hunt else { return Vec::new() };
        h.killers.iter().filter_map(|k| {
            let (r, c) = (k.arms.roar?, self.get(k.id).filter(|c| c.alive)?);
            Some(((k.id, r.n), (c.x, c.y), r.take as usize, fight::ROARS[r.take as usize] - r.left, k.arms.beam.is_some()))
        }).collect()
    }

    /// Whether one within `reach` of him is charging its rifle or has just let something off.
    pub fn killer_charging(&self, reach: f32) -> bool {
        let (Some(h), Some(s)) = (&self.hunt, &self.spy) else { return false };
        h.killers.iter().any(|k| k.arms.beam.is_some() && self.get(k.id).map_or(false, |c| dist(c.x, c.y, s.x, s.y) < reach)) || h.show.nades.iter().any(|n| dist(n.x, n.y, s.x, s.y) < reach)
    }

    /// He has shot animal `j`.
    pub(super) fn hunt_shot(&mut self, j: usize) {
        let (q, now) = (self.creatures[j], self.time);
        let Some(h) = self.hunt.as_mut() else { return };
        if !q.alive {
            h.bodies.push((q.x, q.y, now));
        } else if h.wounds.iter().all(|w| w.0 != q.id || now - w.3 > 20.0) {
            h.wounds.retain(|w| w.0 != q.id);
            h.wounds.push((q.id, q.x, q.y, now));
        }
    }

    // ---------------------------------------------------------------- a step

    pub(in super::super) fn hunt_step(&mut self, dt: f32) {
        if self.hunt.is_none() {
            return;
        }
        // (the island goes on without him: they have no more business on it. While his end is on the screen they stand still)
        match &self.spy {
            None => return self.killers_leave(),
            Some(s) if s.end.is_some() => return self.rages_end(),
            _ => {}
        }
        let mut h = self.hunt.take().unwrap();
        if h.land.is_none() {
            h.land = Some(std::sync::Arc::new(Land::survey(self)));
        }
        if let Some(s) = &self.spy {
            h.him_at = (s.x, s.y);
            h.fast.clear();
            h.fast.extend(s.kit.doors.iter().filter(|d| d.strong || d.barricade).map(|d| (d.b, d.k)));
        }
        self.leave_prints(&mut h, dt);
        self.hunt_senses(&mut h, dt);
        // (he is off the world while they think)
        let him = self.spy.take();
        h.him = him.as_ref().map_or(0, |s| s.id);
        self.hunt_thinks(&mut h, dt);
        self.spy = him;
        self.presses_him(&mut h);
        self.hunt_acts(&mut h, dt);
        self.bears_grudges(&mut h, dt);
        self.hunt = Some(h);
    }

    /// His footprints, and what the weather leaves of them.
    fn leave_prints(&mut self, h: &mut Hunt, dt: f32) {
        let wash = if self.weather == Weather::Monsoon { 3.0 } else { 1.0 };
        for p in &mut h.prints {
            p.age += dt * wash;
        }
        h.prints.retain(|p| p.age < p.life);
        let s = self.spy.as_ref().unwrap();
        let gone = dist(s.x, s.y, h.last_print.0, h.last_print.1);
        if gone < PRINT_GAP {
            return;
        }
        let a = (s.y - h.last_print.1).atan2(s.x - h.last_print.0);
        h.last_print = (s.x, s.y);
        let holds = self.takes_prints(s.x, s.y);
        let tread = if s.sprinting { 2.0 } else if s.stance != Stance::Standing { 0.5 } else { 1.0 };
        let life = holds * tread;
        // (no throw of the hunters' dice: what they do must not hang on where he walks)
        let odd = (h.next_print.wrapping_mul(2_654_435_761) ^ self.terrain.seed as u32).wrapping_mul(0x9E37_79B1) as f32 / u32::MAX as f32 <= ODD_PRINT * tread;
        let shows = self.many_prints || holds >= PRINT_SOFT || s.bleeding > 0.0 || holds <= 0.0 || odd;
        // (the number goes on, so a gap in the trail is a gap in the numbers)
        h.next_print += 1;
        let step = Print { n: h.next_print, x: s.x, y: s.y, t: self.time, age: 0.0, life: if s.stance == Stance::Standing || s.bleeding > 0.0 { STEPS_LAST } else { CREPT }, a, blood: s.bleeding > 0.0 };
        // (not in water, nor up a tree)
        if s.kit.up.is_none() && self.terrain.is_land(s.x, s.y) && self.terrain.depth_at(s.x, s.y) <= 0.08 {
            h.steps.retain(|p| self.time - p.t < STEPS_LAST);
            h.steps.push(step);
        }
        if life > 0.0 && shows && s.kit.up.is_none() {
            h.prints.push(Print { life, ..step });
        }
    }

    /// How long a footprint lasts here. None on a road*, a floor, rock, or in water: wherever his steps splash*, in the sea too.
    pub fn takes_prints(&self, x: f32, y: f32) -> f32 {
        if self.hard_ground(x, y) || self.terrain.on_deck(x, y) || self.terrain.depth_at(x, y) > 0.08 || !self.terrain.is_land(x, y) || self.on_a_road(x, y) {
            return 0.0;
        }
        match self.terrain.biome_at(x, y) {
            Biome::Coast | Biome::River => PRINT_SOFT,
            Biome::Highlands => 0.0,
            _ => PRINT_GRASS,
        }
    }

    fn on_a_road(&self, x: f32, y: f32) -> bool {
        self.nav.as_ref().map_or(false, |n| {
            n.ruins.roads.iter().any(|r| {
                r.pts.windows(2).any(|q| {
                    let ((ax, ay), (bx, by)) = (q[0], q[1]);
                    if (x < ax.min(bx) - 40.0) || (x > ax.max(bx) + 40.0) || (y < ay.min(by) - 40.0) || (y > ay.max(by) + 40.0) {
                        return false;
                    }
                    let (dx, dy) = (bx - ax, by - ay);
                    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                    dist(ax + dx * t, ay + dy * t, x, y) < r.width * 0.5 + 3.0
                })
            })
        })
    }

    // ---------------------------------------------------------------- the senses: the only part that may look at him

    fn hunt_senses(&mut self, h: &mut Hunt, dt: f32) {
        let now = self.time;
        let noises = std::mem::take(&mut h.noises);
        h.second_t -= dt;
        let second = h.second_t <= 0.0;
        if second {
            h.second_t += 1.0;
        }
        let vents = if second { self.smoke_vents() } else { Vec::new() };
        let (id, him, aim, lit, busy, weak, sleeping) = {
            let s = self.spy.as_ref().unwrap();
            let Some(c) = self.get(s.id).copied() else { return };
            (s.id, c, s.aim, h.show.flares.iter().any(|f| f.lights(s.x, s.y)), s.reload_t > 0.0 || s.bandage_t > 0.0 || s.kit.job.is_some() || s.search_t > 0.0, s.health < 45.0, s.kit.asleep)
        };
        let dark = sleep::night_depth(self.time_of_day());
        if second {
            // Deinonychus that see him remember it
            let mut near = Vec::new();
            self.creature_grid.query(him.x, him.y, 520.0, &mut near);
            for &j in &near {
                let q = self.creatures[j as usize];
                if q.sp == DEINO && q.alive && !self.is_killer(q.id) && q.state != State::Sleeping && self.can_see(&q, &him, q.vision() * self.vision_mult()) {
                    h.witnesses.retain(|w| w.0 != q.id);
                    h.witnesses.push((q.id, him.x, him.y, now));
                }
            }
            h.witnesses.retain(|w| now - w.3 < DEINO_KNOWS);
            h.bodies.retain(|b| now - b.2 < 600.0);
            h.wounds.retain(|b| now - b.3 < 600.0);
        }
        // trail cams
        let mut spotted = Vec::new();
        for q in &mut h.cams {
            if q.off {
                continue;
            }
            q.a = (q.a + std::f32::consts::TAU / CAM_ROUND * dt) % std::f32::consts::TAU;
            q.alert = (q.alert - dt).max(0.0);
            let d = dist(q.x, q.y, him.x, him.y);
            if q.alert > 0.0 || d > CAM_SEES {
                continue;
            }
            let s = self.spy.as_ref().unwrap();
            let sees = d < CAM_SEES * s.seen().min(1.0) && turn_between((him.y - q.y).atan2(him.x - q.x), q.a).abs() < CAM_HALF && self.view_share(q.x, q.y, him.x, him.y) > 0.0 && !self.smoke_between(q.x, q.y, him.x, him.y);
            let hears = him.speed_now > 4.0 && d < CAM_HEARS * s.gait().heard && s.stance == Stance::Standing;
            if sees || hears {
                q.alert = 5.0;
                spotted.push((q.owner, q.x, q.y, sees));
            }
        }
        for &(owner, x, y, sees) in &spotted {
            self.spy.as_mut().unwrap().cue_at("cam_alert", 0.8, x, y, 700.0);
            if let Some(k) = h.killers.iter().position(|k| k.id == owner) {
                let clue = Clue { what: Sign::Cam, x: if sees { him.x } else { x }, y: if sees { him.y } else { y }, err: if sees { 20.0 } else { 70.0 }, at: now, head: None };
                self.learn(h, k, clue);
            }
        }
        for k in 0..h.killers.len() {
            let Some(c) = self.get(h.killers[k].id).copied() else { continue };
            let asleep = h.killers[k].plan == Plan::Sleep && h.killers[k].nap > 0.0;
            // ears
            for n in &noises {
                let d = dist(c.x, c.y, n.x, n.y);
                let q = &h.killers[k];
                let ears = q.ears(&c);
                let (far, err) = match n.what {
                    Sign::Shard => (f32::MAX, 15.0),
                    Sign::Shot => (HEARS_GUNS * (1.0 - 0.35 * q.tired()), 50.0 + d * 0.07),
                    Sign::CamOff => (if self.cam_of(h, n.x, n.y) == Some(c.id) { f32::MAX } else { 0.0 }, 30.0),
                    Sign::Fire => (n.reach * 1.2, 60.0),
                    _ => (n.reach * KEEN * ears * q.keen_ears(n.reach) * if self.weather == Weather::Monsoon { IN_RAIN } else { 1.0 } * self.muffled(n.x, n.y, c.x, c.y), 15.0 + d * 0.25),
                };
                if d > far * if asleep && far < f32::MAX { 0.45 } else { 1.0 } {
                    continue;
                }
                if n.what == Sign::Fire && self.wall_between(c.x, c.y, n.x, n.y) {
                    continue;
                }
                let (ex, ey) = (gauss(&mut h.rng) * err * 0.5, gauss(&mut h.rng) * err * 0.5);
                self.learn(h, k, Clue { what: n.what, x: n.x + ex, y: n.y + ey, err, at: now, head: None });
                if matches!(n.what, Sign::Noise | Sign::Shot) {
                    let mut q = h.killers[k].clone_out();
                    let stopped = q.wits.stopped;
                    self.wonders(&mut q, &c, n.x + ex, n.y + ey, false);
                    if q.wits.stopped != stopped {
                        h.jot(now, &c, "wonders", "heard something", (n.x, n.y));
                    }
                    h.killers[k] = q;
                }
            }
            if asleep {
                h.killers[k].sees = false;
                h.killers[k].notice = 0.0;
                // (it wakes to someone walking up to its side; creeping he may come nearer)
                let near = if self.spy.as_ref().map_or(false, |s| s.stance == Stance::Standing) { WAKES.0 } else { WAKES.1 };
                if dist(c.x, c.y, him.x, him.y) < near && him.speed_now > 8.0 {
                    h.killers[k].nap = 0.0;
                }
                continue;
            }
            if second {
                self.sees_blazes(h, k, &c);
            }
            // eyes, a few times a second
            h.killers[k].look_t -= dt;
            if h.killers[k].look_t > 0.0 {
                continue;
            }
            h.killers[k].look_t += 0.1;
            let mut q = h.killers[k].clone_out();
            let led = q.lead;
            let stopped = q.wits.stopped;
            // (it takes a while to be sure, and he has a warning first: see killer_sense.rs)
            let shows = match self.makes_him_out(&q, &c, &him, dark, lit) {
                Some(sure) => {
                    q.notice = (q.notice + 0.1 * sure).min(1.0);
                    if q.notice >= ODD {
                        self.wonders(&mut q, &c, him.x, him.y, true);
                    }
                    true
                }
                None => {
                    q.notice = (q.notice - 0.1 * FORGETS).max(0.0);
                    false
                }
            };
            if q.wits.stopped != stopped {
                h.jot(now, &c, "wonders", "half saw him", (him.x, him.y));
            }
            let odd = self.done_wondering(&mut q);
            h.killers[k] = q;
            if let Some((x, y)) = odd {
                self.learn(h, k, Clue { what: Sign::Glimpse, x, y, err: 35.0, at: now - 1.0, head: None });
            }
            let q = &mut h.killers[k];
            let sees = shows && q.notice >= 1.0;
            if sees {
                let new = q.seen.map_or(true, |g| now - g.at > 20.0);
                q.seen = Some(Glimpse { x: him.x, y: him.y, vx: him.vx, vy: him.vy, aim, at: now, open: busy || sleeping, weak });
                h.tally.watched += 0.1;
                h.file(c.id).watched += 0.1;
                if new {
                    self.finds_him(h, &c, sleeping);
                    let q = &mut h.killers[k].arms;
                    q.shoot_t = q.shoot_t.max(fight::SIZES_UP);
                    q.bite_t = q.bite_t.max(fight::NOT_AT_ONCE);
                    h.tally.met += 1;
                    if h.tally.first.is_none() {
                        h.tally.first = Some(now);
                        h.tally.led = led.map_or("chance".into(), |l| format!("{} {:.0} s before", l.what.words(), now - l.at));
                    }
                }
                let went = him.vx.hypot(him.vy) > 5.0;
                self.learn(h, k, Clue { what: Sign::Seen, x: him.x, y: him.y, err: 5.0, at: now, head: went.then(|| him.vy.atan2(him.vx)) });
                self.calls_out(h, k, &c, new);
            }
            // (did it see him go in?)
            let inside = self.indoors(him.x, him.y);
            let q = &mut h.killers[k].arms;
            if !inside {
                q.out_at = if sees { now } else { q.out_at };
            } else if now - q.out_at < 1.0 {
                (q.saw_in, q.out_at) = (now, -1e9);
            }
            h.killers[k].sees = sees;
            if sees {
                // (that rouses it as a hit does*, for as long after its last sight of him)
                let q = &mut h.killers[k].arms;
                (q.keen_t, q.saw_at) = (sense::KEEN_GONE, now);
            }
            // (it has lost him: he is told, unless it is only drawing off)
            let q = &mut h.killers[k];
            q.wits.had |= sees;
            if q.wits.had && !sees && now - q.seen.map_or(now, |g| g.at) > LOST_AFTER {
                q.wits.had = false;
                h.tell(now, c.id, "Lost sight of you.".into());
                h.jot(now, &c, "loses", "lost sight of him", (him.x, him.y));
                let q = &h.killers[k];
                if now >= q.lull && q.plan != Plan::Break {
                    if let Some(s) = self.spy.as_mut() {
                        s.cue_at("killer_lost", 0.8, c.x, c.y, 1200.0);
                        if !s.kit.asleep {
                            s.note("The hunter killer has lost sight of you. It will look for you where you may have gone.");
                        }
                    }
                }
            }
            if !second {
                continue;
            }
            // what he has left lying about: animals he has shot, barricades
            // (what it can see of them, and each only once)
            let in_view = |x: f32, y: f32| self.line_of_sight(c.x, c.y, x, y) && self.view_share(c.x, c.y, x, y) > 0.0;
            let wits = &h.killers[k].wits;
            let body = h.bodies.iter().filter(|b| dist(b.0, b.1, c.x, c.y) < 240.0 && !wits.knows(Sign::Body, b.0, b.1) && in_view(b.0, b.1)).copied().max_by(|a, b| a.2.total_cmp(&b.2));
            let hurt = h.wounds.iter().filter(|w| !wits.knows(Sign::Wound, w.0 as f32, w.3)).filter_map(|w| self.get(w.0).map(|q| (q.x, q.y, w))).filter(|q| dist(q.0, q.1, c.x, c.y) < 260.0 && in_view(q.0, q.1)).map(|q| (q.0, q.1, dist(q.0, q.1, q.2 .1, q.2 .2), q.2 .3, q.2 .0)).max_by(|a, b| a.3.total_cmp(&b.3));
            if let Some(b) = body {
                h.killers[k].wits.notes(Sign::Body, b.0, b.1);
                self.learn(h, k, Clue { what: Sign::Body, x: b.0, y: b.1, err: 180.0, at: b.2, head: None });
            }
            if let Some(w) = hurt {
                h.killers[k].wits.notes(Sign::Wound, w.4 as f32, w.3);
                self.learn(h, k, Clue { what: Sign::Wound, x: w.0, y: w.1, err: 200.0 + w.2, at: w.3, head: None });
            }
            // smoke coming out of a house*: it hangs over the roofs, so only a hill hides it
            if !self.indoors(c.x, c.y) {
                let seen = vents.iter().filter(|v| self.sees_smoke(&c, v)).min_by(|a, b| dist(a.0 .0, a.0 .1, c.x, c.y).total_cmp(&dist(b.0 .0, b.0 .1, c.x, c.y)));
                let had = h.killers[k].lead.filter(|l| l.what == Sign::Smoke && now - l.at < SMOKE_AGAIN);
                if let Some(v) = seen.filter(|v| had.map_or(true, |l| dist(l.x, l.y, v.0 .0, v.0 .1) > 200.0)) {
                    self.learn(h, k, Clue { what: Sign::Smoke, x: v.0 .0, y: v.0 .1, err: 50.0, at: now, head: None });
                }
            }
            // (a door he has reinforced or barricaded looks to them like any other that is shut: until 26 Dec 2026 it told them which
            // house he was in, and one near his house found him 61 times in 100 instead of 2. Being careful must not give him away: Jon)
        }
        if second {
            self.keeps_files(h, sleeping);
        }
        let _ = id;
    }

    fn cam_of(&self, h: &Hunt, x: f32, y: f32) -> Option<u32> {
        h.cams.iter().find(|q| dist(q.x, q.y, x, y) < 2.0).map(|q| q.owner)
    }

    /// How far one sees.
    pub(super) fn killer_sight(&self, dark: f32, lit: bool) -> f32 {
        self.vision_mult() * if lit { EYES } else { EYES + (EYES_NIGHT - EYES) * dark }
    }

    /// Hunter `k` takes a clue in: it stakes so many of its guesses on it, each walked on for as long as the clue is old.
    pub(in crate::sim) fn learn(&mut self, h: &mut Hunt, k: usize, clue: Clue) {
        let now = self.time;
        self.takes_note(h, k, &clue);
        let Hunt { killers, rng, .. } = h;
        let q = &mut killers[k];
        // (what is older than the last it heard of him tells it nothing)
        if q.lead.map_or(false, |l| clue.at < l.at - 2.0 || (clue.at < l.at + 2.0 && clue.what.trust() < l.what.trust() && clue.err > l.err * 0.5)) {
            return;
        }
        let news = q.lead.map_or(true, |l| l.what != clue.what || clue.at - l.at > 3.0);
        // (a kind of clue that has led it nowhere it believes less)
        let trust = clue.what.trust() * (1.0 - q.wits.doubt(clue.what, now));
        q.lead = Some(clue);
        q.wits.sorted = false;
        self.learns_ways(q, &clue);
        if clue.what == Sign::Shard {
            if let Some(t) = self.town_at(clue.x, clue.y).filter(|t| !q.wits.done.contains(t)) {
                q.wits.done.push(t);
            }
        }
        let age = (now - clue.at).max(0.0);
        for g in &mut q.guesses {
            if !rng.chance(trust) {
                continue;
            }
            let pace = if rng.chance(0.55) { 1.0 } else if rng.chance(0.5) { 0.45 } else { 0.08 };
            let a = match clue.head {
                Some(a) if rng.chance(0.85) => a + gauss(rng) * 0.45,
                _ => rng.range(0.0, std::f32::consts::TAU),
            };
            let (mut x, mut y) = (clue.x + gauss(rng) * clue.err * 0.6, clue.y + gauss(rng) * clue.err * 0.6);
            if !self.terrain.is_land(x, y) {
                (x, y) = (clue.x, clue.y);
            }
            let mut go = age * HIS_WALK * pace * rng.range(0.5, 1.0);
            while go > 60.0 && !self.terrain.is_land(x + a.cos() * go, y + a.sin() * go) {
                go *= 0.5;
            }
            if go > 5.0 && self.terrain.is_land(x + a.cos() * go, y + a.sin() * go) {
                (x, y) = (x + a.cos() * go, y + a.sin() * go);
            }
            *g = Guess { x, y, a, pace, aim: Aim::Drift };
        }
        if clue.what != Sign::Seen {
            // (a loud noise, a shard or a call has it on its feet and thinking again at once)
            if news {
                q.think_t = q.think_t.min(rng.range(0.15, 0.6));
                if matches!(q.plan, Plan::Search | Plan::House(_)) && trust > 0.7 {
                    q.pause = 0.0;
                    q.since = 1e3;
                }
            }
            if q.plan == Plan::Sleep && trust > 0.5 && clue.what != Sign::Glimpse {
                q.nap = 0.0;
            }
        }
        if news {
            h.count(clue.what);
        }
    }

    /// It has come upon him: it calls, he hears it, and the other knows what it knows.*
    fn calls_out(&mut self, h: &mut Hunt, k: usize, c: &Creature, new: bool) {
        let now = self.time;
        let gap = now - h.killers[k].called;
        if !(gap > 3.2 || (new && gap > 2.0)) || h.killers[k].arms.stalk.is_some() {
            return;
        }
        h.killers[k].called = now;
        // (coming upon him, it roars, unless it has only just done so)
        let roars = new && h.killers[k].arms.roar.is_none();
        if roars {
            h.killers[k].arms.roar_t = 0.0;
        }
        let Some(g) = h.killers[k].seen else { return };
        if let Some(s) = self.spy.as_mut() {
            if !roars {
                s.cue_at(if new { "killer_contact" } else { "killer_chatter" }, if new { 1.0 } else { 0.7 }, c.x, c.y, if new { 3000.0 } else { 1400.0 });
            }
            if new && !s.kit.asleep {
                s.note(if h.killers.len() > 1 { "A hunter killer has found you. The other one knows it too." } else { "A hunter killer has found you." });
            }
        }
        for j in (0..h.killers.len()).filter(|&j| j != k) {
            self.learn(h, j, Clue { what: Sign::Called, x: g.x, y: g.y, err: 40.0, at: g.at, head: None });
        }
    }

    // ---------------------------------------------------------------- the mind: works from clues alone

    fn hunt_thinks(&mut self, h: &mut Hunt, dt: f32) {
        debug_assert!(self.spy.is_none());
        for i in 0..h.killers.len() {
            let Some(c) = self.get(h.killers[i].id).copied() else { continue };
            let mut k = h.killers[i].clone_out();
            let effort = 1.0 + 2.0 * c.def().move_cost_mult * c.speed_now / c.def().max_speed;
            let rest = if k.plan == Plan::Sleep { sleep::SLEEP_BURN } else { 1.0 };
            k.hunger = (k.hunger - HUNGER_MULT * c.def().hunger_burn * c.calorie_mult() * rest * effort * dt).max(0.0);
            k.since += dt;
            if k.plan != Plan::Sleep {
                k.owed = (k.owed + dt * SLEEPS / (DAY_SECONDS - SLEEPS)).min(OWES);
            }
            k.think_t -= dt;
            if k.think_t <= 0.0 {
                k.think_t = 0.5;
                self.guess_on(h, &mut k, 0.5);
                self.crosses_off(h, &mut k, &c);
                self.weighs_clues(&mut k, &c);
                let other = self.other_one(h, &k, &c);
                self.decide(h, &mut k, &c, other);
                self.notes_plan(h, &k, &c);
            }
            h.killers[i] = k;
        }
        if let [a, b] = &h.killers[..] {
            let now = self.time;
            let looks = |k: &Killer| matches!(k.plan, Plan::Search | Plan::Trail(..) | Plan::House(_)) && k.seen.map_or(true, |g| now - g.at > 2.0 * JOINS);
            if let (true, Some(p), Some(q)) = (looks(a) && looks(b), self.get(a.id), self.get(b.id)) {
                h.tally.both += dt;
                h.tally.apart += if dist(p.x, p.y, q.x, q.y) > APART * 0.85 { dt } else { 0.0 };
            }
        }
    }

    /// Where the other one is, and whether this one gives way to it: they keep far apart*, and the one with the better claim goes
    /// where it likes. That is the one on his heels, or else nearer to the last sign of him; one that eats, sleeps or lies low has none.
    /// Neither gives way while one of them has him, or had him just now: then both close in.*
    fn other_one(&self, h: &Hunt, k: &Killer, c: &Creature) -> Option<Other> {
        if self.muster.packs {
            return None;
        }
        let now = self.time;
        let q = h.killers.iter().find(|q| q.id != k.id)?;
        let o = self.get(q.id)?;
        let claim = |k: &Killer, c: &Creature| -> (u8, f32) {
            let hot = matches!(k.plan, Plan::Fight | Plan::Trail(..) | Plan::House(_));
            let busy = now < k.lull || matches!(k.plan, Plan::Break | Plan::Feed | Plan::Prey(_) | Plan::Sleep);
            (if hot { 0 } else if busy { 2 } else { 1 }, k.lead.map_or(1e9, |l| dist(l.x, l.y, c.x, c.y)))
        };
        let (mine, its) = (claim(k, c), claim(q, o));
        let met = [k.seen, q.seen].iter().flatten().any(|g| now - g.at < JOINS);
        Some(Other { x: o.x, y: o.y, first: !met && (its < mine || its == mine && q.id < k.id), hot: its.0 == 0 })
    }

    /// Whether this one just now keeps to its own part of the island because of the other. (For the Tracking Test.)
    pub fn keeps_apart(&self, k: &Killer) -> bool {
        let (Some(h), Some(c)) = (&self.hunt, self.get(k.id)) else { return false };
        k.plan == Plan::Search && self.other_one(h, k, c).map_or(false, |o| o.first && dist(o.x, o.y, k.goal.0, k.goal.1) < APART * 1.5 && k.lead.map_or(false, |l| dist(l.x, l.y, o.x, o.y) < APART * 1.5))
    }

    /// Somewhere far enough from the other one, and where he may come out.
    fn well_apart(&self, h: &mut Hunt, k: &Killer, c: &Creature, o: Other) -> (f32, f32) {
        let mut best = (f32::MIN, (c.x, c.y));
        for _ in 0..40 {
            let (a, r) = (h.rng.range(0.0, std::f32::consts::TAU), APART * h.rng.range(1.08, 1.45));
            let p = (o.x + a.cos() * r, o.y + a.sin() * r);
            if !(300.0..WORLD_W - 300.0).contains(&p.0) || !(300.0..WORLD_H - 300.0).contains(&p.1) || !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.2 {
                continue;
            }
            let n = k.guesses.iter().step_by(4).filter(|g| dist(g.x, g.y, p.0, p.1) < 1200.0).count() as f32;
            let v = n * 60.0 - dist(p.0, p.1, c.x, c.y);
            if v > best.0 {
                best = (v, p);
            }
        }
        best.1
    }

    /// What to do next.
    fn decide(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, other: Option<Other>) {
        let now = self.time;
        let gives_way = other.filter(|o| o.first);
        let close = gives_way.filter(|o| dist(o.x, o.y, c.x, c.y) < APART);
        let since = k.seen.map_or(1e9, |g| now - g.at);
        // (still roused by the fight, it goes on by ear)
        let since = if k.plan == Plan::Fight && k.keen() > 0.0 { word_of(k).filter(|w| now - w.2 < BY_EAR).map_or(since, |w| since.min(now - w.2)) } else { since };
        let news = k.lead.map_or(1e9, |l| now - l.at);
        let set = |k: &mut Killer, p: Plan| {
            if k.plan != p {
                k.plan = p;
                k.since = 0.0;
                k.pause = 0.0;
            }
        };
        let fit = c.health / VIGOUR;
        // (it is stalking him, or at its last charge: killer_stalk.rs)
        if fight::stalk::intent(k) {
            return;
        }
        // getting away comes first, then him, then food, then sleep, then looking for him
        if k.plan == Plan::Break {
            // (right into its cover, when it runs for its life)
            let there = if fight::hides(k, c) { 30.0 } else { 90.0 };
            // (big animals on its heels: nothing else until it has shaken them off)
            if now - k.arms.hunted < 2.5 && k.since < 45.0 {
                return;
            }
            if now < k.lull && (k.since < 15.0 || k.sees || self.comes_near(k, c)) && !(k.sees && since < 1.0 && dist(c.x, c.y, him_at(k).0, him_at(k).1) < fight::CORNERED && self.turns_on_him(k, c)) {
                // (far enough off, it waits)
                let near = |p: (f32, f32)| dist(c.x, c.y, p.0, p.1) < 700.0;
                if dist(c.x, c.y, k.goal.0, k.goal.1) < there && (word_of(k).map_or(false, |w| near((w.0, w.1))) || self.muster.eyes.iter().any(|e| near(*e)) || k.since < 15.0) {
                    k.goal = self.way_off(h, k, c);
                }
                k.pace = CHARGE;
                return;
            }
            if k.lull > now - 2.0 {
                set(k, Plan::Search);
            } else if k.since < 9.0 || (since < 5.0 && k.since < 30.0) {
                if dist(c.x, c.y, k.goal.0, k.goal.1) < there {
                    k.goal = self.way_off(h, k, c);
                }
                return;
            }
            set(k, Plan::Search);
        }
        // (pressing on after him it fights again when it sees him, or he shoots it)
        let since = if k.arms.press.is_some() && k.plan != Plan::Fight && !k.sees && since > 0.6 { since.max(5.0) } else { since };
        if since < 5.0 && (fit > 0.35 || since < 1.5) && k.arms.truce <= 0.0 && (now >= k.lull || (since < 1.0 && dist(c.x, c.y, him_at(k).0, him_at(k).1) < fight::CORNERED && self.turns_on_him(k, c))) {
            if k.plan != Plan::Fight {
                self.roars_at_him(h, k, c);
            }
            k.arms.press = None;
            set(k, Plan::Fight);
            return;
        }
        if k.plan == Plan::Fight {
            h.tally.lost += 1;
            k.arms.beam = None;
            set(k, Plan::Search);
            self.begins_press(k);
        }
        // (a pack gathers, or goes where one of them has found them: killer_pack.rs)
        if let Some(r) = self.muster.rally.iter().find(|r| r.0 == k.id).filter(|_| !self.muster.alone.contains(&k.id) && now >= k.lull && !matches!(k.plan, Plan::Break | Plan::Feed | Plan::Prey(_)) && k.hunger > STARVED) {
            set(k, Plan::Search);
            (k.goal, k.pause, k.pace) = (r.1, 0.0, CHARGE);
            return;
        }
        // it leaves him be for now: at the sight of him, or the sound of him coming, it is off again, whatever it was about
        if now < k.lull && k.plan != Plan::Sleep && (k.sees || self.comes_near(k, c)) {
            set(k, Plan::Break);
            k.goal = self.way_off(h, k, c);
            k.pace = CHARGE;
            return;
        }
        // (of many men there is always another: it comes back whole)
        let feeds_at = if self.muster.mends.contains(&k.id) { pack::EATS_UNDER } else if self.muster.alone.contains(&k.id) { fight::stalk::feeds_at() } else if self.muster.fierce.contains(&k.id) { pack::FIERCE_LEAVES } else if self.muster.packs { pack::HEALS_UNDER } else { fight::stalk::feeds_at() };
        // (hurt by him, it first gets well away and out of his sight)
        let him = word_of(k).filter(|w| now - w.2 < SHY_FOR && fit < feeds_at && k.hunger >= STARVED);
        let flees = (since < 5.0 || matches!(k.plan, Plan::Search | Plan::Break | Plan::Feed | Plan::Prey(_))) && him.map_or(false, |w| dist(w.0, w.1, c.x, c.y) < EATS_AWAY);
        if flees {
            if k.plan != Plan::Break || dist(c.x, c.y, k.goal.0, k.goal.1) < 60.0 || k.stuck > 1.0 {
                k.goal = self.way_off(h, k, c);
            }
            set(k, Plan::Break);
            (k.pace, k.pause) = (CHARGE, 0.0);
            return;
        }
        let wants = fit < feeds_at || k.hunger < HUNGRY || (k.plan == Plan::Feed && (fit < 0.999 || k.hunger < 97.0));
        // (or only to be rid of a wound*)
        let mend = !wants && self.eats_to_mend(k, c, news);
        if (wants && (news > OVER_FOOD || fit < feeds_at || k.hunger < STARVED)) || mend {
            if let Some(m) = self.meat_for(c, k, mend) {
                k.goal = m;
                k.pace = if fit < feeds_at { HASTE } else { CRUISE };
                set(k, Plan::Feed);
                return;
            }
            if let Plan::Prey(id) = k.plan {
                if k.since < 40.0 && self.get(id).map_or(false, |q| dist(q.x, q.y, c.x, c.y) < 1500.0) {
                    return;
                }
            }
            // (it doesn't hunt only to top up what it has had)
            if let Some(id) = (fit < feeds_at || k.hunger < HUNGRY || mend).then(|| self.quarry_for(h, k, c)).flatten() {
                h.tally.beasts.hunts += 1;
                k.plan = Plan::Prey(id);
                k.since = 0.0;
                return;
            }
        }
        if let Plan::Prey(_) | Plan::Feed = k.plan {
            set(k, Plan::Search);
        }
        // it lies low until it is time to come back
        if now < k.lull && k.plan != Plan::Sleep {
            // (and goes to its own part of the island meanwhile)
            if let Some(o) = close {
                self.parts(h, k, c, o);
                return;
            }
            // (well away from him first)
            if word_of(k).map_or(false, |w| now - w.2 < SHY_FOR && dist(w.0, w.1, c.x, c.y) < WELL_AWAY) {
                if k.since < 0.2 || dist(c.x, c.y, k.goal.0, k.goal.1) < 90.0 {
                    k.goal = self.way_off(h, k, c);
                }
                (k.pace, k.pause) = (HASTE, 0.0);
                return;
            }
            k.goal = (c.x, c.y);
            k.pause = 2.0;
            return;
        }
        if k.plan == Plan::Sleep {
            if k.nap > 0.0 {
                return;
            }
            k.wits.nap_at = now + h.rng.range(BETWEEN.0, BETWEEN.1) * (1.0 - 0.5 * k.tired());
            set(k, Plan::Search);
        } else if k.owed >= NAPS_AT && now >= k.wits.nap_at && news > QUIET - SOONER * k.tired() && !self.creatures.iter().any(|q| q.alive && q.id != c.id && q.is_carn() && q.radius() > 12.0 && dist(q.x, q.y, c.x, c.y) < 500.0) {
            set(k, Plan::Sleep);
            // (in fits*: a short nap, then up and about again for a while)
            k.nap = k.owed.min(h.rng.range(NAP.0, NAP.1) * (1.0 + 0.5 * k.tired()));
            k.wits.odd = None;
            return;
        }
        k.pace = if news < FRESH { HASTE } else { CRUISE };
        // (it has only just lost him: killer_press.rs)
        if self.presses(h, k, c) {
            return;
        }
        // tracks
        if !matches!(k.plan, Plan::Trail(..)) && now - k.lost_trail > if self.on_steps(k) { 2.0 } else { 6.0 } && !close.map_or(false, |o| o.hot) && self.finds_trail(h, k, c) {
            return;
        }
        if let Plan::Trail(..) = k.plan {
            if self.follows(h, k, c) {
                return;
            }
            k.ends_trail(now);
            set(k, Plan::Search);
            self.trail_ends(h, k, c);
        }
        // a building he may well be in, close by
        if let Plan::House(b) = k.plan {
            if self.goes_through(h, k, c, b) {
                return;
            }
            k.combed.retain(|q| q.0 != b);
            k.combed.push((b, now));
            // (of a house it only tried the door of it knows no more than before)
            let inside = self.nav.as_ref().and_then(|n| n.room_at(c.x, c.y)).map(|r| r.0) == Some(b);
            if inside || k.wits.door.map_or(true, |d| d.house != b || d.breaks) {
                if let Some(p) = self.nav.as_ref().map(|n| (n.ruins.buildings[b].x, n.ruins.buildings[b].y)) {
                    h.wasnt_there(k.id, p);
                }
            }
            set(k, Plan::Search);
        }
        k.combed.retain(|q| now - q.1 < 150.0);
        if let Some(o) = close {
            self.parts(h, k, c, o);
            return;
        }
        if let Some(b) = self.likely_house(h, k, c) {
            set(k, Plan::House(b));
            k.rooms.clear();
            k.wits.door = None;
            k.pause = 4.0; // (it stands and listens first)
            k.goal = self.before_door(c, b);
            return;
        }
        // against all reason*
        if self.on_a_whim(h, k, c, other, news) {
            return;
        }
        // now and then a trail cam, by a settlement or where it lost him
        if k.cams > 0 && now > k.cam_t && self.terrain.depth_at(c.x, c.y) < 0.05 && !self.indoors(c.x, c.y) && h.cams.iter().all(|q| dist(q.x, q.y, c.x, c.y) > 500.0) && (k.wits.waits || now - k.lost_trail < 8.0 || self.nav.as_ref().map_or(false, |n| n.ruins.settlements.iter().any(|s| dist(s.x, s.y, c.x, c.y) < s.hw.max(s.hh) + 120.0))) {
            k.cam_t = now + CAM_GAP * h.rng.range(0.8, 1.6);
            if h.rng.chance(0.6) {
                k.cams -= 1;
                h.tally.cams += 1;
                h.cams.push(TrailCam::new(c.x, c.y, h.rng.range(0.0, 6.2), k.id));
            }
        }
        // (out along the pier, right to its end, and a good look round there)
        let end = self.pier_end();
        if h.file(k.id).pier > now && end == Some(k.goal) && news > 5.0 {
            if dist(c.x, c.y, k.goal.0, k.goal.1) < 30.0 {
                h.file(k.id).pier = 0.0;
                (k.pause, k.since) = (h.rng.range(4.0, 6.0), 0.0);
            }
            return;
        }
        // on to where he is likeliest to be when it gets there
        let there = dist(c.x, c.y, k.goal.0, k.goal.1) < 80.0;
        if k.pause > 0.0 || (!there && k.since < 5.0) {
            return;
        }
        if there && k.since > 3.0 {
            // (it looks about; and if he ought to come by here it stands and waits for him a while, but never twice running)
            k.pause = h.rng.range(1.5, 3.0);
            let had = std::mem::take(&mut k.wits.waits);
            if let Some((t, from)) = self.waits_for_him(h, k, c).filter(|_| !had) {
                k.pause = t;
                k.wits.waits = true;
                k.wits.from = from;
            }
            k.since = 0.0;
            return;
        }
        k.wits.waits = false;
        // (in a port it now and then* has a look along the pier, if nothing better calls)
        if gives_way.is_none() && news > PIER_NEWS && h.rng.chance(PIER_LOOK) {
            if let Some(p) = end.filter(|_| self.by_the_pier(c)) {
                (k.goal, k.since) = (p, 0.0);
                h.file(k.id).pier = now + 90.0;
                h.jot(now, c, "pier", "goes to look along it", p);
                return;
            }
        }
        self.picks_goal(h, k, c, other, news);
        // (all it can think of is the other's ground: it waits at the edge of that, where he may come out)
        if let Some(o) = gives_way.filter(|o| dist(o.x, o.y, k.goal.0, k.goal.1) < APART) {
            k.goal = self.well_apart(h, k, c, o);
        }
        k.since = 0.0;
    }

    /// Whether it has just heard, or been told, that he is near.
    fn comes_near(&self, k: &Killer, c: &Creature) -> bool {
        word_of(k).map_or(false, |w| self.time - w.2 < JUST_NOW && dist(w.0, w.1, c.x, c.y) < COMES_NEAR)
    }

    /// Whether `p`, or the straight way there, is too near to where it last knew him. (Straight away from him is always well.)
    fn past_him(&self, k: &Killer, c: &Creature, p: (f32, f32)) -> bool {
        word_of(k).filter(|w| self.time - w.2 < SHY_FOR).map_or(false, |w| {
            let (dx, dy) = (p.0 - c.x, p.1 - c.y);
            let t = (((w.0 - c.x) * dx + (w.1 - c.y) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            let hurt = c.health < VIGOUR * fight::stalk::feeds_at() && k.hunger >= STARVED;
            hurt && (dist(w.0, w.1, p.0, p.1) < EATS_AWAY || dist(w.0, w.1, p.0, p.1) < 1500.0 && self.line_of_sight(w.0, w.1, p.0, p.1) && self.view_share(w.0, w.1, p.0, p.1) > 0.0) || dist(w.0, w.1, p.0, p.1) < SHY || dist(w.0, w.1, c.x + dx * t, c.y + dy * t) < SHY.min(0.95 * dist(w.0, w.1, c.x, c.y))
        })
    }

    /// The far end of the pier, where a boat would come.
    fn pier_end(&self) -> Option<(f32, f32)> {
        self.nav.as_ref()?.ruins.piers.first().map(|p| p.to_world((p.x0 + p.x1) * 0.5, p.len + p.depth * 0.5))
    }

    /// Whether it is about the port, near where the pier begins, and not on it.
    fn by_the_pier(&self, c: &Creature) -> bool {
        self.nav.as_ref().and_then(|n| n.ruins.piers.first()).map_or(false, |p| dist(p.x, p.y, c.x, c.y) < PIER_NEAR) && !self.terrain.on_deck(c.x, c.y)
    }

    /// It leaves this part of the island to the other one.
    fn parts(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, o: Other) {
        if dist(k.goal.0, k.goal.1, o.x, o.y) < APART * 1.02 || dist(k.goal.0, k.goal.1, c.x, c.y) < 80.0 {
            k.goal = self.well_apart(h, k, c, o);
        }
        k.pace = HASTE;
        k.pause = 0.0;
    }

    /// Whether it can find his steps where no print shows; and whether this one.
    fn on_steps(&self, k: &Killer) -> bool {
        !sense::keen_off() && (k.arms.hit_t > 0.0 || self.time - k.arms.saw_in < SAW_IN || self.time - k.arms.saw_at < SAW_LAST)
    }
    fn makes_out_step(&self, k: &Killer, p: &Print) -> bool {
        let a = &k.arms;
        self.time - p.t < STEPS_LAST && (a.hit_t > 0.0 || p.t < a.saw_in + FIRST_STEPS || p.t < a.saw_at + NEXT_STEPS && self.time - p.t < p.life)
    }

    /// Prints under its nose: it sets off along them, one time in five the wrong way.
    fn finds_trail(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) -> bool {
        // (not those it has better news than)
        let old = k.lead.map_or(f32::MIN, |l| l.at - 2.0);
        let keen = self.on_steps(k);
        let (marks, reach) = if keen { (&h.steps, STEPS_NEAR) } else { (&h.prints, PRINT_NEAR) };
        let near = marks.iter().filter(|p| p.n > k.arms.trail_end && (!keen || self.makes_out_step(k, p))).filter(|p| dist(p.x, p.y, c.x, c.y) < reach && p.t > old && !self.wall_between(p.x, p.y, c.x, c.y)).max_by_key(|p| p.n).copied();
        // (none under its nose: it takes them up where it last saw him, if it hasn't been along them already, nor had later word of him elsewhere)
        let near = near.or_else(|| {
            let g = k.seen.filter(|g| keen && k.lead.map_or(true, |l| l.at < g.at + 3.0) && g.at > k.lost_trail && dist(g.x, g.y, c.x, c.y) < STEPS_FROM)?;
            h.steps.iter().filter(|p| p.n > k.arms.trail_end && p.t < g.at + 1.0 && self.makes_out_step(k, p) && dist(p.x, p.y, g.x, g.y) < STEPS_NEAR).max_by_key(|p| p.n).copied()
        });
        let Some(p) = near else { return false };
        let right = h.rng.chance(k.reads_right(self.many_prints)) || keen;
        k.plan = Plan::Trail(p.n, right);
        k.since = 0.0;
        k.back = 0;
        k.wits.cast = 0;
        k.goal = (p.x, p.y);
        true
    }

    /// Along the prints, each a little fresher than the last. False when they give out.
    fn follows(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) -> bool {
        let Plan::Trail(n, right) = k.plan else { return false };
        let keen = self.on_steps(k);
        k.pace = if k.wits.cast > 0 || keen { HASTE } else { TRAILING };
        if dist(c.x, c.y, k.goal.0, k.goal.1) > 40.0 && k.since < 9.0 {
            return true;
        }
        let marks = if keen { &h.steps } else { &h.prints };
        let here = marks.iter().find(|p| p.n == n).copied();
        // (he has shut himself in: that is for `goes_through`)
        if keen && here.map_or(false, |p| self.indoors(p.x, p.y) && !self.can_get_to(c, p.x, p.y)) {
            return false;
        }
        if let (Some(p), true) = (here, right) {
            let i = Clue { what: if p.blood { Sign::Blood } else { Sign::Print }, x: p.x, y: p.y, err: 30.0, at: p.t, head: Some(p.a) };
            if k.lead.map_or(true, |l| i.at > l.at) {
                // (as `learn`, but it is this one's own find)
                let j = h.killers.iter().position(|q| q.id == k.id).unwrap();
                std::mem::swap(&mut h.killers[j], k);
                self.learn(h, j, i);
                std::mem::swap(&mut h.killers[j], k);
            }
        }
        let casting = k.wits.cast > 0;
        let at = if casting { (c.x, c.y) } else { here.map_or(k.goal, |p| (p.x, p.y)) };
        let next = if right {
            // (over a gap it casts about for the next)
            let across = if self.many_prints { PRINT_ACROSS } else { PRINT_NEXT };
            let marks = if keen { &h.steps } else { &h.prints };
            marks.iter().filter(|p| !keen || self.makes_out_step(k, p)).filter(|p| p.n > n && dist(p.x, p.y, at.0, at.1) < if p.n <= n + 2 { 150.0 } else { across }).min_by_key(|p| p.n)
        } else {
            h.prints.iter().rev().filter(|p| p.n < n && p.n + 3 > n).max_by_key(|p| p.n)
        };
        match next {
            Some(p) => {
                let (m, to) = (p.n, (p.x, p.y));
                if !right {
                    // (they are getting older: it turns round)
                    k.back += 1;
                    if k.back >= 7 {
                        k.plan = Plan::Trail(n, true);
                        k.since = 0.0;
                        return true;
                    }
                }
                k.plan = Plan::Trail(m, right);
                k.goal = to;
                k.since = 0.0;
                k.wits.cast = 0;
                true
            }
            None if right && !self.many_prints && k.wits.cast < CASTS && self.road_near(at.0, at.1, 60.0).is_none() => {
                let Some(a) = here.map(|p| p.a).or(k.lead.and_then(|l| l.head)) else { return false };
                let side = if k.wits.cast % 2 == 0 { 1.0 } else { -1.0 } * if k.wits.cast == 0 { 1.0 } else { 2.0 };
                let to = (c.x + a.cos() * CAST.0 - a.sin() * CAST.1 * side, c.y + a.sin() * CAST.0 + a.cos() * CAST.1 * side);
                if !self.terrain.is_land(to.0, to.1) || self.terrain.depth_at(to.0, to.1) > 0.3 {
                    return false;
                }
                k.wits.cast += 1;
                k.goal = to;
                k.since = 0.0;
                true
            }
            None if !right => {
                k.plan = Plan::Trail(n, true);
                true
            }
            None => false,
        }
    }

    /// Whether the clues it has come upon near a house are enough for it to break down a door there. (It goes by nothing else: he may
    /// be in there or not.)
    pub(super) fn sure_of(&self, h: &Hunt, id: u32, b: usize) -> bool {
        let Some(p) = self.nav.as_ref().map(|n| &n.ruins.buildings[b]) else { return false };
        h.clues_about(id, (p.x, p.y), p.w.max(p.h) * 0.5, self.time) >= file::ENOUGH
    }

    /// The building near by that holds the most of its guesses, if that is enough of them.
    fn likely_house(&self, h: &Hunt, k: &Killer, c: &Creature) -> Option<usize> {
        let nav = self.nav.as_ref()?;
        let mut in_it: HashMap<usize, usize> = HashMap::new();
        for g in k.guesses.iter().filter(|g| dist(g.x, g.y, c.x, c.y) < 700.0) {
            if let Some((b, _)) = nav.room_at(g.x, g.y) {
                *in_it.entry(b).or_default() += 1;
            }
        }
        // (where there are clues enough that he is about, fewer will do)
        let enough = |b: usize| if self.sure_of(h, k.id, b) { LIKELY.1 } else { LIKELY.0 };
        in_it.into_iter().filter(|q| q.1 >= enough(q.0) && k.combed.iter().all(|w| w.0 != q.0) && nav.fits[q.0].iter().any(|&w| w >= indoors::shoulder(c) || w <= 0.0)).max_by_key(|q| (q.1, q.0)).map(|q| q.0)
    }

    /// Before its nearest street door.
    pub(in crate::sim) fn before_door(&self, c: &Creature, b: usize) -> (f32, f32) {
        let nav = self.nav.as_ref().unwrap();
        let p = &nav.ruins.buildings[b];
        let door = p.openings.iter().filter(|o| o.b.is_none()).map(|o| (p.to_world(o.x, o.y), p.to_world(p.rooms[o.a].mid().0, p.rooms[o.a].mid().1))).min_by(|q, r| dist(q.0 .0, q.0 .1, c.x, c.y).total_cmp(&dist(r.0 .0, r.0 .1, c.x, c.y)));
        let Some((d, m)) = door else { return (p.x, p.y) };
        let l = dist(d.0, d.1, m.0, m.1).max(1.0);
        [110.0, 70.0, 40.0].iter().map(|r| (d.0 + (d.0 - m.0) / l * r, d.1 + (d.1 - m.1) / l * r)).find(|q| self.terrain.is_land(q.0, q.1) && !self.wall_between(q.0, q.1, d.0 + (d.0 - m.0) / l * 14.0, d.1 + (d.1 - m.1) / l * 14.0)).unwrap_or(d)
    }

    /// Room by room, the likeliest first, breaking what is shut. False when it is done with the place.
    fn goes_through(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, b: usize) -> bool {
        let Some(nav) = self.nav.clone() else { return false };
        if k.since > 75.0 {
            return false;
        }
        let p = &nav.ruins.buildings[b];
        let news = k.lead.map_or(1e9, |l| self.time - l.at);
        let own = nav.room_at(c.x, c.y);
        // getting there, and listening
        if own.map(|r| r.0) != Some(b) && k.pause > 0.0 {
            return true;
        }
        // a door that is shut fast, that it has taken it into its head to try
        if let Some(i) = k.wits.whim.filter(|w| w.what.house() == Some(b)).and_then(|w| w.door).filter(|&i| own.map(|r| r.0) != Some(b) && !p.openings[i].open && !p.openings[i].breach) {
            k.pace = HASTE;
            if self.tries_door(h, k, c, b, i, false) {
                return true;
            }
            if let Some(w) = k.wits.whim.as_mut() {
                w.door = None;
            }
        }
        let mut held = vec![0usize; p.rooms.len()];
        for g in &k.guesses {
            if let Some((_, r)) = nav.room_at(g.x, g.y).filter(|r| r.0 == b) {
                held[r] += 1;
            }
        }
        // where it stands and can see, he isn't
        for (r, q) in p.rooms.iter().enumerate() {
            let m = p.to_world(q.mid().0, q.mid().1);
            if own == Some((b, r)) && dist(m.0, m.1, c.x, c.y) < q.w().max(q.h()) * 0.35 + 25.0 && !k.rooms.contains(&r) {
                k.rooms.push(r);
                for g in &mut k.guesses {
                    if nav.room_at(g.x, g.y) == Some((b, r)) {
                        *g = Guess { x: g.x + gauss(&mut h.rng) * 160.0, y: g.y + gauss(&mut h.rng) * 160.0, a: g.a, pace: 1.0, aim: Aim::Drift };
                    }
                }
            }
        }
        let todo = (0..p.rooms.len()).filter(|r| !k.rooms.contains(r) && p.rooms[*r].kind != Use::Basin && p.rooms[*r].w().min(p.rooms[*r].h()) > 34.0).max_by(|&x, &y| {
            let far = |r: usize| { let m = p.to_world(p.rooms[r].mid().0, p.rooms[r].mid().1); held[r] as f32 * 6.0 - dist(m.0, m.1, c.x, c.y) * 0.1 };
            far(x).total_cmp(&far(y))
        });
        let Some(r) = todo else { return false };
        // (it sees it through if it is there on a whim, or has begun on a door)
        let set_on = k.set_on(b).0 || k.wits.door.map_or(false, |d| d.house == b && d.breaks);
        if held.iter().sum::<usize>() < 3 && news > 60.0 && k.since > 15.0 && !set_on {
            return false;
        }
        let m = p.to_world(p.rooms[r].mid().0, p.rooms[r].mid().1);
        k.pace = HASTE;
        // fresh news that he is in here: a grenade first
        if news < 30.0 && held[r] >= 5 && own.map_or(true, |o| o != (b, r)) && self.lobs(h, k, c, m) {
            k.pause = FUSE + 0.4;
            k.goal = (c.x, c.y);
            return true;
        }
        if self.can_get_to(c, m.0, m.1) {
            k.goal = m;
        } else if !self.breaks_in(h, k, c, b, r, false) {
            k.rooms.push(r);
        }
        true
    }

    /// To the shut door between it and room `r`, and through it. False if there is none it could get through.
    /// One that is shut fast it may well leave alone, unless it saw him go in there (`sure`).
    fn breaks_in(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, b: usize, r: usize, sure: bool) -> bool {
        let nav = self.nav.clone().unwrap();
        let p = &nav.ruins.buildings[b];
        let own = nav.room_at(c.x, c.y).filter(|q| q.0 == b).map(|q| q.1);
        let wide = indoors::shoulder(c) * 2.0;
        let door = p.openings.iter().enumerate().filter(|(_, o)| !o.open && !o.breach && o.width > wide && match own { Some(w) => o.a == w || o.b == Some(w), None => o.b.is_none() }).map(|(i, o)| {
            let at = p.to_world(o.x, o.y);
            (i, dist(at.0, at.1, c.x, c.y) + if o.a == r || o.b == Some(r) { 0.0 } else { 120.0 })
        }).min_by(|x, y| x.1.total_cmp(&y.1));
        door.map_or(false, |(i, _)| self.tries_door(h, k, c, b, i, sure))
    }

    /// To that door, and through it. False if it leaves it alone.
    fn tries_door(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, b: usize, i: usize, sure: bool) -> bool {
        let nav = self.nav.clone().unwrap();
        let p = &nav.ruins.buildings[b];
        let own = nav.room_at(c.x, c.y).filter(|q| q.0 == b);
        let at = p.to_world(p.openings[i].x, p.openings[i].y);
        // (on its own side of it)
        let l = dist(at.0, at.1, c.x, c.y).max(1.0);
        k.goal = if l > 60.0 && own.is_none() { let o = self.before_that(b, i); o } else { at };
        if l < c.radius() + 30.0 && k.arms.door_cd <= 0.0 {
            let fast = !sure && h.is_fast(b, i);
            if fast && !self.is_worth_it(h, k, c, b, i, at) {
                return false;
            }
            if k.arms.truce > 0.0 {
                return false; // (it strikes nothing so soon after its thunderblast)
            }
            if let Some(d) = k.wits.door.as_mut().filter(|_| fast) {
                (d.which, d.blows) = (i, if d.which == i { d.blows + 1 } else { 1 });
            }
            k.arms.door_cd = 1.1;
            h.show.blows.push((b, i, c.id));
        }
        true
    }

    /// Before a door that is shut fast: does it break in? It makes up its mind once for each time it comes to a house, by the clues it has
    /// come upon round it, or it is there on a hunch and set on getting in (killer_mood.rs). What it does goes into the recording.
    fn is_worth_it(&self, h: &mut Hunt, k: &mut Killer, c: &Creature, b: usize, i: usize, at: (f32, f32)) -> bool {
        if let Some(d) = k.wits.door.filter(|d| d.house == b) {
            return d.breaks;
        }
        let p = &self.nav.as_ref().unwrap().ruins.buildings[b];
        let sum = h.clues_about(c.id, (p.x, p.y), p.w.max(p.h) * 0.5, self.time);
        let (hunch, likely) = (k.set_on(b).1, file::breaks_in_on(sum));
        let breaks = hunch || h.rng.chance(likely);
        k.wits.door = Some(Fast { house: b, which: i, breaks, blows: 0 });
        let why = if hunch { "on a hunch".into() } else { format!("clues {sum:.2}, {:.0}% likely to break in", likely * 100.0) };
        h.jot(self.time, c, "door", format!("shut fast, {}: {why}", if breaks { "means to break in" } else { "left alone" }), at);
        h.tell(self.time, c.id, match (breaks, hunch || sum < file::FEW) {
            (false, _) => "Tried a door that was shut fast, and went on.",
            (true, true) => "Set about a door that was shut fast, on nothing but a hunch.",
            (true, false) => "Set about a door that was shut fast: too much pointed to that house.",
        }.into());
        breaks
    }

    pub(in crate::sim) fn before_that(&self, b: usize, i: usize) -> (f32, f32) {
        let nav = self.nav.as_ref().unwrap();
        let p = &nav.ruins.buildings[b];
        let o = &p.openings[i];
        let (d, m) = (p.to_world(o.x, o.y), p.to_world(p.rooms[o.a].mid().0, p.rooms[o.a].mid().1));
        let l = dist(d.0, d.1, m.0, m.1).max(1.0);
        (d.0 + (d.0 - m.0) / l * 24.0, d.1 + (d.1 - m.1) / l * 24.0)
    }

    // ---------------------------------------------------------------- legs

    /// One of them moves towards its goal at its pace, round walls, rocks, water and giants.
    pub(in crate::sim) fn killer_walks(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) {
        let goal = k.aside.unwrap_or(k.goal);
        let left = dist(c.x, c.y, goal.0, goal.1);
        let mut want = if left < 10.0 || k.pause > 0.0 && k.plan != Plan::Fight || k.pace <= 0.0 { 0.0 } else { k.pace * k.legs() };
        k.pause = (k.pause - dt).max(0.0);
        // across country by the map, the last of it by eye
        let mut to = goal;
        if want > 0.0 && left > 420.0 {
            k.way_t -= dt;
            if k.way_t <= 0.0 || dist(k.way_to.0, k.way_to.1, goal.0, goal.1) > 200.0 + left * 0.1 {
                k.way = h.land.as_ref().and_then(|l| l.way((c.x, c.y), goal)).unwrap_or_default();
                (k.way_to, k.way_t) = (goal, 25.0);
            }
            while k.way.len() > 1 && dist(k.way[0].0, k.way[0].1, c.x, c.y) < SQUARE * 1.1 {
                k.way.remove(0);
            }
            if let Some(&p) = k.way.first() {
                to = p;
            }
        }
        (c.tx, c.ty) = to;
        if want > 0.0 {
            if let Some(p) = self.way_round(c) {
                to = p;
            }
        }
        let l = dist(c.x, c.y, to.0, to.1).max(0.01);
        let (mut ux, mut uy) = ((to.0 - c.x) / l, (to.1 - c.y) / l);
        // (it gives the giants a berth)
        if want > 0.0 {
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, BERTH.0 + 40.0, &mut near);
            for &j in &near {
                let q = &self.creatures[j as usize];
                if q.id == c.id || !q.alive || self.is_spy(q.id) || k.plan == Plan::Prey(q.id) {
                    continue;
                }
                let room = if q.radius() <= 14.0 || self.is_dazed(q.id) {
                    6.0
                } else if k.plan == Plan::Fight || q.state == State::Sleeping {
                    95.0
                } else {
                    // (wide of the big hunters that are awake: a fight with them only costs it time and tells him where it is*)
                    (if q.is_carn() { BERTH.0 } else if armoured(q) { BERTH.1 } else { 95.0 }).min(left * 0.6).max(95.0)
                };
                let berth = q.radius() + c.radius() + room;
                let d = dist(q.x, q.y, c.x, c.y).max(1.0);
                let toward = ((q.x - c.x) * ux + (q.y - c.y) * uy) / d;
                if d < berth && toward > 0.1 && left > 60.0 {
                    let side = if (q.x - c.x) * uy - (q.y - c.y) * ux > 0.0 { 1.0 } else { -1.0 };
                    let f = (1.0 - d / berth) * 1.8;
                    (ux, uy) = (ux - uy * side * f, uy + ux * side * f);
                }
            }
            let n = ux.hypot(uy).max(0.01);
            (ux, uy) = (ux / n, uy / n);
        }
        let (h0, h1) = (self.terrain.height_at(c.x, c.y), self.terrain.height_at(c.x + ux * 30.0, c.y + uy * 30.0));
        let up = ((h1 - h0) / 30.0).max(0.0);
        want *= c.injury_speed().max(WOUNDED) * self.water_factor(c).max(0.4) / (1.0 + 0.8 * up);
        if k.aside.is_none() && l < 30.0 && to == goal {
            want = want.min(l * 4.0);
        }
        let mut g = (7.0 * dt).min(1.0);
        let leap = k.leaping();
        if let Some((a, v)) = leap {
            ((ux, uy), want, g) = ((a.cos(), a.sin()), v * k.legs() * c.injury_speed().max(WOUNDED), (22.0 * dt).min(1.0));
        }
        c.vx += (ux * want - c.vx) * g;
        c.vy += (uy * want - c.vy) * g;
        let n = ((c.vx.hypot(c.vy) * dt / 4.0).ceil() as usize).clamp(1, 12);
        let (x0, y0) = (c.x, c.y);
        for _ in 0..n {
            let (mut nx, mut ny) = (c.x + c.vx * dt / n as f32, c.y + c.vy * dt / n as f32);
            let mut near = Vec::new();
            self.rock_grid.query(nx, ny, 90.0, &mut near);
            for &j in &near {
                let rk = self.rocks[j as usize];
                let (min, d) = (rk.r + c.radius() * 0.6, dist(nx, ny, rk.x, rk.y));
                if d < min && d > 0.01 {
                    // (out of it, and a little along it, or it would stand against it for ever)
                    let (rx, ry) = ((nx - rk.x) / d, (ny - rk.y) / d);
                    let side = if rx * uy - ry * ux > 0.0 { 1.0 } else { -1.0 };
                    let slip = want * dt / n as f32 * 0.7 * side;
                    (nx, ny) = (rk.x + rx * min - ry * slip, rk.y + ry * min + rx * slip);
                }
            }
            (nx, ny) = self.walls_stop(c, nx, ny);
            if self.terrain.is_land(nx, ny) {
                (c.x, c.y) = (nx, ny);
            } else {
                let (dx, dy) = (nx - c.x, ny - c.y);
                if let Some(p) = [0.6f32, -0.6, 1.2, -1.2, 1.5, -1.5].iter().map(|a| (c.x + dx * a.cos() - dy * a.sin(), c.y + dx * a.sin() + dy * a.cos())).find(|p| self.terrain.is_land(p.0, p.1) && !self.wall_between(c.x, c.y, p.0, p.1)) {
                    (c.x, c.y) = p;
                }
            }
        }
        (c.x, c.y) = (c.x.clamp(10.0, WORLD_W - 10.0), c.y.clamp(10.0, WORLD_H - 10.0));
        let went = dist(x0, y0, c.x, c.y);
        c.speed_now = if dt > 0.0 { went / dt } else { 0.0 };
        c.depth = self.terrain.depth_at(c.x, c.y);
        c.travelled += went;
        c.walk_phase += went / (c.radius() * 0.9).max(3.0);
        if leap.is_some() {
            // (it keeps its plates to him)
        } else if let Some(w) = word_of(k).filter(|_| fight::stalk::backs(k)) {
            // (it gives ground with its face to him)
            c.heading += turn_between((w.1 - c.y).atan2(w.0 - c.x), c.heading).clamp(-9.0 * dt, 9.0 * dt);
        } else if c.speed_now > 4.0 && k.arms.beam.is_none() {
            let off = turn_between(c.vy.atan2(c.vx), c.heading);
            c.heading += off.clamp(-7.0 * dt, 7.0 * dt);
        } else if let Some(w) = word_of(k).filter(|w| fight::stalk::on() && k.plan == Plan::Fight && !k.sees && k.arms.beam.is_none() && self.time - w.2 < 6.0) {
            // (in a fight it turns to where it last heard or saw him: it stood with its back to him, 20 from him, while he shot it)
            c.heading += turn_between((w.1 - c.y).atan2(w.0 - c.x), c.heading).clamp(-7.0 * dt, 7.0 * dt);
        } else if k.pause > 0.0 && k.arms.beam.is_none() {
            // (standing, it turns to what it wonders at, or to where he should come from; else it looks about)
            let to = k.wits.odd.map(|o| (o.0, o.1)).or(k.wits.waits.then_some(k.wits.from));
            c.heading += match to {
                Some(p) => turn_between((p.1 - c.y).atan2(p.0 - c.x), c.heading).clamp(-2.4 * dt, 2.4 * dt),
                None => (self.time * 1.3 + c.id as f32).sin() * 0.7 * dt,
            };
        }
        // held up by something: a step aside, and a new way
        if want > 12.0 && c.speed_now < want * 0.2 {
            k.stuck += dt;
        } else {
            k.stuck = (k.stuck - dt * 2.0).max(0.0);
        }
        if k.stuck > 1.2 {
            h.tally.stuck += 1;
            k.stuck = 0.0;
            k.way_t = 0.0;
            let a = h.rng.range(0.0, std::f32::consts::TAU);
            let r = h.rng.range(30.0, 90.0);
            k.aside = Some((c.x + a.cos() * r, c.y + a.sin() * r));
            k.arms.aside_t = 0.9;
        }
        k.arms.aside_t -= dt;
        if k.arms.aside_t <= 0.0 {
            k.aside = None;
        }
    }

    /// One of them and all it carries, set out before him for a picture: `hunter` (charging its rifle), `hunter-night` (a flare),
    /// `hunter-peace` (the blue laser), `hunter-gear` (a trail cam, a trap, a grenade, his footprints), `hunter-door` (coming in at a narrow one), `hunter-thunder` (its thunderblast), `hunter-sneak`, `hunter-found`
    /// and `hunter-far` (the sign over it and what it sees).
    /// One of them roars out of his sight, for a picture.
    pub fn stage_roar(&mut self) {
        self.land_killers();
        let a = std::env::var("ISLA_WAY").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(-70.0).to_radians();
        let (Some(s), Some(&id)) = (self.spy.as_ref().map(|s| (s.x, s.y)), self.killer_ids.first()) else { return };
        let i = self.index[&id];
        (self.creatures[i].x, self.creatures[i].y) = (s.0 + a.cos() * 2500.0, s.1 + a.sin() * 2500.0);
        if let Some(k) = self.hunt.as_mut().and_then(|h| h.killers.first_mut()) {
            k.arms.roar = Some(fight::Roar { n: 1, take: 0, left: fight::ROARS[0] - 1.0 });
        }
    }

    /// One of them dies, for a picture.
    pub fn stage_fall(&mut self) {
        if let Some(h) = self.hunt.as_mut() {
            (h.warning, h.fell) = (None, Some(h.killers.len().saturating_sub(1)));
        }
    }

    /// He has taken a second shard and one screams over his radio, for a picture.
    pub fn stage_scream(&mut self) {
        if let (Some(h), Some(s)) = (self.hunt.as_mut(), self.spy.as_mut()) {
            h.scream = true;
            let room = s.secured[0];
            s.secured.push(room);
        }
    }

    pub fn stage_hunt(&mut self, what: &str) {
        let Some(s) = self.spy.as_ref().map(|s| (s.id, s.x, s.y)) else { return };
        self.killers_wanted = self.killers_wanted.max(1);
        self.begin_hunt();
        self.land_killers();
        if self.killer_ids.is_empty() {
            return;
        }
        // (`hunter-far`: half noticed from past the edge of the screen)
        let far = what == "hunter-far";
        // open ground
        let mut rng = Rng::new(8);
        let clear = |w: &World, x: f32, y: f32| (0..12).all(|k| { let a = k as f32 * 0.5236; [70.0, 150.0].iter().all(|r| { let p = (x + a.cos() * r, y + a.sin() * r); w.terrain.is_land(p.0, p.1) && w.takes_prints(p.0, p.1) > 0.0 && w.line_of_sight(x, y, p.0, p.1) }) });
        let at = (0..60000).map(|_| (rng.range(1500.0, WORLD_W - 1500.0), rng.range(1500.0, WORLD_H - 1500.0))).find(|p| self.terrain.is_land(p.0, p.1) && self.takes_prints(p.0, p.1) > 0.0 && !self.view_blocked(p.0, p.1, p.0 + 150.0, p.1 - 35.0, 10.0) && clear(self, p.0, p.1) && (!far || self.line_of_sight(p.0 - 40.0, p.1 - 480.0, p.0, p.1) && !self.view_blocked(p.0 - 40.0, p.1 - 480.0, p.0, p.1, 6.0))).unwrap_or((s.1, s.2));
        let i0 = self.index[&s.0];
        (self.creatures[i0].x, self.creatures[i0].y) = at;
        let j = self.index[&self.killer_ids[0]];
        (self.creatures[j].x, self.creatures[j].y) = if far { (at.0 - 40.0, at.1 - 480.0) } else { (at.0 + 150.0, at.1 - 35.0) };
        self.creatures[j].heading = if far { 1.5 } else { std::f32::consts::PI - 0.23 };
        if let Some(s) = self.spy.as_mut() {
            (s.x, s.y, s.aim) = (at.0, at.1, -0.2);
            s.aware = true;
        }
        if what == "hunter-door" {
            let nav = self.nav.clone().unwrap();
            let door = nav.ruins.buildings.iter().enumerate().find_map(|(b, h)| h.openings.iter().enumerate().find(|(_, o)| o.b.is_none() && (o.open || o.breach) && o.width < 21.0 && h.rooms[o.a].w().min(h.rooms[o.a].h()) > 60.0).map(|(i, _)| (b, i)));
            if let Some((b, i)) = door {
                let (h, o) = (&nav.ruins.buildings[b], &nav.ruins.buildings[b].openings[i]);
                let (d, m) = (h.to_world(o.x, o.y), h.to_world(h.rooms[o.a].mid().0, h.rooms[o.a].mid().1));
                let a = (m.1 - d.1).atan2(m.0 - d.0);
                (self.creatures[j].x, self.creatures[j].y, self.creatures[j].heading) = (d.0, d.1, a);
                (self.creatures[i0].x, self.creatures[i0].y) = (m.0 + a.cos() * 10.0, m.1 + a.sin() * 10.0);
                if let Some(s) = self.spy.as_mut() {
                    (s.x, s.y, s.aim) = (m.0 + a.cos() * 10.0, m.1 + a.sin() * 10.0, a + std::f32::consts::PI);
                }
                self.rebuild_index();
                return;
            }
        }
        let ids = [s.0, self.killer_ids[0]];
        self.creatures.retain(|c| ids.contains(&c.id) || self.killer_ids.contains(&c.id) || dist(c.x, c.y, at.0, at.1) > 500.0);
        let mut friend = 0;
        if what == "hunter-peace" {
            let mut d = self.new_creature(DEINO, at.0 + 60.0, at.1 + 110.0, 1.0, true, false);
            d.age = d.def().growth_s() * 1.3;
            d.heading = -1.0;
            friend = d.id;
            self.creatures.push(d);
        }
        if what == "hunter-thunder" {
            let mut d = self.new_creature(CARN, at.0 + 60.0, at.1 + 130.0, 1.0, true, false);
            d.age = d.def().growth_s() * 1.3;
            d.heading = -0.8;
            friend = d.id;
            self.creatures.push(d);
        }
        self.rebuild_index();
        let now = self.time;
        let Some(h) = self.hunt.as_mut() else { return };
        let k = &mut h.killers[0];
        k.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: -0.2, at: now, open: false, weak: false });
        k.plan = Plan::Fight;
        k.notice = 1.0;
        match what {
            // (two bodies near it: one of its killing, and one that isn't)
            "hunter-kills" => {
                k.plan = Plan::Search;
                (k.seen, k.notice) = (None, 0.0);
                h.lit.extend([(at.0 + 150.0, at.1 + 70.0), (at.0 + 60.0, at.1 + 150.0)]);
                for (x, y, sp) in [(150.0, 70.0, DRYO), (-40.0, 120.0, DRYO), (60.0, 150.0, CARN)] {
                    self.carcasses.push(Carcass { x: at.0 + x, y: at.1 + y, meat: 60.0, max: 60.0, sp, age: 5.0, heading: 0.6, scale: 1.0, charred: false });
                }
            }
            "hunter" | "hunter-night" => k.arms.beam = Some(Beam { t: 0.1, at: None, a: std::f32::consts::PI - 0.23, feint: false }),
            // (half noticed as he creeps by, and one that has found him)
            "hunter-sneak" | "hunter-found" | "hunter-far" => {
                let sure = what == "hunter-found";
                k.plan = if sure { Plan::Fight } else { Plan::Search };
                (k.seen, k.notice, k.sees) = (if sure { k.seen } else { None }, if sure { 1.0 } else { 0.62 }, sure);
                k.wits.gaze = if far { 1.5 } else { std::f32::consts::PI - 0.23 + if sure { 0.0 } else { 0.75 } };
                k.wits.odd = (!sure).then_some((at.0, at.1 - 90.0, now, true));
                (k.pause, k.owed, k.arms.shoot_t, k.arms.bite_t) = (5.0, 0.0, 9.0, 9.0);
                if let Some(s) = self.spy.as_mut().filter(|_| !far) {
                    s.stance = Stance::Crouched;
                }
            }
            "hunter-peace" => h.show.lasers.push((ids[1], friend, 0.2)),
            // (its thunderblast as it flees, ISLA_SECS seconds into it)
            "hunter-thunder" => {
                let age = std::env::var("ISLA_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(0.2);
                k.plan = Plan::Break;
                (k.lull, k.arms.truce, k.arms.traps) = (now + 9.0, 9.0, 0);
                k.goal = (at.0 + 700.0, at.1 - 160.0);
                h.show.thunder.push((at.0 + 150.0, at.1 - 35.0, age));
                if let Some(s) = self.spy.as_mut() {
                    s.stunned = fight::THUNDER_STUNS;
                }
                self.stunned.push((friend, fight::THUNDER_STUNS));
            }
            _ => {
                h.show.nades.push(Nade::at((at.0 + 150.0, at.1 - 35.0), (at.0 + 90.0, at.1 + 95.0), 1.2));
                h.show.traps.push(Trap { x: at.0 + 65.0, y: at.1 - 90.0, t: 3.0 });
                h.cams.push(TrailCam::new(at.0 + 185.0, at.1 + 60.0, 2.6, ids[1]));
                h.cams.push(TrailCam { arrows: 1, ..TrailCam::new(at.0 + 120.0, at.1 + 80.0, 1.2, ids[1]) });
                h.cams.push(TrailCam { off: true, alert: -1.0, ..TrailCam::new(at.0 + 60.0, at.1 + 80.0, 0.4, ids[1]) });
                k.arms.shoot_t = 9.0;
                for n in 0..7 {
                    h.prints.push(Print { n: n + 1, x: at.0 + 45.0 * n as f32, y: at.1 + 14.0 * (n as f32 * 1.1).sin(), t: now, age: 30.0 * (7 - n) as f32, life: PRINT_GRASS, a: 0.1, blood: n == 6 });
                }
            }
        }
        if what == "hunter-night" {
            h.show.flares.push(Flare { x: at.0 + 40.0, y: at.1 + 20.0, t: 1.0 });
        }
    }

    /// For a picture: the raptors in a row on open ground, full grown, then him, then a hunter killer of each of Jon's four sets, all
    /// facing up. Where the middle of the row is.
    pub fn stage_lineup(&mut self, spot: u64) -> Option<(f32, f32)> {
        let mut rng = Rng::new(spot);
        let gap = 46.0;
        let clear = |w: &World, x: f32, y: f32| (-6..=6).all(|i| (-1..=1).all(|j| {
            let p = (x + i as f32 * 45.0, y + j as f32 * 45.0);
            w.terrain.is_land(p.0, p.1) && w.takes_prints(p.0, p.1) > 0.0 && !w.indoors(p.0, p.1) && w.line_of_sight(x, y, p.0, p.1) && !w.rock_grid.any(p.0, p.1, 60.0, |i| dist(p.0, p.1, w.rocks[i].x, w.rocks[i].y) < w.rocks[i].r + 25.0)
        }));
        let at = (0..60000).map(|_| (rng.range(1500.0, WORLD_W - 1500.0), rng.range(1500.0, WORLD_H - 1500.0))).find(|p| clear(self, p.0, p.1))?;
        let him = self.spy.as_ref()?.id;
        self.killers_leave();
        self.creatures.retain(|c| c.id == him);
        self.carcasses.clear();
        let mut x = at.0 - gap * 3.5;
        for sp in [VELO, DEINO, UTAH] {
            let mut c = self.new_creature(sp, x, at.1, 1.0, true, false);
            (c.age, c.stats) = (c.def().growth_s() * 1.3, [5.0; 6]);
            self.creatures.push(c);
            x += gap;
        }
        if let Some(s) = self.spy.as_mut() {
            (s.x, s.y, s.aim) = (x, at.1, -std::f32::consts::FRAC_PI_2);
            s.kit.loot.clear();
        }
        (self.creatures[0].x, self.creatures[0].y) = (x, at.1);
        self.killers_wanted = HOW_MANY;
        self.land_killers();
        for _ in HOW_MANY..4 {
            let mut c = self.new_creature(DEINO, x, at.1, SIZE, true, false);
            (c.age, c.stats) = (c.def().growth_s() * 1.3, [10.0; 6]);
            self.killer_ids.push(c.id);
            self.creatures.push(c);
        }
        self.names.clear();
        self.trees.retain(|q| dist(q.x, q.y, at.0, at.1) > 420.0);
        for c in self.creatures.iter_mut() {
            c.heading = -std::f32::consts::FRAC_PI_2;
            c.state = State::Wandering;
            if self.killer_ids.contains(&c.id) {
                x += gap;
                (c.x, c.y) = (x, at.1);
            }
        }
        self.rebuild_index();
        Some(at)
    }

    // ---------------------------------------------------------------- his hands, and his shots, on a trail cam

    /// The trail cam within his reach.
    pub fn cam_at_hand(&self, s: &Spy) -> Option<usize> {
        self.hunt.as_ref()?.cams.iter().position(|q| !q.off && dist(q.x, q.y, s.x, s.y) < REACH && !self.wall_between(q.x, q.y, s.x, s.y))
    }

    pub(super) fn cam_done(&mut self, s: &mut Spy, i: usize) {
        let Some(h) = self.hunt.as_mut() else { return };
        let Some(q) = h.cams.get_mut(i).filter(|q| !q.off) else { return };
        q.off = true;
        let (x, y) = (q.x, q.y);
        h.tally.cams_off += 1;
        s.cue("cam_off", 0.7);
        s.note("Trail cam disabled. Its hunter will come to see why.");
        self.hunt_hears(x, y, 0.0, Sign::CamOff);
    }

    /// The trail cam that a shot from `c` in direction `a` strikes first within `range`, and how far off.
    pub(in crate::sim) fn cam_in_way(&self, c: &Creature, a: f32, range: f32) -> Option<(usize, f32)> {
        let (ux, uy) = (a.cos(), a.sin());
        let cams = self.hunt.as_ref()?.cams.iter().enumerate().filter(|(_, q)| !q.wrecked());
        cams.filter_map(|(i, q)| {
            let (dx, dy) = (q.x - c.x, q.y - c.y);
            let (along, off) = (dx * ux + dy * uy, (dx * uy - dy * ux).abs());
            let d = (along - (CAM_R * CAM_R - off * off).max(0.0).sqrt()).max(0.0);
            (along > 0.0 && off < CAM_R && d <= range).then_some((i, d))
        })
        .min_by(|p, q| p.1.total_cmp(&q.1))
    }

    /// The trail cam an arrow that comes down at (x, y) sticks in.
    pub(super) fn cam_at(&self, x: f32, y: f32) -> Option<usize> {
        self.hunt.as_ref()?.cams.iter().position(|q| !q.wrecked() && dist(q.x, q.y, x, y) < CAM_R + 2.0)
    }

    /// A shot of his strikes trail cam `i`: any bullet breaks it, and so does the second arrow*. Its owner learns no more than from one he
    /// has switched off: that it went dark. (A gun it hears by itself, as every other animal does; a bow it doesn't.)
    pub(super) fn cam_shot(&mut self, s: &mut Spy, i: usize, arrow: bool) {
        let Some(h) = self.hunt.as_mut() else { return };
        let Some(q) = h.cams.get_mut(i).filter(|q| !q.wrecked()) else { return };
        let (x, y) = (q.x, q.y);
        h.show.bolts.push((x - 7.0, y - 5.0, x + 7.0, y + 6.0, 0.0));
        if arrow {
            q.arrows += 1;
            if q.arrows < CAM_ARROWS {
                s.note("Your arrow is stuck in the trail cam. It still works: one more will break it.");
                return;
            }
        }
        let was_off = q.off;
        (q.off, q.alert) = (true, -1.0);
        s.cue_at("trap_zap", 0.6, x, y, 900.0);
        if was_off {
            s.note("Trail cam destroyed.");
            return;
        }
        h.tally.cams_off += 1;
        s.cue_at("cam_off", 0.7, x, y, 900.0);
        s.note("Trail cam destroyed. Its hunter will come to see why.");
        self.hunt_hears(x, y, 0.0, Sign::CamOff);
    }

    /// The nearest trail cam he can see and that still watches. (For the tips.)
    pub fn cam_seen(&self) -> Option<(f32, f32)> {
        let s = self.spy.as_ref()?;
        self.hunt.as_ref()?.cams.iter().filter(|q| !q.off && dist(q.x, q.y, s.x, s.y) < 420.0 && self.spy_sees(q.x, q.y, 5.0)).map(|q| (q.x, q.y)).next()
    }

    /// One in his sight is taking aim at him.
    pub fn killer_aims(&self) -> bool {
        self.hunt.as_ref().map_or(false, |h| h.killers.iter().any(|k| k.arms.beam.map_or(false, |b| b.at.is_none()) && self.get(k.id).map_or(false, |c| self.spy_sees(c.x, c.y, c.radius()))))
    }

    /// Whether one is making him out, and isn't sure yet.
    pub fn killer_wonders(&self) -> bool {
        self.hunt.as_ref().map_or(false, |h| h.killers.iter().any(|k| !k.sees && k.sign(self.time) > SHOWS && k.sign(self.time) < 1.0 && (self.arc_of(k).is_some() || self.get(k.id).map_or(false, |c| self.spy_sees(c.x, c.y, c.radius())))))
    }

    /// The hunter killers he can see now, or saw a moment ago.
    pub fn killer_seen(&self) -> Option<(u32, f32)> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none())?;
        self.killer_ids.iter().filter(|id| s.recalls(**id, self.time)).filter_map(|id| self.get(*id)).map(|c| (c.id, dist(c.x, c.y, s.x, s.y))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl Killer {
    pub(super) fn set_out(&mut self) {
        self.since = 0.0;
        self.pause = 0.0;
    }

    /// (its guesses move with it: they are the bulk of it)
    fn clone_out(&mut self) -> Killer {
        let guesses = std::mem::take(&mut self.guesses);
        let mut k = self.clone();
        k.guesses = guesses;
        k
    }
}
