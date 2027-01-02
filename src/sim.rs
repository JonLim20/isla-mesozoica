// The ecosystem: creatures with personal stats, hunger, thirst and health; herds and packs;
// predators that stalk downwind and hunt; personal space and tempers; nests with inheritance;
// overgrazing vegetation; seasons, weather, wind and river depth.

use serde::{Deserialize, Serialize};
use crate::history::History;
use crate::noise::Rng;
use crate::species::*;
use crate::terrain::*;
use std::collections::{HashMap, VecDeque};

#[path = "bonds.rs"]
pub mod bonds;
use bonds::{learn, learn_blow, Tie, Ties};
#[path = "temper.rs"]
pub mod temper;
use temper::{inherit_temper, random_temper, Lure, Temper, CUR, NRV, SOC};
#[path = "wary.rs"]
pub mod wary;
#[path = "grudge.rs"]
pub mod grudge;
#[path = "sleep.rs"]
pub mod sleep;
#[path = "indoors.rs"]
pub mod indoors;
#[path = "cries.rs"]
pub mod cries;
#[path = "carrion.rs"]
pub mod carrion;
use cries::{Cry, Heed};
#[path = "stories.rs"]
pub mod stories;
#[path = "lives.rs"]
pub mod lives;
#[path = "harm.rs"]
pub mod harm;
#[path = "wildfire.rs"]
pub mod wildfire;
use harm::By;
#[path = "indoors_test.rs"]
mod indoors_test;
#[path = "spy.rs"]
pub mod spy;
#[cfg(not(target_arch = "wasm32"))]
#[path = "spy_test.rs"]
mod spy_test;

pub const DT: f32 = 0.25; // original fast-forward step
/// A day of the island's clock (Jon, 22 Dec 2026): 20 minutes of daylight and 10 of night (it was 45 s).
pub const DAY_SECONDS: f32 = 1800.0;
/// The island's slow upkeep runs on this beat, which was the length of a day until 22 Dec 2026: memories fading,
/// carcasses rotting, small game and rain ponds coming and going. So all of those keep their pace in real time.
pub const BEAT: f32 = 45.0;
pub const STEPS_PER_CHUNK: usize = 75; // original fast-forward chunk
pub const CARCASS_BEATS: f32 = 3.0; // a carcass lasts at most this many beats (2 min 15 s)
/// A season lasts 10 minutes (8 hours of the clock), so the year's four take a day and a third. Tried at a whole
/// day and at half a day, the season when nothing breeds was so long a part of a life that every kind boomed and
/// crashed together.
pub const SEASON_SECS: f32 = 600.0;
/// Plants grow at this share of their daytime pace in full night.
pub const NIGHT_GROWTH: f32 = 0.4;
/// Uphill: speed divided by (1 + UPHILL_SLOW * grade). Requested by the person.
pub const UPHILL_SLOW: f32 = 3.0;
pub const DOWNHILL_BOOST: f32 = 0.6;
/// Uphill: movement hunger cost times (1 + UPHILL_HUNGER * grade). Requested by the person.
pub const UPHILL_HUNGER: f32 = 8.0;
pub const TRAIL_LEN: usize = 14;
/// Breeding cooldowns stretched with the longer lives (and doubled when lives were, 22 Dec 2026).
/// Original mateCooldown (L1931, L2003): mother 46 s, father 44 s, stretched.
pub const MOTHER_COOLDOWN: f32 = 92.0 * LIFE_SCALE;
pub const FATHER_COOLDOWN: f32 = 88.0 * LIFE_SCALE;
/// How much a sneaking hunter shrinks the distance at which prey notices it: Agility 1 x0.52,
/// 5 x0.38, 10 x0.2; holding stock-still x0.75 on top; a big body is harder to hide (T. rex x1.25,
/// Velociraptor x0.86).
pub fn sneak_conceal(c: &Creature) -> f32 {
    let mut k = 0.56 - 0.036 * c.stat(AGI);
    if c.speed_now < 4.0 {
        k *= 0.75;
    }
    k * (c.radius() / 10.0).clamp(0.6, 2.4).powf(0.3)
}

/// Extra speed of the charge out of a sneak, on top of the pursuit burst: Agility 1 x1.215, 5 x1.275,
/// 10 x1.35.
pub fn burst_mult(c: &Creature) -> f32 {
    1.2 + 0.015 * c.stat(AGI)
}

/// (Jon, 27 Dec 2026) A Deinosuchus in the water lunges: it breaks into its charge from this much further off than it
/// can bite, is at full speed at once, and swims this many times faster than a hunter's pursuit burst.
pub const WATER_LUNGE: f32 = 60.0;
const WATER_LUNGE_BURST: f32 = 1.9;

/// How long that burst lasts: Agility 1 1.4 s, 5 1.8 s, 10 2.3 s.
pub fn charge_secs(c: &Creature) -> f32 {
    1.3 + 0.1 * c.stat(AGI)
}

/// The tight-knit pack hunters (Deinonychus and Velociraptor), which keep close and hunt together.
pub fn close_pack(sp: usize) -> bool {
    matches!(sp, DEINO | VELO)
}

/// (wave 2) Grown animals that hunters treat as armoured: Ankylosaurus (armour and tail club), Brachiosaurus (sheer bulk) and
/// Triceratops (horns and frill).
pub fn armoured(c: &Creature) -> bool {
    (c.sp == ANKY && c.growth() > 0.68) || (c.sp == BRACH && c.growth() > 0.8) || (c.sp == TRIC && c.growth() > 0.7)
        // (wave 3) a grown Stegosaurus: the spiked tail it swings at anything that comes at it
        || (c.sp == STEG && c.growth() > 0.7)
}

/// (wave 2) Hunters that live in the water and take what comes to it: Baryonyx and Deinosuchus. They
/// swim with little loss of speed, rest lying in wait in the water and keep to the rivers and lakes.
pub fn aquatic(sp: usize) -> bool {
    matches!(sp, BARY | DSUC)
}

/// (Jon, 25 Dec 2026) How much of the distance at which other kinds notice a Deinosuchus is left while it is in the water.
pub const SUNK_NOTICE: f32 = 0.1;
/// Water this deep (0-1) hides all of it from the player: anything but the very edge.
const SUNK_DEPTH: f32 = 0.04;

/// (wave 2) The animals that live on ground plants and count as grazing mouths in the breeding checks:
/// plant-eaters (not Brachiosaurus, which browse trees) and Struthiomimus, a flock-living omnivore that
/// lives mostly on plants and seeds. Struthiomimus also faces the grazers' breeding check, not the
/// solitary omnivores' (Oviraptor, Troodon).
pub fn grazing_mouth(sp: usize) -> bool {
    (SPECIES[sp].diet == Diet::Herb && sp != BRACH) || sp == STRU
}

/// How near its reach of the quarry a pack-mate has to be to count as attacking it too.
const PACK_ON_R: f32 = 40.0;

/// How much harder a raptor bites big quarry with `mates` pack-mates at it too: while they hold on it can't swing round, so each
/// can bite deep. 50% a pack-mate, up to 150%.
pub fn pack_bite(mates: usize) -> f32 {
    1.0 + 0.5 * mates.min(3) as f32
}

/// The size over which a herd or pack splits in two.
pub fn group_cap(sp: usize) -> usize {
    match sp {
        BRACH => 5,
        PARA => 9,
        DRYO => 11, // (a little bigger: safety in numbers - was 10)
        DEINO => 7, // bigger packs (the original split at 6; 9 starved them)
        UTAH => 4, // looser bands than Deinonychus packs
        VELO => 8, // the most tightly knit packs hold together largest
        PSIT => 8,
        TRIC => 8,
        PROTO => 10,
        STRU => 10,
        // (wave 3) small herds of Stegosaurus; small bands of Pachycephalosaurus
        STEG => 6,
        PACH => 7,
        _ => usize::MAX,
    }
}

/// The small herd plant-eaters - Dryosaurus drifts and Psittacosaurus troops - whose safety lies in
/// keeping together: the young keep to the middle, the group paces itself to its stragglers, a lone
/// straggler makes for its nearest group-mate, and a drift wheels away from a hunter as one.
pub fn small_herd(sp: usize) -> bool {
    // (wave 2: Protoceratops herds and Struthiomimus flocks too)
    // (wave 3: and Pachycephalosaurus bands)
    matches!(sp, DRYO | PSIT | PROTO | STRU | PACH)
}

/// Longer rests between clutches for some species (Baryonyx breed less often, at the person's request).
/// (wave 2) A grown Triceratops, a slow-living giant, rests 1.8x as long between clutches; a
/// Struthiomimus, which raises its brood on the run across the open plains, 2.5x.
pub fn breed_cd_mult(sp: usize) -> f32 {
    match sp {
        BARY => 2.0,
        TRIC => 1.8,
        STRU => 2.5,
        // (wave 3) another slow-living giant
        STEG => 2.0,
        _ => 1.0,
    }
}
/// (wave 1) Recolonisation from the sea: when a species has no breeding pair, newcomers wash ashore along
/// one stretch of beach, alternating sexes, until RECOL_PAIRS breeding pairs of the newcomers are present
/// (survivors already on the island don't count). One arrival every RECOL_GAP seconds or so.
pub const RECOL_PAIRS: usize = 5;
/// (Jon's rule) The daily chance that a herd plant-eater of Aggression 10 breaks away from its herd with a
/// few followers (see World::aggressive_fission; Aggression 7+ only, scaled by ((Aggression - 6) / 4)^2).
pub const FISSION_DAY: f32 = 0.5;
/// A panicking runner (panic over 60) stumbles with a chance a second of (panic - 60) / 40 x this
/// (0.35, lowered slightly from 0.45 at Jon's request on 21 Dec 2026).
/// (Jon, 21 Dec 2026) An animal standing its ground backs away at this share of its top speed during its
/// backing-off spells (see backing_off).
pub const BACK_AWAY_FRAC: f32 = 0.18;
/// Whether an animal standing its ground is in one of its occasional spells of backing away: each animal
/// keeps its own 7-second clock, and in about one spell in three it gives ground for the first 2 s.
pub fn backing_off(id: u32, time: f32) -> bool {
    let t = time + (id % 1000) as f32 * 0.731;
    let spell = (t / 7.0).floor() as u32;
    let roll = spell.wrapping_mul(2_654_435_761) ^ id.wrapping_mul(40_503);
    (roll >> 7) % 3 == 0 && t.rem_euclid(7.0) < 2.0
}
/// (Jon, 21 Dec 2026) how far apart grown Deinosuchus keep outside mating
pub const DSUC_APART: f32 = 1200.0;
pub const STUMBLE_RATE: f32 = 0.35;
pub const RECOL_GAP: (f32, f32) = (8.0, 16.0);
/// How fast a hungry adult hunter living on small game and scraps refills, as a multiple of its resting
/// hunger burn (it only gets back up to 40, short of what it needs to breed).
pub const SUBSIST_GAIN: f32 = 2.5;
/// Hunters breed only while the island has at least this many huntable animals per hunter (was 1.5;
/// Velociraptor, living on the small game the big hunters leave, 1.3).
pub const PREY_PER_HUNTER: f32 = 2.9;
pub const PREY_PER_HUNTER_VELO: f32 = 2.7;
/// How appetite falls with size for bodies under radius 14: (radius / 14)^this. The giants' 1.5 for all doubled the
/// island to about 2,000 animals in 100 days, with four times the raptors; 0.6 added a third.
pub const APPETITE_SMALL: f32 = 0.3;
/// Plant-eaters browse efficiently: they crop this many times faster than before, and get this much more
/// out of every mouthful (round 26).
pub const HERB_BITE: f32 = 2.0;
pub const HERB_GAIN: f32 = 1.5;
/// A hungry plant-eater with no proper meal in sight smells out food this many times its sight away.
pub const HERB_SEARCH: f32 = 2.5;
/// Below hunger 40 a plant-eater crops rough forage (coarse grass, twigs, fallen leaves) wherever it goes,
/// refilling at this multiple of its resting hunger burn, and always at least 1.25x what it is burning
/// right then - enough to live on, never enough to breed on (that needs 52+). Not while fleeing or
/// fighting, nor when it is blind or crippled (it can't find or reach any).
pub const HERB_SUBSIST: f32 = 3.0;
/// Ground food per grazing mouth over its home range below which a plant eater stops breeding (was
/// island-wide until wave 1, at 540 / 600).
pub const HERB_FOOD: f32 = 430.0;
pub const HERB_FOOD_PSIT: f32 = 540.0;
/// Dryosaurus and Parasaurolophus lay extra eggs only above this much food per mouth in the mother's
/// home range, certainly at twice it (was 600 island-wide).
pub const CLUTCH_PLENTY: f32 = 480.0;
/// Baryonyx breed only while the fish of their home range come to at least this much per Baryonyx.
pub const FISH_PER_BARY: f32 = 180.0;
/// Tree foliage per Brachiosaurus over its home range below which a pod stops breeding.
pub const FOLIAGE_PER_BRACH: f32 = 480.0;
/// Plant food per mouth (plant-eaters and omnivores) over its home range below which an omnivore stops
/// breeding. Lower than a grazer's bar: an omnivore also lives on eggs, carrion, shellfish and small game.
pub const OMNI_FOOD: f32 = 250.0;
/// (wave 1) The home range over which an animal judges food and rivals when it comes to breeding: what it
/// meets on its rounds, instead of island-wide totals no animal could know. The bars above were the
/// island-wide ones (540 / 600 food per mouth, 2.2 prey per hunter, 300 fish per Baryonyx, 1200 foliage
/// per Brachiosaurus, 480 for omnivores), rescaled by what animals measured on a test island actually
/// sense of their own range compared with the island figure (herds crowd their meadows, x0.8; pods their
/// forest, x0.4; Baryonyx their rivers, x0.6; hunters keep to where prey is, x1.3).
pub const HOME_RANGE_HERB: f32 = 2000.0;
pub const HOME_RANGE_BRACH: f32 = 2600.0;
pub const HOME_RANGE_CARN: f32 = 3200.0;
pub const ELDER_FRAC: f32 = 0.75;
/// Plant kinds below FISH are ground plants (P_JUNGLE .. P_FRUIT in species.rs); these two are animal
/// food (original 'fish' and 'crab').
pub const FISH: u8 = 10;
/// Ground-plant regrowth per second (x season x weather x vigour). No population caps exist, so this
/// sets how many plant-eaters the island can feed.
pub const PLANT_REGROW: f32 = 0.06;
/// Plants grow in turns: each is seen to once in this many steps.
const GROW_TURNS: usize = 4;
pub const CRAB: u8 = 11;

// ------------------------------------------------------------------ stats
pub const HARD: usize = 0;
pub const STR: usize = 1;
pub const AGI: usize = 2;
pub const INT: usize = 3;
pub const AGG: usize = 4;
pub const ALE: usize = 5;
pub const STAT_NAMES: [&str; 6] = ["Hardiness", "Strength", "Agility", "Intelligence", "Aggression", "Alertness"];

pub fn normal(rng: &mut Rng, mean: f32, sd: f32) -> f32 {
    let u1 = rng.f().max(1e-6);
    let u2 = rng.f();
    mean + sd * (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
}

fn random_stat(rng: &mut Rng) -> f32 {
    normal(rng, 5.5, 1.7).round().clamp(1.0, 10.0)
}

pub fn random_stats(rng: &mut Rng) -> [f32; 6] {
    let mut s = [0.0; 6];
    for v in s.iter_mut() {
        *v = random_stat(rng);
    }
    s
}

/// What each species is born better at than 5.5: added to every fresh roll of a stat, for the first animals, newcomers
/// and the stats a hatchling doesn't inherit alike, so that a species keeps its character down the generations.
pub fn species_bonus(sp: usize) -> [f32; 6] {
    match sp {
        // clever little omnivores
        OVI => [0.0, 0.0, 2.0, 2.0, 0.0, 2.0],
        TROO => [0.0, 0.0, 1.0, 3.0, 0.0, 2.0],
        // nimble, sharp-eyed pack hunters; watchful little browsers
        VELO => [0.0, 0.0, 2.0, 1.0, 0.0, 1.0],
        PSIT => [0.0, 0.0, 0.0, 0.0, 0.0, 2.0],
        // (wave 2) the swift, keen-eyed runner; the stubborn little Protoceratops; the patient giant
        STRU => [0.0, 0.0, 2.0, 0.0, 0.0, 2.0],
        PROTO => [1.0, 0.0, 0.0, 0.0, 2.0, 0.0],
        DSUC => [1.0, 1.0, 0.0, 1.0, 0.0, 0.0],
        // (wave 3) the sturdy Stegosaurus; the hardy, quick, watchful Pachycephalosaurus; the strong,
        // fleet Carnotaurus
        STEG => [1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        PACH => [1.0, 0.0, 1.0, 0.0, 0.0, 1.0],
        CARN => [0.0, 1.0, 2.0, 0.0, 0.0, 0.0],
        _ => [0.0; 6],
    }
}

/// (Jon, 28 Dec 2026) The chance that a hatchling is gifted: one of its six stats, whichever, is 8, 9 or 10 (60%, 30% and
/// 10% of the time) unless it was already higher. The same for every species. Gifts are passed on like any other stat.
pub const GIFTED: f32 = 1.0 / 3.0;

/// Each stat: 65% inherited (one parent, or their average) with a small mutation, else a fresh roll for the species.
/// Then one may be a gift (`GIFTED`).
pub fn inherit_stats(rng: &mut Rng, sp: usize, m: &[f32; 6], f: &[f32; 6]) -> [f32; 6] {
    let bonus = species_bonus(sp);
    let mut s = [0.0; 6];
    for k in 0..6 {
        s[k] = if rng.chance(0.65) {
            let base = match rng.below(4) {
                0 | 1 => m[k],
                2 => f[k],
                _ => (m[k] + f[k]) * 0.5,
            };
            (base + normal(rng, 0.0, 0.7)).round().clamp(1.0, 10.0)
        } else {
            (random_stat(rng) + bonus[k]).min(10.0)
        };
    }
    if rng.chance(GIFTED) {
        let k = rng.below(6) as usize;
        let r = rng.f();
        s[k] = s[k].max(if r < 0.6 { 8.0 } else if r < 0.9 { 9.0 } else { 10.0 });
    }
    s
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Look {
    pub hue: f32,
    pub light: f32,
    pub pattern: u8,
    pub tail: f32,
    pub head: f32,
    pub neck: f32,
    pub crest: f32,
    pub spikes: u8,
}

impl Look {
    pub fn random(rng: &mut Rng) -> Look {
        Look {
            hue: normal(rng, 0.0, 0.05).clamp(-0.12, 0.12),
            light: normal(rng, 1.0, 0.08).clamp(0.78, 1.22),
            pattern: rng.below(4) as u8,
            tail: rng.range(0.85, 1.2),
            head: rng.range(0.85, 1.18),
            neck: rng.range(0.85, 1.2),
            crest: rng.range(0.7, 1.4),
            spikes: rng.below(3) as u8,
        }
    }
    pub fn inherit(rng: &mut Rng, a: &Look, b: &Look) -> Look {
        let r = Look::random(rng);
        let pick = |rng: &mut Rng, x: f32, y: f32, z: f32| if rng.chance(0.7) { if rng.chance(0.5) { x } else { y } } else { z };
        Look {
            hue: pick(rng, a.hue, b.hue, r.hue),
            light: pick(rng, a.light, b.light, r.light),
            pattern: if rng.chance(0.7) { if rng.chance(0.5) { a.pattern } else { b.pattern } } else { r.pattern },
            tail: pick(rng, a.tail, b.tail, r.tail),
            head: pick(rng, a.head, b.head, r.head),
            neck: pick(rng, a.neck, b.neck, r.neck),
            crest: pick(rng, a.crest, b.crest, r.crest),
            spikes: if rng.chance(0.7) { a.spikes.max(b.spikes) } else { r.spikes },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Weather {
    Mild,
    Monsoon,
    Dry,
}
impl Weather {
    pub fn name(self) -> &'static str {
        match self {
            Weather::Mild => "Mild",
            Weather::Monsoon => "Monsoon",
            Weather::Dry => "Dry",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum State {
    Wandering,
    CalmGrazing,
    Migrating,
    Foraging,
    Grazing,
    SeekingWater,
    Drinking,
    Hunting,
    Stalking,
    Feeding,
    Fishing,
    Fleeing,
    Wary,
    Defending,
    Mobbing,
    SeekingMate,
    Courting,
    GuardingNest,
    Resting,
    TrackingHerd,
    Irate,
    RaidingNest,
    LyingInWait,
    Sleeping,
    /// Walking to the place it has picked to sleep in.
    SeekingShelter,
    /// Woken in the night, and looking round before it settles again.
    Roused,
    Sentry,
    SnappingInsects,
    TrackingBlood,
    Searching,
    Duelling,
    Freezing,
    /// Creeping up on unaware prey, low and slow: far harder to notice (Agility), until it breaks
    /// cover and charges with a burst of speed (when, Intelligence judges).
    Sneaking,
    /// Turned on an animal that hurt it (`irate_at`), and fighting it to the death (see `provoke`).
    Vendetta,
    /// (wave 1) A lone hunter making for cover by a drinking place, to lie in wait there.
    Ambushing,
    /// (wave 1) Working a small-game colony: creeping up, then pouncing on what bursts out.
    HuntingSmallGame,
    /// In a room its hunter is too big to get into, waiting for it to go (indoors.rs).
    HoldingOut,
    /// Under a roof, or on its way to one, until the rain stops.
    Sheltering,
    /// Its quarry is in a room it can't get into: it roars and circles the place (indoors.rs).
    Besieging,
    /// A hungry hunter going to see what is crying out (cries.rs).
    Investigating,
    /// A mother running to her young one's cry.
    Answering,
    /// Looking a neighbour over, and threatening it (wary.rs).
    Eyeing,
    Warning,
    /// On the trail of an old enemy (grudge.rs).
    Avenging,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            State::Wandering => "Wandering",
            State::CalmGrazing => "Calm Grazing",
            State::Migrating => "Migrating",
            State::Foraging => "Foraging",
            State::Grazing => "Grazing",
            State::SeekingWater => "Seeking Water",
            State::Drinking => "Drinking",
            State::Hunting => "Hunting",
            State::Stalking => "Stalking",
            State::Feeding => "Feeding",
            State::Fishing => "Fishing",
            State::Fleeing => "Fleeing",
            State::Wary => "Keeping its distance",
            State::Mobbing => "Fighting off a predator",
            State::Defending => "Standing its ground",
            State::SeekingMate => "Seeking Mate",
            State::Courting => "Courting",
            State::GuardingNest => "Guarding Nest",
            State::Resting => "Resting",
            State::TrackingHerd => "Tracking Herd Scent",
            State::Irate => "Irate",
            State::RaidingNest => "Raiding Nest",
            State::Sneaking => "Sneaking",
            State::LyingInWait => "Lying in wait",
            State::Sleeping => "Sleeping",
            State::SeekingShelter => "Looking for shelter",
            State::Roused => "Woken, looking round",
            State::Sentry => "Standing sentry",
            State::SnappingInsects => "Snapping up small prey",
            State::TrackingBlood => "Following a blood trail",
            State::Searching => "Searching for lost prey",
            State::Duelling => "Fighting a rival",
            State::Freezing => "Frozen still in cover",
            State::Vendetta => "Fighting to the death",
            State::Ambushing => "Making for an ambush by water",
            State::HuntingSmallGame => "Hunting small game",
            State::HoldingOut => "Safe where its hunter can't follow",
            State::Sheltering => "Sheltering from the rain",
            State::Besieging => "Roaring at prey it can't reach",
            State::Investigating => "Following a cry",
            State::Answering => "Answering its young",
            State::Eyeing => "Eyeing a neighbour",
            State::Warning => "Warning a neighbour off",
            State::Avenging => "Following an old enemy",
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Creature {
    pub id: u32,
    pub sp: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub heading: f32,
    pub male: bool,
    pub age: f32,
    pub adult_scale: f32,
    pub born: bool,
    pub generation: u32,
    pub stats: [f32; 6],
    pub look: Look,
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub state: State,
    pub tx: f32,
    pub ty: f32,
    pub target_id: Option<u32>,
    pub group: Option<u32>,
    pub alive: bool,
    pub attack_cd: f32,
    pub breed_cd: f32,
    pub chase_t: f32,
    pub hunt_rest: f32,
    pub wander_t: f32,
    pub flee_t: f32,
    pub fx: f32,
    pub fy: f32,
    pub slot_x: f32,
    pub slot_y: f32,
    pub home_x: f32,
    pub home_y: f32,
    pub walk_phase: f32,
    pub grade: f32,
    pub effort: f32,
    pub depth: f32,
    pub speed_now: f32,
    pub nest: Option<u32>,
    pub irate: f32,
    pub irate_at: Option<u32>,
    pub lunge_t: f32,
    pub hurt_t: f32,
    pub vocal_cd: f32,
    pub court_t: f32,
    pub courted_t: f32,
    /// Bleeding from a Deinonychus bite (original bleedTimer 6.5 s, 2.4 HP/s).
    pub bleed_t: f32,
    /// How badly it is burnt, 0 to 1 (wildfire.rs).
    #[serde(skip)]
    pub burn: f32,
    /// What gave it each of its injuries (harm.rs; saved after the island, not here).
    #[serde(skip)]
    pub harm: harm::Harm,
    /// Fractured by an Ankylosaurus tail club (original fractureTimer 14 s, speed x0.62).
    pub fracture_t: f32,
    /// Out beyond its group's leash and making its way back (set on crossing the leash, cleared only once
    /// it is back within 60% of it), so a member on the edge doesn't flick between catching up and its own
    /// place many times a second.
    pub straggling: bool,
    /// A straggler of a drift or troop that has reached a group-mate: it keeps with the group from there
    /// and makes for a group-mate again only if it falls 250 behind one (was 150 both ways, which flicked).
    pub with_mate: bool,
    /// How long a stalker will still wait for alerted prey to settle.
    pub patience: f32,
    /// Fatigue 0-100 (original fatigue system, L1610-1617).
    pub fatigue: f32,
    /// What is left of this spell of sleep.
    pub sleep_t: f32,
    pub rest_t: f32,
    // ---- (Jon, 22 Dec 2026) sleep: see sleep.rs
    /// The need for sleep, 0-100: builds while awake, cleared only by sleep.
    pub sleep_need: f32,
    /// Where it beds down (or stands its watch), whether that is chosen, and how long it will still walk to it.
    pub bed: (f32, f32),
    pub has_bed: bool,
    pub bed_t: f32,
    /// Nights in a row it has slept undisturbed in its last bed, and how often it has woken this sleep.
    pub good_nights: u8,
    pub wakings: u8,
    /// Woken: seconds left of looking round before it settles again.
    pub rouse_t: f32,
    /// The share of its sight it is missing just now (darkness, overdue sleep).
    pub dim: f32,
    pub stealth: bool,
    /// Seconds left of the burst of speed from breaking a sneak into a charge.
    pub charge_t: f32,
    /// This hunt's misjudgment of how close it can creep before it is noticed (0 = spot on; the
    /// less intelligent, the further off either way: too close and it is spotted, too far and the
    /// charge falls short).
    pub judge_err: f32,
    pub washed: bool,
    /// (wave 1) The recolonisation it came ashore with (0: born here or one of the island's first animals).
    pub wave: u32,
    pub trail: [(f32, f32); TRAIL_LEN],
    pub trail_head: usize,
    pub trail_t: f32,
    pub travelled: f32,
    #[serde(skip)]
    pub cause: &'static str,
    // ---- hunting commitment, experience and memory
    /// The prey this hunter has already drawn blood on (it tries to finish the job).
    pub committed_to: Option<u32>,
    /// Kills by prey species: the kill list, and hunting experience against each species.
    pub kills_by: [u16; NSP],
    /// Hunters it has driven off (by mobbing them or standing its ground).
    pub drove_off: u16,
    /// Fights lost against each species; enough of them make a phobia.
    pub losses: [u8; NSP],
    /// Bit per species it has become afraid of.
    pub phobia: u32,
    /// Remembered places where it found food, water, fish or prey.
    pub spots: [Spot; 4],
    // ---- injuries
    pub wound_minor: f32,
    pub wound_serious: f32,
    /// Seconds until a broken leg is due to mend (0 = not broken).
    pub broken_leg: f32,
    /// A broken leg that set badly: a permanent limp.
    pub lame: bool,
    pub lost_limb: bool,
    pub eyes_lost: u8,
    /// Time until the next blood drop while bleeding.
    pub blood_t: f32,
    // ---- searching for prey it has lost sight of
    pub last_seen_x: f32,
    pub last_seen_y: f32,
    /// How much longer it will search where it last saw its prey.
    pub search_t: f32,
    /// Panic 0-100: rises while fleeing or fighting, drains when safe.
    pub panic: f32,
    /// Stumbling (seconds left): everything stops for a moment.
    pub stumble_t: f32,
    /// Health at the last update (wounds since then add panic).
    pub last_health: f32,
    // ---- (Jon, 22 Dec 2026) memory of individuals: see bonds.rs (saved after the island, not here)
    #[serde(skip)]
    pub ties: Ties,
    /// Seconds left of stopping to look before going down to drink, and until it may do so again.
    #[serde(skip)]
    pub pause_t: f32,
    #[serde(skip)]
    pub pause_cd: f32,
    // ---- (Jon, 22 Dec 2026) temperament: see temper.rs (saved after the island, not here)
    /// Curiosity, sociability, nerve (1-10).
    #[serde(skip)]
    pub temper: Temper,
    /// What it has gone to look at, where that is, and how long it has for the outing, for the look
    /// itself, and until the next.
    #[serde(skip)]
    pub lure: Lure,
    #[serde(skip)]
    pub curio: (f32, f32),
    #[serde(skip)]
    pub curio_t: f32,
    #[serde(skip)]
    pub curio_look: f32,
    #[serde(skip)]
    pub curio_cd: f32,
    // ---- (Jon, 23 Dec 2026) buildings: see indoors.rs
    /// Its favourite place to sleep, and how firmly it is attached to it (saved after the island, not here).
    #[serde(skip)]
    pub den: (f32, f32),
    #[serde(skip)]
    pub den_n: u8,
    /// The place indoors it is running to (negative: none), and how long before it thinks again.
    #[serde(skip)]
    pub hole: (f32, f32),
    #[serde(skip)]
    pub hole_t: f32,
    /// Wedged against boulders or walls: the way it goes to get free, and for how much longer.
    #[serde(skip)]
    pub side: f32,
    #[serde(skip)]
    pub side_t: f32,
    /// Outside the room its quarry has got into (see `besiege`).
    #[serde(skip)]
    pub siege: crate::indoors::Siege,
    /// How much longer it stays put after its hunter has gone.
    #[serde(skip)]
    pub hide_t: f32,
    /// Where it is sheltering from the rain (negative: nowhere), and its patience with getting there.
    #[serde(skip)]
    pub dry: (f32, f32),
    #[serde(skip)]
    pub dry_t: f32,
    // ---- (Jon, 24 Dec 2026) distress cries: see cries.rs
    /// How long before it can cry out again.
    #[serde(skip)]
    pub cry_cd: f32,
    /// How nervous a cry has left it (0-1, fading), and where the cry came from.
    #[serde(skip)]
    pub unease: f32,
    #[serde(skip)]
    pub unease_at: (f32, f32),
    /// The cry it is going to: why, whose it was, where, and for how much longer it will keep at it.
    #[serde(skip)]
    pub heed: Heed,
    #[serde(skip)]
    pub heed_id: u32,
    #[serde(skip)]
    pub heed_at: (f32, f32),
    #[serde(skip)]
    pub heed_t: f32,
    /// Among buildings: where it turned aside to for a hunter in its way, what it was making for, and how much longer it bears
    /// the hunter in mind with a wall between them.
    #[serde(skip)]
    pub skirt: (f32, f32),
    #[serde(skip)]
    pub skirt_for: (f32, f32),
    #[serde(skip)]
    pub skirt_t: f32,
    /// It has been to where it last saw its quarry, and is looking round about.
    #[serde(skip)]
    pub casting: bool,
    /// Where it is backing off to, and until when it keeps to that.
    #[serde(skip)]
    pub retreat: (f32, f32, f32),
    /// It has followed a blood trail to its end: until when it leaves blood alone.
    #[serde(skip)]
    pub trail_done: f32,
    /// What it makes of its neighbours, and the enemy it is after (wary.rs, grudge.rs).
    #[serde(skip)]
    pub mind: wary::Mind,
    #[serde(skip)]
    pub hound: grudge::Hound,
}

/// A rain pond (asked for by the person): a shallow pool that now and then fills in a hollow somewhere
/// on the island, away from other water, and dries up again over about 20 days. Animals drink from it,
/// and the plants round it grow faster while it holds water.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Pool {
    pub x: f32,
    pub y: f32,
    /// Radius when full.
    pub r: f32,
    /// Days since it filled (a dry spell ages it half as fast again), and the days it lasts.
    pub age: f32,
    pub life: f32,
    /// The island's clock when it filled.
    pub born: f32,
}
/// At most this many rain ponds at once (wave 1: more rain ponds, especially out on the plains; was 4).
pub const POOLS_MAX: usize = 8;
/// Chance a day that a new rain pond fills, by season (x1.6 in a monsoon, as the day turns).
pub fn pool_chance(s: Season) -> f32 {
    match s {
        // (wave 1: about twice as often as before - 0.32 / 0.26 / 0.18 / 0.02)
        Season::HighWet => 0.6,
        Season::EarlyRains => 0.5,
        Season::Bloom => 0.34,
        Season::DrySpell => 0.04,
    }
}
impl Pool {
    /// How full, 0-1: it fills over its first half day, holds, then shrinks over the last 40% of its life.
    pub fn level(&self) -> f32 {
        let fill = (self.age / 0.5).min(1.0);
        let dry = ((self.life - self.age) / (self.life * 0.4)).clamp(0.0, 1.0);
        fill.min(dry)
    }
    /// The water's edge: a third of full size when nearly dry.
    pub fn radius(&self) -> f32 {
        let l = self.level();
        if l <= 0.0 {
            0.0
        } else {
            self.r * (0.35 + 0.65 * l)
        }
    }
    /// Holds enough water to drink.
    pub fn wet(&self) -> bool {
        self.level() > 0.05
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.wet() && dist(x, y, self.x, self.y) < self.radius()
    }
    /// The nearest place to drink at its edge, from (x, y), and how far that is (0 when standing in it).
    pub fn drink_point(&self, x: f32, y: f32) -> Option<(f32, f32, f32)> {
        if !self.wet() {
            return None;
        }
        let d = dist(x, y, self.x, self.y);
        let edge = self.radius() * 0.85;
        if d <= edge {
            return Some((x, y, 0.0));
        }
        let (ux, uy) = ((x - self.x) / d, (y - self.y) / d);
        Some((self.x + ux * edge, self.y + uy * edge, d - edge))
    }
}

/// A drop of blood on the ground: fades over about a minute and a half; hunters can follow fresh ones.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct BloodDrop {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub size: f32,
}
pub const BLOOD_LIFE: f32 = 90.0;

/// A remembered place. kind: 0 meadow, 1 water, 2 fishing spot, 3 hunting ground, 4 place of danger, 5 small game.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub kind: u8,
    pub uses: u8,
}

pub const SPOT_NAMES: [&str; 6] = ["meadow", "watering place", "fishing spot", "hunting ground", "place of danger", "small-game spot"];
/// A place where it has caught small game (23 Dec 2026).
pub const VERMIN: u8 = 5;
/// A place where a plant-eater was attacked, or saw another animal attacked (round 27).
pub const DANGER: u8 = 4;
/// How far round a place of danger a plant-eater keeps away from when choosing where to eat: 400, plus
/// 10 per day of memory left (a place it has learned to fear well is given a wider berth), up to 700.
pub const DANGER_R: f32 = 400.0;
pub fn danger_r(uses: u8) -> f32 {
    DANGER_R + 10.0 * uses.min(30) as f32
}
/// Strength of the memory: days it lasts (one fades each day), and the most it can build to. (Stronger
/// since the memory pass: 6 / 3 / 15 before.)
pub const DANGER_ATTACKED: u8 = 10;
pub const DANGER_SEEN: u8 = 5;
/// Hearing its own herd's alarm call: the herd learns the place together.
pub const DANGER_HEARD: u8 = 2;
pub const DANGER_MAX: u8 = 30;
/// At most this many of the four memory slots hold places of danger; the rest stay for meadows and water.
pub const DANGER_SLOTS: usize = 2;
/// Below this hunger a plant-eater is desperate, and eats wherever the food is.
pub const DANGER_DESPERATE: f32 = 25.0;
// (Water from food is now per species: see species::food_water. It was a single PLANT_WATER of 0.25.)

/// Roll for injuries from a hit of `dmg` by an attacker of body radius `attacker_r`. Every hit leaves a
/// wound (serious when it takes 18%+ of max health, or by chance). Heavier attackers break legs far
/// more often; eyes and limbs are rarely lost. Returns a description of anything lasting. `by` is what did it,
/// and only written down (harm.rs).
pub fn injure(rng: &mut Rng, v: &mut Creature, attacker_r: f32, dmg: f32, by: By) -> Option<&'static str> {
    if !v.alive || v.health <= 0.0 || dmg <= 0.0 {
        return None;
    }
    // Ankylosaurus armour turns most blows: wounds land half as hard
    let sev = (dmg / v.max_health().max(1.0) * match v.sp {
        ANKY => 0.5,
        TREX => 0.7, // a rex's hide and bulk shrug off lighter wounds
        DSUC => 0.6, // (wave 2) bony armour plates in its hide
        TRIC => 0.8, // (wave 2) a thick hide and the frill over its neck
        STEG => 0.85, // (wave 3) bony studs over its throat and hips
        _ => 1.0,
    })
    .clamp(0.0, 2.0);
    // mass ratio (area of the body as a stand-in for weight)
    let ratio = (attacker_r / v.radius().max(1.0)).powi(2).clamp(0.2, 6.0);
    // every wound bleeds for a while: serious ones much longer (serious wounds are common: anything
    // over 12% of its health, and a good chance below that)
    if sev > 0.12 || rng.chance((sev * 3.0 + 0.08).min(0.9)) {
        // (harsh but shorter-lived than before: 150-300 s, was 300-600)
        v.wound_serious = v.wound_serious.max(rng.range(150.0, 300.0));
        v.harm.serious = by;
        v.bleed_t = v.bleed_t.max(rng.range(6.0, 12.0));
    } else {
        v.wound_minor = v.wound_minor.max(rng.range(40.0, 90.0));
        v.harm.minor = by;
        v.bleed_t = v.bleed_t.max(rng.range(2.0, 4.0));
    }
    let mut ev = None;
    if v.broken_leg <= 0.0 && rng.chance((0.015 + 0.06 * sev) * ratio.min(4.0)) {
        v.broken_leg = rng.range(400.0, 900.0);
        v.harm.leg = by;
        ev = Some("broke a leg");
    }
    if v.eyes_lost < 2 && rng.chance(0.012 * (sev * 2.0).min(1.5)) {
        v.eyes_lost += 1;
        v.harm.eye = by;
        ev = Some(if v.eyes_lost == 2 { "was blinded" } else { "lost an eye" });
    }
    if !v.lost_limb && rng.chance(0.004 * ratio.min(5.0) * (sev * 3.0).min(1.5)) {
        v.lost_limb = true;
        v.harm.limb = by;
        ev = Some("lost a limb");
    }
    ev
}

/// Remember a place where something good was found (more visits = a stronger memory).
pub fn remember(c: &mut Creature, x: f32, y: f32, kind: u8) {
    // (a meal inside a place it fears doesn't make it a good meadow)
    if kind == 0 && in_danger(c, x, y) {
        return;
    }
    // (one den is one place: two buildings close together are remembered apart)
    let same = if kind == VERMIN { 120.0 } else { 350.0 };
    for s in c.spots.iter_mut() {
        if s.uses > 0 && s.kind == kind && dist(s.x, s.y, x, y) < same {
            s.uses = s.uses.saturating_add(1).min(30);
            s.x = s.x * 0.8 + x * 0.2;
            s.y = s.y * 0.8 + y * 0.2;
            return;
        }
    }
    // a good place never pushes out a place of danger (those fade on their own)
    let i = (0..4).filter(|&i| c.spots[i].uses == 0 || c.spots[i].kind != DANGER).min_by_key(|&i| c.spots[i].uses);
    if let Some(i) = i {
        c.spots[i] = Spot { x, y, kind, uses: 1 };
    }
}

/// Remember a place of danger (a plant-eater attacked there, seeing an attack there, or hearing its
/// herd's alarm there): `days` more days of wariness, up to DANGER_MAX, and the place shifts a little
/// toward the newest attack. Up to DANGER_SLOTS of the four slots can hold places of danger, and a new
/// one always finds room: it takes the weakest meadow or watering place (so a well-used meadow can no
/// longer crowd fear out), or, with both danger slots full, the fainter of the two if it is no stronger.
/// A remembered meadow nearby loses as many visits' worth of fondness as the days of fear learned.
pub fn remember_danger(c: &mut Creature, x: f32, y: f32, days: u8) {
    for s in c.spots.iter_mut() {
        if s.uses > 0 && s.kind == 0 && dist(s.x, s.y, x, y) < danger_r(days) {
            s.uses = s.uses.saturating_sub(days);
        }
    }
    for s in c.spots.iter_mut() {
        if s.uses > 0 && s.kind == DANGER && dist(s.x, s.y, x, y) < 350.0 {
            s.uses = s.uses.saturating_add(days).min(DANGER_MAX);
            s.x = s.x * 0.7 + x * 0.3;
            s.y = s.y * 0.7 + y * 0.3;
            return;
        }
    }
    let held = c.spots.iter().filter(|s| s.uses > 0 && s.kind == DANGER).count();
    let i = (0..4)
        .filter(|&i| {
            let s = c.spots[i];
            if held >= DANGER_SLOTS {
                s.uses > 0 && s.kind == DANGER
            } else {
                s.uses == 0 || s.kind != DANGER
            }
        })
        .min_by_key(|&i| c.spots[i].uses)
        .unwrap_or(0);
    if held < DANGER_SLOTS || c.spots[i].uses <= days {
        c.spots[i] = Spot { x, y, kind: DANGER, uses: days };
    }
}

/// Whether (x, y) lies inside a place this animal remembers as dangerous.
pub fn in_danger(c: &Creature, x: f32, y: f32) -> bool {
    c.spots.iter().any(|s| s.uses > 0 && s.kind == DANGER && dist(s.x, s.y, x, y) < danger_r(s.uses))
}

/// Whether (x, y) lies in a place this animal remembers as dangerous, and it isn't desperate enough for
/// food to brave it.
pub fn shuns(c: &Creature, x: f32, y: f32) -> bool {
    c.hunger >= desperate(c) && in_danger(c, x, y)
}

/// The hunger below which it eats where it is afraid to: 25, up to 40 for a steady animal and down to 10
/// for a nervous one (Nerve).
pub fn desperate(c: &Creature) -> f32 {
    DANGER_DESPERATE + 15.0 * c.lean(NRV)
}

/// Feeding or drinking at a well-known place goes better: up to +30% at a spot used 10+ times.
pub fn familiarity(c: &Creature, x: f32, y: f32, kind: u8) -> f32 {
    c.spots
        .iter()
        .filter(|s| s.uses > 0 && s.kind == kind && dist(s.x, s.y, x, y) < 400.0)
        .map(|s| 1.0 + 0.03 * s.uses.min(10) as f32)
        .fold(1.0, f32::max)
}

/// The best-known place of a kind.
pub fn best_spot(c: &Creature, kind: u8) -> Option<Spot> {
    c.spots.iter().filter(|s| s.uses > 0 && s.kind == kind && (kind == DANGER || !shuns(c, s.x, s.y))).max_by_key(|s| s.uses).copied()
}

/// Count a lost fight against a species; after 3 + Aggression/2 losses the animal becomes afraid of
/// that species. Returns true when a new phobia forms.
pub fn add_loss(c: &mut Creature, sp: usize) -> bool {
    if sp == c.sp {
        return false;
    }
    c.losses[sp] = c.losses[sp].saturating_add(1);
    let threshold = 3 + (c.stat(AGG) / 2.0) as u8;
    if !c.is_phobic(sp) && c.losses[sp] >= threshold {
        c.phobia |= 1 << sp;
        return true;
    }
    false
}

/// How heavily a rival's appetite weighs on an animal judging whether its home range can feed young: its
/// own kind, which wants the same meals in the same places, counts OWN_KIND_RIVAL times over, any other
/// kind OTHER_KIND_RIVAL. So a common species holds itself back first and a rare one finds room. (It is no
/// rival to itself: it counts itself once.)
pub const OWN_KIND_RIVAL: f32 = 2.0;
pub const OTHER_KIND_RIVAL: f32 = 0.5;
/// Every other hunter steps aside for a T. rex, so only another rex is a serious rival to one.
pub const REX_OWN_RIVAL: f32 = 5.0;
pub const REX_OTHER_RIVAL: f32 = 0.25;
fn rival_weight(c: &Creature, o: &Creature) -> f32 {
    if o.id == c.id {
        1.0
    } else if c.sp == TREX {
        if o.sp == TREX {
            REX_OWN_RIVAL
        } else {
            REX_OTHER_RIVAL
        }
    } else if o.sp == c.sp {
        OWN_KIND_RIVAL
    } else {
        OTHER_KIND_RIVAL
    }
}

impl Creature {
    pub fn total_kills(&self) -> u32 {
        self.kills_by.iter().map(|&k| k as u32).sum()
    }
    pub fn is_phobic(&self, sp: usize) -> bool {
        self.phobia & (1 << sp) != 0
    }
    pub fn is_injured(&self) -> bool {
        self.wound_minor > 0.0 || self.wound_serious > 0.0 || self.broken_leg > 0.0 || self.lame || self.lost_limb || self.eyes_lost > 0 || self.burn > 0.0
    }
    /// Speed lost to injuries: minor wound x0.75, serious x0.5, broken leg x0.22, limp x0.6,
    /// lost limb x0.4 (on top of the Agility they cost).
    pub fn injury_speed(&self) -> f32 {
        let mut m = 1.0;
        if self.burn > 0.0 {
            m *= 1.0 - wildfire::BURN_SLOWS * self.burn;
        }
        if self.wound_minor > 0.0 {
            m *= 0.75;
        }
        if self.wound_serious > 0.0 {
            m *= 0.5;
        }
        if self.broken_leg > 0.0 {
            m *= 0.22;
        }
        if self.lame {
            m *= 0.6;
        }
        if self.lost_limb {
            m *= 0.4;
        }
        m
    }
    /// Fighting power lost to injuries: minor wound x0.85, serious x0.6, broken leg x0.5, limp x0.8,
    /// lost limb x0.6, one eye x0.8, blind x0.45 (on top of the Strength they cost).
    pub fn injury_attack(&self) -> f32 {
        let mut m = 1.0;
        if self.wound_minor > 0.0 {
            m *= 0.85;
        }
        if self.wound_serious > 0.0 {
            m *= 0.6;
        }
        if self.broken_leg > 0.0 {
            m *= 0.5;
        }
        if self.lame {
            m *= 0.8;
        }
        if self.lost_limb {
            m *= 0.6;
        }
        match self.eyes_lost {
            1 => m *= 0.8,
            2 => m *= 0.45,
            _ => {}
        }
        m
    }
    /// "Dryosaurus x4, Oviraptor x1"
    pub fn kill_list(&self) -> String {
        let mut v: Vec<(usize, u16)> = (0..NSP).filter(|&s| self.kills_by[s] > 0).map(|s| (s, self.kills_by[s])).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.iter().map(|(s, k)| format!("{} x{}", SPECIES[*s].name, k)).collect::<Vec<_>>().join(", ")
    }
    pub fn phobia_text(&self) -> String {
        (0..NSP).filter(|&s| self.is_phobic(s)).map(|s| SPECIES[s].name).collect::<Vec<_>>().join(", ")
    }
    pub fn def(&self) -> &'static SpeciesDef {
        &SPECIES[self.sp]
    }
    pub fn growth(&self) -> f32 {
        if self.born {
            (0.3 + 0.7 * self.age / self.def().growth_s()).min(1.0)
        } else {
            1.0
        }
    }
    pub fn life_frac(&self) -> f32 {
        self.age / self.def().lifespan_s()
    }
    pub fn is_elder(&self) -> bool {
        self.life_frac() >= ELDER_FRAC
    }
    /// Stat loss with age: starts at 70% of the lifespan; hardiness slows it.
    pub fn decline(&self) -> f32 {
        let lf = self.life_frac();
        if lf <= 0.7 {
            0.0
        } else {
            ((lf - 0.7) / 0.3).min(1.3) * 3.5 * (1.15 - 0.09 * self.stats[HARD]).max(0.1)
        }
    }
    /// A stat after age (wounds not counted): sets maximum health.
    pub fn aged_stat(&self, k: usize) -> f32 {
        (self.stats[k] - self.decline()).clamp(1.0, 10.0)
    }
    /// Points a stat loses to wounds and weakness right now: minor wound -1 Strength and Agility;
    /// serious -2 Strength and Agility, -1 Hardiness; broken leg -4 Agility; limp -2 Agility; lost
    /// limb -2 Strength, -3 Agility; each lost eye -2.5 Alertness; below 40% health -1 Strength and
    /// Agility.
    pub fn wound_penalty(&self, k: usize) -> f32 {
        let mut p = 0.0;
        if self.wound_minor > 0.0 && (k == STR || k == AGI) {
            p += 1.0;
        }
        if self.wound_serious > 0.0 {
            p += match k {
                STR | AGI => 2.0,
                HARD => 1.0,
                _ => 0.0,
            };
        }
        if self.broken_leg > 0.0 && k == AGI {
            p += 4.0;
        }
        if self.lame && k == AGI {
            p += 2.0;
        }
        if self.lost_limb {
            p += match k {
                STR => 2.0,
                AGI => 3.0,
                _ => 0.0,
            };
        }
        if k == ALE {
            p += 2.5 * self.eyes_lost as f32;
        }
        if (k == STR || k == AGI) && self.health < self.max_health() * 0.4 {
            p += 1.0;
        }
        p
    }
    /// A stat as it is now: after age and wounds.
    pub fn stat(&self, k: usize) -> f32 {
        (self.aged_stat(k) - self.wound_penalty(k)).clamp(1.0, 10.0)
    }
    /// Fearsomeness from a given mean of Hardiness and Strength: what its kind inspires by nature
    /// (SpeciesDef::fearsome), x0.8 for the feeblest of its kind to x1.2 for the mightiest, and less for
    /// the young (x0.6 at hatching).
    fn fear_from(&self, build: f32) -> f32 {
        self.def().fearsome * (0.75 + 0.045 * build) * (0.6 + 0.4 * self.growth())
    }
    /// Fearsomeness: how intimidating its kind is by nature, its own hardiness and strength, and its
    /// growth; it falls with health (down to 55% when nearly dead) - a wounded, worn animal is an inviting
    /// target, even for its own kind.
    pub fn fear(&self) -> f32 {
        let hp = (self.health / self.max_health()).clamp(0.0, 1.0);
        self.fear_from((self.stat(HARD) + self.stat(STR)) * 0.5) * (0.55 + 0.45 * hp)
    }
    /// Fearsomeness with the stats it was born with, and after age: unhurt, at its present growth.
    pub fn fear_born(&self) -> f32 {
        self.fear_from((self.stats[HARD] + self.stats[STR]) * 0.5)
    }
    pub fn fear_aged(&self) -> f32 {
        self.fear_from((self.aged_stat(HARD) + self.aged_stat(STR)) * 0.5)
    }
    /// Body mass, kg: its kind's, by the cube of its size.
    pub fn mass(&self) -> f32 {
        self.def().mass * self.size().powi(3)
    }
    /// How formidable it looks to others, the one measure animals size each other up by: fearsomeness x
    /// the cube root of its mass (mass as a length, so a giant isn't thousands of times a raptor).
    pub fn might(&self) -> f32 {
        self.fear() * self.mass().cbrt()
    }
    pub fn size(&self) -> f32 {
        self.adult_scale * self.growth()
    }
    pub fn radius(&self) -> f32 {
        self.def().base_radius * self.size()
    }
    /// Cosmetic only: fearsome creatures are drawn bigger (from the stats it was born with, so wounds
    /// and age never make it look smaller).
    pub fn draw_scale(&self) -> f32 {
        0.85 + 0.03 * (self.stats[HARD] + self.stats[STR]) * 0.5
    }
    pub fn max_health(&self) -> f32 {
        self.def().max_health * (0.4 + 0.6 * self.growth()) * (0.7 + 0.06 * self.aged_stat(HARD))
    }
    pub fn speed_mult(&self) -> f32 {
        (0.8 + 0.04 * self.stat(AGI)) * self.injury_speed()
    }
    pub fn vision(&self) -> f32 {
        // one eye lost: x0.55; both: x0.15 (it gets by on scent and hearing)
        let eyes = match self.eyes_lost {
            0 => 1.0,
            1 => 0.55,
            _ => 0.15,
        };
        self.def().vision * (0.75 + 0.05 * self.stat(ALE)) * eyes * (1.0 - self.dim)
    }
    /// Bite damage. Predators use the original attack values (L2105: T. rex 92, Baryonyx 44,
    /// Deinonychus 26, x(0.65 + 0.35 growth)); others hit for 1.6 x body radius. Strength scales it.
    pub fn damage(&self) -> f32 {
        let base = match self.sp {
            TREX => 118.0 * (0.65 + 0.35 * self.growth()), // original 92, raised at the person's request
            BARY => 44.0 * (0.65 + 0.35 * self.growth()),
            DEINO => 34.0 * (0.65 + 0.35 * self.growth()), // original 26, raised at the person's request
            UTAH => 46.0 * (0.65 + 0.35 * self.growth()), // heavier and more powerful (estimated)
            TROO => 9.0 * (0.65 + 0.35 * self.growth()),
            VELO => 17.0 * (0.65 + 0.35 * self.growth()), // small but quick slashing bites (estimated)
            // the tail club: a crushing blow (the person asked for much harder-hitting Ankylosaurus)
            ANKY => 70.0 * (0.65 + 0.35 * self.growth()),
            // (wave 2) the brow horns; the parrot beak; the giant crocodylian's crushing bite
            TRIC => 78.0 * (0.65 + 0.35 * self.growth()),
            PROTO => 22.0 * (0.65 + 0.35 * self.growth()),
            DSUC => 105.0 * (0.65 + 0.35 * self.growth()),
            // (wave 3) the spiked tail; the domed head; the abelisaur's quick, slashing bite
            STEG => 60.0 * (0.65 + 0.35 * self.growth()),
            PACH => 34.0 * (0.65 + 0.35 * self.growth()),
            CARN => 64.0 * (0.65 + 0.35 * self.growth()),
            _ => self.def().base_radius * 1.6 * self.size(),
        };
        base * (0.6 + 0.08 * self.stat(STR)) * self.injury_attack()
    }
    /// Bigger bodies need more food: (radius / 14)^1.5. (Jon, 22 Dec 2026) Smaller ones need less, by the gentler
    /// power APPETITE_SMALL; it used to stop at 1, so a Psittacosaurus ate as much as a Parasaurolophus.
    /// An adult Brachiosaurus needs about 2x, a T. rex about 1.7x its listed hunger burn.
    pub fn calorie_mult(&self) -> f32 {
        let r = self.radius() / 14.0;
        r.powf(if r < 1.0 { APPETITE_SMALL } else { 1.5 })
    }
    /// Thirst quenched by each unit of food: `food_water` of a day's drink for a day's food, whatever the
    /// appetite (a small body eats less but still gets the same share of its water from it).
    pub fn food_quench(&self) -> f32 {
        food_water(self.sp) * self.def().thirst_burn / (self.def().hunger_burn * self.calorie_mult().min(1.0))
    }
    pub fn personal_space(&self) -> f32 {
        // (a sociable animal minds company less: up to 20% either way)
        let base = self.def().territorial_radius * (0.35 + 0.05 * self.stat(AGG)) * (1.0 - 0.2 * self.lean(SOC)) + self.radius() * 2.0;
        if self.sp == TREX {
            base * 2.5
        } else {
            base
        }
    }
    pub fn is_adult(&self) -> bool {
        self.age >= self.def().breed_min_s() || (!self.born && self.age >= self.def().growth_s())
    }
    pub fn is_carn(&self) -> bool {
        self.def().diet == Diet::Carn
    }
}

/// Fight or flight.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Nerve {
    Flee,
    Stand,
    Mob,
}

impl Nerve {
    pub fn describe(self) -> &'static str {
        match self {
            Nerve::Flee => "flees",
            Nerve::Stand => "stands",
            Nerve::Mob => "attacks",
        }
    }
}

/// The most that being the mightier of the two adds to an animal's courage.
pub const ODDS_CAP: f32 = 2.5;
/// Hunters keep clear of another hunter this many times as mighty as their own side.
pub const HUNTER_FEARS: f32 = 1.5;
/// Plant- and egg-eaters keep clear of a hunter at least this share of their own might.
pub const PREY_FEARS: f32 = 0.65;

/// How mighty a side is: one animal's might x the square root of the number standing with it.
pub fn side(might: f32, n: usize) -> f32 {
    might * (n.max(1) as f32).sqrt()
}

/// The odds (its own side's might / the quarry's) a hunter wants before it dares attack. Bold hunters (Aggression) accept worse odds,
/// and hunger makes any hunter bolder (down to x0.6 when starving).
/// Aggression 5.5 fed: 0.67; starving: 0.4. Aggression 10 fed: 0.35.
pub fn odds_wanted(c: &Creature) -> f32 {
    // (a steady hunter takes on up to 12% worse odds, a nervous one wants as much better)
    (1.05 - 0.07 * c.stat(AGG)) * (0.6 + 0.4 * (c.hunger / 60.0).clamp(0.0, 1.0)) * (1.0 - 0.12 * c.lean(NRV))
}

/// The odds a hunter wants before it goes for a sound, grown giant (Ankylosaurus, Triceratops, Stegosaurus,
/// Brachiosaurus) while it isn't starving.
pub const GIANT_ODDS: f32 = 1.6;

/// Whether `c` gives way to `o` (at a carcass, or when it comes too close) rather than contest it: when
/// `o`'s side is mightier than its own by more than its nerve allows (x1.0 at Aggression 1 to x1.6 at 10).
pub fn gives_way(c: &Creature, own_side: f32, their_side: f32) -> bool {
    their_side > own_side * (0.93 + 0.067 * c.stat(AGG))
}

/// Bulk soaks up blows: the share of a lighter animal's blow that tells on a heavier one, the cube root of
/// their mass ratio (at most 1, at least 0.3). It counts for blows struck in defence, in shoves and in
/// fights to the death; a hunter's bite on its prey is not blunted (teeth cut whatever the weight).
pub fn blow_share(striker_mass: f32, struck_mass: f32) -> f32 {
    (striker_mass / struck_mass.max(0.01)).cbrt().clamp(0.3, 1.0)
}

/// The hunters that weigh up a fight before and during it: T. rex, long-lived and slow to replace.
/// (Tried for Deinonychus and Utahraptor too: see "T. rex picks its fights" in MECHANICS.md.)
pub fn weighs_fights(sp: usize) -> bool {
    sp == TREX
}

/// Seconds between one animal's blows.
fn blow_gap(c: &Creature) -> f32 {
    if c.sp == TREX {
        1.25
    } else if c.is_carn() {
        0.92
    } else {
        1.2
    }
}

/// What one blow from `a` would take from `b`, in health: its strike as it is now (size, strength, wounds),
/// armour, and how far the other's bulk soaks it up.
pub fn blow_from(a: &Creature, b: &Creature) -> f32 {
    let armour = if b.sp == ANKY && a.is_carn() { 0.3 } else { 1.0 };
    let bulk = if a.is_carn() && !b.is_carn() { 1.0 } else { blow_share(a.mass(), b.mass()) };
    a.damage() * armour * bulk
}

/// What fighting `foe` to the end would cost `c`, as a share of the health it has now: how long the foe would last
/// against its bites, times how hard it hits back. Above 1 `c` would be dead first. Everything in it can be seen:
/// size, build, weapons, wounds.
pub fn fight_cost(c: &Creature, foe: &Creature) -> f32 {
    let lasts = foe.health / (blow_from(c, foe) / blow_gap(c)).max(0.1);
    lasts * blow_from(foe, c) / blow_gap(foe) / c.health.max(1.0)
}

/// The share of its health such a hunter will stake on a fight: more when bold or hungry.
/// Aggression 5.5: 0.56 fed, 1.1 starving.
pub fn stake(c: &Creature) -> f32 {
    (0.34 + 0.04 * c.stat(AGG)) * (2.0 - (c.hunger / 60.0).clamp(0.0, 1.0))
}

/// Whether `c` would take on `o` as a meal (hunters that don't weigh their fights always would).
pub fn dares(c: &Creature, o: &Creature) -> bool {
    !weighs_fights(c.sp) || hunt_cost(c, o) <= stake(c)
}

/// What going after `o` is likely to cost `c`: a quarry no heavier than itself gets fewer blows in.
fn hunt_cost(c: &Creature, o: &Creature) -> f32 {
    fight_cost(c, o) * if o.mass() <= c.mass() { 0.4 } else { 1.0 }
}

/// ISLA_DODGE=off keeps every blow landing (for comparisons).
fn dodge_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| matches!(std::env::var("ISLA_DODGE").ok().as_deref(), Some("off" | "0" | "no")))
}

/// The heaviest animal light enough on its feet to spring clear of a blow.
pub const DODGE_MASS: f32 = 500.0;

/// The chance that `c` springs clear of a blow from `striker`: 6% per point of Agility against something many times
/// heavier, whose blow is slow to come; less the nearer the two are in weight, none under three times its own. It must be
/// awake, on its feet and out of the water, and a tired animal dodges half as often.
pub fn dodge_chance(c: &Creature, striker: &Creature) -> f32 {
    if c.mass() > DODGE_MASS || matches!(c.state, State::Sleeping | State::Resting) || c.injury_speed() < 0.6 || c.stumble_t > 0.0 || c.depth > 0.3 {
        return 0.0;
    }
    let bulk = ((striker.mass() / c.mass().max(0.1) - 3.0) / 7.0).clamp(0.0, 1.0);
    0.06 * c.stat(AGI) * bulk * if c.fatigue > 80.0 { 0.5 } else { 1.0 }
}

/// The might of an average full-grown animal of a kind.
pub fn typical_might(sp: usize) -> f32 {
    SPECIES[sp].fearsome * SPECIES[sp].mass.cbrt()
}

/// Courage = Aggression/10 x (0.5 + odds) + 0.03 per herd-mate (up to 8) + 0.5 if a defender or a brave
/// parent. odds = own might / (the threat's might x sqrt(pack)), up to ODDS_CAP; might = fearsomeness x the
/// cube root of mass.
/// Below 1 it flees; otherwise it stands, and with Aggression 8+ and odds above 0.8 it attacks.
pub fn nerve(c: &Creature, threat_might: f32, pack: usize, herd: usize, brave: bool) -> Nerve {
    let odds = (c.might() / side(threat_might, pack).max(0.5)).min(ODDS_CAP);
    let courage = c.stat(AGG) / 10.0 * (0.5 + odds) + 0.03 * herd.min(8) as f32 + if brave { 0.5 } else { 0.0 };
    if courage < 1.0 {
        Nerve::Flee
    } else if c.stat(AGG) >= 8.0 && odds > 0.8 {
        Nerve::Mob
    } else {
        Nerve::Stand
    }
}

/// The chance that an animal just hurt by `a` turns on it and fights it to the death. It grows with the
/// animal's Aggression and falls with how mighty its attacker is, as in fight or flight: odds = own might /
/// the attacker's, up to 2.
/// chance = ((Aggression - 1) / 9)^1.3 x odds^2, at most 95% (rolled for each blow it takes).
/// Aggression 5 against an equal: about 35% a blow; Aggression 8: 70%; Aggression 2: 6%. Against a foe
/// twice as mighty a quarter of that; against one half as mighty, 4x (up to the 95% cap).
pub fn provoke_chance(v: &Creature, a: &Creature) -> f32 {
    let odds = (v.might() / a.might().max(0.5)).clamp(0.0, 2.0);
    let agg = ((v.stat(AGG) - 1.0) / 9.0).clamp(0.0, 1.0).powf(1.3);
    (agg * odds * odds).min(0.95)
}

/// After `v` takes a blow from `a`: roll whether it turns on `a` and fights it to the death (state
/// Vendetta, foe in `irate_at`). One already fighting to the death keeps to the foe it has; pack- and
/// herd-mates never turn on each other. Returns true if it did.
pub fn provoke(rng: &mut Rng, v: &mut Creature, a: &Creature) -> bool {
    if !v.alive || v.health <= 0.0 || !a.alive || a.health <= 0.0 || v.id == a.id {
        return false;
    }
    if v.group.is_some() && v.group == a.group {
        return false;
    }
    // (every blow an animal lives through comes this way: it remembers which animal struck it)
    learn_blow(v, a);
    if v.state == State::Vendetta {
        return false;
    }
    if !rng.chance(provoke_chance(v, a)) {
        return false;
    }
    // (a hunter that weighs its fights, sees it would lose and can outrun the other gets clear instead)
    if weighs_fights(v.sp) && fight_cost(v, a) > stake(v) && v.def().max_speed * v.speed_mult() > a.def().max_speed * a.speed_mult() * 1.1 {
        return false;
    }
    v.state = State::Vendetta;
    v.irate_at = Some(a.id);
    v.irate = 10.0;
    v.target_id = None;
    v.committed_to = None;
    v.flee_t = 0.0;
    v.sleep_t = 0.0;
    v.rest_t = 0.0;
    v.chase_t = 0.0;
    v.fx = a.x;
    v.fy = a.y;
    v.tx = a.x;
    v.ty = a.y;
    true
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GroupState {
    CalmGrazing,
    Migrating,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: u32,
    pub sp: usize,
    pub cx: f32,
    pub cy: f32,
    pub tx: f32,
    pub ty: f32,
    pub state: GroupState,
    pub timer: f32,
    pub count: usize,
    pub alarm_t: f32,
    pub alarm_x: f32,
    pub alarm_y: f32,
    pub hunt_target: Option<u32>,
    pub alarm_pred: Option<u32>,
    /// The cleverest member: in a pack sneaking up together, it picks the moment to charge.
    pub leader: Option<u32>,
    /// Seconds left of a pack's call to charge: every member sneaking on the quarry breaks cover at once.
    pub charge_t: f32,
    /// Members asleep right now (herds take turns to keep watch).
    pub asleep: usize,
    /// Where it last settled to sleep, and the day it last chose a roost.
    pub roost: Option<(f32, f32)>,
    pub roost_day: u32,
    pub food_check_t: f32,
    pub local_food: f32,
    /// A plant-eater herd's shared fear of where it stands: the days of danger its members remember
    /// round its centre, summed (worked out with the food check; not saved).
    #[serde(skip)]
    pub fear_here: f32,
    /// Display name in the original's style: Herd I, Drift A, Pod 1, Pack Alpha (L455-457).
    pub label: String,
}

const HERD_ROMAN: [&str; 16] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV", "XVI"];
const DRIFT_ALPHA: [&str; 16] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P"];
const PACK_GREEK: [&str; 10] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta", "Iota", "Kappa"];

/// (wave 1) A recolonisation from the sea under way: newcomers of `sp` washing ashore at one beach.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Recol {
    pub id: u32,
    pub sp: usize,
    pub x: f32,
    pub y: f32,
    pub start_day: u32,
    pub arrivals: u32,
    pub next_t: f32,
    /// The herd or pack the newcomers form (herd and pack kinds only).
    pub group: Option<u32>,
}

/// (wave 1) The record of a recolonisation (a result of the experiment).
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct RecolRecord {
    pub sp: usize,
    pub start_day: u32,
    /// The day the newcomers made 5 breeding pairs (None while it is still under way).
    pub end_day: Option<u32>,
    pub arrivals: u32,
    /// Which beach, as a compass point from the island's middle (an index into BEACH_NAMES).
    pub beach: u8,
}

pub const BEACH_NAMES: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Plant {
    pub x: f32,
    pub y: f32,
    pub food: f32,
    pub max: f32,
    pub kind: u8,
    /// Root health 0.05..1: overgrazing lowers it, rest restores it; regrowth scales with it.
    pub vigor: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Tree {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub kind: u8,
    pub foliage: f32,
    pub max: f32,
}

/// Everyone grows hungry this much faster than the species table's (original) rates.
pub const HUNGER_MULT: f32 = 1.15;

/// A boulder: animals walk round it, and it blocks line of sight.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Rock {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    /// Which picture to draw.
    pub kind: u8,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Cover {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Nest {
    pub id: u32,
    pub sp: usize,
    pub x: f32,
    pub y: f32,
    pub eggs: usize,
    pub timer: f32,
    pub mother: u32,
    pub father_group: Option<u32>,
    pub m_stats: [f32; 6],
    pub f_stats: [f32; 6],
    #[serde(skip)]
    pub m_temper: Temper,
    #[serde(skip)]
    pub f_temper: Temper,
    pub m_look: Look,
    pub f_look: Look,
    pub generation: u32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Carcass {
    pub x: f32,
    pub y: f32,
    pub meat: f32,
    pub max: f32,
    pub sp: usize,
    pub age: f32,
    pub heading: f32,
    pub scale: f32,
    /// Fire has been at it: black outside, and its meat is cooked (wildfire.rs; saved by `fires_out`).
    #[serde(skip)]
    pub charred: bool,
}

impl Carcass {
    /// Whether there is still something on it to eat.
    pub fn lasts(&self) -> bool {
        self.meat > 0.5 && self.age < CARCASS_BEATS * BEAT
    }
}

/// What can be heard in `World::sound_events`. The first eleven are voices.
pub mod heard {
    pub const CALL: usize = 0;
    pub const ALARM: usize = 1;
    pub const THREAT: usize = 2;
    /// Calling the pack in to hunt.
    pub const PACK: usize = 3;
    /// Roaring at a building it can't get into.
    pub const SHUT_OUT: usize = 4;
    pub const HURT: usize = 5;
    pub const DEATH: usize = 6;
    pub const COURTING: usize = 7;
    pub const YOUNG: usize = 8;
    /// A wounded or trapped animal's cry, and a lost young one's (cries.rs).
    pub const DISTRESS: usize = 9;
    pub const YOUNG_LOST: usize = 10;
    pub const VOICES: usize = 11;
    /// A bite, or the blow of a kind that fights with horns, tail or head (the striker's species).
    pub const BLOW: usize = 20;
    pub const SHOVE: usize = 21;
    pub const FALL: usize = 22;
    pub const HATCHING: usize = 23;
    /// News of the whole island, heard wherever the view is.
    pub const ARRIVAL: usize = 30;
    pub const EXTINCT: usize = 31;
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fx {
    Bite,
    Takedown,
    Call,
    Roar,
    Alarm,
    Hearts,
    Shove,
    Splash,
    /// Blood flying as a carcass is torn at.
    BloodSpray,
    /// Leaves scattering as a plant or tree is browsed.
    Leaves,
    /// Torn leaves lying on the ground where something has been eating, fading over ~20 s.
    LeafLitter,
    /// A cry for help: broken rings spreading a long way.
    Cry,
    /// A blow that hit nothing: the animal it was meant for sprang clear.
    Dodge,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Effect {
    pub kind: Fx,
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub dur: f32,
    pub sp: usize,
    pub angle: f32,
    pub r: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub day: u32,
    pub text: String,
    pub color: (u8, u8, u8),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u32,
    pub sp: usize,
    pub male: bool,
    pub stats: [f32; 6],
    pub eff: [f32; 6],
    pub age: f32,
    pub generation: u32,
    pub alive: bool,
    pub death: String,
    /// Kills and injuries as of the last update (kept after death).
    pub kills: u32,
    pub kill_list: String,
    pub injuries: String,
}

#[derive(Default, Clone, Copy, Serialize, Deserialize)]
pub struct Stats {
    pub food_eaten: f32,
    pub water_drunk: f32,
    pub kills: u32,
    pub births: u32,
    pub deaths: u32,
    pub migrants: u32,
    pub up_samples: f32,
    pub up_speed: f32,
    pub up_burn: f32,
    pub flat_samples: f32,
    pub flat_speed: f32,
    pub flat_burn: f32,
    pub shoves: u32,
    pub stealth_hunts: u32,
    /// Charges launched from a sneak, sneaks given away (spotted before the charge), and ambush
    /// charges that ended in a bite.
    pub ambushes: u32,
    pub sneaks_spotted: u32,
    pub ambush_bites: u32,
    pub mobs: u32,
    pub stampedes: u32,
    pub pack_hunts: u32,
    pub waits: u32,
    pub sleeps: u32,
    /// Sleepers woken by danger, by noise near by, and on their own.
    pub startled: u32,
    pub disturbed: u32,
    pub stirred: u32,
    pub fish_eaten: f32,
    /// Clutches laid and young hatched, per species.
    pub clutches: [u32; NSP],
    pub hatched: [u32; NSP],
    /// Breeding diagnostics (steps): a ready male with no eligible female, seeking one, courting.
    pub no_mate: [u32; NSP],
    pub mate_seek: [u32; NSP],
    pub courting: [u32; NSP],
    /// Panic: stumbles, and bolts the wrong way (uphill or into water).
    pub stumbles: u32,
    pub blind_bolts: u32,
    /// Hunters that lost their mark in a scattering Psittacosaurus troop.
    pub confusions: u32,
}

/// A quick hasher for maps keyed by an animal's or a herd's number (the standard one guards against
/// hostile keys, which these can't be, and took several percent of every step).
#[derive(Clone, Copy, Default)]
pub struct IdHasher(u64);
impl std::hash::Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u32(b as u32);
        }
    }
    fn write_u32(&mut self, n: u32) {
        let h = (self.0 ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
}
pub type IdMap<V> = HashMap<u32, V, std::hash::BuildHasherDefault<IdHasher>>;

#[derive(Clone, Serialize, Deserialize)]
pub struct Grid {
    cs: f32,
    w: usize,
    h: usize,
    cells: Vec<Vec<u32>>,
}

impl Grid {
    pub fn new(cs: f32) -> Grid {
        let w = (WORLD_W / cs).ceil() as usize + 1;
        let h = (WORLD_H / cs).ceil() as usize + 1;
        Grid { cs, w, h, cells: vec![Vec::new(); w * h] }
    }
    pub fn clear(&mut self) {
        for c in &mut self.cells {
            c.clear();
        }
    }
    fn ci(&self, x: f32, y: f32) -> (usize, usize) {
        (((x / self.cs).max(0.0) as usize).min(self.w - 1), ((y / self.cs).max(0.0) as usize).min(self.h - 1))
    }
    pub fn insert(&mut self, idx: u32, x: f32, y: f32) {
        let (cx, cy) = self.ci(x, y);
        self.cells[cy * self.w + cx].push(idx);
    }
    pub fn query(&self, x: f32, y: f32, r: f32, out: &mut Vec<u32>) {
        out.clear();
        let (x0, y0) = self.ci(x - r, y - r);
        let (x1, y1) = self.ci(x + r, y + r);
        out.reserve((y0..=y1).map(|cy| self.cells[cy * self.w + x0..=cy * self.w + x1].iter().map(Vec::len).sum::<usize>()).sum());
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                out.extend_from_slice(&self.cells[cy * self.w + cx]);
            }
        }
    }
    /// Whether anything filed within reach of a point passes the test.
    pub fn any(&self, x: f32, y: f32, r: f32, mut test: impl FnMut(usize) -> bool) -> bool {
        let (x0, y0) = self.ci(x - r, y - r);
        let (x1, y1) = self.ci(x + r, y + r);
        (y0..=y1).any(|cy| self.cells[cy * self.w + x0..=cy * self.w + x1].iter().flatten().any(|&i| test(i as usize)))
    }
}

/// One day of a forecast run.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct DaySample {
    pub counts: [u32; NSP],
    pub juv: u32,
    pub adult: u32,
    pub elder: u32,
    pub births: u32,
    pub deaths: u32,
    pub kills: u32,
    pub mean_stats: [f32; 6],
}

/// A hunter as one animal sees it: where it is (for a clever animal, where it is about to be), how wide
/// a berth to give it, how fearsome it is, and whether it is on the hunt.
#[derive(Clone, Copy)]
pub struct Seen {
    pub x: f32,
    pub y: f32,
    pub berth: f32,
    pub fear: f32,
    pub hunting: bool,
    /// How broad it is across the shoulders (0: a giant, not a hunter), and how fast it runs.
    pub girth: f32,
    pub pace: f32,
    /// Which one it is, and when it was last in sight.
    pub id: u32,
    pub at: f32,
}

/// How long an animal bears in mind a hunter that a wall has come to hide, in seconds.
const BEHIND_WALL: f32 = 3.0;

impl Seen {
    /// The berth an animal of Intelligence `int` gives this hunter: its reach, stretched with
    /// Intelligence (1: x0.86, 5: x1.1, 10: x1.4) - and, for a thinking animal, out towards how far the
    /// hunter can see, so as not to draw its attention at all (Intelligence 5: 40% of that; 7: 62%;
    /// 9: 84%).
    pub fn berth_for(base: f32, sight: f32, int: f32) -> f32 {
        (base * (0.8 + 0.06 * int)).max(sight * (0.11 * int - 0.15).max(0.0))
    }
}

/// What one animal makes of the hunters around it, worked out for every animal at once at the start of
/// a step (shared across all CPU cores; it only reads the island, so the order doesn't matter).
#[derive(Clone, Default)]
pub struct Sight {
    pub id: u32,
    /// The danger scan below was run this step.
    pub scanned: bool,
    /// The nearest hunter coming for it (or close and hungry): x, y, distance, id.
    pub danger: Option<(f32, f32, f32, Option<u32>)>,
    /// The nearest hunter merely in view and too close for comfort: x, y, distance.
    pub wary: Option<(f32, f32, f32)>,
    /// Every hunter it can see (None when not worked out, e.g. for a hunter itself).
    pub hunters: Option<Vec<Seen>>,
}

/// Test counters for the --soak report: the Intelligence of plant-eaters caught by hunters (rounded,
/// 0-10), and how many plant-eaters of each Intelligence were alive, sampled once a day.
/// A trip toward a goal (soak only): its state, start, distance walked, and the goal as first set and as
/// last set.
#[derive(Clone, Copy)]
pub struct Trip {
    pub state: State,
    pub sx: f32,
    pub sy: f32,
    pub walked: f32,
    pub fgx: f32,
    pub fgy: f32,
    pub lgx: f32,
    pub lgy: f32,
    /// Times the goal shifted 5-80 in a step (a switch to a nearby plant, say).
    pub flips: u32,
}
/// Per state (soak only): trips over 200 walked, sum of their straightness (net distance / walked),
/// trips ended by arriving / changing its mind / changing state, total walked, and total goal drift.
#[derive(Clone, Default)]
pub struct PathStat {
    pub trips: u32,
    pub straight: f32,
    pub ends: [u32; 3],
    pub walked: f32,
    pub drift: f32,
    pub flips: u32,
}

#[derive(Clone, Default)]
pub struct Probe {
    /// Animals brought down by a hunter, by what they were doing: standing their ground, running, fighting to the
    /// death, anything else.
    pub fell: [[u32; 4]; NSP],
    /// Times a hunter sprang clear of a fight it was losing.
    pub sprang_clear: [u32; NSP],
    /// Blows from a heavier animal that each species sprang clear of.
    pub dodged: [u32; NSP],
    /// Per species: times it bedded down, in cover, and on raised ground.
    pub beds: [(u32, u32, u32); NSP],
    /// Buildings: beds made indoors, runs for a room the hunter can't get into, times that held it off, and trips
    /// back to a remembered small-game spot.
    pub beds_in: [u32; NSP],
    pub bolted: [u32; NSP],
    pub held_out: [u32; NSP],
    /// Hunters shut out of a room: roared and circled, hid and waited, left too hungry to wait; and quarry seen coming out
    /// by a roaring and by a waiting one.
    pub sieges: [u32; 5],
    pub vermin_trips: u32,
    /// Kills by the hour of the clock; by species caught, bites that landed on a sleeper and kills at night.
    pub kills_hour: [u32; 24],
    pub struck_asleep: [u32; NSP],
    pub kills_night: [u32; NSP],
    /// What each kind went on to do on waking.
    pub got_up: HashMap<(usize, State), u32>,
    pub caught_int: [u32; 11],
    pub alive_int: [u64; 11],
    /// How often plant-eaters were picked out as a hunter's target, by Intelligence.
    pub targeted_int: [u32; 11],
    /// Flicker check: per animal, (state before the last change, current state, time of that change).
    pub last_change: HashMap<u32, (State, State, f32)>,
    /// Target reversals: per animal, the way to its last target; and, by state, how often the target swung
    /// round behind it (over 120 degrees) within a second with the state unchanged (back-and-forth jitter).
    pub last_dir: HashMap<u32, (f32, f32, f32)>,
    pub reversals: HashMap<(State, usize), u32>,
    /// Flickers (A -> B -> A within a second): all of them, and those through "Snapping up small prey".
    pub flips: u32,
    pub snap_flips: u32,
    /// Flickers by the pair of states involved.
    pub flip_pairs: HashMap<(State, State), u32>,
    /// Fights to the death, per species of the animal that turned: started, won (it killed its foe),
    /// lost (it died while fighting) and broken off (the foe got away, or died some other way).
    pub vendettas: [u32; NSP],
    /// (memory of individuals) hunters driven off another animal, and stops to look before drinking.
    pub rescues: u32,
    pub pauses: u32,
    /// (temperament) outings to look at something, those that found good feeding, and how each fared.
    pub outings: u32,
    pub finds: u32,
    pub wary: wary::Tally,
    pub temper: temper::TemperTable,
    pub vendetta_won: [u32; NSP],
    pub vendetta_lost: [u32; NSP],
    pub vendetta_off: [u32; NSP],
    /// Places of danger learned by plant-eaters: attacked there, saw an attack there.
    pub danger_attacked: u32,
    pub danger_seen: u32,
    pub danger_heard: u32,
    /// Plant-eater herds that left ground their members feared.
    pub fear_moves: u32,
    /// Hunters' first strikes on Dryosaurus and Psittacosaurus (not already fleeing or fighting), and how
    /// many landed inside a place of danger the victim already remembered.
    pub bites_small: u32,
    pub bites_feared: u32,
    /// Psittacosaurus escapes: steps spent cutting aside from a close pursuer, dashes for the
    /// undergrowth, and times one went to ground in cover out of its pursuer's sight.
    pub psit_jinks: f32,
    pub psit_dashes: u32,
    pub psit_hid: u32,
    /// Hunts begun on a Psittacosaurus, by the hunter's species.
    pub psit_hunted: [u32; NSP],
    /// Rain ponds filled, the days each lasted, and animals that came to drink at one.
    /// Path straightness (soak only): each animal's current trip toward a goal, and totals per state.
    pub trips: HashMap<u32, Trip>,
    pub path_stats: HashMap<&'static str, PathStat>,
    /// Trips (of 100+ walked) cut short by a change of state: (from, to) -> count.
    pub path_breaks: HashMap<(&'static str, &'static str), u32>,
    pub pools_filled: u32,
    pub pool_days: Vec<f32>,
    pub pool_drinks: u32,
    /// (wave 1) Lone hunters that settled into an ambush by a drinking place, and bites landed on
    /// animals caught drinking.
    pub water_ambushes: u32,
    pub drinker_bites: u32,
    /// (wave 1) Where each species spends its time: animal-samples per biome (Ocean, Coast, Plains,
    /// Jungle, River, Highlands), taken once a day.
    pub biome_time: [[u32; 6]; NSP],
    /// (wave 1) Ground-plant food eaten, per species and plant kind.
    pub plant_eaten: [[f32; PLANT_KINDS]; NSP],
    /// (wave 1) Small game: pounces and catches per species, flushes, colonies spread.
    pub sg_pounces: [u32; NSP],
    /// (Jon's rule, 21 Dec 2026) Herds that split because an aggressive member broke away, per species.
    pub fissions: [u32; NSP],
    /// Bites at heavier quarry with 0, 1, 2, 3+ pack-mates at it too (Deinonychus, Utahraptor).
    pub pack_bites: [[u32; 4]; 2],
    pub sg_catches: [u32; NSP],
    /// Runners each small-game hunter went after, and those of them that reached cover.
    pub sg_chased: [u32; NSP],
    pub sg_escaped: [u32; NSP],
    pub cries: cries::CryTally,
    pub carrion: carrion::CarrionTally,
    pub sg_flushes: u32,
    pub sg_spread: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    pub terrain: Terrain,
    pub creatures: Vec<Creature>,
    pub groups: Vec<Group>,
    pub plants: Vec<Plant>,
    pub trees: Vec<Tree>,
    pub cover: Vec<Cover>,
    pub nests: Vec<Nest>,
    pub carcasses: Vec<Carcass>,
    pub effects: Vec<Effect>,
    pub blood: Vec<BloodDrop>,
    /// Sounds to play this frame: (what, one of `heard`), x, y, species.
    pub sound_events: Vec<(usize, f32, f32, usize)>,
    pub plant_grid: Grid,
    pub tree_grid: Grid,
    pub cover_grid: Grid,
    /// Boulders: solid, and they block sight.
    pub rocks: Vec<Rock>,
    pub rock_grid: Grid,
    pub creature_grid: Grid,
    /// The living that others keep an eye on: hunters, and the giants that hunters walk round.
    pub menace_grid: Grid,
    pub water_grid: Grid,
    pub index: IdMap<usize>,
    pub time: f32,
    pub weather: Weather,
    pub wind_base: f32,
    /// Which way the wind blows this step (worked out once a step).
    #[serde(skip)]
    pub wind_now: (f32, f32),
    pub weather_timer: f32,
    pub pond_level: f32,
    pub rng: Rng,
    pub next_id: u32,
    pub log: VecDeque<LogEntry>,
    pub stats: Stats,
    pub stage_x: f32,
    pub stage_y: f32,
    pub names: HashMap<u32, String>,
    pub bookmarks: Vec<Bookmark>,
    pub quiet: bool,
    last_beat: u32,
    last_season: u32,
    last_hour: u32,
    alerts: Vec<(u32, f32, f32, Option<u32>)>,
    /// Hunters' blows landed this step (where, and on whom), for plant-eaters that see them (not saved).
    #[serde(skip)]
    attacks_seen: Vec<(f32, f32, u32, u32)>,
    /// Cries given this step, answered at its end (cries.rs).
    #[serde(skip)]
    cries: Vec<Cry>,
    pub causes: HashMap<String, u32>,
    /// The recorded past for the History window (saved separately, after the world: see history.rs).
    #[serde(skip)]
    pub history: History,
    /// Time spent per part of a step (plants etc., herds, animals), for the --bench report.
    #[serde(skip)]
    pub prof: [f64; 8],
    /// Test counters for the --soak report (not saved).
    #[serde(skip)]
    pub probe: Probe,
    /// Whether the flicker check above runs (only in --soak).
    #[serde(skip)]
    pub probe_on: bool,
    /// For each small herd on the move: how far its rearmost member trails behind the centre (this step).
    #[serde(skip)]
    pub herd_lag: IdMap<f32>,
    /// Each animal's view of the hunters around it, as of this step's start (by index in `creatures`).
    #[serde(skip)]
    pub sight: Vec<Sight>,
    /// Where the living of each kind stand in `creatures`, as of this step's start (`rebuild_index`).
    #[serde(skip)]
    pub of_kind: [Vec<u32>; NSP],
    /// The trails of animals somebody has a grudge against, and who set out lately (grudge.rs).
    #[serde(skip)]
    pub trails: Vec<grudge::Trail>,
    #[serde(skip)]
    pub rages: Vec<grudge::Rage>,
    /// Fires in the brush (see wildfire.rs; saved apart, by `fires_out`).
    #[serde(skip, default = "no_fire")]
    pub wild: wildfire::Wildfire,
    /// Rain ponds (saved after the history, where older versions of the game ignore them).
    #[serde(skip)]
    pub pools: Vec<Pool>,
    /// Head counts per species as of this step's start (cheap lookups for the hot paths).
    #[serde(skip)]
    pub counts: [usize; NSP],
    #[serde(skip)]
    pub step_count: u64,
    /// Who is hunting whom, as of this step's start: prey id -> (hunter id, hunter's group).
    #[serde(skip)]
    pub hunted_by: IdMap<Vec<(u32, Option<u32>)>>,
    name_idx: [usize; NSP],
    /// Ground-plant food on the whole island per ground-grazing mouth (refreshed every ~2 s; 0 = not yet
    /// measured).
    #[serde(skip)]
    pub food_per_mouth: f32,
    /// Huntable animals on the whole island per hunter (weighted by appetite; refreshed with the above).
    #[serde(skip)]
    pub prey_per_hunter: f32,
    /// Tree foliage on the whole island per Brachiosaurus (weighted by size; refreshed with the above).
    #[serde(skip)]
    pub foliage_per_browser: f32,
    /// Fish in the island's rivers and lakes per Baryonyx (weighted by size; refreshed with the above).
    /// (These four island-wide figures are only reported now: since wave 1 no animal acts on them.)
    #[serde(skip)]
    pub fish_per_bary: f32,
    /// (wave 1) Recolonisation from the sea: on (the default) or off, for true extinction runs.
    pub immigration: bool,
    /// Recolonisations under way, and the record of every one so far.
    pub recols: Vec<Recol>,
    pub recol_log: Vec<RecolRecord>,
    /// (wave 1) Small-game colonies (see smallgame.rs), and the animals bursting out of them right now.
    pub colonies: Vec<crate::smallgame::Colony>,
    #[serde(skip)]
    pub runners: Vec<crate::smallgame::Runner>,
    /// (Jon, 23 Dec 2026) The abandoned settlements, as the animals find their way about them (see indoors.rs; the
    /// layout is saved after the island), and the ways they are following.
    #[serde(skip)]
    pub nav: Option<std::sync::Arc<indoors::Nav>>,
    #[serde(skip)]
    pub routes: indoors::Routes,
    /// (Jon, 24 Dec 2026) The animals' life stories (see stories.rs; saved after the buildings). They only watch.
    #[serde(skip)]
    pub stories: stories::Stories,
    /// The player, in The Spy's Tale (see spy.rs). None on The Living Island.
    #[serde(skip)]
    pub spy: Option<Box<spy::Spy>>,
    /// The commando of the testing room (see commando.rs). None anywhere else.
    #[serde(skip)]
    pub commando: Option<Box<spy::commando::Commando>>,
    /// Many commandos at once, in the test battles only (see squad.rs), and what the rest of the game must know of them. Empty anywhere else.
    #[serde(skip)]
    pub squad: Option<Box<spy::commando::squad::Squad>>,
    #[serde(skip)]
    pub muster: spy::commando::squad::Muster,
    /// The hunter killers after him (see killer.rs), which animals they are, and the animals their weapons have stunned.
    #[serde(skip)]
    pub hunt: Option<Box<spy::killer::Hunt>>,
    #[serde(skip)]
    pub killer_ids: Vec<u32>,
    /// How many a mission begins with.
    #[serde(skip, default = "spy::killer::how_many")]
    pub killers_wanted: usize,
    /// He leaves a print at every step, not only here and there. (For comparison.)
    #[serde(skip, default = "spy::killer::many_prints")]
    pub many_prints: bool,
    #[serde(skip)]
    pub stunned: Vec<(u32, f32)>,
    /// When the Poacher's last egg brought the portal to life (poach.rs; worked out again from his tale when a run is carried on).
    #[serde(skip)]
    pub portal_since: Option<f32>,
    /// The Company's camp at the portal and the wrecks, in the Poacher's Tale only (betrayal.rs; worked out from the island).
    #[serde(skip)]
    pub dropped: Vec<spy::commando::squad::betrayal::Dropped>,
    #[serde(skip)]
    pub camp: Option<Box<spy::commando::squad::betrayal::Camp>>,
    /// For the simulations: other animals leave him alone, so that the hunter killers are measured by themselves.
    #[serde(skip)]
    pub spared: bool,
    /// The Tracking Test's decoy in his place (see decoy.rs).
    #[serde(skip)]
    pub decoy: Option<Box<spy::decoy::Decoy>>,
}

/// Run `f` (some steps of the island) on the simulation's pool of threads, one per CPU core, so the
/// parts of each step that can be shared out (see World::look_round) are spread across every core.
/// The calling thread waits meanwhile. In the browser, which has no threads, it simply runs `f`.
#[cfg(not(target_arch = "wasm32"))]
pub fn with_cores<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    static POOL: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| rayon::ThreadPoolBuilder::new().thread_name(|i| format!("island-{}", i)).build().expect("thread pool")).install(f)
}

#[cfg(target_arch = "wasm32")]
pub fn with_cores<R>(f: impl FnOnce() -> R) -> R {
    f()
}

/// Distance from (px, py) to the segment from (ax, ay) to (bx, by).
pub fn seg_dist(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(ax + dx * t, ay + dy * t, px, py)
}

pub fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt()
}

fn no_fire() -> wildfire::Wildfire {
    wildfire::Wildfire::new(1)
}

struct Rule {
    x: f32,
    y: f32,
    min: f32,
}

impl World {
    pub fn new(seed: u32) -> World {
        World::new_on(Terrain::generate(seed), seed)
    }

    /// A new world on the given island (the animals and plants still come from `seed`).
    pub fn new_on(terrain: Terrain, seed: u32) -> World {
        let mut rng = Rng::new(seed as u64 * 31 + 5);
        let wind_base = rng.range(0.0, std::f32::consts::TAU);
        let mut w = World {
            terrain,
            creatures: Vec::new(),
            groups: Vec::new(),
            plants: Vec::new(),
            trees: Vec::new(),
            cover: Vec::new(),
            nests: Vec::new(),
            carcasses: Vec::new(),
            effects: Vec::new(),
            blood: Vec::new(),
            sound_events: Vec::new(),
            plant_grid: Grid::new(280.0),
            tree_grid: Grid::new(120.0),
            cover_grid: Grid::new(120.0),
            rocks: Vec::new(),
            rock_grid: Grid::new(120.0),
            creature_grid: Grid::new(340.0),
            menace_grid: Grid::new(300.0),
            water_grid: Grid::new(600.0),
            index: IdMap::default(),
            of_kind: Default::default(),
            time: DAY_SECONDS * 0.1,
            weather: Weather::Mild,
            wind_base,
            wind_now: (1.0, 0.0),
            weather_timer: 38.0, // original L570
            pond_level: 1.0,
            rng,
            next_id: 1,
            log: VecDeque::new(),
            stats: Stats::default(),
            stage_x: WORLD_W * 0.52,
            stage_y: WORLD_H * 0.50,
            names: HashMap::new(),
            bookmarks: Vec::new(),
            quiet: false,
            last_beat: 0,
            last_season: 0,
            last_hour: 0,
            alerts: Vec::new(),
            attacks_seen: Vec::new(),
            cries: Vec::new(),
            causes: HashMap::new(),
            history: History::default(),
            prof: [0.0; 8],
            probe: Probe::default(),
            probe_on: false,
            herd_lag: IdMap::default(),
            sight: Vec::new(),
            trails: Vec::new(),
            rages: Vec::new(),
            wild: wildfire::Wildfire::new(seed),
            pools: Vec::new(),
            counts: [0; NSP],
            step_count: 0,
            hunted_by: IdMap::default(),
            name_idx: [0; NSP],
            food_per_mouth: 0.0,
            prey_per_hunter: 0.0,
            foliage_per_browser: 0.0,
            fish_per_bary: 0.0,
            // ISLA_IMMIGRATION=off starts an island with recolonisation from the sea switched off
            immigration: !matches!(std::env::var("ISLA_IMMIGRATION").ok().as_deref(), Some("off" | "0" | "no")),
            recols: Vec::new(),
            recol_log: Vec::new(),
            colonies: Vec::new(),
            runners: Vec::new(),
            nav: None,
            routes: Default::default(),
            stories: Default::default(),
            spy: None,
            commando: None,
            squad: None,
            muster: Default::default(),
            hunt: None,
            killer_ids: Vec::new(),
            killers_wanted: spy::killer::HOW_MANY,
            many_prints: spy::killer::many_prints(),
            stunned: Vec::new(),
            portal_since: None,
            camp: None,
            dropped: Vec::new(),
            decoy: None,
            spared: false,
        };
        for i in 0..w.terrain.water_points.len() {
            let wp = w.terrain.water_points[i];
            w.water_grid.insert(i as u32, wp.x, wp.y);
        }
        w.populate_flora();
        w.settle();
        w.populate_colonies();
        w.indoor_dens();
        w.populate_fauna();
        w.turn_out();
        // PREVIEW: ISLA_ANIMALS=<n> sets out the starting animals n times over (for trials of bigger islands)
        for _ in 1..std::env::var("ISLA_ANIMALS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(1) {
            w.populate_fauna();
        }
        let n = w.creatures.len();
        w.push_log(format!("The island wakes: {} dinosaurs roam Isla Mesozoica.", n), (230, 220, 170));
        w
    }

    // ------------------------------------------------------------------ time
    pub fn day(&self) -> u32 {
        (self.time / DAY_SECONDS) as u32 + 1
    }
    /// Hours of the island's clock since day 0 began (so hour / 24 is the day, with its fraction).
    pub fn hour(&self) -> u32 {
        (self.time / sleep::HOUR) as u32 + 24
    }
    pub fn time_of_day(&self) -> f32 {
        (self.time / DAY_SECONDS).fract()
    }
    pub fn season(&self) -> Season {
        Season::CYCLE[(self.time / SEASON_SECS) as usize % 4]
    }
    /// How far through the season it is, 0-1.
    pub fn season_frac(&self) -> f32 {
        (self.time / SEASON_SECS).fract()
    }
    /// (wave 1) Whether Brachiosaurus pods are heading up into the highlands: in the Dry Migration season,
    /// setting off early (the last third of High Wet), since the hills are a long walk for a sauropod.
    pub fn brach_uphill(&self) -> bool {
        self.season() == Season::DrySpell || (self.season() == Season::HighWet && self.season_frac() > 0.67)
    }

    pub fn ponds_active(&self) -> bool {
        self.pond_level > 0.35
    }
    /// Boulder `i` as a body `r` in radius meets it: to one too wide for its arch, the broken portal is a single thing to go round.
    fn rock_for(&self, i: usize, r: f32) -> Rock {
        let rk = self.rocks[i];
        if rk.kind != crate::ruins::PORTAL {
            return rk;
        }
        let whole = self.nav.as_ref().and_then(|n| n.ruins.portal).and_then(|p| p.round(r));
        whole.map_or(rk, |(x, y, r)| Rock { x, y, r, ..rk })
    }
    /// Direction the wind blows toward (unit vector); it veers slowly over the day.
    pub fn wind_dir(&self) -> (f32, f32) {
        let a = self.wind_angle();
        (a.cos(), a.sin())
    }
    pub fn wind_angle(&self) -> f32 {
        self.wind_base + 0.9 * (self.time / 600.0).sin() + 0.4 * (self.time / 170.0).sin()
    }

    pub fn push_log(&mut self, text: String, color: (u8, u8, u8)) {
        if self.quiet {
            return;
        }
        let day = self.day();
        self.log.push_front(LogEntry { day, text, color });
        while self.log.len() > 40 {
            self.log.pop_back();
        }
    }

    /// Leave a drop of blood (kept even in quiet forecast runs: hunters follow trails).
    pub fn drip(&mut self, x: f32, y: f32, r: f32) {
        // past 4000 drops, clear the oldest 500 in one go (removing one at a time shifted the whole
        // list on every drip)
        if self.blood.len() > 4000 {
            self.blood.drain(..500);
        }
        let size = (r * 0.25).clamp(2.0, 7.0) * self.rng.range(0.7, 1.3);
        self.blood.push(BloodDrop { x, y, age: 0.0, size });
    }

    /// The freshest blood within `r` (for hunters following a trail).
    pub fn freshest_blood(&self, x: f32, y: f32, r: f32) -> Option<(f32, f32, f32)> {
        self.blood
            .iter()
            .filter(|b| dist(x, y, b.x, b.y) < r)
            .min_by(|a, b| a.age.partial_cmp(&b.age).unwrap())
            .map(|b| (b.x, b.y, b.age))
    }

    /// Something to be heard at (x, y); see `heard`. It has no effect on the animals.
    pub fn hear(&mut self, what: usize, x: f32, y: f32, sp: usize) {
        if !self.quiet && self.sound_events.len() < 32 {
            self.sound_events.push((what, x, y, sp));
        }
    }

    pub fn fx(&mut self, kind: Fx, x: f32, y: f32, sp: usize, angle: f32, r: f32) {
        // voices: roars of hunters, growls of tempers and defenders, calls, alarms
        let voice = match kind {
            Fx::Roar => Some(if SPECIES[sp].diet == Diet::Carn { heard::CALL } else { heard::THREAT }),
            Fx::Call => Some(heard::CALL),
            Fx::Alarm => Some(heard::ALARM),
            Fx::Shove => Some(heard::THREAT),
            Fx::Bite if SPECIES[sp].diet == Diet::Carn => Some(heard::THREAT),
            _ => None,
        };
        self.fx_as(kind, x, y, sp, angle, r, voice);
        if kind == Fx::Bite {
            self.hear(heard::BLOW, x, y, sp);
        }
    }

    /// `fx` with a voice of its own.
    pub fn fx_as(&mut self, kind: Fx, x: f32, y: f32, sp: usize, angle: f32, r: f32, voice: Option<usize>) {
        // (a hungry hunter may hear it too: cries.rs)
        if matches!(kind, Fx::Alarm | Fx::Call | Fx::Roar) {
            self.overheard(x, y, sp);
        }
        if self.quiet || self.effects.len() > 700 {
            return;
        }
        // (litter lingers, so it has its own, lower ceiling)
        if kind == Fx::LeafLitter && self.effects.iter().filter(|e| e.kind == Fx::LeafLitter).count() > 300 {
            return;
        }
        let dur = match kind {
            Fx::Bite => 0.45,
            Fx::Takedown => 2.5,
            Fx::Call => 2.2,
            Fx::Roar => 1.6,
            Fx::Alarm => 1.0,
            Fx::Hearts => 2.5,
            Fx::Shove => 0.7,
            Fx::Splash => 0.8,
            Fx::BloodSpray => 0.7,
            Fx::Leaves => 1.4,
            Fx::LeafLitter => 22.0,
            Fx::Cry => 1.8,
            Fx::Dodge => 1.2,
        };
        self.effects.push(Effect { kind, x, y, age: 0.0, dur, sp, angle, r });
        if let Some(v) = voice {
            self.hear(v, x, y, sp);
        }
    }

    pub fn name_of(&self, id: u32, sp: usize) -> String {
        self.names.get(&id).cloned().unwrap_or_else(|| format!("{} #{}", SPECIES[sp].name, id))
    }
    pub fn is_bookmarked(&self, id: u32) -> bool {
        self.bookmarks.iter().any(|b| b.id == id)
    }
    pub fn toggle_bookmark(&mut self, id: u32) {
        if let Some(p) = self.bookmarks.iter().position(|b| b.id == id) {
            self.bookmarks.remove(p);
        } else if let Some(c) = self.get(id).copied() {
            self.bookmarks.push(Bookmark {
                id,
                sp: c.sp,
                male: c.male,
                stats: c.stats,
                eff: std::array::from_fn(|k| c.stat(k)),
                age: c.age,
                generation: c.generation,
                alive: true,
                death: String::new(),
                kills: c.total_kills(),
                kill_list: c.kill_list(),
                injuries: c.injury_text(),
            });
        }
    }
    fn refresh_bookmarks(&mut self) {
        for i in 0..self.bookmarks.len() {
            let id = self.bookmarks[i].id;
            if let Some(c) = self.get(id).copied() {
                let b = &mut self.bookmarks[i];
                b.eff = std::array::from_fn(|k| c.stat(k));
                b.age = c.age;
                b.kills = c.total_kills();
                b.kill_list = c.kill_list();
                b.injuries = c.injury_text();
            }
        }
    }

    // ------------------------------------------------------------- placement
    fn random_land_point(&mut self, prefs: &[Biome], tries: usize) -> (f32, f32, Biome) {
        let mut fallback = None;
        for _ in 0..tries.max(1) * 40 {
            let x = self.rng.range(500.0, WORLD_W - 500.0);
            let y = self.rng.range(450.0, WORLD_H - 450.0);
            let b = self.terrain.biome_at(x, y);
            if b == Biome::Ocean {
                continue;
            }
            if prefs.is_empty() || prefs.contains(&b) {
                return (x, y, b);
            }
            if fallback.is_none() {
                fallback = Some((x, y, b));
            }
        }
        fallback.unwrap_or((self.stage_x, self.stage_y, Biome::Plains))
    }

    fn find_land_point(&mut self, prefs: &[Biome]) -> (f32, f32) {
        let (x, y, _) = self.random_land_point(prefs, 20);
        (x, y)
    }

    /// Like the original findSpacedLandPoint(prefs, avoidRules, 75, ...): best of 75 tries.
    fn find_spaced_land_point(&mut self, prefs: &[Biome], rules: &[Rule]) -> (f32, f32) {
        let mut best = (self.stage_x, self.stage_y);
        let mut best_violation = f32::MAX;
        for _ in 0..75 {
            let (x, y, _) = self.random_land_point(prefs, 5);
            let mut violation = 0.0;
            for r in rules {
                let d = dist(x, y, r.x, r.y);
                if d < r.min {
                    violation += r.min - d;
                }
            }
            if violation < best_violation {
                best_violation = violation;
                best = (x, y);
                if violation == 0.0 {
                    break;
                }
            }
        }
        best
    }

    fn near_point_land(&mut self, x: f32, y: f32, spread: f32) -> (f32, f32) {
        for _ in 0..30 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(0.0, spread);
            let px = x + a.cos() * r;
            let py = y + a.sin() * r;
            if self.terrain.is_land(px, py) {
                return (px, py);
            }
        }
        (x, y)
    }

    /// The next place on land for a hunter snapping up small prey: always on round the same way, so that it works the
    /// ground in a loop. (Turning at random it paced to and fro; going straight on, it strolled away from the prey it had lost.)
    fn point_round(&mut self, c: &Creature, spread: f32) -> (f32, f32) {
        let way = if c.speed_now > 2.0 { c.vy.atan2(c.vx) } else { c.heading };
        let side = if c.id % 2 == 0 { 1.0 } else { -1.0 };
        for k in 0..12 {
            let a = way + side * (self.rng.range(0.6, 1.3) + 0.3 * k as f32);
            let r = self.rng.range(0.3, 0.6) * spread;
            let (x, y) = (c.x + a.cos() * r, c.y + a.sin() * r);
            if self.terrain.is_land(x, y) && self.can_get_to(c, x, y) {
                return (x, y);
            }
        }
        self.near_point_land(c.x, c.y, spread)
    }

    fn populate_flora(&mut self) {
        let mut placed = 0;
        let mut guard = 0;
        while placed < by_area(8200) && guard < by_area(60000) {
            guard += 1;
            let x = 450.0 + self.rng.f() * (WORLD_W - 900.0);
            let y = 400.0 + self.rng.f() * (WORLD_H - 800.0);
            let b = self.terrain.biome_at(x, y);
            // original resources (L930-957): fish in rivers and lakes, crabs on half the coast
            // Wave 1: several plant kinds, each easier for some species to digest (see species::digest)
            let r = self.rng.f();
            let (max, kind) = match b {
                Biome::Ocean => continue,
                Biome::Jungle => {
                    // cycads grow at the jungle's edges; fruiting shrubs here and there
                    let edge = (0..4).any(|k| {
                        let a = k as f32 * std::f32::consts::FRAC_PI_2;
                        self.terrain.biome_at(x + a.cos() * 450.0, y + a.sin() * 450.0) != Biome::Jungle
                    });
                    if edge && r < 0.4 {
                        (24.0, P_CYCAD)
                    } else if (edge && r < 0.55) || (!edge && r < 0.15) {
                        (22.0, P_FRUIT)
                    } else {
                        (30.0, P_JUNGLE)
                    }
                }
                Biome::Plains => {
                    // horsetails at the margins of rivers and ponds; fern prairie; a few fruiting shrubs
                    let margin = self.terrain.water_at(x, y) == Water::None
                        && (0..4).any(|k| {
                            let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                            self.terrain.water_at(x + a.cos() * 260.0, y + a.sin() * 260.0) != Water::None
                        });
                    if margin && r < 0.6 {
                        (26.0, P_HORSETAIL)
                    } else if r < 0.42 {
                        (24.0, P_FERN)
                    } else if r < 0.52 {
                        (18.0, P_FRUIT)
                    } else {
                        (22.0, P_PLAINS)
                    }
                }
                Biome::River => {
                    // (fish are a little scarcer: a quarter of the permanent-water spots hold bank plants
                    // instead, and shoals are smaller - 32, was 40; half the bank plants are horsetails)
                    if self.terrain.water_at(x, y) == Water::Seasonal || self.rng.chance(0.25) {
                        if r < 0.5 {
                            (26.0, P_HORSETAIL)
                        } else {
                            (26.0, P_BANK)
                        }
                    } else {
                        (32.0, FISH)
                    }
                }
                Biome::Highlands => {
                    if r < 0.35 {
                        (16.0, P_CYCAD)
                    } else if r < 0.45 {
                        (16.0, P_FERN)
                    } else {
                        (13.0, P_HIGHLAND)
                    }
                }
                Biome::Coast => {
                    if self.rng.chance(0.5) {
                        (20.0, CRAB)
                    } else if r < 0.15 {
                        (12.0, P_FRUIT)
                    } else {
                        (9.0, P_COAST)
                    }
                }
            };
            let max = max * self.rng.range(0.7, 1.2);
            let i = self.plants.len() as u32;
            let food = max * self.rng.range(0.6, 1.0);
            self.plants.push(Plant { x, y, food, max, kind, vigor: 1.0 });
            self.plant_grid.insert(i, x, y);
            placed += 1;
        }
        for _ in 0..by_area(3200) {
            let (x, y) = self.find_land_point(&[Biome::Jungle, Biome::Plains, Biome::River, Biome::Highlands]);
            let r = 18.0 + self.rng.f() * 20.0;
            let i = self.cover.len() as u32;
            self.cover.push(Cover { x, y, r });
            self.cover_grid.insert(i, x, y);
        }
        for _ in 0..by_area(4600) {
            let x = 500.0 + self.rng.f() * (WORLD_W - 1000.0);
            let y = 420.0 + self.rng.f() * (WORLD_H - 840.0);
            let b = self.terrain.biome_at(x, y);
            let (p, kind, r) = match b {
                Biome::Jungle => (0.95, 0u8, self.rng.range(26.0, 44.0)),
                Biome::Plains => (0.35, 1u8, self.rng.range(20.0, 32.0)),
                // (conifers, the high browse, stand on the hills and at the jungle's upper edges)
                Biome::Highlands => {
                    if self.rng.chance(0.55) {
                        (0.75, T_CONIFER, self.rng.range(20.0, 32.0))
                    } else {
                        (0.55, 2u8, self.rng.range(16.0, 26.0))
                    }
                }
                Biome::Coast => (0.5, 3u8, self.rng.range(14.0, 20.0)),
                _ => continue,
            };
            if !self.rng.chance(p) {
                continue;
            }
            let max = r * 1.6;
            let i = self.trees.len() as u32;
            self.trees.push(Tree { x, y, r, kind, foliage: max, max });
            self.tree_grid.insert(i, x, y);
        }
        // Boulders in every biome (more on the hills, fewer on soft ground): solid, and they block sight.
        for _ in 0..by_area(2600) {
            let x = 500.0 + self.rng.f() * (WORLD_W - 1000.0);
            let y = 420.0 + self.rng.f() * (WORLD_H - 840.0);
            let p = match self.terrain.biome_at(x, y) {
                Biome::Highlands => 0.6,
                Biome::Plains => 0.3,
                Biome::Jungle => 0.25,
                Biome::Coast => 0.3,
                _ => continue,
            };
            if self.terrain.water_at(x, y) != Water::None || !self.rng.chance(p) {
                continue;
            }
            let r = self.rng.range(14.0, 34.0) * if self.terrain.biome_at(x, y) == Biome::Highlands { 1.3 } else { 1.0 };
            // never on a drinking place, a food plant or a tree (animals would be stuck trying to reach them)
            if self.nearest_water(x, y, false).map_or(false, |w| w.2 < r + 90.0) {
                continue;
            }
            let mut near = Vec::new();
            self.plant_grid.query(x, y, r + 40.0, &mut near);
            if near.iter().any(|&j| dist(x, y, self.plants[j as usize].x, self.plants[j as usize].y) < r + 25.0) {
                continue;
            }
            self.tree_grid.query(x, y, r + 60.0, &mut near);
            if near.iter().any(|&j| dist(x, y, self.trees[j as usize].x, self.trees[j as usize].y) < r + self.trees[j as usize].r) {
                continue;
            }
            let mut out = Vec::new();
            self.rock_grid.query(x, y, 120.0, &mut out);
            if out.iter().any(|&j| dist(x, y, self.rocks[j as usize].x, self.rocks[j as usize].y) < r + self.rocks[j as usize].r + 30.0) {
                continue;
            }
            let i = self.rocks.len() as u32;
            let kind = self.rng.below(64) as u8;
            self.rocks.push(Rock { x, y, r, kind });
            self.rock_grid.insert(i, x, y);
        }
    }

    fn new_creature(&mut self, sp: usize, x: f32, y: f32, adult_scale: f32, male: bool, born: bool) -> Creature {
        let def = &SPECIES[sp];
        let id = self.next_id;
        self.next_id += 1;
        // starting ages spread over the whole adult life, so the island opens with some elders
        let age = if born { 0.0 } else { self.rng.range(def.growth_s(), def.lifespan_s() * 0.85) };
        let heading = self.rng.range(0.0, std::f32::consts::TAU);
        let hunger = self.rng.range(70.0, 95.0);
        let thirst = self.rng.range(70.0, 95.0);
        let breed_cd = self.rng.range(30.0, 400.0);
        let walk_phase = self.rng.range(0.0, 6.28);
        let fatigue = self.rng.f() * 26.0; // original L1159
        let sleep_need = if born { 20.0 } else { (sleep::usual_need(sp, self.time_of_day()) + self.rng.range(-8.0, 8.0)).clamp(0.0, 90.0) };
        let mut stats = random_stats(&mut self.rng);
        let bias = species_bonus(sp);
        for k in 0..6 {
            stats[k] = (stats[k] + bias[k]).min(10.0);
        }
        let look = Look::random(&mut self.rng);
        let mut c = Creature {
            id,
            sp,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            heading,
            male,
            age,
            adult_scale,
            born,
            generation: 0,
            stats,
            look,
            health: 0.0,
            hunger,
            thirst,
            state: State::Wandering,
            tx: x,
            ty: y,
            target_id: None,
            group: None,
            alive: true,
            attack_cd: 0.0,
            breed_cd,
            chase_t: 0.0,
            hunt_rest: 0.0,
            wander_t: 0.0,
            flee_t: 0.0,
            fx: x,
            fy: y,
            slot_x: 0.0,
            slot_y: 0.0,
            home_x: x,
            home_y: y,
            walk_phase,
            grade: 0.0,
            effort: 1.0,
            depth: 0.0,
            speed_now: 0.0,
            nest: None,
            irate: 0.0,
            irate_at: None,
            lunge_t: 0.0,
            hurt_t: 0.0,
            vocal_cd: 0.0,
            court_t: 0.0,
            courted_t: 0.0,
            bleed_t: 0.0,
            burn: 0.0,
            harm: harm::Harm::default(),
            fracture_t: 0.0,
            straggling: false,
            with_mate: false,
            patience: 0.0,
            committed_to: None,
            kills_by: [0; NSP],
            drove_off: 0,
            losses: [0; NSP],
            phobia: 0,
            spots: [Spot::default(); 4],
            wound_minor: 0.0,
            wound_serious: 0.0,
            broken_leg: 0.0,
            lame: false,
            lost_limb: false,
            eyes_lost: 0,
            blood_t: 0.0,
            last_seen_x: x,
            last_seen_y: y,
            search_t: 0.0,
            panic: 0.0,
            stumble_t: 0.0,
            last_health: 0.0,
            ties: Default::default(),
            pause_t: 0.0,
            pause_cd: 0.0,
            temper: random_temper(id, x, y),
            lure: Lure::None,
            curio: (-1e6, -1e6),
            curio_t: 0.0,
            curio_look: 0.0,
            curio_cd: 0.0,
            den: (x, y),
            den_n: 0,
            hole: (-1.0, -1.0),
            hole_t: 0.0,
            side: 0.0,
            side_t: 0.0,
            siege: Default::default(),
            hide_t: 0.0,
            cry_cd: 0.0,
            unease: 0.0,
            unease_at: (0.0, 0.0),
            heed: Heed::None,
            heed_id: 0,
            heed_at: (0.0, 0.0),
            skirt: (0.0, 0.0),
            skirt_for: (0.0, 0.0),
            skirt_t: 0.0,
            casting: false,
            retreat: (0.0, 0.0, 0.0),
            trail_done: 0.0,
            mind: Default::default(),
            hound: Default::default(),
            heed_t: 0.0,
            dry: (-1.0, -1.0),
            dry_t: 0.0,
            fatigue,
            sleep_t: 0.0,
            rest_t: 0.0,
            sleep_need,
            bed: (x, y),
            has_bed: false,
            bed_t: 0.0,
            good_nights: 0,
            wakings: 0,
            rouse_t: 0.0,
            dim: 0.0,
            stealth: false,
            charge_t: 0.0,
            judge_err: 0.0,
            washed: false,
            wave: 0,
            trail: [(x, y); TRAIL_LEN],
            trail_head: 0,
            trail_t: 0.0,
            travelled: 0.0,
            cause: "",
        };
        c.health = c.max_health();
        c
    }

    fn spawn(&mut self, sp: usize, x: f32, y: f32, scale: f32, male: bool, group: Option<u32>) -> u32 {
        let mut c = self.new_creature(sp, x, y, scale, male, false);
        c.group = group;
        let spread = 30.0 + 18.0 * 6f32.sqrt();
        c.slot_x = self.rng.range(-spread, spread);
        c.slot_y = self.rng.range(-spread, spread);
        let id = c.id;
        self.creatures.push(c);
        id
    }

    fn new_group(&mut self, sp: usize, x: f32, y: f32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let timer = self.rng.range(40.0, 120.0);
        let k = self.name_idx[sp];
        self.name_idx[sp] += 1;
        let label = match sp {
            PARA => format!("Herd {}", HERD_ROMAN[k % 16]),
            DRYO => format!("Drift {}", DRIFT_ALPHA[k % 16]),
            BRACH => format!("Pod {}", k + 1),
            DEINO => format!("Pack {}", PACK_GREEK[k % 10]),
            UTAH => format!("Band {}", PACK_GREEK[k % 10]),
            VELO => format!("Swift Pack {}", PACK_GREEK[k % 10]),
            PSIT => format!("Troop {}", k + 1),
            TRIC => format!("Horn Herd {}", HERD_ROMAN[k % 16]),
            PROTO => format!("Dune Herd {}", k + 1),
            STRU => format!("Flock {}", k + 1),
            STEG => format!("Plate Herd {}", k + 1),
            PACH => format!("Dome Band {}", k + 1),
            _ => format!("Group {}", k + 1),
        };
        self.groups.push(Group {
            label,
            id,
            sp,
            cx: x,
            cy: y,
            tx: x,
            ty: y,
            state: GroupState::CalmGrazing,
            timer,
            count: 0,
            alarm_t: 0.0,
            alarm_x: 0.0,
            alarm_y: 0.0,
            hunt_target: None,
            alarm_pred: None,
            leader: None,
            charge_t: 0.0,
            asleep: 0,
            roost: None,
            roost_day: 0,
            food_check_t: 0.0,
            local_food: 100.0,
            fear_here: 0.0,
        });
        id
    }

    fn spawn_group(&mut self, sp: usize, x: f32, y: f32, n: usize) {
        let g = self.new_group(sp, x, y);
        for k in 0..n {
            let (px, py) = self.near_point_land(x, y, 90.0 + n as f32 * 12.0);
            let scale = 0.86 + self.rng.f() * 0.14;
            self.spawn(sp, px, py, scale, k % 2 == 0, Some(g));
        }
    }

    fn populate_fauna(&mut self) {
        use Biome::*;
        let mut best = (self.stage_x, self.stage_y);
        for r in 0..200 {
            let a = r as f32 * 0.9;
            let d = r as f32 * 40.0;
            let x = WORLD_W * 0.52 + a.cos() * d;
            let y = WORLD_H * 0.50 + a.sin() * d;
            if matches!(self.terrain.biome_at(x, y), Plains | Jungle) {
                best = (x, y);
                break;
            }
        }
        let (sx, sy) = best;
        self.stage_x = sx;
        self.stage_y = sy;
        let (px, py) = self.near_point_land(sx + 260.0, sy + 120.0, 120.0);
        self.spawn_group(PARA, px, py, 6);
        for _ in 0..7 {
            let (x, y) = self.find_land_point(&[Plains, River]);
            self.spawn_group(PARA, x, y, 6);
        }
        let (dx, dy) = self.near_point_land(sx - 240.0, sy - 140.0, 120.0);
        self.spawn_group(DRYO, dx, dy, 6);
        for d in 0..8 {
            let (x, y) = self.find_land_point(&[Plains, Jungle]);
            self.spawn_group(DRYO, x, y, if d < 6 { 6 } else { 5 });
        }
        for _ in 0..4 {
            let (x, y) = self.find_land_point(&[Jungle, Plains]);
            self.spawn_group(BRACH, x, y, 4);
        }
        let mut packs = Vec::new();
        // (twelve packs of four, was six: Jon, 23 Dec 2026)
        for _ in 0..12 {
            let (x, y) = self.find_land_point(&[Jungle, Plains]);
            packs.push((x, y));
            self.spawn_group(DEINO, x, y, 4);
        }
        let mut preds: Vec<(f32, f32, usize)> = Vec::new();
        let stage_bary = self.nearest_water(sx, sy, true).map(|(x, y, _)| (x, y)).unwrap_or((sx, sy));
        self.spawn(BARY, stage_bary.0, stage_bary.1, 0.93, true, None);
        preds.push((stage_bary.0, stage_bary.1, BARY));
        for i in 0..SPECIES[BARY].initial_count - 1 {
            let mut rules: Vec<Rule> = preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 1550.0 }).collect();
            rules.extend(packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 750.0 }));
            let (x, y) = self.find_spaced_land_point(&[River], &rules);
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(BARY, x, y, s, i % 2 == 0, None);
            preds.push((x, y, BARY));
        }
        for i in 0..SPECIES[TREX].initial_count {
            let mut rules = vec![Rule { x: sx, y: sy, min: 1150.0 }];
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: if p.2 == TREX { 2250.0 } else { 1250.0 } }));
            rules.extend(packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 850.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[TREX].preferred, &rules);
            let s = 0.88 + self.rng.f() * 0.12;
            self.spawn(TREX, x, y, s, i % 2 != 0, None);
            preds.push((x, y, TREX));
        }
        let mut anky: Vec<(f32, f32)> = Vec::new();
        for i in 0..SPECIES[ANKY].initial_count {
            let mut rules: Vec<Rule> = anky.iter().map(|p| Rule { x: p.0, y: p.1, min: 560.0 }).collect();
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 520.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[ANKY].preferred, &rules);
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(ANKY, x, y, s, i % 2 != 0, None);
            anky.push((x, y));
        }
        let mut ovi: Vec<(f32, f32)> = Vec::new();
        for i in 0..SPECIES[OVI].initial_count {
            let mut rules: Vec<Rule> = ovi.iter().map(|p| Rule { x: p.0, y: p.1, min: 420.0 }).collect();
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 580.0 }));
            rules.extend(packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 580.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[OVI].preferred, &rules);
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(OVI, x, y, s, i % 2 != 0, None);
            ovi.push((x, y));
        }
        // Utahraptor: eight loose packs of three (was four: Jon, 23 Dec 2026), away from the Deinonychus packs and big predators
        for _ in 0..8 {
            let mut rules: Vec<Rule> = packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 1400.0 }).collect();
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 900.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[UTAH].preferred, &rules);
            packs.push((x, y));
            self.spawn_group(UTAH, x, y, 3);
        }
        // Troodon: solitary, well spaced and well away from predators
        let mut troo: Vec<(f32, f32)> = Vec::new();
        for i in 0..SPECIES[TROO].initial_count {
            let mut rules: Vec<Rule> = troo.iter().map(|p| Rule { x: p.0, y: p.1, min: 600.0 }).collect();
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 700.0 }));
            rules.extend(packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 700.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[TROO].preferred, &rules);
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(TROO, x, y, s, i % 2 != 0, None);
            troo.push((x, y));
        }
        // Psittacosaurus: seven troops of six in the jungle and along the rivers
        for _ in 0..7 {
            let (x, y) = self.find_land_point(SPECIES[PSIT].preferred);
            self.spawn_group(PSIT, x, y, 6);
        }
        // Velociraptor: five tight packs of four, away from the other raptor packs and big hunters
        for _ in 0..5 {
            let mut rules: Vec<Rule> = packs.iter().map(|p| Rule { x: p.0, y: p.1, min: 1100.0 }).collect();
            rules.extend(preds.iter().map(|p| Rule { x: p.0, y: p.1, min: 900.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[VELO].preferred, &rules);
            packs.push((x, y));
            self.spawn_group(VELO, x, y, 4);
        }
        // (wave 2) Triceratops: four herds of six out on the plains
        for _ in 0..4 {
            let (x, y) = self.find_land_point(SPECIES[TRIC].preferred);
            self.spawn_group(TRIC, x, y, 6);
        }
        // Protoceratops: five herds of eight on the coast and in dry country
        for _ in 0..5 {
            let (x, y) = self.find_land_point(SPECIES[PROTO].preferred);
            self.spawn_group(PROTO, x, y, 8);
        }
        // Struthiomimus: four flocks of six on the plains
        for _ in 0..4 {
            let (x, y) = self.find_land_point(SPECIES[STRU].preferred);
            self.spawn_group(STRU, x, y, 6);
        }
        // Deinosuchus: solitary, in the rivers and lakes, well apart and away from the Baryonyx
        let mut crocs: Vec<(f32, f32)> = Vec::new();
        for i in 0..SPECIES[DSUC].initial_count {
            let mut rules: Vec<Rule> = crocs.iter().map(|p| Rule { x: p.0, y: p.1, min: 2400.0 }).collect();
            rules.extend(preds.iter().filter(|p| p.2 == BARY).map(|p| Rule { x: p.0, y: p.1, min: 1000.0 }));
            let (x, y) = self.find_spaced_land_point(&[River], &rules);
            let (x, y) = self.nearest_water(x, y, true).filter(|w| w.2 < 400.0).map_or((x, y), |w| (w.0, w.1));
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(DSUC, x, y, s, i % 2 == 0, None);
            crocs.push((x, y));
        }
        // (wave 3) Stegosaurus: three small herds (5, 5 and 4) where jungle meets open ground
        for n in [5, 5, 4] {
            let (x, y) = self.find_land_point(SPECIES[STEG].preferred);
            self.spawn_group(STEG, x, y, n);
        }
        // Pachycephalosaurus: four bands of four in the uplands
        for _ in 0..4 {
            let (x, y) = self.find_land_point(&[Highlands]);
            self.spawn_group(PACH, x, y, 4);
        }
        // Carnotaurus: solitary, out on the plains, well apart and away from the T. rex
        let mut carnos: Vec<(f32, f32)> = Vec::new();
        for i in 0..SPECIES[CARN].initial_count {
            let mut rules: Vec<Rule> = carnos.iter().map(|p| Rule { x: p.0, y: p.1, min: 2400.0 }).collect();
            rules.extend(preds.iter().filter(|p| p.2 == TREX).map(|p| Rule { x: p.0, y: p.1, min: 1200.0 }));
            let (x, y) = self.find_spaced_land_point(SPECIES[CARN].preferred, &rules);
            let s = 0.86 + self.rng.f() * 0.14;
            self.spawn(CARN, x, y, s, i % 2 == 0, None);
            carnos.push((x, y));
        }
        self.rebuild_index();
    }

    pub fn rebuild_index(&mut self) {
        self.index.clear();
        self.creature_grid.clear();
        self.menace_grid.clear();
        self.counts = [0; NSP];
        self.of_kind.iter_mut().for_each(Vec::clear);
        for v in self.hunted_by.values_mut() {
            v.clear();
        }
        for (i, c) in self.creatures.iter().enumerate() {
            self.index.insert(c.id, i);
            self.creature_grid.insert(i as u32, c.x, c.y);
            if self.spy.as_ref().map_or(false, |s| s.id == c.id) {
                continue; // (the player is nobody's kind)
            }
            if self.killer_ids.contains(&c.id) {
                // (nor are those that hunt him, but animals keep clear of them as of any hunter)
                self.menace_grid.insert(i as u32, c.x, c.y);
                continue;
            }
            if c.alive {
                self.counts[c.sp] += 1;
                self.of_kind[c.sp].push(i as u32);
                if c.is_carn() || armoured(c) {
                    self.menace_grid.insert(i as u32, c.x, c.y);
                }
                if let Some(t) = c.target_id {
                    self.hunted_by.entry(t).or_default().push((c.id, c.group));
                }
            }
        }
        if self.hunted_by.len() > 4000 {
            self.hunted_by.retain(|_, v| !v.is_empty());
        }
    }

    pub fn count(&self, sp: usize) -> usize {
        self.creatures.iter().filter(|c| c.alive && c.sp == sp && !self.muster.ids.contains(&c.id)).count()
    }

    /// Living animals of each species.
    pub fn head_counts(&self) -> [u32; NSP] {
        let mut n = [0u32; NSP];
        for c in self.creatures.iter().filter(|c| c.alive && !self.killer_ids.contains(&c.id) && !self.muster.ids.contains(&c.id)) {
            n[c.sp] += 1;
        }
        n
    }

    pub fn get(&self, id: u32) -> Option<&Creature> {
        self.index.get(&id).and_then(|&i| self.creatures.get(i)).filter(|c| c.alive && c.id == id)
    }

    fn group_idx(&self, id: u32) -> Option<usize> {
        self.groups.iter().position(|g| g.id == id)
    }

    pub fn nearest_water(&self, x: f32, y: f32, permanent_only: bool) -> Option<(f32, f32, f32)> {
        // (rain ponds count unless only permanent water will do)
        let pool = if permanent_only {
            None
        } else {
            self.pools.iter().filter_map(|p| p.drink_point(x, y)).filter(|w| self.can_drink_at(w.0, w.1)).chain(self.town_water(x, y, |x, y| self.can_drink_at(x, y))).min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
        };
        let found = self.nearest_mapped_water(x, y, permanent_only);
        match (found, pool) {
            (Some(f), Some(p)) => Some(if p.2 < f.2 { p } else { f }),
            (f, p) => f.or(p),
        }
    }

    /// Whether (x, y) is standing in water an animal can drink: a river, lake, full seasonal pond or rain
    /// pond.
    pub fn drinkable_at(&self, x: f32, y: f32) -> bool {
        let w = self.terrain.water_at(x, y);
        (w != Water::None && (w != Water::Seasonal || self.ponds_active())) || self.pools.iter().any(|p| p.contains(x, y)) || self.in_town_water(x, y)
    }

    /// How much species `sp` likes the place (x, y): its habitat from the literature (species::habitat),
    /// knowing whether the place is dry country (over 1500 from permanent water) and whether a rain pond
    /// holds water within 1500.
    pub fn habitat_at(&self, sp: usize, x: f32, y: f32) -> f32 {
        let b = self.terrain.biome_at(x, y);
        let dry = self.nearest_mapped_water(x, y, true).map_or(true, |w| w.2 > 1500.0);
        let pond = self.pools.iter().any(|p| p.wet() && dist(p.x, p.y, x, y) < 1500.0);
        // (pods set off for the hills shortly before the Dry Migration season: see brach_uphill)
        let season = if sp == BRACH && self.brach_uphill() { Season::DrySpell } else { self.season() };
        habitat(sp, b, season, dry, pond)
    }

    fn nearest_mapped_water(&self, x: f32, y: f32, permanent_only: bool) -> Option<(f32, f32, f32)> {
        let mut out = Vec::new();
        let active = self.ponds_active();
        let mut r = 900.0;
        while r <= 20000.0 {
            self.water_grid.query(x, y, r, &mut out);
            let mut best: Option<(f32, f32, f32)> = None;
            for &i in &out {
                let wp = self.terrain.water_points[i as usize];
                if !wp.permanent && (permanent_only || !active) {
                    continue;
                }
                let d = dist(x, y, wp.x, wp.y);
                if d <= r && best.map_or(true, |b| d < b.2) && self.can_drink_at(wp.x, wp.y) {
                    best = Some((wp.x, wp.y, d));
                }
            }
            if best.is_some() {
                return best;
            }
            r *= 2.0;
        }
        None
    }

    /// Where an animal goes to drink: the nearest water - but a plant-eater that isn't parched (thirst
    /// 15+) and isn't starving passes up water inside a place it fears for the nearest it doesn't fear,
    /// if that is no more than twice as far (plus 600).
    pub fn water_for(&self, c: &Creature) -> Option<(f32, f32, f32)> {
        let near = self.nearest_water(c.x, c.y, false)?;
        if c.def().diet != Diet::Herb || c.thirst < 15.0 || !shuns(c, near.0, near.1) {
            return Some(near);
        }
        let reach = (near.2 * 2.0 + 600.0).min(5000.0);
        let active = self.ponds_active();
        let mut out = Vec::new();
        self.water_grid.query(c.x, c.y, reach, &mut out);
        let mut best: Option<(f32, f32, f32)> = None;
        for &i in &out {
            let wp = self.terrain.water_points[i as usize];
            if !wp.permanent && !active {
                continue;
            }
            let d = dist(c.x, c.y, wp.x, wp.y);
            if d <= reach && !shuns(c, wp.x, wp.y) && best.map_or(true, |b| d < b.2) && self.can_drink_at(wp.x, wp.y) {
                best = Some((wp.x, wp.y, d));
            }
        }
        for p in &self.pools {
            if let Some((x, y, d)) = p.drink_point(c.x, c.y) {
                if d <= reach && !shuns(c, x, y) && best.map_or(true, |b| d < b.2) {
                    best = Some((x, y, d));
                }
            }
        }
        if let Some(t) = self.town_water(c.x, c.y, |x, y| !shuns(c, x, y)) {
            if t.2 <= reach && best.map_or(true, |b| t.2 < b.2) {
                best = Some(t);
            }
        }
        best.or(Some(near))
    }

    pub fn creature_at(&self, x: f32, y: f32, slack: f32) -> Option<u32> {
        let mut best: Option<(u32, f32)> = None;
        for c in self.creatures.iter().filter(|c| c.alive) {
            let d = dist(x, y, c.x, c.y);
            if d < c.radius() * c.draw_scale() + slack && best.map_or(true, |b| d < b.1) {
                best = Some((c.id, d));
            }
        }
        best.map(|b| b.0)
    }

    fn in_cover(&self, x: f32, y: f32) -> bool {
        if self.wild.scar_at(x, y, self.time) > 0.5 {
            return false;
        }
        self.cover_grid.any(x, y, 60.0, |i| {
            let cv = &self.cover[i];
            dist(x, y, cv.x, cv.y) < cv.r
        })
    }

    /// Whether hills block the view between two points (eyes ~25 units above ground).
    pub fn line_of_sight(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        let ha = self.terrain.height_at(ax, ay) + 25.0;
        let hb = self.terrain.height_at(bx, by) + 25.0;
        for k in 1..7 {
            let t = k as f32 / 7.0;
            let h = self.terrain.height_at(ax + (bx - ax) * t, ay + (by - ay) * t);
            if h > ha + (hb - ha) * t + 12.0 {
                return false;
            }
        }
        true
    }

    /// Whether foliage (tree canopies, thick undergrowth) or a boulder stands between two points (for walls and
    /// windows see `view_share` in indoors.rs). Close up nothing hides: animals within 70 smell and hear each other. Big animals (radius 18+) stand
    /// above the undergrowth, though trees and boulders still hide them.
    pub fn view_blocked(&self, ax: f32, ay: f32, bx: f32, by: f32, target_r: f32) -> bool {
        let d = dist(ax, ay, bx, by);
        if d < 70.0 {
            return false;
        }
        // (an aeroplane's body is long and thin: the points looked at below could miss it)
        if self.nav.as_ref().is_some_and(|n| n.ruins.planes.iter().any(|p| p.between(ax, ay, bx, by))) {
            return true;
        }
        let steps = ((d / 32.0) as usize).clamp(2, 16);
        for k in 1..steps {
            let t = k as f32 / steps as f32;
            let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
            // the edge of a bush doesn't hide what stands at it
            if dist(x, y, ax, ay) < 35.0 || dist(x, y, bx, by) < 35.0 {
                continue;
            }
            if self.rock_grid.any(x, y, 50.0, |i| {
                let r = &self.rocks[i];
                dist(x, y, r.x, r.y) < r.r
            }) {
                return true;
            }
            if self.tree_grid.any(x, y, 60.0, |i| {
                let t = &self.trees[i];
                dist(x, y, t.x, t.y) < t.r * 0.65 && t.foliage > t.max * 0.25
            }) {
                return true;
            }
            if target_r < 18.0 {
                if self.cover_grid.any(x, y, 60.0, |i| {
                    let cv = &self.cover[i];
                    dist(x, y, cv.x, cv.y) < cv.r * 0.85
                }) {
                    return true;
                }
            }
        }
        false
    }

    /// Whether `o` is a Deinosuchus in a river, a lake or a filled pond.
    fn sunk(&self, o: &Creature) -> bool {
        o.sp == DSUC
            && match self.terrain.water_at(o.x, o.y) {
                Water::None => false,
                Water::Seasonal => self.ponds_active(),
                _ => true,
            }
    }

    /// The extra speed of `c`'s charge from where it is now.
    fn charge_burst(&self, c: &Creature) -> f32 {
        if self.sunk(c) { WATER_LUNGE_BURST } else { burst_mult(c) }
    }

    /// How far it has faded from the player's view: 0 on land to 1.
    pub fn sunk_share(&self, o: &Creature) -> f32 {
        if self.sunk(o) { (o.depth / SUNK_DEPTH).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// How much of the usual distance is left at which `c` notices `o`, by eye, ear or nose: less for a
    /// Deinosuchus in the water, except to its own kind.
    pub fn noticed(&self, c: &Creature, o: &Creature) -> f32 {
        if o.sp != c.sp && self.sunk(o) { SUNK_NOTICE } else { 1.0 }
    }

    /// Whether hunter `c` can see `o` right now: in range (half range into cover), not behind a hill,
    /// foliage, a boulder or a wall; anything within 60 of it is smelled and heard anyway, unless a wall is between
    /// them. Through a window it sees less far.
    pub fn can_see(&self, c: &Creature, o: &Creature, vision: f32) -> bool {
        let d = dist(c.x, c.y, o.x, o.y);
        // (one sunk in the water goes unnoticed until almost touched)
        let sunk = self.noticed(c, o);
        if sunk < 1.0 && d > (vision * sunk).max(c.radius() + o.radius() + 18.0) {
            return false;
        }
        let close = d < 60.0 + o.radius();
        if self.smoke_hides(c, o) {
            return false;
        }
        // (beyond anything the best lookout gives)
        if !close && d > vision * 1.25 {
            return false;
        }
        let share = self.view_of(c, o);
        if share <= 0.0 || (close && share >= 1.0) {
            return share > 0.0;
        }
        let vision = vision * share * self.spy.as_ref().filter(|s| s.id == o.id).map_or(1.0, |s| if self.is_killer(c.id) { s.seen_by_killers() } else if self.after_spy(c) { s.seen() } else { s.seen_still() });
        // (an animal frozen stock-still in the undergrowth is seen only from much closer)
        // (Velociraptors, the troops' specialist hunters, know to look for a frozen Psittacosaurus: 0.42)
        let frozen = if c.sp == VELO && o.sp == PSIT { 0.42 } else { 0.3 };
        let mut seen = if self.in_cover(o.x, o.y) { vision * if o.state == State::Freezing { frozen } else { 0.5 } } else { vision };
        // Psittacosaurus was countershaded for the dim, diffuse light under a forest canopy (Vinther et
        // al. 2016, from its preserved skin pigment): in the jungle, unless it is running, it blends in
        // and is picked out only from 80% as far
        if o.sp == PSIT && o.state != State::Fleeing && self.terrain.biome_at(o.x, o.y) == Biome::Jungle {
            seen *= 0.8;
        }
        // (from high ground it sees further)
        d <= seen * 1.25 && d <= seen * self.vantage(c.x, c.y, o.x, o.y) && self.line_of_sight(c.x, c.y, o.x, o.y) && !self.view_blocked(c.x, c.y, o.x, o.y, o.radius())
    }

    /// How far away `prey` notices `pred`: sight (alertness, hills, cover, stealth) and scent (wind).
    fn notice_range(&self, prey: &Creature, pred: &Creature, d: f32) -> f32 {
        let (wx, wy) = self.wind_now;
        let dd = d.max(1.0);
        // +1 when the wind carries the predator's scent straight to the prey
        let downwind = ((prey.x - pred.x) / dd) * wx + ((prey.y - pred.y) / dd) * wy;
        let mut r = prey.vision() * self.vision_mult() * (1.0 + 0.3 * downwind) * (1.0 + cries::UNEASY_EYES * prey.unease);
        if pred.state == State::Stalking {
            r *= 1.0 - 0.045 * pred.stat(INT);
            if self.in_cover(pred.x, pred.y) {
                r *= 0.65;
            }
        } else if pred.state == State::Sneaking {
            // (wary, clever Troodon see through a sneak better than most)
            let k = sneak_conceal(pred);
            r *= if prey.sp == TROO { k + (1.0 - k) * 0.4 } else { k };
            if self.in_cover(pred.x, pred.y) {
                r *= 0.65;
            }
        } else if pred.state == State::LyingInWait {
            // a hunter frozen in the undergrowth (or half-submerged) is very hard to spot
            let hidden = self.in_cover(pred.x, pred.y) || self.terrain.water_at(pred.x, pred.y) != Water::None;
            r *= if hidden { 0.4 } else { 0.7 };
        }
        // (wave 1) an animal drinking has its head down: it notices a hunter later, so drinking places
        // are risky; out on open ground with no cover between them a sharp-eyed animal sees it sooner
        if prey.state == State::Drinking {
            r *= 0.75;
        } else if self.terrain.biome_at(prey.x, prey.y) == Biome::Plains && !self.in_cover(pred.x, pred.y) {
            r *= 1.0 + 0.02 * prey.stat(ALE);
        }
        // sleepers barely notice anything; sentries watch harder
        match prey.state {
            // an alert sleeper wakes far more readily (Alertness 1: 21% of waking range, 10: 75%)
            // (it hears and smells, but sees nothing; the deeper its need for sleep, the less gets through)
            State::Sleeping => {}
            State::Sentry => r *= 1.25 * self.vantage(prey.x, prey.y, pred.x, pred.y),
            _ => r *= self.vantage(prey.x, prey.y, pred.x, pred.y),
        }
        let share = if d < r { self.view_of(prey, pred) } else { 1.0 };
        if d < r && share > 0.0 {
            // (through a window it sees less far)
            r *= share;
        }
        if d < r && (share <= 0.0 || !self.line_of_sight(prey.x, prey.y, pred.x, pred.y) || self.view_blocked(prey.x, prey.y, pred.x, pred.y, pred.radius())) {
            // out of sight: only scent remains
            r *= 0.3 + 0.4 * downwind.max(0.0);
        }
        // Ears and nose work as well by night as by day: within about 110 (Alertness 5), further downwind of it, less
        // for a hunter creeping up. A sleeper has only these.
        let asleep = prey.state == State::Sleeping;
        let quiet = match pred.state {
            State::Sneaking => sneak_conceal(pred) + 0.1,
            State::Stalking => 1.0 - 0.045 * pred.stat(INT),
            State::LyingInWait | State::Sleeping | State::Resting => 0.4,
            _ => 1.0,
        };
        let ears = (60.0 + 10.0 * prey.stat(ALE)) * quiet * (1.0 + 0.3 * downwind);
        let notice = if asleep { ears * (1.15 - 0.4 * prey.sleep_need / 100.0) } else { r.max(ears) };
        notice * self.noticed(prey, pred)
    }

    // ---------------------------------------------------------------- update
    pub fn step(&mut self, dt: f32) {
        let t0 = crate::clock::Instant::lap();
        self.step_count = self.step_count.wrapping_add(1);
        self.time += dt;
        self.wind_now = self.wind_dir();
        if self.food_per_mouth <= 0.0 || self.step_count % 120 == 0 {
            let food: f32 = self.plants.iter().filter(|p| p.kind != FISH && p.kind != CRAB).map(|p| p.food).sum();
            let mouths: f32 = self
                .creatures
                .iter()
                .filter(|c| c.alive && grazing_mouth(c.sp))
                .map(|c| c.calorie_mult() * c.size().max(0.3))
                .sum();
            self.food_per_mouth = food / mouths.max(1.0);
            // huntable animals (everything but hunters and grown Ankylosaurus and Brachiosaurus) per
            // hunter, each hunter weighted by its appetite (Baryonyx half: they live mostly on fish)
            let mut prey = 0.0f32;
            let mut hunters = 0.0f32;
            for c in self.creatures.iter().filter(|c| c.alive) {
                if c.is_carn() {
                    hunters += c.calorie_mult() * if c.sp == BARY { 0.5 } else { 1.0 };
                } else if !armoured(c) {
                    prey += 1.0;
                }
            }
            self.prey_per_hunter = prey / hunters.max(1.0);
            // fish in the island's rivers and lakes per Baryonyx (weighted by appetite)
            let fish: f32 = self.plants.iter().filter(|p| p.kind == FISH).map(|p| p.food).sum();
            let barys: f32 = self.creatures.iter().filter(|c| c.alive && c.sp == BARY).map(|c| c.calorie_mult() * c.size().max(0.3)).sum();
            self.fish_per_bary = fish / barys.max(1.0);
            let foliage: f32 = self.trees.iter().map(|t| t.foliage).sum();
            let browsers: f32 = self.creatures.iter().filter(|c| c.alive && c.sp == BRACH).map(|c| c.calorie_mult() * c.size().max(0.3)).sum();
            self.foliage_per_browser = foliage / browsers.max(1.0);
        }
        if !self.history.started {
            let counts = self.head_counts();
            self.history.begin(self.hour(), counts);
        }
        let beat = (self.time / BEAT) as u32;
        if beat != self.last_beat {
            self.last_beat = beat;
            self.upkeep();
        }
        let hour = self.hour();
        if hour != self.last_hour {
            self.last_hour = hour;
            let counts = self.head_counts();
            self.history.new_hour(hour, counts);
        }
        if self.immigration {
            self.update_recols(dt);
        }
        self.update_colonies(dt);
        self.wildfire_step(dt);
        self.trails_step();
        // Weather state machine (original stepSimulation L1421-1435)
        self.weather_timer -= dt;
        if self.weather_timer <= 0.0 {
            let season = self.season();
            let r = self.rng.f();
            let gathered = matches!(self.wild.storm, wildfire::Storm::Gathers(_));
            let mut new_w = if gathered {
                Weather::Monsoon
            } else if season == Season::DrySpell {
                if r < 0.62 { Weather::Dry } else { Weather::Mild }
            } else if r < season.rain_bias() {
                Weather::Monsoon
            } else if r < season.rain_bias() + 0.14 {
                Weather::Dry
            } else {
                Weather::Mild
            };
            self.weather_timer = 32.0 + self.rng.f() * 44.0;
            // (a storm gathers for an hour before its rain: wildfire.rs)
            if new_w == Weather::Monsoon && self.weather != Weather::Monsoon && !gathered && self.storm_gathers() {
                (new_w, self.weather_timer) = (self.weather, sleep::HOUR);
            }
            if new_w != self.weather {
                self.weather = new_w;
                self.push_log(format!("Weather: {}", new_w.name()), (170, 200, 230));
            }
        }
        // rain ponds age (faster in dry weather) and dry up
        let evap = if self.weather == Weather::Dry { 1.5 } else { 1.0 };
        for p in &mut self.pools {
            p.age += dt / BEAT * evap;
        }
        if self.pools.iter().any(|p| p.age >= p.life) {
            let now = self.time;
            for p in self.pools.iter().filter(|p| p.age >= p.life) {
                // (days of the clock it lasted, dry weather included)
                self.probe.pool_days.push((now - p.born) / BEAT);
            }
            self.pools.retain(|p| p.age < p.life);
            self.push_log("A rain pond has dried up".to_string(), (150, 190, 220));
        }
        let target = if self.weather == Weather::Dry { 0.0 } else { 1.0 };
        let rate = dt / (BEAT * 2.0);
        if self.pond_level < target {
            self.pond_level = (self.pond_level + rate).min(1.0);
        } else {
            self.pond_level = (self.pond_level - rate).max(0.0);
        }

        // Vegetation: regrowth scales with root vigour; grazed-bare plants lose vigour.
        // original regrowMult = season.regrowMult x (monsoon 1.35, dry 0.68) (L1438)
        let grow = self.season().regrow_mult()
            * match self.weather {
                Weather::Monsoon => 1.35,
                Weather::Mild => 1.0,
                Weather::Dry => 0.68,
            }
            // (nothing grows much in the dark)
            * (1.0 - (1.0 - NIGHT_GROWTH) * self.night());
        // the ground round a rain pond greens up: plants within 3x its full size grow 1.6x as fast
        // (plants under the water itself are drowned until it recedes: no food, no growth)
        let damp: Vec<(f32, f32, f32)> = self.pools.iter().filter(|p| p.level() > 0.2).map(|p| (p.x, p.y, p.r * 3.0)).collect();
        let under: Vec<(f32, f32, f32)> = self.pools.iter().filter(|p| p.wet()).map(|p| (p.x, p.y, p.radius() * 0.92)).collect();
        // (each plant takes its turn, one step in four, and grows four steps' worth)
        let turn = self.step_count as usize % GROW_TURNS;
        let real_dt = dt;
        let dt = dt * GROW_TURNS as f32;
        for p in self.plants.iter_mut().skip(turn).step_by(GROW_TURNS) {
            if !under.is_empty() && p.kind < FISH && under.iter().any(|w| dist(w.0, w.1, p.x, p.y) < w.2) {
                p.food = 0.0;
                continue;
            }
            let grow = grow * self.wild.flush_at(p.x, p.y, self.time);
            let fullness = p.food / p.max;
            let grow = if !damp.is_empty() && p.kind < FISH && damp.iter().any(|w| dist(w.0, w.1, p.x, p.y) < w.2) { grow * 1.6 } else { grow };
            if p.kind == CRAB {
                // crabs: twice the plant regrowth (original 1.45 vs 0.72)
                if p.food < p.max {
                    p.food = (p.food + 0.24 * grow * dt).min(p.max);
                }
                continue;
            }
            if p.kind == FISH {
                // Fish shoals are easily fished out: they regrow at 0.15/s (was 0.24, with x1.8 below 20%),
                // and a shoal fished below 15% loses stock (its vigour) that comes back only while it is
                // left alone above a third full - so an overfished pool stays poor for a while. Vigour
                // never falls below 0.35, so a pool always recovers in the end.
                if fullness < 0.15 {
                    p.vigor = (p.vigor - 0.01 * dt).max(0.35);
                } else if fullness > 0.33 {
                    p.vigor = (p.vigor + 0.002 * dt).min(1.0);
                }
                if p.food < p.max {
                    p.food = (p.food + 0.15 * grow * p.vigor * dt).min(p.max);
                }
                continue;
            }
            if fullness < 0.15 {
                p.vigor = (p.vigor - 0.006 * dt).max(0.15);
            } else if fullness > 0.33 {
                p.vigor = (p.vigor + 0.0012 * grow * dt).min(1.0);
            }
            if p.food < p.max {
                // slow enough that grazing pressure, not a cap, limits plant-eater numbers
                p.food = (p.food + PLANT_REGROW * grow * p.vigor * dt).min(p.max);
            }
        }
        for t in self.trees.iter_mut().skip(turn).step_by(GROW_TURNS) {
            if t.foliage < t.max {
                t.foliage = (t.foliage + 0.08 * grow * dt).min(t.max);
            }
        }
        let dt = real_dt;
        for c in &mut self.carcasses {
            c.age += dt;
            c.meat -= 0.14 * dt; // rots away faster (was 0.08)
        }
        self.leave_remains(dt);
        self.carcasses.retain(|c| c.lasts()); // gone after 3 in-game days (was 420 s)
        for e in &mut self.effects {
            e.age += dt;
        }
        self.effects.retain(|e| e.age < e.dur);
        for b in &mut self.blood {
            b.age += dt;
        }
        // rain washes blood away faster
        let wash = if self.weather == Weather::Monsoon { 2.5 } else { 1.0 };
        self.blood.retain(|b| b.age * wash < BLOOD_LIFE);

        let t1 = crate::clock::Instant::lap();
        self.update_nests(dt);
        self.rebuild_index();
        self.update_groups(dt);
        // (herds join up and part a few times a second at most)
        if self.step_count % 8 == 0 {
            self.merge_drifts();
            self.split_groups();
            self.aggressive_fission(dt * 8.0);
        }
        let tl = crate::clock::Instant::lap();
        self.look_round(dt);
        self.prof[7] += (crate::clock::Instant::lap() - tl).as_secs_f64();
        let t2 = crate::clock::Instant::lap();

        self.men_stand();
        for i in 0..self.creatures.len() {
            if self.squad.is_some() {
                self.beast_acts(i, dt);
            } else {
                self.update_creature(i, dt);
            }
        }
        self.men_step(dt);
        let t3 = crate::clock::Instant::lap();
        self.prof[0] += (t1 - t0).as_secs_f64();
        self.prof[1] += (t2 - t1).as_secs_f64();
        self.prof[2] += (t3 - t2).as_secs_f64();
        self.answer_cries();
        let alerts = std::mem::take(&mut self.alerts);
        let mut taught: Vec<(u32, f32, f32)> = Vec::new();
        for (gid, x, y, pid) in alerts {
            for gi in 0..self.groups.len() {
                let (id, sp, cx, cy, active) = {
                    let g = &self.groups[gi];
                    (g.id, g.sp, g.cx, g.cy, g.alarm_t > 0.0)
                };
                // alarm calls carry to the herd and to other plant-eaters' herds close by
                let hears = id == gid || (SPECIES[sp].diet != Diet::Carn && dist(cx, cy, x, y) < 700.0);
                if !hears {
                    continue;
                }
                // a plant-eater herd hearing a fresh alarm learns the place together (memory pass)
                if !active && SPECIES[sp].diet == Diet::Herb {
                    taught.push((id, x, y));
                }
                // a fresh alarm also sends the herd off somewhere away from the threat
                let mut dest = None;
                // giants hold their feeding grounds; everyone else moves off
                if !active && sp != BRACH {
                    let ax = cx - x;
                    let ay = cy - y;
                    let l = (ax * ax + ay * ay).sqrt().max(1.0);
                    for turn in [0.0f32, 0.5, -0.5, 1.0, -1.0] {
                        let a = ay.atan2(ax) + turn;
                        // (a herd got out of bed goes only as far as it must)
                        let far = if self.bedded_time(sp) { 800.0 } else { 1800.0 };
                        let tx = cx + a.cos() * far;
                        let ty = cy + a.sin() * far;
                        if self.terrain.is_land(tx, ty) && l > 0.0 {
                            dest = Some((tx, ty));
                            break;
                        }
                    }
                }
                if dest.is_some() {
                    self.stats.stampedes += 1;
                }
                let g = &mut self.groups[gi];
                g.alarm_t = 8.0;
                g.alarm_x = x;
                g.alarm_y = y;
                g.alarm_pred = pid;
                if let Some((tx, ty)) = dest {
                    g.tx = tx;
                    g.ty = ty;
                    g.state = GroupState::Migrating;
                    g.timer = 0.0;
                }
            }
        }
        if !taught.is_empty() {
            for c in self.creatures.iter_mut().filter(|c| c.alive && c.sleep_t <= 0.0) {
                if let Some(g) = c.group {
                    for &(id, x, y) in &taught {
                        if id == g {
                            remember_danger(c, x, y, DANGER_HEARD);
                            self.probe.danger_heard += 1;
                        }
                    }
                }
            }
        }
        // plant-eaters that see a hunter strike remember the place as dangerous
        let attacks = std::mem::take(&mut self.attacks_seen);
        let mut near = Vec::new();
        for (x, y, vid, by) in attacks {
            near.clear();
            // (the victim's own herd-mates learn to know the hunter too, not just the place)
            let herd = self.index.get(&vid).and_then(|&i| self.creatures.get(i)).and_then(|v| v.group);
            let hunter = self.get(by).map(|h| h.sp);
            self.creature_grid.query(x, y, 900.0, &mut near);
            for &j in &near {
                let c = &mut self.creatures[j as usize];
                if c.alive && c.id != vid && c.def().diet == Diet::Herb && c.sleep_t <= 0.0 && dist(c.x, c.y, x, y) < c.vision() {
                    remember_danger(c, x, y, DANGER_SEEN);
                    if let Some(hsp) = hunter.filter(|_| herd.is_some() && c.group == herd) {
                        learn(c, by, hsp, Tie::Seen, bonds::TIE_SEEN);
                    }
                    self.probe.danger_seen += 1;
                }
            }
        }
        self.tell_stories();
        self.handle_deaths();
    }

    /// A hunter's blow lands on `v` at its position: a plant-eater remembers being attacked there, and
    /// any plant-eater that sees it (processed at the end of the step) remembers the place too.
    fn note_attack(&mut self, vi: usize, by: u32) {
        let v = &mut self.creatures[vi];
        if v.state == State::Sleeping {
            self.probe.struck_asleep[v.sp] += 1;
        }
        if v.alive && v.def().diet == Diet::Herb {
            let (x, y) = (v.x, v.y);
            // (first strikes only: a bite while already fleeing or fighting lands where it was just bitten)
            if (v.sp == DRYO || v.sp == PSIT) && !matches!(v.state, State::Fleeing | State::Defending | State::Mobbing | State::Vendetta) {
                self.probe.bites_small += 1;
                if in_danger(v, x, y) {
                    self.probe.bites_feared += 1;
                }
            }
            remember_danger(v, x, y, DANGER_ATTACKED);
            self.probe.danger_attacked += 1;
        }
        let v = &self.creatures[vi];
        let by_sp = self.index.get(&by).and_then(|&i| self.creatures.get(i)).map_or(v.sp, |h| h.sp);
        self.stories.blow(self.time, v, by, by_sp);
        self.attacks_seen.push((v.x, v.y, v.id, by));
    }

    fn has_breeding_pair(&self, sp: usize) -> bool {
        let def = &SPECIES[sp];
        let ok = |c: &&Creature| c.alive && c.sp == sp && c.is_adult() && c.age <= def.breed_max_s();
        let m = self.creatures.iter().filter(ok).any(|c| c.male);
        let f = self.creatures.iter().filter(ok).any(|c| !c.male);
        m && f
    }

    /// Original isBreedingReady (L657-670): never in Dry Migration; otherwise in the species' own seasons.
    /// (No longer any out-of-season breeding for a scarce species: there are no species minimums.)
    pub fn breeding_season_ok(&self, sp: usize) -> bool {
        let season = self.season();
        season != Season::DrySpell && SPECIES[sp].breed_seasons.contains(&season)
    }

    /// There is no population cap. Instead, crowding and local food decide whether there is room to raise
    /// young (density-dependent breeding): too many of its own kind nearby suppresses breeding; plant
    /// eaters need enough plant food per mouth around them; meat eaters must be well fed (so their
    /// numbers follow their prey).
    pub fn breeding_room(&self, c: &Creature) -> bool {
        let def = c.def();
        // (every species faces the same checks however many of it are left: there are no minimums)
        // predators range wider, so they feel crowding over a wider area
        let crowd_r = if def.diet == Diet::Carn { 1600.0 } else { 1500.0 };
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, crowd_r, &mut near);
        let mut same = 0usize;
        let mut grazers = 0usize;
        let mut browsers = 0usize;
        for &j in &near {
            let o = &self.creatures[j as usize];
            if !o.alive || o.id == c.id {
                continue;
            }
            let d = dist(c.x, c.y, o.x, o.y);
            // (a loner that has only come to call or answer a mate is a visitor, not a neighbour)
            let visitor = def.solitary && matches!(o.state, State::SeekingMate | State::Courting);
            if o.sp == c.sp && d < crowd_r && !visitor {
                same += 1;
            }
            if o.def().diet != Diet::Carn && o.sp != BRACH && d < 500.0 {
                grazers += 1;
            }
            if o.sp == BRACH && d < 600.0 {
                browsers += 1;
            }
        }
        // a herd on its own is fine; a herd pressed against other herds of its kind stops breeding
        let crowd_limit = match c.sp {
            DEINO => 8,
            UTAH => 5,
            VELO => 7,
            // (Troodon keep well apart: more than four others close by and there is no room)
            TROO => 4,
            // (wave 2) a territorial giant crocodylian: more than two others of its kind within reach of its
            // stretch of river and there is no room
            DSUC => 2,
            // (solitary kinds gather when calling mates from across the island, so they tolerate a few
            // neighbours)
            _ if def.solitary => 6,
            _ => 11,
        };
        if same > crowd_limit {
            return false;
        }
        match def.diet {
            // meat eaters breed only when prey is plentiful enough to keep them well fed (the bar is
            // highest for fast-breeding Deinonychus; slow-living giants need less of a surplus)
            Diet::Carn => {
                let fed = c.hunger
                    > match c.sp {
                        // (these two were 64 and 68: a hunter that sleeps half its day away is seldom so full)
                        DEINO => 60.0,
                        UTAH => 60.0,
                        BARY => 74.0, // (was 68: Baryonyx breed less often, at the person's request)
                        VELO => 62.0,
                        // (wave 2) a cold-blooded giant needs only to be fed, not stuffed
                        DSUC => 55.0,
                        _ => 60.0,
                    };
                if !fed {
                    return false;
                }
                // (wave 1) its home range, not the island: hunters stop breeding while there are fewer than
                // PREY_PER_HUNTER (2.9) huntable animals per hunter of every kind within HOME_RANGE_CARN of
                // it, each hunter weighted by appetite - what a hunter could know from the prey and rivals
                // it meets on its rounds. (This was an island-wide total no animal could know.)
                // (Baryonyx, living mostly on fish, keep a lower bar: 2.0, was 1.5 island-wide)
                let bar = match c.sp {
                    // (Velociraptor live on the small game the big hunters mostly leave)
                    VELO => PREY_PER_HUNTER_VELO,
                    BARY => 2.0,
                    _ => PREY_PER_HUNTER,
                };
                if self.prey_per_rival(c, HOME_RANGE_CARN) < bar {
                    return false;
                }
                // Baryonyx also need fish: they breed only while the fish in the rivers and lakes of their
                // home range come to at least FISH_PER_BARY (180) per Baryonyx fishing there (this too was
                // an island-wide total).
                if c.sp == BARY && self.local_fish_per_bary(c.x, c.y, HOME_RANGE_CARN) < FISH_PER_BARY {
                    return false;
                }
                // territory quality: enough prey around for one more mouth
                let (r, need) = match c.sp {
                    DEINO => (2200.0, 3.0),
                    UTAH => (2600.0, 4.0),
                    VELO => (2000.0, 2.0),
                    TREX => (3200.0, 6.0),
                    BARY => (2400.0, 3.2), // (was 2: Baryonyx breed less often, at the person's request)
                    DSUC => (2600.0, 4.0),
                    CARN => (3000.0, 5.0),
                    _ => return true,
                };
                let mut near = Vec::new();
                self.creature_grid.query(c.x, c.y, r, &mut near);
                let mut prey = 0.0f32;
                let mut rivals = 0.0f32;
                for &j in &near {
                    let o = &self.creatures[j as usize];
                    if !o.alive || dist(c.x, c.y, o.x, o.y) > r {
                        continue;
                    }
                    // (Velociraptor share their small game with every other hunter about)
                    if o.sp == c.sp {
                        rivals += 1.0;
                    } else if c.sp == VELO && o.is_carn() {
                        rivals += 0.2;
                    } else if (self.valid_prey(c, o, false) || (o.def().diet != Diet::Carn && o.sp != BRACH)) && dares(c, o) {
                        prey += 1.0;
                    }
                }
                prey / (rivals + 1.0) >= need
            }
            _ => {
                if def.diet == Diet::Omni && def.solitary {
                    // omnivores live on eggs, carrion, crabs and plants: well fed, and plants not scarce on
                    // the island (being fed alone let Troodon lay 950 clutches in 1200 days)
                    // (wave 1: the plants of its own home range, not the island's)
                    c.hunger > 60.0 && self.omni_food_per_rival(c, HOME_RANGE_HERB) >= OMNI_FOOD
                } else if c.sp == BRACH {
                    // browsers need tree foliage
                    let mut out = Vec::new();
                    self.tree_grid.query(c.x, c.y, 600.0, &mut out);
                    let foliage: f32 = out.iter().map(|&t| self.trees[t as usize].foliage).sum();
                    // ... and over its home range (wave 1; this was the island as a whole): below 1200 foliage
                    // per Brachiosaurus within HOME_RANGE_BRACH (FOLIAGE_PER_BRACH, 480) the pods
                    // stop breeding, so long-lived giants can't overrun the forest
                    foliage / (browsers as f32 + 1.0) >= 40.0 && self.local_foliage_per_browser(c.x, c.y, HOME_RANGE_BRACH) >= FOLIAGE_PER_BRACH
                } else {
                    // plenty of plant food per mouth in the meadow - and over its home range (wave 1: this was
                    // the island as a whole), so herds moving on to fresh meadows don't keep breeding while
                    // their range is grazed bare (the fast-breeding Psittacosaurus stop a little sooner, at
                    // HERB_FOOD_PSIT (540) food per grazing mouth; the others at HERB_FOOD (430))
                    self.local_food(c.x, c.y, 500.0) / (grazers as f32 + 1.0) >= if c.sp == PSIT { 64.0 } else { 55.0 }
                        && self.food_per_rival(c, HOME_RANGE_HERB) >= if c.sp == PSIT { HERB_FOOD_PSIT } else { HERB_FOOD }
                }
            }
        }
    }

    /// Monsoon rain cuts sight to 85% (original visionMult, L1672).
    pub fn vision_mult(&self) -> f32 {
        if self.weather == Weather::Monsoon {
            0.85
        } else {
            1.0
        }
    }

    /// Fill a rain pond: the best of 14 places on open land (plains, jungle or highlands, not in or by
    /// other water), favouring dry country far from rivers and lakes, and at least 2500 from another
    /// rain pond. 70-140 across when full; lasts 19-24 days of its own (dry weather ages it faster).
    pub fn spawn_pool(&mut self) -> bool {
        let mut best: Option<(f32, f32, f32, f32)> = None;
        for _ in 0..14 {
            let (x, y, _) = self.random_land_point(&[Biome::Plains, Biome::Jungle, Biome::Highlands], 4);
            let r = self.rng.range(70.0, 140.0);
            let b = self.terrain.biome_at(x, y);
            if !matches!(b, Biome::Plains | Biome::Jungle | Biome::Highlands) {
                continue;
            }
            let dry = (0..8).all(|k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (px, py) = (x + a.cos() * r * 1.5, y + a.sin() * r * 1.5);
                self.terrain.water_at(px, py) == Water::None && self.terrain.is_land(px, py)
            }) && self.terrain.water_at(x, y) == Water::None;
            if !dry || self.pools.iter().any(|p| dist(p.x, p.y, x, y) < 2200.0) {
                continue;
            }
            // (not round a tree or a boulder)
            let mut near = Vec::new();
            self.tree_grid.query(x, y, r + 60.0, &mut near);
            if near.iter().any(|&i| dist(self.trees[i as usize].x, self.trees[i as usize].y, x, y) < r + self.trees[i as usize].r) {
                continue;
            }
            near.clear();
            self.rock_grid.query(x, y, r + 80.0, &mut near);
            if near.iter().any(|&i| dist(self.rocks[i as usize].x, self.rocks[i as usize].y, x, y) < r + 40.0) {
                continue;
            }
            let wd = self.nearest_mapped_water(x, y, false).map_or(5000.0, |w| w.2);
            if wd < 600.0 {
                continue;
            }
            // (out on the plains above all: wave 1)
            let plains = if b == Biome::Plains { 1500.0 } else { 0.0 };
            let score = wd.min(4000.0) + plains + self.rng.range(0.0, 1500.0);
            if best.map_or(true, |b| score > b.3) {
                best = Some((x, y, r, score));
            }
        }
        if let Some((x, y, r, _)) = best {
            let life = self.rng.range(19.0, 24.0);
            self.pools.push(Pool { x, y, r, age: 0.0, life, born: self.time });
            self.probe.pools_filled += 1;
            let place = match self.terrain.biome_at(x, y) {
                Biome::Jungle => "in the jungle",
                Biome::Highlands => "in the highlands",
                _ => "on the plains",
            };
            self.push_log(format!("Rain has filled a pond {}", place), (150, 200, 240));
            true
        } else {
            false
        }
    }

    /// The island's slow upkeep, every BEAT seconds.
    fn upkeep(&mut self) {
        let season = self.season();
        // memories of danger fade, a beat at a time
        for c in self.creatures.iter_mut() {
            for s in c.spots.iter_mut() {
                if s.kind == DANGER && s.uses > 0 {
                    s.uses -= 1;
                }
            }
        }
        self.fade_all_ties();
        for c in self.creatures.iter().filter(|c| c.alive && c.growth() >= 1.0) {
            temper::tally(&mut self.probe.temper, c, |t| {
                t.days += 1;
                t.fed += c.hunger as f64;
            });
        }
        let turn = (self.time / SEASON_SECS) as u32;
        if turn != self.last_season {
            self.last_season = turn;
            self.push_log(format!("Season turns: {}", season.name()), (160, 210, 240));
        }
        // now and then rain fills a pond somewhere on the island
        let chance = pool_chance(season) * if self.weather == Weather::Monsoon { 1.6 } else { 1.0 };
        if self.pools.len() < POOLS_MAX && self.rng.chance(chance) {
            self.spawn_pool();
        }
        // small-game colonies that are doing well spread into empty sites nearby
        self.spread_colonies();
        // (wave 1) Recolonisation from the sea, the only outside help: a species with no breeding pair
        // left starts washing ashore along one beach (see update_recols). Nothing else props a species
        // up: there are no species minimums, and the old rare strays are gone.
        if self.immigration {
            for sp in 0..SPECIES.len() {
                if !self.recols.iter().any(|r| r.sp == sp) && !self.has_breeding_pair(sp) {
                    self.start_recol(sp);
                }
            }
        }
        self.refresh_bookmarks();
    }

    /// Switch recolonisation from the sea on or off (off: true extinction runs). Switching it off ends
    /// any recolonisation under way.
    pub fn set_immigration(&mut self, on: bool) {
        self.immigration = on;
        if !on {
            let day = self.day();
            for r in std::mem::take(&mut self.recols) {
                if let Some(rec) = self.recol_log.iter_mut().rev().find(|x| x.sp == r.sp && x.end_day.is_none()) {
                    rec.end_day = Some(day);
                }
            }
        }
    }

    /// A species has no breeding pair: newcomers will start washing ashore along one stretch of beach.
    fn start_recol(&mut self, sp: usize) {
        let (x, y) = self.find_land_point(&[Biome::Coast]);
        let id = self.next_id;
        self.next_id += 1;
        let (dx, dy) = (x - WORLD_W * 0.5, y - WORLD_H * 0.5);
        // (y grows southward: 0 east, 2 south, 4 west, 6 north)
        let a = dy.atan2(dx).to_degrees().rem_euclid(360.0);
        let beach = (((a + 22.5) / 45.0) as u8) % 8;
        let group = if SPECIES[sp].solitary { None } else { Some(self.new_group(sp, x, y)) };
        let day = self.day();
        self.recols.push(Recol { id, sp, x, y, start_day: day, arrivals: 0, next_t: self.rng.range(2.0, 6.0), group });
        self.recol_log.push(RecolRecord { sp, start_day: day, end_day: None, arrivals: 0, beach });
        self.push_log(format!("No breeding pair of {} is left: newcomers begin washing ashore on the {} beach", SPECIES[sp].name, BEACH_NAMES[beach as usize]), (200, 200, 140));
    }

    /// Recolonisations under way: one newcomer at a time comes ashore at its beach, alternating sexes,
    /// until the newcomers alone make RECOL_PAIRS (5) breeding pairs.
    fn update_recols(&mut self, dt: f32) {
        if self.recols.is_empty() {
            return;
        }
        let day = self.day();
        let mut done = Vec::new();
        for k in 0..self.recols.len() {
            self.recols[k].next_t -= dt;
            if self.recols[k].next_t > 0.0 {
                continue;
            }
            let r = self.recols[k];
            let def = &SPECIES[r.sp];
            let breeder = |c: &&Creature| c.alive && c.wave == r.id && c.is_adult() && c.age <= def.breed_max_s();
            let males = self.creatures.iter().filter(breeder).filter(|c| c.male).count();
            let females = self.creatures.iter().filter(breeder).filter(|c| !c.male).count();
            if males.min(females) >= RECOL_PAIRS {
                done.push(k);
                continue;
            }
            // alternate the sexes: whichever the newcomers are short of comes next
            let male = males <= females;
            let (x, y) = self.near_point_land(r.x, r.y, 260.0);
            let scale = 0.86 + self.rng.f() * 0.14;
            let mut c = self.new_creature(r.sp, x, y, scale, male, false);
            c.age = self.rng.range(def.growth_s(), def.breed_max_s().min(def.lifespan_s() * 0.5).max(def.growth_s() + 1.0));
            c.stats[HARD] = normal(&mut self.rng, 8.0, 1.2).round().clamp(6.0, 10.0);
            c.hunger = self.rng.range(30.0, 45.0);
            c.thirst = self.rng.range(35.0, 50.0);
            c.health = c.max_health() * 0.8;
            c.washed = true;
            c.wave = r.id;
            c.group = r.group.filter(|&g| self.group_idx(g).is_some());
            // a loner then makes its home somewhere inland, 1500-4500 from the beach (in its own kind of
            // country if it finds some), so the newcomers spread out instead of crowding each other
            // (and each other's breeding) on the one beach
            let (mut hx, mut hy) = (x, y);
            if def.solitary {
                for _ in 0..12 {
                    let a = self.rng.range(0.0, std::f32::consts::TAU);
                    let d = self.rng.range(1500.0, 4500.0);
                    let (px, py) = (r.x + a.cos() * d, r.y + a.sin() * d);
                    if !self.terrain.is_land(px, py) || self.terrain.water_at(px, py) != Water::None {
                        continue;
                    }
                    hx = px;
                    hy = py;
                    if def.preferred.contains(&self.terrain.biome_at(px, py)) {
                        break;
                    }
                }
            }
            c.home_x = hx;
            c.home_y = hy;
            self.stories.ashore(self.time, &c);
            lives::begins(self.time, &c, 'W', 0);
            self.creatures.push(c);
            self.stats.migrants += 1;
            self.history.on_arrival(r.sp, 1);
            self.recols[k].arrivals += 1;
            if self.recols[k].arrivals == 1 {
                self.hear(heard::ARRIVAL, x, y, r.sp);
            }
            self.recols[k].next_t = self.rng.range(RECOL_GAP.0, RECOL_GAP.1);
            if let Some(rec) = self.recol_log.iter_mut().rev().find(|x| x.sp == r.sp && x.end_day.is_none()) {
                rec.arrivals += 1;
            }
            self.push_log(format!("A weary {} washed ashore on the {} beach", def.name, self.recol_log.iter().rev().find(|x| x.sp == r.sp).map_or("", |x| BEACH_NAMES[x.beach as usize])), (200, 200, 140));
        }
        for &k in done.iter().rev() {
            let r = self.recols.remove(k);
            if let Some(rec) = self.recol_log.iter_mut().rev().find(|x| x.sp == r.sp && x.end_day.is_none()) {
                rec.end_day = Some(day);
            }
            let msg = format!("{} have recolonised the island: {} newcomers came ashore over {} day(s)", SPECIES[r.sp].name, r.arrivals, day.saturating_sub(r.start_day).max(1));
            self.push_log(msg, (220, 220, 150));
        }
    }

    fn update_nests(&mut self, dt: f32) {
        let mut hatch = Vec::new();
        for n in &mut self.nests {
            n.timer -= dt;
            if n.timer <= 0.0 {
                hatch.push(*n);
            }
        }
        self.nests.retain(|n| n.timer > 0.0 && n.eggs > 0);
        for n in hatch {
            if n.eggs == 0 {
                continue;
            }
            let mother_group = self.get(n.mother).and_then(|m| m.group).or(n.father_group);
            for k in 0..n.eggs {
                let s = 0.86 + self.rng.f() * 0.14;
                let male = self.rng.chance(0.5);
                // (side by side, but not through the wall of the room the nest is in)
                let x = n.x + k as f32 * 6.0;
                let x = if self.wall_between(n.x, n.y, x + 6.0, n.y) { n.x + k as f32 * 0.5 } else { x };
                let mut c = self.new_creature(n.sp, x, n.y, s, male, true);
                c.stats = inherit_stats(&mut self.rng, n.sp, &n.m_stats, &n.f_stats);
                c.temper = inherit_temper(c.id, n.x, n.y, &n.m_temper, &n.f_temper);
                c.look = Look::inherit(&mut self.rng, &n.m_look, &n.f_look);
                c.generation = n.generation;
                c.health = c.max_health();
                c.group = mother_group;
                if self.index.contains_key(&n.mother) {
                    learn(&mut c, n.mother, n.sp, Tie::Mother, bonds::TIE_MAX);
                }
                c.slot_x = self.rng.range(-50.0, 50.0);
                c.slot_y = self.rng.range(-50.0, 50.0);
                c.hunger = 85.0;
                c.thirst = 85.0;
                self.stories.hatched(self.time, &n, &c);
                lives::begins(self.time, &c, 'H', n.id);
                self.creatures.push(c);
                self.stats.births += 1;
                self.stats.hatched[n.sp] += 1;
                self.history.on_birth(n.sp);
            }
            self.stories.clutch_out(&n, self.count(n.sp));
            let name = SPECIES[n.sp].name;
            self.push_log(format!("{} {} hatchling(s) emerge", n.eggs, name), (180, 230, 150));
            self.fx(Fx::Hearts, n.x, n.y, n.sp, 0.0, 20.0);
            self.hear(heard::HATCHING, n.x, n.y, n.sp);
            if let Some(&mi) = self.index.get(&n.mother) {
                if mi < self.creatures.len() && self.creatures[mi].id == n.mother {
                    self.creatures[mi].nest = None;
                }
            }
        }
    }

    fn local_food(&self, x: f32, y: f32, r: f32) -> f32 {
        let mut out = Vec::new();
        self.plant_grid.query(x, y, r, &mut out);
        out.iter().map(|&i| &self.plants[i as usize]).filter(|p| p.kind < FISH && dist(x, y, p.x, p.y) < r).map(|p| p.food).sum()
    }

    /// (wave 1) Ground-plant food per grazing mouth within `r` of (x, y), mouths weighted by appetite and
    /// size as the old island-wide figure was (Brachiosaurus, which browse trees, don't count).
    pub fn local_food_per_mouth(&self, x: f32, y: f32, r: f32) -> f32 {
        self.food_per_mouth_weighed(x, y, r, |_| 1.0)
    }

    /// The same as a grazer weighs it up before breeding (see `rival_weight`).
    fn food_per_rival(&self, c: &Creature, r: f32) -> f32 {
        self.food_per_mouth_weighed(c.x, c.y, r, |o| rival_weight(c, o))
    }

    fn food_per_mouth_weighed(&self, x: f32, y: f32, r: f32, weight: impl Fn(&Creature) -> f32) -> f32 {
        let food = self.local_food(x, y, r);
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        let mouths: f32 = near
            .iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| o.alive && grazing_mouth(o.sp) && dist(x, y, o.x, o.y) < r)
            .map(|o| weight(o) * o.calorie_mult() * o.size().max(0.3))
            .sum();
        food / mouths.max(1.0)
    }

    /// (wave 1) Ground-plant food per mouth within `r` as an omnivore sees it: grazers and omnivores both
    /// count as mouths (weighted by appetite and size).
    pub fn local_food_per_mouth_omni(&self, x: f32, y: f32, r: f32) -> f32 {
        self.omni_food_weighed(x, y, r, |_| 1.0)
    }

    /// The same as an omnivore weighs it up before breeding (see `rival_weight`).
    fn omni_food_per_rival(&self, c: &Creature, r: f32) -> f32 {
        self.omni_food_weighed(c.x, c.y, r, |o| rival_weight(c, o))
    }

    fn omni_food_weighed(&self, x: f32, y: f32, r: f32, weight: impl Fn(&Creature) -> f32) -> f32 {
        let food = self.local_food(x, y, r);
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        let mouths: f32 = near
            .iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| o.alive && o.def().diet != Diet::Carn && o.sp != BRACH && dist(x, y, o.x, o.y) < r)
            .map(|o| weight(o) * o.calorie_mult() * o.size().max(0.3))
            .sum();
        food / mouths.max(1.0)
    }

    /// (wave 1) Huntable animals per hunter within `r` (hunters weighted by appetite, Baryonyx half).
    pub fn local_prey_per_hunter(&self, x: f32, y: f32, r: f32) -> f32 {
        self.prey_per_hunter_weighed(x, y, r, |o| !armoured(o), |_| 1.0)
    }

    /// The same as a hunter weighs it up before breeding (see `rival_weight`). A T. rex counts the armoured
    /// giants as game too: it is the one hunter that brings them down alone. A hunter that weighs its fights counts
    /// only what it would dare to take.
    fn prey_per_rival(&self, c: &Creature, r: f32) -> f32 {
        self.prey_per_hunter_weighed(c.x, c.y, r, |o| (c.sp == TREX || !armoured(o)) && dares(c, o), |o| rival_weight(c, o))
    }

    fn prey_per_hunter_weighed(&self, x: f32, y: f32, r: f32, game: impl Fn(&Creature) -> bool, weight: impl Fn(&Creature) -> f32) -> f32 {
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        let mut prey = 0.0f32;
        let mut hunters = 0.0f32;
        for &j in &near {
            let c = &self.creatures[j as usize];
            if !c.alive || dist(x, y, c.x, c.y) > r {
                continue;
            }
            if c.is_carn() {
                hunters += weight(c) * c.calorie_mult() * if c.sp == BARY { 0.5 } else { 1.0 };
            } else if game(c) {
                prey += 1.0;
            }
        }
        prey / hunters.max(1.0)
    }

    /// (wave 1) Fish within `r` per Baryonyx within `r` (weighted by appetite and size).
    pub fn local_fish_per_bary(&self, x: f32, y: f32, r: f32) -> f32 {
        let mut out = Vec::new();
        self.plant_grid.query(x, y, r, &mut out);
        let fish: f32 = out.iter().map(|&i| &self.plants[i as usize]).filter(|p| p.kind == FISH && dist(x, y, p.x, p.y) < r).map(|p| p.food).sum();
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        let barys: f32 = near.iter().map(|&j| &self.creatures[j as usize]).filter(|o| o.alive && o.sp == BARY && dist(x, y, o.x, o.y) < r).map(|o| o.calorie_mult() * o.size().max(0.3)).sum();
        fish / barys.max(1.0)
    }

    /// (wave 1) Tree foliage within `r` per Brachiosaurus within `r` (weighted by appetite and size).
    pub fn local_foliage_per_browser(&self, x: f32, y: f32, r: f32) -> f32 {
        let mut out = Vec::new();
        self.tree_grid.query(x, y, r, &mut out);
        let foliage: f32 = out.iter().map(|&i| &self.trees[i as usize]).filter(|t| dist(x, y, t.x, t.y) < r).map(|t| t.foliage).sum();
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        let browsers: f32 = near.iter().map(|&j| &self.creatures[j as usize]).filter(|o| o.alive && o.sp == BRACH && dist(x, y, o.x, o.y) < r).map(|o| o.calorie_mult() * o.size().max(0.3)).sum();
        foliage / browsers.max(1.0)
    }

    /// Ground-plant food within `r` on plants with a fair meal left (a quarter of their fill and at
    /// least 4: what a grazer that isn't starving will walk to).
    fn grazeable_food(&self, x: f32, y: f32, r: f32) -> f32 {
        let mut out = Vec::new();
        self.plant_grid.query(x, y, r, &mut out);
        out.iter().map(|&i| &self.plants[i as usize]).filter(|p| p.kind < FISH && p.food >= (p.max * 0.25).max(4.0) && dist(x, y, p.x, p.y) < r).map(|p| p.food).sum()
    }

    fn update_groups(&mut self, dt: f32) {
        let mut sums: IdMap<(f32, f32, usize)> = IdMap::default();
        // each group's cleverest grown member leads (ties go to the older)
        let mut leaders: IdMap<(f32, u32)> = IdMap::default();
        for c in self.creatures.iter().filter(|c| c.alive) {
            if let Some(g) = c.group {
                let e = sums.entry(g).or_insert((0.0, 0.0, 0));
                e.0 += c.x;
                e.1 += c.y;
                e.2 += 1;
                let score = c.stat(INT) + if c.is_adult() { 20.0 } else { 0.0 } + c.age * 1e-6;
                let l = leaders.entry(g).or_insert((f32::MIN, c.id));
                if score > l.0 {
                    *l = (score, c.id);
                }
            }
        }
        self.groups.retain(|g| sums.contains_key(&g.id));
        for i in 0..self.creatures.len() {
            let c = self.creatures[i];
            if !c.alive || c.def().solitary {
                continue;
            }
            let orphan = match c.group {
                None => true,
                Some(g) => !sums.contains_key(&g),
            };
            if !orphan {
                continue;
            }
            let mut best: Option<(u32, f32)> = None;
            for g in &self.groups {
                if g.sp != c.sp {
                    continue;
                }
                let d = dist(c.x, c.y, g.cx, g.cy);
                // (a lone Dryosaurus looks much further for a drift to join: 3500)
                if d < if c.sp == DRYO { 3500.0 } else { 1900.0 } && best.map_or(true, |b| d < b.1) {
                    best = Some((g.id, d));
                }
            }
            let gid = match best {
                Some((g, _)) => g,
                None => {
                    let g = self.new_group(c.sp, c.x, c.y);
                    sums.insert(g, (c.x, c.y, 1));
                    g
                }
            };
            self.creatures[i].group = Some(gid);
        }

        let mut asleep: IdMap<usize> = IdMap::default();
        for c in self.creatures.iter().filter(|c| c.alive && c.state == State::Sleeping) {
            if let Some(g) = c.group {
                *asleep.entry(g).or_insert(0) += 1;
            }
        }
        for g in &mut self.groups {
            g.asleep = asleep.get(&g.id).copied().unwrap_or(0);
        }
        let weather = self.weather;
        let n = self.groups.len();
        for gi in 0..n {
            let id = self.groups[gi].id;
            if let Some(&(sx, sy, cnt)) = sums.get(&id) {
                let g = &mut self.groups[gi];
                g.cx = sx / cnt as f32;
                g.cy = sy / cnt as f32;
                g.count = cnt;
                g.alarm_t = (g.alarm_t - dt).max(0.0);
                g.charge_t = (g.charge_t - dt).max(0.0);
                g.leader = leaders.get(&id).map(|l| l.1);
                g.timer -= dt;
                g.food_check_t -= dt;
            }
        }
        // how far each moving drift or troop's rearmost member trails behind its centre
        self.herd_lag.clear();
        let dirs: IdMap<(f32, f32, f32, f32)> = self
            .groups
            .iter()
            .filter(|g| small_herd(g.sp) && g.state == GroupState::Migrating && g.count >= 2)
            .map(|g| {
                let (dx, dy) = (g.tx - g.cx, g.ty - g.cy);
                let l = (dx * dx + dy * dy).sqrt().max(1.0);
                (g.id, (g.cx, g.cy, dx / l, dy / l))
            })
            .collect();
        if !dirs.is_empty() {
            for c in self.creatures.iter().filter(|c| c.alive) {
                if let Some(&(cx, cy, ux, uy)) = c.group.and_then(|g| dirs.get(&g)) {
                    let behind = -((c.x - cx) * ux + (c.y - cy) * uy);
                    let e = self.herd_lag.entry(c.group.unwrap()).or_insert(0.0);
                    *e = e.max(behind);
                }
            }
        }
        for gi in 0..n {
            if self.groups[gi].food_check_t <= 0.0 {
                let (cx, cy) = (self.groups[gi].cx, self.groups[gi].cy);
                // (for drifts and troops only plants worth walking to count: bare stubs kept them on
                // stripped ground, where hungry members spent most of their time walking 100-300 between
                // meals. Bigger herds keep the old count: moving them on as readily left T. rex, which
                // track herds by scent, arriving after they had gone)
                let sp = self.groups[gi].sp;
                let f = if small_herd(sp) { self.grazeable_food(cx, cy, 450.0) } else { self.local_food(cx, cy, 450.0) };
                // (and how much its members fear the ground it stands on)
                let fear = if SPECIES[sp].diet == Diet::Herb { self.herd_fear(self.groups[gi].id, cx, cy) } else { 0.0 };
                let g = &mut self.groups[gi];
                g.food_check_t = 5.0;
                g.local_food = f;
                g.fear_here = fear;
            }
            let (gid, cx, cy, sp, cnt, state, tx, ty, timer, local_food, fear_here) = {
                let g = &self.groups[gi];
                (g.id, g.cx, g.cy, g.sp, g.count, g.state, g.tx, g.ty, g.timer, g.local_food, g.fear_here)
            };
            match state {
                GroupState::Migrating => {
                    if dist(cx, cy, tx, ty) < 260.0 + cnt as f32 * 10.0 {
                        let t = self.rng.range(60.0, 140.0);
                        let g = &mut self.groups[gi];
                        g.state = GroupState::CalmGrazing;
                        g.timer = t;
                    } else if timer < if self.bedded_time(sp) { -90.0 } else { -240.0 } {
                        let g = &mut self.groups[gi];
                        g.state = GroupState::CalmGrazing;
                        g.tx = cx;
                        g.ty = cy;
                        g.timer = 60.0;
                    }
                }
                GroupState::CalmGrazing => {
                    // (Jon, 22 Dec 2026) towards bedtime the herd moves to a sheltered roost, and stays there while
                    // it sleeps unless something frightens it off
                    if self.settling_time(sp) && self.groups[gi].roost_day != self.day() {
                        let (x, y) = self.choose_roost(gi);
                        let day = self.day();
                        let g = &mut self.groups[gi];
                        g.roost_day = day;
                        g.roost = Some((x, y));
                        g.tx = x;
                        g.ty = y;
                        g.state = GroupState::Migrating;
                        g.timer = 0.0;
                        continue;
                    }
                    let bedded = self.bedded_time(sp);
                    let mut relocate = !bedded && (timer <= 0.0 || (!pack_raptor(sp) && local_food < (if sp == PSIT { 25.0 } else { 40.0 }) * cnt as f32));
                    // a plant-eater herd moves off ground its members have learned to fear: on average 3
                    // days of fear each, plus 6 (so one member's single fright doesn't uproot a herd).
                    // Giants hold their feeding grounds.
                    // (wave 1) Brachiosaurus pods move up into the highlands for the Dry Migration season and
                    // back down after it (checked now and then, about every 10 s)
                    if !relocate && sp == BRACH && self.brach_uphill() != (self.terrain.biome_at(cx, cy) == Biome::Highlands) && self.rng.chance(dt / 10.0) {
                        relocate = true;
                    }
                    if !relocate && sp != BRACH && fear_here > 3.0 * cnt as f32 + 6.0 {
                        relocate = true;
                        self.probe.fear_moves += 1;
                    }
                    if !bedded && !(weather == Weather::Dry && self.terrain.biome_at(cx, cy) == Biome::River) {
                        for o in &self.groups {
                            if o.id == gid {
                                continue;
                            }
                            let d = dist(o.cx, o.cy, cx, cy);
                            let min_comfort = if o.sp == sp { 760.0 } else { 500.0 };
                            if d < min_comfort && (cnt < o.count || (cnt == o.count && gid > o.id)) {
                                relocate = true;
                                break;
                            }
                        }
                    }
                    if relocate {
                        let (ntx, nty) = self.choose_group_target(gi);
                        let g = &mut self.groups[gi];
                        g.tx = ntx;
                        g.ty = nty;
                        g.state = GroupState::Migrating;
                        g.timer = 0.0;
                    }
                }
            }
        }
    }

    /// Herd fission (original L1311-1323, L1360-1365): pods over 5, herds over 9, drifts over 10 and
    /// packs over 6 split in half, and the new half heads off elsewhere.
    /// Dryosaurus band together for safety: a drift of 4 or fewer within 1600 of another drift joins it,
    /// if together they are no more than 10 (the smaller joins the bigger; ties go to the older drift).
    /// (With Jon's breakaway rule, every herd plant-eater does the same: a herd of up to half its kind's
    /// split size joins a bigger herd of its kind within 1600 if together they stay at or under that
    /// size - unless a grown member of Aggression 7+ is in it: the breakaways keep apart.)
    fn merge_drifts(&mut self) {
        let n = self.groups.len();
        for gi in 0..n {
            let (gid, cnt, cx, cy, sp) = {
                let g = &self.groups[gi];
                (g.id, g.count, g.cx, g.cy, g.sp)
            };
            if SPECIES[sp].diet == Diet::Carn || cnt == 0 {
                continue;
            }
            let (small, cap) = if sp == DRYO { (4, 10) } else { (group_cap(sp) / 2, group_cap(sp)) };
            if cnt > small {
                continue;
            }
            if self.creatures.iter().any(|c| c.alive && c.group == Some(gid) && c.growth() >= 0.8 && c.stat(AGG) >= 7.0) {
                continue;
            }
            let into = (0..n)
                .filter(|&o| {
                    let g = &self.groups[o];
                    o != gi && g.sp == sp && g.count > 0 && g.count + cnt <= cap && (g.count > cnt || (g.count == cnt && g.id < gid)) && dist(cx, cy, g.cx, g.cy) < 1600.0
                })
                .min_by(|&a, &b| dist(cx, cy, self.groups[a].cx, self.groups[a].cy).partial_cmp(&dist(cx, cy, self.groups[b].cx, self.groups[b].cy)).unwrap());
            if let Some(oi) = into {
                let oid = self.groups[oi].id;
                for c in self.creatures.iter_mut().filter(|c| c.alive && c.group == Some(gid)) {
                    c.group = Some(oid);
                }
                self.groups[oi].count += cnt;
                self.groups[gi].count = 0;
                let msg = format!("{} {} joins {} for safety in numbers", SPECIES[sp].name, self.groups[gi].label, self.groups[oi].label);
                self.push_log(msg, (190, 210, 170));
            }
        }
    }

    fn split_groups(&mut self) {
        // (the sizes are in group_cap)
        let n = self.groups.len();
        for gi in 0..n {
            let (gid, sp, cnt) = (self.groups[gi].id, self.groups[gi].sp, self.groups[gi].count);
            let cap = group_cap(sp);
            if cnt <= cap {
                continue;
            }
            let (cx, cy) = (self.groups[gi].cx, self.groups[gi].cy);
            let new = self.new_group(sp, cx, cy);
            let members: Vec<usize> = (0..self.creatures.len()).filter(|&i| self.creatures[i].alive && self.creatures[i].group == Some(gid)).collect();
            let half = members.len() / 2;
            for &m in members.iter().take(half) {
                self.creatures[m].group = Some(new);
            }
            let ng = self.groups.len() - 1;
            self.groups[ng].count = half;
            self.groups[gi].count = members.len() - half;
            let (tx, ty) = self.choose_group_target(ng);
            let g = &mut self.groups[ng];
            g.tx = tx;
            g.ty = ty;
            g.state = GroupState::Migrating;
            g.timer = 0.0;
            let label = if pack_raptor(sp) { "pack" } else if sp == PSIT { "troop" } else { "herd" };
            self.push_log(format!("A {} {} splits in two", SPECIES[sp].name, label), (190, 210, 170));
        }
    }

    /// (Jon's rule, 21 Dec 2026) A grown, aggressive member of a plant-eater herd tends to break away and
    /// take a few followers with it (fission). Each grown member (past 80% grown) of a herd of 4+ with
    /// Aggression 7+ does so with a chance a day of FISSION_DAY x ((Aggression - 6) / 4)^2: Aggression 7
    /// 3%, 8 12.5%, 9 28%, 10 50% (at FISSION_DAY 0.5). Not while the herd is alarmed. The nearest
    /// herd-mates follow it, up to a third of the herd (at least one), and they set off as a new herd.
    /// Applies to every herd plant-eater (and Struthiomimus flocks), not the hunters' packs.
    fn aggressive_fission(&mut self, dt: f32) {
        let n = self.groups.len();
        for gi in 0..n {
            let (gid, sp, cnt, alarmed) = (self.groups[gi].id, self.groups[gi].sp, self.groups[gi].count, self.groups[gi].alarm_t > 0.0);
            if SPECIES[sp].diet == Diet::Carn || cnt < 4 || alarmed {
                continue;
            }
            let members: Vec<usize> = (0..self.creatures.len()).filter(|&i| self.creatures[i].alive && self.creatures[i].group == Some(gid)).collect();
            let mut leader = None;
            for &m in &members {
                let c = &self.creatures[m];
                let agg = c.stat(AGG);
                if c.growth() < 0.8 || agg < 7.0 {
                    continue;
                }
                // (a loner is readier to go, a sociable one less so)
                let p_day = FISSION_DAY * ((agg - 6.0) / 4.0).powi(2) * (1.0 - 0.6 * c.lean(SOC));
                if self.rng.chance(p_day * dt / BEAT) {
                    leader = Some(m);
                    break;
                }
            }
            let Some(li) = leader else { continue };
            let (lx, ly) = (self.creatures[li].x, self.creatures[li].y);
            let mut rest: Vec<(usize, f32)> = members.iter().filter(|&&m| m != li).map(|&m| {
                // (its companions and its young come first, then whoever is nearest)
                let (o, l) = (&self.creatures[m], &self.creatures[li]);
                let close = l.dear(o.id) || o.dear(l.id);
                (m, dist(lx, ly, o.x, o.y) * if close { 0.25 } else { 1.0 })
            }).collect();
            rest.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            let follow = (members.len() / 3).max(2) - 1;
            let new = self.new_group(sp, lx, ly);
            let ng = self.groups.len() - 1;
            self.creatures[li].group = Some(new);
            for &(m, _) in rest.iter().take(follow) {
                self.creatures[m].group = Some(new);
            }
            let moved = 1 + follow.min(rest.len());
            self.groups[ng].count = moved;
            self.groups[gi].count = members.len() - moved;
            let (tx, ty) = self.choose_group_target(ng);
            let g = &mut self.groups[ng];
            g.tx = tx;
            g.ty = ty;
            g.state = GroupState::Migrating;
            g.timer = 0.0;
            self.probe.fissions[sp] += 1;
            let label = if sp == PSIT { "troop" } else if sp == STRU { "flock" } else { "herd" };
            let msg = format!("{} breaks away from its {} with {} others", self.name_of(self.creatures[li].id, sp), label, moved - 1);
            self.push_log(msg, (190, 210, 170));
        }
    }

    /// A plant-eater herd's shared fear of a place: the days of danger its members remember there, summed.
    fn herd_fear(&self, gid: u32, x: f32, y: f32) -> f32 {
        let mut f = 0.0;
        for c in self.creatures.iter().filter(|c| c.alive && c.group == Some(gid)) {
            for s in &c.spots {
                if s.uses > 0 && s.kind == DANGER && dist(s.x, s.y, x, y) < danger_r(s.uses) {
                    f += s.uses as f32;
                }
            }
        }
        f
    }

    /// What a plant-eater herd knows between its members: every place of danger they remember (with the
    /// days left), and every meadow they remember that none of them fears.
    fn herd_lore(&self, gid: u32) -> (Vec<(f32, f32, u8)>, Vec<(f32, f32, u8)>) {
        let members: Vec<&Creature> = self.creatures.iter().filter(|c| c.alive && c.group == Some(gid)).collect();
        let mut fears = Vec::new();
        let mut meadows = Vec::new();
        for c in &members {
            for s in &c.spots {
                if s.uses > 0 && s.kind == DANGER {
                    fears.push((s.x, s.y, s.uses));
                }
            }
        }
        for c in &members {
            for s in &c.spots {
                if s.uses > 0 && s.kind == 0 && !fears.iter().any(|f| dist(f.0, f.1, s.x, s.y) < danger_r(f.2)) {
                    meadows.push((s.x, s.y, s.uses));
                }
            }
        }
        (fears, meadows)
    }

    fn choose_group_target(&mut self, gi: usize) -> (f32, f32) {
        let (gid, cx, cy, sp) = {
            let g = &self.groups[gi];
            (g.id, g.cx, g.cy, g.sp)
        };
        let def = &SPECIES[sp];
        let h0 = self.terrain.height_at(cx, cy);
        let mut best = (cx, cy);
        let mut best_score = f32::MIN;
        // A plant-eater herd steers by what its members remember (memory pass): away from places of
        // danger (and from routes through them), and back toward meadows that fed them safely - the best
        // three of which are always among the places it weighs. So herds settle into the safer parts of
        // the island they know, and drift off ground where they keep being attacked.
        let (fears, mut meadows) = if def.diet == Diet::Herb { self.herd_lore(gid) } else { (Vec::new(), Vec::new()) };
        meadows.sort_by(|a, b| b.2.cmp(&a.2));
        // (wave 1) in the Dry Migration season a Brachiosaurus pod weighs places up in the hills too
        let uphill = sp == BRACH && self.brach_uphill();
        let mut cands: Vec<(f32, f32)> = (0..22).map(|k| {
            let prefs: &[Biome] = if uphill && k % 2 == 0 { &[Biome::Highlands] } else { def.preferred };
            let (x, y, _) = self.random_land_point(prefs, 4);
            (x, y)
        }).collect();
        for m in meadows.iter().take(3) {
            let (jx, jy) = (self.rng.range(-150.0, 150.0), self.rng.range(-150.0, 150.0));
            if self.terrain.is_land(m.0 + jx, m.1 + jy) {
                cands.push((m.0 + jx, m.1 + jy));
            }
        }
        for (x, y) in cands {
            let travel = dist(x, y, cx, cy);
            let mut score = 0.0;
            if travel < 600.0 {
                score -= (600.0 - travel) * 1.4;
            } else if travel > 6400.0 {
                score -= (travel - 6400.0) * 0.25;
            }
            let mut min_other = f32::MAX;
            for o in &self.groups {
                if o.id == gid {
                    continue;
                }
                let d = dist(x, y, o.cx, o.cy).min(dist(x, y, o.tx, o.ty));
                min_other = min_other.min(d);
            }
            if min_other < 1450.0 {
                score -= (1450.0 - min_other) * 2.4;
            } else {
                score += min_other.min(3200.0) * 0.25;
            }
            if pack_raptor(sp) {
                let mut prey = 0.0;
                let mut rivals = 0.0;
                for c in self.creatures.iter().filter(|c| c.alive) {
                    let d = dist(x, y, c.x, c.y);
                    if armoured(c) {
                        // (no meal for a pack, and no place to stroll into)
                        if d < 600.0 {
                            rivals += 0.5;
                        }
                    } else if c.def().diet != Diet::Carn && d < 1500.0 {
                        prey += 1.0;
                    } else if c.is_carn() && c.group != Some(gid) && d < 1200.0 {
                        rivals += 1.0;
                    }
                }
                score += prey * 60.0 - rivals * 250.0;
            } else {
                score += self.local_food(x, y, 400.0) * 1.5;
            }
            for &(fx, fy, u) in &fears {
                let reach = danger_r(u) + 700.0;
                let d = dist(x, y, fx, fy);
                if d < reach {
                    score -= u as f32 * 40.0 * (1.0 - d / reach);
                }
                let r = danger_r(u);
                let sd = seg_dist(cx, cy, x, y, fx, fy);
                if sd < r {
                    score -= u as f32 * 12.0 * (1.0 - sd / r);
                }
            }
            let fond = meadows.iter().map(|m| {
                let d = dist(x, y, m.0, m.1);
                if d < 700.0 { m.2.min(15) as f32 * 22.0 * (1.0 - d / 700.0) } else { 0.0 }
            }).fold(0.0, f32::max);
            score += fond;
            // where its kind lives (wave 1: species::habitat)
            score += self.habitat_at(sp, x, y) * 700.0;
            // In the Dry Migration season herds trek to permanent rivers; otherwise water is a bonus.
            // (Dry-country kinds, which get much of their water from their food, make do with rain ponds.)
            if (self.season() == Season::DrySpell || self.weather == Weather::Dry) && dry_country(sp) {
                match self.nearest_water(x, y, false) {
                    Some((_, _, wd)) if wd < 2000.0 => score += 300.0,
                    _ => {}
                }
            } else if self.season() == Season::DrySpell || self.weather == Weather::Dry {
                // (Brachiosaurus pods, heading up into the hills, will walk further down to drink)
                let near = if sp == BRACH { 2600.0 } else { 1200.0 };
                match self.nearest_water(x, y, true) {
                    Some((_, _, wd)) if wd < near => score += 900.0,
                    _ => score -= 400.0,
                }
            } else if let Some((_, _, wd)) = self.nearest_water(x, y, false) {
                if wd < 1200.0 {
                    score += 300.0;
                }
            }
            let climb = (self.terrain.height_at(x, y) - h0).max(0.0);
            // (a pod migrating up into the hills for the dry season minds the climb far less)
            score -= climb * if uphill { 0.3 } else { 1.2 };
            if score > best_score {
                best_score = score;
                best = (x, y);
            }
        }
        best
    }

    /// Fight or flight against a threat (a known predator, or an alarm with an unknown one).
    pub fn fight_or_flight(&self, c: &Creature, pid: Option<u32>, group: Option<usize>) -> Nerve {
        let defender = c.sp == ANKY || armoured(&c);
        // (wave 2) a Protoceratops stands its ground: it faces a hunter as a defender does
        // (a mother whose young is crying out stands by it as she would by her nest)
        let brave = defender || c.sp == PROTO || (c.nest.is_some() && c.stat(AGG) >= 6.0) || c.heed == Heed::Young;
        let (pm, pack) = match pid.and_then(|id| self.get(id)) {
            Some(p) => (p.might(), p.group.and_then(|g| self.group_idx(g)).map_or(1, |gi| self.groups[gi].count)),
            None => (50.0, 1), // unseen: about a middling hunter
        };
        let herd = group.map_or(1, |gi| self.groups[gi].count);
        nerve(c, pm, pack, herd, brave)
    }

    /// The might `c` has on its side: its own, and its pack's if it is a pack hunter.
    fn side_of(&self, c: &Creature) -> f32 {
        let n = if pack_raptor(c.sp) { c.group.and_then(|g| self.group_idx(g)).map_or(1, |gi| self.groups[gi].count) } else { 1 };
        side(c.might(), n)
    }

    /// Pick a flight direction: dull creatures run straight away; clever ones avoid climbs and the sea.
    /// Where a fleeing Psittacosaurus runs, given the heading it has scattered on (px, py):
    /// - **Cutting aside** (the "turning gambit" of small, nimble prey): with a hunter on its heels and
    ///   about to strike, it swerves hard - about 75 degrees off the hunter's line, on the side it is
    ///   already on - rather than running straight ahead where a faster hunter simply runs it down. A big
    ///   hunter can't turn as tightly as a small one (see move_creature), so it overshoots and loses
    ///   ground; a hunter as nimble as itself (a Velociraptor) is hardly fooled.
    /// - **Thicket to thicket**: otherwise it makes for the nearest thicket that doesn't lie back toward
    ///   the hunter (within 280, off its line by at most 100 degrees, not the one it is in), slipping on
    ///   from one to the next, so the hunter keeps losing sight of it; it goes to ground once out of
    ///   sight and well away from where it was last seen (see the freeze in update_creature).
    #[allow(clippy::too_many_arguments)]
    fn psit_escape(&mut self, c: &Creature, pred: Option<Creature>, tx: f32, ty: f32, px: f32, py: f32, new_flight: bool, dt: f32) -> (f32, f32) {
        if c.injury_speed() < 0.6 || c.stumble_t > 0.0 {
            return (px, py);
        }
        if let Some(p) = pred.filter(|p| p.alive && p.state == State::Hunting && (p.target_id == Some(c.id) || p.committed_to == Some(c.id))) {
            let d = dist(c.x, c.y, p.x, p.y);
            let reach = p.radius() + c.radius() + 18.0;
            let ps = p.speed_now;
            if ps > 15.0 && d < reach + 30.0 + ps * 0.35 {
                let h = p.vy.atan2(p.vx);
                // which side of the hunter's line it is on (+1 left, -1 right)
                let side = if p.vx * (c.y - p.y) - p.vy * (c.x - p.x) >= 0.0 { 1.0 } else { -1.0 };
                for s in [side, -side] {
                    let a = h + s * 1.3;
                    let (jx, jy) = (c.x + a.cos() * 200.0, c.y + a.sin() * 200.0);
                    if self.terrain.is_land(c.x + a.cos() * 60.0, c.y + a.sin() * 60.0) && self.terrain.is_land(jx, jy) {
                        self.probe.psit_jinks += dt;
                        return (jx, jy);
                    }
                }
            }
        }
        let (fx, fy) = (px - c.x, py - c.y);
        let fl = (fx * fx + fy * fy).sqrt().max(1.0);
        let threat_d = dist(c.x, c.y, tx, ty);
        let mut out = Vec::new();
        self.cover_grid.query(c.x, c.y, 280.0, &mut out);
        let mut best: Option<((f32, f32), f32)> = None;
        for &i in &out {
            let cv = self.cover[i as usize];
            let (vx, vy) = (cv.x - c.x, cv.y - c.y);
            let dcv = (vx * vx + vy * vy).sqrt();
            // (not the thicket it is already in: from there it slips on to the next)
            if dcv > 280.0 || dcv < cv.r + 8.0 {
                continue;
            }
            let ang = ((vx * fx + vy * fy) / (dcv * fl)).clamp(-1.0, 1.0).acos();
            if ang > 1.75 || (dist(cv.x, cv.y, tx, ty) < threat_d * 0.9 && dcv > 50.0) {
                continue;
            }
            if self.terrain.water_at(cv.x, cv.y) != Water::None {
                continue;
            }
            let s = dcv * (1.0 + ang) - cv.r * 2.0;
            if best.map_or(true, |b| s < b.1) {
                best = Some(((cv.x, cv.y), s));
            }
        }
        match best {
            Some((spot, _)) => {
                if new_flight {
                    self.probe.psit_dashes += 1;
                }
                spot
            }
            None => (px, py),
        }
    }

    fn flee_point(&mut self, c: &Creature) -> (f32, f32) {
        let dx = c.x - c.fx;
        let dy = c.y - c.fy;
        let int = c.stat(INT);
        // Which way is away: straight from the threat it is fleeing - and, for a thinking animal, from
        // every other hunter in view as well (each pushing harder the closer, more fearsome and more
        // intent on the hunt it is), so it doesn't bolt from one hunter into the jaws of another. How much
        // the others count grows with Intelligence (none at 2, fully at 8 and over).
        let hunters = self.seen_predators(c, c.vision());
        let base = {
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            let (mut ax, mut ay) = (dx / l, dy / l);
            let weigh = ((int - 2.0) / 6.0).clamp(0.0, 1.0);
            if weigh > 0.0 {
                let reach = c.vision().max(200.0);
                for h in &hunters {
                    let (hx, hy) = (c.x - h.x, c.y - h.y);
                    let hd = (hx * hx + hy * hy).sqrt().max(1.0);
                    if hd > reach || dist(h.x, h.y, c.fx, c.fy) < 40.0 {
                        continue; // (the one it is fleeing already counts)
                    }
                    let w = (1.0 - hd / reach) * (0.5 + 0.1 * h.fear) * if h.hunting { 1.6 } else { 1.0 } * 1.6 * weigh;
                    ax += hx / hd * w;
                    ay += hy / hd * w;
                }
            }
            if ax.abs() + ay.abs() < 0.05 {
                dy.atan2(dx)
            } else {
                ay.atan2(ax)
            }
        };
        let open = |t: &Terrain, a: f32| t.is_land(c.x + a.cos() * 400.0, c.y + a.sin() * 400.0) && t.is_land(c.x + a.cos() * 150.0, c.y + a.sin() * 150.0);
        // Water slows a runner down, so it is a poor place to flee into: every animal (except the
        // Baryonyx, at home in it) prefers a line that stays dry, and only takes to the water when there
        // is no dry way out.
        let ponds = self.ponds_active();
        let wet_at = |t: &Terrain, x: f32, y: f32| match t.water_at(x, y) {
            Water::None => false,
            Water::Seasonal => ponds,
            _ => true,
        };
        let swimmer = aquatic(c.sp);
        // blind panic: a terrified animal bolts the wrong way - uphill or into water - where it is
        // slowed and easily caught
        if c.panic > 75.0 && self.rng.chance(((c.panic - 75.0) / 25.0 * 0.7).min(0.7)) {
            self.stats.blind_bolts += 1;
            let h0 = self.terrain.height_at(c.x, c.y);
            let mut worst = (c.x + base.cos() * 400.0, c.y + base.sin() * 400.0);
            let mut worst_s = f32::MIN;
            for k in -3..=3 {
                let a = base + k as f32 * 0.4;
                let (px, py) = (c.x + a.cos() * 300.0, c.y + a.sin() * 300.0);
                if !self.terrain.is_land(c.x + a.cos() * 120.0, c.y + a.sin() * 120.0) {
                    continue;
                }
                let climb = (self.terrain.height_at(px, py) - h0).max(0.0);
                let s = climb * 2.0 + self.terrain.depth_at(px, py) * 400.0 + if wet_at(&self.terrain, px, py) { 150.0 } else { 0.0 } + self.rng.range(0.0, 60.0);
                if s > worst_s {
                    worst_s = s;
                    worst = (px, py);
                }
            }
            return worst;
        }
        let dry = |t: &Terrain, a: f32| swimmer || (!wet_at(t, c.x + a.cos() * 150.0, c.y + a.sin() * 150.0) && !wet_at(t, c.x + a.cos() * 400.0, c.y + a.sin() * 400.0) && !wet_at(t, c.x + a.cos() * 270.0, c.y + a.sin() * 270.0));
        if !self.rng.chance(int / 10.0) {
            // run straight away, veering for a dry line (or, pinned against the sea, along the shore
            // instead of running on the spot at the water's edge)
            for need_dry in [true, false] {
                if open(&self.terrain, base) && (!need_dry || dry(&self.terrain, base)) {
                    return (c.x + base.cos() * 400.0, c.y + base.sin() * 400.0);
                }
                for k in 1..=8 {
                    for sgn in [1.0f32, -1.0] {
                        let a = base + sgn * k as f32 * 0.35;
                        if open(&self.terrain, a) && (!need_dry || dry(&self.terrain, a)) {
                            return (c.x + a.cos() * 400.0, c.y + a.sin() * 400.0);
                        }
                    }
                }
            }
            return (c.x + base.cos() * 400.0, c.y + base.sin() * 400.0);
        }
        let h0 = self.terrain.height_at(c.x, c.y);
        let mut best = (c.x + base.cos() * 400.0, c.y + base.sin() * 400.0);
        let mut best_s = f32::MIN;
        for k in -3..=3 {
            let a = base + k as f32 * 0.35;
            let px = c.x + a.cos() * 400.0;
            let py = c.y + a.sin() * 400.0;
            if !open(&self.terrain, a) {
                continue;
            }
            let climb = (self.terrain.height_at(px, py) - h0).max(0.0);
            let deep = self.terrain.depth_at(px, py);
            let water_cost = if swimmer { -60.0 * deep } else { deep * 600.0 + if dry(&self.terrain, a) { 0.0 } else { 260.0 } };
            // (and keeps clear of every hunter in view, not just the one behind it)
            let mut s = dist(px, py, c.fx, c.fy) - climb * 2.0 - water_cost + if self.in_cover(px, py) { 60.0 + 14.0 * int } else { 0.0 };
            for h in &hunters {
                s -= (h.berth * 1.5 - dist(px, py, h.x, h.y)).max(0.0) * 1.5;
            }
            if s > best_s {
                best_s = s;
                best = (px, py);
            }
        }
        best
    }

    fn update_creature(&mut self, i: usize, dt: f32) {
        let mut c = self.creatures[i];
        if !c.alive || self.is_spy(c.id) || self.is_killer(c.id) {
            return;
        }
        if self.is_dazed(c.id) {
            (c.vx, c.vy, c.speed_now) = (0.0, 0.0, 0.0);
            self.creatures[i] = c;
            return;
        }
        let def = c.def();
        c.age += dt;
        c.attack_cd = (c.attack_cd - dt).max(0.0);
        c.breed_cd = (c.breed_cd - dt).max(0.0);
        c.hunt_rest = (c.hunt_rest - dt).max(0.0);
        c.wander_t -= dt;
        c.flee_t = (c.flee_t - dt).max(0.0);
        c.lunge_t = (c.lunge_t - dt).max(0.0);
        c.charge_t = if c.state == State::Hunting { (c.charge_t - dt).max(0.0) } else { 0.0 };
        c.hurt_t = (c.hurt_t - dt).max(0.0);
        c.vocal_cd = (c.vocal_cd - dt).max(0.0);
        c.pause_t = (c.pause_t - dt).max(0.0);
        c.pause_cd = (c.pause_cd - dt).max(0.0);
        c.curio_t = (c.curio_t - dt).max(0.0);
        c.curio_cd = (c.curio_cd - dt).max(0.0);
        c.hole_t = (c.hole_t - dt).max(0.0);
        c.cry_cd = (c.cry_cd - dt).max(0.0);
        c.unease = (c.unease - dt / cries::UNEASE_SECS).max(0.0);
        c.heed_t = (c.heed_t - dt).max(0.0);
        if c.lure != Lure::None && dist(c.x, c.y, c.curio.0, c.curio.1) <= 70.0 + c.radius() {
            c.curio_look = (c.curio_look - dt).max(0.0);
        }
        c.courted_t = (c.courted_t - dt).max(0.0);
        let max_h = c.max_health();
        if c.health > max_h {
            c.health = max_h; // ageing lowers the ceiling
        }
        let radius = c.radius();
        let vision = c.vision();
        let tod = self.time_of_day();
        // darkness, and sleep long overdue, dull its sight
        c.dim = 1.0 - (1.0 - (1.0 - sleep::night_eyes(c.sp)) * sleep::night_depth(tod)) * (1.0 - 0.15 * sleep::overdue(&c));
        let mut frac = 0.0f32;
        let mut decided = false;
        let group = c.group.and_then(|g| self.group_idx(g));

        // ---------------- panic. It builds steadily while fleeing (slowly for a bold animal - high
        // Aggression - fast for a timid one, faster with a fearsome enemy close by), and jumps a little
        // with each wound, in proportion to the share of its health lost. Otherwise it drains. A
        // panicking runner stumbles (everything stops for a moment) and may bolt somewhere foolish (see
        // flee_point).
        // (a steady animal panics up to 40% more slowly, a nervous one as much faster)
        let timid = (1.5 - 0.11 * c.stat(AGG)).max(0.3) * (1.0 - 0.4 * c.lean(NRV)) * (1.0 + 0.3 * c.unease);
        // (wounds and bleeding only - wasting from hunger or thirst doesn't count)
        let lost = if c.hurt_t > 0.0 || c.bleed_t > 0.0 { (c.last_health - c.health).max(0.0) } else { 0.0 };
        c.last_health = c.health;
        if lost > 0.0 {
            c.panic = (c.panic + lost / max_h * 100.0 * 0.5 * timid).min(100.0);
        }
        let fleeing = c.state == State::Fleeing || (c.state == State::Wary && c.flee_t > 0.0);
        if fleeing {
            let foe = self.foe_fear(&c, 350.0);
            // (and from flames close by)
            let heat = if self.wild.quiet() { 0.0 } else { self.wild.nearest(c.x, c.y, 200.0).map_or(0.0, |n| wildfire::FIRE_DREAD * (1.0 - n.2 / 200.0)) };
            c.panic = (c.panic + 4.5 * timid * (0.4 + 0.12 * foe + heat) * dt).min(100.0);
        } else if lost <= 0.0 {
            c.panic = (c.panic - (6.0 + 0.6 * c.stat(AGG)) * dt).max(0.0);
        }
        c.stumble_t = (c.stumble_t - dt).max(0.0);
        if c.stumble_t <= 0.0 && c.panic > 60.0 && c.speed_now > 8.0 && self.rng.chance(((c.panic - 60.0) / 40.0 * STUMBLE_RATE * dt).min(1.0)) {
            c.stumble_t = self.rng.range(0.6, 1.4);
            self.stats.stumbles += 1;
            c.vx *= 0.35;
            c.vy *= 0.35;
            if self.rng.chance(0.3) {
                self.fx(Fx::Shove, c.x, c.y, c.sp, c.heading, radius);
            }
        }
        if c.stumble_t > 0.0 {
            c.tx = c.x;
            c.ty = c.y;
            decided = true;
        }

        // ---------------- fire in the brush: out of its way (wildfire.rs)
        if !decided && !self.wild.quiet() {
            decided = self.flee_fire(&mut c, &mut frac);
        }

        // ---------------- being courted: stand still (not mid-fight)
        if !decided && c.courted_t > 0.0 && c.state != State::Vendetta {
            c.state = State::Courting;
            c.tx = c.x;
            c.ty = c.y;
            decided = true;
        }

        // ---------------- fighting to the death: nothing else matters until one of them is dead
        if !decided && c.state == State::Vendetta {
            decided = self.vendetta(&mut c, dt, &mut frac);
        }

        // ---------------- a hunter that weighs its fights springs clear of an animal that turns on it
        if !decided && weighs_fights(c.sp) && c.state != State::Vendetta {
            if let Some(o) = self.coming_for(&c) {
                // (not from one that is no match for it, or a bite or two from death)
                if fight_cost(&c, &o) > 0.35 && self.can_outrun(&c, &o) {
                    if c.target_id == Some(o.id) {
                        // it lets the quarry go
                        c.target_id = None;
                        c.committed_to = None;
                        c.hunt_rest = 15.0;
                    }
                    self.spring_clear(&mut c, &o);
                    frac = 1.0;
                    decided = true;
                }
            }
        }

        let pt0 = crate::clock::Instant::lap();
        // ---------------- threats: flee hunters, keep away from visible idle predators
        let defender = c.sp == ANKY || armoured(&c);
        // (a calm animal looks round properly every third step - still about 20 times a second at
        // normal speed - while one already fleeing, wary or fighting keeps watching every step)
        let alert = matches!(c.state, State::Fleeing | State::Wary | State::Defending | State::Mobbing | State::Sentry | State::Roused) || c.flee_t > 0.0 || c.pause_t > 0.0 || dt > 0.1;
        let scan_now = alert || (c.id as u64 + self.step_count) % 3 == 0;
        if !decided && scan_now {
            let (mut danger, wary) = match self.sight_of(&c).filter(|s| s.scanned) {
                Some(s) => (s.danger, s.wary),
                None => self.scan_threats(&c, vision),
            };
            // the herd's alarm reaches every member, even those who saw nothing
            if let Some(gi) = group {
                let g = &self.groups[gi];
                if g.alarm_t > 0.0 && danger.is_none() && dist(c.x, c.y, g.alarm_x, g.alarm_y) < 2500.0 {
                    danger = Some((g.alarm_x, g.alarm_y, dist(c.x, c.y, g.alarm_x, g.alarm_y), g.alarm_pred));
                }
            }
            // Psittacosaurus: freeze, then scatter. In the undergrowth a troop member that hasn't been
            // singled out goes stock-still and trusts its cover (a frozen animal in cover is very hard to
            // spot); once flushed - the hunter is on it, or right on top of it - it bolts (below).
            // Psittacosaurus: freeze or run. Stock-still in the undergrowth it is very hard to see, so it
            // freezes for a hunter that is merely about - but only while the hunter is too far off to pick
            // it out there (otherwise freezing just lets it walk up). A hunter coming its way that could
            // spot it, it runs from early, while it still has a lead (small prey slower than their hunters
            // live by fleeing early or not at all). Once running it makes from thicket to thicket (see
            // psit_escape) and goes to ground only when the hunter has lost sight of it and it has got
            // well away from where it was last seen - a hunter searches round that spot first.
            let mut frozen = false;
            if c.sp == PSIT && self.in_cover(c.x, c.y) {
                let seen = danger.map(|(tx, ty, _, pid)| (tx, ty, pid)).or(wary.filter(|_| c.hunger > 30.0 && c.thirst > 25.0).map(|(wx, wy, _)| (wx, wy, None)));
                if let Some((tx, ty, pid)) = seen {
                    let p = pid.and_then(|id| self.get(id)).copied();
                    let close = p.map_or(dist(c.x, c.y, tx, ty), |p| dist(c.x, c.y, p.x, p.y));
                    let mut still = c;
                    still.state = State::Freezing;
                    let (freeze, hidden) = match p {
                        // a hunter merely about (no hunter singled out): as before
                        None => (c.state != State::Fleeing && close > 110.0, false),
                        Some(p) => {
                            let vis = p.vision() * self.vision_mult();
                            let after_me = p.target_id == Some(c.id) || p.committed_to == Some(c.id);
                            if after_me {
                                // on its trail: only once it has lost sight of it, well away from the spot
                                let lost = c.injury_speed() >= 0.35
                                    && close > 90.0
                                    && !self.can_see(&p, &still, vis * 1.3)
                                    && dist(c.x, c.y, p.last_seen_x, p.last_seen_y) > 140.0;
                                (lost, lost)
                            } else {
                                // about, not after it: freeze only where it can't be picked out
                                (c.state != State::Fleeing && !self.can_see(&p, &still, vis), false)
                            }
                        }
                    };
                    if freeze {
                        if hidden && c.state == State::Fleeing {
                            self.probe.psit_hid += 1;
                        }
                        frozen = true;
                        if c.state != State::Freezing {
                            c.sleep_t = 0.0;
                            c.rest_t = 0.0;
                        }
                        c.state = State::Freezing;
                        c.tx = c.x;
                        c.ty = c.y;
                        c.vx *= 0.2;
                        c.vy *= 0.2;
                        frac = 0.0;
                        decided = true;
                    }
                }
            }
            // One that would stand and fight has nothing to face while a wall hides the hunter: it hears or smells it
            // in there, and goes about its business
            if let Some(p) = danger.and_then(|d| d.3).and_then(|id| self.get(id)).copied() {
                if self.view_of(&c, &p) <= 0.0 && self.fight_or_flight(&c, Some(p.id), group) != Nerve::Flee {
                    danger = None;
                }
            }
            // out of its hunter's reach indoors it needn't run (indoors.rs)
            if !frozen && !decided && (danger.is_some() || wary.is_some()) && self.hold_out(&mut c, true, dt, &mut frac) {
                c.sleep_t = 0.0;
                c.rest_t = 0.0;
                decided = true;
            } else if let Some((tx, ty, _, pid)) = danger.filter(|_| !frozen) {
                // danger wakes sleepers and ends a rest (original L1786-1788)
                self.startled(&mut c);
                c.pause_t = 0.0;
                // Fight or flight: aggression, own size and fearsomeness against the threat's, herd size.
                let mut nerve = self.fight_or_flight(&c, pid, group);
                // Commitment: one already standing its ground holds while it can (it breaks only when
                // badly hurt or panicking); one already running keeps running for its flight time.
                if c.state == State::Defending && nerve == Nerve::Flee && c.health > max_h * 0.35 && c.panic < 70.0 {
                    nerve = Nerve::Stand;
                } else if c.state == State::Fleeing && c.flee_t > 1.0 && nerve != Nerve::Flee {
                    nerve = Nerve::Flee;
                }
                if !matches!(c.state, State::Fleeing | State::Defending | State::Mobbing) {
                    if let Some(g) = c.group {
                        self.alerts.push((g, tx, ty, pid));
                    }
                    if c.vocal_cd <= 0.0 && !self.holds_its_tongue(&c, pid) {
                        c.vocal_cd = 4.0;
                        if nerve == Nerve::Flee {
                            self.fx(Fx::Alarm, c.x, c.y, c.sp, 0.0, radius * 4.0);
                        } else {
                            let h = (ty - c.y).atan2(tx - c.x);
                            self.fx(Fx::Roar, c.x, c.y, c.sp, h, radius * 3.0);
                        }
                    }
                }
                let pred = pid.and_then(|id| self.get(id)).copied();
                // (a mother who would stand her ground goes for the hunter that is after her young)
                if nerve == Nerve::Stand && c.heed == Heed::Young && pred.map_or(false, |p| p.target_id == Some(c.heed_id)) {
                    nerve = Nerve::Mob;
                }
                let mut saved = None;
                match (nerve, pred) {
                    // bold animals charge a predator that is coming for them (or right on top of
                    // them); one that is retreating, resting or just passing is watched, not chased
                    (Nerve::Mob, Some(p))
                        if p.flee_t <= 0.0
                            && (matches!(p.state, State::Hunting | State::Stalking | State::Sneaking | State::LyingInWait | State::TrackingBlood)
                                || dist(c.x, c.y, p.x, p.y) < radius + p.radius() + 60.0) =>
                    {
                        // charge the predator and strike it
                        c.state = State::Mobbing;
                        c.tx = p.x;
                        c.ty = p.y;
                        frac = 0.9;
                        let dd = dist(c.x, c.y, p.x, p.y);
                        if dd < radius + p.radius() + 10.0 && !self.wall_between(c.x, c.y, p.x, p.y) && c.attack_cd <= 0.0 {
                            c.attack_cd = 1.5;
                            c.lunge_t = 0.35;
                            c.heading = (p.y - c.y).atan2(p.x - c.x);
                            let dmg = c.damage() * 0.3 * blow_share(c.mass(), p.mass());
                            self.stats.mobs += 1;
                            self.fx(Fx::Bite, p.x, p.y, c.sp, c.heading, p.radius());
                            self.hear(heard::HURT, p.x, p.y, p.sp);
                            if let Some(&pi) = self.index.get(&p.id) {
                                // mobbing drives a predator off; it doesn't kill it
                                let q = &mut self.creatures[pi];
                                let floor = q.max_health() * 0.3;
                                if q.health > floor {
                                    q.health = (q.health - dmg).max(floor);
                                }
                                q.hurt_t = 0.45;
                                q.chase_t += 4.0;
                                // it may turn on the animal that struck it and fight to the death
                                let turned = provoke(&mut self.rng, q, &c);
                                // a struck predator gives up this herd and backs off for a while,
                                // unless it is reckless and still strong
                                // (a raptor in a pack shrugs off more before it backs away)
                                let pack_raptor = pack_raptor(q.sp) && q.group.is_some();
                                if !turned && q.state != State::Vendetta && (q.stat(AGG) < if pack_raptor { 7.0 } else { 9.0 } || q.health < q.max_health() * if pack_raptor { 0.35 } else { 0.5 }) {
                                    if q.state != State::Fleeing {
                                        c.drove_off = c.drove_off.saturating_add(1);
                                        saved = q.target_id;
                                        if c.heed == Heed::Young && saved == Some(c.heed_id) {
                                            self.probe.cries.rescued += 1;
                                        }
                                        self.stories.drove(&c, q, saved);
                                    }
                                    q.flee_t = 6.0;
                                    q.state = State::Fleeing;
                                    q.fx = c.x;
                                    q.fy = c.y;
                                    q.target_id = None;
                                    q.committed_to = None;
                                }
                                let ev = injure(&mut self.rng, q, c.radius(), dmg, By::Mob(c.sp as u8));
                                // the wound may bleed, but not enough on its own to kill
                                q.bleed_t = q.bleed_t.min(((q.health - q.max_health() * 0.12) / 2.4).max(0.0));
                                // being driven off by prey teaches caution (sometimes too much)
                                let phobic = self.rng.chance(0.3) && add_loss(q, c.sp);
                                self.thank(saved, &c);
                                let qname = self.name_of(p.id, p.sp);
                                if turned {
                                    self.note_vendetta(p.id, p.sp, c.id, c.sp);
                                }
                                if let Some(ev) = ev {
                                    self.push_log(format!("{} {} while being mobbed", qname, ev), (230, 170, 120));
                                }
                                if phobic {
                                    self.push_log(format!("{} has become afraid of {}", qname, SPECIES[c.sp].name), (200, 160, 220));
                                }
                            }
                        }
                    }
                    (Nerve::Flee, _) => {
                        let was_fleeing = c.state == State::Fleeing;
                        c.state = State::Fleeing;
                        c.fx = tx;
                        c.fy = ty;
                        c.flee_t = 4.0;
                        let hole = self.bolt_hole(&mut c);
                        let (mut px, mut py) = hole.unwrap_or_else(|| self.flee_point(&c));
                        if hole.is_some() {
                            // (it runs for a doorway: indoors.rs)
                        } else if c.sp == PSIT {
                            // a flushed troop scatters: each bolts off at its own angle (up to 75 degrees
                            // either side of straight away), so a hunter can't follow them all
                            let k = ((c.id.wrapping_mul(2_654_435_761) >> 8) % 1000) as f32 / 1000.0 - 0.5;
                            let a = k * 2.6;
                            let (dx, dy) = (px - c.x, py - c.y);
                            px = c.x + dx * a.cos() - dy * a.sin();
                            py = c.y + dx * a.sin() + dy * a.cos();
                            // ...and then makes for the undergrowth, cutting aside when caught up with
                            (px, py) = self.psit_escape(&c, pred, tx, ty, px, py, !was_fleeing, dt);
                        } else if let Some(gi) = group {
                            // run with the herd, not alone (the cleverer, the more it keeps with the others:
                            // a lone runner is the easy catch)
                            (px, py) = self.herd_flight(&c, gi, px, py);
                        }
                        c.tx = px;
                        c.ty = py;
                        frac = 1.0;
                    }
                    _ => {
                        // Stand its ground: hold its place facing the nearest threat, and lunge at it
                        // whenever it comes within reach, striking at full strength - until it dies or
                        // goes out of sight.
                        c.state = State::Defending;
                        let threat = pred.filter(|p| p.alive);
                        let (fx, fy) = threat.map_or((tx, ty), |p| (p.x, p.y));
                        c.heading = (fy - c.y).atan2(fx - c.x);
                        c.tx = c.x;
                        c.ty = c.y;
                        // (Jon, 21 Dec 2026) now and then it gives a little ground: it backs away slowly,
                        // still facing the threat, for about 2 s in roughly one 7-second spell in three
                        // (each animal on its own clock). A lunge below overrides it.
                        let (bx, by) = (c.x - c.heading.cos() * 60.0, c.y - c.heading.sin() * 60.0);
                        if backing_off(c.id, self.time) && self.terrain.is_land(bx, by) {
                            c.tx = bx;
                            c.ty = by;
                            frac = BACK_AWAY_FRAC;
                        }
                        if let Some(p) = threat {
                            let dd = dist(c.x, c.y, p.x, p.y);
                            let lunge_reach = radius + p.radius() + 35.0 + radius * 0.8;
                            // it lunges at a predator that is attacking (in a rush within reach) or right
                            // on top of it - not at one merely watching or stalking
                            // (a hunter that has broken off and is backing away is let go)
                            // (only one coming for this animal itself, or right beside it - not a hunter
                            // chasing something else nearby)
                            let attacking = p.state != State::Fleeing
                                && ((matches!(p.state, State::Hunting | State::Duelling) && (p.target_id == Some(c.id) || p.committed_to == Some(c.id)))
                                    || (p.state == State::Vendetta && p.irate_at == Some(c.id))
                                    || dd < radius + p.radius() + 14.0);
                            if dd < lunge_reach && attacking && !self.wall_between(c.x, c.y, p.x, p.y) {
                                // the lunge: a short rush at it, and a blow when in contact
                                c.tx = p.x;
                                c.ty = p.y;
                                frac = 1.0;
                                // (one blow at a time lands on a predator - it can't be hit by the whole herd at
                                // once; armoured and giant defenders strike at full strength, others at 60%)
                                if dd < radius + p.radius() + 14.0 && c.attack_cd <= 0.0 && p.hurt_t <= 0.0 {
                                    c.attack_cd = 1.2;
                                    c.lunge_t = 0.35;
                                    let dodged = self.dodges(&p, &c);
                                    // (a Psittacosaurus' beak mostly snaps at air against a darting Velociraptor)
                                    let dmg = c.damage() * if defender { 0.55 } else { 0.4 } * if c.sp == PSIT && p.sp == VELO { 0.5 } else { 1.0 }
                                        // (a heavier hunter shrugs off more of the blow)
                                        * blow_share(c.mass(), p.mass());
                                    if !dodged {
                                        self.fx(Fx::Bite, p.x, p.y, c.sp, c.heading, p.radius());
                                        self.hear(heard::HURT, p.x, p.y, p.sp);
                                    }
                                    if let Some(&pi) = self.index.get(&p.id).filter(|_| !dodged) {
                                        let attacker_r = radius;
                                        let q = &mut self.creatures[pi];
                                        if defender {
                                            q.health -= dmg;
                                        } else if q.health > q.max_health() * 0.2 {
                                            // a cornered plant-eater drives a hunter off; it can't finish it
                                            q.health = (q.health - dmg).max(q.max_health() * 0.2);
                                        }
                                        q.hurt_t = 0.45;
                                        // badly knocked about, a hunter breaks off and backs away
                                        // (a Velociraptor won't be chased off its staple prey until it is badly hurt)
                                        let staple = c.sp == PSIT && q.sp == VELO;
                                        let knocked = if staple { q.health < q.max_health() * 0.2 } else { q.health < q.max_health() * 0.5 && q.stat(AGG) < 9.0 || q.health < q.max_health() * 0.3 };
                                        // (unless it turns on the animal that struck it, to fight to the death)
                                        let turned = q.health > 0.0 && provoke(&mut self.rng, q, &c);
                                        if !turned && !matches!(q.state, State::Duelling | State::Vendetta) && knocked {
                                            if q.state != State::Fleeing {
                                                c.drove_off = c.drove_off.saturating_add(1);
                                                saved = q.target_id;
                                                self.stories.drove(&c, q, saved);
                                            }
                                            q.flee_t = 6.0;
                                            q.state = State::Fleeing;
                                            q.fx = c.x;
                                            q.fy = c.y;
                                            q.target_id = None;
                                            q.committed_to = None;
                                        }
                                        let killed = q.health <= 0.0 && q.alive;
                                        let ev = if killed {
                                            q.alive = false;
                                            q.cause = "killed by its prey";
                                            None
                                        } else {
                                            injure(&mut self.rng, q, attacker_r, dmg, By::Defender(c.sp as u8))
                                        };
                                        // a smaller plant-eater's blows can't kill, and neither can the bleeding
                                        // they leave (it stops before 12% health, as for mobbing)
                                        if !defender && q.alive {
                                            let rate = 2.4 * (q.max_health() / 120.0).clamp(0.4, 1.0);
                                            q.bleed_t = q.bleed_t.min(((q.health - q.max_health() * 0.12) / rate).max(0.0));
                                        }
                                        let (qid, qsp) = (q.id, q.sp);
                                        self.thank(saved, &c);
                                        if turned {
                                            self.note_vendetta(qid, qsp, c.id, c.sp);
                                        }
                                        if let Some(ev) = ev {
                                            let msg = format!("{} {} fighting a {}", self.name_of(qid, qsp), ev, def.name);
                                            self.push_log(msg, (230, 170, 120));
                                        }
                                        if killed {
                                            // (it goes on its kill record like any hunter's kill)
                                            c.kills_by[qsp] = c.kills_by[qsp].saturating_add(1);
                                            self.history.on_kill(c.sp, qsp);
                                            self.stories.kill(&c, &self.creatures[pi]);
                                            let msg = format!("{} killed the {} that came for it", self.name_of(c.id, c.sp), SPECIES[qsp].name);
                                            self.push_log(msg, (235, 200, 120));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                decided = true;
            } else if c.flee_t > 0.0 && c.state == State::Fleeing && self.made_it(&mut c) && self.hold_out(&mut c, false, dt, &mut frac) {
                decided = true;
            } else if c.flee_t > 0.0 && c.state == State::Fleeing {
                if dist(c.x, c.y, c.tx, c.ty) < 60.0 || c.wander_t <= 0.0 {
                    let hole = self.bolt_hole(&mut c);
                    let (mut px, mut py) = hole.unwrap_or_else(|| self.flee_point(&c));
                    if let Some(gi) = group.filter(|_| hole.is_none()) {
                        (px, py) = self.herd_flight(&c, gi, px, py);
                    }
                    c.tx = px;
                    c.ty = py;
                    c.wander_t = 2.0;
                }
                frac = 1.0;
                decided = true;
            } else if let Some((wx, wy, _)) = wary.filter(|_| !frozen) {
                // (an animal already squaring up to an intruder sees that through rather than flicking
                // between confronting it and backing away)
                if !defender && c.heed != Heed::Young && !(c.state == State::Irate && c.irate >= 5.0) {
                    // (the others should know: wary.rs)
                    if c.state != State::Wary && c.vocal_cd <= 0.0 && !wary::off() {
                        c.vocal_cd = 8.0;
                        let at = self.sight_of(&c).and_then(|s| s.hunters.as_ref()).and_then(|h| h.iter().find(|h| dist(h.x, h.y, wx, wy) < 80.0)).map(|h| h.id);
                        if !self.holds_its_tongue(&c, at) {
                            self.fx(Fx::Alarm, c.x, c.y, c.sp, 0.0, radius * 2.5);
                        }
                    }
                    c.state = State::Wary;
                    c.fx = wx;
                    c.fy = wy;
                    let (px, py) = self.back_off_to(&mut c);
                    c.tx = px;
                    c.ty = py;
                    frac = 0.45;
                    decided = true;
                }
            }
        } else if !decided && c.flee_t > 0.0 && c.state == State::Fleeing {
            // a carnivore that lost a clash backs off
            let (px, py) = self.flee_point(&c);
            c.tx = px;
            c.ty = py;
            frac = 0.9;
            decided = true;
        }

        // ---------------- its hunter has only just gone from the door: it stays where it is a while (indoors.rs)
        if !decided && c.hide_t > 0.0 {
            decided = self.hold_out(&mut c, false, dt, &mut frac);
            if !decided {
                c.hide_t = 0.0;
            }
        }

        // ---------------- her young one is crying out (cries.rs)
        if !decided && c.heed == Heed::Young {
            decided = self.go_to_young(&mut c, &mut frac);
        }

        // ---------------- the player shot it from a tree: not there again (spy_tree.rs)
        if !decided && c.is_carn() {
            decided = self.keeps_clear(&mut c, &mut frac);
        }

        // ---------------- phobias: keep well away from a kind of dinosaur it has learned to fear
        if !decided && c.phobia != 0 {
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, vision * 0.6, &mut near);
            let feared = near
                .iter()
                .map(|&j| &self.creatures[j as usize])
                .filter(|o| o.alive && c.is_phobic(o.sp) && dist(c.x, c.y, o.x, o.y) < vision * 0.6 * self.noticed(&c, o) && self.view_of(&c, o) > 0.0)
                .min_by(|a, b| dist(c.x, c.y, a.x, a.y).partial_cmp(&dist(c.x, c.y, b.x, b.y)).unwrap())
                .map(|o| (o.x, o.y));
            if let Some((fx, fy)) = feared {
                c.state = State::Wary;
                c.fx = fx;
                c.fy = fy;
                c.target_id = None;
                c.committed_to = None;
                let (px, py) = self.back_off_to(&mut c);
                c.tx = px;
                c.ty = py;
                frac = 0.6;
                decided = true;
            }
        }

        // ---------------- the Poacher has thrown it a piece of meat (poach.rs)
        if !decided && c.heed == Heed::Bait {
            decided = self.to_bait(&mut c, dt, &mut frac);
        }

        // ---------------- the player has come too near a Triceratops or a Stegosaurus (spy.rs)
        if !decided && self.spy.is_some() {
            decided = self.warns_him_off(&mut c, dt, &mut frac);
        }

        // ---------------- personal space: tempers rise when crowded without reason
        let pt1 = crate::clock::Instant::lap();
        self.prof[3] += (pt1 - pt0).as_secs_f64();
        // (first its old enemy, then a look at the neighbours and a warning: grudge.rs, wary.rs)
        if decided {
            c.mind.drop_it();
            c.irate = (c.irate - dt * 0.3).max(0.0);
        } else {
            decided = self.after_its_foe(&mut c, dt, &mut frac) || self.minds_company(&mut c, dt, &mut frac) || self.personal_space(&mut c, i, dt, &mut frac);
        }

        // ---------------- sleep (sleep.rs)
        if !decided {
            decided = self.sleep_or_watch(&mut c, dt, &mut frac, group);
        }

        // ---------------- a body near by: meat for the taking (carrion.rs)
        if !decided {
            decided = self.scavenge(&mut c, dt, &mut frac);
        }

        // ---------------- in out of the rain (indoors.rs)
        if !decided {
            decided = self.out_of_the_rain(&mut c, dt, &mut frac, group);
        }

        // ---------------- nest guarding
        if !decided {
            if let Some(nid) = c.nest {
                if let Some(n) = self.nests.iter().find(|n| n.id == nid).copied() {
                    if c.thirst > 25.0 && c.hunger > 25.0 {
                        c.state = State::GuardingNest;
                        let d = dist(c.x, c.y, n.x, n.y);
                        if d > 60.0 {
                            c.tx = n.x;
                            c.ty = n.y;
                            frac = 0.35;
                        }
                        decided = true;
                    }
                } else {
                    c.nest = None;
                }
            }
        }

        // ---------------- (The Poacher's Tale) back to her glowing egg now and then (poach.rs)
        if !decided && c.is_carn() && self.spy.is_some() {
            decided = self.back_to_egg(&mut c, &mut frac);
        }

        // ---------------- drinking
        // Food or water: whichever it has set off for, it sees through - one eating (or on its way to a
        // meal) finishes unless it is really parched, one heading for water gets there unless it is
        // starving - so a hungry, thirsty animal doesn't dither between the two.
        let eating = matches!(c.state, State::Feeding | State::Grazing | State::Fishing | State::RaidingNest) && c.hunger < 92.0;
        let heading_to_water = c.state == State::SeekingWater && c.thirst < 85.0 && c.hunger > 12.0;
        let want_water = c.thirst < 35.0 || (c.thirst < 55.0 && c.hunger > 40.0) || (c.state == State::Drinking && c.thirst < 98.0) || heading_to_water;
        if !decided && want_water && !(eating && c.thirst > 18.0) {
            let in_water = self.drinkable_at(c.x, c.y);
            let mut near = if in_water { None } else { self.water_for(&c) };
            // (on its way to water it keeps to the place it chose unless another is clearly nearer: two at much the same distance, by
            // different doors, could hold it dithering between them until it died of thirst)
            if let Some(n) = near.filter(|_| c.state == State::SeekingWater) {
                let d = dist(c.x, c.y, c.tx, c.ty);
                if n.2 > 45.0 && n.2 > d * 0.75 && (n.0, n.1) != (c.tx, c.ty) && self.drinkable_at(c.tx, c.ty) && !shuns(&c, c.tx, c.ty) {
                    near = Some((c.tx, c.ty, d));
                }
            }
            if in_water || near.map_or(false, |n| n.2 < 45.0) {
                if c.state != State::Drinking {
                    if self.pools.iter().any(|p| p.wet() && dist(p.x, p.y, c.x, c.y) < p.radius() + 50.0) {
                        self.probe.pool_drinks += 1;
                    }
                    let (cx, cy) = (c.x, c.y);
                    remember(&mut c, cx, cy, 1); // a watering place worth remembering
                }
                c.state = State::Drinking;
                let gulp = 14.0 * dt * familiarity(&c, c.x, c.y, 1);
                c.thirst = (c.thirst + gulp).min(100.0);
                self.stats.water_drunk += gulp;
                decided = true;
            } else if let Some((wx, wy, wd)) = near {
                c.state = State::SeekingWater;
                c.tx = wx;
                c.ty = wy;
                frac = if c.thirst < 20.0 { 0.8 } else { 0.55 };
                // Look before going down to the water: a thinking plant- or egg-eater (Intelligence 4+, or
                // any that remembers danger there) stops for a moment 90-240 short of it. While it stands it
                // looks round every step and minds hunters from as far off as an idle animal does, not the
                // shorter distance of one intent on its drink. Not when it is parched.
                if !c.is_carn() && c.thirst > 12.0 && c.pause_cd <= 0.0 && (90.0..240.0).contains(&wd) {
                    let feared = in_danger(&c, wx, wy);
                    if feared || c.stat(INT) >= 4.0 {
                        c.pause_t = (0.8 + 0.1 * c.stat(INT) + if feared { 0.8 } else { 0.0 }) * (1.0 - 0.4 * c.lean(NRV));
                        c.pause_cd = 40.0;
                        self.probe.pauses += 1;
                    }
                }
                if c.pause_t > 0.0 {
                    frac = 0.0;
                }
                decided = true;
            }
        }

        // ---------------- food
        if !decided {
            match def.diet {
                Diet::Herb => {
                    // (wave 3) a Pachycephalosaurus snaps up an insect or lizard that bursts out near it
                    // when it is getting hungry, and works a small-game colony when no plants are in reach
                    if eats_small_game(c.sp) && c.hunger < 70.0 && self.runner_near(&c, c.vision() * 0.5) {
                        decided = self.small_game_hunt(&mut c, dt, &mut frac);
                    }
                    if !decided && (c.hunger < 70.0 || (c.state == State::Grazing && c.hunger < 97.0)) {
                        decided = self.herb_forage(&mut c, dt, &mut frac);
                    }
                    if !decided && eats_small_game(c.sp) && c.growth() >= 0.5 && (c.hunger < 60.0 || (c.state == State::HuntingSmallGame && c.hunger < 80.0)) {
                        decided = self.small_game_hunt(&mut c, dt, &mut frac);
                    }
                }
                Diet::Omni => {
                    let peckish = self.peckish(&c);
                    if c.hunger < peckish || (matches!(c.state, State::Grazing | State::RaidingNest | State::Feeding | State::Stalking) && c.hunger < 97.0) {
                        decided = self.omni_forage(&mut c, dt, &mut frac);
                    }
                    // a Troodon only turns hunter when it is desperate (or already has a kill in hand)
                    if !decided && c.sp == TROO && (c.hunger < 25.0 || c.state == State::Feeding || c.committed_to.is_some()) {
                        decided = self.carn_hunt(&mut c, dt, &mut frac, group);
                    }
                }
                Diet::Carn => {
                    let peckish = self.peckish(&c);
                    // Baryonyx fish first unless prey is right there (original L2043: preyDist > 190)
                    // (a hungry one goes for a small animal it can see rather than fish)
                    let ambush_range = if c.hunger < 50.0 { vision * 0.7 } else { 190.0 };
                    // (The Spy's Tale) a spiteful one that lost him follows his tracks: spite.rs
                    let tracks = self.tracks_him(&c);
                    if tracks {
                        decided = self.on_his_track(&mut c, &mut frac);
                    }
                    if !tracks && c.sp == BARY && (c.hunger < 75.0 || (c.state == State::Fishing && c.hunger < 97.0)) && !self.prey_within(&c, ambush_range) {
                        decided = self.bary_fish(&mut c, dt, &mut frac);
                    }
                    // (wave 2) Deinosuchus fishes (and scavenges at the water) only when nothing comes to drink
                    // and it is getting hungry
                    if !tracks && c.sp == DSUC && (c.hunger < 35.0 || (c.state == State::Fishing && c.hunger < 70.0)) && !self.prey_within(&c, vision * 0.6) {
                        decided = self.bary_fish(&mut c, dt, &mut frac);
                    }
                    // an exhausted hunter that isn't starving and hasn't drawn blood sleeps before a new hunt
                    // (one already asleep sleeps on until its sleep is over)
                    // a tight-knit pack hunts as one: when the pack goes after a quarry, every grown member
                    // that isn't full or spent joins in (and wakes for it, unless very tired)
                    let pack_call = close_pack(c.sp) && c.growth() > 0.5 && c.hunger < 95.0 && c.fatigue < 75.0 && group.map_or(false, |gi| self.groups[gi].hunt_target.is_some() && !self.out_of_call(&c, gi));
                    // (once it has lain down for that it stays down until it has its breath back: one mark both
                    // ways had it get up and lie down again many times a second)
                    let spent = c.fatigue > if c.state == State::Resting && c.rest_t > 0.0 { 60.0 } else { 88.0 };
                    let worn_out = spent && c.hunger > 30.0 && c.committed_to.is_none() && c.state != State::Feeding;
                    // a starving hunter (under 12) that hasn't drawn blood breaks off the chase and
                    // forages for small game and scraps below, rather than chasing herds until it drops
                    // (half of all T. rex deaths were starvation in the middle of a hunt)
                    // (and having given up, it keeps foraging until it is back over 22, rather than
                    // flicking between the chase and its scraps as its hunger crosses 12 each way)
                    let gives_up = (c.hunger < 12.0 || (c.state == State::SnappingInsects && c.hunger < 22.0)) && c.committed_to.is_none() && c.state != State::Feeding;
                    // one that is hurt lies up until it has healed rather than hunt (it still eats from a carcass)
                    let mending = self.mending(&c);
                    if mending && c.committed_to.is_none() {
                        c.hunt_rest = c.hunt_rest.max(1.0);
                        c.target_id = None;
                    }
                    if !decided && !worn_out && !gives_up && (pack_call || self.under_tree(c.id) || c.heed == Heed::Meal || c.hunger < peckish || (c.state == State::Feeding && c.hunger < 98.0) || c.committed_to.is_some() || c.state == State::TrackingBlood || (c.target_id.is_some() && matches!(c.state, State::Stalking | State::Sneaking | State::LyingInWait | State::Hunting | State::Searching | State::Besieging))) {
                        decided = self.carn_hunt(&mut c, dt, &mut frac, group);
                        // (what was near is no prey for it after all: it goes on with its fishing, rather than
                        // turn back to the river each time an animal comes just within reach)
                        if !decided && !tracks && c.sp == BARY && (c.hunger < 75.0 || (c.state == State::Fishing && c.hunger < 97.0)) {
                            decided = self.bary_fish(&mut c, dt, &mut frac);
                        }
                    }
                    // an adult hunter that can't find a meal gets by on lizards, small game and scraps:
                    // enough to keep it alive (up to 40), never enough to breed on, so when prey crashes
                    // hunters dwindle through age and failed breeding instead of all starving at once
                    // (once it has started it keeps at it up to 39, its cap being 40: starting and
                    // stopping at the same mark had it flick in and out of this every step, since one
                    // mouthful took it over the mark and a moment's hunger brought it back under)
                    // (wave 1) a small-game hunter (Velociraptor) with no proper prey about works the
                    // lizard burrows and leaf litter instead - real animals it must catch, which run out
                    // where they are hunted hard
                    if !decided && eats_small_game(c.sp) && c.growth() >= 0.5 && (c.hunger < 55.0 || (c.state == State::HuntingSmallGame && c.hunger < 80.0)) {
                        decided = self.small_game_hunt(&mut c, dt, &mut frac);
                    }
                    let snapping = c.state == State::SnappingInsects;
                    // (not Velociraptor since wave 1: it lives on the real small game above instead)
                    if !decided && !eats_small_game(c.sp) && c.growth() >= 0.72 && (c.hunger < 30.0 || (snapping && c.hunger < 39.0)) {
                        c.state = State::SnappingInsects;
                        let gain = HUNGER_MULT * def.hunger_burn * c.calorie_mult() * SUBSIST_GAIN * dt;
                        c.hunger = (c.hunger + gain).min(40.0);
                        self.stats.food_eaten += gain;
                        if c.wander_t <= 0.0 || dist(c.x, c.y, c.tx, c.ty) < 30.0 {
                            let (x, y) = self.point_round(&c, 300.0);
                            c.tx = x;
                            c.ty = y;
                            c.wander_t = 14.0;
                        }
                        frac = 0.35;
                        decided = true;
                    }
                    // young carnivores snap up insects and lizards (original L2143-2146)
                    // (likewise for the young: start below 55, keep at it up to 72)
                    if !decided && c.growth() < 0.72 && (c.hunger < 55.0 || (snapping && c.hunger < 72.0)) {
                        c.state = State::SnappingInsects;
                        let gain = 4.0 * dt;
                        c.hunger = (c.hunger + gain).min(100.0);
                        self.stats.food_eaten += gain;
                        if c.wander_t <= 0.0 || dist(c.x, c.y, c.tx, c.ty) < 30.0 {
                            let (x, y) = self.point_round(&c, 150.0);
                            c.tx = x;
                            c.ty = y;
                            c.wander_t = 9.0;
                        }
                        frac = 0.3;
                        decided = true;
                    }
                }
            }
        }

        let pt2 = crate::clock::Instant::lap();
        self.prof[4] += (pt2 - pt1).as_secs_f64();
        // ---------------- breeding: calls, courtship dance, clutch
        let wooing = matches!(c.state, State::SeekingMate | State::Courting);
        // (each animal's 2-second mark falls at its own moment)
        let phase = (c.id % 97) as f32 * 0.0206;
        let recheck = ((self.time + phase) / 2.0).floor() != ((self.time - dt + phase) / 2.0).floor();
        if !decided
            && c.male
            && c.is_adult()
            && c.age <= def.breed_max_s()
            && c.breed_cd <= 0.0
            && self.breeding_season_ok(c.sp)
            // (a male already after a mate keeps at it a little past the marks that started him, and
            // re-makes the crowding and food check every 2 s rather than every step: re-made every
            // step, as the animals round him moved and his hunger dipped, he flicked between courting
            // and his herd many times a second)
            // (a solitary suitor may have days to walk to the only female about: once on his way he puts up
            // with more hunger and thirst before he gives up)
            && c.hunger > if !wooing { 55.0 } else if def.solitary { 38.0 } else { 50.0 }
            && c.thirst > if !wooing { 50.0 } else if def.solitary { 35.0 } else { 45.0 }
            && c.health > max_h * 0.6
            // (a T. rex has judged his own home range before he set out: on the long walk he doesn't judge it over
            // again by how hungry he has grown or by the ground he happens to be crossing)
            && if wooing { !recheck || c.sp == TREX || self.breeding_room(&c) } else { recheck && self.breeding_room(&c) }
        {
            let mut best: Option<(usize, f32, f32)> = None;
            for &j in &self.of_kind[c.sp] {
                let (j, f) = (j as usize, &self.creatures[j as usize]);
                if !f.alive || f.sp != c.sp || f.male || !f.is_adult() || f.age > def.breed_max_s() || f.breed_cd > 0.0 || f.nest.is_some() || f.hunger < if !(wooing && c.target_id == Some(f.id)) { 52.0 } else if def.solitary { 36.0 } else { 45.0 } {
                    continue;
                }
                // (a T. rex female answers only while her own home range has room for young; once he has set out for her,
                // she has said yes)
                if c.sp == TREX && !(wooing && c.target_id == Some(f.id)) && !self.breeding_room(f) {
                    continue;
                }
                let d = dist(c.x, c.y, f.x, f.y);
                // (an earlier mate is worth going up to twice as far for, his mother or a rival are last choices)
                let taste = d * match c.tie_to(f.id) {
                    Some(b) if b.tie == Tie::Mate => 1.0 - 0.5 * b.s / bonds::TIE_MAX,
                    Some(b) if matches!(b.tie, Tie::Mother | Tie::Rival | Tie::Better) => 3.0,
                    _ if f.mother_id() == Some(c.id) => 3.0,
                    _ => 1.0,
                };
                if d < def.mating_call_range && best.map_or(true, |b| taste < b.2) {
                    best = Some((j, d, taste));
                }
            }
            if best.is_none() {
                self.stats.no_mate[c.sp] += 1;
            }
            if let Some((j, d, _)) = best {
                let f = self.creatures[j];
                c.target_id = Some(f.id);
                self.stats.mate_seek[c.sp] += 1;
                if d < radius + f.radius() + 30.0 {
                    self.stats.courting[c.sp] += 1;
                    // courtship: circle her for a few seconds, then mate
                    c.state = State::Courting;
                    c.court_t += dt;
                    self.creatures[j].courted_t = 1.0;
                    let a = c.court_t * 1.6;
                    c.tx = f.x + a.cos() * (radius + f.radius() + 12.0);
                    c.ty = f.y + a.sin() * (radius + f.radius() + 12.0);
                    frac = 0.3;
                    if c.court_t > 4.0 {
                        c.court_t = 0.0;
                        let nid = self.next_id;
                        self.next_id += 1;
                        // original egg laying (L1916-1931): incubation 36 + 0.9 x radius (stretched with
                        // life); no extra egg or shorter cooldowns for a scarce species (no minimums)
                        // Dryosaurus, Parasaurolophus and Troodon lay bigger clutches when the island can feed the
                        // young: each extra egg (up to clutch_extra) comes with a chance that rises from none
                        // while plant food is only just enough for every grazer to breed on (CLUTCH_PLENTY)
                        // to certain when there is twice that. Fixed
                        // extra eggs let the herds outgrow the meadows and starve the Psittacosaurus out.
                        let mut eggs = def.clutch_size;
                        // (wave 1: the food of the mother's own home range, not the island's)
                        let plenty = ((self.local_food_per_mouth(c.x, c.y, HOME_RANGE_HERB) - CLUTCH_PLENTY) / CLUTCH_PLENTY).clamp(0.0, 1.0);
                        for _ in 0..clutch_extra(c.sp) {
                            if self.rng.chance(plenty) {
                                eggs += 1;
                            }
                        }
                        let incubation = (36.0 + 0.9 * def.base_radius) * LIFE_SCALE;
                        let gen = c.generation.max(f.generation) + 1;
                        self.stats.clutches[c.sp] += 1;
                        temper::tally(&mut self.probe.temper, &c, |t| t.clutches += 1);
                        temper::tally(&mut self.probe.temper, &f, |t| t.clutches += 1);
                        self.nests.push(Nest {
                            id: nid,
                            sp: c.sp,
                            x: f.x,
                            y: f.y,
                            eggs,
                            timer: incubation,
                            mother: f.id,
                            father_group: c.group,
                            m_stats: f.stats,
                            f_stats: c.stats,
                            m_temper: f.temper,
                            f_temper: c.temper,
                            m_look: f.look,
                            f_look: c.look,
                            generation: gen,
                        });
                        self.creatures[j].nest = Some(nid);
                        self.stories.clutch(nid, &c, &f, eggs, self.count(c.sp));
                        lives::clutch(self.time, nid, &c, &f, eggs);
                        learn(&mut c, f.id, f.sp, Tie::Mate, bonds::TIE_CLUTCH);
                        learn(&mut self.creatures[j], c.id, c.sp, Tie::Mate, bonds::TIE_CLUTCH);
                        // (Baryonyx rest longer between clutches, at the person's request)
                        let slow = breed_cd_mult(c.sp);
                        self.creatures[j].breed_cd = slow * MOTHER_COOLDOWN;
                        c.breed_cd = slow * FATHER_COOLDOWN;
                        c.target_id = None;
                        self.fx_as(Fx::Hearts, f.x, f.y, c.sp, 0.0, 30.0, Some(heard::COURTING));
                        self.push_log(format!("{} pair laid a clutch of {}", def.name, eggs), (240, 200, 150));
                    }
                } else {
                    // a wandering female hears his calls and comes to meet him halfway
                    if d > 400.0 && self.creatures[j].state == State::Wandering && self.rng.chance(0.5 * dt) {
                        let fm = &mut self.creatures[j];
                        fm.tx = (fm.x + c.x) * 0.5;
                        fm.ty = (fm.y + c.y) * 0.5;
                        fm.wander_t = 20.0;
                    }
                    c.state = State::SeekingMate;
                    c.court_t = 0.0;
                    c.tx = f.x;
                    c.ty = f.y;
                    frac = 0.7;
                    if c.vocal_cd <= 0.0 {
                        c.vocal_cd = 9.0;
                        if !self.holds_its_tongue(&c, None) {
                            self.fx(Fx::Call, c.x, c.y, c.sp, 0.0, 260.0);
                        }
                    }
                }
                decided = true;
            }
        }

        // ---------------- a solitary female ready to breed answers a far-off suitor's calls and goes to meet him
        // (herd and pack kinds find their mates in the group)
        let answering = c.state == State::SeekingMate;
        if !decided
            && !c.male
            && def.solitary
            && c.is_adult()
            && c.age <= def.breed_max_s()
            && c.breed_cd <= 0.0
            && c.nest.is_none()
            && c.state != State::Sleeping
            && c.hunger > if answering { 40.0 } else { 52.0 }
            && c.thirst > if answering { 38.0 } else { 50.0 }
            && c.health > max_h * 0.6
            && self.breeding_season_ok(c.sp)
        {
            let suitor = self.of_kind[c.sp]
                .iter()
                .map(|&j| &self.creatures[j as usize])
                .filter(|m| m.alive && m.male && m.sp == c.sp && m.state == State::SeekingMate && m.target_id == Some(c.id))
                .map(|m| (dist(c.x, c.y, m.x, m.y), m.x, m.y))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, x, y)) = suitor.filter(|s| s.0 > 150.0) {
                c.state = State::SeekingMate;
                c.tx = x;
                c.ty = y;
                frac = 0.7;
                decided = true;
            }
        }

        // ---------------- T. rex herd scent tracking (original: hunger < 72, range 5600), alone
        // (a worn-out rex sleeps first and picks up the scent afterwards)
        // (in the breeding season a fed adult looks for a mate before going after another herd)
        let track_below = if c.is_adult() && c.breed_cd <= 0.0 && self.breeding_season_ok(c.sp) { 55.0 } else { 72.0 };
        // (a sleeping rex finishes its sleep, and only sets off once well below the sleep threshold, so it
        // doesn't wake, take a step and doze off again)
        let rested = c.sleep_t <= 0.0 && c.rest_t <= 0.0 && !matches!(c.state, State::Sleeping | State::Resting) && c.fatigue < 66.0;
        if !decided && c.sp == TREX && c.hunger < track_below && (rested || c.hunger < 25.0) {
            let range = 5600.0 * (0.7 + 0.06 * c.stat(ALE));
            let rexes: Vec<(f32, f32)> = self.of_kind[TREX].iter().map(|&j| &self.creatures[j as usize]).filter(|o| o.alive && o.id != c.id).map(|o| (o.x, o.y)).collect();
            let mut best: Option<(f32, f32, f32)> = None;
            for g in &self.groups {
                if SPECIES[g.sp].diet == Diet::Carn {
                    continue;
                }
                let d = dist(c.x, c.y, g.cx, g.cy);
                // leave herds that another rex is already working
                let claimed = rexes.iter().any(|r| dist(r.0, r.1, g.cx, g.cy) < d.min(1500.0));
                if d < range && !claimed && best.map_or(true, |b| d < b.2) {
                    best = Some((g.cx, g.cy, d));
                }
            }
            if let Some((x, y, _)) = best {
                c.state = State::TrackingHerd;
                c.tx = x;
                c.ty = y;
                frac = 0.55;
                decided = true;
            }
        }

        // ---------------- rest (original fatigue cycle, L2326-2337; sleep is in sleep.rs since 22 Dec 2026)
        if !decided {
            // a hunter in the middle of a hunt (or one that has drawn blood) does not drop off to sleep:
            // adrenaline keeps it going, exhausted or not, until it kills or gives up
            // (only while the prey it marked is still alive and near; a stale mark is forgotten,
            // otherwise a full, idle hunter would never sleep again)
            let marked = c.committed_to.or(c.target_id).and_then(|id| self.get(id)).map_or(false, |p| p.alive && dist(c.x, c.y, p.x, p.y) < vision * 3.0);
            let hunting = marked && c.fatigue < 98.0;
            if !hunting {
                c.committed_to = None;
                c.target_id = None;
            }
            if hunting {
                c.sleep_t = 0.0;
                c.rest_t = 0.0;
            } else if c.rest_t <= 0.0 && c.fatigue > 85.0 && c.fatigue < 97.0 && group.map_or(false, |gi| dist(c.x, c.y, self.groups[gi].cx, self.groups[gi].cy) > self.leash(gi)) {
                // a herd or pack member doesn't bed down on its own, away from the rest: tired as it is,
                // it makes its way back to the group first (unless it can barely stand)
                let gi = group.unwrap();
                c.state = State::Migrating;
                c.tx = self.groups[gi].cx + c.slot_x * 0.5;
                c.ty = self.groups[gi].cy + c.slot_y * 0.5;
                frac = 0.45;
                decided = true;
            } else if c.rest_t > 0.0 || c.fatigue > 85.0 || (c.fatigue > 46.0 && self.rng.chance(0.03 * dt)) || self.mending(&c) {
                if c.rest_t <= 0.0 {
                    // (worn out, it rests until it has its breath back)
                    c.rest_t = self.rng.range(8.0, 18.0) * if c.fatigue > 85.0 { 1.6 } else { 1.0 };
                }
                c.rest_t -= dt;
                // a resting Baryonyx lies in ambush in the water (original L2335)
                let in_water = self.terrain.water_at(c.x, c.y) != Water::None;
                c.state = if aquatic(c.sp) && in_water { State::LyingInWait } else { State::Resting };
                c.tx = c.x;
                c.ty = c.y;
                decided = true;
            }
        }

        // ---------------- Baryonyx keep to the rivers
        // (wave 2: Deinosuchus too, at any hunger: it lives in the water)
        if !decided && aquatic(c.sp) && self.terrain.water_at(c.x, c.y) == Water::None && (c.hunger < 85.0 || c.sp == DSUC) {
            // (it may roam the banks; only straying well away sends it back, so it doesn't step off the
            // water's edge and straight back again)
            let stray = if c.state == State::Foraging { 0.0 } else { 220.0 };
            if let Some((wx, wy, _)) = self.nearest_water(c.x, c.y, true).filter(|w| w.2 > stray) {
                c.state = State::Foraging;
                c.tx = wx;
                c.ty = wy;
                frac = 0.45;
                decided = true;
            }
        }

        // ---------------- off to look at something (temper.rs)
        if c.lure != Lure::None {
            if decided {
                // (more pressing business: fed, thirsty, tired or threatened, it lets it go)
                c.lure = Lure::None;
            } else {
                decided = self.follow_lure(&mut c, &mut frac);
            }
        }

        // ---------------- herd life, resting, wandering
        if !decided {
            if let Some(gi) = group {
                let (gtx, gty, gstate) = {
                    let g = &self.groups[gi];
                    (g.tx, g.ty, g.state)
                };
                // (a tight-knit raptor pack keeps much closer together)
                let tight = close_pack(c.sp);
                if tight {
                    let lim = if c.sp == VELO { 55.0 } else { 70.0 };
                    c.slot_x = c.slot_x.clamp(-lim, lim);
                    c.slot_y = c.slot_y.clamp(-lim, lim);
                }
                // (in a drift or troop the young keep to the middle: their places are drawn in towards the
                // centre - a hatchling's to 35% of the usual distance, growing out to the full spread)
                let inner = if small_herd(c.sp) { 0.35 + 0.65 * c.growth().min(1.0) } else { 1.0 };
                let (mut tx, mut ty) = (gtx + c.slot_x * inner, gty + c.slot_y * inner);
                // (a youngster keeps by its own mother rather than by the middle of the herd; raptor packs are close enough already)
                let mum = self.mother_near(&c).filter(|m| !tight && dist(m.0, m.1, self.groups[gi].cx, self.groups[gi].cy) < self.leash(gi) * 1.5);
                if let Some((mx, my, _)) = mum {
                    // (on the move it makes for just ahead of her, or it would keep overshooting and turning back)
                    let k = 0.35;
                    let (vx, vy) = c.mother_id().and_then(|id| self.get(id)).map_or((0.0, 0.0), |m| (m.vx, m.vy));
                    tx = mx + c.slot_x * k + vx * 1.5;
                    ty = my + c.slot_y * k + vy * 1.5;
                }
                let d = dist(c.x, c.y, tx, ty);
                c.tx = tx;
                c.ty = ty;
                // a drift or troop member cut off on its own (no group-mate within 150, outside the leash)
                // makes for the nearest group-mate rather than for the group's centre - which after a
                // scatter may be empty ground, or where the hunter is - calling as it goes, so the
                // scattered troop gathers up again one by one
                // (a member past the leash counts as straggling until it is back within 60% of it: one rule
                // both ways had members on the edge swing between their place and the group's body, or a
                // group-mate, many times a second)
                let off_c = dist(c.x, c.y, self.groups[gi].cx, self.groups[gi].cy);
                let leash_c = self.leash(gi);
                c.straggling = if c.straggling { off_c > leash_c * 0.6 } else { off_c > leash_c };
                if !c.straggling {
                    c.with_mate = false;
                }
                let lone = if small_herd(c.sp) && self.groups[gi].count >= 2 && c.straggling {
                    let m = self.nearest_mate(&c, 900.0);
                    if let Some(m) = m {
                        if m.2 < 80.0 {
                            c.with_mate = true;
                        } else if m.2 > 250.0 {
                            c.with_mate = false;
                        }
                    }
                    m.filter(|m| !c.with_mate && m.2 > 80.0)
                } else {
                    None
                };
                if lone.is_some() && c.vocal_cd <= 0.0 && self.rng.chance(0.2 * dt) {
                    c.vocal_cd = 6.0;
                    if !self.holds_its_tongue(&c, None) {
                        self.fx(Fx::Call, c.x, c.y, c.sp, 0.0, c.radius() * 3.0);
                    }
                }
                match gstate {
                    GroupState::Migrating => {
                        c.state = State::Migrating;
                        // The group travels as one: a straggler heads for the body of the group rather than
                        // straight for the destination, and hurries; one out in front eases off and lets the
                        // rest close up.
                        let (gcx, gcy) = (self.groups[gi].cx, self.groups[gi].cy);
                        let (gx, gy) = (gtx - gcx, gty - gcy);
                        let gl = (gx * gx + gy * gy).sqrt().max(1.0);
                        let (ux, uy) = (gx / gl, gy / gl);
                        let off = dist(c.x, c.y, gcx, gcy);
                        let leash = self.leash(gi);
                        if let Some((mx, my, _)) = lone {
                            c.tx = mx;
                            c.ty = my;
                            frac = 0.62;
                        } else if c.straggling && (d > 200.0 || off > leash) {
                            c.tx = gcx + ux * gl.min(120.0) + c.slot_x * 0.5;
                            c.ty = gcy + uy * gl.min(120.0) + c.slot_y * 0.5;
                            frac = if tight { 0.75 } else { 0.62 };
                        } else {
                            // (a tight-knit raptor pack closes up faster still)
                            frac = if tight {
                                if d > 150.0 { 0.72 } else if d > 70.0 { 0.5 } else { 0.38 }
                            } else if d > 200.0 {
                                0.5
                            } else if d > 90.0 {
                                0.42
                            } else {
                                0.35
                            };
                            let ahead = (c.x - gcx) * ux + (c.y - gcy) * uy;
                            if ahead > leash * 0.55 && gl > 200.0 {
                                frac = 0.22;
                            }
                            // a drift or troop waits for its stragglers: while its rearmost member (a
                            // youngster, a limping or a tired one) trails more than the leash behind,
                            // everyone ahead of the centre eases its pace (to 0.3)
                            if small_herd(c.sp) && ahead > 0.0 && self.herd_lag.get(&self.groups[gi].id).map_or(false, |&lag| lag > leash) {
                                frac = frac.min(0.3);
                            }
                        }
                    }
                    GroupState::CalmGrazing => {
                        // while the herd is on alert, some members stand sentry (original L2348-2350)
                        // (or some of it has heard a cry: only the nervous ones look up, and they close in on the rest)
                        let uneasy = c.unease > cries::LOOKS_UP;
                        let alert = self.groups[gi].alarm_t > 0.0 || uneasy;
                        let tight = tight || uneasy;
                        // (a quarter of the herd stands sentry at a time, taking turns every 5 s - the
                        // sentries were picked by a fresh roll every step, which had each member flick
                        // between watching and grazing many times a second)
                        let turn = ((c.id as u64).wrapping_mul(2_654_435_761) >> 9).wrapping_add((self.time / 5.0) as u64);
                        if let Some((mx, my, _)) = lone {
                            c.state = State::CalmGrazing;
                            c.tx = mx;
                            c.ty = my;
                            frac = 0.5;
                        } else if alert && turn % 4 == 0 {
                            c.state = State::Sentry;
                            frac = 0.0;
                        } else {
                            c.state = State::CalmGrazing;
                            // (closer together than before: drifts back sooner and grazes a tighter patch)
                            frac = if tight && d > 100.0 { 0.55 } else if d > 160.0 { 0.45 } else if d > 60.0 { 0.22 } else { 0.0 };
                            if frac == 0.0 && c.wander_t <= 0.0 {
                                // (a tight-knit raptor pack keeps much closer together)
                                let lim = match c.sp {
                                    VELO => 55.0,
                                    DEINO => 70.0,
                                    _ => 110.0,
                                };
                                // (a sociable animal keeps nearer the middle, a loner nearer the edge)
                                let lim = lim * (1.0 - 0.35 * c.lean(SOC));
                                c.slot_x = (c.slot_x + self.rng.range(-35.0, 35.0)).clamp(-lim, lim);
                                c.slot_y = (c.slot_y + self.rng.range(-35.0, 35.0)).clamp(-lim, lim);
                                // (companions drift towards each other's place in the herd)
                                if let Some(o) = c.companion().and_then(|id| self.get(id)).filter(|o| o.group == c.group) {
                                    c.slot_x += (o.slot_x - c.slot_x) * 0.4;
                                    c.slot_y += (o.slot_y - c.slot_y) * 0.4;
                                }
                                c.wander_t = self.rng.range(6.0, 14.0);
                                self.find_lure(&mut c);
                            }
                            if def.diet == Diet::Herb && c.hunger < 95.0 {
                                self.nibble(&mut c, dt);
                            }
                        }
                    }
                }
                // Hiding in the herd: with a hunter in view, a clever member slips round to the far side of
                // the group, putting the others between itself and the hunter, so it is neither the first
                // the hunter notices nor the nearest to pick off (Intelligence 3 or less: stays put; 6:
                // half way; 9 and over: all the way).
                let k = ((c.stat(INT) - 3.0) / 6.0).clamp(0.0, 1.0);
                if k > 0.0 && self.groups[gi].count >= 3 && matches!(c.state, State::Migrating | State::CalmGrazing | State::Sentry) {
                    let hunters = self.seen_predators(&c, c.vision());
                    if let Some(h) = hunters.iter().min_by(|a, b| dist(c.x, c.y, a.x, a.y).partial_cmp(&dist(c.x, c.y, b.x, b.y)).unwrap()) {
                        let (gcx, gcy) = (self.groups[gi].cx, self.groups[gi].cy);
                        let (ax, ay) = (gcx - h.x, gcy - h.y);
                        let al = (ax * ax + ay * ay).sqrt().max(1.0);
                        let shelter = (gcx + ax / al * 70.0, gcy + ay / al * 70.0);
                        if self.terrain.is_land(shelter.0, shelter.1) {
                            c.tx += (shelter.0 - c.tx) * k;
                            c.ty += (shelter.1 - c.ty) * k;
                            if dist(c.x, c.y, c.tx, c.ty) > 40.0 {
                                frac = frac.max(0.35);
                            }
                        }
                    }
                }
            } else {
                let mum = self.mother_near(&c);
                if let Some((mx, my, md)) = mum.filter(|m| m.2 > 220.0) {
                    // (a youngster of a solitary kind trails after its mother)
                    let k = 110.0 / md.max(1.0);
                    c.tx = mx + (c.x - mx) * k;
                    c.ty = my + (c.y - my) * k;
                    c.wander_t = 3.0;
                } else if mum.is_some() {
                    if c.wander_t <= 0.0 {
                        let (x, y) = self.near_point_land(c.x, c.y, 90.0);
                        c.tx = x;
                        c.ty = y;
                        c.wander_t = self.rng.range(4.0, 9.0);
                    }
                } else if c.wander_t <= 0.0 || dist(c.x, c.y, c.tx, c.ty) < 40.0 {
                    self.find_lure(&mut c);
                    // (a curious loner roams up to 35% further)
                    let range = (900.0 + def.territorial_radius * 3.0) * (1.0 + 0.35 * c.lean(CUR));
                    let mut pick = (c.x, c.y);
                    // (the best of a few places round its home range, by where its kind lives - wave 1)
                    let mut best = f32::MIN;
                    for _ in 0..8 {
                        let a = self.rng.range(0.0, std::f32::consts::TAU);
                        let r = self.rng.range(150.0, range);
                        let x = (c.home_x + c.x) * 0.5 + a.cos() * r;
                        let y = (c.home_y + c.y) * 0.5 + a.sin() * r;
                        let b = self.terrain.biome_at(x, y);
                        if b == Biome::Ocean {
                            continue;
                        }
                        let score = self.habitat_at(c.sp, x, y) + if def.preferred.contains(&b) { 0.3 } else { 0.0 } + self.rng.range(0.0, 0.6);
                        if score > best {
                            best = score;
                            pick = (x, y);
                        }
                    }
                    c.tx = pick.0;
                    c.ty = pick.1;
                    c.wander_t = self.rng.range(20.0, 50.0);
                }
                c.state = State::Wandering;
                frac = 0.35;
                if def.diet != Diet::Carn && c.hunger < 95.0 {
                    self.nibble(&mut c, dt);
                }
            }
        }
        if !matches!(c.state, State::Courting) {
            c.court_t = 0.0;
        }

        let pt3 = crate::clock::Instant::lap();
        self.prof[5] += (pt3 - pt2).as_secs_f64();
        // ---------------- movement with terrain effort, depth and personal-space avoidance
        // (plant- and egg-eaters going about their business bend their path round hunters they can see)
        // (the detour only bends this step's heading: the goal itself is kept. It used to be overwritten
        // with the detour's waypoint, and the next step's detour was then worked out from that waypoint
        // and pushed it aside again, so the goal crept further off every step - many times faster at the
        // window's small steps than in the soak - and animals walked long curves to their food or water)
        let (start_x, start_y, goal_x, goal_y) = (c.x, c.y, c.tx, c.ty);
        // (hunters too, round the giants, unless they are after something: see `giant_to_avoid`)
        let at_ease = c.committed_to.is_none() && !matches!(c.state, State::Hunting | State::Stalking | State::Sneaking | State::Duelling | State::TrackingBlood);
        if (def.diet != Diet::Carn || at_ease) && frac > 0.05 && !matches!(c.state, State::Fleeing | State::Defending | State::Mobbing | State::Freezing | State::Irate | State::Vendetta | State::HoldingOut | State::Answering) {
            self.detour_round_predators(&mut c);
            self.keep_aside(&mut c, (goal_x, goal_y), dt);
        }
        // (shut in a room and wanting out, it goes for the door: only where the spy is, see spy_doors.rs)
        let mut frac = frac;
        if let Some(at) = self.breaks_out(&c) {
            (c.tx, c.ty) = at;
            frac = frac.max(0.5);
        }
        self.move_creature(&mut c, frac, dt);
        c.tx = goal_x;
        c.ty = goal_y;
        if self.probe_on {
            self.path_probe(&c, start_x, start_y, goal_x, goal_y);
        }
        self.prof[6] += (crate::clock::Instant::lap() - pt3).as_secs_f64();

        // ---------------- metabolism (uphill effort raises the movement cost)
        let speed_frac = (c.speed_now / def.max_speed).min(1.3);
        c.effort = 1.0 + UPHILL_HUNGER * c.grade.max(0.0);
        // resting and sleeping burn less (original activityMult: sleeping 0.25, resting 0.35 vs 0.42+)
        let rest = match c.state {
            State::Sleeping => sleep::SLEEP_BURN,
            State::Resting | State::Roused | State::Sheltering | State::HoldingOut | State::LyingInWait | State::GuardingNest | State::Sentry => 0.75,
            _ => 1.0,
        };
        // Fatigue is stamina: a walk costs little and a run a lot, a rest wins back 2.4 a second, sleep more
        // slowly. Overdue sleep makes an animal tire faster.
        let tire = 1.0 + 0.6 * sleep::overdue(&c);
        let sf = speed_frac.min(1.0);
        match c.state {
            State::Sleeping => c.fatigue = (c.fatigue - 1.2 * dt).max(0.0),
            State::Resting => c.fatigue = (c.fatigue - 2.4 * dt).max(0.0),
            State::Sheltering | State::HoldingOut if frac <= 0.0 => c.fatigue = (c.fatigue - 1.2 * dt).max(0.0),
            State::Roused => {}
            // (one that lies in wait for the player outside his door may do so for minutes: indoors.rs)
            State::LyingInWait if c.siege.left > 0.0 && c.siege.hidden && c.target_id.map_or(false, |t| self.is_spy(t)) => c.fatigue = (c.fatigue - 1.2 * dt).max(0.0),
            // keeping watch wears an animal down a little
            State::GuardingNest | State::Sentry => c.fatigue = (c.fatigue + 0.2 * tire * dt).min(100.0),
            _ => c.fatigue = (c.fatigue + (0.3 + 0.5 * sf + 1.6 * sf * sf) * tire * dt).min(100.0),
        }
        c.sleep_need = sleep::need_after(&c, dt);
        let swim = 1.0 + c.depth * 0.6;
        // (everyone grows hungry 15% faster than the original's rates, at the person's request; 30% was
        // tried and starved the island)
        let hunger_rate = HUNGER_MULT * def.hunger_burn * c.calorie_mult() * rest * self.chill(&c) * (1.0 + 2.0 * def.move_cost_mult * speed_frac * c.effort * swim);
        // original dryThirstMult (L1606)
        let thirst_w = match self.weather {
            Weather::Dry => 1.24,
            Weather::Monsoon => 0.78,
            Weather::Mild => 1.0,
        };
        let thirst_rate = if c.state == State::Sleeping { sleep::SLEEP_BURN } else { 1.0 } * def.thirst_burn * thirst_w * (1.0 + def.move_cost_mult * speed_frac * c.effort) * (1.0 + wildfire::BURN_PARCHES * c.burn);
        c.hunger = (c.hunger - hunger_rate * dt).max(0.0);
        c.thirst = (c.thirst - thirst_rate * dt).max(0.0);
        // a plant-eater able to see and walk never starves while there is rough forage underfoot
        if c.hunger < 40.0 && !matches!(c.state, State::Fleeing | State::Vendetta | State::Mobbing | State::Defending) && self.rough_forage(&c) {
            let gain = (HUNGER_MULT * def.hunger_burn * c.calorie_mult() * HERB_SUBSIST).max(hunger_rate * 1.25) * dt;
            c.hunger = (c.hunger + gain).min(40.0);
            self.stats.food_eaten += gain;
        }
        if speed_frac > 0.15 && frac > 0.05 && c.depth < 0.05 {
            let sf = c.speed_now / (def.max_speed * c.speed_mult() * frac);
            if c.grade > 0.06 {
                self.stats.up_samples += 1.0;
                self.stats.up_speed += sf;
                self.stats.up_burn += c.effort;
            } else if c.grade.abs() < 0.015 {
                self.stats.flat_samples += 1.0;
                self.stats.flat_speed += sf;
                self.stats.flat_burn += c.effort;
            }
        }
        if c.hunger <= 0.0 {
            c.health -= max_h * 0.012 * dt;
            c.cause = "starvation";
        } else if c.cause == "starvation" {
            c.cause = ""; // fed again: a later death is put down to whatever causes it
        }
        if c.thirst <= 0.0 {
            c.health -= max_h * 0.02 * dt;
            c.cause = "thirst";
        } else if c.cause == "thirst" {
            c.cause = "";
        }
        // Injuries mend with time (twice as fast while sleeping or resting). A broken leg mends if the
        // animal is lucky (60%); otherwise it sets badly and leaves a lifelong limp.
        let heal = if matches!(c.state, State::Sleeping | State::Resting) { 2.0 } else { 1.0 };
        c.wound_minor = (c.wound_minor - dt * heal).max(0.0);
        if c.wound_serious > 0.0 {
            c.wound_serious = (c.wound_serious - dt * heal).max(0.0);
        }
        if c.broken_leg > 0.0 {
            c.broken_leg -= dt * heal;
            if c.broken_leg <= 0.0 {
                c.broken_leg = 0.0;
                let msg = if self.rng.chance(0.6) {
                    format!("{}'s broken leg has mended", self.name_of(c.id, c.sp))
                } else {
                    c.lame = true;
                    format!("{}'s leg set badly: it will limp for life", self.name_of(c.id, c.sp))
                };
                self.push_log(msg, (190, 210, 170));
            }
        }
        // bleeding (original bleedTimer: 2.4 HP/s, no healing while it lasts); leaves a blood trail
        if c.bleed_t > 0.0 {
            c.bleed_t -= dt;
            // (small bodies lose less blood a second: x0.4 for the smallest, full rate from 120 health up)
            c.health -= 2.4 * (c.max_health() / 120.0).clamp(0.4, 1.0) * dt;
            c.blood_t -= dt;
            if c.blood_t <= 0.0 {
                c.blood_t = if c.speed_now > 5.0 { 0.35 } else { 1.2 };
                let r = c.radius();
                let ox = self.rng.range(-r, r) * 0.5;
                let oy = self.rng.range(-r, r) * 0.5;
                self.drip(c.x + ox, c.y + oy, r);
            }
            if c.cause.is_empty() {
                c.cause = "wounds";
            }
        } else if c.hunger > 40.0 && c.thirst > 40.0 && c.health < max_h && c.burn <= wildfire::BURN_FESTERS {
            c.health = (c.health + max_h * 0.004 * dt).min(max_h);
        }
        self.nurse_burn(&mut c, dt);
        c.fracture_t = (c.fracture_t - dt).max(0.0);
        // Old age (original L1636-1642): past the lifespan, a rising chance each second.
        let life = def.lifespan_s() * (0.9 + 0.025 * c.stats[HARD]);
        if c.age > life {
            let excess = (c.age - life) / (160.0 * LIFE_SCALE);
            if self.rng.chance((0.015 + excess * 0.04) * dt) {
                c.health = 0.0;
                c.cause = "old age";
            }
        }
        if c.health <= 0.0 {
            c.alive = false;
            if c.cause.is_empty() {
                c.cause = "wounds";
            }
        }
        c.trail_t -= dt;
        if c.trail_t <= 0.0 {
            c.trail_t = 2.0;
            c.trail_head = (c.trail_head + 1) % TRAIL_LEN;
            c.trail[c.trail_head] = (c.x, c.y);
        }
        if self.probe_on {
            let was = self.creatures[i].state;
            if was == State::Sleeping && c.state != was {
                *self.probe.got_up.entry((c.sp, c.state)).or_insert(0) += 1;
            }
            let (dx, dy) = (c.tx - c.x, c.ty - c.y);
            let dl = (dx * dx + dy * dy).sqrt();
            if dl > 15.0 {
                let (ux, uy) = (dx / dl, dy / dl);
                let now = self.time;
                if let Some(&(px, py, pt)) = self.probe.last_dir.get(&c.id) {
                    if c.state == was && now - pt < 1.0 && ux * px + uy * py < -0.5 {
                        *self.probe.reversals.entry((c.state, c.sp)).or_insert(0) += 1;
                    }
                }
                self.probe.last_dir.insert(c.id, (ux, uy, now));
            }
            if c.state != was {
                let now = self.time;
                let e = self.probe.last_change.entry(c.id).or_insert((was, was, -10.0));
                if e.0 == c.state && now - e.2 < 1.0 {
                    self.probe.flips += 1;
                    *self.probe.flip_pairs.entry((was, c.state)).or_insert(0) += 1;
                    if c.state == State::SnappingInsects || was == State::SnappingInsects {
                        self.probe.snap_flips += 1;
                    }
                }
                *e = (was, c.state, now);
            }
        }
        if c.alive {
            self.cry_for_help(&mut c);
            self.take_stock(&mut c, dt);
        }
        // (others only change this creature during their own updates, which our copy already holds)
        self.creatures[i] = c;
    }

    /// A T. rex meeting a rival decides: fight to a finish, or flee far away. Resolve = Aggression,
    /// plus 3 x (its health fraction - the rival's), plus 0.75 x (its fearsomeness - the rival's), plus a
    /// little chance; 6 or more and it fights.
    /// A rival that only comes too close is challenged by a bold rex and quietly given room by a timid
    /// one; a rex actually attacked either fights back or flees far away.
    fn rex_face_rival(&mut self, c: &mut Creature, o: Creature, frac: &mut f32, attacked: bool) -> bool {
        let resolve = c.stat(AGG) + 3.0 * (c.health / c.max_health() - o.health / o.max_health()) + 0.75 * (c.fear() - o.fear()) + self.rng.range(-1.0, 1.0);
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        c.target_id = None;
        c.committed_to = None;
        if resolve >= 6.0 {
            if c.state != State::Duelling {
                let msg = format!("{} fights {} for its territory", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
                self.push_log(msg, (235, 120, 100));
                c.heading = (o.y - c.y).atan2(o.x - c.x);
                self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 4.0);
            }
            c.state = State::Duelling;
            c.irate_at = Some(o.id);
            c.tx = o.x;
            c.ty = o.y;
            *frac = 1.0;
        } else if attacked {
            self.rex_flee_far(c, &o);
            *frac = 1.0;
        } else {
            // give the rival room and go about its business
            c.state = State::Wary;
            c.flee_t = 6.0;
            c.fx = o.x;
            c.fy = o.y;
            c.irate = 0.0;
            let (px, py) = self.flee_point(c);
            c.tx = px;
            c.ty = py;
            *frac = 0.6;
        }
        true
    }

    /// Hunters this plant- or egg-eater can see within `range` that it would rather keep clear of, each with
    /// how wide a berth it gives it: 140 plus four body-widths, wider for a hunter on the move or
    /// one it has learned to fear. Grown Ankylosaurus and Brachiosaurus only mind T. rex.
    /// The danger scan: the nearest hunter coming for `c` (or close, hungry, or running at it), and the
    /// nearest one merely too close for comfort. It only reads the island.
    fn scan_threats(&self, c: &Creature, vision: f32) -> (Option<(f32, f32, f32, Option<u32>)>, Option<(f32, f32, f32)>) {
        let mut near: Vec<u32> = Vec::new();
        self.menace_grid.query(c.x, c.y, vision * 1.4, &mut near);
        let mut danger: Option<(f32, f32, f32, Option<u32>)> = None;
        let mut wary: Option<(f32, f32, f32)> = None;
        for &j in &near {
            let o = &self.creatures[j as usize];
            if !o.alive || o.sp == c.sp || o.def().diet != Diet::Carn {
                continue;
            }
            let d = dist(c.x, c.y, o.x, o.y);
            if d > vision * 1.4 {
                continue;
            }
            let notice = self.notice_range(&c, o, d);
            if d > notice {
                continue;
            }
            let targeted = o.target_id == Some(c.id) && matches!(o.state, State::Hunting | State::Stalking | State::Sneaking);
            // it minds only hunters mighty enough to worry it, or one that is after it (see fears)
            if !targeted && !self.fears(c, o) {
                continue;
            }
            let hunting = matches!(o.state, State::Hunting) && d < vision * 0.5;
            let hungry_close = o.hunger < 60.0 && d < vision * 0.35;
            // a hungry predator heading this way is a threat even before it charges
            // (a careful stalk doesn't trigger it; a run does)
            let approaching = o.hunger < 70.0 && d < vision * 0.6 && o.speed_now > o.def().max_speed * 0.6 && (o.vx * (c.x - o.x) + o.vy * (c.y - o.y)) > 0.0;
            if targeted || hunting || hungry_close || approaching {
                if danger.map_or(true, |t| d < t.2) {
                    danger = Some((o.x, o.y, d, Some(o.id)));
                }
            } else if d < vision * (0.3 + 0.03 * o.fear()) * (1.2 - 0.04 * c.stat(AGG)) * (0.75 + 0.07 * c.stat(INT)) * if o.hunger > 75.0 { 0.5 } else { 1.0 } * if c.is_phobic(o.sp) { 1.8 } else { 1.0 } * (1.0 + 0.5 * c.dread(o.id)) * (1.0 - 0.3 * c.lean(NRV)) * if c.lure != Lure::None { 0.6 } else { 1.0 } * if c.state == State::Wary { 1.35 } else { 1.0 } * if c.sp == TROO { 1.7 } else { 1.0 } * if wary::off() { 1.0 } else { 1.0 - 0.4 * ((c.panic - 50.0) / 50.0).clamp(0.0, 1.0) } * if matches!(c.state, State::Drinking | State::SeekingWater | State::Feeding | State::Grazing) && c.pause_t <= 0.0 { 0.6 } else { 1.0 } {
                // (once wary it stays wary a little further out, so it doesn't flick in and out at the edge)
                if wary.map_or(true, |t| d < t.2) {
                    wary = Some((o.x, o.y, d));
                }
            }
        }
        (danger, wary.or_else(|| self.shies_from_spy(c)))
    }

    /// Work out every animal's view of the hunters around it for this step: the danger scan (for those
    /// due to look round this step) and the hunters each can see. Each animal's view depends only on the
    /// island as it stands, so the work is shared out across all CPU cores (one after another in the
    /// browser, which has no threads).
    fn look_round(&mut self, dt: f32) {
        let me = &*self;
        let n = me.creatures.len();
        let one = |i: usize| -> Sight {
            let c = &me.creatures[i];
            let mut s = Sight { id: c.id, ..Default::default() };
            if !c.alive {
                return s;
            }
            // (the same rule update_creature uses to decide whether it looks round this step)
            let flee_t = (c.flee_t - dt).max(0.0);
            let alert = matches!(c.state, State::Fleeing | State::Wary | State::Defending | State::Mobbing | State::Sentry | State::Roused) || flee_t > 0.0 || c.pause_t - dt > 0.0 || dt > 0.1;
            if alert || (c.id as u64 + me.step_count) % 3 == 0 {
                let (d, w) = me.scan_threats(c, c.vision());
                s.scanned = true;
                s.danger = d;
                s.wary = w;
            }
            // (a sleeper sees nobody)
            if c.state == State::Sleeping {
                s.hunters = Some(Vec::new());
                return s;
            }
            // (an animal at its ease keeps what it saw at its last look round, up to two steps ago)
            if s.scanned || me.sight.get(i).map_or(true, |o| o.id != c.id || o.hunters.is_none()) {
                let mut seen = me.hunters_in_view(c, c.vision().min(560.0));
                // (one that a wall has just come to hide isn't gone: it reckons with it a moment longer where it last saw it,
                // or at every corner a hunter would be there one step and not the next)
                if let Some(old) = me.sight.get(i).filter(|o| o.id == c.id).and_then(|o| o.hunters.as_ref()) {
                    let kept = |h: &&Seen| (0.0..BEHIND_WALL).contains(&(me.time - h.at)) && seen.iter().all(|k| k.id != h.id) && me.wall_between(c.x, c.y, h.x, h.y);
                    let kept: Vec<Seen> = old.iter().filter(kept).copied().collect();
                    seen.extend(kept);
                }
                s.hunters = Some(seen);
            }
            s
        };
        // (shared out only when running inside with_cores; a forecast's copies of the island, already
        // one per core, each work through it on their own thread)
        #[cfg(not(target_arch = "wasm32"))]
        let sight: Vec<Sight> = if rayon::current_thread_index().is_some() {
            use rayon::prelude::*;
            (0..n).into_par_iter().with_min_len(24).map(one).collect()
        } else {
            (0..n).map(one).collect()
        };
        #[cfg(target_arch = "wasm32")]
        let sight: Vec<Sight> = (0..n).map(one).collect();
        let old = std::mem::replace(&mut self.sight, sight);
        for (s, o) in self.sight.iter_mut().zip(old) {
            if s.hunters.is_none() && s.id == o.id {
                s.hunters = o.hunters;
            }
        }
    }

    /// Where a fleeing herd member runs to, given its own escape point (px, py): pulled 0.25 + 0.04 x Int
    /// (up to 0.6) of the way towards the herd's centre, so it runs with the others. A Dryosaurus drift
    /// also wheels as one: each member turns its line 45% (+3% per Int point, up to 75%) of the way onto
    /// the drift's shared escape line - straight away from the alarm, from the drift's centre - so the
    /// whole drift streams off together rather than fanning out. The young keep closest in (+0.25 pull).
    fn herd_flight(&self, c: &Creature, gi: usize, mut px: f32, mut py: f32) -> (f32, f32) {
        let g = &self.groups[gi];
        if c.sp == DRYO && g.count >= 3 && g.alarm_t > 0.0 {
            let (sx, sy) = (g.cx - g.alarm_x, g.cy - g.alarm_y);
            let sl = (sx * sx + sy * sy).sqrt();
            let (ox, oy) = (px - c.x, py - c.y);
            let ol = (ox * ox + oy * oy).sqrt();
            if sl > 1.0 && ol > 1.0 {
                let w = (0.45 + 0.03 * c.stat(INT)).min(0.75);
                let (mut dx, mut dy) = (ox / ol * (1.0 - w) + sx / sl * w, oy / ol * (1.0 - w) + sy / sl * w);
                let dl = (dx * dx + dy * dy).sqrt().max(0.01);
                dx /= dl;
                dy /= dl;
                let (nx, ny) = (c.x + dx * ol, c.y + dy * ol);
                // (only if that line stays on land; otherwise its own line, which already does)
                if self.terrain.is_land(c.x + dx * 150.0, c.y + dy * 150.0) && self.terrain.is_land(nx, ny) {
                    px = nx;
                    py = ny;
                }
            }
        }
        let young = if small_herd(c.sp) && c.growth() < 0.72 { 0.25 } else { 0.0 };
        // (and a sociable animal runs with the others more than a loner does)
        let k = (0.25 + 0.04 * c.stat(INT)).min(0.6) + young + 0.12 * c.lean(SOC);
        px += (g.cx - c.x) * k;
        py += (g.cy - c.y) * k;
        (px, py)
    }

    /// Where an animal keeping its distance goes. A hunter keeps to the place it has picked for 1.5 s while that
    /// still takes it away from what it minds: picked afresh every step, it swung between two of them.
    fn back_off_to(&mut self, c: &mut Creature) -> (f32, f32) {
        let (x, y, until) = c.retreat;
        let away = (x - c.x) * (c.x - c.fx) + (y - c.y) * (c.y - c.fy) > 0.0;
        if c.is_carn() && self.time < until && until - self.time <= 1.5 && away && dist(c.x, c.y, x, y) > 60.0 {
            return (x, y);
        }
        let (x, y) = self.flee_point(c);
        c.retreat = (x, y, self.time + 1.5);
        (x, y)
    }

    /// The nearest living member of `c`'s group within `r`: (x, y, distance).
    fn nearest_mate(&self, c: &Creature, r: f32) -> Option<(f32, f32, f32)> {
        let gid = c.group?;
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, r, &mut near);
        near.iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| o.alive && o.id != c.id && o.group == Some(gid))
            .map(|o| (o.x, o.y, dist(c.x, c.y, o.x, o.y)))
            .filter(|m| m.2 < r)
            .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
    }

    /// How far a herd or pack member may drift from its group's centre (outside a hunt, a flight or a
    /// fight) before it makes its way back: a little more room in a bigger group.
    fn leash(&self, gi: usize) -> f32 {
        let g = &self.groups[gi];
        // (tight-knit Deinonychus and Velociraptor packs keep a quarter closer)
        ((if g.sp == BRACH { 260.0 } else { 200.0 }) + 16.0 * g.count.min(12) as f32) * if close_pack(g.sp) { 0.75 } else { 1.0 }
    }

    /// This step's view of the hunters for `c` (None for an animal that arrived during the step).
    fn sight_of(&self, c: &Creature) -> Option<&Sight> {
        let &i = self.index.get(&c.id)?;
        self.sight.get(i).filter(|s| s.id == c.id)
    }

    /// Whether `c` has reason to keep clear of hunter `o` (Jon, 22 Dec 2026: by how intimidating and heavy
    /// each is, with no species singled out). A hunter fears one whose side is HUNTER_FEARS times as mighty
    /// as its own; a plant- or egg-eater any whose side is at least PREY_FEARS of its own might.
    pub fn fears(&self, c: &Creature, o: &Creature) -> bool {
        if !o.alive || o.sp == c.sp || !o.is_carn() || o.growth() < 0.4 {
            return false;
        }
        let theirs = self.side_of(o);
        if c.is_carn() {
            theirs > self.side_of(c) * HUNTER_FEARS
        } else {
            theirs > c.might() * PREY_FEARS
        }
    }

    /// A giant that a hunter not after it had better walk round: one mighty enough to maul it.
    pub fn giant_to_avoid(&self, c: &Creature, o: &Creature) -> bool {
        c.is_carn() && o.alive && armoured(o) && c.target_id != Some(o.id) && c.committed_to != Some(o.id) && o.might() > self.side_of(c) * 0.6
    }

    /// Every hunter `c` fears and can see within `range`, with the berth it gives each. A cleverer
    /// animal gives a wider berth and reads where a moving hunter is heading: it judges the hunter by
    /// where it will be a moment from now (up to 1.2 s ahead at Intelligence 10), not where it is.
    /// Only hunters it can actually see count: one behind a hill, a boulder or in the undergrowth goes
    /// unnoticed, and the animal may walk straight into it.
    fn hunters_in_view(&self, c: &Creature, range: f32) -> Vec<Seen> {
        let int = c.stat(INT);
        let vision = c.vision() * self.vision_mult();
        let lead = 0.12 * int;
        let mut near = Vec::new();
        self.menace_grid.query(c.x, c.y, range, &mut near);
        let mut out = Vec::new();
        for &j in &near {
            let o = &self.creatures[j as usize];
            let d = dist(c.x, c.y, o.x, o.y);
            if d > range {
                continue;
            }
            let giant = self.giant_to_avoid(c, o);
            if !giant && !self.fears(c, o) {
                continue;
            }
            if !self.can_see(c, o, vision) {
                continue;
            }
            // a hunter sneaking up counts only once it has actually been noticed (it is much harder to
            // spot than one walking about)
            if o.state == State::Sneaking && d > self.notice_range(c, o, d) {
                continue;
            }
            let mut berth = 140.0 + o.radius() * 4.0;
            let hunting = matches!(o.state, State::Hunting | State::Stalking | State::Sneaking | State::TrackingBlood) || (o.hunger < 60.0 && o.speed_now > o.def().max_speed * 0.5);
            if !matches!(o.state, State::Sleeping | State::Resting | State::Feeding) {
                berth *= 1.3;
            }
            if c.is_phobic(o.sp) {
                berth *= 1.4;
            }
            // (the very hunter that bit it, or that it saw strike a herd-mate, is given more room still)
            berth *= 1.0 + 0.4 * c.dread(o.id);
            // (a steady animal lets hunters come up to 25% nearer before it minds; a nervous one the reverse)
            berth *= 1.0 - 0.25 * c.lean(NRV);
            // (how far the hunter is looking: less when resting or eating, not at all asleep)
            let watching = match o.state {
                State::Sleeping => 0.0,
                State::Resting | State::Feeding => 0.6,
                _ => 1.0,
            };
            let sight = o.vision() * self.vision_mult() * watching;
            if giant {
                // (room enough not to rile it: its own personal space and a little more)
                out.push(Seen { x: o.x, y: o.y, berth: o.personal_space().max(o.radius() * 4.0) + c.radius() + 40.0, fear: o.fear(), hunting: false, girth: 0.0, pace: 0.0, id: o.id, at: self.time });
                continue;
            }
            out.push(Seen { x: o.x + o.vx * lead, y: o.y + o.vy * lead, berth: Seen::berth_for(berth, sight, int), fear: o.fear(), hunting, girth: indoors::shoulder(o), pace: o.def().max_speed * o.speed_mult() * 1.15, id: o.id, at: self.time });
        }
        out
    }

    /// The hunters `c` can see within `range` (this step's shared view when there is one).
    fn seen_predators(&self, c: &Creature, range: f32) -> Vec<Seen> {
        match self.sight_of(c).and_then(|s| s.hunters.as_ref()) {
            Some(h) => h.iter().filter(|p| dist(c.x, c.y, p.x, p.y) <= range).copied().collect(),
            None => self.hunters_in_view(c, range),
        }
    }

    /// Bend the path to the current goal round the hunters it can see: if the straight line would pass
    /// within a hunter's berth, aim to one side of the nearest one in the way, and if the goal itself lies
    /// within a berth, stop short of it unless hungry or thirsty enough to risk it. A dull animal goes
    /// round on the side it is already on; a clever one (more often the higher its Intelligence) weighs
    /// both sides against every hunter in view and takes the safer, so it doesn't dodge one hunter
    /// straight into another.
    /// Soak-only: follow each animal's trips toward a goal and score how straight they are. A trip ends
    /// when it arrives (within 30 of the goal it meant to head for this step), changes its mind (that
    /// goal jumps 80+ from the last step's), or changes state.
    fn path_probe(&mut self, c: &Creature, x0: f32, y0: f32, gx: f32, gy: f32) {
        let moved = dist(x0, y0, c.x, c.y);
        let finish = |p: &mut Probe, t: Trip, x: f32, y: f32, how: usize| {
            if t.walked < 200.0 {
                return;
            }
            let e = p.path_stats.entry(t.state.name()).or_default();
            e.trips += 1;
            e.straight += (dist(t.sx, t.sy, x, y) / t.walked).min(1.0);
            e.ends[how] += 1;
            e.walked += t.walked;
            e.drift += dist(t.fgx, t.fgy, t.lgx, t.lgy).min(3000.0);
            e.flips += t.flips;
        };
        let fresh = Trip { state: c.state, sx: x0, sy: y0, walked: moved, fgx: gx, fgy: gy, lgx: gx, lgy: gy, flips: 0 };
        match self.probe.trips.get(&c.id).copied() {
            Some(mut t) if t.state == c.state => {
                if dist(gx, gy, t.lgx, t.lgy) > 80.0 {
                    finish(&mut self.probe, t, x0, y0, 1);
                    self.probe.trips.insert(c.id, fresh);
                    return;
                }
                if dist(gx, gy, t.lgx, t.lgy) > 5.0 {
                    t.flips += 1;
                }
                t.walked += moved;
                t.lgx = gx;
                t.lgy = gy;
                if dist(c.x, c.y, gx, gy) < 30.0 {
                    finish(&mut self.probe, t, c.x, c.y, 0);
                    self.probe.trips.remove(&c.id);
                } else {
                    self.probe.trips.insert(c.id, t);
                }
            }
            Some(t) => {
                if t.walked >= 100.0 {
                    *self.probe.path_breaks.entry((t.state.name(), c.state.name())).or_insert(0) += 1;
                }
                finish(&mut self.probe, t, x0, y0, 2);
                self.probe.trips.insert(c.id, fresh);
            }
            None => {
                self.probe.trips.insert(c.id, fresh);
            }
        }
    }

    fn detour_round_predators(&self, c: &mut Creature) {
        let (dx, dy) = (c.tx - c.x, c.ty - c.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 30.0 {
            return;
        }
        let range = (len + 200.0).min(c.vision() * 0.9).min(520.0);
        let preds = self.seen_predators(c, range);
        if preds.is_empty() {
            return;
        }
        let (ux, uy) = (dx / len, dy / len);
        let desperate = c.hunger < 22.0 || c.thirst < 22.0;
        let (mut tx, mut ty) = (c.tx, c.ty);
        // the goal itself in a berth: stop short at its edge (unless it must risk it)
        if !desperate {
            for p in &preds {
                if dist(tx, ty, p.x, p.y) < p.berth {
                    let a = (ty - p.y).atan2(tx - p.x);
                    tx = p.x + a.cos() * p.berth;
                    ty = p.y + a.sin() * p.berth;
                }
            }
        }
        // the nearest hunter standing in the way
        let mut block: Option<(f32, f32, &Seen)> = None;
        for p in &preds {
            let (rx, ry) = (p.x - c.x, p.y - c.y);
            let along = rx * ux + ry * uy;
            let across = -rx * uy + ry * ux; // which side of the path it stands on
            if along > 0.0 && along < len + p.berth * 0.5 && across.abs() < p.berth && block.map_or(true, |b| along < b.0) {
                block = Some((along, across, p));
            }
        }
        if let Some((along, across, p)) = block {
            let k = along.min(len);
            let point = |sgn: f32| {
                let push = p.berth - across.abs() * if sgn == if across >= 0.0 { -1.0 } else { 1.0 } { 1.0 } else { -1.0 } + 40.0;
                let (nx, ny) = (-uy * sgn, ux * sgn);
                (c.x + ux * k + nx * push, c.y + uy * k + ny * push)
            };
            let away = if across >= 0.0 { -1.0 } else { 1.0 };
            // a deterministic "dice roll" per animal and moment, so the choice holds steady for a while
            let roll = ((c.id.wrapping_mul(2_654_435_761) ^ (c.age as u32 / 3).wrapping_mul(40_503)) % 1000) as f32 / 1000.0;
            let sgn = if roll < c.stat(INT) / 10.0 {
                // how deep a point sits inside the berths of all the hunters in view (and off the land)
                let risk = |(x, y): (f32, f32)| -> f32 {
                    let mut r = 0.0;
                    for q in &preds {
                        r += (q.berth * 1.2 - dist(x, y, q.x, q.y)).max(0.0) * (0.5 + 0.1 * q.fear) * if q.hunting { 1.6 } else { 1.0 };
                    }
                    if !self.terrain.is_land(x, y) {
                        r += 10_000.0;
                    }
                    r
                };
                if risk(point(-away)) + 25.0 < risk(point(away)) { -away } else { away }
            } else {
                away
            };
            let (px, py) = point(sgn);
            tx = px;
            ty = py;
        }
        c.tx = tx;
        c.ty = ty;
    }

    /// Among buildings a step can put a wall between an animal and the hunter it turned aside for, and the next step back take it
    /// away again; and the way round a house may lead back over the line that decides which side of the hunter to pass on. It
    /// doesn't think again at every step, or it would dance to and fro at the corner: once it has turned aside it keeps to that,
    /// whatever it sees of the hunter, until it is there or a few seconds have passed. (A hunter that comes for it is another
    /// matter: it runs.)
    fn keep_aside(&self, c: &mut Creature, goal: (f32, f32), dt: f32) {
        const MINDS: f32 = 6.0;
        if !self.nav.as_ref().map_or(false, |n| n.built_up(c.x, c.y)) {
            c.skirt_t = 0.0;
            return;
        }
        if c.skirt_t > 0.0 && dist(goal.0, goal.1, c.skirt_for.0, c.skirt_for.1) < 60.0 {
            c.skirt_t -= dt;
            // (if the hunter was at the very place it was making for, it waits a little way off)
            let there = dist(c.x, c.y, c.skirt.0, c.skirt.1) < 20.0 && dist(c.skirt.0, c.skirt.1, goal.0, goal.1) > 250.0;
            if !there && c.skirt_t > 0.0 {
                (c.tx, c.ty) = c.skirt;
                return;
            }
        }
        c.skirt_t = 0.0;
        if (c.tx, c.ty) != goal {
            (c.skirt, c.skirt_for, c.skirt_t) = ((c.tx, c.ty), goal, MINDS);
        }
    }

    /// The fearsomeness (1-10) of the most fearsome enemy within `r`: a hunter (for a plant-eater), or
    /// anything hunting, fighting or squaring up to this animal; 3 when the danger can't be seen.
    fn foe_fear(&self, c: &Creature, r: f32) -> f32 {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, r, &mut near);
        near.iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| {
                o.alive
                    && o.id != c.id
                    && dist(c.x, c.y, o.x, o.y) < r
                    && ((o.is_carn() && !c.is_carn() && o.sp != c.sp) || o.target_id == Some(c.id) || o.irate_at == Some(c.id) || o.committed_to == Some(c.id))
            })
            .map(|o| o.fear())
            .fold(f32::MIN, f32::max)
            .max(3.0)
    }

    /// Run far from a rival: a long flight (35 s, about 1,500 units), with no sleeping on the way.
    fn rex_flee_far(&mut self, c: &mut Creature, o: &Creature) {
        if c.state != State::Fleeing || c.flee_t < 5.0 {
            let msg = format!("{} flees far from {}", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
            self.push_log(msg, (200, 200, 200));
            self.stories.ground_lost(c, o);
        }
        c.state = State::Fleeing;
        c.flee_t = 35.0;
        c.fx = o.x;
        c.fy = o.y;
        c.irate = 0.0;
        c.irate_at = None;
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        let (px, py) = self.flee_point(c);
        c.tx = px;
        c.ty = py;
    }

    /// A T. rex duel: close in and bite (55% of a full bite, no holding back); it backs down once
    /// beaten below 70% - 3.5% per Aggression point of its health (Aggression 5: 52%, 10: 35%).
    fn rex_duel(&mut self, c: &mut Creature, o: Creature, dt: f32, frac: &mut f32) -> bool {
        let _ = dt;
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        let quit = (0.7 - 0.035 * c.stat(AGG)).max(0.0);
        if c.health < c.max_health() * quit {
            self.rex_flee_far(c, &o);
            *frac = 1.0;
            return true;
        }
        let d = dist(c.x, c.y, o.x, o.y);
        // a starving rex can't afford a stand-off: it breaks off to hunt (or to eat its rival, if the
        // rival is the weaker - that is left to the hunt, which now takes weakened rivals)
        if c.hunger < 22.0 {
            c.state = State::Wandering;
            c.irate = 0.0;
            c.irate_at = None;
            return false;
        }
        // the rival has run (or got well clear): the field is won - no chasing it across the island
        if (o.state == State::Fleeing && o.flee_t > 0.0) || d > 700.0 {
            c.state = State::Wandering;
            c.irate = 0.0;
            c.irate_at = None;
            c.vocal_cd = 0.0;
            self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 4.0);
            return false;
        }
        c.tx = o.x;
        c.ty = o.y;
        *frac = 1.0;
        if d < c.radius() + o.radius() + 18.0 && c.attack_cd <= 0.0 && !self.wall_between(c.x, c.y, o.x, o.y) {
            c.attack_cd = 1.25;
            c.lunge_t = 0.35;
            c.heading = (o.y - c.y).atan2(o.x - c.x);
            let dmg = c.damage() * 0.55;
            self.fx(Fx::Bite, o.x, o.y, c.sp, c.heading, o.radius());
            self.hear(heard::HURT, o.x, o.y, o.sp);
            let Some(&oi) = self.index.get(&o.id) else { return true };
            let attacker_r = c.radius();
            let p = &mut self.creatures[oi];
            p.health -= dmg;
            p.hurt_t = 0.45;
            p.irate = 10.0;
            p.sleep_t = 0.0;
            let killed = p.health <= 0.0 && p.alive;
            let ev = if killed {
                p.alive = false;
                p.cause = "a rival T. rex";
                None
            } else {
                injure(&mut self.rng, p, attacker_r, dmg, By::Rival(c.sp as u8))
            };
            // the bitten rival may stop weighing it up and fight to the death
            if !killed && provoke(&mut self.rng, p, c) {
                self.note_vendetta(o.id, o.sp, c.id, c.sp);
            }
            if let Some(ev) = ev {
                let msg = format!("{} {} fighting {}", self.name_of(o.id, o.sp), ev, self.name_of(c.id, c.sp));
                self.push_log(msg, (230, 170, 120));
            }
            if killed {
                self.stats.kills += 1;
                self.history.on_kill(TREX, TREX);
                c.kills_by[TREX] = c.kills_by[TREX].saturating_add(1);
                self.stories.kill(c, &o);
                c.state = State::Wandering;
                c.irate_at = None;
                self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 4.0);
                let msg = format!("{} killed its rival {}", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
                self.push_log(msg, (235, 120, 100));
            }
        }
        true
    }

    /// A hunter that weighs its fights, too badly hurt to hunt safely, and fed enough to wait: under 60% health or
    /// seriously wounded (once lying up, until 80%).
    fn mending(&self, c: &Creature) -> bool {
        weighs_fights(c.sp) && c.hunger > 35.0 && (c.wound_serious > 0.0 || c.health < c.max_health() * if c.state == State::Resting { 0.8 } else { 0.6 })
    }

    /// Get out of reach of `foe` for a few seconds.
    fn spring_clear(&mut self, c: &mut Creature, foe: &Creature) {
        c.state = State::Fleeing;
        c.flee_t = 3.0;
        c.hunt_rest = c.hunt_rest.max(3.5);
        c.fx = foe.x;
        c.fy = foe.y;
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        let (px, py) = self.flee_point(c);
        c.tx = px;
        c.ty = py;
        self.probe.sprang_clear[c.sp] += 1;
    }

    /// How many pack-mates of Deinonychus or Utahraptor `c` are at the same quarry with it, close enough to bite. Only
    /// for quarry heavier than itself: on a smaller one there is no room for more (and it is pinned already).
    fn pack_on(&self, c: &Creature, prey: &Creature) -> usize {
        if !matches!(c.sp, DEINO | UTAH) || c.group.is_none() || prey.mass() <= c.mass() {
            return 0;
        }
        self.of_kind[c.sp]
            .iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| {
                o.alive && o.id != c.id && o.group == c.group
                    && (o.target_id == Some(prey.id) || (o.state == State::Vendetta && o.irate_at == Some(prey.id)))
                    && dist(o.x, o.y, prey.x, prey.y) < o.radius() + prey.radius() + PACK_ON_R
            })
            .count()
    }

    /// Whether `c` springs clear of the blow `striker` has just aimed at it (see `dodge_chance`).
    fn dodges(&mut self, c: &Creature, striker: &Creature) -> bool {
        let p = dodge_chance(c, striker);
        // (the player's spy dodges by rolling, not by chance)
        if p <= 0.0 || dodge_off() || self.is_spy(c.id) || !self.rng.chance(p) {
            return false;
        }
        self.probe.dodged[c.sp] += 1;
        self.fx(Fx::Dodge, c.x, c.y, c.sp, (c.y - striker.y).atan2(c.x - striker.x), c.radius());
        true
    }

    /// Whether `c` can outrun `foe` from here (wounds and water slow a runner). One that can't had better face it.
    fn can_outrun(&self, c: &Creature, foe: &Creature) -> bool {
        let pace = |a: &Creature| a.def().max_speed * a.speed_mult() * (0.6 + 0.4 * a.growth()) * self.water_factor(a);
        pace(c) > pace(foe) * 1.1
    }

    /// An animal fighting `c` to the death and close enough to strike soon.
    fn coming_for(&self, c: &Creature) -> Option<Creature> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 160.0, &mut near);
        near.iter()
            .map(|&j| &self.creatures[j as usize])
            .find(|o| o.alive && o.state == State::Vendetta && o.irate_at == Some(c.id) && dist(o.x, o.y, c.x, c.y) < c.radius() + o.radius() + 90.0 && !self.wall_between(c.x, c.y, o.x, o.y))
            .copied()
    }

    /// Record (and announce) an animal turning on the one that hurt it.
    fn note_vendetta(&mut self, id: u32, sp: usize, foe_id: u32, foe_sp: usize) {
        self.probe.vendettas[sp] += 1;
        self.stories.turned(id, foe_id, foe_sp);
        let msg = format!("{} turns on {} and fights to the death", self.name_of(id, sp), self.name_of(foe_id, foe_sp));
        self.push_log(msg, (240, 110, 90));
    }

    /// Roll `provoke` for the animal at index `vi`, hurt by `a`; announces it if it turns.
    fn provoke_at(&mut self, vi: usize, a: &Creature) -> bool {
        let v = &mut self.creatures[vi];
        if provoke(&mut self.rng, v, a) {
            let (id, sp) = (v.id, v.sp);
            self.note_vendetta(id, sp, a.id, a.sp);
            true
        } else {
            false
        }
    }

    /// Fighting to the death: go for the foe that hurt it and strike it whenever in reach - no
    /// breaking off for wounds, panic, hunger or other threats - until one of them is dead. It stops
    /// only when the foe dies, or gets away: out of sight (at least 500 off), or a fleeing foe it hasn't
    /// caught within 12 + 2 x Aggression seconds.
    fn vendetta(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let foe = c.irate_at.and_then(|id| self.get(id)).copied();
        let end = |w: &mut World, c: &mut Creature| {
            c.state = State::Wandering;
            c.irate = 0.0;
            c.irate_at = None;
            c.chase_t = 0.0;
            c.wander_t = 0.0;
            w.probe.vendetta_off[c.sp] += 1;
        };
        let Some(o) = foe else {
            end(self, c);
            return false;
        };
        // (the player up a tree, out of its reach: spy_tree.rs)
        if self.treetop_from(c, &o) {
            return self.fumes(c, &o, dt, frac);
        }
        // a hunter that weighs its fights breaks off one that is going against it
        if weighs_fights(c.sp) && fight_cost(c, &o) > 1.0 && self.can_outrun(c, &o) {
            end(self, c);
            self.spring_clear(c, &o);
            *frac = 1.0;
            return true;
        }
        c.sleep_t = 0.0;
        c.rest_t = 0.0;
        c.flee_t = 0.0;
        let d = dist(c.x, c.y, o.x, o.y);
        let fleeing = o.state == State::Fleeing && o.flee_t > 0.0;
        if fleeing {
            c.chase_t += dt;
        }
        let (lost, his) = (c.vision().max(500.0) * 1.1, self.is_spy(o.id));
        let gone = if his { self.has_done_with_him(c, &o, lost) } else { d > lost };
        if gone || (fleeing && c.chase_t > (12.0 + 2.0 * c.stat(AGG)) * if his { spy::FURY } else { 1.0 }) {
            let msg = format!("{} lost {}", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
            self.push_log(msg, (200, 200, 200));
            end(self, c);
            self.wont_let_go(c, &o);
            return false;
        }
        c.fx = o.x;
        c.fy = o.y;
        c.tx = o.x + o.vx * 0.3;
        c.ty = o.y + o.vy * 0.3;
        if let Some(at) = self.batters_at(c.id) {
            (c.tx, c.ty) = at;
        }
        c.heading = (o.y - c.y).atan2(o.x - c.x);
        *frac = 1.0;
        let reach = c.radius() + o.radius() + if c.is_carn() { 18.0 } else { 16.0 };
        if d > reach || c.attack_cd > 0.0 || self.wall_between(c.x, c.y, o.x, o.y) || self.winds_up(c.id, o.id) {
            return true;
        }
        // a blow: its full bite, butt or club
        c.attack_cd = if c.sp == TREX { 1.25 } else if c.is_carn() { 0.92 } else { 1.2 };
        c.lunge_t = 0.35;
        if self.dodges(&o, c) {
            return true;
        }
        let mut dmg = c.damage();
        if o.sp == ANKY && c.is_carn() {
            dmg *= 0.3; // the armour turns teeth and claws, as in a hunt
        }
        if c.sp == VELO && o.sp == PSIT {
            dmg *= 1.35; // as in a hunt
        } else if c.sp == PSIT && o.sp == VELO {
            dmg *= 0.5; // the beak mostly snaps at air, as when standing its ground
        }
        dmg *= blow_share(c.mass(), o.mass()) * pack_bite(self.pack_on(c, &o));
        self.fx(Fx::Bite, o.x, o.y, c.sp, c.heading, o.radius());
        self.hear(heard::HURT, o.x, o.y, o.sp);
        let Some(&oi) = self.index.get(&o.id) else { return true };
        let dmg = self.on_spy(o.id, c.sp, c.id, dmg);
        let p = &mut self.creatures[oi];
        p.health -= dmg;
        p.hurt_t = 0.45;
        p.sleep_t = 0.0;
        p.rest_t = 0.0;
        if c.sp == DEINO {
            p.bleed_t = p.bleed_t.max(6.5);
        } else if c.sp == UTAH {
            p.bleed_t = p.bleed_t.max(5.0);
        }
        let killed = p.health <= 0.0 && p.alive;
        if killed {
            p.alive = false;
            // (a hunter killing its prey is a kill like any other; prey killing a hunter that came for
            // it, and rival rexes, keep their own causes)
            p.cause = if c.sp == TREX && o.sp == TREX {
                "a rival T. rex"
            } else if c.is_carn() && !o.is_carn() {
                "predation"
            } else if o.is_carn() && !c.is_carn() {
                "killed by its prey"
            } else {
                "a fight to the death"
            };
            self.stats.kills += 1;
            self.history.on_kill(c.sp, o.sp);
            c.kills_by[o.sp] = c.kills_by[o.sp].saturating_add(1);
            self.stories.kill(c, &o);
            self.probe.vendetta_won[c.sp] += 1;
            if c.is_carn() {
                self.note_attack(oi, c.id);
            }
            if c.is_carn() {
                c.hunger = carrion::first_gulp(c.hunger); // as for any kill
                remember(c, o.x, o.y, 3);
            }
            self.fx(Fx::Takedown, o.x, o.y, o.sp, c.heading, o.radius());
            self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 4.0);
            let msg = format!("{} killed {} in a fight to the death", self.name_of(c.id, c.sp), self.name_of(o.id, o.sp));
            self.push_log(msg, (235, 120, 100));
            c.state = State::Wandering;
            c.irate = 0.0;
            c.irate_at = None;
            c.chase_t = 0.0;
            self.stays_to_eat(c, o.sp);
            return true;
        }
        let ev = injure(&mut self.rng, p, c.radius(), dmg, By::Fight(c.sp as u8));
        if let Some(ev) = ev {
            let msg = format!("{} {} fighting {}", self.name_of(o.id, o.sp), ev, self.name_of(c.id, c.sp));
            self.push_log(msg, (230, 170, 120));
        }
        if c.is_carn() {
            self.note_attack(oi, c.id);
        }
        // the foe may turn on it in turn; if it doesn't, and isn't already fighting back, it runs
        if !self.provoke_at(oi, c) {
            let p = &mut self.creatures[oi];
            let fighting_back = matches!(p.state, State::Vendetta | State::Defending | State::Mobbing | State::Duelling)
                || (p.state == State::Hunting && (p.target_id == Some(c.id) || p.committed_to == Some(c.id)));
            if !fighting_back {
                p.state = State::Fleeing;
                p.flee_t = 6.0;
                p.fx = c.x;
                p.fy = c.y;
                p.target_id = None;
                p.committed_to = None;
            }
        }
        true
    }

    /// Personal space: intruders without a reason raise this creature's temper (aggression, other
    /// species and approaching all make it rise faster). Once irate it vocalises and charges; a
    /// much more fearsome intruder is avoided instead.
    /// (Jon, 21 Dec 2026) Is a grown Deinosuchus other than `c` within `r` of (x, y)? None counts while
    /// `c` is looking for a mate or courting, or for the one it is courting.
    fn dsuc_rival_near(&self, c: &Creature, x: f32, y: f32, r: f32) -> bool {
        if matches!(c.state, State::SeekingMate | State::Courting) {
            return false;
        }
        let mut near = Vec::new();
        self.creature_grid.query(x, y, r, &mut near);
        near.iter().any(|&j| {
            let o = &self.creatures[j as usize];
            o.alive && o.id != c.id && o.sp == DSUC && o.growth() >= 0.8 && Some(o.id) != c.target_id && o.target_id != Some(c.id) && dist(x, y, o.x, o.y) < r
        })
    }

    fn personal_space(&mut self, c: &mut Creature, _i: usize, dt: f32, frac: &mut f32) -> bool {
        // (Jon, 21 Dec 2026) Deinosuchus don't squabble with their own kind: a grown one that finds another
        // grown one inside its space (hungry or not) slips away to other water rather than square up
        if c.sp == DSUC && c.growth() >= 0.8 && !matches!(c.state, State::Vendetta | State::Ambushing | State::Sleeping | State::Roused) && c.target_id.is_none() && self.dsuc_rival_near(c, c.x, c.y, c.personal_space()) {
            c.irate = 0.0;
            c.state = State::Wandering; // the ambush step picks water away from it
            c.wander_t = 0.0;
            return false;
        }
        // T. rex rivals don't trade shoves: a fight already under way goes on, and a rex attacked by a
        // rival must decide at once (asleep, hungry or not) whether to fight or run
        if c.sp == TREX && c.is_adult() {
            if c.state == State::Duelling {
                match c.irate_at.and_then(|id| self.get(id)).copied() {
                    Some(o) => return self.rex_duel(c, o, dt, frac),
                    None => {
                        c.state = State::Wandering;
                        c.irate_at = None;
                    }
                }
            }
            if c.flee_t <= 0.0 {
                let attacker = self.creatures.iter().find(|o| o.alive && o.sp == TREX && o.state == State::Duelling && o.irate_at == Some(c.id) && dist(o.x, o.y, c.x, c.y) < 500.0 && self.view_of(c, o) > 0.0).copied();
                if let Some(o) = attacker {
                    return self.rex_face_rival(c, o, frac, true);
                }
            }
        }
        // a sleeper doesn't get worked up over a neighbour (threats and attacks still wake it), so there
        // is no waking for a shove and dozing straight off again
        if c.state == State::Sleeping && c.sleep_t > 0.0 {
            c.irate = (c.irate - dt * 0.5).max(0.0);
            return false;
        }
        // hungry or thirsty animals have more pressing business
        // (and a badly hurt or lamed animal can't afford a squabble: it keeps its head down)
        if c.hunger < 40.0 || c.thirst < 35.0 || (c.is_carn() && c.hunger < 60.0) || c.health < c.max_health() * 0.4 || c.injury_speed() < 0.7 {
            c.irate = (c.irate - dt * 0.5).max(0.0);
            if c.state == State::Irate {
                c.state = State::Wandering;
                c.irate_at = None;
            }
            return false;
        }
        let space = c.personal_space();
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, space, &mut near);
        let mut intruder: Option<(usize, f32)> = None;
        for &j in &near {
            let o = &self.creatures[j as usize];
            if !o.alive || o.id == c.id || (o.group.is_some() && o.group == c.group) {
                continue;
            }
            // predator/prey meetings are handled by hunting and fleeing
            if c.is_carn() != o.is_carn() && !(c.sp == ANKY || c.sp == BRACH) {
                continue;
            }
            if c.is_carn() && !o.is_carn() {
                continue;
            }
            // reasons to be close: courting, a mate, own young, hunting it, sharing water
            if o.target_id == Some(c.id) && matches!(o.state, State::SeekingMate | State::Courting) {
                continue;
            }
            if c.target_id == Some(o.id) {
                continue;
            }
            if o.sp == c.sp && (o.growth() < 1.0 || c.growth() < 1.0) {
                continue;
            }
            // a mate, a companion or its mother is welcome, and the player up a tree is out of its way
            if c.dear(o.id) || self.treetop_from(c, o) {
                continue;
            }
            // a beaten or crippled neighbour is no challenge: it is left alone, not pecked at again and
            // again (if it is worth eating, hunger and the hunt decide that, not temper)
            if o.health < o.max_health() * 0.4 || o.injury_speed() < 0.7 || (o.state == State::Fleeing && o.flee_t > 0.0) {
                continue;
            }
            let d = dist(c.x, c.y, o.x, o.y);
            // only with no wall between them: one in the next room, or on the other side of a window, is not in its space
            if d < space * self.noticed(c, o) && intruder.map_or(true, |b| d < b.1) && !self.wall_between(c.x, c.y, o.x, o.y) {
                intruder = Some((j as usize, d));
            }
        }
        let Some((j, d)) = intruder else {
            c.irate = (c.irate - dt * 0.5).max(0.0);
            if c.state == State::Irate {
                c.state = State::Wandering;
            }
            return false;
        };
        let o = self.creatures[j];
        let approaching = (o.vx * (c.x - o.x) + o.vy * (c.y - o.y)) > 0.0;
        // the species' temperament (original SPECIES_DEF) sets how short its fuse is
        let mut rate = (0.08 + 0.05 * c.stat(AGG)) * (0.6 + c.def().temperament);
        if o.sp != c.sp {
            rate *= 1.4;
        }
        if approaching {
            rate *= 1.3;
        }
        if matches!(o.state, State::Drinking | State::Feeding) && matches!(c.state, State::Drinking | State::Feeding | State::SeekingWater) {
            rate *= 0.3; // sharing a waterhole or a kill is a reason
        }
        if c.sp == TREX && o.sp == TREX {
            rate *= 2.0; // rexes keep to themselves
        }
        // an old rival gets under its skin sooner, the more so the more aggressive it is
        rate *= 1.0 + 0.1 * c.stat(AGG) * c.tie_of(o.id, Tie::Rival);
        c.irate = (c.irate + rate * dt).min(10.0);
        let better = c.tie_of(o.id, Tie::Better) > 0.0;
        // (one giving way to an animal that beat it sees that through, though its temper is already gone)
        if c.irate < 5.0 && !(better && c.state == State::Wary && c.flee_t > 0.0) {
            return false;
        }
        // two grown male T. rex are rivals: no shoving matches - fight it out or give way (females and
        // mixed pairs just keep their distance, and a male and a female may yet pair up)
        if c.sp == TREX && o.sp == TREX && c.is_adult() && o.is_adult() {
            if c.male && o.male && !matches!(c.state, State::SeekingMate | State::Courting) {
                return self.rex_face_rival(c, o, frac, false);
            }
            // females, or a male and a female: no squabbling - just give each other room
            c.state = State::Wary;
            c.flee_t = 5.0;
            c.fx = o.x;
            c.fy = o.y;
            c.irate = 0.0;
            let (px, py) = self.flee_point(c);
            c.tx = px;
            c.ty = py;
            *frac = 0.5;
            return true;
        }
        // Too fearsome to confront, or one it has lost to before? Back off instead, and keep backing off for a few seconds rather than
        // turning to square up to the next one in reach.
        let backing_off = c.state == State::Wary && c.flee_t > 0.0;
        // (a Troodon never squares up to anyone: it slips away)
        if backing_off || c.sp == TROO || better || gives_way(c, self.side_of(c), self.side_of(&o)) || (weighs_fights(c.sp) && fight_cost(c, &o) > stake(c)) {
            if !backing_off {
                c.flee_t = 3.0;
                c.fx = o.x;
                c.fy = o.y;
                if better {
                    // (it knows where it stands: no simmering, so it doesn't back off and return over and over)
                    c.irate = 0.0;
                }
            }
            c.state = State::Wary;
            let (px, py) = self.back_off_to(c);
            c.tx = px;
            c.ty = py;
            *frac = 0.5;
            return true;
        }
        c.state = State::Irate;
        c.irate_at = Some(o.id);
        c.tx = o.x;
        c.ty = o.y;
        *frac = 0.75;
        if c.vocal_cd <= 0.0 {
            c.vocal_cd = 5.0;
            c.heading = (o.y - c.y).atan2(o.x - c.x);
            self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 3.5);
        }
        if d < c.radius() + o.radius() + 8.0 {
            // shove / headbutt
            c.lunge_t = 0.35;
            c.irate = 0.0;
            self.stats.shoves += 1;
            // a full-strength blow (it was a quarter-strength shove); a contest, though, not a fight to
            // the death: it won't take the other below 15% of its health
            let dmg = c.damage() * blow_share(c.mass(), o.mass());
            let dmg = self.on_spy(o.id, c.sp, c.id, dmg);
            let ang = (o.y - c.y).atan2(o.x - c.x);
            self.fx(Fx::Shove, o.x, o.y, c.sp, ang, o.radius());
            self.hear(heard::SHOVE, o.x, o.y, c.sp);
            let retaliate = o.stat(AGG) > c.stat(AGG) + self.rng.range(0.0, 3.0);
            // point made: the shover turns and walks off rather than standing over the other
            let away = (c.y - o.y).atan2(c.x - o.x);
            c.state = State::Wandering;
            c.irate_at = None;
            c.tx = c.x + away.cos() * 320.0;
            c.ty = c.y + away.sin() * 320.0;
            c.wander_t = 10.0;
            let p = &mut self.creatures[j];
            // a display of temper, not a fight to the death
            let floor = p.max_health() * 0.15;
            if p.health > floor {
                p.health = (p.health - dmg).max(floor);
            }
            p.hurt_t = 0.4;
            // a heavy shove can still do lasting harm (a big body can break a small one's leg)
            // most shoves only bruise; about one in four leaves a real wound, and it never bleeds to death
            let ev = if self.rng.chance(0.25) { injure(&mut self.rng, p, c.radius(), dmg, By::Shove(c.sp as u8)) } else { None };
            p.bleed_t = p.bleed_t.min(((p.health - p.max_health() * 0.12) / 2.4).max(0.0));
            let mut phobic = false;
            // it may turn on the shover and fight it to the death; otherwise
            // (a beaten or crippled animal doesn't hit back: it gets clear)
            let turned = provoke(&mut self.rng, p, c);
            if turned {
            } else if retaliate && p.health > p.max_health() * 0.4 && p.injury_speed() >= 0.7 {
                p.irate = 6.0;
            } else {
                p.flee_t = 8.0;
                p.fx = c.x;
                p.fy = c.y;
                p.state = State::Fleeing;
                phobic = add_loss(p, c.sp);
                learn(p, c.id, c.sp, Tie::Better, bonds::TIE_LOST);
            }
            let (pid, psp) = (p.id, p.sp);
            if turned {
                self.note_vendetta(pid, psp, c.id, c.sp);
            }
            if let Some(ev) = ev {
                let msg = format!("{} {} in a scuffle with a {}", self.name_of(pid, psp), ev, c.def().name);
                self.push_log(msg, (230, 170, 120));
            }
            if phobic {
                let msg = format!("{} has become afraid of {}", self.name_of(pid, psp), c.def().name);
                self.push_log(msg, (200, 160, 220));
            }
        }
        true
    }

    /// Leaves torn loose by an eating animal at (x, y): a flurry now and then, and now and then some
    /// left lying on the ground about the plant (`r` sizes them, `spread` how far they fall).
    fn leaf_fx(&mut self, x: f32, y: f32, sp: usize, heading: f32, r: f32, spread: f32, rate: f32, dt: f32) {
        if self.quiet {
            return;
        }
        if self.rng.chance(rate * dt) {
            self.fx(Fx::Leaves, x, y, sp, heading, r);
        }
        if self.rng.chance(rate * 0.45 * dt) {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let d = self.rng.range(0.0, spread);
            let spin = self.rng.range(0.0, std::f32::consts::TAU);
            self.fx(Fx::LeafLitter, x + a.cos() * d, y + a.sin() * d, sp, spin, r.clamp(10.0, 26.0));
        }
    }

    fn nibble(&mut self, c: &mut Creature, dt: f32) {
        let mut out = Vec::new();
        self.plant_grid.query(c.x, c.y, 60.0, &mut out);
        for &pi in &out {
            let p = &mut self.plants[pi as usize];
            if p.kind < FISH && p.food > 1.0 && dist(c.x, c.y, p.x, p.y) < c.radius() + 40.0 {
                let take = (2.0 * dt).min(p.food);
                p.food -= take;
                let (px, py) = (p.x, p.y);
                let kind = p.kind;
                c.hunger = (c.hunger + take * 0.8 * digest(c.sp, kind)).min(100.0);
                self.stats.food_eaten += take;
                self.leaf_fx(px, py, c.sp, c.heading, c.radius(), 14.0, 0.5, dt);
                return;
            }
        }
    }

    fn herb_forage(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let def = c.def();
        let vision = c.vision() * 1.3;
        let radius = c.radius();
        let smart = c.stat(INT) / 10.0;
        if c.sp == BRACH {
            let mut out = Vec::new();
            self.tree_grid.query(c.x, c.y, vision, &mut out);
            let mut best: Option<(usize, f32)> = None;
            for &ti in &out {
                let t = &self.trees[ti as usize];
                // (worth walking to with a quarter of its foliage left - a tenth when hungry; once there it
                // browses on until only 8% is left, so it never takes one mouthful and moves on)
                let browsing = c.state == State::Grazing && dist(c.x, c.y, t.x, t.y) < radius + t.r + 14.0;
                let need = if browsing { (t.max * 0.08).max(4.0) } else { (t.max * if c.hunger < 35.0 { 0.1 } else { 0.25 }).max(8.0) };
                if t.foliage < need || shuns(c, t.x, t.y) {
                    continue;
                }
                let d = dist(c.x, c.y, t.x, t.y);
                let mut s = t.foliage * digest_tree(c.sp, t.kind) - d * 0.05;
                // stay with the tree it is browsing until it's mostly stripped
                if browsing {
                    s += 1000.0;
                }
                if c.state == State::Foraging && dist(t.x, t.y, c.tx, c.ty) < 8.0 {
                    s += 15.0;
                }
                if d < vision && best.map_or(true, |b| s > b.1) {
                    best = Some((ti as usize, s));
                }
            }
            if let Some((ti, _)) = best {
                let t = self.trees[ti];
                if dist(c.x, c.y, t.x, t.y) < radius + t.r + if c.state == State::Grazing { 14.0 } else { 10.0 } {
                    // (the player sits in it: spy_tree.rs)
                    if self.shakes_out(c, ti) {
                        return true;
                    }
                    if c.state != State::Grazing {
                        remember(c, t.x, t.y, 0);
                    }
                    let fam = familiarity(c, t.x, t.y, 0);
                    let take = (7.0 * HERB_BITE * c.calorie_mult() * fam * dt).min(self.trees[ti].foliage);
                    self.trees[ti].foliage -= take;
                    // (leaves flutter down from the crown and pile up round the trunk)
                    self.leaf_fx(t.x, t.y - t.r, c.sp, c.heading, t.r, t.r * 1.2, 2.6, dt);
                    // (conifers, the high browse, are a Brachiosaurus' staple: see species::digest_tree)
                    let gain = take * 0.9 * HERB_GAIN * digest_tree(c.sp, t.kind);
                    c.hunger = (c.hunger + gain).min(100.0);
                    c.thirst = (c.thirst + gain * c.food_quench()).min(100.0);
                    self.stats.food_eaten += take;
                    c.state = State::Grazing;
                    c.tx = c.x;
                    c.ty = c.y;
                    c.heading = (t.y - c.y).atan2(t.x - c.x);
                } else {
                    c.state = State::Foraging;
                    c.tx = t.x;
                    c.ty = t.y;
                    *frac = 0.4;
                }
                return true;
            }
        }
        let mut out = Vec::new();
        // already eating: look only at what is within reach first (the full search is costly)
        self.plant_grid.query(c.x, c.y, if c.state == State::Grazing { radius + 30.0 } else { vision }, &mut out);
        let mut best: Option<(usize, f32)> = None;
        let herd = c.group.and_then(|g| self.group_idx(g)).map(|gi| (self.groups[gi].cx, self.groups[gi].cy, self.leash(gi)));
        let omni = def.diet == Diet::Omni;
        // who else is grazing nearby (original crowd-aware grazing, L2289-2293)
        let mut near_ids = Vec::new();
        self.creature_grid.query(c.x, c.y, vision, &mut near_ids);
        let others: Vec<(f32, f32)> = near_ids
            .iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|o| o.alive && o.id != c.id && o.def().diet != Diet::Carn)
            .map(|o| (o.x, o.y))
            .collect();
        // An animal already eating stays with its plant until most of it is gone, instead of hopping to
        // a neighbour each time their scores leapfrog as one is grazed down; one walking to a plant
        // keeps to it unless something clearly better turns up.
        let edible = |p: &Plant| p.kind != FISH && (p.kind != CRAB || omni);
        let mut keep: Option<usize> = None;
        if c.state == State::Grazing {
            keep = out
                .iter()
                .map(|&pi| pi as usize)
                .filter(|&pi| {
                    let p = &self.plants[pi];
                    // (it eats on until the plant is nearly bare: 8% left, at least 2; but not in a place
                    // it has just learned is dangerous)
                    edible(p) && p.food > (p.max * 0.08).max(2.0) && dist(c.x, c.y, p.x, p.y) < radius + 18.0 && !shuns(c, p.x, p.y)
                })
                .max_by(|&a, &b| self.plants[a].food.partial_cmp(&self.plants[b].food).unwrap());
        }
        // A plant is only worth walking to with a fair meal left on it - a quarter of its fill (a tenth
        // when hungry) and at least 4. This is well above the point it stops eating, so it never walks to
        // a plant, takes one bite and wanders off to the next (which starved animals among stripped bushes).
        let worth = if c.hunger < 35.0 { 0.1 } else { 0.25 };
        // hunters in sight make the plants near them much less inviting (less so when it is starving)
        let threats = if keep.is_none() { self.seen_predators(c, vision) } else { Vec::new() };
        let risk_k = if c.hunger < 22.0 { 0.3 } else { 1.0 };
        for &pi in &out {
            if keep.is_some() {
                break;
            }
            let p = &self.plants[pi as usize];
            if p.food < (p.max * worth).max(4.0) || !edible(p) || (!omni && shuns(c, p.x, p.y)) {
                continue;
            }
            let d = dist(c.x, c.y, p.x, p.y);
            if d > vision {
                continue;
            }
            // clever grazers also prefer healthy (fast-regrowing) patches over worn ones
            let mut s = p.food - d * 0.04 + smart * p.vigor * 8.0;
            // each kind looks for the plants it digests best, in the country it lives in (wave 1: see
            // species::digest and species::habitat; Psittacosaurus have their own jungle-floor rule below)
            s += (digest(c.sp, p.kind) - 1.0) * 60.0;
            if c.sp != PSIT {
                s += habitat(c.sp, self.terrain.biome_at(p.x, p.y), self.season(), false, false) * 14.0;
            }
            if c.state == State::Foraging && dist(p.x, p.y, c.tx, c.ty) < 8.0 {
                s += 15.0; // the plant it's already heading for
            }
            // a plant another grazer is already standing at is less attractive, so meadows spread out
            let crowd = others.iter().filter(|o| dist(o.0, o.1, p.x, p.y) < 48.0).count() as f32;
            s -= crowd * 10.0;
            for t in &threats {
                let dp = dist(p.x, p.y, t.x, t.y);
                if dp < t.berth * 1.3 {
                    s -= (60.0 + (t.berth * 1.3 - dp) * 0.3) * risk_k;
                }
            }
            // with hunters about, a clever grazer feeds where it is hidden: in cover it is seen only from
            // half as far
            if !threats.is_empty() && self.in_cover(p.x, p.y) {
                s += (c.stat(INT) - 3.0).max(0.0) * 5.0;
            }
            // Psittacosaurus browse the low ferns, berries and cycads of the jungle floor and river
            // margins, under cover; open plains are Dryosaurus country
            if c.sp == PSIT {
                s += match self.terrain.biome_at(p.x, p.y) {
                    Biome::Jungle | Biome::River => 18.0,
                    Biome::Plains => -15.0,
                    _ => 0.0,
                };
                if self.in_cover(p.x, p.y) {
                    s += 10.0;
                }
            }
            if let Some((hx, hy, leash)) = herd {
                let dh = dist(p.x, p.y, hx, hy);
                // (a sociable one feeds closer in, on what the others have left; a loner ranges wider)
                let close = 1.0 + 0.6 * c.lean(SOC);
                s -= dh * 0.05 * close; // stay with the herd (was 0.03)
                // and plants beyond the edge of the herd are hardly worth the walk: safety lies in
                // numbers (a thoughtful animal weighs that more)
                // (hunger loosens the bond: below hunger 25 it forages wherever the food is)
                if dh > leash {
                    s -= (dh - leash) * close * (0.12 + 0.02 * c.stat(INT)) * ((c.hunger - 25.0) / 45.0).clamp(0.0, 1.0);
                }
            }
            if best.map_or(true, |b| s > b.1) {
                best = Some((pi as usize, s));
            }
        }
        if let Some(pi) = keep {
            best = Some((pi, 0.0));
        }
        if let Some((pi, _)) = best {
            let p = self.plants[pi];
            if dist(c.x, c.y, p.x, p.y) < radius + if keep.is_some() { 18.0 } else { 14.0 } {
                if c.state != State::Grazing {
                    remember(c, p.x, p.y, 0); // a meal found: remember the meadow
                }
                // grazing a familiar meadow goes better (knows the best patches)
                let rate = (3.0 + def.base_radius * 0.25) * HERB_BITE * familiarity(c, p.x, p.y, 0);
                let take = (rate * dt).min(self.plants[pi].food);
                self.plants[pi].food -= take;
                self.leaf_fx(p.x, p.y, c.sp, c.heading, radius, radius + 10.0, 2.0, dt);
                let gain = take * 1.1 * HERB_GAIN * digest(c.sp, p.kind);
                if (p.kind as usize) < PLANT_KINDS {
                    self.probe.plant_eaten[c.sp][p.kind as usize] += take;
                }
                c.hunger = (c.hunger + gain).min(100.0);
                // (leaves, fruit and shellfish hold water: dry-country animals get much more of what
                // they need from their food - see species::food_water)
                c.thirst = (c.thirst + gain * c.food_quench()).min(100.0);
                self.stats.food_eaten += take;
                c.state = State::Grazing;
                c.tx = c.x;
                c.ty = c.y;
                c.heading = (p.y - c.y).atan2(p.x - c.x);
            } else {
                c.state = State::Foraging;
                c.tx = p.x;
                c.ty = p.y;
                *frac = 0.4;
            }
            return true;
        }
        // nothing in sight: a hungry loner (or a starving herd member) heads for a remembered meadow
        if c.group.is_none() || c.hunger < 35.0 {
            if let Some(s) = best_spot(c, 0) {
                if dist(c.x, c.y, s.x, s.y) > if c.state == State::Foraging { 150.0 } else { 500.0 } {
                    c.state = State::Foraging;
                    c.tx = s.x;
                    c.ty = s.y;
                    *frac = 0.45;
                    return true;
                }
            }
        }
        // still nothing, and getting hungry: it follows its nose to the nearest food further off (any
        // plant - or, for a Brachiosaurus, any tree - with a little left), out to HERB_SEARCH x its sight
        if c.hunger < 45.0 && !omni {
            // (a curious one casts about up to 35% further, an incurious one less)
            let far = (c.vision() * HERB_SEARCH).min(2400.0) * (1.0 + 0.35 * c.lean(CUR));
            let mut out = Vec::new();
            let mut best: Option<(f32, f32, f32)> = None;
            if c.sp == BRACH {
                self.tree_grid.query(c.x, c.y, far, &mut out);
                for &ti in &out {
                    let t = &self.trees[ti as usize];
                    let d = dist(c.x, c.y, t.x, t.y);
                    if t.foliage >= (t.max * 0.08).max(4.0) && d < far && !shuns(c, t.x, t.y) && best.map_or(true, |b| d < b.2) {
                        best = Some((t.x, t.y, d));
                    }
                }
                out.clear();
            }
            self.plant_grid.query(c.x, c.y, far, &mut out);
            for &pi in &out {
                let p = &self.plants[pi as usize];
                let d = dist(c.x, c.y, p.x, p.y);
                if edible(p) && p.food >= (p.max * 0.08).max(3.0) && d < far && !shuns(c, p.x, p.y) && best.map_or(true, |b| d < b.2) {
                    best = Some((p.x, p.y, d));
                }
            }
            if let Some((x, y, _)) = best {
                c.state = State::Foraging;
                c.tx = x;
                c.ty = y;
                *frac = if c.hunger < 20.0 { 0.7 } else { 0.55 };
                return true;
            }
        }
        // and when there is truly nothing about, it lives on rough forage as it wanders
        let roughing = c.state == State::Foraging && c.hunger < 39.0;
        if !omni && (c.hunger < 30.0 || roughing) && self.rough_forage(c) {
            if c.wander_t <= 0.0 || dist(c.x, c.y, c.tx, c.ty) < 30.0 {
                let (x, y) = self.near_point_land(c.x, c.y, 300.0);
                c.tx = x;
                c.ty = y;
                c.wander_t = 6.0;
            }
            c.state = State::Foraging;
            *frac = 0.3;
            return true;
        }
        false
    }

    /// Whether a plant-eater can live on rough forage (coarse grass, twigs, fallen leaves) where it is:
    /// on land, and not blind or crippled (it can't find or reach any). The cropping itself is done
    /// with its metabolism (see update_creature).
    fn rough_forage(&self, c: &Creature) -> bool {
        c.def().diet == Diet::Herb && c.eyes_lost < 2 && c.injury_speed() >= 0.35 && self.terrain.water_at(c.x, c.y) == Water::None
    }

    fn omni_forage(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let radius = c.radius();
        let vision = c.vision();
        // Nest raiding. Nests are smelled from far off (2.5x sight, more with Alertness). A raider
        // shadows a guarded nest from cover and darts in only when the guard is asleep, has wandered
        // off, or is looking the other way; it snatches an egg and runs. A bold one (Aggression 8+)
        // just goes for it. An alert sleeping guard may wake as it creeps close.
        let smell = vision * (2.2 + 0.06 * c.stat(ALE));
        let mut best: Option<(usize, f32)> = None;
        // eggs are a treat for when it is properly hungry (under 60); otherwise it grazes
        // (a Struthiomimus, mostly a plant- and seed-eater, takes eggs only when really hungry, under 35)
        let egg_hungry = c.hunger < if c.sp == STRU { 35.0 } else { 60.0 } || c.state == State::RaidingNest;
        for (ni, n) in self.nests.iter().enumerate() {
            if !egg_hungry {
                break;
            }
            if n.sp == c.sp || n.eggs == 0 {
                continue;
            }
            // a hunter's nest is only robbed when its parent is nowhere near
            if SPECIES[n.sp].diet == Diet::Carn && self.get(n.mother).map_or(false, |m| dist(m.x, m.y, n.x, n.y) < 450.0) {
                continue;
            }
            let d = dist(c.x, c.y, n.x, n.y);
            if d < smell && best.map_or(true, |b| d < b.1) && self.can_get_to(c, n.x, n.y) {
                best = Some((ni, d));
            }
        }
        if let Some((ni, d)) = best {
            let n = self.nests[ni];
            let guard = self.get(n.mother).filter(|m| dist(m.x, m.y, n.x, n.y) < 160.0).copied();
            let (safe, guard_id) = match guard {
                None => (true, None),
                Some(g) => {
                    let asleep = g.state == State::Sleeping;
                    let to_me = (c.y - g.y).atan2(c.x - g.x);
                    let mut look = (to_me - g.heading).abs() % std::f32::consts::TAU;
                    if look > std::f32::consts::PI {
                        look = std::f32::consts::TAU - look;
                    }
                    let watching = !asleep && look < 1.4 && dist(g.x, g.y, c.x, c.y) < g.vision();
                    // creeping up on a sleeping guard: an alert one may wake
                    if asleep && d < 220.0 && self.rng.chance(0.03 * g.stat(ALE) * dt) {
                        if let Some(&gi) = self.index.get(&g.id) {
                            let gm = &mut self.creatures[gi];
                            gm.sleep_t = 0.0;
                            gm.rouse_t = 6.0;
                            gm.irate = 10.0;
                            gm.state = State::GuardingNest;
                        }
                    }
                    (!watching, Some(g.id))
                }
            };
            // (it picks its moment, and once it is nearly there it goes through with it)
            let dashing = c.state == State::RaidingNest;
            let go = safe && (dashing || c.state != State::Stalking || self.rng.chance(0.5 * dt));
            if go || (dashing && d < 170.0) || c.stat(AGG) >= 8.0 {
                c.state = State::RaidingNest;
                if d < radius + 12.0 {
                    if c.attack_cd <= 0.0 {
                        self.nests[ni].eggs -= 1;
                        c.hunger = (c.hunger + 35.0).min(100.0);
                        self.stats.food_eaten += 35.0;
                        c.attack_cd = 3.0;
                        c.lunge_t = 0.3;
                        let name = SPECIES[n.sp].name;
                        let msg = format!("{} stole an egg from a {} nest", self.name_of(c.id, c.sp), name);
                        self.push_log(msg, (245, 196, 81));
                        self.stories.egg_stolen(n.mother, c);
                        if let Some(gid) = guard_id {
                            if let Some(&gi) = self.index.get(&gid) {
                                let g = &mut self.creatures[gi];
                                g.irate = 10.0;
                                g.sleep_t = 0.0;
                            }
                        }
                        // and off with it
                        c.state = State::Fleeing;
                        c.flee_t = 5.0;
                        c.fx = n.x;
                        c.fy = n.y;
                        let (px, py) = self.flee_point(c);
                        c.tx = px;
                        c.ty = py;
                        *frac = 1.0;
                        return true;
                    }
                    c.tx = c.x;
                    c.ty = c.y;
                } else {
                    c.tx = n.x;
                    c.ty = n.y;
                    *frac = 1.0; // a dash
                }
                return true;
            }
            // watched: lurk out of the guard's reach, in cover if there is any, and wait
            c.state = State::Stalking;
            let ang = (c.y - n.y).atan2(c.x - n.x);
            let (lx, ly) = (n.x + ang.cos() * 260.0, n.y + ang.sin() * 260.0);
            let mut out = Vec::new();
            self.cover_grid.query(lx, ly, 110.0, &mut out);
            let spot = out.iter().map(|&i| self.cover[i as usize]).find(|cv| dist(cv.x, cv.y, n.x, n.y) > 180.0).map(|cv| (cv.x, cv.y)).unwrap_or((lx, ly));
            c.tx = spot.0;
            c.ty = spot.1;
            *frac = 0.45;
            return true;
        }
        // No nest about: shadow a herd of plant-eaters (where nests will be), grazing near it.
        if c.sp == OVI && c.hunger > 45.0 {
            let herd = self
                .groups
                .iter()
                .filter(|g| SPECIES[g.sp].diet == Diet::Herb && g.count >= 3 && dist(c.x, c.y, g.cx, g.cy) < 2600.0)
                .min_by(|a, b| dist(c.x, c.y, a.cx, a.cy).partial_cmp(&dist(c.x, c.y, b.cx, b.cy)).unwrap())
                .map(|g| (g.cx, g.cy));
            if let Some((hx, hy)) = herd {
                // (it sets off once 600 away and keeps going until within 340, so it doesn't dither)
                if dist(c.x, c.y, hx, hy) > if c.state == State::TrackingHerd { 340.0 } else { 600.0 } {
                    let ang = (c.y - hy).atan2(c.x - hx);
                    c.state = State::TrackingHerd;
                    c.tx = hx + ang.cos() * 340.0;
                    c.ty = hy + ang.sin() * 340.0;
                    *frac = 0.5;
                    return true;
                }
            }
        }
        if let Some((ci, d)) = self.nearest_carcass(c.x, c.y, vision) {
            let k = self.carcasses[ci];
            c.state = State::Feeding;
            if d < radius + 16.0 {
                let take = (4.0 * dt).min(self.carcasses[ci].meat);
                self.carcasses[ci].meat -= take;
                c.hunger = (c.hunger + take * 1.2).min(100.0);
                c.thirst = (c.thirst + take * 1.2 * c.food_quench()).min(100.0);
                self.stats.food_eaten += take;
                self.probe.carrion.eats(c, take);
                c.tx = c.x;
                c.ty = c.y;
            } else {
                c.tx = k.x;
                c.ty = k.y;
                *frac = 0.55;
            }
            return true;
        }
        if self.herb_forage(c, dt, frac) {
            return true;
        }
        // (wave 1) no eggs, carrion or plants in reach: work a small-game colony if one is near
        eats_small_game(c.sp) && c.hunger < 80.0 && self.small_game_hunt(c, dt, frac)
    }

    /// The nearest carcass this animal will eat: its own species' only when it is hungry (under 40).
    fn nearest_carcass_for(&self, c: &Creature, r: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, k) in self.carcasses.iter().enumerate() {
            if k.sp == c.sp && c.hunger >= 40.0 {
                continue;
            }
            let d = dist(c.x, c.y, k.x, k.y);
            if d < r && k.meat > 1.0 && best.map_or(true, |b| d < b.1) && self.can_get_to(c, k.x, k.y) {
                best = Some((i, d));
            }
        }
        best
    }

    fn nearest_carcass(&self, x: f32, y: f32, r: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, k) in self.carcasses.iter().enumerate() {
            let d = dist(x, y, k.x, k.y);
            if d < r && k.meat > 1.0 && best.map_or(true, |b| d < b.1) {
                best = Some((i, d));
            }
        }
        best
    }

    /// Is any valid prey within `r`?
    fn prey_within(&self, c: &Creature, r: f32) -> bool {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, r, &mut near);
        near.iter().any(|&j| {
            let o = &self.creatures[j as usize];
            dist(c.x, c.y, o.x, o.y) < r && self.valid_prey(c, o, false) && self.can_get_to(c, o.x, o.y)
        })
    }

    /// Baryonyx fishing (original L2042-2076): head for the nearest fish shoal or crab within 1350 and
    /// eat it down (18/s of a 100 stock there, about 7/s of a 40 stock here); nothing left, go to water.
    fn bary_fish(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        let radius = c.radius();
        // Carrion lying in or beside the water is worth more than fish: it scavenges that first,
        // unless a mightier animal is already feeding there.
        let mut best_k: Option<(usize, f32)> = None;
        for (ki, k) in self.carcasses.iter().enumerate() {
            let d = dist(c.x, c.y, k.x, k.y);
            if k.meat < 5.0 || d > 1500.0 || best_k.map_or(false, |b| d >= b.1) || !self.can_get_to(c, k.x, k.y) {
                continue;
            }
            let by_water = self.terrain.water_at(k.x, k.y) != Water::None || self.nearest_water(k.x, k.y, false).map_or(false, |w| w.2 < 260.0);
            if by_water {
                best_k = Some((ki, d));
            }
        }
        if let Some((ki, d)) = best_k {
            let k = self.carcasses[ki];
            let guarded = self.creatures.iter().any(|o| o.alive && o.id != c.id && o.state == State::Feeding && dist(o.x, o.y, k.x, k.y) < 140.0 && gives_way(c, self.side_of(c), self.side_of(o)));
            if !guarded {
                c.state = State::Feeding;
                c.target_id = None;
                if d < radius + 22.0 {
                    let take = (12.0 * dt).min(self.carcasses[ki].meat);
                    self.carcasses[ki].meat -= take;
                    if self.rng.chance(1.4 * dt) {
                        let a = (k.y - c.y).atan2(k.x - c.x);
                        self.fx(Fx::BloodSpray, k.x, k.y, c.sp, a, radius);
                    }
                    c.hunger = (c.hunger + take * 1.3).min(100.0);
                    self.stats.food_eaten += take;
                    self.probe.carrion.eats(c, take);
                    c.tx = c.x;
                    c.ty = c.y;
                } else {
                    c.tx = k.x;
                    c.ty = k.y;
                    *frac = 0.6;
                }
                return true;
            }
        }
        let mut out = Vec::new();
        self.plant_grid.query(c.x, c.y, 1350.0, &mut out);
        let mut best: Option<(usize, f32)> = None;
        for &pi in &out {
            let p = &self.plants[pi as usize];
            // (a river can run on under a harbour shed: no use to one that can't get in)
            if p.kind < FISH || p.food < p.max * 0.14 || !self.can_get_to(c, p.x, p.y) {
                continue;
            }
            let d = dist(c.x, c.y, p.x, p.y);
            // (the shoal it is making for already, unless another is a good deal nearer)
            let d = if c.state == State::Fishing && (c.tx, c.ty) == (p.x, p.y) { d * 0.7 } else { d };
            if d < 1350.0 && best.map_or(true, |b| d < b.1) {
                best = Some((pi as usize, d));
            }
        }
        if let Some((pi, _)) = best {
            let p = self.plants[pi];
            let d = dist(c.x, c.y, p.x, p.y);
            let was_eating = c.state == State::Fishing && c.speed_now < 3.0;
            c.state = State::Fishing;
            if d < radius + 24.0 {
                if !was_eating {
                    remember(c, p.x, p.y, 2);
                }
                // (9/s now, was 7.2: a hungry Baryonyx soon empties a pool)
                let take = (9.0 * familiarity(c, p.x, p.y, 2) * dt).min(self.plants[pi].food);
                self.plants[pi].food -= take;
                c.hunger = (c.hunger + take * 1.2).min(100.0);
                c.thirst = (c.thirst + take * 0.8).min(100.0);
                self.stats.food_eaten += take;
                self.stats.fish_eaten += take;
                c.tx = c.x;
                c.ty = c.y;
                if self.rng.chance(0.6 * dt) {
                    self.fx(Fx::Splash, c.x, c.y, c.sp, 0.0, radius * 2.0);
                }
            } else {
                c.tx = p.x;
                c.ty = p.y;
                *frac = 0.5;
            }
            return true;
        }
        // nothing nearby: head for a remembered fishing spot (once there it fishes around it for a
        // while; only roaming well away sends it back)
        if let Some(s) = best_spot(c, 2) {
            if dist(c.x, c.y, s.x, s.y) > if c.state == State::Foraging { 150.0 } else { 500.0 } {
                c.state = State::Foraging;
                c.tx = s.x;
                c.ty = s.y;
                *frac = 0.5;
                return true;
            }
        }
        if let Some((wx, wy, d)) = self.nearest_water(c.x, c.y, true) {
            if d > if c.state == State::Foraging { 60.0 } else { 220.0 } {
                c.state = State::Foraging;
                c.tx = wx;
                c.ty = wy;
                *frac = 0.45;
                return true;
            }
        }
        false
    }

    /// Which prey a hunter will take: the original rules (L1710-1727) plus very aggressive packs
    /// tackling adult Ankylosaurus.
    fn valid_prey(&self, c: &Creature, o: &Creature, pack_hunt: bool) -> bool {
        if !o.alive || o.sp == c.sp || c.is_phobic(o.sp) || ((self.spared || self.decoy.is_some()) && self.is_spy(o.id)) {
            return false;
        }
        // how the hunter's side (the pack, on a pack hunt) measures up to this animal
        let odds = if pack_hunt { self.side_of(c) } else { c.might() } / o.might().max(0.1);
        let agg = c.stat(AGG);
        let small = o.radius() < c.radius() * 0.8 && o.def().diet != Diet::Carn;
        let mut ok = match c.sp {
            // T. rex take any plant-eater; a Brachiosaurus when it is young, weak, cut off from its pod,
            // or the rex is hungry and bold
            // (a Psittacosaurus is a mouthful hardly worth a grown rex's chase: it goes after one only
            // when hungry, as it does Troodon. A young rex, still quick and small, takes them readily:
            // young tyrannosaurs hunted small game their parents passed over.)
            TREX => (o.def().diet == Diet::Herb
                && (o.sp != PSIT || c.hunger < 40.0 || c.growth() < 0.5)
                // (wave 2) a sheep-sized Protoceratops likewise: a grown rex bothers with one only when hungry
                && (o.sp != PROTO || c.hunger < 40.0 || c.growth() < 0.5)
                && (o.sp != BRACH || o.growth() < 0.72 || o.health < o.max_health() * 0.7 || self.brach_isolated(o) || (c.hunger < 35.0 && agg >= 6.0))) || (o.sp == OVI && c.hunger < 32.0) || (o.sp == TROO && c.hunger < 40.0)
                // (wave 2) a Struthiomimus only when hungry: it is far too quick for a grown rex to run down
                || (o.sp == STRU && c.hunger < 40.0),
            // packs take on anything: a pack hunt brings down adult Brachiosaurus and Ankylosaurus too
            // (wave 2: Protoceratops and Struthiomimus too; Triceratops as Ankylosaurus)
            // (wave 3: Pachycephalosaurus as Protoceratops; Stegosaurus as Triceratops)
            DEINO => matches!(o.sp, DRYO | PARA | OVI | TROO | PSIT | PROTO | STRU | PACH) || (matches!(o.sp, ANKY | BRACH | TRIC | STEG) && (o.growth() < 0.65 || pack_hunt)),
            // Baryonyx: anything clearly smaller than itself that isn't a hunter
            BARY => matches!(o.sp, DRYO | PARA | OVI | TROO | PSIT | PROTO | STRU | PACH) || (small && o.sp != ANKY),
            // Utahraptor: medium plant-eaters above all, smaller game, and young giants; a band takes on a
            // grown giant only when it is in trouble - hurt, lamed or bogged down (at the Stikes Quarry,
            // Utahraptor of all ages lie with an iguanodont mired in quicksand: Kirkland et al. 2016)
            UTAH => matches!(o.sp, DRYO | PARA | OVI | TROO | PSIT | PROTO | STRU | PACH) || (matches!(o.sp, ANKY | BRACH | TRIC | STEG) && (o.growth() < 0.6 || (pack_hunt && self.in_trouble(o)))) || (o.sp == DEINO && o.growth() < 0.6 && c.hunger < 30.0),
            // Velociraptor: small, quick game - Dryosaurus, Psittacosaurus, Oviraptor and Troodon - and
            // the young of the bigger plant-eaters; a full pack will also try a Parasaurolophus
            // (wave 2: and Protoceratops, its old sparring partner from the Djadokhta dunes, and young
            // Struthiomimus)
            VELO => matches!(o.sp, DRYO | OVI | TROO | PSIT | PROTO)
                || (o.def().diet == Diet::Herb && !matches!(o.sp, ANKY | BRACH | TRIC | STEG) && o.growth() < 0.45)
                || (o.sp == STRU && (o.growth() < 0.6 || pack_hunt))
                // (wave 3) a Pachycephalosaurus is too big and too hard-headed for a Velociraptor alone
                || (o.sp == PACH && (o.growth() < 0.6 || pack_hunt))
                || (pack_hunt && o.sp == PARA && (c.hunger < 45.0 || o.health < o.max_health() * 0.6)),
            // Troodon only when desperate, and only small things
            TROO => c.hunger < 25.0 && (o.radius() < c.radius() * 1.15 || o.growth() < 0.5) && o.def().diet != Diet::Carn && o.sp != ANKY,
            // (wave 2) Deinosuchus: whatever comes to the water and isn't a grown giant (see carn_hunt: it
            // must be in the water, drinking, or right at the edge)
            DSUC => (o.sp != BRACH || o.growth() < 0.7) && (!o.is_carn() || o.radius() < c.radius() * 0.8),
            // (wave 3) Carnotaurus: mid-sized plant-eaters it can run down on open ground - Dryosaurus,
            // Parasaurolophus, Protoceratops, Pachycephalosaurus, Psittacosaurus - small game such as
            // Oviraptor and Troodon, and the young of the giants; a Struthiomimus, quicker still, only when
            // hungry
            CARN => matches!(o.sp, DRYO | PARA | PROTO | PACH | PSIT | OVI | TROO)
                || (matches!(o.sp, ANKY | BRACH | TRIC | STEG) && o.growth() < 0.55)
                || (o.sp == STRU && (c.hunger < 45.0 || o.growth() < 0.6)),
            _ => false,
        };
        // Whatever its tastes, a hunter leaves alone what is too mighty for it (Jon, 22 Dec 2026): fearsomeness
        // and weight against its own, its boldness and its hunger.
        ok = ok && odds >= odds_wanted(c);
        // Nor does it pick a fight with a sound, grown giant unless its side is far the mightier or it is close
        // to starving: the meal isn't worth its life while there is easier game about.
        if armoured(o) && o.growth() > 0.65 && c.hunger > 25.0 && !self.in_trouble(o) && c.committed_to != Some(o.id) {
            ok = ok && odds >= GIANT_ODDS;
        }
        // A hungry predator (under 30) turns on a weakened predator - hurt, badly wounded or lamed, and
        // less mighty than itself - even one of its own kind, as long as it isn't a pack-mate.
        // Hungry predators turn on other predators: under 45, a weakened or clearly smaller one of
        // another species; under 40, a weakened one of its own kind; desperate (under 20), any it
        // can take - its own kind included - as long as it is no mightier than itself. Never a
        // pack-mate.
        if !ok && c.is_carn() && c.sp != TROO && o.is_carn() && (c.group.is_none() || o.group != c.group) {
            let weak = o.health < o.max_health() * 0.5 || o.wound_serious > 0.0 || o.broken_leg > 0.0 || o.lost_limb;
            let smaller = o.radius() < c.radius() * 0.85;
            ok = if c.hunger < 20.0 {
                // (a crippled one on the same terms as any other quarry)
                odds >= if weak { odds_wanted(c) } else { 0.9 }
            } else if o.sp != c.sp && c.hunger < 45.0 {
                (weak || smaller) && odds > 1.0
            } else if o.sp == c.sp && c.hunger < 40.0 {
                weak && odds > 1.0
            } else {
                false
            };
        }
        // Raptors know which giants cost more than they are worth: unless close to starving, they leave alone a sound,
        // grown Ankylosaurus (one swing of its club can kill a Deinonychus) and a young giant with a grown one beside it.
        if ok && matches!(c.sp, DEINO | UTAH) && matches!(o.sp, ANKY | BRACH | TRIC | STEG) && c.hunger > 25.0 && c.committed_to != Some(o.id) && !self.in_trouble(o) {
            ok = if armoured(o) { o.sp != ANKY } else { !self.guarded(o) };
        }
        // fractured or weakened hunters leave Ankylosaurus alone
        if o.sp == ANKY && (c.fracture_t > 0.0 || c.health < c.max_health() * 0.55) {
            ok = false;
        }
        // (no sparing of scarce species: hunters take prey however few of its kind are left)
        ok
    }

    /// An animal that can't put up its usual fight: badly hurt, lamed or bogged down in water.
    fn in_trouble(&self, o: &Creature) -> bool {
        o.health < o.max_health() * 0.6 || o.wound_serious > 0.0 || o.broken_leg > 0.0 || o.lost_limb || o.depth > 0.3
    }

    /// A young giant with a sound, grown one of its kind awake within 250, ready to come to its defence.
    fn guarded(&self, o: &Creature) -> bool {
        let mut near = Vec::new();
        self.creature_grid.query(o.x, o.y, 250.0, &mut near);
        near.iter().map(|&j| &self.creatures[j as usize]).any(|b| {
            b.alive && b.id != o.id && b.sp == o.sp && armoured(b) && b.state != State::Sleeping && dist(b.x, b.y, o.x, o.y) < 250.0 && !self.in_trouble(b)
        })
    }

    /// A Brachiosaurus with no other of its kind within 450: cut off from its pod.
    fn brach_isolated(&self, o: &Creature) -> bool {
        let mut near = Vec::new();
        self.creature_grid.query(o.x, o.y, 450.0, &mut near);
        !near.iter().any(|&j| {
            let b = &self.creatures[j as usize];
            b.alive && b.id != o.id && b.sp == BRACH && dist(b.x, b.y, o.x, o.y) < 450.0
        })
    }

    /// Where a sneaking hunter means to break into its charge - its own judgment of how close it can
    /// creep before `prey` notices it, off by its misjudgment - and how far its burst can carry it onto
    /// the prey before the prey gets away (prey taking half a second to react).
    fn charge_plan(&self, c: &Creature, prey: &Creature, d: f32) -> (f32, f32) {
        let mut ghost = *c;
        ghost.state = State::Sneaking;
        ghost.speed_now = c.def().max_speed; // (judged as it would be creeping, not holding still)
        let notice = self.notice_range(prey, &ghost, d);
        let reach = c.radius() + prey.radius() + 18.0;
        let charge_d = (notice * (1.0 + c.judge_err) * 1.12 + 12.0).max(reach + if self.sunk(c) { WATER_LUNGE } else { 8.0 });
        let v_h = c.def().max_speed * c.speed_mult() * (0.6 + 0.4 * c.growth()) * 1.18 * self.charge_burst(c);
        let v_p = prey.def().max_speed * prey.speed_mult() * (0.6 + 0.4 * prey.growth()) * self.water_factor(prey);
        let catch_d = (v_h - v_p).max(0.0) * charge_secs(c) + v_p * 0.5 + reach;
        (charge_d, catch_d)
    }

    /// Whether prey is going about its business unaware of danger.
    fn prey_unaware(&self, o: &Creature) -> bool {
        if self.is_spy(o.id) {
            return self.spy_unaware();
        }
        if matches!(o.state, State::Fleeing | State::Wary | State::Defending | State::Mobbing | State::Vendetta) || o.flee_t > 0.0 {
            return false;
        }
        match o.group.and_then(|g| self.group_idx(g)) {
            Some(gi) => self.groups[gi].alarm_t <= 0.0,
            None => true,
        }
    }

    /// How easy a mark looks: young, old, hurt, bleeding, distracted, straying from its herd, unaware.
    fn opportunity(&self, o: &Creature) -> f32 {
        let mut s = 0.0;
        if o.growth() < 1.0 {
            s += 220.0;
        }
        if o.is_elder() {
            s += 120.0;
        }
        if o.health < o.max_health() * 0.6 {
            s += 200.0;
        }
        if o.bleed_t > 0.0 {
            s += 260.0;
        }
        if matches!(o.state, State::Drinking | State::Grazing | State::Resting | State::Courting | State::Feeding) {
            s += 150.0;
        }
        if o.state == State::Sleeping {
            s += 220.0; // a sleeper is the easiest mark of all
        }
        if o.fatigue > 82.0 {
            s += 100.0; // too tired to run well
        }
        let isolated = match o.group.and_then(|g| self.group_idx(g)) {
            Some(gi) => self.groups[gi].count <= 1 || dist(o.x, o.y, self.groups[gi].cx, self.groups[gi].cy) > 250.0,
            None => true,
        };
        if isolated {
            s += 250.0;
        }
        if !self.prey_unaware(o) {
            s -= 350.0;
        }
        s
    }

    fn carn_hunt(&mut self, c: &mut Creature, dt: f32, frac: &mut f32, group: Option<usize>) -> bool {
        // (one too far off to hear its pack's call to hunt the player hunts for itself: spy.rs)
        let group = group.filter(|&gi| !self.out_of_call(c, gi));
        let def = c.def();
        let radius = c.radius();
        let vision = c.vision() * self.vision_mult();
        let agg = c.stat(AGG);
        // Carcass first, unless a mightier animal (or pack) that it won't stand up to is feeding there: a
        // T. rex is left to its meal by everything but another T. rex. Its own kind's
        // carcass only when hungry (under 40).
        // (raptors with a patrol about leave the meat for later, unless they are really hungry: ambush.rs)
        let raids = c.hunger > spy::commando::ambush::EATS_FIRST && self.wants_patrol(c);
        if let Some((ci, d)) = self.nearest_carcass_for(c, vision * 1.5).filter(|_| !raids) {
            if !self.carcass_taken(c, ci) {
                self.feed_on(c, ci, d, dt, frac, true);
                return true;
            }
        }
        if c.hunt_rest > 0.0 {
            return false;
        }
        // (Velociraptor packs work the way Deinonychus packs do, only tighter and on smaller game)
        let is_deino = c.sp == DEINO || c.sp == VELO;
        // Deinonychus and Utahraptor hunt in packs (Utahraptor bands hold together more loosely)
        let is_pack = pack_raptor(c.sp);
        let pack_size = group.map_or(1, |gi| self.groups[gi].count);
        // a coordinated pack hunt in progress?
        let pack_target = if is_pack { group.and_then(|gi| self.groups[gi].hunt_target).filter(|&id| self.get(id).is_some()) } else { None };
        let pack_hunt = pack_target.is_some();
        // a hunter that has drawn blood keeps its quarry even if it would not pick it now
        // (and a quarry it is already after stays fair game while its hunger is within 8 of the mark
        // that made it so - else a hunter flicks between the chase and other things as it crosses it)
        let mut target = c.target_id.filter(|&id| {
            self.get(id).map_or(false, |o| {
                (c.committed_to == Some(id) && !c.is_phobic(o.sp)) || self.valid_prey(c, o, pack_hunt) || {
                    let mut h = *c;
                    h.hunger -= 8.0;
                    self.valid_prey(&h, o, pack_hunt)
                }
            })
        });
        if pack_hunt {
            target = pack_target;
        }
        // how far from its pack a Deinonychus or Velociraptor will go after prey on its own
        let leash = if close_pack(c.sp) && !pack_hunt && pack_size >= 2 {
            group.map(|gi| (self.groups[gi].cx, self.groups[gi].cy, if c.sp == VELO { 480.0 } else { 620.0 }))
        } else {
            None
        };
        if target.is_none() {
            let hungry = c.hunger < 60.0;
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, vision, &mut near);
            let mut best: Option<(u32, f32)> = None;
            for &j in &near {
                let o = self.creatures[j as usize];
                // a pack of 3+ Deinonychus or 2+ Utahraptor will try anything; even a pair of Deinonychus
                // will go for a Brachiosaurus cut off from its pod
                let could_pack = is_pack && (pack_size >= if is_deino { 3 } else { 2 } || (is_deino && pack_size >= 2 && c.hunger > 35.0 && o.sp == BRACH && self.brach_isolated(&o)));
                if !self.valid_prey(c, &o, could_pack) {
                    continue;
                }
                let d = dist(c.x, c.y, o.x, o.y);
                // a member of a tight-knit pack hunting on its own keeps to prey near the pack
                let patrol = self.of_a_patrol(c, o.id);
                if let Some(l) = leash.filter(|_| !patrol) {
                    if dist(o.x, o.y, l.0, l.1) > l.2 {
                        continue;
                    }
                }
                // Baryonyx ambush from the water: prey must be in or at the water's edge
                if c.sp == BARY && self.terrain.water_at(o.x, o.y) == Water::None && d > 120.0 {
                    continue;
                }
                // (wave 2) Deinosuchus takes what comes to the water: prey in it, drinking at its edge, or
                // right beside it; never anything out on dry land
                if c.sp == DSUC && self.terrain.water_at(o.x, o.y) == Water::None && o.state != State::Drinking && d > 160.0 {
                    continue;
                }
                // hills, foliage and rocks hide prey (close up it is smelled and heard anyway)
                // (and one in a room too narrow for the hunter is no use to it)
                if !self.can_see(c, &o, vision) || !self.can_get_to(c, o.x, o.y) || self.shuns_tree(c, &o) {
                    continue;
                }
                let mut opp = self.opportunity(&o);
                if weighs_fights(c.sp) {
                    // what bringing it down is likely to cost (one asleep or in trouble is half beaten)
                    let mut cost = hunt_cost(c, &o);
                    if o.state == State::Sleeping || self.in_trouble(&o) {
                        cost *= 0.6;
                    }
                    if cost > stake(c) && !patrol {
                        continue;
                    }
                    opp -= 250.0 * cost;
                }
                // Deinonychus are opportunists: when not truly hungry only an easy mark tempts them
                // (a full pack is tempted by big game even when it isn't hungry)
                // (Velociraptors go for a Psittacosaurus whenever they aren't well fed: it is their staple)
                let staple = c.sp == VELO && o.sp == PSIT && c.hunger < 82.0;
                if is_deino && !hungry && opp < 200.0 && !(could_pack && o.max_health() > 300.0) && !staple && !patrol {
                    continue;
                }
                if is_deino {
                    // a lone raptor takes small prey; anything big needs the pack
                    if o.max_health() > 100.0 && pack_size < 2 && !patrol {
                        continue;
                    }
                } else if !(c.sp == TREX && o.sp == BRACH) && !(c.sp == UTAH && could_pack) {
                    let power = def.max_health * c.size();
                    if o.max_health() > power * (1.1 + 0.04 * agg) {
                        continue;
                    }
                }
                let mut s = -d + opp - (o.might() / self.side_of(c).max(0.1)).min(2.0) * 165.0 * (1.3 - agg * 0.1);
                if patrol {
                    s += spy::commando::ambush::PRIZE;
                }
                // experience: hunters favour prey they have brought down before
                s += 30.0 * c.kills_by[o.sp].min(10) as f32;
                // the very animal that hurt it is a less tempting mark, least so to a bold hunter
                s -= 250.0 * c.tie_of(o.id, Tie::Quarry) * (1.3 - agg * 0.1);
                // intelligence: don't waste effort on prey it can't catch, and prefer prey that is
                // already struggling (going uphill, wading, exhausted)
                let int = c.stat(INT) / 10.0;
                let own_speed = def.max_speed * c.speed_mult();
                let prey_speed = o.def().max_speed * o.speed_mult() * self.water_factor(&o);
                s -= (prey_speed - own_speed).max(0.0) * 8.0 * int;
                if o.grade > 0.05 || o.depth > 0.2 {
                    s += 80.0 * int;
                }
                if aquatic(c.sp) && (self.terrain.water_at(o.x, o.y) != Water::None || o.state == State::Drinking) {
                    s += 250.0;
                }
                // a strong pack is drawn to big game: the more of them, the bigger the prize looks
                if could_pack && o.max_health() > 300.0 {
                    s += 110.0 * pack_size as f32;
                }
                if is_deino && could_pack && o.sp == BRACH && self.brach_isolated(&o) {
                    s += 250.0; // a lone giant is the prize a raptor pack waits for
                }
                // each hunter's favourite quarry
                if c.sp == UTAH && o.sp == PARA {
                    s += 180.0;
                }
                // (wave 2) T. rex's chief quarry
                if c.sp == TREX && o.sp == TRIC {
                    s += 150.0;
                }
                if c.sp == VELO && o.sp == PSIT {
                    s += 240.0;
                }
                // safety in numbers: a Dryosaurus in among a drift of 4+ is a poorer mark (many eyes,
                // and too many bodies to single one out): -35 per member over 3, up to -280. (Not to a
                // T. rex: far too big to be put off by a drift's numbers.)
                if o.sp == DRYO && c.sp != TREX {
                    if let Some(gi) = o.group.and_then(|g| self.group_idx(g)) {
                        let g = &self.groups[gi];
                        if dist(o.x, o.y, g.cx, g.cy) < 250.0 {
                            s -= 35.0 * (g.count.min(11) as f32 - 3.0).max(0.0);
                        }
                    }
                }
                if c.sp == TREX && o.sp == BRACH {
                    // a lone, weak giant is worth the risk; a healthy one in its pod is not
                    s += if self.brach_isolated(&o) { 150.0 } else { -150.0 } + if o.health < o.max_health() * 0.7 { 200.0 } else { 0.0 };
                }
                // don't crowd another hunter's quarry
                let taken = self.hunted_by.get(&o.id).map_or(false, |v| v.iter().any(|&(hid, hg)| hid != c.id && hg.map_or(true, |g| Some(g) != c.group)));
                if taken {
                    s -= 400.0;
                }
                if best.map_or(true, |b| s > b.1) {
                    best = Some((o.id, s));
                }
            }
            // (a patrol they smell and hear from farther off than they see: ambush.rs)
            let best = best.or_else(|| self.scents_patrol(c).map(|id| (id, 0.0)));
            if let Some((t, _)) = best {
                target = Some(t);
                c.chase_t = 0.0;
                // patience: how long it will lie in wait for alerted prey to settle
                // (and how long it will shadow unaware prey waiting for the right moment): cleverer
                // hunters are far more patient
                c.patience = 8.0 + 6.5 * c.stat(INT) + match c.sp {
                    DEINO => 20.0,
                    VELO => 16.0,
                    TROO => 15.0,
                    UTAH => 8.0,
                    _ => 0.0,
                };
                // how well it will judge the moment to break its sneak and charge: the less intelligent,
                // the further off its sense of how close it can creep unseen (Intelligence 10: spot on,
                // 5: up to 28% off, 1: up to 50%)
                c.judge_err = self.rng.range(-1.0, 1.0) * 0.55 * (1.0 - c.stat(INT).clamp(0.0, 10.0) / 10.0);
                // stalking from downwind: cleverer hunters more often, raptors especially
                let p_stealth = (c.stat(INT) / 10.0 * 0.9 + if is_pack || c.sp == TROO { 0.25 } else { 0.0 }).min(0.95);
                c.stealth = self.rng.chance(p_stealth);
                if c.stealth {
                    self.stats.stealth_hunts += 1;
                }
                // occasional pack hunt: big prey always calls the pack, otherwise now and then
                if is_pack && pack_size >= 2 {
                    if let Some(gi) = group {
                        // Utahraptor bands call each other in less often than Deinonychus packs
                        // (Velociraptor packs hunt together most of all: even a Dryosaurus calls them in)
                        let big = self.get(t).map_or(false, |o| o.max_health() > if c.sp == VELO { 45.0 } else if is_deino { 100.0 } else { 220.0 } || (c.sp == VELO && o.sp == PSIT));
                        let chance = if c.sp == VELO { if hungry { 0.9 } else { 0.6 } } else if is_deino { if hungry { 0.7 } else { 0.35 } } else if hungry { 0.35 } else { 0.1 };
                        if big || self.rng.chance(chance) {
                            self.groups[gi].hunt_target = Some(t);
                            self.stats.pack_hunts += 1;
                            self.fx_as(Fx::Call, c.x, c.y, c.sp, 0.0, 200.0, Some(heard::PACK));
                            let prey_sp = self.get(t).map_or(DRYO, |o| o.sp);
                            let msg = format!("A {} pack closes in on a {}", def.name, SPECIES[prey_sp].name);
                            self.push_log(msg, (232, 173, 60));
                        }
                    }
                }
                if c.sp == TREX && c.vocal_cd <= 0.0 && !c.stealth {
                    c.vocal_cd = 12.0;
                    self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, radius * 4.0);
                }
            }
        }
        let Some(tid) = target else {
            c.target_id = None;
            c.committed_to = None;
            // something crying out, not too far off
            if c.heed == Heed::Meal && self.follow_cry(c, dt, frac) {
                return true;
            }
            // a fresh blood trail: follow it toward the freshest drop (smell scales with alertness)
            let smell = vision * (1.0 + 0.08 * c.stat(ALE));
            if c.hunger < 75.0 && (c.state == State::TrackingBlood || (self.time >= c.trail_done && self.rng.chance(0.2))) {
                if let Some((bx, by, age)) = self.freshest_blood(c.x, c.y, smell) {
                    // (it sets off for a drop more than 80 away, and follows the trail on to within 25:
                    // one rule for both had it flick between the trail and its pack at the end of it)
                    if age < 60.0 && dist(c.x, c.y, bx, by) > if c.state == State::TrackingBlood { 25.0 } else { 80.0 } {
                        c.state = State::TrackingBlood;
                        c.tx = bx;
                        c.ty = by;
                        *frac = 0.6;
                        return true;
                    }
                    if c.state == State::TrackingBlood && age > 12.0 {
                        // (nothing at the end of it: it doesn't take the same trail up again as soon as it has left)
                        c.trail_done = self.time + 25.0;
                    }
                }
            }
            // packs follow herd scent when nothing is in sight (original range 2600), avoiding other packs
            if is_pack {
                if let Some(gi) = group {
                    // (by night it goes from herd to herd: it turns towards one it scents even on its way elsewhere,
                    // and makes for sleeping ones first)
                    let prowl = self.prowling(c.sp);
                    if self.groups[gi].state == GroupState::CalmGrazing || (prowl && self.rng.chance(0.1 * dt)) {
                        let (gx, gy, gid) = (self.groups[gi].cx, self.groups[gi].cy, self.groups[gi].id);
                        let range = 2600.0 * (0.7 + 0.06 * c.stat(ALE)) * if c.hunger < 50.0 { 2.0 } else { 1.0 };
                        let mut best: Option<(f32, f32, f32)> = None;
                        for g in &self.groups {
                            // (nor herds of giants: a pack that walks in among them gets gored)
                            if SPECIES[g.sp].diet == Diet::Carn || matches!(g.sp, BRACH | TRIC | STEG) {
                                continue;
                            }
                            let mut d = dist(gx, gy, g.cx, g.cy);
                            if prowl {
                                d *= 1.0 - 0.5 * g.asleep as f32 / g.count.max(1) as f32;
                            }
                            let crowded = self.groups.iter().any(|p| p.sp == c.sp && p.id != gid && dist(p.tx, p.ty, g.cx, g.cy) < 900.0);
                            if d < range && !crowded && best.map_or(true, |b| d < b.2) {
                                best = Some((g.cx, g.cy, d));
                            }
                        }
                        if let Some((x, y, _)) = best {
                            let g = &mut self.groups[gi];
                            g.tx = x;
                            g.ty = y;
                            g.state = GroupState::Migrating;
                            g.timer = 0.0;
                        }
                    }
                }
            }
            // (wave 1) nothing in sight: a lone ambusher may lie in wait in cover by a drinking place, where
            // animals come with their heads down (T. rex, Utahraptor, Deinonychus on their own; Baryonyx
            // already wait in the water). It waits there a while (wander_t), then moves on.
            // (a Utahraptor lies in wait band or no band: heavily built and strong in the leg, it was an
            // ambusher rather than a runner - Kirkland et al. 1993, Paul 2016)
            let ambusher = matches!(c.sp, TREX | UTAH | DEINO) && !(c.sp != UTAH && is_pack && group.is_some() && pack_size >= 2);
            if ambusher && c.hunger < 65.0 && c.state == State::LyingInWait && c.wander_t > 0.0 {
                c.tx = c.x;
                c.ty = c.y;
                return true;
            }
            // (it goes looking for prey between waits, about half a minute at least, and seldom waits by night, when
            // little comes to drink)
            let wait = 0.03 * (1.0 - 0.8 * self.night());
            if ambusher && c.hunger < 65.0 && c.hunger > 15.0 && (c.state == State::Ambushing || self.rng.chance(wait * dt)) {
                if c.state != State::Ambushing {
                    // the nearest drinking place with cover beside it
                    if let Some((wx, wy, wd)) = self.nearest_water(c.x, c.y, false) {
                        if wd < 2500.0 {
                            let mut out = Vec::new();
                            self.cover_grid.query(wx, wy, 220.0, &mut out);
                            if let Some(cv) = out.iter().map(|&i| self.cover[i as usize]).find(|cv| self.terrain.water_at(cv.x, cv.y) == Water::None) {
                                c.state = State::Ambushing;
                                c.tx = cv.x;
                                c.ty = cv.y;
                                *frac = 0.35;
                                return true;
                            }
                        }
                    }
                } else if dist(c.x, c.y, c.tx, c.ty) < 20.0 {
                    c.state = State::LyingInWait;
                    c.wander_t = self.rng.range(60.0, 120.0);
                    self.probe.water_ambushes += 1;
                    c.tx = c.x;
                    c.ty = c.y;
                    return true;
                } else {
                    *frac = 0.35;
                    return true;
                }
            }
            // (wave 2) Deinosuchus: lies half-submerged where animals come to drink for 60-150 s, then moves
            // on to another stretch of water (the nearest water to a point 600-1800 away)
            if c.sp == DSUC {
                // (Jon, 21 Dec 2026) outside mating it keeps well clear of its own kind: a grown rival
                // within 900 cuts its wait short and it moves off to water away from it
                if c.state == State::LyingInWait && c.wander_t > 0.0 && self.dsuc_rival_near(c, c.x, c.y, DSUC_APART * 0.75) {
                    c.wander_t = 0.0;
                }
                if c.state == State::LyingInWait && c.wander_t > 0.0 {
                    c.tx = c.x;
                    c.ty = c.y;
                    return true;
                }
                if c.state == State::Ambushing {
                    if dist(c.x, c.y, c.tx, c.ty) > 25.0 {
                        *frac = 0.4;
                        return true;
                    }
                    c.state = State::LyingInWait;
                    c.wander_t = self.rng.range(60.0, 150.0);
                    self.probe.water_ambushes += 1;
                    c.tx = c.x;
                    c.ty = c.y;
                    return true;
                }
                // the next stretch of water: up to 8 tries for one with no grown rival within 1200
                let mut pick = None;
                for _ in 0..8 {
                    let a = self.rng.range(0.0, std::f32::consts::TAU);
                    let r = self.rng.range(600.0, 1800.0);
                    if let Some((wx, wy, _)) = self.nearest_water(c.x + a.cos() * r, c.y + a.sin() * r, false) {
                        let clear = !self.dsuc_rival_near(c, wx, wy, DSUC_APART);
                        if pick.is_none() || clear {
                            pick = Some((wx, wy));
                        }
                        if clear {
                            break;
                        }
                    }
                }
                if let Some((wx, wy)) = pick {
                    c.state = State::Ambushing;
                    c.tx = wx;
                    c.ty = wy;
                    *frac = 0.4;
                    return true;
                }
            }
            // nothing in sight: a hungry hunter heads back to where it has hunted well before
            if c.hunger < 60.0 && !(is_pack && group.is_some()) {
                if let Some(s) = best_spot(c, 3) {
                    if dist(c.x, c.y, s.x, s.y) > if c.state == State::Foraging { 150.0 } else { 600.0 } {
                        c.state = State::Foraging;
                        c.tx = s.x;
                        c.ty = s.y;
                        *frac = 0.5;
                        return true;
                    }
                }
            }
            return false;
        };
        let ti = self.index[&tid];
        let prey = self.creatures[ti];
        // (prey in sight ends its interest in a cry)
        if c.heed == Heed::Meal {
            c.heed = Heed::None;
            self.probe.cries.joined += (dist(prey.x, prey.y, c.heed_at.0, c.heed_at.1) < 400.0) as u32;
        }
        let int = c.stat(INT);
        // how long it will keep looking for this prey once it loses sight of it: aggression, temper and
        // intelligence all add (a clever hunter knows prey hides in the undergrowth and behind rocks)
        let search_budget = 5.0 + 1.4 * agg + 0.5 * c.irate + 1.2 * int + if c.committed_to == Some(tid) { 8.0 } else { 0.0 };
        if c.target_id != Some(tid) {
            if !prey.is_carn() {
                self.probe.targeted_int[(prey.stat(INT).round() as usize).min(10)] += 1;
            }
            if prey.sp == PSIT {
                self.probe.psit_hunted[c.sp] += 1;
            }
            c.committed_to = None;
            c.last_seen_x = prey.x;
            c.last_seen_y = prey.y;
            c.search_t = search_budget;
            c.casting = false;
            c.siege.left = 0.0;
        }
        c.target_id = Some(tid);
        let d = dist(c.x, c.y, prey.x, prey.y);
        let committed = c.committed_to == Some(tid);
        // (wave 2) Deinosuchus never chases far from the water: a quarry that gets away from it is let go
        if c.sp == DSUC && !committed && self.terrain.water_at(prey.x, prey.y) == Water::None && self.nearest_water(prey.x, prey.y, false).map_or(true, |w| w.2 > if c.spiteful() && self.is_spy(tid) { spy::killer::spite::SHORE } else { 200.0 }) {
            c.target_id = None;
            c.hunt_rest = 6.0;
            return false;
        }
        // the player up a tree: it rages, watches, and leaves or makes as if to (spy_tree.rs)
        if let Some(stays) = self.at_the_tree(c, &prey, vision, group, dt, frac) {
            return stays;
        }
        // a quarry gone where the hunter can't squeeze in: it roars and circles, lies in wait, or leaves it
        if let Some(stays) = self.besiege(c, &prey, vision, group, dt, frac) {
            return stays;
        }
        if self.can_see(c, &prey, vision * 1.3) && self.can_get_to(c, prey.x, prey.y) {
            c.last_seen_x = prey.x;
            c.last_seen_y = prey.y;
            c.search_t = search_budget;
            c.casting = false;
        } else {
            // Lost from sight behind foliage, a boulder or a hill: go to where it was last seen (a
            // clever hunter allows for the way it was heading) and search round about.
            c.search_t -= dt;
            if c.search_t <= 0.0 {
                c.target_id = None;
                c.committed_to = None;
                c.hunt_rest = 8.0;
                if committed {
                    self.wont_let_go(c, &prey);
                }
                if let Some(gi) = group {
                    if self.groups[gi].hunt_target == Some(tid) {
                        self.groups[gi].hunt_target = None;
                    }
                }
                return false;
            }
            // (a moment out of sight doesn't break a chase, a stalk or a wait: for the first 2 s it
            // carries on - a waiting hunter keeps still, the others head on for where the prey was)
            let grace = search_budget - c.search_t <= 2.0;
            if grace && c.state == State::LyingInWait {
                c.tx = c.x;
                c.ty = c.y;
                return true;
            }
            if !grace || !matches!(c.state, State::Hunting | State::Stalking | State::Sneaking) {
                c.state = State::Searching;
            }
            let to_last = dist(c.x, c.y, c.last_seen_x, c.last_seen_y);
            // (there first; from then on from one spot round it to the next, each looked at before another is
            // picked: a fresh pick every step, or a return to the middle in between, had it spin on the spot)
            let arrived = !c.casting && to_last <= 45.0;
            if !c.casting && !arrived {
                c.tx = c.last_seen_x;
                c.ty = c.last_seen_y;
            } else if arrived || c.wander_t <= 0.0 || dist(c.x, c.y, c.tx, c.ty) < 30.0 {
                c.casting = true;
                // look behind the nearest bush or boulder first, otherwise cast about
                let mut out = Vec::new();
                self.cover_grid.query(c.last_seen_x, c.last_seen_y, 200.0, &mut out);
                let hide = if int >= 5.0 && self.rng.chance(0.6) {
                    out.iter().map(|&i| self.cover[i as usize]).find(|cv| dist(c.x, c.y, cv.x, cv.y) > 40.0).map(|cv| (cv.x, cv.y))
                } else {
                    None
                };
                let (sx, sy) = hide.unwrap_or_else(|| {
                    // (of three such spots, the one that takes least turning)
                    let mut best = (c.last_seen_x, c.last_seen_y, f32::MIN);
                    for _ in 0..3 {
                        let a = self.rng.range(0.0, std::f32::consts::TAU);
                        let rr = self.rng.range(60.0, 180.0);
                        let (x, y) = (c.last_seen_x + a.cos() * rr, c.last_seen_y + a.sin() * rr);
                        let on = ((x - c.x) * c.vx + (y - c.y) * c.vy) / dist(c.x, c.y, x, y).max(1.0);
                        if on > best.2 && dist(c.x, c.y, x, y) > 40.0 {
                            best = (x, y, on);
                        }
                    }
                    (best.0, best.1)
                });
                c.tx = sx;
                c.ty = sy;
                c.wander_t = 5.0;
            }
            *frac = 0.55;
            return true;
        }
        let experience = c.kills_by[prey.sp].min(10) as f32;
        // Blood drawn by the pack: another member of its pack has already bitten this quarry. The pack
        // then sees it through together - no member drops out over the chase's length, the distance
        // from the pack or a scattering troop, and one member giving up doesn't call off the rest.
        let pack_blood = is_pack
            && c.group.is_some()
            && self.creatures.iter().any(|o| o.alive && o.id != c.id && o.group == c.group && o.committed_to == Some(tid));
        let give_up = |w: &mut World, c: &mut Creature, rest: f32| {
            c.target_id = None;
            c.committed_to = None;
            c.hunt_rest = rest;
            if let Some(gi) = group {
                if w.groups[gi].hunt_target == Some(tid) && !pack_blood {
                    w.groups[gi].hunt_target = None;
                }
            }
        };
        // Predator confusion: a Psittacosaurus troop scattering in all directions makes it hard to keep
        // to one. While two or more others bolt close by, the hunter may lose its mark (cleverer hunters,
        // and those that have drawn blood, less often) and pause a moment before picking another.
        if prey.sp == PSIT && prey.state == State::Fleeing && !committed && !pack_blood && d > radius + prey.radius() + 12.0 {
            let mut near = Vec::new();
            self.creature_grid.query(prey.x, prey.y, 170.0, &mut near);
            let scatter = near
                .iter()
                .map(|&j| &self.creatures[j as usize])
                .filter(|o| o.alive && o.id != prey.id && o.sp == PSIT && o.state == State::Fleeing && dist(o.x, o.y, prey.x, prey.y) < 170.0)
                .count();
            // (Velociraptors, used to working troops, are confused 40% as often)
            let used_to_it = if c.sp == VELO { 0.4 } else { 1.0 };
            if scatter >= 2 && self.rng.chance((0.55 - 0.035 * int) * (1.0 + 0.1 * (scatter.min(6) - 2) as f32) * used_to_it * dt) {
                self.stats.confusions += 1;
                give_up(self, c, 1.2);
                return false;
            }
        }
        // Break off only when badly hurt by prey fighting back. Once it has drawn blood a hunter holds
        // on much longer (25% health instead of 45%); timid hunters sometimes just bite to intimidate.
        // Prey that hits back hard (an adult Ankylosaurus' tail club, a grown Brachiosaurus) is
        // abandoned much sooner, and the cleverer the hunter the sooner it sees the fight is lost.
        let armoured = armoured(&prey);
        let fighting_back = armoured || matches!(prey.state, State::Mobbing | State::Defending | State::Vendetta);
        let int_k = c.stat(INT);
        // a raptor pack on a hunt takes courage from its numbers: it fights on against prey that hits
        // back until badly hurt, and the bolder members don't break off at all
        let in_pack = pack_hunt && is_pack;
        // (even a pack quits armoured prey once badly hurt; only the most aggressive fight on)
        // (a Velociraptor knows a Psittacosaurus' beak can't really hurt it: it fights on to 18%)
        let staple = c.sp == VELO && prey.sp == PSIT;
        let hurt_limit = if armoured { 0.6 + 0.025 * int_k } else if staple { 0.18 } else if in_pack { 0.3 + 0.012 * int_k } else if committed { 0.22 + 0.02 * int_k } else { 0.45 };
        let reckless = (agg >= 9.0 && !armoured) || agg >= 9.6 || (in_pack && !armoured && agg >= 6.5) || (!armoured && agg >= 7.0 && int_k < 4.0) || (staple && (in_pack || agg >= 5.0));
        let timid_retreat = committed && fighting_back && agg < 4.0 && self.rng.chance(0.15 * dt);
        if (c.health < c.max_health() * hurt_limit && !reckless && fighting_back) || timid_retreat {
            if add_loss(c, prey.sp) {
                let msg = format!("{} has become afraid of {}", self.name_of(c.id, c.sp), SPECIES[prey.sp].name);
                self.push_log(msg, (200, 160, 220));
            }
            give_up(self, c, 15.0);
            c.state = State::Fleeing;
            c.flee_t = 4.0;
            c.fx = prey.x;
            c.fy = prey.y;
            return false;
        }
        // a lone member of a tight-knit pack lets its quarry go rather than be drawn far from the pack
        if let Some(l) = leash {
            if !committed && !pack_blood && dist(prey.x, prey.y, l.0, l.1) > l.2 * 1.5 {
                give_up(self, c, 6.0);
                return false;
            }
        }
        // a pack drops a target that has got too far from the pack (original: 1050 from the centre)
        if pack_hunt && !committed && !pack_blood {
            if let Some(gi) = group {
                if dist(prey.x, prey.y, self.groups[gi].cx, self.groups[gi].cy) > if is_deino { 1300.0 } else { 900.0 } {
                    give_up(self, c, 10.0);
                    return false;
                }
            }
        }
        // The chase clock runs only at a sprint. Persistence: aggression, plus more once blood is drawn
        // (and with intelligence), plus experience with this kind of prey; nearly-dead prey is chased on.
        if c.state == State::Hunting {
            c.chase_t += dt;
        }
        let mut limit = 18.0 + 3.0 * agg + experience;
        if committed || pack_blood {
            limit += 10.0 + 2.0 * int;
        }
        if prey.health < prey.max_health() * 0.3 {
            limit += 15.0;
        }
        if c.chase_t > limit || d > vision * if committed || pack_blood { 3.0 } else { 2.2 } {
            give_up(self, c, 20.0);
            return false;
        }
        // (a patrol's man is unaware of each raptor that he hasn't seen himself: ambush.rs)
        let patrol = self.of_a_patrol(c, tid);
        let unaware = if patrol { self.unseen_by_him(c, d) } else { self.prey_unaware(&prey) };
        let burst_range = 235.0; // original lunge range (L2118)
        let reach = radius + prey.radius() + 18.0; // original attackReach (L2097)
        // cleverer hunters aim further ahead of a running target
        let lead = 0.2 + 0.05 * int;
        // ---- the sneak: inside this range of prey that hasn't noticed it, a hunter creeps in low and
        // slow (far harder to notice, by Agility) and then breaks into a charge with a burst of speed.
        // When to charge is judged by Intelligence: too soon and the charge falls short, too late and
        // it is spotted first and the prey gets away with a head start.
        let sneak_range = burst_range * if in_pack { 2.4 } else { 1.9 };
        let was_sneaking = c.state == State::Sneaking;
        // a pack sneaking up together: its cleverest member (if it is sneaking on this quarry too)
        // picks the moment, the rest hold their places round the quarry until it goes
        let leader = if in_pack { group.and_then(|gi| self.groups[gi].leader).filter(|&l| l != c.id).and_then(|l| self.get(l)).filter(|l| l.state == State::Sneaking && l.target_id == Some(tid)).copied() } else { None };
        let follower = leader.is_some();
        let pack_call = in_pack && group.map_or(false, |gi| self.groups[gi].charge_t > 0.0);
        let (charge_d, catch_d) = if patrol { (reach + spy::commando::ambush::BURSTS_AT, f32::MAX) } else { self.charge_plan(c, &prey, d) };
        let mut charge_now = false;
        if d > reach && d < sneak_range && !committed && c.charge_t <= 0.0 {
            if pack_call && matches!(c.state, State::Sneaking | State::Stalking) {
                // the pack's call: every member breaks cover at once
                charge_now = true;
            } else if unaware && was_sneaking && !follower && d <= charge_d {
                charge_now = true;
            } else if self.sunk(c) && c.state != State::Hunting && d <= reach + WATER_LUNGE {
                // (a Deinosuchus lunges once at what comes this near, whether or not it has been noticed)
                charge_now = true;
            }
        }
        if was_sneaking && !unaware && !charge_now {
            // given away before it could charge
            self.stats.sneaks_spotted += 1;
            if in_pack && d < sneak_range {
                // (the pack goes in together the moment one of them is seen)
                if let Some(gi) = group {
                    self.groups[gi].charge_t = self.groups[gi].charge_t.max(2.0);
                }
            }
        }
        if charge_now {
            c.charge_t = charge_secs(c);
            self.stats.ambushes += 1;
            if self.sunk(c) {
                // (it bursts forward from lying still)
                let a = (prey.y - c.y).atan2(prey.x - c.x);
                let v = c.def().max_speed * c.speed_mult() * (0.6 + 0.4 * c.growth()) * 1.18 * WATER_LUNGE_BURST * self.water_factor(c);
                (c.heading, c.vx, c.vy) = (a, a.cos() * v, a.sin() * v);
            }
            if in_pack {
                if let Some(gi) = group {
                    self.groups[gi].charge_t = 2.5;
                }
            }
        }
        // (a charge once begun is carried through, not taken up and dropped again at every step; nor does one
        // already running at its quarry go back to creeping because it still hasn't been noticed)
        let charge_now = charge_now || c.charge_t > 0.0 || (c.state == State::Hunting && unaware && d <= charge_d * 1.3);
        // a pack that has been spotted at close quarters rushes in rather than lying in wait
        let pack_rush = in_pack && !unaware && d < sneak_range;
        if d <= reach && !self.wall_between(c.x, c.y, prey.x, prey.y) {
            c.state = State::Hunting;
            c.tx = prey.x + prey.vx * lead;
            c.ty = prey.y + prey.vy * lead;
            *frac = 0.85;
            if c.attack_cd <= 0.0 && !self.winds_up(c.id, tid) {
                c.attack_cd = if c.sp == TREX { 1.25 } else { 0.92 }; // original cooldowns
                c.lunge_t = 0.35;
                c.heading = (prey.y - c.y).atan2(prey.x - c.x);
                // (prey that hasn't seen it coming can't dodge)
                if !unaware && self.dodges(&prey, c) {
                    return true;
                }
                // experience against this species: +4% damage per kill (up to +40%)
                let mut dmg = c.damage() * (1.0 + 0.04 * experience);
                if c.sp == BARY && self.terrain.water_at(c.x, c.y) != Water::None {
                    dmg *= 1.15; // original river bonus
                }
                // (wave 2) Deinosuchus in the water: it seizes and rolls
                if c.sp == DSUC && self.terrain.water_at(c.x, c.y) != Water::None {
                    dmg *= 1.25;
                }
                if prey.sp == ANKY {
                    dmg *= 0.3; // armour (the original 0.45, made tougher at the person's request)
                }
                let mates = self.pack_on(c, &prey);
                dmg *= pack_bite(mates);
                if prey.mass() > c.mass() && matches!(c.sp, DEINO | UTAH) {
                    self.probe.pack_bites[(c.sp == UTAH) as usize][mates.min(3)] += 1;
                }
                if staple {
                    dmg *= 1.35; // sickle claws through a small, lightly built body
                }
                // defenders strike back: the original Ankylosaurus tail club (48, fracture 14 s)
                let mut counter = 0.0;
                let strikes_back = prey.state == State::Defending || armoured;
                if strikes_back && self.dodges(c, &prey) {
                    // (it springs clear of the blow)
                } else if prey.sp == ANKY && prey.growth() > 0.68 {
                    counter = 105.0 * (0.6 + 0.08 * prey.stat(STR)); // original 48, now much harder
                    c.fracture_t = 22.0;
                    c.harm.crack = By::Quarry(prey.sp as u8);
                    self.fx(Fx::Shove, c.x, c.y, prey.sp, prey.heading, radius);
                } else if prey.sp == TRIC && prey.growth() > 0.7 && (!in_pack || self.rng.chance(0.5)) {
                    // (wave 2) a grown Triceratops swings round onto its horns
                    counter = 85.0 * (0.6 + 0.08 * prey.stat(STR));
                    self.fx(Fx::Shove, c.x, c.y, prey.sp, prey.heading, radius);
                } else if prey.sp == STEG && prey.growth() > 0.7 && (!in_pack || self.rng.chance(0.5)) {
                    // (wave 3) a grown Stegosaurus swings its spiked tail: the spikes go deep (an
                    // Allosaurus vertebra pierced by one is known), so the wound bleeds and the hunter limps
                    counter = 90.0 * (0.6 + 0.08 * prey.stat(STR));
                    c.bleed_t = c.bleed_t.max(8.0);
                    c.fracture_t = c.fracture_t.max(8.0);
                    c.harm.crack = By::Quarry(prey.sp as u8);
                    self.fx(Fx::Shove, c.x, c.y, prey.sp, prey.heading, radius);
                } else if prey.sp == BRACH && prey.growth() > 0.8 && (!in_pack || self.rng.chance(0.35)) {
                    // (a giant's swinging tail and stamping can't catch every member of a pack)
                    counter = 22.0 * prey.size() * (0.6 + 0.08 * prey.stat(STR));
                } else if prey.state == State::Defending {
                    counter = prey.damage(); // full strength (was half)
                    if prey.sp == PACH {
                        // (wave 3) a butt from the domed head leaves the hunter dazed and slow for a moment
                        c.fracture_t = c.fracture_t.max(2.5);
                    }
                    if staple {
                        // a nimble Velociraptor slashes and springs clear of the beak: it takes 40%
                        counter *= 0.4;
                    }
                }
                // raptor prey restraint (Fowler et al. 2011): a raptor grips prey no heavier than itself in
                // its feet and pins it down under its weight, so it can neither strike back nor break away
                let pinned = pack_raptor(c.sp) && prey.mass() <= c.mass();
                if pinned {
                    counter = 0.0;
                }
                if counter > 0.0 {
                    // the heavier the hunter, the less of a lighter animal's blow tells on it
                    counter *= blow_share(prey.mass(), c.mass());
                    c.health -= counter;
                    c.hurt_t = 0.4;
                    self.hear(heard::BLOW, c.x, c.y, prey.sp);
                    self.hear(heard::HURT, c.x, c.y, c.sp);
                    if let Some(ev) = injure(&mut self.rng, c, prey.radius(), counter, By::Quarry(prey.sp as u8)) {
                        let msg = format!("{} {} fighting a {}", self.name_of(c.id, c.sp), ev, SPECIES[prey.sp].name);
                        self.push_log(msg, (230, 170, 120));
                    }
                    // struck back, the hunter may stop weighing the cost and fight its prey to the death
                    if c.alive && c.health > 0.0 && c.state != State::Vendetta && provoke(&mut self.rng, c, &prey) {
                        self.note_vendetta(c.id, c.sp, prey.id, prey.sp);
                    }
                }
                self.fx(Fx::Bite, prey.x, prey.y, c.sp, c.heading, prey.radius());
                self.hear(heard::HURT, prey.x, prey.y, prey.sp);
                if prey.state == State::Drinking {
                    self.probe.drinker_bites += 1;
                }
                if c.charge_t > 0.0 {
                    self.stats.ambush_bites += 1;
                    c.charge_t = 0.0;
                }
                c.committed_to = Some(tid); // blood drawn: it means to finish the job
                // a tight-knit pack piles on to a quarry one of them has bitten: the whole pack joins in
                if close_pack(c.sp) {
                    if let Some(gi) = group {
                        if self.groups[gi].count >= 2 && self.groups[gi].hunt_target != Some(tid) {
                            self.groups[gi].hunt_target = Some(tid);
                            self.fx_as(Fx::Call, c.x, c.y, c.sp, 0.0, 200.0, Some(heard::PACK));
                        }
                    }
                }
                let attacker_r = radius;
                let dmg = self.on_spy(tid, c.sp, c.id, dmg);
                let p = &mut self.creatures[ti];
                p.health -= dmg;
                p.hurt_t = 0.45;
                if is_deino {
                    p.bleed_t = p.bleed_t.max(6.5); // original: Deinonychus wounds bleed
                } else if c.sp == UTAH {
                    p.bleed_t = p.bleed_t.max(5.0); // the great sickle claws open deep wounds
                }
                if pinned {
                    p.fracture_t = p.fracture_t.max(2.5);
                }
                if c.sp == DSUC {
                    // (wave 2) held in the jaws: it can barely pull away for a few seconds
                    p.fracture_t = p.fracture_t.max(4.0);
                }
                let killed = p.health <= 0.0 && p.alive;
                if killed {
                    p.alive = false;
                    p.cause = "predation";
                }
                let mut lasting = None;
                let mut new_phobia = false;
                let mut turned = false;
                if !killed {
                    lasting = injure(&mut self.rng, p, attacker_r, dmg, By::Hunter(c.sp as u8));
                    // the bitten animal may turn on the hunter and fight it to the death; if not,
                    // surviving an attack teaches prey to fear this kind of hunter
                    turned = provoke(&mut self.rng, p, c);
                    new_phobia = !turned && add_loss(p, c.sp);
                }
                if turned {
                    self.note_vendetta(prey.id, prey.sp, c.id, c.sp);
                }
                self.note_attack(ti, c.id);
                if let Some(ev) = lasting {
                    let msg = format!("{} {} in an attack by a {}", self.name_of(prey.id, prey.sp), ev, def.name);
                    self.push_log(msg, (230, 170, 120));
                }
                if new_phobia {
                    let msg = format!("{} has become afraid of {}", self.name_of(prey.id, prey.sp), def.name);
                    self.push_log(msg, (200, 160, 220));
                }
                if killed {
                    self.stats.kills += 1;
                    self.history.on_kill(c.sp, prey.sp);
                    let how = match prey.state {
                        State::Defending => 0,
                        State::Fleeing => 1,
                        State::Vendetta => 2,
                        _ => 3,
                    };
                    self.probe.fell[prey.sp][how] += 1;
                    let hour = self.hour() as usize + 6;
                    self.probe.kills_hour[hour % 24] += 1;
                    if self.night() > 0.5 {
                        self.probe.kills_night[prey.sp] += 1;
                    }
                    c.kills_by[prey.sp] = c.kills_by[prey.sp].saturating_add(1);
                    self.stories.kill(c, &prey);
                    if c.state == State::Vendetta && c.irate_at == Some(prey.id) {
                        // (struck back by this very blow's counter, and it finished the fight there and then)
                        c.state = State::Hunting;
                        c.irate = 0.0;
                        c.irate_at = None;
                        self.probe.vendetta_won[c.sp] += 1;
                    }
                    remember(c, prey.x, prey.y, 3); // a good hunting ground
                    c.hunger = carrion::first_gulp(c.hunger);
                    c.target_id = None;
                    c.committed_to = None;
                    c.chase_t = 0.0;
                    if let Some(gi) = group {
                        self.groups[gi].hunt_target = None;
                    }
                    self.fx(Fx::Takedown, prey.x, prey.y, prey.sp, c.heading, prey.radius());
                    if c.sp == TREX || aquatic(c.sp) {
                        self.fx(Fx::Roar, c.x, c.y, c.sp, c.heading, radius * 4.0);
                    }
                    let msg = format!("{} brought down {} (kill #{})", self.name_of(c.id, c.sp), self.name_of(prey.id, prey.sp), c.total_kills());
                    self.push_log(msg, (235, 120, 100));
                    self.stays_to_eat(c, prey.sp);
                } else if self.rng.chance(0.4) {
                    self.fx(Fx::Alarm, prey.x, prey.y, prey.sp, 0.0, prey.radius() * 3.0);
                }
            }
        } else if committed && !in_pack && !pack_blood && prey.bleed_t > 0.0 && int >= 5.0 && prey.health > prey.max_health() * 0.35 && d < 420.0 {
            // A clever hunter that has drawn blood shadows the bleeding prey at a distance and lets the
            // wound work instead of wearing itself out; it closes in once the prey weakens. (Not a pack
            // on a hunt: with others to share the work it presses home and finishes the job.)
            c.state = State::Stalking;
            let keep = 140.0;
            let ang = (c.y - prey.y).atan2(c.x - prey.x);
            c.tx = prey.x + ang.cos() * keep + prey.vx * lead;
            c.ty = prey.y + ang.sin() * keep + prey.vy * lead;
            *frac = 0.8;
        } else if !charge_now && unaware && d > reach && d < sneak_range * if was_sneaking { 1.15 } else { 1.0 } && !committed {
            // Sneaking: creep in low and slow, holding still whenever the moment isn't right.
            // (it is near enough now: it doesn't go back to circling downwind)
            c.state = State::Sneaking;
            c.stealth = false;
            c.heading = (prey.y - c.y).atan2(prey.x - c.x);
            // (men on the march it would never catch up with otherwise)
            let creep = if patrol { spy::commando::ambush::CREEPS } else { 0.28 + 0.025 * c.stat(AGI) };
            // hold still (and save the creep for a better moment) when:
            // - the prey is too good a mark to rush yet (alert, with its herd, healthy) and the hunter
            //   can afford to wait for it to lower its head or stray (as before, cleverer hunters hold
            //   out for a better chance);
            // - a clever hunter can see it would be noticed before it got close enough for its burst to
            //   catch the prey, and waits for the wind, the light or the prey to change;
            // - it is a pack member that has reached its place round the quarry and waits for the call.
            let poor_mark = !patrol && (int >= 3.0 || in_pack) && c.patience > 0.0 && c.hunger > 40.0 && d > burst_range && self.opportunity(&prey) < 40.0 + 25.0 * int;
            // (not T. rex: an apex hunter trusts its power and closes in)
            let falls_short = c.sp != TREX && int >= 4.0 && c.patience > 0.0 && c.hunger > 30.0 && charge_d > catch_d * 1.2;
            if in_pack {
                // ring the quarry: each member takes its own bearing on it, the leader straight in
                let role = if follower { (c.id % 3) as f32 - 1.0 } else { 0.0 };
                let role = if follower && role == 0.0 { if c.id % 2 == 0 { 1.4 } else { -1.4 } } else { role };
                let a = (c.y - prey.y).atan2(c.x - prey.x) + role * 0.8;
                let hold = (charge_d * 1.05).max(reach + 10.0);
                let (hx, hy) = (prey.x + a.cos() * hold, prey.y + a.sin() * hold);
                let waiting = (follower && d <= hold * 1.1) || poor_mark || falls_short;
                c.patience -= dt * if waiting { 0.75 } else { 0.0 }; // (a pack shares the vigil)
                if waiting || !self.holds(c, hx, hy) {
                    c.tx = c.x;
                    c.ty = c.y;
                } else {
                    c.tx = hx;
                    c.ty = hy;
                    *frac = creep;
                }
                return true;
            }
            if poor_mark || falls_short {
                c.patience -= dt;
                // slip into the nearest cover (still well short of the prey) and wait there
                let mut out = Vec::new();
                self.cover_grid.query(c.x, c.y, 90.0, &mut out);
                match out.iter().map(|&i| self.cover[i as usize]).find(|cv| dist(c.x, c.y, cv.x, cv.y) < 90.0 && dist(cv.x, cv.y, prey.x, prey.y) > charge_d.max(burst_range * 0.8)) {
                    Some(cv) if !self.in_cover(c.x, c.y) => {
                        c.tx = cv.x;
                        c.ty = cv.y;
                        *frac = creep * 0.8;
                    }
                    _ => {
                        c.tx = c.x;
                        c.ty = c.y;
                    }
                }
            } else {
                c.tx = prey.x;
                c.ty = prey.y;
                *frac = creep;
            }
        } else if !charge_now && unaware && d >= sneak_range && !committed {
            // Patient stalk while the prey is unaware (original: stalk at 0.72 speed beyond 235)
            c.state = State::Stalking;
            let (mut px, mut py) = (prey.x, prey.y);
            if c.stealth {
                // come round to the downwind side so the scent blows away from the prey
                let (wx, wy) = self.wind_now;
                let sx = prey.x + wx * vision * 0.38;
                let sy = prey.y + wy * vision * 0.38;
                if dist(c.x, c.y, sx, sy) < 90.0 || !self.terrain.is_land(sx, sy) || self.terrain.depth_at(sx, sy) > 0.4 {
                    c.stealth = false; // in position (or no way round)
                } else {
                    px = sx;
                    py = sy;
                }
            }
            if pack_hunt && is_pack {
                // flankers circle out to the sides; the third member drives straight in (a looser
                // Utahraptor band: only one in four flanks)
                let role = if is_deino { c.id % 3 } else if c.id % 4 == 1 { 1 } else { 0 };
                if role != 0 {
                    let a = (c.y - prey.y).atan2(c.x - prey.x) + if role == 1 { 1.2 } else { -1.2 };
                    px = prey.x + a.cos() * 220.0;
                    py = prey.y + a.sin() * 220.0;
                }
            }
            c.tx = px;
            c.ty = py;
            *frac = if c.stealth { 0.45 } else { 0.72 };
        } else if !charge_now && !pack_rush && !unaware && d > burst_range && c.patience > 0.0 && c.sp != TREX && !committed {
            // Prey spotted it too soon (before any contact): a patient hunter freezes in cover and
            // waits for it to settle. Once it has drawn blood it never does this - it gives chase.
            if c.state != State::LyingInWait {
                self.stats.waits += 1;
            }
            c.state = State::LyingInWait;
            c.patience -= dt;
            c.heading = (prey.y - c.y).atan2(prey.x - c.x);
            if self.in_cover(c.x, c.y) {
                c.tx = c.x;
                c.ty = c.y;
            } else {
                let mut out = Vec::new();
                self.cover_grid.query(c.x, c.y, 160.0, &mut out);
                if let Some(&ci) = out.iter().min_by(|&&a, &&b| {
                    let ca = self.cover[a as usize];
                    let cb = self.cover[b as usize];
                    dist(c.x, c.y, ca.x, ca.y).partial_cmp(&dist(c.x, c.y, cb.x, cb.y)).unwrap()
                }) {
                    let cv = self.cover[ci as usize];
                    c.tx = cv.x;
                    c.ty = cv.y;
                    *frac = 0.3;
                } else {
                    c.tx = c.x;
                    c.ty = c.y;
                }
            }
            if c.patience <= 0.0 {
                give_up(self, c, 12.0);
            }
        } else {
            // The rush (original burst x1.18, T. rex x1.16)
            c.state = State::Hunting;
            if is_pack && d > 85.0 {
                // flanking intercept (original L2128-2134); cleverer raptors lead further
                let sign = if c.id % 2 == 0 { 1.0 } else { -1.0 };
                let dx = prey.x - c.x;
                let dy = prey.y - c.y;
                c.tx = prey.x + prey.vx * (lead + 0.15) - dy * 0.22 * sign;
                c.ty = prey.y + prey.vy * (lead + 0.15) + dx * 0.22 * sign;
            } else {
                c.tx = prey.x + prey.vx * lead;
                c.ty = prey.y + prey.vy * lead;
            }
            // exhausted but stubborn hunters keep going a little slower
            *frac = if c.chase_t > 12.0 + 2.0 * agg { 0.85 } else { 1.0 };
        }
        true
    }

    fn move_creature(&mut self, c: &mut Creature, frac: f32, dt: f32) {
        let def = c.def();
        let mut dx = c.tx - c.x;
        let mut dy = c.ty - c.y;
        let d = (dx * dx + dy * dy).sqrt();
        let mut want = 0.0;
        // (how far to the next turn, when it is picking its way round walls)
        let mut leg = None;
        if d > 4.0 && frac > 0.0 {
            dx /= d;
            dy /= d;
            // personal-space avoidance and predator spacing (not while chasing, eating, courting)
            if !matches!(c.state, State::Hunting | State::Feeding | State::SeekingMate | State::Courting | State::Irate | State::Drinking | State::SeekingWater | State::Duelling | State::Vendetta) {
                let reach_q = if c.sp == TREX { 1400.0 } else if c.is_carn() { 500.0 } else { 120.0 };
                let mut near = Vec::new();
                self.creature_grid.query(c.x, c.y, reach_q, &mut near);
                let (mut ax, mut ay) = (0.0f32, 0.0f32);
                for &j in &near {
                    let o = &self.creatures[j as usize];
                    if o.id == c.id || !o.alive || (o.group.is_some() && o.group == c.group) {
                        continue;
                    }
                    if c.is_carn() != o.is_carn() && c.sp != TROO {
                        continue;
                    }
                    if c.target_id == Some(o.id) {
                        continue;
                    }
                    // a youngster and its mother keep together
                    if (c.mother_id() == Some(o.id) && c.growth() < bonds::LEAVES_MOTHER) || (o.mother_id() == Some(c.id) && o.growth() < bonds::LEAVES_MOTHER) {
                        continue;
                    }
                    // a suitor coming to court is let close
                    if o.target_id == Some(c.id) && matches!(o.state, State::SeekingMate | State::Courting) {
                        continue;
                    }
                    let reach = if c.sp == TREX && o.sp == TREX {
                        1300.0
                    } else if c.sp == CARN && o.sp == CARN {
                        // (wave 3) Carnotaurus keep their own hunting grounds, if less widely than T. rex
                        900.0
                    } else if c.sp == TROO {
                        // keeps well clear of everyone, giving big animals and hunters the widest berth
                        if o.is_carn() || o.radius() > 12.0 { 320.0 } else { 160.0 }
                    } else if c.is_carn() {
                        450.0
                    } else {
                        (c.radius() + o.radius()) * 2.5 + 20.0
                    };
                    let reach = reach * self.noticed(c, o);
                    let od = dist(c.x, c.y, o.x, o.y).max(1.0);
                    if od < reach {
                        let w = 1.0 - od / reach;
                        ax += (c.x - o.x) / od * w;
                        ay += (c.y - o.y) / od * w;
                    }
                }
                if ax != 0.0 || ay != 0.0 {
                    // the closer it is to where it's going, the less it lets neighbours push it aside
                    // (otherwise it orbits food that others are already eating)
                    let push = 1.5 * (d / 180.0).clamp(0.0, 1.0);
                    (ax, ay) = (ax * push, ay * push);
                    // (neighbours that push a hunter straight back as hard as it goes forward had it tread the same
                    // spot: with somewhere to go it bends round them, just wandering it soon goes elsewhere)
                    let back = -(ax * dx + ay * dy);
                    if c.is_carn() && back > 0.7 {
                        if matches!(c.state, State::Wandering | State::SnappingInsects) {
                            c.wander_t = c.wander_t.min(2.0);
                        } else {
                            ax += dx * (back - 0.7);
                            ay += dy * (back - 0.7);
                        }
                    }
                    let nx = dx + ax;
                    let ny = dy + ay;
                    let l = (nx * nx + ny * ny).sqrt().max(0.001);
                    dx = nx / l;
                    dy = ny / l;
                }
            }
            // Swerve: a plant- or egg-eater on the move veers away from any hunter it can see close by -
            // fleeing one hunter, it won't run past another. Clever and alert animals react from further
            // off (Intelligence 5, Alertness 5: within about 170; 9 and 9: about 250) and swerve harder,
            // and they steer by where the hunter is heading, not just where it stands.
            if !c.is_carn() && !matches!(c.state, State::Defending | State::Mobbing | State::Courting | State::Irate | State::Freezing | State::Vendetta) {
                let int = c.stat(INT);
                let reach = 70.0 + 14.0 * int + 6.0 * c.stat(ALE);
                let (mut sx, mut sy) = (0.0f32, 0.0f32);
                for h in self.seen_predators(c, reach) {
                    let (hx, hy) = (c.x - h.x, c.y - h.y);
                    let hd = (hx * hx + hy * hy).sqrt().max(1.0);
                    let w = (1.0 - hd / reach).max(0.0).powi(2) * (0.2 + 0.16 * int) * if h.hunting { 1.5 } else { 1.0 };
                    sx += hx / hd * w;
                    sy += hy / hd * w;
                }
                if sx != 0.0 || sy != 0.0 {
                    let nx = dx + sx * 1.8;
                    let ny = dy + sy * 1.8;
                    let l = (nx * nx + ny * ny).sqrt().max(0.001);
                    dx = nx / l;
                    dy = ny / l;
                }
            }
            // steer round a boulder in the way, passing on whichever side it is already nearer
            {
                let ahead = (c.x + dx * 45.0, c.y + dy * 45.0);
                let mut out = Vec::new();
                self.rock_grid.query(ahead.0, ahead.1, 90.0, &mut out);
                for &i in &out {
                    let rk = self.rock_for(i as usize, c.radius());
                    let clear = rk.r + c.radius() + 10.0;
                    if rk.kind == crate::ruins::PLANE {
                        // (an aeroplane is gone round as a whole, by the nose or the tail)
                        let nav = self.nav.clone();
                        let way = nav.iter().flat_map(|n| &n.ruins.planes).find_map(|p| p.round(c.x, c.y, c.tx, c.ty, c.radius() * 0.6));
                        if let Some((wx, wy)) = way {
                            let l = dist(c.x, c.y, wx, wy).max(0.001);
                            (dx, dy) = ((wx - c.x) / l, (wy - c.y) / l);
                            break;
                        }
                        continue;
                    }
                    if dist(ahead.0, ahead.1, rk.x, rk.y) < clear && dist(c.x, c.y, rk.x, rk.y) < d + rk.r {
                        let (rx, ry) = (rk.x - c.x, rk.y - c.y);
                        let side = if dx * ry - dy * rx > 0.0 { -1.0 } else { 1.0 };
                        let (px, py) = (-dy * side, dx * side);
                        let nx = dx * 0.4 + px;
                        let ny = dy * 0.4 + py;
                        let l = (nx * nx + ny * ny).sqrt().max(0.001);
                        dx = nx / l;
                        dy = ny / l;
                        break;
                    }
                }
            }
            // (one making for a room out of a hunter's reach, or in it, is not turned aside by anything)
            if c.state == State::HoldingOut || (c.state == State::Fleeing && c.hole_t > 0.0 && (c.tx, c.ty) == c.hole) {
                (dx, dy) = ((c.tx - c.x) / d, (c.ty - c.y) / d);
            }
            // round walls and through doors (indoors.rs)
            if self.nav.is_some() {
                if let Some((wx, wy)) = self.way_round(c) {
                    let l = dist(wx, wy, c.x, c.y);
                    (dx, dy) = if l > 0.5 { ((wx - c.x) / l, (wy - c.y) / l) } else { (0.0, 0.0) };
                    leg = Some(l);
                }
            }
            // (working itself free of a corner)
            if c.side_t > 0.0 {
                c.side_t -= dt;
                (dx, dy) = (c.side.cos(), c.side.sin());
            }
            let look = 60.0 + c.radius();
            // (after the spy, straight on into the shallows)
            if leg.is_none() && !self.terrain.is_land(c.x + dx * look, c.y + dy * look) && !self.after_spy(c) {
                let base = dy.atan2(dx);
                'search: for k in 1..8 {
                    for s in [-1.0f32, 1.0] {
                        let a = base + s * k as f32 * 0.4;
                        let (ax, ay) = (a.cos(), a.sin());
                        if self.terrain.is_land(c.x + ax * look, c.y + ay * look) {
                            dx = ax;
                            dy = ay;
                            break 'search;
                        }
                    }
                }
            }
            let h0 = self.terrain.height_at(c.x, c.y);
            let h1 = self.terrain.height_at(c.x + dx * 30.0, c.y + dy * 30.0);
            let grade = (h1 - h0) / 30.0;
            let slope_factor = if grade > 0.0 { 1.0 / (1.0 + UPHILL_SLOW * grade) } else { 1.0 + DOWNHILL_BOOST * (-grade).min(0.25) };
            let mut cond = 1.0;
            if c.hunger < 5.0 || c.thirst < 5.0 {
                cond *= 0.8;
            }
            if c.health < c.max_health() * 0.3 {
                cond *= 0.7;
            }
            if c.state == State::Hunting {
                // original pursuit burst (L2126): T. rex x1.16, others x1.18
                cond *= if c.sp == TREX { 1.16 } else { 1.18 };
                // (wave 3) Carnotaurus, a long-legged sprinter built for open ground: faster still out on
                // the plains and dunes, and slowed by thick forest, where its stiff tail can't swing it round
                if c.sp == CARN {
                    cond *= match self.terrain.biome_at(c.x, c.y) {
                        Biome::Plains | Biome::Coast | Biome::Highlands => 1.08,
                        Biome::Jungle => 0.85,
                        _ => 1.0,
                    };
                }
                // the charge out of a sneak: a short burst faster still
                if c.charge_t > 0.0 {
                    cond *= self.charge_burst(c);
                }
            }
            if c.state == State::Vendetta && self.spy.is_some() {
                cond *= self.rush_at_him(&c);
            }
            if c.fracture_t > 0.0 {
                cond *= 0.62; // original fractureTimer slowdown
            }
            if c.fatigue > 82.0 {
                cond *= 0.78; // original: exhausted animals slow down
            }
            if c.bleed_t > 0.0 {
                cond *= 0.78; // original bleed slowdown
            }
            let youth = 0.6 + 0.4 * c.growth();
            want = def.max_speed * c.speed_mult() * frac * slope_factor * cond * youth * self.water_factor(c) * self.paving(c);
            if leg == Some(0.0) {
                want = 0.0;
            }
            if !matches!(c.state, State::Hunting | State::Fleeing) {
                want = want.min(d * 1.5);
            }
        }
        // Animals on the move arc round rather than reversing on the spot: the direction they travel
        // can only swing so fast (small and agile ones faster, fleeing, charging or mobbing ones
        // faster still), and a sharp turn costs speed. Direction and speed are handled apart: the
        // direction turns at up to turn_rate radians a second, and the speed eases toward what it
        // wants (3/s). (They used to be one blend - the wanted velocity was turned at most turn_rate x dt
        // from the current one, and the velocity then moved only 3 x dt of the way to it - so the real
        // turning speed went with dt squared: about right at the soak's 0.25 s steps, but at the
        // window's frame-time steps (1/60 s) an animal turned some 15 times too slowly, about a quarter
        // of a radian a second, and swept wide arcs to anything not straight ahead.)
        let turn_rate = (1.6 + 0.25 * c.stat(AGI) + 18.0 / c.radius().max(4.0)) * if matches!(c.state, State::Fleeing | State::Hunting | State::Mobbing | State::Vendetta) { 1.5 } else { 1.0 }
            // (wave 3) Carnotaurus' stiff tail: a poor turner
            * if c.sp == CARN { 0.8 } else { 1.0 };
        {
            let cur = (c.vx * c.vx + c.vy * c.vy).sqrt();
            let mut want_s = want;
            let accel = (3.0 * dt).min(1.0);
            // (close to a still target - food, water, a mate - it simply turns to it: arcing there would
            // carry it round and round)
            // (among walls it picks its way, turning on the spot)
            let near_goal = leg.is_some() || d < 120.0 && !matches!(c.state, State::Fleeing | State::Hunting);
            let a_want = dy.atan2(dx);
            let a_new = if want_s <= 0.1 {
                // stopping: it keeps its line as it slows
                c.vy.atan2(c.vx)
            } else if cur <= 4.0 || near_goal {
                a_want
            } else {
                let a_cur = c.vy.atan2(c.vx);
                let mut diff = a_want - a_cur;
                while diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                }
                while diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                let max = turn_rate * dt;
                if diff.abs() > max {
                    // a turn sharper than it can make this moment costs speed
                    want_s *= (1.0 - 0.5 * (diff.abs() - max) / std::f32::consts::PI).max(0.45);
                    a_cur + max * diff.signum()
                } else {
                    a_want
                }
            };
            let s_new = cur + (want_s - cur) * accel;
            c.vx = a_new.cos() * s_new;
            c.vy = a_new.sin() * s_new;
        }

        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 60.0, &mut near);
        let r = c.radius();
        for &j in &near {
            let o = &self.creatures[j as usize];
            if o.id == c.id || !o.alive {
                continue;
            }
            let ox = c.x - o.x;
            let oy = c.y - o.y;
            let od = (ox * ox + oy * oy).sqrt();
            let min = (r + o.radius()) * 0.9;
            if od > 0.01 && od < min {
                let push = (min - od) / min * 30.0 * dt;
                let (px, py) = (c.x + ox / od * push, c.y + oy / od * push);
                if self.holds(c, px, py) && (self.nav.is_none() || self.walls_stop(c, px, py) == (px, py)) {
                    c.x = px;
                    c.y = py;
                }
            }
        }

        let (mut nx, mut ny) = (c.x + c.vx * dt, c.y + c.vy * dt);
        // (it doesn't overrun a doorway it means to turn in at)
        if let Some(l) = leg {
            let step = dist(c.x, c.y, nx, ny);
            if step > l && step > 0.0 {
                nx = c.x + (nx - c.x) * l / step;
                ny = c.y + (ny - c.y) * l / step;
            }
        }
        // boulders are solid: slide round the edge
        {
            let mut out = Vec::new();
            self.rock_grid.query(nx, ny, 70.0, &mut out);
            for &i in &out {
                let rk = self.rock_for(i as usize, c.radius());
                let min = rk.r + c.radius() * 0.6;
                let od = dist(nx, ny, rk.x, rk.y);
                if od < min && od > 0.01 {
                    nx = rk.x + (nx - rk.x) / od * min;
                    ny = rk.y + (ny - rk.y) / od * min;
                }
            }
        }
        // walls are solid too, and take the speed that was going into them
        if self.nav.is_some() && dt > 0.0 {
            let (sx, sy) = self.walls_stop(c, nx, ny);
            if (sx, sy) != (nx, ny) {
                (c.vx, c.vy) = ((sx - c.x) / dt, (sy - c.y) / dt);
                (nx, ny) = (sx, sy);
            }
        }
        // Wedged between boulders, a boulder and a wall, or at the head of an inlet: it sets off for a moment in a direction that is free.
        if want * dt > 0.05 && c.side_t <= 0.0 && (dist(c.x, c.y, nx, ny) < want * dt * 0.05 || !self.holds(c, nx, ny)) {
            let mut out = Vec::new();
            self.rock_grid.query(c.x, c.y, 90.0, &mut out);
            let a0 = dy.atan2(dx) + if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            for k in 0..8 {
                let a = a0 + k as f32 * 2.4;
                let (px, py) = (c.x + a.cos() * 8.0, c.y + a.sin() * 8.0);
                let clear = out.iter().all(|&i| { let q = self.rock_for(i as usize, c.radius()); dist(px, py, q.x, q.y) >= (q.r + c.radius() * 0.6).min(dist(c.x, c.y, q.x, q.y) + 2.0) });
                if clear && self.holds(c, px, py) && (self.nav.is_none() || dist(self.walls_stop(c, px, py).0, self.walls_stop(c, px, py).1, px, py) < 3.0) {
                    c.side = a;
                    c.side_t = self.rng.range(0.8, 4.0);
                    break;
                }
            }
        }
        if self.holds(c, nx, ny) {
            let h0 = self.terrain.height_at(c.x, c.y);
            let h1 = self.terrain.height_at(nx, ny);
            let moved = dist(c.x, c.y, nx, ny);
            if moved > 0.05 {
                c.grade = (h1 - h0) / moved;
            }
            c.travelled += moved;
            c.x = nx;
            c.y = ny;
        } else {
            c.vx *= -0.3;
            c.vy *= -0.3;
            c.wander_t = 0.0;
        }
        c.depth = if self.spy.is_some() { self.wet_to(c.x, c.y) } else { self.terrain.depth_at(c.x, c.y) };
        c.speed_now = (c.vx * c.vx + c.vy * c.vy).sqrt();
        if c.speed_now < 1.0 {
            c.grade *= 0.9;
        }
        // (an animal standing its ground keeps facing its threat, even while it backs away)
        if c.speed_now > 2.0 && c.lunge_t <= 0.0 && c.state != State::Defending {
            let target = c.vy.atan2(c.vx);
            let mut diff = target - c.heading;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            // the body follows the direction of travel, no faster than the animal can turn
            let lim = turn_rate * 1.4 * dt;
            c.heading += (diff * (6.0 * dt).min(1.0)).clamp(-lim, lim);
        }
        c.walk_phase += c.speed_now * dt / (c.radius() * 0.9).max(3.0);
        c.x = c.x.clamp(10.0, WORLD_W - 10.0);
        c.y = c.y.clamp(10.0, WORLD_H - 10.0);
    }

    /// Wading and swimming: the deeper the water, the slower (Baryonyx is at home in it).
    pub fn water_factor(&self, c: &Creature) -> f32 {
        let w = self.terrain.water_at(c.x, c.y);
        if self.spy.is_some() && !self.terrain.is_land(c.x, c.y) {
            // (in the sea after the spy)
            return 1.0 - 0.75 * (self.terrain.sea_depth(c.x, c.y) - c.radius() * 0.01).max(0.0);
        }
        if w == Water::None || (w == Water::Seasonal && !self.ponds_active()) {
            return 1.0;
        }
        let depth = self.terrain.depth_at(c.x, c.y);
        // big bodies wade deeper water more easily
        let wade = (depth - c.radius() * 0.01).max(0.0);
        if c.sp == BARY {
            1.0 - 0.25 * wade
        } else if c.sp == DSUC {
            // (wave 2) a crocodylian is quicker in the water than on land
            1.15 - 0.1 * wade
        } else {
            (1.0 - 0.75 * wade).max(0.22)
        }
    }

    fn handle_deaths(&mut self) {
        self.bury_spy();
        self.bury_commando();
        self.bury_killers();
        let dead: Vec<Creature> = self.creatures.iter().filter(|c| !c.alive).copied().collect();
        if dead.is_empty() {
            return;
        }
        let day = self.day();
        for c in &dead {
            let meat = c.def().max_health * c.size() * 0.8;
            self.probe.carrion.meat += meat;
            self.carcasses.push(Carcass { x: c.x, y: c.y, meat, max: meat, sp: c.sp, age: 0.0, heading: c.heading, scale: c.size() * c.draw_scale(), charred: c.burn > 0.3 || c.cause == "fire" });
            if let Some(h) = self.hunt.as_mut().filter(|_| c.cause == "a hunter killer") {
                h.lit.retain(|p| self.carcasses.iter().any(|k| (k.x, k.y) == *p));
                h.lit.push((c.x, c.y));
            }
            self.stats.deaths += 1;
            lives::ends(self.time, c);
            self.hear(heard::DEATH, c.x, c.y, c.sp);
            self.hear(heard::FALL, c.x, c.y, c.sp);
            if c.cause == "predation" && !c.is_carn() {
                self.probe.caught_int[(c.stat(INT).round() as usize).min(10)] += 1;
            }
            if c.state == State::Vendetta {
                self.probe.vendetta_lost[c.sp] += 1;
            }
            if c.growth() >= 1.0 {
                temper::tally(&mut self.probe.temper, c, |t| {
                    // (old age says nothing about temperament)
                    match c.cause {
                        "old age" => {}
                        "starvation" | "thirst" => t.other_deaths += 1,
                        _ => t.killed += 1,
                    }
                });
            }
            let key = format!("{} {} {}", c.def().name, c.cause, if c.growth() < 1.0 { "juv" } else { "adult" });
            *self.causes.entry(key).or_insert(0) += 1;
            self.history.on_death(c.sp, c.cause, c.growth() < 1.0, c.age / DAY_SECONDS, c.life_frac());
            if let Some(b) = self.bookmarks.iter_mut().find(|b| b.id == c.id) {
                b.alive = false;
                b.age = c.age;
                b.death = format!("died of {} on day {}", c.cause, day);
                b.kills = c.total_kills();
                b.kill_list = c.kill_list();
                b.injuries = c.injury_text();
            }
            if c.cause != "predation" {
                let msg = format!("{} died of {}", self.name_of(c.id, c.sp), c.cause);
                self.push_log(msg, (200, 170, 170));
            }
        }
        self.creatures.retain(|c| c.alive);
        self.rebuild_index();
        for (k, c) in dead.iter().enumerate() {
            let last = !dead[..k].iter().any(|d| d.sp == c.sp) && !self.creatures.iter().any(|o| o.sp == c.sp) && !self.nests.iter().any(|n| n.sp == c.sp);
            if last {
                self.hear(heard::EXTINCT, c.x, c.y, c.sp);
            }
        }
    }

    pub fn sample(&self) -> DaySample {
        let mut s = DaySample::default();
        let mut sums = [0.0f32; 6];
        for c in self.creatures.iter().filter(|c| c.alive) {
            s.counts[c.sp] += 1;
            if c.growth() < 1.0 {
                s.juv += 1;
            } else if c.is_elder() {
                s.elder += 1;
            } else {
                s.adult += 1;
            }
            for k in 0..6 {
                sums[k] += c.stats[k];
            }
        }
        let n = self.creatures.len().max(1) as f32;
        for k in 0..6 {
            s.mean_stats[k] = sums[k] / n;
        }
        s.births = self.stats.births;
        s.deaths = self.stats.deaths;
        s.kills = self.stats.kills;
        s
    }
}

/// Run a copy of the island forward and record each hour of its clock (for the forecast window).
pub fn forecast(mut w: World, hours: u32, seed: u64, progress: std::sync::Arc<std::sync::atomic::AtomicU32>) -> Vec<DaySample> {
    w.quiet = true;
    w.stories = Default::default();
    w.rng = Rng::new(seed);
    w.effects.clear();
    let mut out = vec![w.sample()];
    let start = w.hour();
    while w.hour() < start + hours {
        let d = w.hour();
        while w.hour() == d {
            w.step(DT);
        }
        out.push(w.sample());
        progress.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    out
}

/// The same forecast as `forecast`, run a little at a time (for the browser, which has no threads).
pub struct ForecastRun {
    w: World,
    out: Vec<DaySample>,
    end: u32,
    pub done: bool,
}

impl ForecastRun {
    pub fn new(mut w: World, hours: u32, seed: u64) -> ForecastRun {
        w.quiet = true;
        w.stories = Default::default();
        w.rng = Rng::new(seed);
        w.effects.clear();
        let out = vec![w.sample()];
        let end = w.hour() + hours;
        ForecastRun { w, out, end, done: hours == 0 }
    }

    /// Runs up to `steps` simulation steps and returns how many hours were completed.
    pub fn advance(&mut self, steps: usize) -> u32 {
        let mut hours = 0;
        for _ in 0..steps {
            if self.w.hour() >= self.end {
                self.done = true;
                break;
            }
            let d = self.w.hour();
            self.w.step(DT);
            if self.w.hour() != d {
                self.out.push(self.w.sample());
                hours += 1;
            }
        }
        if self.w.hour() >= self.end {
            self.done = true;
        }
        hours
    }

    pub fn take(self) -> Vec<DaySample> {
        self.out
    }
}

#[cfg(test)]
mod might_tests {
    use super::*;

    /// An average grown animal of each kind: all stats 5.5, full size, healthy, fed.
    fn avg(w: &mut World, sp: usize) -> Creature {
        let mut c = w.new_creature(sp, 0.0, 0.0, 1.0, true, false);
        c.stats = [5.5; 6];
        c.age = c.def().breed_min_s().max(c.def().growth_s()) * 1.05;
        c.health = c.max_health();
        c.hunger = 70.0;
        c
    }

    #[test]
    fn might_ranks_the_island() {
        let mut w = World::new(1);
        let a: Vec<Creature> = (0..NSP).map(|sp| avg(&mut w, sp)).collect();
        let mut order: Vec<usize> = (0..NSP).collect();
        order.sort_by(|&x, &y| a[y].might().total_cmp(&a[x].might()));
        for &sp in &order {
            println!("{:20} fear {:4.1} mass {:7.0} might {:6.1}", SPECIES[sp].name, a[sp].fear(), a[sp].mass(), a[sp].might());
        }
        assert_eq!(order[0], TREX);
        // every other hunter keeps clear of a T. rex, except the giant croc; the rex fears none
        for sp in [DEINO, BARY, UTAH, VELO, CARN] {
            assert!(w.fears(&a[sp], &a[TREX]) && !w.fears(&a[TREX], &a[sp]), "{}", SPECIES[sp].name);
            assert!(gives_way(&a[sp], a[sp].might(), a[TREX].might()) && !w.valid_prey(&a[sp], &a[TREX], false));
        }
        // the same rule lower down the order
        assert!(w.fears(&a[UTAH], &a[CARN]) && w.fears(&a[DEINO], &a[UTAH]) && w.fears(&a[VELO], &a[DEINO]));
        assert!(!w.fears(&a[CARN], &a[UTAH]));
        // giants ignore a lone raptor; small prey don't
        assert!(!w.fears(&a[BRACH], &a[DEINO]) && !w.fears(&a[ANKY], &a[UTAH]) && w.fears(&a[DRYO], &a[VELO]));
    }

    #[test]
    fn a_deinosuchus_in_the_water_goes_unnoticed() {
        let mut w = World::new(3);
        let cells = |w: &World, wet: bool| {
            (0..GRID_W * GRID_H)
                .map(|i| (((i % GRID_W) as f32 + 0.5) * CELL_SIZE, ((i / GRID_W) as f32 + 0.5) * CELL_SIZE))
                .filter(|p| w.terrain.is_land(p.0, p.1) && if wet { matches!(w.terrain.water_at(p.0, p.1), Water::River | Water::Lake) } else { w.terrain.water_at(p.0, p.1) == Water::None })
                .step_by(97)
                .take(60)
                .collect::<Vec<_>>()
        };
        for wet in [true, false] {
            for (x, y) in cells(&w, wet) {
                let mut croc = avg(&mut w, DSUC);
                (croc.x, croc.y, croc.depth) = (x, y, w.terrain.depth_at(x, y));
                let mut prey = avg(&mut w, PARA);
                (prey.x, prey.y) = (x + 100.0, y);
                let share = w.noticed(&prey, &croc);
                assert_eq!(share, if wet { 0.1 } else { 1.0 });
                let own = avg(&mut w, DSUC);
                assert_eq!(w.noticed(&own, &croc), 1.0, "its own kind still finds it");
                assert_eq!(w.sunk_share(&croc) > 0.0, wet);
                let vision = prey.vision();
                if wet {
                    assert!(!w.can_see(&prey, &croc, vision) && w.notice_range(&prey, &croc, 100.0) < 100.0);
                    // (what lies against it is noticed all the same, unless a wall or smoke is between them)
                    prey.x = x + 20.0;
                    assert_eq!(w.can_see(&prey, &croc, vision), w.view_of(&prey, &croc) > 0.0);
                } else {
                    assert!(w.notice_range(&prey, &croc, 100.0) > 60.0);
                }
            }
        }
    }

    #[test]
    fn a_deinosuchus_lunges_from_the_water() {
        // a drinker at the bank, further off than a hunter's bite: one lunge reaches it at speed
        let mut w = World::new(3);
        let mut spots = Vec::new();
        for i in (0..GRID_W * GRID_H).step_by(7) {
            let (x, y) = (((i % GRID_W) as f32 + 0.5) * CELL_SIZE, ((i / GRID_W) as f32 + 0.5) * CELL_SIZE);
            if w.terrain.is_land(x, y) && matches!(w.terrain.water_at(x, y), Water::River | Water::Lake) && w.terrain.depth_at(x, y) > 0.5 {
                spots.push((x, y));
            }
        }
        let step = (spots.len() / 40).max(1);
        let (mut tried, mut bitten, mut fast) = (0, 0, 0);
        let mut waits = 0.0;
        for (x, y) in spots.into_iter().step_by(step) {
            w.creatures.clear();
            w.carcasses.clear();
            w.plants.iter_mut().filter(|p| p.kind == FISH).for_each(|p| p.food = 0.0);
            let mut croc = avg(&mut w, DSUC);
            (croc.x, croc.y, croc.hunger, croc.depth) = (x, y, 20.0, w.terrain.depth_at(x, y));
            let mut prey = avg(&mut w, PARA);
            let gap = croc.radius() + prey.radius() + 18.0 + 45.0;
            let Some(a) = (0..16).map(|k| k as f32 * 0.3927).find(|a| w.terrain.is_land(x + a.cos() * gap, y + a.sin() * gap) && !w.wall_between(x, y, x + a.cos() * gap, y + a.sin() * gap)) else { continue };
            (prey.x, prey.y, prey.thirst, prey.state) = (x + a.cos() * gap, y + a.sin() * gap, 20.0, State::Drinking);
            let (id, him) = (prey.id, croc.id);
            let full = prey.health;
            w.creatures.extend([croc, prey]);
            w.rebuild_index();
            tried += 1;
            let (mut top, mut when) = (0.0f32, None);
            for k in 0..60 {
                w.step(0.05);
                top = top.max(w.creatures.iter().find(|c| c.id == him).map_or(0.0, |c| c.speed_now));
                if when.is_none() && w.creatures.iter().find(|c| c.id == id).map_or(true, |c| c.health < full - 10.0) {
                    when = Some(k as f32 * 0.05);
                }
            }
            waits += when.unwrap_or(0.0);
            bitten += w.creatures.iter().find(|c| c.id == id).map_or(true, |c| c.health < full - 10.0) as u32;
            fast += (top > 100.0) as u32;
        }
        println!("{bitten} of {tried} bitten within 3 s, {fast} lunges over 100 a second, first bite after {:.2} s", waits / bitten.max(1) as f32);
        assert!(tried >= 20 && fast * 10 >= tried * 8 && bitten * 10 >= tried * 7);
    }

    #[test]
    fn a_hurt_or_young_rex_loses_its_standing() {
        let mut w = World::new(1);
        let mut carn = avg(&mut w, CARN);
        carn.hunger = 15.0;
        let mut rex = avg(&mut w, TREX);
        assert!(!w.valid_prey(&carn, &rex, false), "a healthy rex is left alone, even by a starving hunter");
        rex.health = rex.max_health() * 0.1;
        rex.wound_serious = 100.0;
        rex.lost_limb = true;
        println!("crippled rex {:.0} v Carnotaurus {:.0}", rex.might(), carn.might());
        assert!(w.valid_prey(&carn, &rex, false), "a dying one is fair game");
        let mut young = avg(&mut w, TREX);
        young.born = true;
        young.age = 0.0;
        assert!(young.might() < carn.might() && w.valid_prey(&carn, &young, false));
    }

    #[test]
    fn appetite_follows_body_size() {
        let mut w = World::new(1);
        let a: Vec<f32> = (0..NSP).map(|sp| avg(&mut w, sp).calorie_mult()).collect();
        assert!(a[PSIT] < a[DRYO] && a[DRYO] < a[STRU] && a[STRU] < a[PARA] && a[PARA] < a[TRIC] && a[TRIC] < a[BRACH]);
        // food gives the same share of a day's water however small the eater
        let c = avg(&mut w, VELO);
        let share = c.food_quench() * c.def().hunger_burn * c.calorie_mult() / c.def().thirst_burn;
        assert!((share - food_water(VELO)).abs() < 1e-4);
    }

    #[test]
    fn weight_blunts_blows() {
        let m = |sp: usize| SPECIES[sp].mass;
        assert_eq!(blow_share(m(TREX), m(DRYO)), 1.0);
        assert!(blow_share(m(TRIC), m(TREX)) > 0.9 && blow_share(m(PARA), m(TREX)) < 0.75 && blow_share(m(PROTO), m(TREX)) <= 0.3);
    }

    #[test]
    fn utahraptor_picks_its_fights() {
        let mut w = World::new(1);
        let mut utah = avg(&mut w, UTAH);
        utah.stats[AGG] = 10.0;
        utah.hunger = 5.0;
        let mut tric = avg(&mut w, TRIC);
        assert!(!w.valid_prey(&utah, &tric, true), "a healthy grown giant is left alone, however bold the band");
        assert!(!w.in_trouble(&tric));
        tric.broken_leg = 100.0;
        assert!(w.in_trouble(&tric));
        // the raptor grip holds prey no heavier than the raptor
        assert!(SPECIES[STRU].mass <= SPECIES[UTAH].mass && SPECIES[PARA].mass > SPECIES[UTAH].mass);
    }

    #[test]
    fn a_rex_weighs_what_a_fight_would_cost() {
        let mut w = World::new(1);
        let (rex, anky, para) = (avg(&mut w, TREX), avg(&mut w, ANKY), avg(&mut w, PARA));
        assert!(dares(&rex, &anky) && dares(&rex, &para));
        let mut hurt = rex;
        hurt.health *= 0.4;
        assert!(!dares(&hurt, &anky) && dares(&hurt, &para), "a wounded rex leaves the tail club alone");
        assert!(w.mending(&hurt) && !w.mending(&rex));
        hurt.hunger = 20.0;
        assert!(!w.mending(&hurt), "hunger sends it out again");
    }

    #[test]
    fn raptors_bite_big_quarry_harder_together() {
        let mut w = World::new(1);
        w.creatures.clear();
        let (mut a, mut b) = (avg(&mut w, DEINO), avg(&mut w, DEINO));
        let (mut para, mut psit) = (avg(&mut w, PARA), avg(&mut w, PSIT));
        for (i, c) in [&mut a, &mut b, &mut para, &mut psit].into_iter().enumerate() {
            c.id = 90_000 + i as u32;
            (c.x, c.y) = (1000.0, 1000.0);
        }
        (a.group, b.group) = (Some(1), Some(1));
        b.target_id = Some(para.id);
        psit.adult_scale = 0.5;
        w.creatures = vec![a, b, para, psit];
        w.of_kind[DEINO] = vec![0, 1];
        assert_eq!(w.pack_on(&a, &para), 1);
        assert_eq!(w.pack_on(&a, &psit), 0, "not on prey lighter than itself");
        w.creatures[1].x += 1000.0;
        assert_eq!(w.pack_on(&a, &para), 0, "a pack-mate far off is no help");
        w.creatures[1].x -= 1000.0;
        w.creatures[1].group = Some(2);
        assert_eq!(w.pack_on(&a, &para), 0, "nor is another pack");
        assert_eq!((pack_bite(0), pack_bite(1), pack_bite(9)), (1.0, 1.5, 2.5));
    }

    #[test]
    fn a_rex_does_not_fight_an_equal_to_the_death() {
        let mut w = World::new(1);
        let rex = avg(&mut w, TREX);
        let mut beaten = rex;
        beaten.health *= 0.3;
        assert!(fight_cost(&rex, &rex) > stake(&rex));
        assert!(fight_cost(&rex, &beaten) < stake(&rex));
    }

    #[test]
    fn a_fear_of_one_kind_is_not_a_fear_of_another() {
        let mut w = World::new(1);
        let mut velo = avg(&mut w, VELO);
        while !add_loss(&mut velo, PACH) {}
        assert!(velo.is_phobic(PACH));
        for sp in (0..NSP).filter(|&sp| sp != PACH) {
            assert!(!velo.is_phobic(sp), "{}", SPECIES[sp].name);
        }
    }

    #[test]
    fn hunters_give_giants_a_wide_berth_unless_after_them() {
        let mut w = World::new(1);
        let (mut utah, mut rex) = (avg(&mut w, UTAH), avg(&mut w, TREX));
        let (anky, brach, dryo) = (avg(&mut w, ANKY), avg(&mut w, BRACH), avg(&mut w, DRYO));
        assert!(w.giant_to_avoid(&utah, &anky) && w.giant_to_avoid(&utah, &brach) && !w.giant_to_avoid(&utah, &dryo));
        utah.committed_to = Some(anky.id);
        assert!(!w.giant_to_avoid(&utah, &anky), "one it is hunting is no reason to turn aside");
        // a rex with easier game about leaves a sound Ankylosaurus alone; a starving one tries it
        assert!(!w.valid_prey(&rex, &anky, false));
        rex.hunger = 15.0;
        assert!(w.valid_prey(&rex, &anky, false));
    }

    #[test]
    fn light_animals_dodge_the_blows_of_heavy_ones() {
        let mut w = World::new(1);
        let a: Vec<Creature> = (0..NSP).map(|sp| avg(&mut w, sp)).collect();
        let p = |c: usize, by: usize| dodge_chance(&a[c], &a[by]);
        assert!((p(DEINO, ANKY) - 0.33).abs() < 0.01 && (p(DEINO, PARA) - 0.33).abs() < 0.01);
        assert!((p(DRYO, TREX) - 0.33).abs() < 0.01 && p(PACH, TREX) > 0.3);
        assert_eq!(p(DEINO, PROTO), 0.0, "small prey is no slower than the raptor");
        assert_eq!(p(DRYO, DEINO), 0.0);
        assert_eq!(p(CARN, BRACH), 0.0, "a Carnotaurus is no dodger");
        let mut quick = a[DEINO];
        quick.stats[AGI] = 9.0;
        assert!(dodge_chance(&quick, &a[ANKY]) > 0.5);
        quick.state = State::Sleeping;
        assert_eq!(dodge_chance(&quick, &a[ANKY]), 0.0);
    }

    #[test]
    fn raptors_leave_the_worst_giants_alone() {
        let mut w = World::new(1);
        w.creatures.clear();
        let deino = avg(&mut w, DEINO);
        let (anky, tric) = (avg(&mut w, ANKY), avg(&mut w, TRIC));
        let mut calf = avg(&mut w, TRIC);
        calf.born = true;
        calf.age = 0.1 * calf.def().growth_s();
        calf.health = calf.max_health();
        assert!(!w.valid_prey(&deino, &anky, true));
        w.creature_grid.clear();
        assert!(!w.guarded(&calf));
        w.creatures.push(tric);
        w.creature_grid.insert(0, tric.x, tric.y);
        assert!(w.guarded(&calf) && !w.valid_prey(&deino, &calf, true), "its mother is beside it");
    }

    #[test]
    fn its_own_kind_crowds_an_animal_most() {
        let mut w = World::new(1);
        w.creatures.clear();
        for (sp, n) in [(DEINO, 8), (UTAH, 1), (DRYO, 30)] {
            for _ in 0..n {
                let c = avg(&mut w, sp);
                w.creatures.push(c);
            }
        }
        w.creature_grid.clear();
        for i in 0..w.creatures.len() {
            w.creature_grid.insert(i as u32, 0.0, 0.0);
        }
        let (deino, utah) = (w.creatures[0], w.creatures[8]);
        assert!(w.prey_per_rival(&utah, 500.0) > 2.0 * w.prey_per_rival(&deino, 500.0));
    }
}
