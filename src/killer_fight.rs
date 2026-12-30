// How a hunter killer fights: the pulse rifle, teeth and claws, grenades, flares, shock traps, the yell and the blue laser.
// It aims by what it saw last (`Killer::seen`), never by where he is: what it hits is whatever stands in the way of the pulse.
//
// It is after his life, and fond of its own.* It circles to where he isn't pointing his gun, fires, and is gone from there; it comes
// in with its teeth when his hands are full or he is badly hurt; and once it has been hurt enough it leaves, eats, heals, and comes back.

use super::*;
#[path = "killer_nerve.rs"]
pub mod nerve;
#[path = "killer_stalk.rs"]
pub mod stalk;
#[path = "killer_plays.rs"]
pub mod plays;
#[path = "killer_learns.rs"]
pub mod learns;
#[path = "killer_green.rs"]
pub mod green;
use green::*;

/// The pulse rifle: seconds of charging*, when the aim is set, damage to anything*, how long animals stand stunned*, how far it
/// reaches, and from how far off it is heard by the hunters that come to see.
pub const CHARGING: f32 = 1.5;
pub const LOCKED: f32 = 1.12;
const PULSE: f32 = 50.0;
/// What it does to him: a fifth or so more than it did* (Jon, 27 Dec 2026: "let it do extra damage"). Two still kill him, and one doesn't.
const PULSE_HIM: f32 = 60.0;
const STUNS: f32 = 2.0;
const PULSE_FAR: f32 = 640.0;
const PULSE_DRAWS: f32 = 2600.0;
const PULSE_SCARES: f32 = 420.0;
/// Pulses that burst (Jon, 30 Dec 2026: "have it do 2m area of effect damage and fires more frequently"): on trial, so only where
/// `pulses_burst` says so. One goes off where it strikes, or at the place it was aimed at, and does this share of its harm to everything within 2 m
/// (30 units to the metre) with no wall between; whatever it strikes itself takes all of it. Then the seconds to its next pulse, whether that one hit
/// or not; how long it leaves him be after hurting him; and the seconds between its green salvos.
pub const BURST: f32 = 60.0;
const BURST_SHARE: f32 = 0.5;
const SOON: (f32, f32) = (2.0, 3.2);
const SOON_AFTER: f32 = 2.0;
pub(super) const SOON_GREEN: (f32, f32) = (4.0, 6.0);
/// The rifle charges so many times faster, too; and with a clear line from so near to so far it comes before everything but a rush that has begun, a
/// dash out of his sight, and wounds of this much in the last few seconds. (It was ready far oftener than it got to fire: less than once a fight.)
const QUICK: f32 = 1.4;
const FIRST: (f32, f32) = (110.0, 600.0);
const FIRST_HOT: f32 = 90.0;
/// How long the ring of one shows.
pub const BURST_SHOWS: f32 = 0.45;
/// How far its aim strays (radians).
const STRAYS: f32 = 0.022;
/// Between a pulse and the next at him: it moves first. After one that hit, or a bite, it draws off for longer, to see what that did
/// before it risks his guns again: his chance to break away or see to himself. And it sizes him up before the first.
const MOVES_ON: (f32, f32) = (5.0, 8.0);
const DRAWS_OFF: (f32, f32) = (9.0, 13.0);
pub const SIZES_UP: f32 = 2.5;
/// Nor does it use its teeth in the moment it finds him.
pub(super) const NOT_AT_ONCE: f32 = 1.5;
/// It doesn't stay to be shot at. Once it has hurt him, been hurt (`SMARTS`), or got nowhere for `BOUT` seconds, it slips off out of
/// his sight and leaves him be for so long (after a hit, or without one); then it has to find him again. Nearer than `CORNERED` it fights.
const LULL_HIT: (f32, f32) = (120.0, 200.0);
const LULL: (f32, f32) = (75.0, 130.0);
/// But for a scratch it stays: a man with more health than this left (one pulse of the rifle takes 60, so two never follow each other).
const PRESSES: f32 = 65.0;
const BOUT: f32 = 150.0;
/// It closes in with its teeth when it suspects that he is low on rounds and he isn't shooting back* (Jon, 27 Dec 2026): when he hasn't fired
/// for so long, from so far off, and again so soon after a bite. What it suspects comes of what it hears and sees (`suspects`, sure at 1):
/// it counts his shots, as many as the gun in his hands holds, hears the click of an empty one, and wonders when he stands in its sight
/// and doesn't fire, the more the longer (so many seconds make it sure).
const QUIET: f32 = 2.5;
const CLOSES: f32 = 430.0;
const WONDERS: f32 = 10.0;
const BITES_ON: (f32, f32) = (3.0, 4.5);
/// After a hit that leaves him with less than `PRESSES` it stays too, unless it is under half its health, but gives him so long.
const BREATH: f32 = 7.0;
pub(super) const CORNERED: f32 = 90.0;
/// How near it comes to him to shoot.
const STANDS_OFF: (f32, f32) = (210.0, 330.0);
/// Among many men it keeps its distance and uses the rifle (Jon, 30 Dec 2026: "the hunter needs to engage from range to fight that many people"):
/// from so far off, to the end of the rifle's reach, and its teeth only for one who comes this near. (`Muster::ranged`: battles only.)
/// (Among them it opens the rifle up: it carries farther than the men can see to shoot back well.*)
const FAR_REACH: f32 = 900.0;
const FAR_OFF: (f32, f32) = (560.0, 720.0);
/// How much farther than usual it makes them out, and how much sooner it fires again.
pub(super) const FAR_EYES: f32 = 1.5;
const FAR_GAP: f32 = 0.7;
const FAR_BITES: f32 = 85.0;
/// Against one who rolls out of its pulses it now and then only makes as if to fire. It always breaks that off before the aim is set
/// (`LOCKED`), so one who waits for the line to turn bright is never taken in; and the next is always in earnest, with its full charge.
const FEINT: f32 = 0.95;
const FEINTS_AT: f32 = 0.5;
/// While the rifle recovers it keeps behind something, if there is anything near: the more so the more his shots have hurt it.
const COVER: f32 = 260.0;
const HIDES: f32 = 3.2;
/// Teeth and claws: what they do to him, to an animal, and how often.
const BITES_HIM: f32 = 32.0;
const BITES: f32 = 46.0;
const BITE_GAP: f32 = 0.72;
/// And how often an animal bites it.
const ITS_GAP: f32 = 0.9;
/// Its plates: what is left of a shot from in front, and from any other side; and the most one shot can do.
pub const PLATES: f32 = 0.25;
pub const BACK: f32 = 0.4;
pub const WORST: f32 = 60.0;
const FRONT: f32 = 1.15;
/// And what gets through as it runs for its life, its plates folded over its back.
pub const FOLDED: f32 = 0.2;
/// And while it charges the rifle, its plates half open. (All of it until 27 Dec 2026: with the rifle that took 200 off it in one charge.)
pub const CHARGED: f32 = 0.55;
/// Nor does it stop to charge the rifle at a man who has hurt it this much in the last few seconds and still has his gun on it.
const TOO_HOT: f32 = 25.0;
/// A shot that does this much spoils its aim.
const FLINCHES: f32 = 55.0;
/// The share of its health at which it has had enough, and what it takes in a few seconds before it moves off for a moment.
/// (0.45 until "it still decides to run too readily"*, Jon, 27 Dec 2026.)
const ENOUGH: f32 = 0.3;
/// (42 until 27 Dec 2026, which was four rounds of the rifle: more nerve*.)
const SMARTS: f32 = 240.0;
/// Its own skin comes first* (Jon, 27 Dec 2026: "it should also choose self preservation especially in a bad situation like that"). Hurt
/// already, and against a man who looks unhurt and has a gun on it, this share of `SMARTS` is enough. And once he has driven it off it
/// keeps going for so long, from cover to cover: near him it no longer turns to fight, unless it has nowhere to go or sees that he can't
/// fire. (It used to turn back whenever he was nearer than `CORNERED`, and was shot for it.)
const ODDS: f32 = 0.75;
const GRIM: f32 = 14.0;
/// Driven off, it lets a thunderblast go first* (Jon, 27 Dec 2026: "Give it a 1 second area stun if it decides flee with the thunderblast
/// effect radiating out from it ... It will not attack anything 10 seconds after that stun for sure"). It stuns everything this near with
/// no wall between, him too, for so long*, and harms nothing. How near is my choice: about 9 metres, as far as the bang of his own burst
/// stuns, so that whoever shoots from further off keeps his feet. After it, it attacks nothing at all for so long*; and the other one
/// holds its fire until he can move again, and as long more as he has to get clear of any shot.
pub const THUNDER: f32 = 270.0;
pub const THUNDER_STUNS: f32 = 1.0;
/// How long the bang of his burst holds it (other animals 0.8 s): his opening burst and the rifle after it took over half its health
/// before it had done anything (Jon's fights of 27 Dec 2026). Then it dives for cover at once: `ducks`.
pub const SHAKES_OFF: f32 = 0.3;
pub const TRUCE: f32 = 10.0;
pub const THUNDER_SHOWS: f32 = 0.9;
/// How it picks its cover: this many places looked at, how far off they may be, and how much of the way there it looks at. What each
/// stretch of the way costs it: in his view, behind leaves, which hide it but stop no bullet, and behind a wall; and what an end behind
/// leaves only costs.
const COVERS: usize = 36;
const COVER_FAR: (f32, f32) = (110.0, 800.0);
const LOOKS_ALONG: f32 = 420.0;
const BARE: (f32, f32, f32, f32) = (30.0, 12.0, 3.0, 100.0);
/// And each step that it falls short of being 150 further from him.
const NEARER: f32 = 0.4;
/// How far off its blows on a door wake him (the same as any animal's).
const WAKES: f32 = 900.0;
/// How far off it minds big animals that want its life.*
const BESET: f32 = 420.0;
/// It runs from two when the second is within so many times what it covers while the rifle charges.*
const CROWDS: f32 = 1.6;
/// Grenades: how many*, how long one takes to come back (6 hours*), the fuse, how far it bursts, what it does at most, how far it throws.
pub const GRENADES: u32 = 3;
const GRENADE_BACK: f32 = DAY_SECONDS * 0.25;
pub const FUSE: f32 = 2.5;
pub const BLAST: f32 = 95.0;
const BLAST_HURTS: f32 = 42.0;
const BLAST_HURTS_HIM: f32 = 52.0;
const LOBS: f32 = 300.0;
/// Flares: how far one lights, for how long, and how long until the next.
pub const FLARE_R: f32 = 350.0;
pub const FLARE_SECS: f32 = 15.0;
const FLARE_GAP: f32 = 50.0;
/// Shock traps: how many it carries, how long one takes to come back, to arm, and to run down; how near sets it off, what it does.
const TRAPS: u32 = 2;
const TRAP_BACK: f32 = DAY_SECONDS * 0.125;
pub const TRAP_ARMS: f32 = 1.2;
pub const TRAP_SECS: f32 = 100.0;
pub const TRAP_R: f32 = 24.0;
const TRAP_HURTS: f32 = 13.0;
pub const TRAP_HOLDS: f32 = 1.4;
/// The yell: a ninth of the map*, for animals up to this size*, and how long until the next.
const YELL_GAP: f32 = 170.0;
/// A T. rex or a Carnotaurus that sees one fighting takes it for a rival*: from how far off, how likely it is to go for it (at the
/// middling Aggression of 5, and for each point more), and how long before it thinks of it again.
const RIVAL_SEES: f32 = 900.0;
const RIVAL_DARES: f32 = 0.55;
const RIVAL_BOLDER: f32 = 0.09;
const RIVAL_AGAIN: f32 = 25.0;
/// Eating: meat a second, what each second gives it back.
const EATS: f32 = 9.0;
const HEALS: f32 = 19.5;
const FILLS: f32 = 4.5;
/// It was driven off by him if it had him in sight so lately.
const FROM_HIM: f32 = 20.0;
/// Half its meals heal a wound*. A meal is one body, once it has eaten from it for so many seconds or has finished it.
const MENDS: f32 = 0.5;
const A_MEAL: f32 = 4.0;
/// It eats for a wound's sake only if it has had no news of him for so long, and no more than this share of the places where he may be
/// are within so far of it. And so long after its last meal.
const NO_HURRY: f32 = 60.0;
const CLOSE_BY: f32 = 1300.0;
const MAYBE_CLOSE: f32 = 0.12;
const BETWEEN_MEALS: f32 = 45.0;

/// It keeps out of the way of other animals*, and fights one only if it must: for its food once it is this hungry, or when it can't get
/// away: the animal is as fast as it is, it is held up, or it has run for so long and still has it on its heels.
const NEEDS_IT: f32 = 28.0;
const RUNS: f32 = 14.0;
const AS_FAST: f32 = 0.93;
/// It gets out of the way of a big animal that is after it once that is so near.
const TOO_NEAR: f32 = 230.0;
/// And lets no other hunter bump into it.
const ELBOWS: f32 = 90.0;
/// It leaves alone what is this near a big hunter that is awake, a body or an animal to kill, unless it needs it.
const GUARDED: (f32, f32) = (280.0, 650.0);
/// How far off it makes out a big animal.
const SPOTS: f32 = 700.0;
/// It gives big hunters that are awake so wide a berth, and what is armoured or horned so much. (killer_walks)
pub(super) const BERTH: (f32, f32) = (290.0, 150.0);
/// How long its two roars last (Jon's recordings, `killer_yell_1` and `_2`). It roars to clear animals off (above), and of its own
/// accord*: in a fight, and now and then as it looks for him, so that he may hear from far off where one is. So long from one to the next.
pub const ROARS: [f32; 2] = [5.3, 4.8];
/// Jon, 27 Dec 2026: "it should also be roaring more, in combat and in general, as an intimidation tactic" (these were 20 to 34 and 150 to
/// 300 s). While it looks for him within so long of a fight with him, he is to know that it is still about. And as it comes at him with its
/// teeth, if its last roar began so long ago.
const ROARS_AT_HIM: (f32, f32) = (11.0, 19.0);
const ROARS_AFAR: (f32, f32) = (60.0, 130.0);
const ROARS_NEAR: (f32, f32) = (22.0, 45.0);
const STILL_ABOUT: f32 = 120.0;
const ROARS_COMING: f32 = 7.0;
/// It yells as it joins a fight with him, unless it was in one so lately.
const JOINS_AGAIN: f32 = 15.0;
/// How far these send the smaller animals running; and near it, any roar roots them to the spot for a moment first.*
const FRIGHT_AT_HIM: f32 = 500.0;
pub const FRIGHT_AFAR: f32 = 900.0;
const ROOTS: (f32, f32) = (320.0, 1.2);

/// Whether it gets away from cover to cover: he has just driven it off, or it is badly hurt.
pub(super) fn hides(k: &Killer, c: &Creature) -> bool {
    k.arms.grim > 0.0 || k.plan == Plan::Break && c.health < VIGOUR * ENOUGH
}

pub fn yell_reach() -> f32 {
    (WORLD_W * WORLD_H / 9.0 / std::f32::consts::PI).sqrt()
}

/// A roar under way: which this is of all it has given, which recording, and how much longer it goes on. It breaks off when the
/// hunter draws off or dies.*
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Roar {
    pub n: u32,
    pub take: u8,
    pub left: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Beam {
    pub t: f32,
    /// The animal it is aimed at (none: him).
    pub at: Option<u32>,
    pub a: f32,
    pub feint: bool,
    /// How far off he will be when it fires, as it reckons.
    #[serde(default)]
    pub far: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Arms {
    pub beam: Option<Beam>,
    pub shoot_t: f32,
    pub bite_t: f32,
    /// How much longer it keeps up a rush at him.
    pub rush: f32,
    pub side: f32,
    pub spot_t: f32,
    pub grenades: u32,
    pub grenade_t: f32,
    pub lob_t: f32,
    pub traps: u32,
    pub trap_t: f32,
    pub drop_t: f32,
    pub flare_t: f32,
    pub yell_t: f32,
    pub door_cd: f32,
    pub aside_t: f32,
    pub last: f32,
    /// What it has lost in the last few seconds.
    pub smart: f32,
    /// For so long yet it runs for its life from him, and doesn't turn on him again but for want of any other way. (Not saved.)
    #[serde(skip)]
    pub grim: f32,
    /// For so long after its thunderblast it attacks nothing.* (Not saved.)
    #[serde(skip)]
    pub truce: f32,
    /// He has taken a shard, and it is to roar.* (Not saved.)
    #[serde(skip)]
    pub answers: bool,
    /// Until it may fire its green pulses again, and since when they have been gathering. (killer_green.rs; not saved.)
    #[serde(skip)]
    pub green_t: f32,
    #[serde(skip)]
    pub gathers: Option<f32>,
    /// Its leaps and its ducking behind things (killer_nerve.rs; not saved).
    /// How many shots he had fired when it last looked, and when that last changed.
    #[serde(skip)]
    shots: u32,
    #[serde(skip)]
    shot_at: f32,
    #[serde(skip)]
    clicks: u32,
    /// How strongly it suspects that he is out of rounds: see `CLOSES`.
    #[serde(skip)]
    pub suspects: f32,
    #[serde(skip)]
    pub leap: Option<(f32, f32)>,
    #[serde(skip)]
    pub leap_t: f32,
    #[serde(skip)]
    pub aimed_t: f32,
    #[serde(skip)]
    pub duck: Option<nerve::Duck>,
    #[serde(skip)]
    pub duck_at: f32,
    /// Whether it is held by his smoke, when it last saw some, and when it may next give ground for fear of it. (killer_learns.rs)
    #[serde(skip)]
    pub in_smoke: bool,
    #[serde(skip)]
    pub smoked: Option<f32>,
    #[serde(skip)]
    pub clear_at: f32,
    /// Stalking him, its last charge (seconds left of it, and whether it has had it), so long nothing turns its rush, and when it may next
    /// answer a burst and cover its vanishing with a blast. (killer_stalk.rs)
    #[serde(skip)]
    pub stalk: Option<stalk::Stalk>,
    #[serde(skip)]
    pub play: plays::Play,
    #[serde(skip)]
    pub played: plays::Played,
    #[serde(skip)]
    pub frenzy: f32,
    #[serde(skip)]
    pub spent: bool,
    #[serde(skip)]
    pub bold: f32,
    #[serde(skip)]
    pub answer_at: f32,
    /// How much longer a sight of him or a shot of his that hit it keeps it sharp (killer_sense.rs); the shot alone; and when it last saw him.
    #[serde(skip)]
    pub keen_t: f32,
    #[serde(skip)]
    pub hit_t: f32,
    #[serde(skip)]
    pub saw_at: f32,
    /// The last print it followed before they gave out: it doesn't go over those again, only on to fresher ones.
    #[serde(skip)]
    pub trail_end: u32,
    /// It has lost him in a fight, and presses on after him. (killer_press.rs)
    #[serde(skip)]
    pub press: Option<press::Press>,
    /// When it last saw him out of doors, and when it saw him go into a house. (`on_steps`)
    #[serde(skip)]
    pub out_at: f32,
    #[serde(skip)]
    pub saw_in: f32,
    pub threat: Option<u32>,
    pub threat_t: f32,
    pub voice_t: f32,
    /// (For the checks: it leaves the rifle alone.)
    #[serde(skip)]
    pub melee_only: bool,
    /// He has just hit it hard enough to spoil its aim, and which animal has hurt it last.
    pub(super) flinch: bool,
    /// Whether the last harm it came to was his doing.
    #[serde(skip)]
    pub his: bool,
    /// It stood stunned a moment ago. (For its diary.)
    #[serde(skip)]
    pub reels: bool,
    /// The body it is eating from, and how much of a meal that has been; those it has had its meal from; and when it will next go and
    /// eat for a wound's sake.
    #[serde(skip)]
    meal: ((f32, f32), f32),
    #[serde(skip)]
    eaten: Vec<(f32, f32)>,
    #[serde(skip)]
    pub mend_at: f32,
    /// It is running from men who came near it. (killer_pack.rs)
    #[serde(skip)]
    pub(super) off: bool,
    pub foe: Option<(usize, f32)>,
    /// How long it has been running from animals.
    #[serde(skip)]
    pub(in crate::sim) run_t: f32,
    fired: f32,
    pub laser_t: f32,
    /// It keeps behind cover for so much longer; and the last time it only made as if to fire.
    pub hide_t: f32,
    feinted: bool,
    /// When big animals last had it on the run.
    pub hunted: f32,
    pub roar: Option<Roar>,
    pub roars: u32,
    /// Until it roars again of its own accord.
    pub roar_t: f32,
    /// When its last roar began, and when it was last in a fight with him. (Not saved.)
    #[serde(skip)]
    roared: f32,
    #[serde(skip)]
    fought: f32,
    /// When it was last in a fight with him, or joined one: see `JOINS_AGAIN`. (Not saved.)
    #[serde(skip)]
    pub joined: f32,
}

impl Default for Arms {
    fn default() -> Arms {
        Arms { play: Default::default(), played: Default::default(), stalk: None, in_smoke: false, smoked: None, clear_at: 0.0, trail_end: 0, frenzy: 0.0, spent: false, bold: 0.0, answer_at: 0.0, keen_t: 0.0, hit_t: 0.0, saw_at: -1e9, press: None, out_at: -1e9, saw_in: -1e9, roared: -1e9, fought: 0.0, clicks: 0, suspects: 0.0, shots: 0, shot_at: -1e9, leap: None, leap_t: 0.0, aimed_t: 0.0, duck: None, duck_at: 0.0, green_t: 0.0, gathers: None, his: false, reels: false, grim: 0.0, truce: 0.0, answers: false, meal: ((0.0, 0.0), 0.0), eaten: Vec::new(), mend_at: 0.0, off: false, beam: None, shoot_t: 0.8, bite_t: 0.0, rush: 0.0, side: 1.0, spot_t: 0.0, grenades: GRENADES, grenade_t: 0.0, lob_t: 0.0, traps: TRAPS, trap_t: 0.0, drop_t: 0.0, flare_t: 0.0, yell_t: 20.0, door_cd: 0.0, aside_t: 0.0, last: VIGOUR, smart: 0.0, threat: None, threat_t: 0.0, voice_t: 0.0, melee_only: false, flinch: false, foe: None, run_t: 0.0, fired: -1e9, laser_t: 0.0, hide_t: 0.0, feinted: false, hunted: -1e9, roar: None, roars: 0, roar_t: 60.0, joined: 0.0 }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Flare {
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

impl Flare {
    pub fn lights(&self, x: f32, y: f32) -> bool {
        self.t < FLARE_SECS && dist(self.x, self.y, x, y) < FLARE_R
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Nade {
    pub from: (f32, f32),
    pub x: f32,
    pub y: f32,
    pub t: f32,
    beeped: u8,
    /// The commando who threw it (squad.rs); 0: a hunter's.
    #[serde(skip)]
    pub by: u32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Trap {
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

impl Nade {
    /// One on its way. (For pictures.)
    pub fn at(from: (f32, f32), to: (f32, f32), t: f32) -> Nade {
        Nade { from, x: to.0, y: to.1, t, beeped: 9, by: 0 }
    }
    pub fn mans(from: (f32, f32), to: (f32, f32), by: u32) -> Nade {
        Nade { from, x: to.0, y: to.1, t: 0.0, beeped: 0, by }
    }
}

/// What they have out in the world, and what is to be seen of it.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Show {
    pub flares: Vec<Flare>,
    pub nades: Vec<Nade>,
    pub traps: Vec<Trap>,
    /// Pulses just fired (from, to, age), blasts, yells, and laser lines to Deinonychus.
    pub bolts: Vec<(f32, f32, f32, f32, f32)>,
    pub blasts: Vec<(f32, f32, f32)>,
    pub yells: Vec<(f32, f32, f32)>,
    /// Thunderblasts, the same.
    #[serde(skip)]
    pub thunder: Vec<(f32, f32, f32)>,
    /// Green pulses on their way, and the splashes of those that struck something. (killer_green.rs; not saved.)
    #[serde(skip)]
    pub greens: Vec<Green>,
    #[serde(skip)]
    pub splashes: Vec<(f32, f32, f32)>,
    /// Where pulses have burst.
    #[serde(skip)]
    pub rings: Vec<(f32, f32, f32)>,
    pub lasers: Vec<(u32, u32, f32)>,
    pub(super) blows: Vec<(usize, usize, u32)>,
}

impl Arms {
    /// It turns to another man: what it had begun against the last one is off, and it counts this one's shots afresh. (killer_pack.rs)
    pub(super) fn turns_to(&mut self, shots: u32, clicks: u32, now: f32) {
        (self.beam, self.gathers, self.duck, self.stalk, self.press, self.leap) = (None, None, None, None, None, None);
        (self.rush, self.bold, self.suspects, self.spot_t, self.hide_t) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (self.shots, self.clicks, self.shot_at) = (shots, clicks, now);
        (self.out_at, self.saw_in, self.trail_end) = (-1e9, -1e9, 0);
    }
}

impl World {
    /// Whether one of the other men it knows of would see it there. (Test battles only: elsewhere there are none.)
    pub(super) fn others_see(&self, p: (f32, f32), r: f32) -> bool {
        self.muster.eyes.iter().any(|e| dist(e.0, e.1, p.0, p.1) < 600.0 && self.shows_at(*e, p, r))
    }

    /// Hands and teeth: everything they do that touches the island.
    pub(super) fn hunt_acts(&mut self, h: &mut Hunt, dt: f32) {
        for q in &mut self.stunned {
            q.1 -= dt;
        }
        self.stunned.retain(|q| q.1 > 0.0);
        self.show_goes_on(h, dt);
        for i in 0..h.killers.len() {
            let Some(&ci) = self.index.get(&h.killers[i].id) else { continue };
            let mut c = self.creatures[ci];
            if !c.alive {
                continue;
            }
            let mut k = h.killers[i].clone_out();
            self.body_goes_on(h, &mut k, &mut c, dt);
            let reels = self.is_dazed(c.id);
            self.notes_smoke(h, &mut k, &c);
            if reels && !k.arms.reels {
                h.book.bursts += (nerve::on() && self.spy.as_ref().map_or(false, |s| s.dazed.iter().any(|d| d.0 == c.id && d.1 <= 1.0))) as u32;
                let by = self.spy.as_ref().and_then(|s| s.dazed.iter().find(|d| d.0 == c.id)).map_or("", |d| if d.1 > 1.0 { "by your smoke" } else { "by the bang of your burst" });
                h.jot(self.time, &c, "stunned", by, (c.x, c.y));
                // (a dive begun before it goes on afresh after it)
                (k.arms.duck, k.arms.duck_at) = (None, 0.0);
            }
            if k.arms.reels && !reels {
                self.answers_burst(h, &mut k, &c);
            }
            k.arms.reels = reels;
            if std::mem::take(&mut k.arms.answers) && !reels && k.plan != Plan::Break {
                // (he has taken a shard: it roars where it is, and gets up for it if it sleeps*)
                if k.plan == Plan::Sleep {
                    (k.plan, k.since, k.nap) = (Plan::Search, 0.0, 0.0);
                }
                self.roars(h, &mut k, &c, FRIGHT_AFAR);
            }
            if reels {
                (c.vx, c.vy, c.speed_now) = (0.0, 0.0, 0.0);
                k.arms.beam = None;
            } else {
                let his = self.spy.as_ref().and_then(|s| self.get(s.id)).map_or(0.0, |q| q.health);
                if stalk::intent(&k) {
                    k.noted = h.struck;
                } else if h.struck > k.noted && nerve::on() && k.plan == Plan::Fight && c.health > VIGOUR * if his > PRESSES || stalk::on() { ENOUGH } else { 0.5 } {
                    // (it presses on, but gives him a moment: a short one after a scratch)
                    k.noted = h.struck;
                    let wait = if self.pulses_burst(h) { SOON_AFTER } else if his > PRESSES { 4.0 } else { BREATH };
                    k.arms.shoot_t = k.arms.shoot_t.max(wait);
                    k.arms.bite_t = k.arms.bite_t.max(if his > PRESSES { BITES_ON.0 } else { wait });
                    k.arms.green_t = k.arms.green_t.max(wait);
                }
                if h.struck > k.noted {
                    // one of them has hurt him: both give him room, and wait for what that did
                    k.noted = h.struck;
                    k.lull = self.time + h.rng.range(LULL_HIT.0, LULL_HIT.1);
                    k.arms.smart = 0.0;
                    if k.plan == Plan::Fight {
                        self.breaks_off(h, &mut k, &c, None);
                    }
                }
                self.roars_by_itself(h, &mut k, &c);
                self.minds_animals(h, &mut k, &mut c, dt);
                // (killer_fire.rs)
                let flames = self.minds_fire(&mut k, &mut c, dt);
                if flames {
                    (k.arms.leap, k.arms.duck) = (None, None);
                } else {
                    self.leaps(h, &mut k, &c, dt);
                }
                // (a rifle that fires to any side needn't be stood still for)
                let moves = self.aims_as_it_goes(h, &k);
                let mut held = !flames && self.charges(h, &mut k, &mut c, dt) && !moves;
                let clear = flames || !held && self.gives_room(&mut k, &c);
                if !held && !clear {
                    if k.plan == Plan::Break && self.pulses_burst(h) {
                        if let Some(g) = k.seen.filter(|g| self.time - g.at < 1.0) {
                            let (d, to) = (dist(c.x, c.y, g.x, g.y), (g.y - c.y).atan2(g.x - c.x));
                            self.fires_first(h, &mut k, &c, &g, d, to, true);
                        }
                    }
                    held = match k.plan {
                        Plan::Fight => self.fights(h, &mut k, &mut c, dt),
                        Plan::Feed => self.feeds(h, &mut k, &mut c, dt),
                        Plan::Prey(id) => self.preys(h, &mut k, &mut c, id),
                        Plan::Sleep => {
                            k.nap -= dt;
                            k.owed = (k.owed - dt).max(0.0);
                            true
                        }
                        _ => false,
                    };
                }
                if stalk::on() && k.plan == Plan::Break && hides(&k, &c) {
                    k.pace = k.pace.max(stalk::FLEES);
                }
                if k.plan != Plan::Fight {
                    k.arms.stalk = None;
                }
                let pace = k.pace;
                if flames {
                    k.pace = CHARGE;
                } else if held {
                    k.pace = 0.0;
                }
                self.killer_walks(h, &mut k, &mut c, dt);
                k.pace = pace;
                self.looks_about(&mut k, &c, dt);
            }
            if matches!(k.plan, Plan::Break | Plan::Sleep) || self.is_dazed(c.id) {
                k.arms.roar = None;
            }
            h.tally.time[match k.plan { Plan::Search => 0, Plan::Trail(..) => 1, Plan::House(_) => 2, Plan::Fight => 3, Plan::Break => 4, Plan::Feed => 5, Plan::Prey(_) => 6, Plan::Sleep => 7 }] += dt;
            c.state = match k.plan {
                Plan::Sleep => State::Sleeping,
                Plan::Feed if c.speed_now < 5.0 => State::Feeding,
                Plan::Break => State::Fleeing,
                _ => State::Wandering,
            };
            // (whatever chases it gives up after a while, as with anything that runs)
            c.flee_t = if k.plan == Plan::Break && self.time - k.arms.hunted < 2.5 { 0.5 } else { 0.0 };
            c.sleep_t = if k.plan == Plan::Sleep { 1.0 } else { 0.0 };
            // (so that he is warned of it as of any hunter)
            c.target_id = self.spy.as_ref().filter(|_| k.plan == Plan::Fight).map(|s| s.id);
            self.creatures[ci] = c;
            h.killers[i] = k;
        }
        // Deinonychus and they leave each other alone*
        let ids = &self.killer_ids;
        for q in self.creatures.iter_mut().filter(|q| q.sp == DEINO && !ids.contains(&q.id)) {
            if q.target_id.map_or(false, |t| ids.contains(&t)) {
                q.target_id = None;
                q.committed_to = None;
            }
            if q.irate_at.map_or(false, |t| ids.contains(&t)) {
                q.irate_at = None;
                q.irate = 0.0;
                if q.state == State::Vendetta {
                    q.state = State::Wandering;
                }
            }
        }
    }

    /// Timers, wounds, and what has just been done to it.
    fn body_goes_on(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) {
        c.group = None;
        c.breed_cd = f32::MAX;
        (c.hunger, c.thirst, c.fatigue) = (90.0, 90.0, 0.0);
        (c.panic, c.irate, c.flee_t, c.stumble_t) = (0.0, 0.0, 0.0, 0.0);
        c.irate_at = None;
        c.losses = [0; NSP];
        c.phobia = 0;
        c.heed = Heed::None;
        c.lure = Lure::None;
        c.age = c.def().growth_s() * 1.3;
        for t in [&mut c.hurt_t, &mut c.lunge_t, &mut c.attack_cd, &mut c.wound_minor, &mut c.wound_serious, &mut c.broken_leg, &mut c.bleed_t, &mut c.blood_t] {
            *t = (*t - dt).max(0.0);
        }
        if c.bleed_t > 0.0 && c.blood_t <= 0.0 {
            c.blood_t = 0.5;
            self.drip(c.x, c.y, 2.0);
        }
        let a = &mut k.arms;
        for t in [&mut a.bold, &mut a.shoot_t, &mut a.bite_t, &mut a.rush, &mut a.spot_t, &mut a.lob_t, &mut a.drop_t, &mut a.flare_t, &mut a.yell_t, &mut a.door_cd, &mut a.threat_t, &mut a.voice_t, &mut a.laser_t, &mut a.hide_t, &mut a.roar_t, &mut a.grim, &mut a.truce, &mut a.green_t] {
            *t = (*t - dt).max(0.0);
        }
        a.roar = a.roar.map(|r| Roar { left: r.left - dt, ..r }).filter(|r| r.left > 0.0);
        a.smart = (a.smart - 12.0 * dt).max(0.0);
        a.run_t = if k.plan == Plan::Break && self.time - a.hunted < 2.5 { a.run_t + dt } else { (a.run_t - 0.4 * dt).max(0.0) };
        if a.grenades < GRENADES {
            a.grenade_t += dt;
            if a.grenade_t >= GRENADE_BACK {
                a.grenade_t = 0.0;
                a.grenades += 1;
            }
        }
        if a.traps < TRAPS {
            a.trap_t += dt;
            if a.trap_t >= TRAP_BACK {
                a.trap_t = 0.0;
                a.traps += 1;
            }
        }
        a.keen_t = (a.keen_t - dt).max(0.0);
        a.hit_t = (a.hit_t - dt).max(0.0);
        let lost = a.last - c.health;
        if lost > 0.5 && !a.flinch {
            // (whichever animal is at it)
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, 110.0, &mut near);
            let by = near.iter().map(|&j| &self.creatures[j as usize]).find(|q| q.alive && (q.target_id == Some(c.id) || q.irate_at == Some(c.id)));
            if let Some(q) = by {
                if k.plan == Plan::Fight {
                    h.scene(self.time, format!("a {} bit one in the middle of its fight with him", q.def().name));
                }
                a.foe = Some((q.sp, self.time));
            }
            let by = by.or(near.iter().map(|&j| &self.creatures[j as usize]).filter(|q| q.id != c.id && q.alive).min_by(|p, q| dist(p.x, p.y, c.x, c.y).total_cmp(&dist(q.x, q.y, c.x, c.y))));
            // (his own shots and arrows: he goes about as a creature too, and was taken for the nearest animal until 27 Dec 2026)
            let his = self.spy.as_ref().filter(|_| a.his).and_then(|s| self.get(s.id));
            if let Some(q) = his {
                h.jot(self.time, c, "hit", format!("by you, from {:.0} away, while {:?}, {lost:.0} lost, health {:.0}", dist(q.x, q.y, c.x, c.y), k.plan, c.health), (q.x, q.y));
            } else if by.is_none() {
                h.jot(self.time, c, "bitten", format!("by nothing near, {lost:.0} lost {:?}", k.plan), (c.x, c.y));
            } else if let Some(q) = by {
                h.jot(self.time, c, "bitten", format!("by a {} ({:?}) while {:?}, {lost:.0} lost, health {:.0}", q.def().name, q.state, k.plan, c.health), (q.x, q.y));
            }
        }
        a.last = c.health;
        if lost > 0.5 {
            h.tally.beasts.hurt += if a.his { 0.0 } else { lost };
            h.file(c.id).harmed(lost, std::mem::take(&mut a.his));
            a.smart += lost;
            // (an animal's bite doesn't: it stands and fires)
            if std::mem::take(&mut a.flinch) {
                a.beam = None;
                a.gathers = None;
                a.rush = if a.bold > 0.0 { a.rush } else { 0.0 };
                a.shoot_t = a.shoot_t.max(0.8);
            }
            if a.voice_t <= 0.0 {
                a.voice_t = 1.0;
                self.says("killer_hurt", 0.9, c.x, c.y, 1400.0);
            }
            if k.plan == Plan::Sleep {
                k.nap = 0.0;
            }
            if c.health < VIGOUR * ENOUGH && k.plan != Plan::Break && !self.sees_it_through(k, c) {
                let his = k.seen.map_or(false, |g| self.time - g.at <= FROM_HIM);
                if his && self.is_spent(k) {
                    // (it has had its last charge: out of his sight first, and then away)
                    if k.arms.stalk.is_none() {
                        self.leaves(h, k, c);
                    }
                } else if k.arms.frenzy <= 0.0 && !(his && (self.last_charge(h, k, c, false) || self.saves_it(h, k, c))) {
                    self.breaks_off(h, k, c, Some(his));
                }
            }
        }
    }

    pub(super) fn says(&mut self, name: &'static str, volume: f32, x: f32, y: f32, reach: f32) {
        if let Some(s) = self.spy.as_mut() {
            s.cue_at(name, volume, x, y, reach);
        }
    }

    /// It draws off. `driven`: it was forced to, by him or (false) by an animal; otherwise it does so of its own accord, having hurt him or
    /// got nowhere.
    fn breaks_off(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, driven: Option<bool>) {
        h.tally.broke_off += 1;
        if let Some(his) = driven {
            h.file(c.id).fled[!his as usize] += 1;
        }
        k.arms.beam = None;
        k.arms.rush = 0.0;
        (k.arms.duck, k.arms.stalk, k.arms.frenzy, k.arms.bold) = (None, None, 0.0, 0.0);
        k.arms.grim = if driven == Some(true) { GRIM } else { 0.0 };
        k.plan = Plan::Break;
        k.set_out();
        k.pace = CHARGE;
        k.goal = self.way_off(h, k, c);
        if driven.is_some() {
            self.thunders(h, k, c);
        } else {
            self.drops_trap(h, k, c);
        }
        self.says("killer_retreat", 1.0, c.x, c.y, 1800.0);
    }

    /// It is off for good, and he doesn't see it go. (killer_stalk.rs)
    pub(in crate::sim) fn steals_away(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        h.tally.broke_off += 1;
        h.file(c.id).fled[0] += 1;
        (k.arms.beam, k.arms.gathers, k.arms.duck, k.arms.stalk) = (None, None, None, None);
        (k.arms.rush, k.arms.bold, k.arms.smart, k.arms.frenzy) = (0.0, 0.0, 0.0, 0.0);
        k.arms.grim = GRIM;
        k.lull = k.lull.max(self.time + TRUCE);
        k.plan = Plan::Break;
        k.set_out();
        k.pace = CHARGE;
        k.goal = self.way_off(h, k, c);
        h.jot(self.time, c, "steals away", format!("health {:.0}", c.health), k.goal);
    }

    /// The thunderblast as it flees: see `THUNDER`.
    pub(in crate::sim) fn thunders(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        if k.arms.truce > 0.0 {
            return;
        }
        k.arms.truce = TRUCE;
        k.lull = k.lull.max(self.time + TRUCE);
        h.tally.thunder += 1;
        h.show.thunder.push((c.x, c.y, 0.0));
        self.says("killer_thunder", 1.0, c.x, c.y, 3500.0);
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, THUNDER + 60.0, &mut near);
        for &j in &near {
            let q = &self.creatures[j as usize];
            if q.alive && q.id != c.id && !self.is_spy(q.id) && dist(q.x, q.y, c.x, c.y) - q.radius() <= THUNDER && !self.wall_between(c.x, c.y, q.x, q.y) {
                let id = q.id;
                if !self.stunned.iter().any(|s| s.0 == id && s.1 > THUNDER_STUNS) {
                    self.stunned.retain(|s| s.0 != id);
                    self.stunned.push((id, THUNDER_STUNS));
                }
            }
        }
        let him = self.spy.as_ref().map(|s| (s.x, s.y)).filter(|p| dist(p.0, p.1, c.x, c.y) <= THUNDER && !self.wall_between(c.x, c.y, p.0, p.1));
        let Some(mut s) = self.spy.take() else { return };
        if let Some(p) = him {
            s.stunned = THUNDER_STUNS;
            // (nor does he go on fanning: until 27 Dec 2026 a burst he had begun ran on)
            (s.fanning, s.fan_t) = (false, 0.0);
            s.strikes.clear();
            s.note("A thunderblast! You can't move for a second.");
            h.tally.thunder_him += 1;
            // (nothing is to hit him while he stands there: no grenade near him goes off, and the other one doesn't fire or come at him)
            h.show.nades.retain(|n| dist(n.x, n.y, p.0, p.1) > BLAST * 2.0);
            h.show.greens.clear();
            for q in &mut h.killers {
                q.arms.beam = q.arms.beam.filter(|b| b.at.is_some());
                q.arms.rush = 0.0;
                q.arms.shoot_t = q.arms.shoot_t.max(THUNDER_STUNS);
                q.arms.bite_t = q.arms.bite_t.max(THUNDER_STUNS + 0.5);
            }
        }
        h.jot(self.time, c, "thunderblast", if him.is_some() { "you were stunned" } else { "" }, (s.x, s.y));
        // (as loud as thunder)
        self.gunshot(&mut s, c.x, c.y, PULSE_SCARES, PULSE_DRAWS, None, false);
        self.spy = Some(s);
    }

    /// The big animals that want its life, within `reach`: which, where, whether the rifle holds it just now, and the gap between them.
    fn beasts_after(&self, c: &Creature, reach: f32) -> Vec<(u32, (f32, f32), bool, f32)> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, reach, &mut near);
        let mut out: Vec<_> = near
            .iter()
            .map(|&j| &self.creatures[j as usize])
            .filter(|q| q.alive && q.id != c.id && (q.target_id == Some(c.id) || q.irate_at == Some(c.id)) && !self.is_spy(q.id) && !self.is_killer(q.id) && q.growth() > 0.6)
            .filter(|q| self.too_much(q) || q.is_carn() && q.radius() > c.radius() * 1.05)
            .map(|q| (q.id, (q.x, q.y), self.is_dazed(q.id), dist(q.x, q.y, c.x, c.y) - q.radius() - c.radius()))
            .collect();
        out.sort_by(|a, b| a.3.total_cmp(&b.3).then(a.0.cmp(&b.0)));
        out
    }

    /// Whether it stands up to an animal that is after it. It would rather be gone*, but for a meal that it needs, or when that is no use.
    fn stands_to(&self, k: &Killer, c: &Creature, q: &Creature) -> bool {
        let needs = matches!(k.plan, Plan::Feed | Plan::Prey(_)) && k.hunger < NEEDS_IT;
        let legs = CHARGE * k.legs() * c.injury_speed().max(WOUNDED);
        needs || k.plan == Plan::Fight || k.stuck > 0.3 || k.arms.run_t > RUNS || q.def().max_speed * q.speed_mult() * AS_FAST > legs
    }

    /// The nearest animal, big enough to hurt it, that has come for it or walks up to it to drive it off; else the nearest hunter that is
    /// awake and about to bump into it (false). (Its own prey, the Deinonychus and the other one aside.)
    fn too_close(&self, k: &Killer, c: &Creature) -> Option<(u32, bool)> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, TOO_NEAR + 30.0, &mut near);
        let mut best: Option<(f32, u32, bool)> = None;
        for q in near.iter().map(|&j| &self.creatures[j as usize]) {
            if !q.alive || q.id == c.id || q.sp == DEINO || q.growth() < 0.5 || q.state == State::Sleeping || q.flee_t > 0.0 || k.plan == Plan::Prey(q.id) || self.is_spy(q.id) || self.is_killer(q.id) || self.is_dazed(q.id) || !(self.too_much(q) || q.is_carn() && q.radius() > c.radius() * 0.65) {
                continue;
            }
            let d = dist(q.x, q.y, c.x, c.y) - q.radius() - c.radius();
            // (a big one that comes to the body it is eating from means to have it)
            let wants_it = k.plan == Plan::Feed && q.is_carn() && q.radius() > c.radius() * 0.9 && d < ELBOWS + 60.0;
            let after = q.target_id == Some(c.id) || q.irate_at == Some(c.id) || wants_it;
            if d < if after { TOO_NEAR } else if q.is_carn() { ELBOWS } else { 25.0 } && best.map_or(true, |b| (!after, d) < (!b.2, b.0)) {
                best = Some((d, q.id, after));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Whether a big hunter that is awake is within `reach` of a place, as far as it can see from where it is.
    fn hunter_by(&self, c: &Creature, (x, y): (f32, f32), reach: f32) -> bool {
        self.creature_grid.any(x, y, reach, |j| {
            let q = &self.creatures[j as usize];
            q.alive && q.id != c.id && q.sp != DEINO && q.is_carn() && q.radius() > c.radius() * 1.02 && q.state != State::Sleeping && !self.is_spy(q.id) && !self.is_killer(q.id) && dist(q.x, q.y, x, y) < reach && self.can_see(c, q, SPOTS * self.vision_mult())
        })
    }

    /// What its bite does to an animal. (Hide and bulk tell against it.)
    fn bite_on(&self, q: &Creature) -> f32 {
        BITES * if q.sp == ANKY { 0.3 } else if self.too_much(q) { 0.2 } else { 1.0 }
    }

    /// It is firing at an animal that is upon it, or has its teeth in one, and lives to finish: running from it now would only turn its
    /// back.*
    fn sees_it_through(&self, k: &Killer, c: &Creature) -> bool {
        if let Some(q) = match k.plan { Plan::Prey(id) => self.get(id), _ => None }.filter(|q| q.alive && dist(q.x, q.y, c.x, c.y) < c.radius() + q.radius() + 30.0) {
            let (takes, lasts) = ((q.health / self.bite_on(q)).ceil() * BITE_GAP, (c.health / q.damage()).ceil() * ITS_GAP);
            if takes < lasts {
                return true;
            }
        }
        let Some((b, q)) = k.arms.beam.and_then(|b| Some((b, self.get(b.at?)?))) else { return false };
        let bites = ((CHARGING - b.t) / 0.9).ceil();
        c.health > q.damage() * bites + 5.0
    }

    /// Two big animals at once are more than it can hold with one rifle, and hurt it won't stand up to one that is too much for its teeth:
    /// it runs, away from all of them.* (It is faster than most, and takes them on one at a time when they string out.)
    fn runs_from_beasts(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        if k.arms.melee_only {
            return;
        }
        // (it has no quarrel with any of them: it is off before that comes to anything*)
        if k.arms.beam.is_none() && k.plan != Plan::Break && k.plan != Plan::Fight {
            if let Some((q, after)) = self.too_close(k, c).and_then(|(id, after)| Some((*self.get(id)?, after))).filter(|q| !self.stands_to(k, c, &q.0)) {
                k.nap = 0.0;
                k.pause = 0.0;
                if after {
                    h.tally.beasts.dodged += 1;
                    k.arms.hunted = self.time;
                    k.plan = Plan::Break;
                    k.set_out();
                    k.pace = CHARGE;
                    k.goal = self.way_off(h, k, c);
                } else if k.aside.is_none() && !(k.plan == Plan::Feed && c.speed_now < 5.0) {
                    let a = (c.y - q.y).atan2(c.x - q.x);
                    let at = |t: f32| (c.x + (a + t).cos() * 150.0, c.y + (a + t).sin() * 150.0);
                    if let Some(p) = [0.0f32, 0.7, -0.7, 1.3, -1.3].iter().map(|t| at(*t)).find(|p| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 && !self.wall_between(c.x, c.y, p.0, p.1)) {
                        (k.aside, k.arms.aside_t) = (Some(p), 1.2);
                        k.pace = k.pace.max(CRUISE);
                    }
                }
            }
        }
        if k.plan == Plan::Sleep {
            return;
        }
        let after = self.beasts_after(c, BESET);
        let Some(near) = after.iter().find(|q| !q.2).copied() else { return };
        // (the second is nearly upon it too: until then it can hold the first)
        let both = after.get(1).map_or(false, |q| self.get(q.0).map_or(false, |b| q.3 < self.closes_in(b) * CROWDS));
        let weak = c.health < VIGOUR * 0.65;
        let great = self.get(near.0).map_or(false, |q| self.too_much(q));
        let firing = k.arms.beam.map_or(false, |b| b.at == Some(near.0)) && self.sees_it_through(k, c);
        if k.plan == Plan::Break {
            k.arms.hunted = self.time;
            // (straight away from them, whatever it was making for)
            let off = turn_between((c.y - near.1 .1).atan2(c.x - near.1 .0), (k.goal.1 - c.y).atan2(k.goal.0 - c.x)).abs();
            if off > 1.2 || dist(c.x, c.y, k.goal.0, k.goal.1) < 120.0 {
                k.goal = self.way_off(h, k, c);
                k.set_out();
                k.pace = CHARGE;
            }
        } else if both || weak && !firing && (great || near.3 < 160.0) {
            let what = if both { "two big animals at once" } else { "a big animal" };
            h.scene(self.time, format!("{what} drove one off{}", if k.plan == Plan::Fight { " in the middle of its fight with him" } else { "" }));
            self.thunders(h, k, c);
            k.arms.beam = None;
            k.arms.rush = 0.0;
            k.arms.hunted = self.time;
            if k.plan != Plan::Break {
                self.says("killer_retreat", 1.0, c.x, c.y, 1800.0);
                h.file(c.id).fled[1] += 1;
            }
            k.plan = Plan::Break;
            k.set_out();
            k.pace = CHARGE;
            k.goal = self.way_off(h, k, c);
        }
    }

    /// Where to run from the animals after it, if any are: the way that goes by none of them, over ground it can run on.
    fn way_clear(&self, h: &mut Hunt, k: &Killer, c: &Creature) -> Option<(f32, f32)> {
        let after = self.beasts_after(c, BESET);
        if after.is_empty() {
            return None;
        }
        let him = k.seen.filter(|g| self.time - g.at < 15.0).map(|g| (g.x, g.y));
        let mut others = Vec::new();
        self.creature_grid.query(c.x, c.y, 900.0, &mut others);
        others.retain(|&j| {
            let q = &self.creatures[j as usize];
            q.alive && matches!(q.sp, TREX | CARN) && q.growth() > 0.6 && after.iter().all(|a| a.0 != q.id) && self.can_see(c, q, SPOTS * self.vision_mult())
        });
        let mut best = None;
        for n in 0..20 {
            let (a, r) = ((n as f32 + h.rng.range(-0.4, 0.4)) * std::f32::consts::TAU / 20.0, h.rng.range(450.0, 850.0));
            let at = |t: f32| (c.x + a.cos() * r * t, c.y + a.sin() * r * t);
            let dry = |q: (f32, f32)| self.terrain.is_land(q.0, q.1) && self.terrain.depth_at(q.0, q.1) <= 0.4;
            if [0.15, 0.35, 0.6, 1.0].iter().any(|t| !dry(at(*t))) || self.wall_between(c.x, c.y, at(0.15).0, at(0.15).1) {
                continue;
            }
            let p = at(1.0);
            // (how the chase would go: how near any of them comes if it runs that way, and how near they are in the end)
            let mut v = f32::MAX;
            for q in &after {
                let Some(b) = self.get(q.0) else { continue };
                let (mut x, mut y) = q.1;
                let (pace, bulk) = (b.def().max_speed * b.speed_mult(), b.radius() + c.radius());
                let (mut least, mut last) = (f32::MAX, 0.0);
                for i in 1..=16 {
                    let t = i as f32 * 0.25;
                    let me = (c.x + a.cos() * CHARGE * t, c.y + a.sin() * CHARGE * t);
                    if !(q.2 && t < 1.5) {
                        let to = (me.1 - y).atan2(me.0 - x);
                        let go = (pace * 0.25).min(dist(x, y, me.0, me.1));
                        (x, y) = (x + to.cos() * go, y + to.sin() * go);
                    }
                    last = dist(x, y, me.0, me.1) - bulk;
                    least = least.min(last);
                }
                v = v.min(least + 0.3 * last);
            }
            v -= 120.0 * others.iter().filter(|&&j| { let q = &self.creatures[j as usize]; dist(q.x, q.y, p.0, p.1) < 220.0 }).count() as f32;
            v -= him.map_or(0.0, |m| if dist(p.0, p.1, m.0, m.1) < dist(c.x, c.y, m.0, m.1) { 25.0 } else { 0.0 });
            if best.map_or(true, |b: (f32, (f32, f32))| v > b.0) {
                best = Some((v, p));
            }
        }
        best.map(|b| b.1)
    }

    /// Whether he plainly has the better of it, as far as it can see: unhurt, his hands ready, and a gun in them that points its way.
    fn outgunned(&self, k: &Killer, c: &Creature) -> bool {
        k.seen.map_or(false, |g| {
            let aimed = turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < 0.5;
            self.time - g.at < 1.0 && !g.open && !g.weak && aimed && self.spy.as_ref().map_or(false, |s| s.gun().is_some() || s.tool == Tool::Bow)
        })
    }

    /// Whether one who has just been driven off would still turn on him this near: he can't fire just now and it is fit enough, or it is
    /// stuck where it is.
    pub(in crate::sim) fn turns_on_him(&self, k: &Killer, c: &Creature) -> bool {
        k.arms.truce <= 0.0 && (k.arms.grim <= 0.0 && c.health > VIGOUR * ENOUGH || k.stuck > 0.8 || k.seen.map_or(false, |g| g.open || g.weak) && c.health > VIGOUR * 0.5)
    }

    /// The quickest way out of the sight of one who stands at `from`: the place that is hidden from there, with the least of the way to
    /// it in his view, and that the less the nearer to him.
    fn to_cover(&self, h: &mut Hunt, c: &Creature, from: (f32, f32), away: f32) -> Option<(f32, f32)> {
        self.cover_within(h, c, from, away, COVER_FAR)
    }

    /// The same, so far off.
    pub(super) fn cover_within(&self, h: &mut Hunt, c: &Creature, from: (f32, f32), away: f32, far: (f32, f32)) -> Option<(f32, f32)> {
        let shows = |x: f32, y: f32| self.view_share(from.0, from.1, x, y) > 0.0 && self.line_of_sight(from.0, from.1, x, y) && !self.view_blocked(from.0, from.1, x, y, c.radius()) || self.others_see((x, y), c.radius());
        let walled = |x: f32, y: f32| self.view_share(from.0, from.1, x, y) <= 0.0 && self.muster.eyes.is_empty();
        let mut best: Option<(f32, (f32, f32))> = None;
        for n in 0..COVERS {
            // (never back past him)
            let a = away + ((n as f32 + h.rng.range(0.0, 1.0)) / COVERS as f32 - 0.5) * 4.0;
            let r = h.rng.range(far.0, far.1);
            let at = |t: f32| (c.x + a.cos() * t, c.y + a.sin() * t);
            let p = at(r);
            if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.4 || self.indoors(p.0, p.1) || shows(p.0, p.1) {
                continue;
            }
            let mut cost = if self.wall_between(c.x, c.y, at(40.0).0, at(40.0).1) { 200.0 } else { 0.0 } + if walled(p.0, p.1) { 0.0 } else { BARE.3 };
            // (cover that is no further from him is soon no cover)
            cost += NEARER * (dist(c.x, c.y, from.0, from.1) + 150.0 - dist(p.0, p.1, from.0, from.1)).max(0.0);
            let mut t = 15.0;
            while t < r.min(LOOKS_ALONG) {
                let q = at(t);
                cost += if walled(q.0, q.1) {
                    BARE.2
                } else if shows(q.0, q.1) {
                    BARE.0 * (1.0 + 120.0 / dist(q.0, q.1, from.0, from.1).max(40.0))
                } else {
                    BARE.1
                };
                cost += if self.terrain.depth_at(q.0, q.1) > 0.3 { 30.0 } else { 0.0 };
                t += 30.0;
            }
            if best.map_or(true, |b| cost < b.0) {
                best = Some((cost, p));
            }
        }
        best.map(|b| b.1)
    }

    /// Somewhere well away from the animals after it; or else from where it saw him last (or from what hurt it), out of his sight if it can be.
    pub(super) fn way_off(&self, h: &mut Hunt, k: &Killer, c: &Creature) -> (f32, f32) {
        if let Some(p) = self.way_clear(h, k, c) {
            return p;
        }
        let from = word_of(k).filter(|w| self.time - w.2 < 30.0).map(|w| (w.0, w.1)).unwrap_or((c.x - c.heading.cos() * 80.0, c.y - c.heading.sin() * 80.0));
        let away = (c.y - from.1).atan2(c.x - from.0);
        if hides(k, c) {
            if let Some(p) = self.to_cover(h, c, from, away) {
                return p;
            }
        }
        let mut best = (f32::MIN, (c.x, c.y));
        for _ in 0..16 {
            let (a, r) = (away + h.rng.range(-1.3, 1.3), h.rng.range(500.0, 1000.0));
            let p = (c.x + a.cos() * r, c.y + a.sin() * r);
            if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.4 {
                continue;
            }
            let v = dist(p.0, p.1, from.0, from.1) + if self.line_of_sight(from.0, from.1, p.0, p.1) { 0.0 } else { 300.0 };
            if v > best.0 {
                best = (v, p);
            }
        }
        best.1
    }

    // ---------------------------------------------------------------- other animals

    /// Peace with the Deinonychus, and what they have seen; and whatever is coming for it.
    /// The big hunters that see it fight know one of their own kind of beast, and may well come for it.*
    fn rivals_look(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let now = self.time;
        if !(matches!(k.plan, Plan::Fight | Plan::Prey(_)) && c.speed_now > 0.0 || now - k.arms.fired < 5.0) {
            return;
        }
        h.rivals.retain(|r| now - r.1 < RIVAL_AGAIN);
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, RIVAL_SEES, &mut near);
        for &j in &near {
            let mut q = self.creatures[j as usize];
            let free = q.alive && matches!(q.sp, TREX | CARN) && q.growth() > 0.7 && q.health > q.max_health() * 0.5 && q.irate_at != Some(c.id) && q.flee_t <= 0.0 && !matches!(q.state, State::Sleeping | State::Vendetta | State::Duelling) && !self.is_dazed(q.id);
            if !free || h.rivals.iter().any(|r| r.0 == q.id) || k.plan == Plan::Prey(q.id) || !self.can_see(&q, c, q.vision() * self.vision_mult() * 1.4) {
                continue;
            }
            h.rivals.push((q.id, now));
            if h.rng.chance((RIVAL_DARES + RIVAL_BOLDER * (q.stat(AGG) - 5.0)).clamp(0.1, 0.95)) {
                self.startled(&mut q);
                self.enrage(&mut q, c);
                self.creatures[j as usize] = q;
                h.tally.rivals += 1;
                let what = format!("a {} saw one {} and came for it", q.def().name, if k.plan == Plan::Fight { "fighting him" } else { "fighting" });
                h.scene(now, what);
            }
        }
    }

    fn minds_animals(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) {
        if k.arms.threat_t > 0.0 {
            return;
        }
        k.arms.threat_t = 0.3;
        // (asleep, it still wakes to something big that walks up to it)
        self.runs_from_beasts(h, k, c);
        if k.plan == Plan::Sleep {
            return;
        }
        self.rivals_look(h, k, c);
        let _ = dt;
        let now = self.time;
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 340.0, &mut near);
        let mut worst: Option<(f32, u32)> = None;
        // (the nearest that it won't put up with)
        let mut foe: Option<(f32, u32)> = None;
        for &j in &near {
            let q = self.creatures[j as usize];
            let d = dist(q.x, q.y, c.x, c.y);
            if q.id == c.id || !q.alive || self.is_spy(q.id) || self.is_killer(q.id) || q.state == State::Sleeping {
                continue;
            }
            if q.sp == DEINO {
                if d < SPEAKS && q.growth() > 0.6 && k.arms.laser_t <= 0.0 && h.truce.iter().all(|t| t.0 != q.id || now - t.1 > SPEAKS_AGAIN) && !self.wall_between(q.x, q.y, c.x, c.y) {
                    h.truce.retain(|t| t.0 != q.id && now - t.1 < SPEAKS_AGAIN);
                    h.truce.push((q.id, now));
                    h.show.lasers.push((c.id, q.id, 0.0));
                    k.arms.laser_t = 3.0;
                    self.says("killer_laser", 0.8, c.x, c.y, 1100.0);
                    if let Some(w) = h.witnesses.iter().find(|w| w.0 == q.id).copied() {
                        if k.lead.map_or(true, |l| w.3 > l.at + 2.0) {
                            h.tally.told += 1;
                        }
                        let i = Clue { what: Sign::Deino, x: w.1, y: w.2, err: 70.0, at: w.3, head: None };
                        let at = h.killers.iter().position(|q| q.id == k.id).unwrap();
                        std::mem::swap(&mut h.killers[at], k);
                        self.learn(h, at, i);
                        std::mem::swap(&mut h.killers[at], k);
                    }
                }
                continue;
            }
            let after = q.target_id == Some(c.id) || q.irate_at == Some(c.id);
            // (one that minds its own business it leaves alone and walks round, unless that one stands over its food or won't let it by)
            let away = q.state == State::Fleeing || q.flee_t > 0.0;
            let held_up = match k.plan { Plan::Feed => k.hunger < NEEDS_IT && dist(q.x, q.y, k.goal.0, k.goal.1) < 230.0, _ => k.stuck > 0.8 };
            let looms = q.is_carn() && q.radius() > c.radius() * 1.05 && d < if k.plan == Plan::Feed { 300.0 } else { 170.0 + q.radius() } && !away && held_up;
            // (a display of temper from far off is no fight yet: it goes on its way)
            let near = if !after { 260.0 } else if q.state == State::Irate { 200.0 } else { 330.0 };
            if (after || looms) && d < near && k.plan != Plan::Prey(q.id) {
                if worst.map_or(true, |w| d < w.0) {
                    worst = Some((d, q.id));
                }
                if (looms || self.stands_to(k, c, &q)) && foe.map_or(true, |w| d < w.0) {
                    foe = Some((d, q.id));
                }
            }
        }
        if k.arms.threat.is_none() && foe.is_some() {
            h.tally.beasts.came += 1;
        }
        k.arms.threat = foe.map(|w| w.1);
        h.tally.beasts.after += if worst.is_some() { 0.3 } else { 0.0 };
        let big = |q: &Creature| q.alive && q.id != c.id && q.sp != DEINO && q.is_carn() && q.radius() > 14.0 && q.state != State::Sleeping && k.plan != Plan::Prey(q.id) && !self.is_killer(q.id) && !self.is_spy(q.id);
        h.tally.beasts.near += if near.iter().map(|&j| &self.creatures[j as usize]).any(|q| big(q) && dist(q.x, q.y, c.x, c.y) < 300.0) { 0.3 } else { 0.0 };
        // a yell clears the smaller ones off, at a body above all
        let crowd = near.iter().filter(|&&j| {
            let q = &self.creatures[j as usize];
            q.alive && q.id != c.id && !self.is_spy(q.id) && !self.is_killer(q.id) && q.sp != DEINO && q.is_carn() && small_enough(q.sp) && q.state != State::Sleeping && dist(q.x, q.y, c.x, c.y) < 300.0
        }).count();
        let want = match k.plan {
            Plan::Feed => crowd >= 1,
            _ => worst.map_or(false, |w| self.get(w.1).map_or(false, |q| small_enough(q.sp) && w.0 < 140.0)) || (k.plan == Plan::Fight && crowd >= 2),
        };
        if want && k.arms.yell_t <= 0.0 && k.arms.beam.is_none() {
            self.yells(h, k, c);
        }
        // something bigger, too close: the rifle, until it can get by
        if let Some(q) = k.arms.threat.and_then(|id| self.get(id).copied()) {
            let d = dist(q.x, q.y, c.x, c.y);
            let busy = k.plan == Plan::Fight && k.sees && d > 130.0;
            // (room enough to charge the rifle, if it can't take a bite meanwhile)
            // (and no other one will be upon it before the shot is off)
            let alone = self.beasts_after(c, BESET).iter().all(|o| o.0 == q.id || o.2 || self.get(o.0).map_or(true, |b| o.3 > self.closes_in(b)));
            let room = d - q.radius() - c.radius() > self.closes_in(&q) || !(self.too_much(&q) || c.health < VIGOUR * 0.6) || k.stuck > 0.3;
            // (one that wants its life it holds where it stands, pulse after pulse*, until it is dead or has had enough)
            let held = self.is_dazed(q.id);
            let again = held && (q.target_id == Some(c.id) || q.irate_at == Some(c.id));
            if !busy && alone && (room || held) && k.arms.beam.is_none() && k.arms.shoot_t <= 0.0 && (again || !held) && self.clear_shot(c, &q) && !self.wall_between(c.x, c.y, q.x, q.y) {
                self.starts_charge(k, c, Some(q.id), (q.y - c.y).atan2(q.x - c.x));
            }
        }
    }

    /// How far an animal comes while the rifle charges.
    fn closes_in(&self, q: &Creature) -> f32 {
        q.def().max_speed * q.speed_mult() * CHARGING * 0.95
    }

    /// Something it can't beat with its teeth is nearly upon it: out from under it first. (Then the rifle; it is faster than any of them.)
    fn gives_room(&mut self, k: &mut Killer, c: &Creature) -> bool {
        let foe = match k.plan { Plan::Prey(id) => Some(id), _ => k.arms.threat };
        let Some(q) = foe.and_then(|id| self.get(id).copied()) else { return false };
        let weak = c.health < VIGOUR * 0.6;
        let near = dist(q.x, q.y, c.x, c.y) - q.radius() - c.radius();
        if !(self.too_much(&q) || weak) || k.arms.melee_only || self.is_dazed(q.id) || q.target_id != Some(c.id) && q.irate_at != Some(c.id) || near > self.closes_in(&q) {
            return false;
        }
        let away = (c.y - q.y).atan2(c.x - q.x);
        // (the way that is open: straight off, or to one side)
        let open = [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5].iter().map(|t| (c.x + (away + t).cos() * 130.0, c.y + (away + t).sin() * 130.0)).find(|p| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 && !self.wall_between(c.x, c.y, p.0, p.1));
        if let Some(p) = open {
            k.aside = Some(p);
            k.arms.aside_t = 0.25;
            k.pace = CHARGE * 1.1;
            k.pause = 0.0;
        }
        open.is_some()
    }

    /// Everything up to the size of a Parasaurolophus or a Utahraptor runs from the yell*, but not Deinonychus.
    pub(in crate::sim) fn yells(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        k.arms.yell_t = YELL_GAP;
        h.tally.yells += 1;
        self.roars(h, k, c, yell_reach());
    }

    /// It joins a fight with him, and yells* (Jon, 27 Dec 2026: "it should also yell when it engages in combat with you"), whoever began
    /// it and whether or not it has made him out. (It did only if it hadn't roared for some minutes; in his run of that day it came at him
    /// without a sound.) Not again if it only lost him for a moment.
    pub(super) fn roars_at_him(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let again = self.time - k.arms.joined < JOINS_AGAIN && k.arms.joined > 0.0;
        k.arms.joined = self.time;
        if again || k.arms.roar.is_some() {
            return;
        }
        self.roars(h, k, c, FRIGHT_AT_HIM);
        k.arms.roar_t = h.rng.range(ROARS_AT_HIM.0, ROARS_AT_HIM.1);
    }

    /// Now and then it roars for no other reason than to be heard, and to frighten him.*
    fn roars_by_itself(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        if k.plan == Plan::Fight {
            k.arms.fought = self.time;
        }
        if k.arms.stalk.is_some() || k.arms.roar_t > 0.0 || k.arms.roar.is_some() || k.arms.beam.is_some() {
            return;
        }
        let (gap, fright) = match k.plan {
            Plan::Fight => (ROARS_AT_HIM, FRIGHT_AT_HIM),
            // (not while it half notices something, nor hungry, when it would only scare off its food)
            Plan::Search | Plan::Trail(..) if !k.sees && k.notice < 0.2 && k.hunger >= HUNGRY => {
                (if k.arms.fought > 0.0 && self.time - k.arms.fought < STILL_ABOUT { ROARS_NEAR } else { ROARS_AFAR }, FRIGHT_AFAR)
            }
            _ => return,
        };
        self.roars(h, k, c, fright);
        k.arms.roar_t = h.rng.range(gap.0, gap.1);
    }

    /// The roar itself, and what it does to the smaller animals within `reach`.
    pub fn roars(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, reach: f32) {
        let a = &mut k.arms;
        let take = h.rng.below(ROARS.len());
        a.roars += 1;
        a.roared = self.time;
        a.roar = Some(Roar { n: a.roars, take: take as u8, left: ROARS[take] });
        a.roar_t = a.roar_t.max(ROARS_AT_HIM.0);
        h.tally.roars += 1;
        h.show.yells.push((c.x, c.y, 0.0));
        for j in 0..self.creatures.len() {
            let mut q = self.creatures[j];
            let d = dist(q.x, q.y, c.x, c.y);
            if !q.alive || d > reach * self.muffled(c.x, c.y, q.x, q.y).max(0.5) || q.sp == DEINO || !small_enough(q.sp) || self.is_spy(q.id) || self.is_killer(q.id) {
                continue;
            }
            self.startled(&mut q);
            (q.fx, q.fy) = (c.x, c.y);
            q.flee_t = 4.0 + 6.0 * (1.0 - d / reach);
            q.state = State::Fleeing;
            q.wander_t = 0.0;
            q.target_id = None;
            q.committed_to = None;
            q.irate_at = None;
            (q.tx, q.ty) = self.flee_point(&q);
            self.creatures[j] = q;
            if d < ROOTS.0 && !self.stunned.iter().any(|s| s.0 == q.id) {
                self.stunned.push((q.id, ROOTS.1));
            }
        }
    }

    /// No Deinonychus in the line of fire.*
    fn clear_shot(&self, c: &Creature, q: &Creature) -> bool {
        let (_, _, struck) = self.ray(c, (q.y - c.y).atan2(q.x - c.x), self.reach(c.id));
        struck.map_or(true, |j| self.creatures[j].id == q.id)
    }

    /// It does `dmg` to animal `j`.
    fn killer_hurts(&mut self, h: &mut Hunt, j: usize, dmg: f32, c: &Creature, stun: f32) {
        let mut q = self.creatures[j];
        if q.sp == DEINO || !q.alive {
            return; // (Deinonychus, itself and the other one)
        }
        if self.is_a_man(q.id) {
            // (the man it isn't after: commando.rs)
            return self.man_loses(j, dmg, (q.y - c.y).atan2(q.x - c.x), "a hunter killer", "hunter killer");
        }
        self.startled(&mut q);
        q.health -= dmg;
        q.hurt_t = 0.45;
        self.fx_as(Fx::BloodSpray, q.x, q.y, q.sp, (q.y - c.y).atan2(q.x - c.x), q.radius(), None);
        if q.health <= 0.0 {
            q.alive = false;
            q.cause = "a hunter killer";
            h.tally.kills += 1;
            h.file(c.id).killed(q.sp);
            if h.killers.iter().any(|k| k.id == c.id && k.plan == Plan::Prey(q.id)) {
                h.tally.for_food += 1;
            } else {
                let plan = h.killers.iter().find(|k| k.id == c.id).map(|k| k.plan);
                let s = format!("{} {:?} after {} irate {} plan {plan:?}", q.def().name, q.state, q.target_id == Some(c.id), q.irate_at == Some(c.id));
                h.tally.beasts.killed.push(s);
            }
            self.creatures[j] = q;
            return;
        }
        self.hear(heard::HURT, q.x, q.y, q.sp);
        injure(&mut self.rng, &mut q, c.radius(), dmg);
        (q.fx, q.fy) = (c.x, c.y);
        q.heed = Heed::None;
        q.lure = Lure::None;
        if stun > 0.0 {
            self.stunned.retain(|s| s.0 != q.id);
            self.stunned.push((q.id, stun));
        }
        if q.is_carn() && q.health < q.max_health() * 0.45 && self.rng.chance(0.75 - 0.05 * q.stat(AGG)) {
            // (enough: it goes as soon as its legs carry it)
            q.state = State::Fleeing;
            q.flee_t = 18.0;
            q.hunt_rest = 150.0;
            q.target_id = None;
            q.committed_to = None;
            q.irate_at = None;
        } else if q.radius() > c.radius() * 1.1 && (q.is_carn() || armoured(&q)) {
            self.enrage(&mut q, c);
        } else if q.irate_at != Some(c.id) {
            q.state = State::Fleeing;
            q.flee_t = 7.0;
            q.target_id = None;
            q.committed_to = None;
            q.irate_at = None;
        }
        self.creatures[j] = q;
    }

    /// Harm to him from one of their weapons. True if it landed.
    fn hurts_him(&mut self, h: &mut Hunt, dmg: f32, by: &'static str) -> bool {
        let Some(id) = self.spy.as_ref().map(|s| s.id) else { return false };
        let bled = self.spy.as_ref().map_or(0.0, |s| s.bleeding);
        let dmg = self.on_spy(id, DEINO, 0, dmg);
        h.tally.first.get_or_insert(self.time);
        let Some(s) = self.spy.as_mut() else { return false };
        s.by = by;
        if by != "hunter killer" {
            // (a pulse, a shock and a blast sear what they hit: only its teeth make him bleed)
            s.bleeding = bled;
        }
        if dmg <= 0.0 {
            return false;
        }
        h.tally.harm += dmg;
        if dmg > 20.0 {
            h.struck = self.time;
        }
        if let Some(d) = self.decoy.as_mut() {
            // (the decoy can't be hurt: see decoy.rs)
            d.harm += dmg;
            h.scene(self.time, format!("{by}: he would have lost {dmg:.0} health"));
            return true;
        }
        if let Some(&i) = self.index.get(&id) {
            let q = &mut self.creatures[i];
            q.health -= dmg;
            q.hurt_t = 0.45;
            if q.health <= 0.0 {
                q.alive = false;
                q.cause = "a hunter killer";
            }
        }
        true
    }

    // ---------------------------------------------------------------- the pulse rifle

    pub(super) fn starts_charge(&mut self, k: &mut Killer, c: &Creature, at: Option<u32>, a: f32) {
        if k.arms.melee_only || k.arms.truce > 0.0 {
            return;
        }
        k.arms.beam = Some(Beam { t: 0.0, at, a, feint: false, far: 0.0 });
        self.says("killer_charge", 1.0, c.x, c.y, 1300.0);
    }

    /// It stands, takes aim, and fires. True while it does.
    fn charges(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) -> bool {
        let Some(mut b) = k.arms.beam else { return false };
        let quick = if self.pulses_burst(h) { QUICK } else { 1.0 };
        b.t += dt * quick;
        if b.t < LOCKED {
            // (it follows him, and leads him by what he is doing now; after that he can step out of it)
            let to = match b.at {
                None if self.keeps_off(k.id) && !k.sees && k.seen.map_or(false, |g| self.time - g.at >= 0.6) => k.seen.filter(|g| self.time - g.at < pack::GOOD_FOR + 2.0).map(|g| (g.x, g.y)),
                None => k.seen.filter(|g| self.time - g.at < 1.2).map(|g| {
                    let ahead = (CHARGING - b.t) / quick + (self.time - g.at);
                    (g.x + g.vx * ahead, g.y + g.vy * ahead)
                }),
                Some(id) => self.get(id).map(|q| (q.x, q.y)),
            };
            let Some(to) = to else {
                // (nothing to aim at any more)
                k.arms.beam = None;
                k.arms.shoot_t = 1.0;
                return false;
            };
            let off = turn_between((to.1 - c.y).atan2(to.0 - c.x), b.a);
            b.a += off.clamp(-3.2 * dt, 3.2 * dt);
            b.far = dist(to.0, to.1, c.x, c.y);
        }
        if self.aims_as_it_goes(h, k) {
            k.wits.gaze = b.a;
        } else {
            c.heading = b.a;
        }
        if b.feint && b.t > FEINT {
            // (it has only seen what he does)
            k.arms.beam = None;
            (k.arms.feinted, k.arms.shoot_t, k.arms.spot_t) = (true, 0.7, 0.9);
            return false;
        }
        if b.t < CHARGING {
            k.arms.beam = Some(b);
            return true;
        }
        k.arms.beam = None;
        let a = b.a + gauss(&mut h.rng) * STRAYS * k.strays() * if b.at.is_none() { 1.0 } else { 0.3 };
        if b.at.is_none() {
            // (does he roll out of the way of them?)
            let rolled = k.sees && self.spy.as_ref().map_or(false, |s| s.dodge_t > 0.0);
            let r = &mut k.wits.habits.rolls;
            *r += if rolled { 0.35 * (1.0 - *r) } else { -0.15 * *r };
        }
        let burst = self.pulses_burst(h);
        let (mut end, _, mut struck) = self.ray(c, a, self.reach(c.id));
        if burst && b.at.is_none() && b.far > 0.0 && end > b.far + 40.0 {
            // (it goes off where he was to be)
            (end, struck) = (b.far, None);
        }
        if struck.map_or(false, |j| self.creatures[j].sp == DEINO) {
            k.arms.shoot_t = 1.0;
            return false;
        }
        let (hx, hy) = (c.x + a.cos() * end, c.y + a.sin() * end);
        h.show.bolts.push((c.x + a.cos() * 14.0, c.y + a.sin() * 14.0, hx, hy, 0.0));
        h.tally.pulses += b.at.is_none() as u32;
        h.file(c.id).pulses += b.at.is_none() as u32;
        h.jot(self.time, c, "fires", if b.at.is_none() { "at him" } else { "at an animal" }, (hx, hy));
        self.says("killer_pulse", 1.0, c.x, c.y, 4000.0);
        k.arms.fired = self.time;
        if let Some(id) = b.at {
            h.tally.beasts.shots[(k.plan != Plan::Prey(id)) as usize] += 1;
        }
        let him = self.spy.as_ref().map(|s| s.id);
        let mut hit = false;
        let id = struck.map(|j| self.creatures[j].id);
        if let Some(j) = struck {
            if id == him {
                if self.hurts_him(h, PULSE_HIM, "hunter killer's pulse rifle") {
                    h.tally.pulse_hits += 1;
                    h.file(c.id).hits += 1;
                    h.tell(self.time, c.id, "Hit you with its rifle.".into());
                    hit = true;
                    self.says("killer_hit", 0.9, hx, hy, 900.0);
                }
            } else {
                if b.at.is_none() {
                    let name = self.creatures[j].def().name;
                    h.scene(self.time, format!("a pulse meant for him hit a {name}"));
                }
                self.killer_hurts(h, j, PULSE, c, STUNS);
            }
        }
        if burst && self.pulse_bursts(h, c, (hx, hy), (PULSE_HIM, PULSE), id, "hunter killer's pulse rifle") {
            h.file(c.id).hits += 1;
            h.tally.near_hits += 1;
            h.tell(self.time, c.id, "Its pulse burst beside you.".into());
            hit = true;
        }
        // loud enough to bring others*
        if let Some(mut s) = self.spy.take() {
            self.gunshot(&mut s, c.x, c.y, PULSE_SCARES, PULSE_DRAWS, id, false);
            self.spy = Some(s);
        }
        if b.at.is_none() {
            k.arms.feinted = false;
            k.arms.shoot_t = if hit { h.rng.range(DRAWS_OFF.0, DRAWS_OFF.1) } else { h.rng.range(MOVES_ON.0, MOVES_ON.1) } * (1.0 + 0.4 * k.tired()) * if self.keeps_off(k.id) { FAR_GAP } else { 1.0 };
            if burst {
                k.arms.shoot_t = h.rng.range(SOON.0, SOON.1) * if self.keeps_off(k.id) { pack::MANY_REST } else { 1.0 };
            }
            k.arms.hide_t = HIDES;
            let side = if h.rng.chance(0.5) { 1.0 } else { -1.0 };
            // (round many men it keeps to its way: `circles`)
            if k.arms.side == 0.0 || !self.keeps_off(k.id) || pack::circles_off() {
                k.arms.side = side;
            }
            k.arms.spot_t = 0.0;
        } else {
            k.arms.shoot_t = 0.05;
            k.arms.threat_t = 0.06;
        }
        true
    }

    /// Whether their pulses burst, and come sooner: only where that is being tried.
    pub(super) fn pulses_burst(&self, h: &Hunt) -> bool {
        // (and in the battles of many men: squad.rs)
        h.stronger || !self.muster.after.is_empty()
    }

    /// It charges the rifle at him as it runs, circles or draws off, whichever way its body points* (Jon, 30 Dec 2026: "the hunter should be able to
    /// fire pulses from any direction"). Only where the pulses burst.
    pub(super) fn aims_as_it_goes(&self, h: &Hunt, k: &Killer) -> bool {
        self.pulses_burst(h) && k.arms.beam.map_or(false, |b| b.at.is_none())
    }

    /// Round him at a run while the rifle charges, where it keeps its line to him. False if it has something else to do as it charges.
    pub(super) fn strafes(&mut self, k: &mut Killer, c: &Creature, him: (f32, f32), h: &Hunt) -> bool {
        let dashes = k.arms.stalk.map_or(false, |s| s.way == stalk::Way::Away) || k.arms.duck.is_some();
        if !self.aims_as_it_goes(h, k) || dashes || k.arms.rush > 0.0 || k.arms.bold > 0.0 || k.arms.frenzy > 0.0 {
            return false;
        }
        let (d, from) = (dist(c.x, c.y, him.0, him.1).max(120.0), (c.y - him.1).atan2(c.x - him.0));
        let step = 70.0 / d;
        let to = |side: f32| (him.0 + (from + side * step).cos() * d, him.1 + (from + side * step).sin() * d);
        let open = |p: (f32, f32)| self.terrain.is_land(p.0, p.1) && self.terrain.depth_at(p.0, p.1) < 0.3 && !self.indoors(p.0, p.1) && !self.wall_between(c.x, c.y, p.0, p.1) && self.view_share(p.0, p.1, him.0, him.1) > 0.0 && self.line_of_sight(p.0, p.1, him.0, him.1);
        if k.arms.side == 0.0 {
            k.arms.side = 1.0;
        }
        let side = [k.arms.side, -k.arms.side].into_iter().find(|s| open(to(*s)));
        match side {
            Some(s) => {
                k.arms.side = s;
                (k.goal, k.pace) = (to(s), CHARGE);
            }
            None => k.pace = 0.0,
        }
        true
    }

    /// The rifle is ready and has a clear line to him: it fires, whatever else it was about. (See `FIRST`.)
    pub(super) fn fires_first(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, g: &Glimpse, d: f32, to: f32, raves: bool) -> bool {
        // (to any side, so whatever it is doing goes on)
        let go = self.pulses_burst(h)
            && k.arms.beam.is_none()
            && (k.sees || self.time - g.at < 1.0)
            && k.arms.shoot_t <= 0.0
            // (never sooner than that, whatever has hurried it: he is to have his moment)
            && k.since > SIZES_UP
            && self.time - k.arms.fired.max(h.struck) > SOON_AFTER
            && k.arms.truce <= 0.0
            && (k.arms.rush <= 0.0 || d > 160.0)
            && k.arms.frenzy <= 0.0
            && k.arms.smart < FIRST_HOT
            && (FIRST.0..FIRST.1).contains(&d)
            && c.health > VIGOUR * ENOUGH
            && !k.arms.melee_only
            && h.killers.iter().all(|q| q.id == k.id || q.arms.beam.map_or(true, |b| b.at.is_some()))
            && self.view_share(c.x, c.y, g.x, g.y) > 0.0
            && self.nothing_between(c, to, d);
        if go {
            k.arms.gathers = None;
            self.starts_charge(k, c, None, to);
        } else if self.pulses_burst(h) && k.sees && !raves && k.arms.shoot_t > 0.0 && k.arms.truce <= 0.0 {
            // (and the green ones while it recovers, wherever it is going)
            self.fires_green(h, k, c, g);
        }
        go
    }

    /// A pulse goes off at `p`: a share of its harm (`(to him, to anything else)`) to all near it but `but`, which it struck. True if he was hurt.
    pub(super) fn pulse_bursts(&mut self, h: &mut Hunt, c: &Creature, p: (f32, f32), harm: (f32, f32), but: Option<u32>, by: &'static str) -> bool {
        h.show.rings.push((p.0, p.1, 0.0));
        let mut near = Vec::new();
        self.creature_grid.query(p.0, p.1, BURST + 40.0, &mut near);
        let near: Vec<u32> = near.iter().map(|&j| &self.creatures[j as usize]).filter(|q| q.alive && Some(q.id) != but && !self.is_killer(q.id) && dist(q.x, q.y, p.0, p.1) < BURST + q.radius() * 0.5 && !self.wall_between(p.0, p.1, q.x, q.y)).map(|q| q.id).collect();
        let mut hurt = false;
        for id in near {
            if self.spy.as_ref().map_or(false, |s| s.id == id) {
                hurt = !self.spy.as_ref().map_or(false, |s| s.treed()) && self.hurts_him(h, harm.0 * BURST_SHARE, by);
            } else if let Some(&j) = self.index.get(&id) {
                self.killer_hurts(h, j, harm.1 * BURST_SHARE, c, 0.0);
            }
        }
        hurt
    }

    // ---------------------------------------------------------------- against him

    /// What it makes of his shots: whether he seems to be out of rounds and isn't shooting back (see `CLOSES`).
    fn counts_shots(&self, k: &mut Killer, d: f32, dt: f32) -> bool {
        let shots = self.spy.as_ref().map_or(0, |s| s.shots);
        let (clicks, holds) = self.spy.as_ref().map_or((0, 1), |s| (s.clicks, s.gun().map_or(5, |g| GUNS[g].holds)));
        if k.arms.shots != shots {
            // (if he fires when it took him for empty, he has loaded, and it counts afresh)
            let before = if k.arms.suspects >= 1.0 { 0.0 } else { k.arms.suspects };
            k.arms.suspects = before + shots.saturating_sub(k.arms.shots).min(holds) as f32 / holds as f32;
            (k.arms.shots, k.arms.shot_at) = (shots, self.time);
        }
        if k.arms.clicks != clicks {
            (k.arms.clicks, k.arms.suspects) = (clicks, 1.0);
        }
        let silent = k.since > QUIET && self.time - k.arms.shot_at > QUIET;
        if silent && k.sees && d < CLOSES {
            k.arms.suspects += dt / WONDERS;
        }
        nerve::on() && silent && k.arms.suspects >= 1.0
    }

    /// Whether it faces many men, and so keeps its distance. (killer_pack.rs)
    pub(super) fn keeps_off(&self, id: u32) -> bool {
        self.muster.ranged.contains(&id)
    }

    pub(super) fn reach(&self, id: u32) -> f32 {
        if self.keeps_off(id) { FAR_REACH } else { PULSE_FAR }
    }

    /// One moment of the fight with him. True if it stands still for it.
    fn fights(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) -> bool {
        k.arms.joined = self.time;
        let Some(mut g) = k.seen else { return false };
        // (what it hears of him since counts as well)
        if let Some(w) = word_of(k).filter(|w| stalk::on() && !k.sees && w.2 > g.at + 0.3) {
            g = Glimpse { x: w.0, y: w.1, vx: 0.0, vy: 0.0, at: w.2, ..g };
        }
        let ago = self.time - g.at;
        let (d, to) = (dist(c.x, c.y, g.x, g.y), (g.y - c.y).atan2(g.x - c.x));
        let fit = c.health / VIGOUR;
        // (many men: killer_pack.rs)
        if let Some(still) = self.snipes(h, k, c, &g, d, to) {
            return still;
        }
        let night = sleep::night_depth(self.time_of_day());
        let quiet = self.counts_shots(k, d, dt);
        self.fires_first(h, k, c, &g, d, to, k.arms.frenzy > 0.0);
        if self.strafes(k, c, (g.x, g.y), h) {
            return k.pace <= 0.0;
        }
        // (its last charge, or a stalk: killer_stalk.rs)
        let raves = self.raves(h, k, c, &g, dt);
        if k.plan != Plan::Fight {
            return false;
        }
        if !raves {
            self.plays(h, k, c, &g);
            if k.plan != Plan::Fight {
                return false;
            }
            if let Some(still) = self.stalks(h, k, c, &g) {
                return still;
            }
        }
        // had enough for the moment: off to one side, and a trap behind it
        // (sooner when it is hurt already and the odds are plainly bad*: he looks unhurt, his hands are ready, and the gun in them points its way)
        let had = SMARTS * if fit < 0.8 && self.outgunned(k, c) { ODDS } else { 1.0 };
        if !raves && (k.arms.smart > had || k.since > BOUT) {
            // (not for good, as long as it has something left: it only gives ground)
            if stalk::on() {
                k.since = 0.0;
                self.vanishes(h, k, c, &g);
                return false;
            }
            let driven = (k.arms.smart > had).then_some(true);
            k.arms.smart = 0.0;
            k.lull = self.time + h.rng.range(LULL.0, LULL.1);
            self.breaks_off(h, k, c, driven);
            return false;
        }
        // near enough for his smoke, which it has learned to fear
        if !raves && self.shuns_smoke(h, k, c, &g, d) {
            return false;
        }
        // a burst: out of it, and back from another side
        if let Some(still) = self.ducks(h, k, c, &g) {
            return still;
        }
        // dark, and he is hard to make out: a flare over him
        if night > 0.5 && k.arms.flare_t <= 0.0 && ago > 0.6 && d < 520.0 && h.show.flares.iter().all(|f| !f.lights(g.x, g.y)) && !self.indoors(g.x, g.y) {
            k.arms.flare_t = FLARE_GAP;
            h.tally.flares += 1;
            h.show.flares.push(Flare { x: g.x + g.vx * ago, y: g.y + g.vy * ago, t: 0.0 });
            self.says("killer_flare", 0.9, c.x, c.y, 2000.0);
        }
        // in a room, out of its sight: a grenade
        if !k.sees && ago > 0.8 && self.indoors(g.x, g.y) && self.lobs(h, k, c, (g.x, g.y)) {
            k.arms.spot_t = 2.0;
            return true;
        }
        // behind something, while the rifle recovers: it stays there a moment before it looks out again
        if k.arms.hide_t > 0.0 && !k.sees && ago < 4.0 && k.arms.shoot_t > 1.2 && k.arms.smart < 1.0 {
            k.pace = if dist(c.x, c.y, k.goal.0, k.goal.1) < 20.0 { 0.0 } else { CHARGE * 0.85 };
            return k.pace <= 0.0;
        }
        if !k.sees && self.looks_out(k, c) {
            return false;
        }
        if !k.sees && ago > 1.0 {
            // to where he went
            k.goal = (g.x + g.vx * ago.min(2.0), g.y + g.vy * ago.min(2.0));
            // (or, roused by his shot, to where it has heard him since)
            if let Some(w) = super::word_of(k).filter(|w| k.keen() > 0.0 && w.2 > g.at + 0.5) {
                k.goal = (w.0, w.1);
            }
            if !self.terrain.is_land(k.goal.0, k.goal.1) {
                k.goal = (g.x, g.y);
            }
            if let Some((b, r)) = self.nav.clone().and_then(|n| n.room_at(g.x, g.y)) {
                if !self.can_get_to(c, g.x, g.y) {
                    self.breaks_in(h, k, c, b, r, true);
                }
            }
            k.pace = if k.arms.rush > 0.0 { k.rushes() } else { CHARGE };
            if k.arms.frenzy <= 0.0 && dist(c.x, c.y, k.goal.0, k.goal.1) < 25.0 {
                k.arms.bold = 0.0;
                if press::on() && !self.indoors(g.x, g.y) {
                    // (gone from there: on after him, not round and about)
                    k.plan = Plan::Search;
                    k.since = 0.0;
                    self.begins_press(k);
                } else {
                    self.slips_round(h, k, c, &g);
                }
            }
            return false;
        }
        // teeth, when his hands are full, he is badly hurt or it is upon him already
        let covered = turn_between((c.y - g.y).atan2(c.x - g.x), g.aim).abs() < 0.5;
        // (not up a tree, where they don't reach him)
        let up = self.spy.as_ref().map_or(false, |s| s.treed());
        if up {
            (k.arms.rush, k.arms.bold) = (0.0, 0.0);
        }
        let ranged = self.keeps_off(k.id);
        let dares = !up && k.arms.truce <= 0.0 && fit > ENOUGH + 0.05 && (!ranged || d < FAR_BITES) && ((quiet && d < CLOSES) || (g.open && d < 260.0) || (g.weak && d < 240.0 && !covered) || d < 95.0);
        if dares && !self.holds_bite(h, k, &g, d) && k.arms.rush <= 0.0 && k.arms.bite_t <= 0.0 && (quiet || k.arms.spot_t < 1.5) {
            k.arms.rush = (d / 75.0).max(3.0);
            self.says("killer_rush", 1.0, c.x, c.y, 1200.0);
            if k.arms.roar.is_none() && self.time - k.arms.roared > ROARS_COMING {
                self.roars(h, k, c, FRIGHT_AT_HIM);
                k.arms.roar_t = h.rng.range(ROARS_AT_HIM.0, ROARS_AT_HIM.1);
            }
        }
        // (he fires after all, and it isn't upon him yet: it goes back to leaping about)
        if k.arms.rush > 0.0 && k.arms.bold <= 0.0 && !quiet && !g.open && !g.weak && d > 140.0 {
            k.arms.rush = 0.0;
        }
        if k.arms.rush > 0.0 {
            let Some(me) = self.spy.as_ref().map(|s| (s.id, s.kit.up.is_some())) else { return false };
            k.goal = (g.x + g.vx * 0.2, g.y + g.vy * 0.2);
            k.pace = k.rushes();
            // (it sees him through a window, and the doors are shut)
            if let Some((b, r)) = self.nav.clone().and_then(|n| n.room_at(g.x, g.y)).filter(|_| stalk::on() && !self.can_get_to(c, g.x, g.y)) {
                self.breaks_in(h, k, c, b, r, true);
            }
            let him = self.get(me.0).copied();
            if let Some(q) = him.filter(|q| k.sees && dist(q.x, q.y, c.x, c.y) < c.radius() + q.radius() + 14.0 && !self.wall_between(q.x, q.y, c.x, c.y)) {
                if !self.winds_up(c.id, q.id) {
                    c.lunge_t = 0.35;
                    c.heading = to;
                    h.tally.bites += 1;
                    h.file(c.id).bites += 1;
                    h.tell(self.time, c.id, "Bit you.".into());
                    self.fx(Fx::Bite, q.x, q.y, DEINO, c.heading, q.radius());
                    self.hurts_him(h, BITES_HIM, "hunter killer");
                    // in, and out again
                    k.arms.rush = 0.0;
                    k.arms.bite_t = if quiet { h.rng.range(BITES_ON.0, BITES_ON.1) } else { h.rng.range(6.0, 9.0) };
                    k.arms.shoot_t = k.arms.shoot_t.max(6.0);
                    k.arms.spot_t = 0.0;
                    // (and out of his sight again, unless he has nothing to shoot with)
                    if k.arms.play == plays::Play::Rush && !raves {
                        k.arms.bite_t = plays::RUSH_BITES;
                    } else if stalk::on() && !raves && !quiet && !self.indoors(c.x, c.y) {
                        self.vanishes(h, k, c, &g);
                    }
                }
                return dist(q.x, q.y, c.x, c.y) < c.radius() + q.radius() + 4.0;
            }
            return false;
        }
        // three green pulses to keep him moving, while the rifle recovers
        self.fires_green(h, k, c, &g);
        // the rifle, from where it stands
        // (never both at once: two pulses kill him, so the second waits until the first has fired)
        let other = !h.show.greens.is_empty() || k.arms.gathers.is_some() || h.killers.iter().any(|q| q.id != k.id && q.arms.beam.map_or(false, |b| b.at.is_none()));
        let hot = nerve::on() && k.arms.smart > TOO_HOT && k.arms.aimed_t > 0.0;
        if k.sees && !other && !hot && k.arms.beam.is_none() && k.arms.shoot_t <= 0.0 && d > 70.0 && d < if ranged { self.reach(k.id) * 0.97 } else { PULSE_FAR * 0.8 } && (ranged || k.arms.spot_t < 1.0) && self.view_share(c.x, c.y, g.x, g.y) > 0.0 && self.nothing_between(c, to, d) {
            self.starts_charge(k, c, None, to);
            let feint = !k.arms.feinted && k.wits.habits.rolls > FEINTS_AT && h.rng.chance(k.wits.habits.rolls * 0.6);
            if let Some(b) = k.arms.beam.as_mut() {
                b.feint = feint;
            }
            return true;
        }
        // round him, to where his gun isn't pointing
        k.pace = CHARGE * 0.85;
        if k.arms.spot_t <= 0.0 || dist(c.x, c.y, k.goal.0, k.goal.1) < 20.0 {
            k.arms.spot_t = 2.2;
            let mut best = (f32::MIN, k.goal);
            for _ in 0..12 {
                let a = g.aim + k.arms.side * h.rng.range(0.9, 2.9);
                let off = if ranged { FAR_OFF } else { STANDS_OFF };
                let r = h.rng.range(off.0, off.1);
                let p = (g.x + a.cos() * r, g.y + a.sin() * r);
                if !self.terrain.is_land(p.0, p.1) || self.terrain.depth_at(p.0, p.1) > 0.3 || self.indoors(p.0, p.1) {
                    continue;
                }
                let open = self.view_share(p.0, p.1, g.x, g.y) > 0.0 && self.line_of_sight(p.0, p.1, g.x, g.y) && !self.view_blocked(p.0, p.1, g.x, g.y, 8.0);
                let hides = k.arms.hide_t > 0.0 && k.arms.shoot_t > 1.5;
                let v = -dist(p.0, p.1, c.x, c.y) + if open && !hides { 150.0 } else if !open && hides { COVER * (0.4 + 0.6 * k.wits.habits.guns) } else { 0.0 } + if self.trap_near(h, p.0, p.1) { -200.0 } else { 0.0 };
                if v > best.0 {
                    best = (v, p);
                }
            }
            k.goal = best.1;
            if d < 280.0 && k.arms.drop_t <= 0.0 && h.rng.chance(0.3) {
                self.drops_trap(h, k, c);
            }
        }
        let _ = dt;
        false
    }

    /// Nothing stands before him in the line of fire: no animal takes a pulse meant for him, if it can help it.
    pub(super) fn nothing_between(&self, c: &Creature, a: f32, d: f32) -> bool {
        let (end, _, struck) = self.ray(c, a, self.reach(c.id));
        struck.map_or(true, |j| self.is_spy(self.creatures[j].id) || (end > d + 40.0 && self.creatures[j].sp != DEINO))
    }

    fn trap_near(&self, h: &Hunt, x: f32, y: f32) -> bool {
        h.show.traps.iter().any(|t| dist(t.x, t.y, x, y) < 40.0)
    }

    /// A shock trap at its feet, in a fight with him.*
    fn drops_trap(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature) {
        let near = k.seen.map_or(false, |g| self.time - g.at < 8.0 && dist(g.x, g.y, c.x, c.y) < 420.0);
        if !near || k.arms.traps == 0 || k.arms.truce > 0.0 || k.arms.drop_t > 0.0 || self.trap_near(h, c.x, c.y) || self.terrain.depth_at(c.x, c.y) > 0.05 {
            return;
        }
        k.arms.traps -= 1;
        k.arms.drop_t = 14.0;
        h.tally.traps += 1;
        h.show.traps.push(Trap { x: c.x, y: c.y, t: 0.0 });
        self.says("killer_trap", 0.8, c.x, c.y, 700.0);
    }

    /// A grenade to `at`, if it has one, is near enough, and there is a way in for it: an open door or a window. (A door shut and
    /// a room without windows keep it out.)
    pub(super) fn lobs(&mut self, h: &mut Hunt, k: &mut Killer, c: &Creature, at: (f32, f32)) -> bool {
        if k.arms.grenades == 0 || k.arms.lob_t > 0.0 || k.arms.truce > 0.0 || !(BLAST..LOBS).contains(&dist(c.x, c.y, at.0, at.1)) || self.view_share(c.x, c.y, at.0, at.1) <= 0.0 {
            return false;
        }
        k.arms.grenades -= 1;
        k.arms.lob_t = 9.0;
        h.tally.grenades += 1;
        h.file(c.id).grenades += 1;
        h.jot(self.time, c, "grenade", "", at);
        h.tell(self.time, c.id, "Threw a grenade into a house where it thought you were.".into());
        h.show.nades.push(Nade { from: (c.x, c.y), x: at.0, y: at.1, t: 0.0, beeped: 0, by: 0 });
        self.says("grenade_throw", 0.9, c.x, c.y, 900.0);
        true
    }

    // ---------------------------------------------------------------- food

    /// The best body to eat from within reach.
    /// (`fresh`: one it hasn't had its meal from.)
    pub(in crate::sim) fn meat_for(&self, c: &Creature, k: &Killer, fresh: bool) -> Option<(f32, f32)> {
        let needs = k.hunger < NEEDS_IT;
        self.carcasses.iter().filter(|b| b.meat > 12.0 && !(fresh && k.arms.eaten.contains(&(b.x, b.y))) && dist(b.x, b.y, c.x, c.y) < 1500.0 && !self.past_him(k, c, (b.x, b.y)) && !self.wall_between(b.x, b.y, b.x + 1.0, b.y) && (needs || dist(b.x, b.y, c.x, c.y) < 80.0 || !self.hunter_by(c, (b.x, b.y), GUARDED.0)))
            .map(|b| (dist(b.x, b.y, c.x, c.y) - b.meat.min(150.0) * 2.0, (b.x, b.y))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1)
    }

    fn feeds(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, dt: f32) -> bool {
        let r = c.radius();
        let Some(j) = self.carcasses.iter().position(|b| b.meat > 0.5 && dist(b.x, b.y, c.x, c.y) < r + 26.0) else { return false };
        let b = &mut self.carcasses[j];
        c.heading = (b.y - c.y).atan2(b.x - c.x);
        let bite = (EATS * dt).min(b.meat);
        b.meat -= bite;
        let share = bite / EATS;
        c.health = (c.health + HEALS * share).min(VIGOUR);
        k.arms.last = c.health;
        k.hunger = (k.hunger + FILLS * share).min(100.0);
        h.tally.fed += share;
        // (and half its meals heal one of its wounds*: a meal is one body)
        let (at, left) = ((b.x, b.y), b.meat);
        if k.arms.meal.0 != at {
            k.arms.meal = (at, 0.0);
        }
        k.arms.meal.1 += share;
        if !k.arms.eaten.contains(&at) && (k.arms.meal.1 >= A_MEAL || left <= 0.5) {
            k.arms.eaten.push(at);
            k.arms.mend_at = self.time + BETWEEN_MEALS;
            if hurts_of(c) > 0 {
                let healed = if h.rng.chance(MENDS) { heals_one(c) } else { None };
                h.file(c.id).meals[healed.is_some() as usize] += 1;
                h.jot(self.time, c, "meal", healed.map_or("healed nothing".to_string(), |w| format!("healed {w}")), at);
                if let Some(w) = healed {
                    h.tell(self.time, c.id, format!("Ate, and that healed {w}."));
                }
            }
        }
        true
    }

    /// Whether it would stop to eat only to be rid of a wound*: it has one worth the trouble, and isn't in a hurry, for as far as it
    /// knows he is nowhere near.
    pub(super) fn eats_to_mend(&self, k: &Killer, c: &Creature, news: f32) -> bool {
        if self.time < k.arms.mend_at || news < NO_HURRY || k.sees || !(c.wound_serious > 0.0 || c.broken_leg > 0.0 || c.lame || c.lost_limb || c.eyes_lost > 0) {
            return false;
        }
        let near = k.guesses.iter().filter(|g| dist(g.x, g.y, c.x, c.y) < CLOSE_BY).count();
        (near as f32) < k.guesses.len() as f32 * MAYBE_CLOSE
    }

    /// Something to kill for food: basically anything will do*, the easier and nearer the better, above all when it is hurt itself.
    /// (The rifle holds the biggest where they stand, but that takes long and is heard.)
    /// Nor does it look for trouble: it takes what its teeth can kill, out of sight of the big hunters, unless there is nothing else and it needs it.
    pub(super) fn quarry_for(&self, h: &mut Hunt, k: &Killer, c: &Creature) -> Option<u32> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 1100.0, &mut near);
        let fit = c.health / VIGOUR;
        let needs = k.hunger < NEEDS_IT;
        let mut best: Option<(f32, u32)> = None;
        for &j in &near {
            let q = &self.creatures[j as usize];
            // (one of the big ones takes the rifle, which is long work and heard from afar)
            let trouble = self.too_much(q) || q.is_carn() && q.radius() > c.radius() * 0.9;
            if trouble && !needs {
                continue;
            }
            if !q.alive || matches!(q.sp, DEINO | DSUC) || q.id == h.him || self.is_spy(q.id) || (fit < 0.7 && self.too_much(q)) || self.indoors(q.x, q.y) || q.depth > 0.4 || self.time < k.lull && self.past_him(k, c, (q.x, q.y)) {
                continue;
            }
            let v = dist(q.x, q.y, c.x, c.y) + q.health * if q.is_carn() || armoured(q) { 2.5 } else { 0.8 } - (q.def().max_health * q.size() * 0.4).min(100.0 - k.hunger * 0.7) * 8.0 + h.rng.range(0.0, 120.0) + if trouble { 500.0 } else { 0.0 };
            if best.map_or(true, |b| v < b.0) && (needs || !self.hunter_by(c, (q.x, q.y), GUARDED.1)) {
                best = Some((v, q.id));
            }
        }
        best.map(|b| b.1)
    }

    /// After its prey: the rifle first at what is big, then teeth.
    fn preys(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, id: u32) -> bool {
        let Some(&j) = self.index.get(&id) else { return false };
        let q = self.creatures[j];
        if !q.alive {
            return false;
        }
        let d = dist(q.x, q.y, c.x, c.y);
        let stood = self.is_dazed(id);
        (k.goal, k.pace) = ((q.x + q.vx * 0.3, q.y + q.vy * 0.3), CHARGE * 1.1);
        let giant = self.too_much(&q) && !k.arms.melee_only;
        // (what it can run down it runs down: the rifle is for those that are too big for its teeth, or too fast)
        let fast = q.def().max_speed * q.speed_mult() > CHARGE * k.legs() * c.injury_speed().max(WOUNDED);
        if d < 420.0 && (d > 60.0 && fast || giant) && k.arms.shoot_t <= 0.0 && (giant || !stood) && self.clear_shot(c, &q) && !self.wall_between(c.x, c.y, q.x, q.y) {
            self.starts_charge(k, c, Some(id), (q.y - c.y).atan2(q.x - c.x));
            return true;
        }
        if giant && d < 260.0 {
            return self.is_dazed(id);
        }
        self.bites(h, k, c, j)
    }

    /// Too much for its teeth: a T. rex, a Brachiosaurus*, and what is armoured or horned.
    pub(in crate::sim) fn too_much(&self, q: &Creature) -> bool {
        q.radius() > 17.5 || (armoured(q) && q.growth() > 0.6)
    }

    /// Teeth and claws into animal `j`, if they reach.
    pub(super) fn bites(&mut self, h: &mut Hunt, k: &mut Killer, c: &mut Creature, j: usize) -> bool {
        let q = self.creatures[j];
        if dist(q.x, q.y, c.x, c.y) > c.radius() + q.radius() + 14.0 || self.wall_between(c.x, c.y, q.x, q.y) {
            return false;
        }
        c.heading = (q.y - c.y).atan2(q.x - c.x);
        if k.arms.bite_t <= 0.0 && k.arms.truce <= 0.0 {
            k.arms.bite_t = BITE_GAP;
            c.lunge_t = 0.35;
            self.fx(Fx::Bite, q.x, q.y, DEINO, c.heading, q.radius());
            self.killer_hurts(h, j, self.bite_on(&q), c, 0.0);
        }
        true
    }

    // ---------------------------------------------------------------- what is out in the world

    fn show_goes_on(&mut self, h: &mut Hunt, dt: f32) {
        let mut show = std::mem::take(&mut h.show);
        for b in &mut show.bolts {
            b.4 += dt;
        }
        show.bolts.retain(|b| b.4 < 0.35);
        show.rings.iter_mut().for_each(|r| r.2 += dt);
        show.rings.retain(|r| r.2 < BURST_SHOWS);
        self.greens_fly(h, &mut show, dt);
        for b in show.blasts.iter_mut().chain(&mut show.yells).chain(&mut show.thunder) {
            b.2 += dt;
        }
        show.blasts.retain(|b| b.2 < 0.8);
        show.yells.retain(|b| b.2 < 2.0);
        show.thunder.retain(|b| b.2 < THUNDER_SHOWS);
        for l in &mut show.lasers {
            l.2 += dt;
        }
        show.lasers.retain(|l| l.2 < 2.6);
        for f in &mut show.flares {
            f.t += dt;
        }
        show.flares.retain(|f| f.t < FLARE_SECS);
        // doors
        for (b, k, id) in std::mem::take(&mut show.blows) {
            self.at_the_door(h, b, k, id);
        }
        // grenades
        for n in &mut show.nades {
            n.t += dt;
            if n.t > 0.6 + n.beeped as f32 * 0.4 {
                n.beeped += 1;
                self.says("grenade_beep", 0.8, n.x, n.y, 600.0);
            }
        }
        let (gone, left): (Vec<Nade>, Vec<Nade>) = show.nades.iter().partition(|n| n.t >= FUSE);
        show.nades = left;
        for n in gone {
            show.blasts.push((n.x, n.y, 0.0));
            if n.by != 0 { self.mans_grenade(h, n.x, n.y, n.by) } else { self.bursts(h, n.x, n.y) }
        }
        // traps
        let him = self.spy.as_ref().map(|s| (s.x, s.y, s.id));
        let mut left = Vec::new();
        for mut t in std::mem::take(&mut show.traps) {
            t.t += dt;
            if t.t > TRAP_SECS {
                continue;
            }
            if t.t < TRAP_ARMS {
                left.push(t);
                continue;
            }
            let mut near = Vec::new();
            self.creature_grid.query(t.x, t.y, 60.0, &mut near);
            let who = near.iter().map(|&j| self.creatures[j as usize]).find(|q| q.alive && q.sp != DEINO && dist(q.x, q.y, t.x, t.y) < TRAP_R.max(q.radius()) && !self.wall_between(q.x, q.y, t.x, t.y));
            let on = him.filter(|p| !self.spy.as_ref().map_or(false, |s| s.treed()) && dist(p.0, p.1, t.x, t.y) < TRAP_R && !self.wall_between(p.0, p.1, t.x, t.y));
            if on.is_none() && who.filter(|q| him.map_or(true, |p| p.2 != q.id)).is_none() {
                left.push(t);
                continue;
            }
            self.says("trap_zap", 1.0, t.x, t.y, 900.0);
            show.bolts.push((t.x - 8.0, t.y - 8.0, t.x + 8.0, t.y + 8.0, 0.0));
            if on.is_some() {
                if self.hurts_him(h, TRAP_HURTS, "shock trap") {
                    h.tally.zapped += 1;
                    if let Some(s) = self.spy.as_mut() {
                        s.shocked = TRAP_HOLDS;
                        s.note("A shock trap! Your legs won't move for a moment.");
                    }
                }
            } else if let Some(q) = who {
                self.stunned.retain(|s| s.0 != q.id);
                self.stunned.push((q.id, 3.0));
            }
        }
        show.traps = left;
        h.show = show;
    }

    /// It opens a door that is only shut, and strikes one that is barricaded until it gives.
    fn at_the_door(&mut self, h: &mut Hunt, b: usize, k: usize, id: u32) {
        let Some(c) = self.get(id).copied() else { return };
        let Some(nav) = self.nav.as_ref() else { return };
        let p = &nav.ruins.buildings[b];
        if p.openings[k].open || p.openings[k].breach {
            return;
        }
        let at = p.to_world(p.openings[k].x, p.openings[k].y);
        let Some(mut s) = self.spy.take() else { return };
        let known = s.kit.doors.iter().any(|d| (d.b, d.k) == (b, k) && (d.barricade || d.strong));
        if !known {
            self.set_door(b, k, true, false);
            h.jot(self.time, &c, "door", "opens it", at);
            s.cue_at("door_open", 0.9, at.0, at.1, 700.0);
        } else {
            let d = Self::know_door(&mut s, b, k);
            d.hits += 1;
            let (n, down) = (d.hits, d.hits >= d.holds());
            if n == 1 || down {
                h.jot(self.time, &c, "door", if down { "breaks it down" } else { "begins to break it down" }, at);
            }
            if down {
                let in_there = self.nav.as_ref().map_or(false, |n| n.room_at(s.x, s.y).map(|r| r.0) == Some(b));
                h.file(id).doors += 1;
                h.tell(self.time, id, format!("Broke down the door of {}.", if in_there { "the house you were in" } else { "a house you weren't in" }));
            }
            s.cue_at("door_hit_small", 1.0, at.0, at.1, 1600.0);
            // (it may be a house he isn't in: that wakes him only if he can hear it)
            s.kit.alarm |= self.nav.as_ref().map_or(false, |n| n.room_at(s.x, s.y).map(|r| r.0) == Some(b)) || dist(s.x, s.y, at.0, at.1) < WAKES;
            if down {
                self.breaks_door(h, &mut s, b, k);
            }
        }
        if let Some(&j) = self.index.get(&c.id) {
            self.creatures[j].lunge_t = 0.35;
        }
        self.spy = Some(s);
    }

    fn breaks_door(&mut self, h: &mut Hunt, s: &mut Spy, b: usize, k: usize) {
        let p = &self.nav.as_ref().unwrap().ruins.buildings[b];
        let at = p.to_world(p.openings[k].x, p.openings[k].y);
        s.kit.doors.retain(|d| (d.b, d.k) != (b, k));
        s.kit.doors.push(doors::Door { b, k, hits: 0, strong: false, barricade: false });
        self.set_door(b, k, false, true);
        h.tally.doors += 1;
        s.cue_at("door_break", 1.0, at.0, at.1, 2200.0);
        if self.nav.as_ref().map_or(false, |n| n.room_at(s.x, s.y).map(|r| r.0) == Some(b)) {
            s.note("The door is down!");
        }
    }

    pub(in crate::sim) fn bursts(&mut self, h: &mut Hunt, x: f32, y: f32) {
        self.says("grenade_blast", 1.0, x, y, 3500.0);
        let open = |w: &World, qx: f32, qy: f32| w.view_share(x, y, qx, qy) > 0.0;
        let share = |d: f32| (1.0 - 0.6 * d / BLAST).max(0.0);
        let ghost = Creature { x, y, ..self.creatures[0] };
        let mut near = Vec::new();
        self.creature_grid.query(x, y, BLAST + 30.0, &mut near);
        for j in near {
            let q = self.creatures[j as usize];
            let d = dist(q.x, q.y, x, y);
            if q.alive && d < BLAST && !self.is_him(q.id) && open(self, q.x, q.y) {
                self.killer_hurts(h, j as usize, BLAST_HURTS * share(d), &ghost, 0.0);
            }
        }
        let him = self.spy.as_ref().map(|s| (s.x, s.y));
        if let Some(p) = him.filter(|p| dist(p.0, p.1, x, y) < BLAST && open(self, p.0, p.1)) {
            let d = dist(p.0, p.1, x, y);
            self.hurts_him(h, BLAST_HURTS_HIM * share(d), "hunter killer's grenade");
        }
        // doors shut near it give
        let Some(mut s) = self.spy.take() else { return };
        if let Some(nav) = self.nav.clone() {
            for (b, p) in nav.ruins.buildings.iter().enumerate().filter(|(_, p)| dist(p.x, p.y, x, y) < 1200.0) {
                for (k, o) in p.openings.iter().enumerate().filter(|(_, o)| !o.open && !o.breach) {
                    let at = p.to_world(o.x, o.y);
                    if dist(at.0, at.1, x, y) < BLAST * 0.8 {
                        self.breaks_door(h, &mut s, b, k);
                    }
                }
            }
        }
        self.gunshot(&mut s, x, y, PULSE_SCARES, PULSE_DRAWS, None, false);
        self.spy = Some(s);
    }

    /// An arrow that lands on a shock trap sets it off.
    pub(in crate::sim) fn trap_struck(&mut self, x: f32, y: f32) {
        let Some(h) = self.hunt.as_mut() else { return };
        let n = h.show.traps.len();
        h.show.traps.retain(|t| dist(t.x, t.y, x, y) > 34.0);
        if h.show.traps.len() < n {
            h.show.bolts.push((x - 8.0, y - 8.0, x + 8.0, y + 8.0, 0.0));
            self.says("trap_zap", 1.0, x, y, 900.0);
        }
    }

    // ---------------------------------------------------------------- what is done to one

    /// He hits one. Its plates turn most of a shot from in front; none lie over its back, and it can't turn to face one while it
    /// feeds, sleeps, stands stunned or charges the rifle (the plates open for it).
    pub(in crate::sim) fn killer_shot(&mut self, s: &mut Spy, c: &Creature, j: usize, dmg: f32, crit: bool, how: Hit) {
        let mut q = self.creatures[j];
        let front = turn_between((c.y - q.y).atan2(c.x - q.x), q.heading).abs() < FRONT;
        // (`s` is out of the world while he acts, so what he has stunned himself is asked of him: until 27 Dec 2026 neither his burst nor
        // his smoke opened the plates, whatever the notes said)
        let open = self.is_dazed(q.id) || s.dazed.iter().any(|d| d.0 == q.id) || self.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == q.id)).map_or(false, |k| k.plan == Plan::Sleep || k.plan == Plan::Feed && q.speed_now < 5.0);
        let charging = !open && self.hunt.as_ref().map_or(false, |h| h.killers.iter().any(|k| k.id == q.id && k.arms.beam.is_some()));
        let runs = self.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == q.id)).map_or(false, |k| k.plan == Plan::Break && k.arms.grim > 0.0 || matches!(k.arms.duck, Some(nerve::Duck::To(..))));
        let turned = (front || runs) && !open && !charging && !crit;
        let dmg = (dmg * if turned && runs { FOLDED } else if turned { PLATES } else if charging && !crit { CHARGED } else if !open && !crit { BACK } else { 1.0 }).min(if dmg > 1e5 { f32::MAX } else { WORST });
        q.health -= dmg;
        q.hurt_t = 0.45;
        if turned {
            s.note(if runs { "It has folded its plates over its back to run." } else { "Its plates turned most of that. Hit it from behind, or while it charges the rifle." });
        }
        self.fx_as(Fx::BloodSpray, q.x, q.y, q.sp, (q.y - c.y).atan2(q.x - c.x), q.radius(), None);
        if q.health <= 0.0 {
            q.alive = false;
            q.cause = how.cause();
            s.kills += 1;
        } else if dmg > 50.0 {
            injure(&mut self.rng, &mut q, 6.0, dmg);
        }
        self.creatures[j] = q;
        if self.muster.ids.contains(&s.id) {
            // (many men: whoever did it, it feels it, and killer_pack.rs weighs it)
            self.muster.shots.push((q.id, s.id, c.x, c.y, dmg));
            if !self.muster.after.contains(&(q.id, s.id)) {
                if let Some(k) = self.hunt.as_mut().and_then(|h| h.killers.iter_mut().find(|k| k.id == q.id)) {
                    k.arms.flinch |= dmg >= FLINCHES;
                    k.arms.his = true;
                    (k.arms.keen_t, k.arms.hit_t) = (KEEN_GONE, KEEN_GONE);
                    k.nap = 0.0;
                }
                return;
            }
        }
        if self.is_commando(s.id) {
            return; // (it has eyes for the player only: commando.rs)
        }
        // it knows where that came from
        let now = self.time;
        if let Some(mut h) = self.hunt.take() {
            if let Some(k) = h.killers.iter().position(|k| k.id == q.id) {
                let d = dist(q.x, q.y, c.x, c.y);
                let (ex, ey) = (gauss(&mut h.rng) * d * 0.05, gauss(&mut h.rng) * d * 0.05);
                let at = (c.x + ex, c.y + ey);
                self.learn(&mut h, k, Clue { what: Sign::Shot, x: at.0, y: at.1, err: 15.0 + d * 0.05, at: now, head: None });
                // (that is as good as seeing him: it is in a fight now)
                let q = &mut h.killers[k];
                q.arms.flinch |= dmg >= FLINCHES;
                q.arms.his = true;
                if matches!(how, Hit::Bullet | Hit::Arrow) {
                    (q.arms.keen_t, q.arms.hit_t) = (KEEN_GONE, KEEN_GONE);
                }
                let guns = &mut q.wits.habits.guns;
                *guns += 0.25 * (1.0 - *guns);
                q.wits.odd = None;
                q.arms.foe = None;
                if q.seen.map_or(true, |g| now - g.at > 1.0) {
                    q.seen = Some(Glimpse { x: at.0, y: at.1, vx: 0.0, vy: 0.0, aim: s.aim, at: now, open: false, weak: false });
                    q.notice = q.notice.max(0.7);
                    q.nap = 0.0;
                }
            }
            self.hunt = Some(h);
        }
    }

    /// The dead ones, out of the count of the island's animals: a body is left, and that is all.
    pub(in super::super::super) fn bury_killers(&mut self) {
        if self.killer_ids.is_empty() {
            return;
        }
        let ids = self.killer_ids.clone();
        let dead: Vec<Creature> = self.creatures.iter().filter(|c| !c.alive && ids.contains(&c.id)).copied().collect();
        if dead.is_empty() {
            return;
        }
        for c in &dead {
            let meat = c.def().max_health * c.size() * 0.8;
            self.carcasses.push(Carcass { x: c.x, y: c.y, meat, max: meat, sp: c.sp, age: 0.0, heading: c.heading, scale: c.size() * c.draw_scale(), charred: c.burn > 0.3 || c.cause == "fire" });
            self.killer_ids.retain(|i| *i != c.id);
            self.says("killer_death", 1.0, c.x, c.y, 2500.0);
            let left = self.killer_ids.len();
            if let Some(h) = self.hunt.as_mut() {
                // (Mission Control tells him: killer_ui::Wire)
                h.fell = Some(left);
                let plan = h.killers.iter().find(|k| k.id == c.id).map(|k| format!("{:?}", k.plan)).unwrap_or_default();
                let by = h.killers.iter().find(|k| k.id == c.id).and_then(|k| k.arms.foe).map_or("", |f| SPECIES[f.0].name);
                // (the cause of one he shot is the shot)
                let of = if c.cause.is_empty() { "of its wounds".into() } else if by.is_empty() || !c.cause.contains("hunt") && !c.cause.contains("fight") { c.cause.to_string() } else { format!("{}, by a {by}", c.cause) };
                h.jot(self.time, c, "dies", of.clone(), (c.x, c.y));
                h.tell(self.time, c.id, format!("Died: {of}."));
                let shot = h.killers.iter().find(|k| k.id == c.id).map_or((0.0, false), |k| (k.arms.last, k.arms.his));
                let f = h.file(c.id);
                f.harmed(shot.0, shot.1);
                f.died = Some((self.time, of));
                h.killers.retain(|k| k.id != c.id);
                h.fallen.push((c.x, c.y, c.id));
                h.tally.died.push((self.time, format!("{} {by} ({plan})", c.cause)));
            }
        }
        self.creatures.retain(|c| c.alive || !ids.contains(&c.id));
        self.rebuild_index();
    }
}

/// How many wounds it has.
pub fn hurts_of(c: &Creature) -> u32 {
    [c.broken_leg > 0.0, c.wound_serious > 0.0, c.wound_minor > 0.0, c.lame, c.lost_limb].iter().filter(|w| **w).count() as u32 + c.eyes_lost as u32
}

/// The worst of its wounds heals. Which that was.
fn heals_one(c: &mut Creature) -> Option<&'static str> {
    if c.broken_leg > 0.0 {
        c.broken_leg = 0.0;
        return Some("a broken leg");
    }
    if c.wound_serious > 0.0 {
        (c.wound_serious, c.bleed_t) = (0.0, 0.0);
        return Some("a deep wound");
    }
    if c.lame || c.lost_limb {
        (c.lame, c.lost_limb) = if c.lame { (false, c.lost_limb) } else { (false, false) };
        return Some("a bad leg");
    }
    if c.eyes_lost > 0 {
        c.eyes_lost -= 1;
        return Some("an eye");
    }
    if c.wound_minor > 0.0 {
        (c.wound_minor, c.bleed_t) = (0.0, 0.0);
        return Some("a cut");
    }
    None
}

/// Up to the size of a Parasaurolophus or a Utahraptor.*
pub fn small_enough(sp: usize) -> bool {
    let d = &SPECIES[sp];
    d.base_radius <= if sp == UTAH || d.diet != Diet::Carn { SPECIES[PARA].base_radius } else { SPECIES[UTAH].base_radius }
}
