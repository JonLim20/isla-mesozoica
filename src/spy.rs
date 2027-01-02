// The Spy's Tale: the player on foot. This is the part of the mode that lives in the simulation: the spy himself, what
// he can see, his guns, the scanner, the data shard and the boat. src/spy_ui.rs draws it and reads the keys.
//
// The spy is an animal of the island like any other, a lean one the size of a man that stands in for a Dryosaurus, so
// hunters see him, creep up on him, lose him behind walls and wait outside doors by the very rules they use on their
// prey. He differs only in who moves him (`update_creature` leaves him alone) and in what is marked `is_spy` in sim.rs.
// Without a spy (The Living Island) none of this runs and no random number is drawn for it.

use super::*;
use crate::ruins::{Kind, Site, Use};

/// What he carries, makes and lives on, and what he throws.
#[path = "spy_kit.rs"]
pub mod kit;
/// Doors, barricades, and what batters them.
#[path = "poacher.rs"]
pub mod poacher;
/// The Poacher's Tale: his own body and pack, snares, bait and the glowing eggs.
#[path = "poach.rs"]
pub mod poach;
/// The animal he has marked, and its tracks.
#[path = "quarry.rs"]
pub mod quarry;
#[path = "spy_doors.rs"]
pub mod doors;
/// Windows, and smoke in rooms.
#[path = "spy_stir.rs"]
pub mod stir;
#[path = "spy_smoke.rs"]
pub mod smoke;
/// The hunter killers.
#[path = "killer.rs"]
pub mod killer;
/// The Tracking Test.
#[path = "decoy.rs"]
pub mod decoy;
#[path = "test_room.rs"]
pub mod test_room;
#[path = "commando.rs"]
pub mod commando;
// a hunter under his tree
#[path = "spy_tree.rs"]
pub mod tree;
/// Scenes for the pictures in the info pad.
#[cfg(not(target_arch = "wasm32"))]
#[path = "spy_shots.rs"]
mod shots;
use kit::{Craft, Kit};

/// How long after one roar a T. rex that charges at him gives the next*, and how far off it is heard. (The recordings last 3.)
const ROARS_AGAIN: f32 = 6.5;
const ROAR_REACH: f32 = 3000.0;

/// Health when unhurt.
pub const HEALTH: f32 = 100.0;
/// Walking speed, and what each way of moving makes of it, of how far off he is seen, and of how far he is heard.
const WALK: f32 = 45.0;
const SPRINT: Gait = Gait { speed: 1.75, seen: 1.2, heard: 2.0 };
const UPRIGHT: Gait = Gait { speed: 1.0, seen: 1.0, heard: 1.0 };
const CROUCHED: Gait = Gait { speed: 0.5, seen: 0.6, heard: 0.4 };
const PRONE: Gait = Gait { speed: 0.2, seen: 0.3, heard: 0.15 };
/// How far his steps are heard at a walk, by middling ears.
const FOOTFALL: f32 = 190.0;
/// Seconds he can sprint; getting up from the ground; a dodge, and until the next.
pub const STAMINA: f32 = 10.0;
const GET_UP: f32 = 1.0;
/// Bandages in his pack as he lands*. (3 until 27 Dec 2026.)
const LANDS_BANDAGED: u32 = 2;
const DODGE: f32 = 0.38;
const DODGE_GAP: f32 = 1.4;
const DODGE_SPEED: f32 = 190.0;
/// How long an animal takes over a blow at him, once he is in its reach: the moment to dodge. What a dodge too late for a
/// clean escape from a deadly blow costs. (0.42 until 26 Dec 2026: in Jon's recordings none of the 11 blows that hit him was dodged,
/// his first key coming 0.1 to 0.5 s after they began, and a dodge had to be pressed by about 0.4.)
const WIND_UP: f32 = 0.6;
const GRAZE: f32 = 35.0;
/// How far he sees in front of him: by day, in the depth of night, and in a room. Half the angle of it, and how far he
/// notices things all round.
pub(in crate::sim) const SIGHT: f32 = 620.0;
pub(in crate::sim) const SIGHT_NIGHT: f32 = 250.0;
const SIGHT_ROOM: f32 = 170.0;
const HALF_ANGLE: f32 = 0.62;
/// Half the angle he sees by day: 214 degrees across*.
const HALF_ANGLE_DAY: f32 = 107.0 * std::f32::consts::PI / 180.0;
/// Uphill his speed is divided by 1 + this x the grade (animals: `UPHILL_SLOW`).
const CLIMBS: f32 = 0.7;
/// How close his middle comes to a wall.
const GIRTH: f32 = 5.0;
/// How long an animal he has seen stays in sight after it has left it*.
pub const RECALLS: f32 = 5.0;
pub const NEAR: f32 = 34.0;
/// How far off he senses something moving outside his sight.
const SENSED: f32 = 170.0;
/// How much further he sees through his binoculars, and from a treetop.
const GLASSES: f32 = 2.2;
/// The same up a tree, where he sees far already.
const GLASSES_ALOFT: f32 = 1.5;
const TREETOP: f32 = 1.6;
/// How far he sees through a window, as a share of his sight where he stands: out from a room he sees further than across it, and
/// he leans to look along the wall. (Animals keep to `LOOK_OUT` and the others in indoors.rs.)
const LOOKS: indoors::Looks = indoors::Looks { out: 1.3, inwards: 0.5, across: 0.65, jamb: 0.4 };
/// An open wound, until bandaged.
const BLEED_SECS: f32 = 60.0;
const BLEED_RATE: f32 = 0.5;
const BANDAGE_SECS: f32 = 3.0;
const BANDAGE_HEALS: f32 = 25.0;
/// What lies about indoors: how many rooms have a few rounds, and how many a bandage.
const FINDS_AMMO: f32 = 1.0 / 6.0;
const FINDS_BANDAGE: f32 = 1.0 / 12.0;
/// The share of those bandages that are really there: 1 room in 20 has one. (Dropped after all else is drawn, so that a seed keeps
/// the doors, sticks and flints it had when it was 1 in 12.)
const BANDAGES_LEFT: f32 = 0.6;
/// And a fresh battery for the headlamp.
const FINDS_BATTERY: f32 = 1.0 / 25.0;
/// How many rounds a find gives: for the revolver, or for the rifle (one or the other, as likely).
const FOUND_ROUNDS: [u32; 2] = [1, 2];
/// Rounds lying about: finds in and around a town, and how often there is one at an outpost or a lone shack (a village has
/// one or two).
const AMMO_IN_TOWN: usize = 5;
const AMMO_IN_OUTPOST: f32 = 1.0 / 3.0;
const MOST_BANDAGES: u32 = 5;
/// Among the finds, a bandage stands where the gun would.
pub const WRAP: usize = GUNS.len();
/// And here a battery.
pub const CELL: usize = WRAP + 1;
/// Scanning a room; reach of his hands.
pub const SCAN_SECS: f32 = 1.5;
pub const REACH: f32 = 34.0;
/// Through a window: how often a second a hunter outside may notice him, and from how far at most.
const NOTICES: f32 = 0.12;
const WINDOW_FAR: f32 = 340.0;
/// From this near a hunter finds him in the open whatever he does (`can_see`).
pub(super) const CLOSE: f32 = 68.0;
/// Within this of a shard the scanner pings; further off it shows only a rough direction. (Half the island.)
pub const PING_RANGE: f32 = WORLD_W * 0.5;
/// How many there are to bring out.
pub const SHARDS: usize = 5;
/// The rooms in the building each shard is in, at least and at most: each is harder to get through than the last.
const HOUSES: [(usize, usize); SHARDS] = [(2, 2), (3, 3), (3, 5), (5, 8), (6, 99)];
/// How far off the next one turns up, at least and at most.
const NEXT_SHARD: (f32, f32) = (3000.0, 11000.0);
/// How much less often it lies back the way he came than onward, and how near one of the earlier ones counts as going back*. How
/// quickly a building that isn't what its turn asks for (each room too few or too many counts one) loses out.
const BACKWARD: f32 = 0.08;
const BEEN_THERE: f32 = 2500.0;
const RETURNS: f32 = 0.12;
const ILL_FITTING: f32 = 1.1;
/// What each has on it, when it is recorded (assets/sounds; the words are in assets/shard_recordings.json).
const RECORDINGS: [&str; SHARDS] = ["shard_recording_1", "shard_recording_2", "shard_recording_3", "shard_recording_4", "shard_recording_5"];
/// Nothing comes for him before he has been on the island this long.
pub(super) const FIRST_LIFT: f32 = DAY_SECONDS * 2.0;
/// The boat: how long after the call it comes at the soonest, how long after a second one, and how long it stays.
pub(super) const BOAT_COMES: f32 = DAY_SECONDS * 0.25;
pub(super) const BOAT_COMES_AGAIN: f32 = DAY_SECONDS * 0.5;
pub(super) const BOAT_STAYS: f32 = DAY_SECONDS * 0.125;
/// How long it takes to come in or go out of sight.
pub const BOAT_SAIL: f32 = 25.0;
/// A pack's call to hunt him reaches members this near him. (Those further off can't know where he is.)
const PACK_CALL: f32 = 1000.0;
/// The map's grid.
pub const GRID: f32 = 1058.0;
/// A gunshot that leaves a hunter below this share of its health turns it, unless it is among the bravest (about one in ten).
const TURNS: f32 = 0.45;
const BRAVEST: f32 = 8.0;
/// An Ankylosaurus against bullets (Jon): the share that does nothing at all, and what the rest do. Arrows and the machete, last.
const ANKY_BLOCKS: f32 = 0.2;
const ANKY_BULLETS: f32 = 0.8;
const ANKY_REST: f32 = 0.6;
/// Critical hits: how often a shot is one, how often when fanning the revolver, and how much more they hurt. Each leaves an
/// injury: how often it is a minor one that bleeds, a serious one, or a broken leg (and otherwise a lost eye).
const CRIT: f32 = 0.05;
const CRIT_FANNED: f32 = 0.30;
const CRIT_DAMAGE: f32 = 3.0;
const CRIT_HURTS: [f32; 3] = [0.75, 0.15, 0.06];
/// How long the rifle must be held steady for a shot that is sure to be critical if it hits.
pub const STEADY: f32 = 2.0;
/// Keeping still* (Jon, 27 Dec 2026): how much less far off a dinosaur that isn't after him makes him out, standing, crouched and lying
/// flat, and how long he must not have stirred for all of it. It is gone the moment he moves, fires or swaps what he holds.
const KEPT_STILL: [f32; 3] = [0.15, 0.25, 0.4];
pub(super) const SETTLES: f32 = 1.5;
/// Fanning the revolver: how long before it goes off*, how much faster the winding up is lost when the button slips, the time between shots, and how many go more or less where he points it.
pub const FAN_READY: f32 = 0.8;
const FAN_SLIPS: f32 = 2.0;
const FAN_GAP: f32 = 0.11;
const FAN_TRUE: f32 = 0.45;
/// How often a shot from a ranged weapon misses a man who crouches, and one who lies down (Jon, 31 Dec 2026: "when prone attacks against commandoes
/// should have a 30% miss chance, 15% for crouched ... this should only apply to range weapons. Give the same rule to the spy and poacher"): the hunters'
/// rifle and green pulses, bullets and arrows. Not teeth, blades, grenades or the thunderblast.
pub const MISSES: (f32, f32) = (0.15, 0.3);
/// How far to either side the others go, in radians. (*: "slightly reduce the spread of the fan fire, but only very slightly", 27 Dec
/// 2026. Until then 0.3 to 0.9, and 4 in 10 true.)
const FAN_WIDE: (f32, f32) = (0.27, 0.8);
/// Panic from guns: what a hit adds for each share of its health it costs (times its nerves), what the bang of a hit or of a
/// near miss adds by itself, how near a miss that is, and how much makes a hunter break off.
const PANIC_HIT: f32 = 2.0;
const PANIC_BANG: f32 = 10.0;
const NEAR_MISS: f32 = 45.0;
const BREAKS_OFF: f32 = 70.0;
/// A burst of at least this many shots leaves every animal within the revolver's range dazed, if no wall is in between.
const DAZING_BURST: u32 = 3;
const DAZED: f32 = 0.8;
/// The biggest plant- or egg-eater a shot scares, the biggest hunter it scares, and how far that and its anger reach.
const SCARED_PREY: f32 = SPECIES[PARA].base_radius;
const SCARED_HUNTER: f32 = SPECIES[VELO].base_radius;
const ANGERS: f32 = 420.0;
/// How near a man may come before a plant- or egg-eater draws off: the small ones, and the big ones that are not bold (counted from their skin).
const SHY: f32 = 165.0;
const SHY_BIG: f32 = 105.0;
const BOLD: f32 = 6.0;
/// A fed hunter no bigger than a Deinonychus slips away from him this near. Any grown animal of some size that is bolder than
/// `BOLD` may turn on him this close to its skin: so often a second for each point over it.
const GIVES_ROOM: f32 = 95.0;
const TOO_CLOSE: f32 = 50.0;
const TURNS_ON_HIM: f32 = 0.03;
/// Triceratops and Stegosaurus (Jon, 1 Jan 2027: "more standoffish and willing to go hostile if you come too close"; the figures are
/// mine). A grown one doesn't draw off from a man: within `WARNS` of its skin it turns to him, stands and threatens; its patience runs out
/// in so many seconds, less for each point of Aggression, `HURRIES` times as fast within `CROWDS`, and then it charges. Patience comes
/// back at half that pace once he has gone. With a young one of its kind within `YOUNG` it minds him from further off.
const WARNS: f32 = 150.0;
const CROWDS: f32 = 60.0;
const PATIENCE: (f32, f32) = (9.0, 0.7);
const HURRIES: f32 = 4.0;
const YOUNG: (f32, f32) = (250.0, 1.35);
const THREATENS: f32 = 4.0;
/// Others warn him off from this touchy on (wary.rs), from `WARNS` and less far the more peaceful they are, with half as much patience
/// again; and before the real charge comes a mock one, so many seconds long at most, that pulls up this near him.
const BRISTLES: f32 = 0.55;
const MOCK: (f32, f32) = (1.3, 34.0);
/// Its charge begins as a rush, faster than he walks and slower than he sprints, and it lets him be once he is this far away.
const RUSH: (f32, f32) = (1.6, 3.0);
const SEEN_OFF: f32 = 380.0;
/// An animal in a fury at him keeps it up so much longer, and follows him so much further while it has him in sight (Jon, 1 Jan 2027).
pub(super) const FURY: f32 = 1.6;

/// One that minds how near he is: how much of its patience is gone (0 to 1), since when it charges him, and when it last threatened.
#[derive(Clone, Copy)]
struct Minds {
    id: u32,
    gone: f32,
    charge: Option<f32>,
    threat: f32,
    /// When it made its mock charge.
    mock: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::sim) enum Hit {
    Bullet,
    Arrow,
    Blade,
}

impl Hit {
    fn cause(self) -> &'static str {
        match self {
            Hit::Bullet => "gunshot",
            Hit::Arrow => "arrow",
            Hit::Blade => "machete",
        }
    }
    fn by(self) -> By {
        match self {
            Hit::Bullet => By::Bullet,
            Hit::Arrow => By::Arrow,
            Hit::Blade => By::Blade,
        }
    }
}

/// How easily an animal is shaken (as its panic goes in `update_creature`).
fn nerves(q: &Creature) -> f32 {
    (1.5 - 0.11 * q.stat(AGG)).max(0.3) * (1.0 - 0.4 * q.lean(NRV)) * (1.0 + 0.3 * q.unease)
}

#[derive(Clone, Copy)]
struct Gait {
    speed: f32,
    seen: f32,
    heard: f32,
}

pub struct Gun {
    pub name: &'static str,
    pub damage: f32,
    pub range: f32,
    pub holds: u32,
    pub most: u32,
    gap: f32,
    reload: f32,
    spread: f32,
    scares: f32,
    draws: f32,
    fire: &'static str,
}

pub const GUNS: [Gun; 2] = [
    Gun { name: "Revolver", damage: 120.0, range: 260.0, holds: 5, most: 35, gap: 0.6, reload: 3.0, spread: 0.035, scares: 950.0, draws: 2300.0, fire: "revolver_fire" },
    Gun { name: "Rifle", damage: 45.0, range: 620.0, holds: 30, most: 60, gap: 0.2, reload: 2.4, spread: 0.014, scares: 1150.0, draws: 2800.0, fire: "rifle_fire" },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tool {
    Revolver,
    Rifle,
    Scanner,
    Bow,
    Binoculars,
    /// The revolver in one hand and the scanner in the other. (Last, so that older runs still load.)
    Both,
}

impl Tool {
    /// What he holds once the button for `key` is pressed: the revolver and the scanner go together, and pressing either one's
    /// button again puts that one away.
    pub fn press(self, key: Tool) -> Tool {
        match (self, key) {
            (Tool::Revolver, Tool::Scanner) | (Tool::Scanner, Tool::Revolver) => Tool::Both,
            (Tool::Both, Tool::Revolver) => Tool::Scanner,
            (Tool::Both, Tool::Scanner) => Tool::Revolver,
            _ => key,
        }
    }

    pub fn has(self, one: Tool) -> bool {
        self == one || (self == Tool::Both && matches!(one, Tool::Revolver | Tool::Scanner))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stance {
    Standing,
    Crouched,
    Prone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum End {
    Extracted,
    Dead,
    /// Alive, but nobody comes for him any more. (Last, so that older runs still load.)
    Left,
}

/// What the player asks of him this frame.
#[derive(Clone, Copy, Default)]
pub struct Orders {
    pub go: (f32, f32),
    /// The place he looks at and aims for.
    pub look: Option<(f32, f32)>,
    pub sprint: bool,
    /// The gun's second way of firing, for as long as it is held: the rifle's aimed shot, or fanning the revolver.
    pub aim: bool,
    /// Lowers the gun: a shot he was building up to is not fired.
    pub lower: bool,
    pub dodge: bool,
    pub crouch: bool,
    pub prone: bool,
    pub fire: bool,
    /// The scanner's button when his other hand has the revolver, which the left button fires.
    pub scan: bool,
    pub reload: bool,
    pub tool: Option<Tool>,
    pub bandage: bool,
    /// E tapped, and E held: held, he reinforces the door he faces, or goes through the room.
    pub interact: bool,
    pub hold: bool,
    /// Taking apart, or putting out.
    pub take_apart: bool,
    /// F held at a campfire: he sets the brush alight.
    pub torch: bool,
    pub machete: bool,
    /// The Poacher's flourish (V held).
    pub kata: bool,
    /// The Poacher throws meat to where he looks, and sets a snare at his feet.
    pub throw: bool,
    pub snare: bool,
    /// E for the Poacher when nothing is at hand: the animal he marks, or (held) he lets the marked one be.
    pub mark: Option<u32>,
    pub unmark: bool,
    pub eat: bool,
    pub drink: bool,
    pub lamp: bool,
    /// Winding the headlamp's crank, for as long as it is held.
    pub wind: bool,
    pub bag: bool,
    pub craft: Option<Craft>,
}

/// A scene for a picture (spy_shots.rs): how far the middle of the view is from him and how close it is, where the sights are, and what he goes on
/// doing (nothing: the island stands still).
pub struct Shot {
    pub view: (f32, f32),
    pub zoom: f32,
    pub sights: Option<(f32, f32)>,
    pub does: Option<Orders>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Shard {
    pub x: f32,
    pub y: f32,
    pub room: (usize, usize),
    pub found: bool,
    pub taken: bool,
}

/// Rounds lying about, for one gun or the other, a bandage (`WRAP`) or a battery (`CELL`).
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Ammo {
    pub x: f32,
    pub y: f32,
    pub gun: usize,
}

/// What comes to fetch him: a boat to the dock, or a helicopter to a hilltop.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Boat {
    pub air: bool,
    pub comes: f32,
    pub leaves: f32,
    /// What has been said of it: 0 nothing, 1 that it is in, 2 that it is about to go.
    pub told: u8,
}

/// Something to hear: a name from the sound list, how loud, and where (None: in his ear).
#[derive(Clone, Copy)]
pub struct Cue {
    pub name: &'static str,
    pub volume: f32,
    pub at: Option<(f32, f32, f32)>,
}

/// A bullet's path, for drawing: from, to, age.
pub type Tracer = (f32, f32, f32, f32, f32);

/// An animal he has killed or hurt: with what, where, from how far, and when, and how much of its health that took (0-1).
#[derive(Clone, Copy)]
pub struct Slain {
    pub id: u32,
    pub sp: usize,
    pub how: &'static str,
    pub x: f32,
    pub y: f32,
    pub d: f32,
    pub t: f32,
    pub lost: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Spy {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub aim: f32,
    pub health: f32,
    pub stance: Stance,
    pub sprinting: bool,
    pub moving: bool,
    pub swimming: bool,
    /// The rifle at his eye, and for how long he has held it steady.
    pub aiming: bool,
    pub aimed: f32,
    /// The revolver about to be fanned: for how long; and whether it is emptying.
    pub fan_t: f32,
    pub fanning: bool,
    burst: u32,
    /// Animals dazed by a burst, and for how much longer.
    pub dazed: Vec<(u32, f32)>,
    /// The last critical hit: where, and how long ago.
    pub crit: (f32, f32, f32),
    pub stamina: f32,
    winded: bool,
    pub up_t: f32,
    pub dodge_t: f32,
    dodge_cd: f32,
    dodge_to: (f32, f32),
    /// Seconds since he last got clear of a bite, and since he was last hurt.
    pub dodged: f32,
    pub hurt: f32,
    pub tool: Tool,
    pub loaded: [u32; 2],
    pub spare: [u32; 2],
    shot_cd: f32,
    pub reload_t: f32,
    pub bleeding: f32,
    pub bandages: u32,
    pub bandage_t: f32,
    healing: f32,
    /// The shard to be found next, taken only once it is the last; and the buildings the ones he has were in.
    pub shard: Shard,
    pub secured: Vec<usize>,
    /// (Not used any more: the shards he carries are silent. Jon, 26 Dec 2026. Kept so that runs saved before then can be opened.)
    chirp_t: f32,
    /// Seconds until the radio has something to say again about calling too early.
    early_t: f32,
    pub scanned: Vec<(usize, usize)>,
    pub scan_t: f32,
    ping_t: f32,
    /// Seconds since the last ping.
    pub pinged: f32,
    pub boat: Option<Boat>,
    missed: u32,
    /// Rooms he has been through for things to use, and how much longer the one he is at takes.
    /// (From when rooms were searched; kept so that older runs still load.)
    searched: Vec<(usize, usize)>,
    search_t: f32,
    pub ammo: Vec<Ammo>,
    #[serde(skip)]
    pub tracers: Vec<Tracer>,
    /// Animals he has seen lately, and when he last did.
    #[serde(skip)]
    pub spotted: Vec<(u32, f32)>,
    /// Things moving outside his sight: which way, and how strongly he senses it (0-1).
    pub sensed: Vec<(f32, f32)>,
    /// Short lines for the player, with their age.
    pub notes: Vec<(String, f32)>,
    #[serde(skip)]
    pub cues: Vec<Cue>,
    /// Hunters that have him up a tree, and those that have given that up, until when (see src/spy_tree.rs).
    #[serde(skip)]
    pub watches: Vec<tree::Watch>,
    #[serde(skip)]
    shunned: Vec<tree::Shun>,
    /// Blows on their way to him: whose, how long since it began, and whether he has rolled since.
    pub strikes: Vec<(u32, f32, bool)>,
    /// The last bite or blow a stroke of his blade broke off: where, and how long ago.
    #[serde(skip)]
    pub jolted: Option<(f32, f32, f32)>,
    /// Each T. rex that has just roared at him, and when (see `rex_roars`).
    #[serde(skip)]
    roared: Vec<(u32, f32)>,
    /// The Triceratops and Stegosaurus he has come too near.
    #[serde(skip)]
    minds: Vec<Minds>,
    /// He has a hunter that is after him in sight.
    pub aware: bool,
    /// Herds that have got used to him: seconds each has spent near him in peace.
    used_to: HashMap<u32, f32>,
    stride: f32,
    noise_t: f32,
    look_t: f32,
    pub landed: f32,
    pub shots: u32,
    /// How often he has pulled the trigger of an empty gun. (Not saved.)
    #[serde(skip)]
    pub clicks: u32,
    /// How much longer a shock trap holds his legs. (Too short to be worth saving.)
    #[serde(skip)]
    pub shocked: f32,
    /// And how much longer a hunter killer's thunderblast has him stunned: he can do nothing at all. (Nor this.)
    #[serde(skip)]
    pub stunned: f32,
    pub kills: u32,
    /// Those he has killed, for the end screen to pick up.
    #[serde(skip)]
    pub slain: Vec<Slain>,
    /// And those he has hurt that live, for the same.
    #[serde(skip)]
    pub struck: Vec<Slain>,
    pub end: Option<End>,
    /// What became of him.
    pub fate: String,
    #[serde(skip)]
    pub by: &'static str,
    /// The animal that last bit him (0: something else).
    #[serde(skip)]
    pub by_id: u32,
    // (a blow leaves marks an animal carries for days; he has his own kind of wound instead)
    clean_bleed: f32,
    pub kit: Kit,
    /// Whether his next lift is by air, and the hilltop it would come to.
    by_air: bool,
    pub hilltop: (f32, f32),
}

impl Boat {
    pub fn name(&self) -> &'static str {
        if self.air { "helicopter" } else { "boat" }
    }

    pub fn place(&self) -> &'static str {
        if self.air { "hilltop" } else { "dock" }
    }
}

impl Spy {
    /// Looking through the binoculars.
    /// Whether he saw this animal in the last few seconds: he can still place it.
    pub fn recalls(&self, id: u32, now: f32) -> bool {
        self.spotted.iter().any(|q| q.0 == id && now - q.1 < RECALLS)
    }
    pub fn glassing(&self) -> bool {
        self.kit.glasses && self.tool == Tool::Binoculars
    }

    fn gait(&self) -> Gait {
        if self.kit.bag.is_some() {
            return match self.stance {
                _ if self.sprinting => poach::RUNS,
                Stance::Standing => poach::STANDS,
                Stance::Crouched => poach::CROUCHES,
                Stance::Prone => poach::LIES_FLAT,
            };
        }
        match self.stance {
            _ if self.sprinting => SPRINT,
            Stance::Standing => UPRIGHT,
            Stance::Crouched => CROUCHED,
            Stance::Prone => PRONE,
        }
    }

    /// How often a shot that would have hit him misses, by how he holds himself.
    pub fn missed_by(&self) -> f32 {
        match self.stance {
            Stance::Standing => 0.0,
            Stance::Crouched => MISSES.0,
            Stance::Prone => MISSES.1,
        }
    }

    /// How far off he is seen, against a man walking.
    pub fn seen(&self) -> f32 {
        self.gait().seen * self.kit.shows()
    }

    /// The same to a hunter killer: up a tree he is as hard to see as lying flat, however he sits there (Jon, 29 Dec 2026).
    pub fn seen_by_killers(&self) -> f32 {
        if self.treed() { if self.kit.bag.is_some() { poach::LIES_FLAT } else { PRONE }.seen * self.kit.shows_flat() } else { self.seen() }
    }

    /// Whether he keeps low: crouched, flat, or up a tree. (For the hunter killers' eyes.)
    pub fn keeps_low(&self) -> bool {
        self.stance != Stance::Standing || self.treed()
    }

    /// The same to a dinosaur that isn't after him: from less far while he keeps still*. (Hunter killers have a rule of their own, `STILL`.)
    pub fn seen_still(&self) -> f32 {
        let most = if self.kit.asleep { KEPT_STILL[2] } else { KEPT_STILL[self.stance as usize] };
        self.seen() * (1.0 - most * (self.kit.still / SETTLES).min(1.0))
    }

    /// How far shut his eyes are for want of sleep, 0 to 1. (Not with a hunter in sight, nor just hurt.)
    pub fn nodding(&self, time: f32) -> f32 {
        if self.aware || self.hurt < 5.0 || self.end.is_some() { 0.0 } else { self.kit.nodding(time) }
    }

    pub fn note(&mut self, s: impl Into<String>) {
        let mut s = s.into();
        // (the Poacher carries a flashlight)
        if self.kit.bag.is_some() {
            s = s.replace("headlamp", "flashlight");
        }
        self.notes.retain(|n| n.0 != s);
        self.notes.push((s, 0.0));
        if self.notes.len() > 4 {
            self.notes.remove(0);
        }
    }

    pub fn cue(&mut self, name: &'static str, volume: f32) {
        self.cues.push(Cue { name, volume, at: None });
    }

    fn cue_at(&mut self, name: &'static str, volume: f32, x: f32, y: f32, reach: f32) {
        self.cues.push(Cue { name, volume, at: Some((x, y, reach)) });
    }

    /// The gun in his hand.
    pub fn gun(&self) -> Option<usize> {
        match self.tool {
            Tool::Revolver | Tool::Both => Some(0),
            Tool::Rifle => Some(1),
            _ => None,
        }
    }

    /// Pockets a find for gun `g`. False if he has no room for it.
    fn takes_rounds(&mut self, g: usize) {
        let n = FOUND_ROUNDS[g].min(GUNS[g].most.saturating_sub(self.ammo_for(g)));
        let name = GUNS[g].name.to_lowercase();
        self.spare[g] += n;
        self.cue("ammo_pickup", 0.6);
        self.note(format!("Found {n} {name} round{}.", if n == 1 { "" } else { "s" }));
    }

    /// Rounds, a bandage or a battery within reach that he has room for.
    fn ammo_at_hand(&self, w: &World) -> Option<usize> {
        let room = |g: usize| match g {
            WRAP => self.bandages < MOST_BANDAGES,
            CELL => self.kit.spare < kit::MOST_BATTERIES,
            _ => self.ammo_for(g) < GUNS[g].most,
        };
        self.ammo.iter().position(|a| room(a.gun) && dist(a.x, a.y, self.x, self.y) < REACH && !w.wall_between(a.x, a.y, self.x, self.y))
    }

    pub fn ammo_for(&self, g: usize) -> u32 {
        self.loaded[g] + self.spare[g]
    }
}

/// The map square a place is in: "K7".
pub fn square(x: f32, y: f32) -> String {
    let col = (x / GRID).max(0.0) as u8;
    format!("{}{}", (b'A' + col.min(25)) as char, (y / GRID).max(0.0) as u32 + 1)
}

fn o_at(h: &crate::ruins::Building, k: usize) -> (f32, f32) {
    (h.openings[k].x, h.openings[k].y)
}

pub(in crate::sim) fn turn_between(a: f32, b: f32) -> f32 {
    (a - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

impl World {
    /// Whether it is a man: him, or the commando of the testing room.
    pub fn is_spy(&self, id: u32) -> bool {
        self.is_him(id) || self.is_a_man(id)
    }

    /// Whether it is the man in the world (`World::spy`).
    pub(super) fn is_him(&self, id: u32) -> bool {
        self.spy.as_ref().map_or(false, |s| s.id == id)
    }

    /// Its pack is after him, but it is too far off to have heard: it goes on as if it were alone.
    pub(super) fn out_of_call(&self, c: &Creature, group: usize) -> bool {
        self.groups[group].hunt_target.map_or(false, |id| {
            self.is_spy(id) && c.target_id != Some(id) && self.get(id).map_or(false, |s| dist(c.x, c.y, s.x, s.y) > PACK_CALL)
        })
    }

    /// Sets a scene for a picture (see `Front::stage`).
    pub fn stage_spy(&mut self, what: &str) {
        let Some(mut s) = self.spy.take() else { return };
        let i = self.index[&s.id];
        s.notes.clear();
        let mut at = (s.x, s.y);
        match what {
            "aim" | "dodge" | "giant" | "dead" | "prone" | "play" => {
                // near the biggest hunter on open ground
                if let Some(q) = self.creatures.iter().filter(|q| q.sp == TREX && q.is_adult() && !self.indoors(q.x, q.y)).next().copied() {
                    let d = if what == "dodge" { 48.0 } else if what == "giant" { 170.0 } else { 260.0 };
                    if let Some(k) = (0..24).map(|k| k as f32 * 0.26).find(|a| self.terrain.is_land(q.x + a.cos() * d, q.y + a.sin() * d) && self.line_of_sight(q.x, q.y, q.x + a.cos() * d, q.y + a.sin() * d)) {
                        at = (q.x + k.cos() * d, q.y + k.sin() * d);
                        s.aim = (q.y - at.1).atan2(q.x - at.0);
                        if what == "giant" {
                            let j = self.index[&q.id];
                            let q = &mut self.creatures[j];
                            (q.target_id, q.committed_to, q.state) = (Some(s.id), Some(s.id), State::Hunting);
                            (q.last_seen_x, q.last_seen_y, q.search_t, q.hunt_rest) = (at.0, at.1, 15.0, 0.0);
                            (q.hunger, q.thirst, q.heading) = (30.0, 100.0, (at.1 - q.y).atan2(at.0 - q.x));
                            s.aware = true;
                            s.spotted.push((q.id, self.time));
                        }
                    }
                }
                s.tool = Tool::Rifle;
            }
            "portal" | "portal-behind" | "portal-map" => {
                // on the steps of the broken portal, or behind its arch
                if let Some(p) = self.nav.as_ref().and_then(|n| n.ruins.portal) {
                    at = if what != "portal-behind" { (p.x - 6.0, p.y + 20.0) } else { (p.x - 14.0, p.y - 22.0) };
                    s.aim = if what != "portal-behind" { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
                }
                // (with ISLA_WHO=poacher at work, ISLA_SECS seconds after it came to life)
                if s.kit.bag.as_ref().is_some_and(|g| g.tale.is_some()) {
                    self.portal_since = Some(self.time - std::env::var("ISLA_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0));
                }
            }
            "wade" => {
                if let Some(p) = self.beach() {
                    at = p;
                    s.aim = 0.6;
                }
            }
            "bow" => {
                // (ISLA_FACE: which way he faces, in quarter turns from the right)
                s.aim = std::env::var("ISLA_FACE").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0) * std::f32::consts::FRAC_PI_2;
                (s.tool, s.kit.bow, s.kit.arrows) = (Tool::Bow, true, 6);
            }
            "reeds" => {
                // on a bank with many about
                let reeds: Vec<(f32, f32)> = s.kit.loot.iter().filter(|l| l.what == kit::Find::Herb).map(|l| (l.x, l.y)).collect();
                let near = |p: &(f32, f32)| reeds.iter().filter(|q| dist(p.0, p.1, q.0, q.1) < 200.0).count();
                if let Some(&p) = reeds.iter().max_by_key(|p| near(p)) {
                    at = (p.0 + 45.0, p.1 + 10.0);
                    s.aim = std::f32::consts::PI;
                }
            }
            "flint" => {
                // flints all about him, more than ever lie together
                for i in 0..28 {
                    let (x, y) = (at.0 - 105.0 + (i % 7) as f32 * 35.0, at.1 - 75.0 + (i / 7) as f32 * 44.0);
                    s.kit.loot.push(kit::Loot { x, y, what: kit::Find::Stone });
                }
            }
            "extract" => {
                s.shard.taken = true;
                s.tool = Tool::Scanner;
            }
            "room" | "scan" => {
                at = (s.shard.x + 14.0, s.shard.y + 6.0);
                s.aim = 2.8;
                s.shard.found = what == "scan";
            }
            "smoke" | "window" => {
                // a fire in a room of middling size with one doorway and a window on the street, shut or open
                let nav = self.nav.clone().unwrap();
                let find = nav.ruins.buildings.iter().enumerate().flat_map(|(b, h)| nav.windows[b].iter().enumerate().map(move |(k, o)| (b, h, k, o))).find_map(|(b, h, k, o)| {
                    let r = h.rooms.iter().position(|r| o.out != 0 && o.x > r.x0 - 1.0 && o.x < r.x1 + 1.0 && o.y > r.y0 - 1.0 && o.y < r.y1 + 1.0)?;
                    let (q, ways) = (&h.rooms[r], h.openings.iter().filter(|o| o.a == r || o.b == Some(r)).count());
                    (h.rooms.len() > 1 && ways == 1 && q.w().min(q.h()) > 70.0 && q.w().max(q.h()) < 130.0).then_some((b, r, k))
                });
                if let Some((b, r, k)) = find {
                    let h = &nav.ruins.buildings[b];
                    let (o, m) = (nav.windows[b][k], h.rooms[r].mid());
                    for (j, _) in h.openings.iter().enumerate().filter(|(_, o)| o.a == r || o.b == Some(r)) {
                        self.set_door(b, j, false, false);
                    }
                    let w = h.to_world(o.x, o.y);
                    let l = dist(o.x, o.y, m.0, m.1).max(1.0);
                    at = h.to_world(o.x + (m.0 - o.x) / l * 24.0, o.y + (m.1 - o.y) / l * 24.0);
                    s.aim = (w.1 - at.1).atan2(w.0 - at.0);
                    let f = h.to_world(m.0 + (m.0 - o.x) * 0.3, m.1 + (m.1 - o.y) * 0.3);
                    s.kit.fires.push(kit::Fire::lit(f.0, f.1));
                    s.kit.air.rooms.push(smoke::Smoky { room: (b, r), fill: if what == "smoke" { 0.6 } else { 0.3 } });
                    if what == "window" {
                        s.kit.air.open.push((b, k));
                    }
                }
            }
            "dock" => {
                if let Some(b) = self.berth() {
                    at = b.0;
                    s.aim = (b.1 .1 - at.1).atan2(b.1 .0 - at.0);
                }
                s.shard.taken = true;
                s.boat = Some(Boat { air: false, comes: self.time - 1.0, leaves: self.time + BOAT_STAYS, told: 1 });
            }
            "camp" | "craft" => {
                // an evening by the fire, with one of everything he can set down
                self.time = (self.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.62;
                self.weather = Weather::Mild;
                let k = &mut s.kit;
                k.fires.push(kit::Fire::lit(at.0 + 30.0, at.1 - 12.0));
                k.clouds.push(kit::Cloud { x: at.0 + 190.0, y: at.1 - 60.0, age: 2.0 });
                for (i, w) in [kit::Find::Twig, kit::Find::Stone, kit::Find::Herb, kit::Find::Arrow].into_iter().enumerate() {
                    k.loot.push(kit::Loot { x: at.0 + 70.0 + i as f32 * 22.0, y: at.1 + 12.0, what: w });
                }
                (k.twigs, k.stones, k.herbs, k.arrows, k.bow, k.raw, k.food, k.wet, k.dirty) = (5, 3, 2, 4, true, 1, 0.4, -0.1, true);
                s.aim = 0.1;
            }
            "sextant" | "fixes" => {
                self.time = (self.time / DAY_SECONDS).floor() * DAY_SECONDS + DAY_SECONDS * 0.75;
                s.kit.fixes = vec![kit::Fix { x: at.0 + 300.0, y: at.1 - 200.0, r: 600.0, bearing: Some(1.0) }, kit::Fix { x: at.0 - 3000.0, y: at.1 + 900.0, r: 250.0, bearing: Some(0.4) }];
            }
            "heli" => {
                at = (s.hilltop.0 - 40.0, s.hilltop.1 + 30.0);
                s.aim = 0.0;
                s.shard.taken = true;
                s.boat = Some(Boat { air: true, comes: self.time - 1.0, leaves: self.time + BOAT_STAYS, told: 1 });
            }
            "siege" => at = self.stage_siege(&mut s, DEINO),
            "tree" => {
                let t = self.trees.iter().enumerate().filter(|t| t.1.r >= kit::CLIMBABLE).min_by(|a, b| dist(a.1.x, a.1.y, at.0, at.1).total_cmp(&dist(b.1.x, b.1.y, at.0, at.1))).unwrap();
                at = (t.1.x, t.1.y);
                s.kit.up = Some(kit::Climb { tree: t.0, t: 1.0, down: false });
            }
            "door" | "barricade" => {
                // before a barricade, reinforced and battered
                let nav = self.nav.clone().unwrap();
                let find = nav.ruins.buildings.iter().enumerate().find_map(|(b, h)| h.openings.iter().position(|o| o.breach && o.b.is_none() && o.width <= 32.0).map(|k| (b, k, h.to_world(o_at(h, k).0, o_at(h, k).1), h.to_world(h.rooms[h.openings[k].a].mid().0, h.rooms[h.openings[k].a].mid().1))));
                drop(nav);
                if let Some((b, k, g, m)) = find {
                    let l = dist(g.0, g.1, m.0, m.1).max(1.0);
                    at = (g.0 + (m.0 - g.0) / l * 26.0, g.1 + (m.1 - g.1) / l * 26.0);
                    s.aim = (g.1 - at.1).atan2(g.0 - at.0);
                    s.kit.twigs = 6;
                    if what == "door" {
                        s.kit.doors.push(doors::Door { b, k, hits: 3, strong: true, barricade: true });
                        self.set_door(b, k, false, false);
                    }
                }
            }
            _ => {}
        }
        match what {
            "aim" => s.aiming = true,
            "prone" => s.stance = Stance::Prone,
            "asleep" => (s.kit.asleep, s.kit.owed) = (true, 7.0),
            "stirred" => {
                (s.kit.asleep, s.kit.owed) = (true, 4.2);
                s.kit.stir.hears(&[TREX], self.time, 0.0);
            }
            "smoke-smelled" => {
                (s.kit.asleep, s.kit.owed) = (true, 4.2);
                // (on grass, with a real fire, or the smoke would be gone at once)
                (self.weather, self.weather_timer, self.wild.wet) = (Weather::Dry, 1e9, 0.0);
                let grass = |w: &World, x: f32, y: f32| w.terrain.biome_at(x, y) == Biome::Plains && !w.indoors(x, y);
                for k in 0..4000 {
                    let p = (WORLD_W * (0.1 + 0.8 * ((k * 37) % 101) as f32 / 101.0), WORLD_H * (0.1 + 0.8 * ((k * 53) % 97) as f32 / 97.0));
                    if grass(self, p.0, p.1) && grass(self, p.0 - 380.0, p.1) && self.start_fire(p.0 - 380.0, p.1, 60.0) {
                        at = p;
                        break;
                    }
                }
            }
            "both" | "prone-both" | "prone-revolver" | "prone-bow" | "prone-scanner" => {
                s.tool = match what { "prone-revolver" => Tool::Revolver, "prone-bow" => Tool::Bow, "prone-scanner" => Tool::Scanner, _ => Tool::Both };
                if what != "both" {
                    s.stance = Stance::Prone;
                }
                (s.kit.bow, s.kit.arrows) = (true, 6);
                s.aiming = std::env::var("ISLA_AIMS").is_ok();
                s.aim = std::env::var("ISLA_FACE").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0) * std::f32::consts::FRAC_PI_2;
            }
            "worn" => (s.kit.food, s.kit.wet, s.kit.owed, self.time) = (-0.1, -0.1, 7.5, (self.time / 45.0).floor() * 45.0 + 45.2),
            "dodge" => {
                (s.dodged, s.bleeding, s.health) = (0.2, 40.0, 38.0);
                // (his last smoke some hours ago, and running until just now)
                s.kit.smoke_t = kit::SMOKE_AGAIN * 0.6;
                s.kit.sounds(FOOTFALL * SPRINT.heard, 30.0);
                s.sensed.push((s.aim + 2.6, 0.9));
            }
            "dead" => {
                s.end = Some(End::Dead);
                s.fate = "Killed by a Tyrannosaurus rex".into();
            }
            "shards" => s.secured = vec![0, 1],
            "won" => {
                s.secured = vec![0; SHARDS];
                s.end = Some(End::Extracted);
                s.shard.taken = true;
                s.fate = "Extracted by boat".into();
            }
            _ => {}
        }
        (s.x, s.y) = at;
        (self.creatures[i].x, self.creatures[i].y) = at;
        self.creatures[i].health = s.health;
        self.spy = Some(s);
        self.rebuild_index();
    }

    /// Where the next data shard is: in a room that something as broad as `wide` can walk to, of a building he has had none
    /// from yet, with about as many rooms as its turn asks for, and some way from `from`. More
    /// often than not it lies onward, so that the five make a journey; back the way he came it can be, but seldom.
    pub(super) fn next_shard(&mut self, had: &[usize], wide: f32, from: Option<(f32, f32)>) -> Option<Shard> {
        let nav = self.nav.clone()?;
        let (least, most) = HOUSES[had.len().min(SHARDS - 1)];
        // (each building with its rooms, and how far it is from what is asked for)
        let mut homes: Vec<(f32, usize, Vec<usize>)> = Vec::new();
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            if had.contains(&b) || matches!(h.kind, Kind::Shack | Kind::NetStore | Kind::Barn) {
                continue;
            }
            let rooms: Vec<usize> = h.rooms.iter().enumerate().filter(|(r, q)| q.kind != Use::Basin && nav.fits[b][*r] >= wide && q.w() > 44.0 && q.h() > 44.0).map(|(r, _)| r).collect();
            if rooms.is_empty() {
                continue;
            }
            let n = rooms.len();
            let d = from.map_or(NEXT_SHARD.0, |p| dist(p.0, p.1, h.x, h.y));
            let off = (least.saturating_sub(n) + n.saturating_sub(most)) as f32 + ((NEXT_SHARD.0 - d).max(0.0) + (d - NEXT_SHARD.1).max(0.0)) / 750.0;
            homes.push((off, b, rooms));
        }
        let best = homes.iter().map(|h| h.0).fold(f32::MAX, f32::min);
        if homes.is_empty() {
            return None;
        }
        let been: Vec<(f32, f32)> = had.iter().map(|&b| (nav.ruins.buildings[b].x, nav.ruins.buildings[b].y)).collect();
        let odds: Vec<f32> = homes.iter().map(|(off, b, _)| {
            let [.., before, last] = been[..] else { return (*off <= best) as u32 as f32 };
            let h = &nav.ruins.buildings[*b];
            let ahead = 0.5 + 0.5 * turn_between((h.y - last.1).atan2(h.x - last.0), (last.1 - before.1).atan2(last.0 - before.0)).cos();
            let again = been[..been.len() - 1].iter().any(|p| dist(p.0, p.1, h.x, h.y) < BEEN_THERE);
            (-(off - best) * ILL_FITTING).exp() * (BACKWARD + (1.0 - BACKWARD) * ahead) * if again { RETURNS } else { 1.0 }
        }).collect();
        let mut luck = self.rng.range(0.0, odds.iter().sum::<f32>());
        let k = odds.iter().position(|o| { luck -= o; luck < 0.0 }).unwrap_or_else(|| odds.iter().rposition(|o| *o > 0.0).unwrap_or(0));
        let (_, b, rooms) = &homes[k];
        let (b, r) = (*b, rooms[self.rng.below(rooms.len())]);
        let q = nav.ruins.buildings[b].rooms[r];
        let (x, y) = nav.ruins.buildings[b].to_world(self.rng.range(q.x0 + 18.0, q.x1 - 18.0), self.rng.range(q.y0 + 18.0, q.y1 - 18.0));
        Some(Shard { x, y, room: (b, r), found: false, taken: false })
    }

    /// Puts the spy down on the island, with the first data shard to find. False on an island without buildings or a pier.
    pub fn land_spy(&mut self) -> bool {
        self.commando = None;
        let Some(nav) = self.nav.clone().filter(|n| !n.ruins.piers.is_empty()) else { return false };
        let mut c = self.new_creature(DRYO, 0.0, 0.0, 0.875, true, false);
        c.age = c.def().growth_s() * 1.2;
        // (nothing about him is anyone's mate, rival or herd-mate, and he starts no fights of his own)
        c.breed_cd = f32::MAX;
        c.stats = [5.0, 5.0, 5.0, 5.0, 1.0, 5.0];
        c.temper = [5.0; 3];
        c.health = HEALTH;
        let Some(shard) = self.next_shard(&[], indoors::shoulder(&c) + 1.0, None) else { return false };
        let (sx, sy) = (shard.x, shard.y);
        // he comes down in the open, some way from the shard, with nothing dangerous near
        let mut best = (f32::MIN, self.stage_x, self.stage_y);
        for _ in 0..600 {
            let (x, y) = (self.rng.range(800.0, WORLD_W - 800.0), self.rng.range(800.0, WORLD_H - 800.0));
            let open = self.terrain.is_land(x, y) && matches!(self.terrain.biome_at(x, y), Biome::Plains | Biome::Coast | Biome::Jungle | Biome::Highlands) && self.terrain.depth_at(x, y) <= 0.0 && nav.far_from_all(x, y);
            if !open || self.rock_grid.any(x, y, 90.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 30.0) {
                continue;
            }
            let d = dist(x, y, sx, sy);
            let near = self.creatures.iter().filter(|o| o.is_carn() || armoured(o)).map(|o| dist(o.x, o.y, x, y)).fold(f32::MAX, f32::min);
            let score = near.min(1000.0) - (4500.0 - d).max(0.0) - (d - 12000.0).max(0.0);
            if score > best.0 {
                best = (score, x, y);
            }
            if score >= 1000.0 {
                break;
            }
        }
        (c.x, c.y) = (best.1, best.2);
        let ammo = self.strew_ammo();
        let mut kit = self.pack_kit();
        kit.doors = self.unhinge_doors();
        kit.before = kit.doors.iter().map(|d| (d.b, d.k)).collect();
        let (hilltop, by_air) = (self.pick_hilltop(sx, sy), self.rng.chance(0.5));
        let (id, x, y) = (c.id, c.x, c.y);
        self.creatures.push(c);
        self.names.insert(id, "The spy".into());
        self.rebuild_index();
        let mut s = Spy {
            id,
            x,
            y,
            aim: 0.0,
            health: HEALTH,
            stance: Stance::Standing,
            sprinting: false,
            moving: false,
            swimming: false,
            aiming: false,
            aimed: 0.0,
            fan_t: 0.0,
            fanning: false,
            burst: 0,
            dazed: Vec::new(),
            crit: (0.0, 0.0, 100.0),
            stamina: STAMINA,
            winded: false,
            up_t: 0.0,
            dodge_t: 0.0,
            dodge_cd: 0.0,
            dodge_to: (1.0, 0.0),
            dodged: 100.0,
            hurt: 100.0,
            tool: Tool::Scanner,
            loaded: [5, 30],
            spare: [5, 0],
            shot_cd: 0.0,
            reload_t: 0.0,
            bleeding: 0.0,
            bandages: LANDS_BANDAGED,
            bandage_t: 0.0,
            healing: 0.0,
            shard,
            secured: Vec::new(),
            chirp_t: 1.0,
            early_t: 0.0,
            scanned: Vec::new(),
            scan_t: 0.0,
            ping_t: 1.0,
            pinged: 100.0,
            boat: None,
            missed: 0,
            searched: Vec::new(),
            search_t: 0.0,
            ammo,
            tracers: Vec::new(),
            spotted: Vec::new(),
            sensed: Vec::new(),
            notes: Vec::new(),
            cues: Vec::new(),
            watches: Vec::new(),
            shunned: Vec::new(),
            strikes: Vec::new(),
            jolted: None,
            roared: Vec::new(),
            minds: Vec::new(),
            aware: false,
            used_to: HashMap::new(),
            stride: 0.0,
            noise_t: 0.0,
            look_t: 0.0,
            landed: self.time,
            shots: 0, clicks: 0,
            shocked: 0.0,
            stunned: 0.0,
            kills: 0,
            slain: Vec::new(),
            struck: Vec::new(),
            end: None,
            fate: String::new(),
            by: "",
            by_id: 0,
            clean_bleed: 0.0,
            kit,
            by_air: by_air && hilltop.is_some(),
            hilltop: hilltop.unwrap_or((0.0, 0.0)),
        };
        s.cue("parachute_land", 0.6);
        s.note(format!("Find the {} data shards, one after another. The scanner shows the way.", ["no", "one", "two", "three", "four", "five"][SHARDS]));
        self.spy = Some(Box::new(s));
        true
    }

    /// Whether he can stand here: on land, wading in the shallows of a beach, or a step or two off any shore.
    pub(super) fn footing(&self, x: f32, y: f32) -> bool {
        [(0.0, 0.0), (12.0, 0.0), (-12.0, 0.0), (0.0, 12.0), (0.0, -12.0), (8.5, 8.5), (8.5, -8.5), (-8.5, 8.5), (-8.5, -8.5)].iter().any(|q| self.terrain.is_land(x + q.0, y + q.1)) || self.terrain.wadeable(x, y)
    }

    /// A place to wade, well out from a gentle beach (for the pictures and the checks).
    pub(super) fn beach(&self) -> Option<(f32, f32)> {
        let t = &self.terrain;
        (0..60000).map(|i| ((i % 300) as f32 * WORLD_W / 300.0, (i / 300) as f32 * WORLD_H / 200.0)).find(|p| {
            let near = |d: f32| (0..16).filter(|k| { let a = *k as f32 * 0.3927; t.is_land(p.0 + a.cos() * d, p.1 + a.sin() * d) }).count();
            t.wadeable(p.0, p.1) && t.sea_depth(p.0, p.1) > 0.25 && near(60.0) == 0 && near(300.0) > 5 && near(600.0) < 12 && !self.rock_grid.any(p.0, p.1, 400.0, |_| true)
        })
    }

    /// Whether an animal can go on here: on land, or into the shallows of the sea after him, and back out of them.
    pub(super) fn holds(&self, c: &Creature, x: f32, y: f32) -> bool {
        self.terrain.is_land(x, y) || self.spy.as_ref().map_or(false, |s| s.id != c.id) && (self.after_spy(c) || !self.terrain.is_land(c.x, c.y)) && self.terrain.wadeable(x, y)
    }

    /// Whether this animal is hunting him, or furious with him.
    pub(super) fn after_spy(&self, c: &Creature) -> bool {
        self.spy.as_ref().map_or(false, |s| c.target_id == Some(s.id) || c.irate_at == Some(s.id))
    }

    /// How deep the water is with him on the island: fresh, or the sea's shallows. (Without him nothing goes into the sea.)
    pub(super) fn wet_to(&self, x: f32, y: f32) -> f32 {
        self.terrain.depth_at(x, y).max(self.terrain.sea_depth(x, y))
    }

    /// Cartridges dropped here and there in and around the settlements, few of them.
    fn strew_ammo(&mut self) -> Vec<Ammo> {
        let Some(nav) = self.nav.clone() else { return Vec::new() };
        let mut spots: Vec<(f32, f32, f32, f32, f32)> = Vec::new();
        for s in &nav.ruins.settlements {
            let n = match s.site {
                Site::Town | Site::Port | Site::Airport => AMMO_IN_TOWN,
                Site::Village => 1 + self.rng.below(2),
                Site::Outpost => self.rng.chance(AMMO_IN_OUTPOST) as usize,
            };
            spots.extend((0..n).map(|_| (s.x, s.y, s.hw + 60.0, s.hh + 60.0, s.angle)));
        }
        for b in &nav.ruins.buildings {
            let alone = matches!(b.kind, Kind::Shack | Kind::Barn) && nav.ruins.settlements.iter().all(|s| dist(s.x, s.y, b.x, b.y) > s.hw + 300.0);
            if alone && self.rng.chance(AMMO_IN_OUTPOST) {
                spots.push((b.x, b.y, b.w * 0.5 + 40.0, b.h * 0.5 + 40.0, b.angle));
            }
        }
        let mut ammo = Vec::new();
        for (x, y, hw, hh, angle) in spots {
            for _ in 0..40 {
                let (dx, dy) = crate::ruins::turn(self.rng.range(-hw, hw), self.rng.range(-hh, hh), angle);
                let (x, y) = (x + dx, y + dy);
                // (on a floor he can reach or in the open, and not up against a wall)
                let open = nav.room_at(x, y).map_or(true, |(b, r)| nav.fits[b][r] >= 9.0);
                let clear = [(12.0, 0.0), (-12.0, 0.0), (0.0, 12.0), (0.0, -12.0)].iter().all(|q| !nav.wall_between(x, y, x + q.0, y + q.1));
                if open && clear && self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) < 0.05 {
                    ammo.push(Ammo { x, y, gun: self.rng.below(2) });
                    break;
                }
            }
        }
        // and in the rooms, anywhere on the floor
        for (b, h) in nav.ruins.buildings.iter().enumerate() {
            for (r, room) in h.rooms.iter().enumerate().filter(|r| nav.fits[b][r.0] >= 9.0) {
                let luck = self.rng.range(0.0, 1.0);
                if luck >= FINDS_BANDAGE + FINDS_AMMO + FINDS_BATTERY {
                    continue;
                }
                let gun = if luck < FINDS_BANDAGE { WRAP } else if luck >= FINDS_BANDAGE + FINDS_AMMO { CELL } else { self.rng.below(2) };
                for _ in 0..40 {
                    let (x, y) = h.to_world(self.rng.range(room.x0, room.x1), self.rng.range(room.y0, room.y1));
                    let clear = [(12.0, 0.0), (-12.0, 0.0), (0.0, 12.0), (0.0, -12.0)].iter().all(|q| !nav.wall_between(x, y, x + q.0, y + q.1));
                    if clear && nav.room_at(x, y) == Some((b, r)) && self.terrain.depth_at(x, y) < 0.05 {
                        if gun != WRAP || luck < FINDS_BANDAGE * BANDAGES_LEFT {
                            ammo.push(Ammo { x, y, gun });
                        }
                        break;
                    }
                }
            }
        }
        ammo
    }

    /// How far he sees ahead from where he is.
    pub fn spy_sight(&self) -> f32 {
        let Some(s) = &self.spy else { return 0.0 };
        let own = s.kit.eyes() * if !s.glassing() { 1.0 } else if s.kit.aloft() { GLASSES_ALOFT } else { GLASSES };
        if self.indoors(s.x, s.y) {
            return SIGHT_ROOM * (1.0 + 0.5 * s.kit.beam(self.time)) * own * (1.0 - 0.6 * s.kit.air.here);
        }
        // (his headlamp, or a fire close by, holds off half the dark or so)
        let lit = (1.0 - 0.6 * s.kit.beam(self.time)).min(if s.kit.by_fire(s.x, s.y, 130.0) { 0.6 } else { 1.0 });
        let dark = sleep::night_depth(self.time_of_day()) * lit;
        let own = own * if s.kit.aloft() { TREETOP } else { 1.0 };
        let rain = if self.weather == Weather::Monsoon { 0.85 } else { 1.0 };
        (SIGHT + (SIGHT_NIGHT - SIGHT) * dark) * rain * if s.stance == Stance::Prone { 0.8 } else { 1.0 } * if s.aiming { 1.2 } else { 1.0 } * own
    }

    /// Half the angle he sees ahead of him.
    pub fn spy_angle(&self) -> f32 {
        let day = 1.0 - sleep::night_depth(self.time_of_day());
        let free = self.spy.as_ref().map_or(true, |s| !s.aiming && !s.glassing());
        (HALF_ANGLE + if free { (HALF_ANGLE_DAY - HALF_ANGLE) * day } else { 0.0 })
            * self.spy.as_ref().map_or(1.0, |s| {
                if s.aiming {
                    0.7 - 0.35 * (s.aimed / STEADY).min(1.0)
                } else if s.glassing() {
                    0.4
                } else if s.kit.aloft() {
                    1.5
                } else {
                    1.0
                }
            })
    }

    /// Whether he sees something of radius `r` at (x, y).
    pub fn spy_sees(&self, x: f32, y: f32, r: f32) -> bool {
        if self.watching() {
            return true;
        }
        let Some(s) = &self.spy else { return false };
        let d = dist(s.x, s.y, x, y);
        if d < NEAR + r {
            return !self.wall_between(s.x, s.y, x, y);
        }
        let sight = self.spy_sight();
        // (the near edge of a big animal is enough)
        let off = turn_between((y - s.y).atan2(x - s.x), s.aim).abs();
        if d - r > sight * LOOKS.out || off > self.spy_angle() + (r / d).min(1.0).asin() * 0.7 {
            return false;
        }
        if self.smoke_between(s.x, s.y, x, y) {
            return false;
        }
        // (from a treetop he sees over everything but walls)
        d - r <= sight * self.spy_share(x, y) && (s.kit.aloft() || self.line_of_sight(s.x, s.y, x, y) && !self.view_blocked(s.x, s.y, x, y, r))
    }

    /// How far he sees towards a place past the buildings, as a share of his sight.
    fn spy_share(&self, x: f32, y: f32) -> f32 {
        let (Some(s), Some(n)) = (&self.spy, &self.nav) else { return 1.0 };
        n.view_share_of(s.x, s.y, x, y, &LOOKS)
    }

    /// How far he sees in one direction before a wall stops his eye: out of a window further than `reach`.
    pub fn spy_ray(&self, a: f32, reach: f32) -> f32 {
        let Some(s) = &self.spy else { return 0.0 };
        let share = |d: f32| self.spy_share(s.x + a.cos() * d, s.y + a.sin() * d);
        let clear = |d: f32| share(d) > 0.0;
        let (mut lo, mut hi) = (0.0, reach);
        if clear(reach) {
            if share(reach) <= 1.0 {
                return reach;
            }
            (lo, hi) = (reach, reach * LOOKS.out);
            if clear(hi) {
                return hi;
            }
        }
        for _ in 0..8 {
            let m = (lo + hi) * 0.5;
            if clear(m) {
                lo = m;
            } else {
                hi = m;
            }
        }
        // (the wall itself is seen)
        (lo + indoors::WALL * 2.0).min(hi.max(reach))
    }

    /// Whether `by`'s blow at `id` is still on its way. Between animals blows land at once; the spy sees them coming.
    pub(super) fn winds_up(&mut self, by: u32, id: u32) -> bool {
        // (only a Brachiosaurus reaches him up a tree: no other animal, and no hunter killer's teeth)
        let short = self.get(by).map_or(false, |c| !tree::reaches_up(c));
        let Some(s) = self.spy.as_mut().filter(|s| s.id == id) else { return false };
        if short && s.treed() {
            return true;
        }
        match s.strikes.iter().position(|k| k.0 == by) {
            Some(k) if s.strikes[k].1 < WIND_UP => true,
            Some(k) => {
                s.strikes.remove(k);
                false
            }
            None => {
                s.strikes.push((by, 0.0, false));
                true
            }
        }
    }

    /// How often shots miss the man `id`, whichever of the men he is; never for an animal.
    pub(super) fn often_missed(&self, id: u32) -> f32 {
        let other = self.commando.as_ref().and_then(|k| k.other.as_ref());
        match self.spy.as_ref().filter(|s| s.id == id).or(other.filter(|s| s.id == id)) {
            Some(s) => s.missed_by(),
            None => self.muster.low.iter().find(|q| q.0 == id).map_or(0.0, |q| q.1),
        }
    }

    pub(super) fn shot_misses(&mut self, id: u32) -> bool {
        let often = self.often_missed(id);
        often > 0.0 && self.rng.chance(often)
    }

    /// A blow about to land on `id`: what is left of it if that is the spy and he is rolling clear. A bite that would
    /// have killed him then still leaves a bad wound.
    pub(super) fn on_spy(&mut self, id: u32, by: usize, who: u32, dmg: f32) -> f32 {
        let Some(s) = self.spy.as_mut().filter(|s| s.id == id) else { return dmg };
        if self.spared && by != DEINO {
            return 0.0;
        }
        (s.by, s.by_id) = (SPECIES[by].name, who);
        if s.dodge_t <= 0.0 {
            return dmg;
        }
        s.dodged = 0.0;
        s.cue("bite_miss", 0.6);
        if dmg >= s.health {
            GRAZE.min(s.health - 5.0).max(0.0)
        } else {
            0.0
        }
    }

    /// How well this animal's herd has come to know him, 0 to 1.
    pub(super) fn at_ease_with(s: &Spy, c: &Creature) -> f32 {
        (c.group.and_then(|g| s.used_to.get(&g)).copied().unwrap_or(0.0) / 45.0).min(1.0)
    }

    /// A plant- or egg-eater keeps its distance from a man, the less the longer its herd has known him. The small ones do it from
    /// further off; the bold among the big ones stand their ground. The small ones keep clear of his fires too.
    pub(super) fn shies_from_spy(&self, c: &Creature) -> Option<(f32, f32, f32)> {
        let s = self.spy.as_ref().filter(|_| self.decoy.is_none())?;
        let small = c.def().base_radius <= SCARED_PREY;
        if c.id == s.id || c.is_carn() || s.end.is_some() || (!small && c.stat(AGG) >= BOLD) || Self::stands_off(c) {
            return None;
        }
        if let Some(f) = s.kit.fires.iter().find(|f| small && f.left > 0.0 && dist(f.x, f.y, c.x, c.y) < kit::FIRE_KEEPS_OFF && !self.wall_between(c.x, c.y, f.x, f.y)) {
            return Some((f.x, f.y, dist(f.x, f.y, c.x, c.y)));
        }
        let d = dist(c.x, c.y, s.x, s.y);
        let far = if small { SHY } else { SHY_BIG + c.radius() } * s.seen_still() * (1.0 - 0.65 * Self::at_ease_with(s, c));
        (d < far && self.view_of(c, self.get(s.id)?) > 0.0).then_some((s.x, s.y, d))
    }

    /// A grown Triceratops or Stegosaurus: it warns him off rather than draw off itself. So does any other animal of some size that is
    /// touchy enough by nature and by its kind (wary.rs; Jon, 2 Jan 2027).
    pub(super) fn stands_off(c: &Creature) -> bool {
        c.growth() >= 0.7 && (Self::horned(c) || Self::bristles(c))
    }
    fn horned(c: &Creature) -> bool {
        matches!(c.sp, TRIC | STEG)
    }
    fn bristles(c: &Creature) -> bool {
        !wary::off() && !aquatic(c.sp) && !matches!(c.sp, TROO | BRACH) && c.def().base_radius >= SPECIES[PACH].base_radius.min(SPECIES[UTAH].base_radius) && c.touchy() >= BRISTLES
    }

    /// One step of such an animal when he is too near: it faces him and threatens, and charges when its patience is gone. True if that
    /// is what it is about.
    pub(super) fn warns_him_off(&mut self, c: &mut Creature, dt: f32, frac: &mut f32) -> bool {
        if !Self::stands_off(c) || self.decoy.is_some() {
            return false;
        }
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none()) else { return false };
        // (a hunter with an appetite, or with business of its own, doesn't warn: it hunts, or goes its way)
        let horned = Self::horned(c);
        if !horned && (c.target_id.is_some() || c.committed_to.is_some() || c.hound.foe.is_some() || (c.is_carn() && (c.hunger < 60.0 || self.tracks_him(c)))) {
            return false;
        }
        let (now, old) = (self.time, s.minds.iter().find(|m| m.id == c.id).copied());
        let d = dist(c.x, c.y, s.x, s.y);
        if old.is_none() && d > WARNS * YOUNG.1 + c.radius() {
            return false;
        }
        let Some(me) = self.get(s.id).copied() else { return false };
        let busy = matches!(c.state, State::Sleeping | State::Duelling | State::Fleeing | State::Courting) || c.injury_speed() < 0.5;
        let (shows, calm) = (s.seen_still(), Self::at_ease_with(s, c));
        let hidden = s.kit.asleep || s.kit.up.is_some();
        let young = !hidden && self.creature_grid.any(c.x, c.y, YOUNG.0, |j| {
            let q = &self.creatures[j];
            q.alive && q.sp == c.sp && q.growth() < 0.5 && dist(q.x, q.y, c.x, c.y) < YOUNG.0
        });
        let k = shows * if young { YOUNG.1 } else { 1.0 } * if horned { 1.0 } else { 0.5 + 0.5 * c.touchy() };
        let off = d - c.radius();
        let near = !busy && !hidden && off < WARNS * k && self.view_of(c, &me) > 0.0 && !self.wall_between(c.x, c.y, me.x, me.y);
        let mut m = old.unwrap_or(Minds { id: c.id, gone: 0.0, charge: None, threat: f32::MIN, mock: None });
        m.charge = None;
        let lasts = (PATIENCE.0 - PATIENCE.1 * c.stat(AGG)).max(2.0) * (1.0 + calm) * if horned { 1.0 } else { 1.5 };
        if near {
            m.gone += dt / lasts * if off < CROWDS * k { HURRIES } else { 1.0 };
        } else {
            m.gone -= dt / lasts * 0.5;
        }
        let first = near && m.threat == f32::MIN;
        let threatens = near && now - m.threat > THREATENS;
        // (the first time it only makes as if to)
        let mocks = near && !horned && m.gone >= 1.0 && m.mock.is_none();
        if mocks {
            (m.gone, m.mock, m.threat) = (0.35, Some(now), now);
        }
        let charges = near && m.gone >= 1.0;
        if threatens || charges {
            m.threat = now;
        }
        if charges {
            (m.gone, m.charge) = (0.5, Some(now));
        }
        let s = self.spy.as_mut().unwrap();
        s.minds.retain(|q| q.id != c.id);
        if near || m.gone > 0.0 {
            s.minds.push(m);
        }
        if !near {
            if c.state == State::Defending && old.is_some() {
                c.state = State::Wandering;
            }
            return false;
        }
        c.heading = (me.y - c.y).atan2(me.x - c.x);
        if charges {
            self.startled(c);
            self.enrage(c, &me);
            // (`enrage` has forgotten that it is only seeing him off)
            self.spy.as_mut().unwrap().minds.push(m);
            self.spy.as_mut().unwrap().note(format!("The {} charges!", c.def().name));
            *frac = 1.0;
            return true;
        }
        if let Some(t) = m.mock.filter(|t| now - t < MOCK.0) {
            if mocks {
                self.fx_as(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 3.5, Some(heard::THREAT));
                self.spy.as_mut().unwrap().note(format!("The {} makes a mock charge. Get away from it.", c.def().name));
            }
            if off > MOCK.1 && t <= now {
                (c.state, c.fx, c.fy, c.tx, c.ty) = (State::Defending, me.x, me.y, me.x, me.y);
                *frac = 1.0;
                return true;
            }
        }
        if first {
            self.spy.as_mut().unwrap().note(format!("The {} warns you off. Back away.", c.def().name));
        }
        if threatens && !self.holds_its_tongue(c, None) {
            self.fx_as(Fx::Roar, c.x, c.y, c.sp, c.heading, c.radius() * 3.5, Some(heard::THREAT));
        }
        (c.state, c.fx, c.fy, c.tx, c.ty) = (State::Defending, me.x, me.y, c.x, c.y);
        *frac = 0.0;
        true
    }

    /// Since when it charges him only for coming too near.
    fn sees_him_off(&self, c: &Creature) -> Option<f32> {
        self.spy.as_ref().filter(|s| c.irate_at == Some(s.id))?.minds.iter().find(|m| m.id == c.id)?.charge
    }

    /// The rush its charge begins with.
    pub(super) fn rush_at_him(&self, c: &Creature) -> f32 {
        self.sees_him_off(c).map_or(1.0, |t| if self.time - t < RUSH.1 { RUSH.0 } else { 1.0 })
    }

    /// Whether an animal in a fury at the player lets him go now: one that only saw him off once he is far enough, and any other
    /// by `lost`, the rule for all furies, unless it still has him in sight and hasn't come `FURY` times as far.
    pub(super) fn has_done_with_him(&self, c: &Creature, him: &Creature, lost: f32) -> bool {
        let d = dist(c.x, c.y, him.x, him.y);
        if self.sees_him_off(c).is_some() {
            return d > SEEN_OFF;
        }
        d > lost && (d > lost * FURY || !self.can_see(c, him, lost * FURY))
    }

    /// What animals he comes too close to make of it: fed little hunters slip away, and now and then a bold one turns on him.
    fn crowded_by_spy(&mut self, dt: f32) {
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none() && !s.kit.asleep && s.kit.up.is_none()) else { return };
        let Some(me) = self.get(s.id).copied() else { return };
        let shows = s.seen_still();
        let mut near = Vec::new();
        self.creature_grid.query(me.x, me.y, GIVES_ROOM + 30.0, &mut near);
        for j in near {
            let q = self.creatures[j as usize];
            let busy = matches!(q.state, State::Sleeping | State::Vendetta | State::Duelling | State::Fleeing | State::Courting | State::Hunting | State::Stalking | State::Sneaking);
            if !q.alive || q.id == me.id || busy || self.keeps_its_nerve(&q) || matches!(q.sp, TROO | DSUC) || Self::stands_off(&q) || q.target_id == Some(me.id) || q.committed_to == Some(me.id) || self.view_of(&q, &me) <= 0.0 || self.wall_between(q.x, q.y, me.x, me.y) {
                continue;
            }
            let d = dist(q.x, q.y, me.x, me.y);
            let calm = self.spy.as_ref().map_or(0.0, |s| Self::at_ease_with(s, &q));
            let fights = (q.is_carn() || q.def().base_radius >= SPECIES[PACH].base_radius) && q.growth() >= 0.7;
            let over = (q.stat(AGG) - BOLD).max(0.0);
            if fights && d - q.radius() < TOO_CLOSE * shows && self.rng.chance(TURNS_ON_HIM * over * (1.0 - calm) * dt) {
                let mut q = q;
                self.startled(&mut q);
                self.enrage(&mut q, &me);
                self.creatures[j as usize] = q;
            } else if q.is_carn() && q.def().base_radius <= SPECIES[DEINO].base_radius && q.hunger > 60.0 && q.stat(AGG) < BRAVEST && d < GIVES_ROOM * shows {
                let q = &mut self.creatures[j as usize];
                (q.state, q.flee_t, q.fx, q.fy) = (State::Fleeing, 2.5, me.x, me.y);
            }
        }
    }

    /// How far off the nearest hunter is that is after him and that he has seen. (For the tips; it changes nothing.)
    pub fn hunter_seen(&self) -> Option<f32> {
        let s = self.spy.as_ref().filter(|s| s.aware && s.end.is_none())?;
        let after = |q: &&Creature| q.alive && (q.target_id == Some(s.id) || (q.state == State::Vendetta && q.irate_at == Some(s.id))) && s.recalls(q.id, self.time);
        self.creatures.iter().filter(after).map(|q| dist(q.x, q.y, s.x, s.y) - q.radius()).min_by(f32::total_cmp)
    }

    /// The nearest giant after him that he knows of and near enough to think of his smoke: where it is, and whether smoke let off
    /// now would stun it. (For the screen.)
    pub fn giant_coming(&self) -> Option<(f32, f32, bool)> {
        let s = self.spy.as_ref().filter(|s| s.aware && s.end.is_none() && !s.swimming && !s.kit.asleep && s.kit.up.is_none())?;
        let near = |q: &Creature| dist(q.x, q.y, s.x, s.y);
        self.creatures
            .iter()
            .filter(|q| q.alive && q.is_carn() && q.target_id == Some(s.id) && s.recalls(q.id, self.time) && near(q) < kit::SMOKE_THINKS)
            .filter(|q| crate::audio::weight_class(q.def().base_radius) == 3 && q.growth() > 0.8 && !s.dazed.iter().any(|d| d.0 == q.id))
            .filter(|q| !self.wall_between(q.x, q.y, s.x, s.y) && !self.smoke_between(q.x, q.y, s.x, s.y))
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .map(|q| (q.x, q.y, near(q) - q.radius() < kit::SMOKE_R))
    }

    /// Whether he has seen that he is hunted.
    pub(super) fn spy_unaware(&self) -> bool {
        self.spy.as_ref().map_or(true, |s| !s.aware)
    }

    /// One frame of the game with him in it: a step, and while he sleeps as many more as there is `time` for, unless a noise
    /// outside has half woken him.
    pub fn spy_frame(&mut self, o: &Orders, dt: f32, time: impl Fn() -> bool) {
        let still = Orders::default();
        let o = &self.sleeps_on(o, dt);
        for k in 0..kit::SLEEP_SPEED {
            if k > 0 && !(self.spy.as_ref().map_or(false, |s| s.kit.asleep && !s.kit.stir.on()) && time()) {
                break;
            }
            // (a key counts once a frame: the B that puts him to sleep must not wake him in the next step)
            let sounds = self.sound_events.len();
            self.move_spy(if k == 0 { o } else { &still }, dt);
            self.step(dt);
            self.after_spy_step();
            self.stirs(sounds, dt);
        }
    }

    /// The spy's own part of a step of `dt` seconds, before the island's.
    pub fn move_spy(&mut self, o: &Orders, dt: f32) {
        self.tale_step(dt);
        let Some(mut s) = self.spy.take() else { return };
        for n in &mut s.notes {
            n.1 += dt;
        }
        s.notes.retain(|n| n.1 < 7.0);
        for t in &mut s.tracers {
            t.4 += dt;
        }
        s.tracers.retain(|t| t.4 < 0.12);
        s.dodged += dt;
        s.jolted = s.jolted.map(|j| (j.0, j.1, j.2 + dt)).filter(|j| j.2 < 0.9);
        s.hurt += dt;
        s.pinged += dt;
        s.crit.2 += dt;
        for d in &mut s.dazed {
            d.1 -= dt;
        }
        s.dazed.retain(|d| d.1 > 0.0);
        // blows on their way: one he has rolled clear of hits nothing
        let mut clear = false;
        for k in &mut s.strikes {
            k.1 += dt;
            k.2 |= s.dodge_t > 0.0;
            clear |= k.2 && k.1 > WIND_UP + 0.1;
        }
        s.strikes.retain(|k| k.1 <= WIND_UP + 0.1);
        if clear {
            s.dodged = 0.0;
            s.cue("bite_miss", 0.6);
        }
        let me = self.index.get(&s.id).copied().filter(|_| s.end.is_none());
        let Some(i) = me else {
            self.spy = Some(s);
            return;
        };
        let mut c = self.creatures[i];
        // what the island did to him since
        if c.health < s.health - 0.01 {
            s.hurt = 0.0;
            s.healing = 0.0;
            s.bandage_t = 0.0;
            s.cue("spy_hurt", 0.8);
            if s.bleeding <= 0.0 {
                s.note("Bleeding. Bandage it.");
            }
            s.bleeding = BLEED_SECS;
        }
        c.wound_minor = 0.0;
        c.wound_serious = 0.0;
        c.broken_leg = 0.0;
        c.lame = false;
        c.lost_limb = false;
        c.eyes_lost = 0;
        c.losses = [0; NSP];
        c.phobia = 0;
        c.irate = 0.0;
        c.irate_at = None;
        c.panic = 0.0;
        c.age = c.def().growth_s() * 1.2;
        (c.hunger, c.thirst, c.fatigue) = (80.0, 80.0, 0.0);
        if s.dodged < 0.3 {
            c.fracture_t = c.fracture_t.min(s.clean_bleed);
        }
        c.fracture_t = (c.fracture_t - dt).max(0.0);
        s.clean_bleed = c.fracture_t;

        // (one press does one thing: the scanner's find and the way out first, then the rest)
        let mut o = *o;
        if s.kit.asleep || s.kit.up.is_some() {
            o = self.held_still(&mut s, &mut c, &o, dt);
        }
        if s.stunned > 0.0 {
            s.stunned -= dt;
            o = Orders::default();
        }
        let o = &mut o;
        let was = (c.x, c.y, s.stance, s.tool, s.shots);
        self.spy_body(&mut s, &mut c, o, dt);
        self.spy_hands(&mut s, &mut c, o, dt);
        self.spy_scanner(&mut s, &c, o, dt);
        self.tale_hands(&mut s, o);
        self.spy_boat(&mut s, &c, o);
        self.spy_finds(&mut s);
        self.takes_guns(&mut s);
        self.spy_doors(&mut s, &c, o, dt);
        self.spy_windows(&mut s, &c, o);
        self.spy_kit(&mut s, &mut c, o, dt);
        self.spy_air(&mut s, &mut c, dt);
        self.poach(&mut s, &c, o, dt);
        // (he keeps still: he goes nowhere, nor up or down, fires nothing, swaps nothing and has no work in hand)
        let kept = dist(c.x, c.y, was.0, was.1) < 3.0 * dt && !s.moving && s.dodge_t <= 0.0 && s.up_t <= 0.0 && (s.stance, s.tool, s.shots) == (was.2, was.3, was.4);
        s.kit.still = if kept && s.kit.job.is_none() && s.kit.swung > dt && s.kit.bow_cd <= 0.0 { s.kit.still + dt } else { 0.0 };

        s.health = c.health;
        (s.x, s.y) = (c.x, c.y);
        c.last_health = c.health;
        c.bleed_t = if s.bleeding > 0.0 { 1.0 } else { 0.0 };
        c.state = if s.sprinting { State::Fleeing } else { State::Wandering };
        c.flee_t = if s.sprinting { 0.5 } else { 0.0 };
        (c.tx, c.ty) = (c.x, c.y);
        c.target_id = None;
        c.group = None;
        if c.health <= 0.0 && s.end.is_none() {
            c.alive = false;
            (s.by, s.by_id) = ("", 0);
        }
        self.creatures[i] = c;
        self.spy = Some(s);
        self.litter(dt);
        self.tend_watches();
        self.spy_senses(dt);
        self.seen_through_windows(dt);
        self.crowded_by_spy(dt);
    }

    /// Legs: stance, sprint, dodge and getting about.
    fn spy_body(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) {
        if let Some((lx, ly)) = o.look.filter(|l| dist(l.0, l.1, c.x, c.y) > 10.0) {
            s.aim = (ly - c.y).atan2(lx - c.x);
        }
        s.shocked = (s.shocked - dt).max(0.0);
        let held = s.shocked > 0.0;
        let l = if held { 0.0 } else { o.go.0.hypot(o.go.1) };
        let go = if l > 0.01 { (o.go.0 / l, o.go.1 / l) } else { (0.0, 0.0) };
        s.moving = l > 0.01;
        s.swimming = c.depth > 0.5;
        // (sprinting, rolling or being hurt spoils the aim)
        s.aiming = o.aim && (s.tool == Tool::Rifle || (s.tool == Tool::Bow && s.kit.bow)) && !s.swimming && !(o.sprint && s.moving) && s.dodge_t <= 0.0 && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        s.dodge_t = (s.dodge_t - dt).max(0.0);
        s.dodge_cd = (s.dodge_cd - dt).max(0.0);
        s.up_t = (s.up_t - dt).max(0.0);
        let set = |s: &mut Spy, to: Stance| {
            if s.stance == Stance::Prone && to != Stance::Prone {
                s.up_t = GET_UP;
            }
            s.stance = to;
        };
        if o.crouch {
            let to = if s.stance == Stance::Crouched { Stance::Standing } else { Stance::Crouched };
            set(s, to);
        }
        if o.prone {
            let to = if s.stance == Stance::Prone { Stance::Standing } else { Stance::Prone };
            set(s, to);
        }
        if s.swimming && s.stance != Stance::Standing {
            s.stance = Stance::Standing;
        }
        if o.sprint && s.moving && s.stance != Stance::Standing {
            set(s, Stance::Standing);
        }
        s.sprinting = o.sprint && s.moving && !s.aiming && !s.winded && s.up_t <= 0.0 && s.kit.job.is_none() && s.stance == Stance::Standing && !s.swimming && c.fracture_t <= 0.0;
        if s.sprinting {
            s.stamina = (s.stamina - dt).max(0.0);
            if s.stamina <= 0.0 {
                s.winded = true;
                s.cue("spy_tired", 0.5);
            }
        } else {
            s.stamina = (s.stamina + dt * s.kit.snug.lifts(kit::FRESH_WIND) * if s.moving { 0.45 } else { 0.9 }).min(s.breath() * s.kit.wind());
            if s.stamina > 3.0 {
                s.winded = false;
            }
        }
        if o.dodge && !held && s.dodge_t <= 0.0 && s.dodge_cd <= 0.0 && s.stamina >= 1.5 && s.up_t <= 0.0 && s.stance != Stance::Prone && !s.swimming {
            s.dodge_t = DODGE;
            s.dodge_cd = DODGE_GAP;
            s.stamina -= 1.5;
            s.cue("spy_dodge", 0.5);
            // (the Poacher has no smoke; a dodge breaks off his kata)
            match s.kit.blades.as_mut() {
                Some(b) => b.kata = None,
                None => self.smoke_dodge(s, c),
            }
            // (and in his tale a snare instead)
            self.dodge_snare(s, c);
            // (standing still, he springs back from what he faces)
            s.dodge_to = if s.moving { go } else { (-s.aim.cos(), -s.aim.sin()) };
        }
        let (h0, ahead) = (self.terrain.height_at(c.x, c.y), self.terrain.height_at(c.x + go.0 * 30.0, c.y + go.1 * 30.0));
        let grade = (ahead - h0) / 30.0;
        let slope = if grade > 0.0 { 1.0 / (1.0 + CLIMBS * grade) } else { 1.0 };
        let mut v = WALK * if s.kit.bag.is_some() { poach::PACE } else { 1.0 } * s.kit.legs() * s.gait().speed * slope * self.water_factor(c).max(0.35) * (1.0 - 0.75 * self.terrain.sea_depth(c.x, c.y)) * self.paving(c);
        if c.fracture_t > 0.0 {
            v *= 0.5; // held down
        }
        if s.up_t > 0.0 || !s.moving {
            v = 0.0;
        }
        v *= 1.0 - 0.7 * s.nodding(self.time);
        if s.aiming && s.stance == Stance::Standing {
            v *= CROUCHED.speed;
        }
        if s.bandage_t > 0.0 || s.scan_t > 0.0 || s.glassing() {
            v *= 0.4;
        }
        let (mut vx, mut vy) = (go.0 * v, go.1 * v);
        if s.dodge_t > 0.0 {
            let fast = if s.kit.bag.is_some() { poach::ROLLS } else { DODGE_SPEED };
            (vx, vy) = (s.dodge_to.0 * fast, s.dodge_to.1 * fast);
        } else if let Some((b, v)) = s.kit.blades.and_then(|b| b.speed().map(|v| (b, v))) {
            (vx, vy) = (b.way.cos() * v, b.way.sin() * v);
        }
        let k = (14.0 * dt).min(1.0);
        c.vx += (vx - c.vx) * k;
        c.vy += (vy - c.vy) * k;
        // in short steps, so that nothing solid is jumped over
        let n = ((c.vx.hypot(c.vy) * dt / 3.0).ceil() as usize).clamp(1, 24);
        let (x0, y0) = (c.x, c.y);
        for _ in 0..n {
            let (mut nx, mut ny) = (c.x + c.vx * dt / n as f32, c.y + c.vy * dt / n as f32);
            let mut near = Vec::new();
            self.rock_grid.query(nx, ny, 70.0, &mut near);
            for &j in &near {
                let rk = self.rock_for(j as usize, c.radius());
                let (min, d) = (rk.r + c.radius() * 0.6, dist(nx, ny, rk.x, rk.y));
                if d < min && d > 0.01 {
                    (nx, ny) = (rk.x + (nx - rk.x) / d * min, rk.y + (ny - rk.y) / d * min);
                }
            }
            near.clear();
            self.creature_grid.query(nx, ny, 60.0, &mut near);
            for &j in &near {
                let b = &self.creatures[j as usize];
                let (min, d) = ((b.radius() + c.radius()) * 0.8, dist(nx, ny, b.x, b.y));
                if b.id != c.id && b.alive && d < min && d > 0.01 && min - d < 12.0 {
                    let push = (min - d).min(1.5);
                    (nx, ny) = (nx + (nx - b.x) / d * push, ny + (ny - b.y) / d * push);
                }
            }
            (nx, ny) = self.slide_along(c.x, c.y, nx, ny, GIRTH);
            // (and along the shore: he can wade a little way out)
            let ok = |x: f32, y: f32| self.footing(x, y) && !(self.nav.is_some() && self.wall_between(c.x, c.y, x, y));
            if s.kit.up.is_some() || s.kit.asleep {
                // (he stays where he is)
            } else if ok(nx, ny) {
                (c.x, c.y) = (nx, ny);
            } else {
                let (dx, dy) = (nx - c.x, ny - c.y);
                let bent = [0.5f32, -0.5, 1.0, -1.0, 1.4, -1.4].iter().map(|a| (c.x + (dx * a.cos() - dy * a.sin()) * a.cos(), c.y + (dx * a.sin() + dy * a.cos()) * a.cos())).find(|p| ok(p.0, p.1));
                if let Some(p) = bent {
                    (c.x, c.y) = p;
                }
            }
        }
        // (knocked into deep water, off the pier or the shore, he hauls himself out at the nearest place)
        if !self.footing(c.x, c.y) {
            let out = (1..40).flat_map(|r| (0..16).map(move |k| (r as f32 * 6.0, k as f32 * std::f32::consts::TAU / 16.0))).map(|(r, a)| (c.x + a.cos() * r, c.y + a.sin() * r)).find(|p| self.footing(p.0, p.1));
            if let Some(p) = out {
                (c.x, c.y) = p;
            }
        }
        (c.x, c.y) = (c.x.clamp(10.0, WORLD_W - 10.0), c.y.clamp(10.0, WORLD_H - 10.0));
        let went = dist(x0, y0, c.x, c.y);
        c.heading = s.aim;
        c.speed_now = if dt > 0.0 { went / dt } else { 0.0 };
        c.depth = self.wet_to(c.x, c.y);
        c.travelled += went;
        c.walk_phase += went / 6.0;
        // footsteps
        s.stride += went;
        let pace = if s.sprinting { 30.0 } else { 20.0 };
        if s.stride > pace && s.dodge_t <= 0.0 {
            s.stride = 0.0;
            // (the depth is that of rivers and lakes: at the shore he wades in the sea)
            let ground = if c.depth > 0.08 || !self.terrain.is_land(c.x, c.y) {
                "spy_step_water"
            } else if self.terrain.on_deck(c.x, c.y) {
                "spy_step_wood"
            } else if self.indoors(c.x, c.y) {
                "spy_step_concrete"
            } else if self.hard_ground(c.x, c.y) {
                "spy_step_paving"
            } else {
                match self.terrain.biome_at(c.x, c.y) {
                    Biome::Jungle => "spy_step_leaves",
                    Biome::Coast => "spy_step_sand",
                    Biome::Highlands => "spy_step_rock",
                    Biome::River => "spy_step_mud",
                    _ => "spy_step_grass",
                }
            };
            s.cue(ground, 0.12 + 0.2 * s.gait().heard);
        }
        // wounds
        if s.bleeding > 0.0 {
            s.bleeding -= dt;
            c.health -= BLEED_RATE * dt;
            c.blood_t -= dt;
            if c.blood_t <= 0.0 {
                c.blood_t = if c.speed_now > 5.0 { 0.5 } else { 1.5 };
                self.drip(c.x, c.y, 8.0);
            }
        }
        if s.healing > 0.0 {
            let h = (2.5 * dt).min(s.healing);
            s.healing -= h;
            c.health = (c.health + h).min(HEALTH);
        }
        // his steps, to a hunter with an ear for them
        s.noise_t -= dt;
        if s.noise_t <= 0.0 {
            s.noise_t = 0.5;
            if c.speed_now > 4.0 {
                let loud = FOOTFALL * s.gait().heard;
                s.kit.sounds(loud, 0.6);
                self.hunters_hear(c.x, c.y, loud);
            }
        }
    }

    /// Hands: drawing, firing, reloading, bandaging, picking things up.
    fn spy_hands(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) {
        s.shot_cd = (s.shot_cd - dt).max(0.0);
        // (an aimed shot goes off when the button is let go, so whatever takes his hands or his eyes off the rifle has to
        // give it up, or it would go off afterwards)
        if o.lower || o.bandage || o.tool.map_or(false, |t| t != s.tool) || s.kit.asleep || (s.kit.up.is_some() && !s.kit.aloft()) {
            s.aimed = 0.0;
            s.fan_t = 0.0;
        }
        if let Some(t) = o.tool.filter(|&t| t != s.tool) {
            if t == Tool::Bow && !s.kit.bow {
                s.note("No bow. Make one: 6 sticks and 2 River Reeds.");
                s.cue("ui_error", 0.3);
                return;
            }
            // (what stays in his hand goes on with what it was doing)
            let (gun, scans) = (s.gun(), s.tool.has(Tool::Scanner));
            s.tool = t;
            if s.gun() != gun {
                s.reload_t = 0.0;
            }
            if !(scans && t.has(Tool::Scanner)) {
                s.scan_t = 0.0;
            }
            s.shot_cd = s.shot_cd.max(0.35);
            s.cue(match t { Tool::Scanner | Tool::Both if !scans => "locator_on", Tool::Binoculars => "binoculars", _ => "weapon_switch" }, 0.4);
        }
        if o.bandage && s.bandage_t <= 0.0 {
            if s.bandages == 0 {
                s.note("No bandages left.");
                s.cue("ui_error", 0.3);
            } else if s.bleeding <= 0.0 && c.health > HEALTH - 5.0 && s.kit.burn < 0.05 {
                s.note("Nothing to bandage.");
            } else {
                s.bandage_t = BANDAGE_SECS;
                s.reload_t = 0.0;
                s.cue("bandage", 0.6);
            }
        }
        if s.bandage_t > 0.0 {
            s.bandage_t -= dt;
            if s.bandage_t <= 0.0 {
                s.bandages -= 1;
                s.kit.burn = 0.0;
                s.bleeding = 0.0;
                s.healing = BANDAGE_HEALS;
            }
            return;
        }
        if let Some(g) = s.gun() {
            let gun = &GUNS[g];
            if s.reload_t > 0.0 {
                s.reload_t -= dt;
                if s.reload_t <= 0.0 {
                    let n = (gun.holds - s.loaded[g]).min(s.spare[g]);
                    s.loaded[g] += n;
                    s.spare[g] -= n;
                    if g == 0 {
                        s.cue("revolver_close", 0.5);
                    }
                }
            } else if o.reload || (o.fire && s.loaded[g] == 0 && s.spare[g] > 0) {
                if s.loaded[g] < gun.holds && s.spare[g] > 0 {
                    s.reload_t = gun.reload;
                    s.cue(if g == 0 { "revolver_open" } else { "rifle_reload" }, 0.6);
                } else if s.spare[g] == 0 && s.loaded[g] < gun.holds {
                    s.note(format!("No more {} rounds.", gun.name.to_lowercase()));
                }
            } else if s.fanning {
                // every round, as fast as it will go
                if s.loaded[g] == 0 {
                    s.fanning = false;
                    if s.burst >= DAZING_BURST {
                        self.daze(s, c.x, c.y);
                    }
                } else if s.shot_cd <= 0.0 {
                    s.loaded[g] -= 1;
                    s.shot_cd = FAN_GAP;
                    s.burst += 1;
                    let wide = if self.rng.chance(FAN_TRUE) { 0.0 } else { self.rng.range(FAN_WIDE.0, FAN_WIDE.1) * if self.rng.chance(0.5) { 1.0 } else { -1.0 } };
                    self.spy_fires(s, c, g, wide, CRIT_FANNED);
                }
            } else if g == 0 && o.aim && !o.fire && s.dodge_t <= 0.0 && s.up_t <= 0.0 && !s.swimming && s.loaded[g] > 0 {
                if s.fan_t <= 0.0 {
                    s.cue("revolver_close", 0.4);
                }
                s.fan_t += dt;
                if s.fan_t >= FAN_READY {
                    s.fan_t = 0.0;
                    s.fanning = true;
                    s.burst = 0;
                }
            } else if s.aimed >= STEADY && s.hurt > 0.1 && s.shot_cd <= 0.0 && s.loaded[g] > 0 && (o.fire || (!o.aim && s.dodge_t <= 0.0 && !o.sprint && !s.swimming)) {
                // the aimed shot goes off with either button: pressing the left, or letting the right one go
                s.loaded[g] -= 1;
                s.shot_cd = gun.gap;
                s.aimed = 0.0;
                self.spy_fires(s, c, g, 0.0, 1.0);
            } else if o.fire && s.shot_cd <= 0.0 && s.dodge_t <= 0.0 && s.up_t <= 0.0 && !s.swimming {
                if s.loaded[g] == 0 {
                    s.cue("gun_empty", 0.5);
                    s.clicks += 1;
                    s.shot_cd = 0.3;
                } else {
                    s.loaded[g] -= 1;
                    s.shot_cd = gun.gap;
                    s.aimed = 0.0;
                    s.fan_t = 0.0;
                    self.spy_fires(s, c, g, 0.0, CRIT);
                }
            }
        }
        if s.tool == Tool::Bow && s.aimed >= STEADY && s.hurt > 0.1 && s.kit.arrows > 0 && (o.fire || (!o.aim && s.dodge_t <= 0.0 && !o.sprint && !s.swimming)) {
            // (the bow the same)
            self.loose(s, c, o, 1.0);
        }
        if s.gun() != Some(0) || s.dodge_t > 0.0 || s.swimming || s.fanning || s.reload_t > 0.0 {
            s.fan_t = 0.0;
        } else if !o.aim {
            // (a slip of the finger costs him a little, not all of it)
            s.fan_t = (s.fan_t - dt * FAN_SLIPS).max(0.0);
        }
        if s.gun() != Some(0) {
            s.fanning = false;
        }
        let was = s.aimed;
        let ready = if s.tool == Tool::Bow { s.kit.arrows > 0 && s.kit.bow_cd <= 0.0 } else { s.loaded[1] > 0 };
        s.aimed = if s.aiming && !o.lower && s.hurt > 0.1 && s.shot_cd <= 0.0 && ready { s.aimed + dt } else { 0.0 };
        if was < STEADY && s.aimed >= STEADY {
            s.cue("rifle_ready", 0.9);
        }
    }

    /// Whatever lies loose and he has room for, he picks up as he passes: sticks, flints, River Reeds, arrows, rounds, bandages, batteries.
    fn spy_finds(&mut self, s: &mut Spy) {
        if s.kit.asleep || s.kit.up.is_some() {
            return;
        }
        self.gather(s);
        let Some(k) = s.ammo_at_hand(self) else { return };
        match s.ammo.remove(k).gun {
            CELL => {
                s.kit.spare += 1;
                s.cue("battery_swap", 0.6);
                s.note("A fresh battery: 3 hours of light, when the lamp is dead.");
            }
            WRAP => {
                s.bandages += 1;
                s.cue("ammo_pickup", 0.6);
                s.note(format!("1 bandage ({} of {MOST_BANDAGES})", s.bandages));
            }
            g => s.takes_rounds(g),
        }
    }

    /// What something flying from `c` in direction `a` meets within `range`: how far off, whether that is a wall or a rock, and
    /// which animal.
    fn ray(&self, c: &Creature, a: f32, range: f32) -> (f32, bool, Option<usize>) {
        let (ux, uy) = (a.cos(), a.sin());
        // the first solid thing in the way
        let mut end = range;
        let mut hit_wall = false;
        if self.view_share(c.x, c.y, c.x + ux * end, c.y + uy * end) <= 0.0 {
            let (mut lo, mut hi) = (0.0, end);
            for _ in 0..9 {
                let m = (lo + hi) * 0.5;
                if self.view_share(c.x, c.y, c.x + ux * m, c.y + uy * m) > 0.0 { lo = m } else { hi = m }
            }
            end = lo;
            hit_wall = true;
        }
        if let Some(d) = self.fence_stops(c.x, c.y, a).filter(|&d| d < end) {
            end = d;
            hit_wall = true;
        }
        // (how far along the shot meets a round body, if it does)
        let meets = |x: f32, y: f32, r: f32| {
            let (dx, dy) = (x - c.x, y - c.y);
            let along = dx * ux + dy * uy;
            let off = (dx * uy - dy * ux).abs();
            (along > 0.0 && off < r).then(|| (along - (r * r - off * off).sqrt()).max(0.0))
        };
        for rk in &self.rocks {
            if let Some(d) = meets(rk.x, rk.y, rk.r * 0.9).filter(|&d| d < end) {
                end = d;
                hit_wall = true;
            }
        }
        let mut struck = None;
        for (j, q) in self.creatures.iter().enumerate() {
            if q.id != c.id && q.alive {
                if let Some(d) = meets(q.x, q.y, q.radius() * q.draw_scale() + 1.5).filter(|&d| d < end) {
                    end = d;
                    struck = Some(j);
                }
            }
        }
        (end, hit_wall, struck)
    }

    /// A shot from gun `g`, `wide` radians off where he points it, with this chance of being critical if it hits.
    fn spy_fires(&mut self, s: &mut Spy, c: &Creature, g: usize, wide: f32, crit: f32) {
        let gun = &GUNS[g];
        s.shots += 1;
        let steady = match s.stance {
            Stance::Standing => 1.0,
            Stance::Crouched => 0.65,
            Stance::Prone => 0.4,
        } * if s.aiming { 0.5 } else { 1.0 } * if c.speed_now > 4.0 { 2.4 } else { 1.0 } * if s.sprinting { 2.0 } else { 1.0 } * s.kit.shake();
        let a = s.aim + wide + normal(&mut self.rng, 0.0, gun.spread * steady);
        let (ux, uy) = (a.cos(), a.sin());
        let (mut end, hit_wall, mut struck) = self.ray(c, a, gun.range);
        let trail_cam = self.cam_in_way(c, a, end);
        if let Some((_, d)) = trail_cam {
            (end, struck) = (d, None);
        }
        if let Some(j) = struck.filter(|&j| self.shot_misses(self.creatures[j].id)) {
            (end, struck) = (end + self.creatures[j].radius() * 2.0 + 25.0, None);
        }
        let (hx, hy) = (c.x + ux * end, c.y + uy * end);
        s.tracers.push((c.x + ux * 14.0, c.y + uy * 14.0, hx, hy, 0.0));
        s.cue(gun.fire, 1.0);
        s.cue(if self.indoors(c.x, c.y) { "gun_echo_indoor" } else { "gun_echo_open" }, 0.5);
        match struck {
            Some(j) => {
                let hard = matches!(self.creatures[j].sp, ANKY | STEG | DSUC);
                s.cue_at(if hard { "bullet_hit_armour" } else { "bullet_hit_flesh" }, 0.8, hx, hy, 1800.0);
                let crit = self.rng.chance(crit);
                if crit {
                    s.crit = (hx, hy, 0.0);
                }
                self.shoot(s, c, j, gun.damage * if crit { CRIT_DAMAGE } else { 1.0 }, a, crit, Hit::Bullet);
                self.hunt_shot(j);
            }
            None if trail_cam.is_some() => {
                s.cue_at("bullet_hit_armour", 0.8, hx, hy, 1500.0);
                self.cam_shot(s, trail_cam.unwrap().0, false);
            }
            None => s.cue_at(if hit_wall { "bullet_hit_wall" } else { "bullet_hit_ground" }, 0.5, hx, hy, 1500.0),
        }
        self.near_misses(c, a, end, struck);
        self.hunt_hears(c.x, c.y, gun.draws, killer::Sign::Shot);
        self.gunshot(s, c.x, c.y, gun.scares, gun.draws, struck.map(|j| self.creatures[j].id), true);
    }

    /// Animal `j` falls to his rifle, whatever it was (for tests and pictures).
    pub fn fell(&mut self, s: &mut Spy, c: &Creature, j: usize) {
        for _ in 0..100 {
            if self.creatures[j].alive {
                self.shoot(s, c, j, 1e6, 0.0, false, Hit::Bullet);
            }
        }
    }

    /// One bullet for animal `j`, for pictures and tests.
    pub fn wing(&mut self, s: &mut Spy, c: &Creature, j: usize, dmg: f32) {
        self.shoot(s, c, j, dmg, 0.0, false, Hit::Bullet);
    }

    /// A bullet strikes animal `j` (no animal dodges one), or an arrow or the machete does.
    pub(super) fn shoot(&mut self, s: &mut Spy, c: &Creature, j: usize, dmg: f32, angle: f32, crit: bool, how: Hit) {
        if self.is_killer(self.creatures[j].id) {
            self.killer_shot(s, c, j, dmg, crit, how);
            return;
        }
        if self.is_a_man(self.creatures[j].id) {
            return self.man_shot(s, j, crit, angle, how);
        }
        let mut q = self.creatures[j];
        self.startled(&mut q);
        q.stumble_t = 0.0;
        let bullet = how == Hit::Bullet;
        if q.sp == ANKY && bullet && self.rng.chance(ANKY_BLOCKS) {
            // its armour turns the bullet: no harm done, but it knows it was shot at
            s.note("Its armour turned the bullet.");
            (q.fx, q.fy) = (c.x, c.y);
            self.enrage(&mut q, c);
            self.creatures[j] = q;
            return;
        }
        let had = q.health;
        q.health -= dmg * if q.sp != ANKY { 1.0 } else if bullet { ANKY_BULLETS } else { ANKY_REST };
        let blow = Slain { id: q.id, sp: q.sp, how: how.cause(), x: q.x, y: q.y, d: dist(q.x, q.y, c.x, c.y), t: self.time, lost: (had - q.health.max(0.0)) / q.max_health() };
        q.hurt_t = 0.45;
        self.fx_as(Fx::BloodSpray, q.x, q.y, q.sp, angle, q.radius(), None);
        if q.health <= 0.0 {
            q.alive = false;
            q.cause = how.cause();
            s.kills += 1;
            s.slain.push(blow);
            self.creatures[j] = q;
            return;
        }
        s.struck.push(blow);
        self.hear(heard::HURT, q.x, q.y, q.sp);
        let ev = if crit { self.crit_injury(&mut q, how.by()) } else { injure(&mut self.rng, &mut q, 12.0, dmg, how.by()) };
        if ev == Some("broke a leg") {
            s.cue_at("bone_break", 0.8, q.x, q.y, 1200.0);
        }
        if let Some(ev) = ev {
            let msg = format!("{} {} from a {}", self.name_of(q.id, q.sp), ev, how.cause());
            self.push_log(msg, (230, 170, 120));
        }
        if self.rng.chance(0.8) {
            q.bleed_t = q.bleed_t.max(14.0);
        }
        (q.fx, q.fy) = (c.x, c.y);
        q.heed = Heed::None;
        q.lure = Lure::None;
        if self.shot_from_tree(s, c, &mut q) {
            self.creatures[j] = q;
            return;
        }
        let low = q.health < q.max_health() * TURNS;
        // the bang and the pain together shake its nerve, the more the more timid it is
        // (raptors that have gone for a patrol press on until they are badly hurt: ambush.rs)
        let raids = self.of_a_patrol(&q, s.id) && self.keeps_its_nerve(&q);
        if how == Hit::Bullet && !raids {
            q.panic = (q.panic + PANIC_HIT * 100.0 * dmg / q.max_health() * nerves(&q) + PANIC_BANG).min(100.0);
        }
        let runs = if raids {
            false
        } else if q.is_carn() && how != Hit::Bullet {
            // (arrows and blades only turn what is small, or badly hurt)
            q.health < q.max_health() * if q.def().base_radius <= SCARED_HUNTER { 0.7 } else { 0.25 }
        } else if q.is_carn() {
            (low && q.stat(AGG) < BRAVEST) || q.panic >= BREAKS_OFF
        } else {
            // the great plant-eaters come for whoever hurt them, the bolder the likelier; the rest run
            !armoured(&q) || q.health < q.max_health() * 0.3 || !self.rng.chance(0.4 + 0.06 * q.stat(AGG))
        };
        if runs {
            q.state = State::Fleeing;
            q.flee_t = if q.is_carn() { 16.0 } else { 7.0 };
            q.hunt_rest = 120.0;
            q.target_id = None;
            q.committed_to = None;
            q.irate_at = None;
        } else if q.is_carn() {
            // it knows where that came from
            q.flee_t = 0.0;
            q.hunt_rest = 0.0;
            q.chase_t = 0.0;
            q.siege.left = 0.0;
            q.target_id = Some(s.id);
            q.committed_to = Some(s.id);
            (q.last_seen_x, q.last_seen_y) = (c.x, c.y);
            q.search_t = 14.0 + 1.4 * q.stat(AGG);
            q.state = State::Hunting;
            if let Some(gi) = q.group.filter(|_| pack_raptor(q.sp)).and_then(|g| self.group_idx(g)) {
                self.groups[gi].hunt_target = Some(s.id);
            }
            if low {
                self.fx(Fx::Roar, q.x, q.y, q.sp, (c.y - q.y).atan2(c.x - q.x), q.radius() * 4.0);
            }
        } else {
            self.enrage(&mut q, c);
        }
        self.creatures[j] = q;
    }

    /// A bullet that whistles past shakes an animal's nerve too, and may turn a hunter.
    fn near_misses(&mut self, c: &Creature, a: f32, end: f32, struck: Option<usize>) {
        let (ux, uy) = (a.cos(), a.sin());
        let raids: Vec<u32> = if self.muster.places.is_empty() { Vec::new() } else { self.creatures.iter().filter(|q| self.keeps_its_nerve(q)).map(|q| q.id).collect() };
        for (j, q) in self.creatures.iter_mut().enumerate() {
            if raids.contains(&q.id) {
                continue;
            }
            let (dx, dy) = (q.x - c.x, q.y - c.y);
            let along = dx * ux + dy * uy;
            if q.id == c.id || !q.alive || Some(j) == struck || along < 0.0 || along > end || (dx * uy - dy * ux).abs() > NEAR_MISS + q.radius() {
                continue;
            }
            q.panic = (q.panic + PANIC_BANG).min(100.0);
            if q.is_carn() && q.panic >= BREAKS_OFF && q.flee_t <= 0.0 {
                (q.fx, q.fy) = (c.x, c.y);
                q.state = State::Fleeing;
                q.flee_t = 16.0;
                q.hunt_rest = 120.0;
                q.target_id = None;
                q.committed_to = None;
            }
        }
    }

    /// The roar of a whole burst leaves everything near by standing dazed, giants included.
    fn daze(&mut self, s: &mut Spy, x: f32, y: f32) {
        let mut near = Vec::new();
        self.creature_grid.query(x, y, GUNS[0].range + 60.0, &mut near);
        for &j in &near {
            let q = &self.creatures[j as usize];
            if q.alive && q.id != s.id && !self.is_a_man(q.id) && dist(q.x, q.y, x, y) - q.radius() <= GUNS[0].range && !self.wall_between(x, y, q.x, q.y) {
                s.dazed.push((q.id, if self.is_killer(q.id) { killer::fight::SHAKES_OFF } else { DAZED }));
            }
        }
        s.strikes.clear();
    }

    /// Whether `id` is standing dazed.
    pub fn is_dazed(&self, id: u32) -> bool {
        self.spy.as_ref().map_or(false, |s| s.dazed.iter().any(|d| d.0 == id)) || self.stunned.iter().any(|d| d.0 == id)
    }

    /// The injury a critical hit is sure to leave.
    pub(super) fn crit_injury(&mut self, q: &mut Creature, by: By) -> Option<&'static str> {
        q.bleed_t = q.bleed_t.max(14.0);
        let luck = self.rng.range(0.0, 1.0);
        let [minor, serious, leg] = CRIT_HURTS;
        if luck < minor {
            q.wound_minor = q.wound_minor.max(self.rng.range(40.0, 90.0));
            q.harm.minor = by;
            None
        } else if luck >= minor + serious + leg && q.eyes_lost < 2 {
            q.eyes_lost += 1;
            q.harm.eye = by;
            Some(if q.eyes_lost == 2 { "was blinded" } else { "lost an eye" })
        } else if luck >= minor + serious && q.broken_leg <= 0.0 {
            q.broken_leg = self.rng.range(400.0, 900.0);
            q.harm.leg = by;
            Some("broke a leg")
        } else {
            q.wound_serious = q.wound_serious.max(self.rng.range(150.0, 300.0));
            q.harm.serious = by;
            None
        }
    }

    /// It goes for the spy, to the death.
    pub(super) fn enrage(&mut self, q: &mut Creature, c: &Creature) {
        if let Some(s) = self.spy.as_mut() {
            s.minds.retain(|m| m.id != q.id);
        }
        q.state = State::Vendetta;
        q.irate_at = Some(c.id);
        q.irate = 10.0;
        q.target_id = None;
        q.committed_to = None;
        q.flee_t = 0.0;
        q.chase_t = 0.0;
        (q.tx, q.ty) = (c.x, c.y);
        self.fx(Fx::Roar, q.x, q.y, q.sp, (c.y - q.y).atan2(c.x - q.x), q.radius() * 3.5);
    }

    /// Everything in earshot of a shot at (x, y) makes up its mind: small animals bolt, great plant-eaters close by are
    /// enraged, and the bigger hunters come to see. (`his`: he fired it. A hunter killer's shots and grenades are none of his noise,
    /// and nothing blames him for them.)
    fn gunshot(&mut self, s: &mut Spy, x: f32, y: f32, scares: f32, draws: f32, struck: Option<u32>, his: bool) {
        if his {
            s.used_to.clear();
            s.kit.sounds(draws, 1.2);
        }
        let me = Creature { x, y, ..self.creatures[self.index[&s.id]] };
        let mut told: Vec<u32> = Vec::new();
        for j in 0..self.creatures.len() {
            let mut q = self.creatures[j];
            if !q.alive || q.id == s.id || Some(q.id) == struck || self.is_killer(q.id) || self.is_a_man(q.id) {
                continue;
            }
            let d = dist(q.x, q.y, x, y);
            if d > draws {
                continue;
            }
            let ear = self.muffled(x, y, q.x, q.y).max(0.5) * if q.state == State::Sleeping { 0.6 } else { 1.0 };
            let size = q.def().base_radius;
            // (nor does a raptor let the shots of a patrol it has gone for put it off: ambush.rs)
            let busy = matches!(q.state, State::Vendetta | State::Duelling) || self.keeps_its_nerve(&q);
            if if q.is_carn() { size <= SCARED_HUNTER } else { size <= SCARED_PREY } {
                if d > scares * ear || busy {
                    continue;
                }
                self.startled(&mut q);
                (q.fx, q.fy) = (x, y);
                q.flee_t = 5.0 + 4.0 * (1.0 - d / scares);
                q.state = State::Fleeing;
                q.wander_t = 0.0;
                q.target_id = None;
                q.committed_to = None;
                (q.tx, q.ty) = self.flee_point(&q);
                if let Some(g) = q.group.filter(|g| !told.contains(g)) {
                    told.push(g);
                    self.alerts.push((g, x, y, None));
                }
            } else if q.is_carn() {
                // (the river giant keeps to its river)
                if d > draws * ear || busy || q.sp == DSUC || q.growth() < 0.6 || q.flee_t > 0.0 || q.committed_to.is_some() || q.target_id == Some(s.id) || !self.rng.chance(0.8) {
                    continue;
                }
                self.startled(&mut q);
                q.target_id = None;
                q.hunt_rest = 0.0;
                q.lure = Lure::None;
                q.heed = Heed::Meal;
                q.heed_id = 0;
                q.heed_at = self.near_point_land(x, y, 60.0);
                q.heed_t = 15.0 + d / (q.def().max_speed * q.speed_mult() * 0.4).max(5.0);
                if let Some(gi) = q.group.and_then(|g| self.group_idx(g)) {
                    (self.groups[gi].tx, self.groups[gi].ty) = (x, y);
                    self.groups[gi].state = GroupState::Migrating;
                    self.groups[gi].timer = 0.0;
                }
            } else {
                if !his || d > ANGERS * ear || busy || q.growth() < 0.7 || self.view_of(&q, &me) <= 0.0 || !self.rng.chance(0.1 * q.stat(AGG)) {
                    continue;
                }
                self.startled(&mut q);
                self.enrage(&mut q, &me);
            }
            self.creatures[j] = q;
        }
    }

    /// Hungry hunters with nothing better to do go and see what is walking about.
    fn hunters_hear(&mut self, x: f32, y: f32, reach: f32) {
        self.hunters_check(x, y, reach, 0.3, 70.0, false);
    }

    /// Whether a hunter is hungrier than `hungry` and has nothing better to do.
    fn looks_for_food(&self, q: &Creature, hungry: f32) -> bool {
        q.alive && q.is_carn() && q.hunger < hungry && q.target_id.is_none() && q.committed_to.is_none() && q.flee_t <= 0.0 && q.heed == Heed::None && !self.mending(q) && !self.is_killer(q.id)
            && !matches!(q.state, State::Sleeping | State::Feeding | State::Vendetta | State::Duelling | State::Courting)
    }

    /// The same, with this chance each, if hungrier than `hungry`; or only those bigger than a Deinonychus.
    fn hunters_check(&mut self, x: f32, y: f32, reach: f32, chance: f32, hungry: f32, big: bool) {
        self.hunt_hears(x, y, reach, if big { killer::Sign::Fire } else { killer::Sign::Noise });
        let mut near = Vec::new();
        self.creature_grid.query(x, y, reach * 1.4, &mut near);
        for &j in &near {
            let q = self.creatures[j as usize];
            if !self.looks_for_food(&q, hungry) || big && q.def().base_radius <= SPECIES[DEINO].base_radius || q.sp == DSUC {
                continue;
            }
            if dist(q.x, q.y, x, y) > reach * (0.7 + 0.06 * q.stat(ALE)) * self.muffled(x, y, q.x, q.y) || !self.rng.chance(chance) {
                continue;
            }
            let q = &mut self.creatures[j as usize];
            q.heed = Heed::Meal;
            q.heed_id = 0;
            q.heed_at = (x, y);
            q.heed_t = 15.0;
            q.hunt_rest = 0.0;
        }
    }

    /// The scanner: pings, room scans, the shard, and the radio.
    fn spy_scanner(&mut self, s: &mut Spy, c: &Creature, o: &mut Orders, dt: f32) {
        let here = self.nav.as_ref().and_then(|n| n.room_at(c.x, c.y));
        if s.tool.has(Tool::Scanner) && !s.shard.taken && !s.shard.found {
            let d = dist(c.x, c.y, s.shard.x, s.shard.y);
            s.ping_t -= dt;
            if d < PING_RANGE && s.ping_t <= 0.0 {
                let near = 1.0 - (d / PING_RANGE).sqrt();
                s.ping_t = 0.22 + 2.4 * (1.0 - near).powf(1.5);
                s.pinged = 0.0;
                s.cue("locator_ping", 0.12 + 0.6 * near);
            }
        }
        s.early_t -= dt;
        if s.scan_t > 0.0 {
            s.scan_t -= dt;
            if s.scan_t <= 0.0 {
                if let Some(at) = here {
                    if at == s.shard.room {
                        s.shard.found = true;
                        s.cue("scan_found", 0.7);
                        s.note("There it is. Pick it up (E).");
                    } else {
                        s.scanned.push(at);
                        s.cue("scan_empty", 0.5);
                        let same = at.0 == s.shard.room.0;
                        s.note(if same { "Not in this room. The signal is very close." } else { "Nothing in this room." });
                    }
                }
            }
        } else if s.tool.has(Tool::Scanner) && (o.scan || (o.fire && s.tool == Tool::Scanner)) && s.shot_cd <= 0.0 {
            s.shot_cd = 0.4;
            if s.shard.taken {
                self.spy_radio(s);
            } else if s.shard.found {
                s.note("The shard is in this room. Pick it up (E).");
            } else if here.is_none() {
                // (the radio is only for when he has them all)
                if !s.secured.is_empty() && s.early_t <= 0.0 {
                    s.early_t = 20.0;
                    s.cue("radio_too_early", 0.7);
                } else {
                    s.cue("ui_error", 0.3);
                }
                s.note(if s.secured.is_empty() { "Scan from inside a room.".into() } else { format!("Too early to radio: {} of {SHARDS} shards. To scan, be inside a room.", s.secured.len()) });
            } else if here.map_or(false, |r| s.scanned.contains(&r)) {
                s.note("Already scanned this room.");
            } else {
                s.scan_t = SCAN_SECS;
                s.cue("scan_room", 0.6);
            }
        }
        if o.interact && s.shard.found && !s.shard.taken && dist(c.x, c.y, s.shard.x, s.shard.y) < REACH {
            o.interact = false;
            let n = s.secured.len();
            s.cue("shard_pickup", 0.8);
            s.cue(RECORDINGS[n.min(SHARDS - 1)], 0.8);
            s.secured.push(s.shard.room.0);
            self.hunt_shard(c.x, c.y);
            let next = if n + 1 < SHARDS { self.next_shard(&s.secured, indoors::shoulder(c) + 1.0, Some((c.x, c.y))) } else { None };
            match next {
                Some(next) => {
                    // (what he knew of the last one is no help with this one)
                    s.shard = next;
                    s.scanned.clear();
                    s.ping_t = 3.0;
                    s.kit.fixes.iter_mut().for_each(|f| f.bearing = None);
                    s.note(format!("Shard {} of {SHARDS} secured. The scanner has picked up the next one.", n + 1));
                }
                None => {
                    s.shard.taken = true;
                    s.note("That is all of them. Radio for extraction: scanner in hand, then left click.");
                }
            }
        }
    }

    /// Whether these orders would call for the lift. (The screen asks him first if he means it.)
    pub fn would_radio(&self, o: &Orders) -> bool {
        self.spy.as_ref().map_or(false, |s| s.end.is_none() && !s.kit.asleep && s.shard.taken && s.boat.is_none() && s.scan_t <= 0.0 && s.shot_cd <= 0.0 && s.tool.has(Tool::Scanner) && (o.scan || (o.fire && s.tool == Tool::Scanner)))
    }

    fn spy_radio(&mut self, s: &mut Spy) {
        if let Some(b) = s.boat {
            s.note(format!("The {} is already on its way to the {}, map square {}.", b.name(), b.place(), self.pickup_square(s, b.air)));
            return;
        }
        let comes = if s.missed == 0 { (self.time + BOAT_COMES).max(s.landed + FIRST_LIFT) } else { self.time + BOAT_COMES_AGAIN };
        let b = Boat { air: s.by_air, comes, leaves: comes + BOAT_STAYS, told: 0 };
        s.boat = Some(b);
        s.cue("radio_call", 0.6);
        s.cue(if b.air { "radio_confirm_hill" } else { "radio_confirm_dock" }, 0.7);
        s.note(format!("Extraction confirmed: {} to the {}, map square {}.", b.name(), b.place(), self.pickup_square(s, b.air)));
    }

    /// Where he boards, and where the boat lies.
    pub fn berth(&self) -> Option<((f32, f32), (f32, f32), f32)> {
        let p = self.nav.as_ref()?.ruins.piers.first()?;
        let (x, y) = ((p.x0 + p.x1) * 0.5, p.len + p.depth);
        Some((p.to_world(x, y - 16.0), p.to_world(x, y + 34.0), p.angle))
    }

    /// Where he must stand to be fetched.
    pub fn pickup_at(&self, s: &Spy, air: bool) -> Option<(f32, f32)> {
        if air { Some(s.hilltop) } else { self.berth().map(|b| b.0) }
    }

    pub fn pickup_square(&self, s: &Spy, air: bool) -> String {
        self.pickup_at(s, air).map_or("?".into(), |p| square(p.0, p.1))
    }

    pub fn dock_square(&self) -> String {
        self.berth().map_or("?".into(), |b| square(b.0 .0, b.0 .1))
    }

    /// A very high place with room to land a helicopter: one of the highest, that can be stood on, not at the shard's door.
    fn pick_hilltop(&mut self, sx: f32, sy: f32) -> Option<(f32, f32)> {
        let nav = self.nav.clone()?;
        let mut tops: Vec<(f32, f32, f32)> = Vec::new();
        for j in 1..(WORLD_H / 150.0) as i32 {
            for i in 1..(WORLD_W / 150.0) as i32 {
                let (x, y) = (i as f32 * 150.0, j as f32 * 150.0);
                let level = |r: f32| (0..8).all(|k| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    self.terrain.is_land(x + a.cos() * r, y + a.sin() * r)
                });
                if self.terrain.is_land(x, y) && self.terrain.water_at(x, y) == Water::None && level(60.0) && level(140.0) && nav.far_from_all(x, y) && dist(x, y, sx, sy) > 1500.0 && !self.rock_grid.any(x, y, 120.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 60.0) {
                    tops.push((self.terrain.height_at(x, y), x, y));
                }
            }
        }
        tops.sort_by(|a, b| b.0.total_cmp(&a.0));
        // (the best few that are not the same hill)
        let mut best: Vec<(f32, f32)> = Vec::new();
        for &(_, x, y) in tops.iter().take(80) {
            if best.len() < 3 && best.iter().all(|b| dist(b.0, b.1, x, y) > 900.0) {
                best.push((x, y));
            }
        }
        if best.is_empty() { None } else { Some(best[self.rng.below(best.len())]) }
    }

    fn spy_boat(&mut self, s: &mut Spy, c: &Creature, o: &mut Orders) {
        let (Some(mut b), Some((_, lies, _))) = (s.boat, self.berth()) else { return };
        let Some(step) = self.pickup_at(s, b.air) else { return };
        let lies = if b.air { step } else { lies };
        let now = self.time;
        if now >= b.comes && b.told == 0 {
            b.told = 1;
            if s.kit.asleep {
                s.kit.asleep = false;
                s.cue("sleep_wake", 0.6);
            }
            if s.kit.bag.is_none() {
                s.cue("radio_arrived", 0.7);
            }
            if !b.air {
                s.cue_at("boat_horn", 1.0, lies.0, lies.1, 9000.0);
            }
            s.note(format!("The {} is at the {}.", b.name(), b.place()));
        }
        if now >= b.leaves - 60.0 && b.told == 1 {
            b.told = 2;
            s.cue("pickup_warning", 0.6);
            if s.kit.bag.is_none() {
                s.cue("radio_leaving", 0.7);
            }
            s.note(format!("The {} leaves in one minute.", b.name()));
        }
        s.boat = Some(b);
        if now >= b.leaves {
            s.boat = None;
            s.missed += 1;
            s.cue_at(if b.air { "heli_leave" } else { "boat_leave" }, 0.9, lies.0, lies.1, 6000.0);
            if let Some(p) = s.plot_mut() {
                p.misses(now);
                return;
            }
            s.cue("radio_missed", 0.7);
            s.note(format!("The {} has left. Radio for another.", b.name()));
            // (the next may come to the other place)
            s.by_air = s.hilltop != (0.0, 0.0) && self.rng.chance(0.5);
        } else if o.interact && now >= b.comes && dist(c.x, c.y, step.0, step.1) < 60.0 {
            o.interact = false;
            s.end = Some(End::Extracted);
            s.fate = match s.tale() {
                Some(t) => format!("Off the island by boat with {} glowing eggs", t.taken.len()),
                None => format!("Extracted by {}", b.name()),
            };
        }
    }

    /// What `interact` would do where he stands.
    pub fn spy_prompt(&self) -> Option<String> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none())?;
        if s.shard.found && !s.shard.taken && dist(s.x, s.y, s.shard.x, s.shard.y) < REACH {
            return Some("[E] Pick up the data shard".into());
        }
        if let Some((b, step)) = s.boat.and_then(|b| Some((b, self.pickup_at(s, b.air)?))) {
            if self.time >= b.comes && dist(s.x, s.y, step.0, step.1) < 60.0 {
                return Some(format!("[E] Board the {}", b.name()));
            }
        }
        if let Some(p) = self.tale_prompt(s) {
            return Some(p);
        }
        let said = self.place_prompt(s);
        let Some(k) = self.blood_at(s) else { return said };
        // (a tap of F is for the blood, whatever else it would do here; F held still sets the brush alight)
        let rest: Vec<&str> = said.iter().flat_map(|p| p.split("   ")).map(str::trim).filter(|p| !p.is_empty() && !p.starts_with("[F]")).collect();
        let blood = format!("[F] Take a {} blood sample", SPECIES[k.sp].name);
        let (e, others): (Vec<&str>, Vec<&str>) = rest.into_iter().partition(|p| p.contains("[E]"));
        Some(e.into_iter().chain([blood.as_str()]).chain(others).collect::<Vec<_>>().join("    "))
    }

    /// What E and F would do at a door, a window, or with whatever else is at hand.
    fn place_prompt(&self, s: &Spy) -> Option<String> {
        match self.door_prompt(s).or_else(|| self.window_prompt(s)) {
            // (at a door or window too he can put out a fire in reach)
            Some(p) if self.can_douse(s, s.x, s.y) => Some(match p.contains("[F]") {
                false => format!("{p}    {}", kit::DOUSES),
                true if s.kit.air.here > smoke::HAZE => kit::DOUSES.into(),
                true => p,
            }),
            Some(p) => Some(p),
            None => self.kit_prompt(s),
        }
    }

    /// What E would act on now, in the order of `spy_prompt`: the things, each with how wide it is, and what to call them.
    pub fn spy_focus(&self) -> Option<(Vec<(f32, f32, f32)>, &'static str)> {
        let s = self.spy.as_ref().filter(|s| s.end.is_none())?;
        if s.shard.found && !s.shard.taken && dist(s.x, s.y, s.shard.x, s.shard.y) < REACH {
            return Some((vec![(s.shard.x, s.shard.y, 13.0)], "Data shard"));
        }
        if let Some((b, step)) = s.boat.and_then(|b| Some((b, self.pickup_at(s, b.air)?))) {
            if self.time >= b.comes && dist(s.x, s.y, step.0, step.1) < 60.0 {
                return Some((vec![(step.0, step.1, 24.0)], "Board"));
            }
        }
        if let Some(f) = self.tale_focus(s) {
            return Some(f);
        }
        if self.door_prompt(s).is_some() {
            let (b, k) = self.door_faced(s, s.x, s.y)?;
            let h = &self.nav.as_ref()?.ruins.buildings[b];
            let (x, y) = h.to_world(h.openings[k].x, h.openings[k].y);
            return Some((vec![(x, y, h.openings[k].width * 0.5 + 4.0)], if h.openings[k].breach { "Doorway" } else { "Door" }));
        }
        if let Some((b, k)) = self.window_at_hand(s, s.x, s.y) {
            let (x, y) = self.window_place(b, k)?;
            return Some((vec![(x, y, self.nav.as_ref()?.windows[b][k].width * 0.5 + 3.0)], "Window"));
        }
        self.kit_focus(s)
    }

    /// Awake in a room, he may be noticed through its windows by a hunter outside that would eat him: the nearer it is and the
    /// more he shows, the sooner. Below the sill he is out of its sight, and crouched he hardly shows above it. It then comes for
    /// him, door or no door.
    fn seen_through_windows(&mut self, dt: f32) {
        if !self.rng.chance(NOTICES * dt) {
            return;
        }
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none() && !s.kit.asleep && s.stance != Stance::Prone && self.indoors(s.x, s.y)) else { return };
        let Some(me) = self.get(s.id).copied() else { return };
        let shows = if s.stance == Stance::Crouched { 0.3 } else { 1.0 };
        let mut near = Vec::new();
        self.creature_grid.query(me.x, me.y, WINDOW_FAR, &mut near);
        for &j in &near {
            let q = self.creatures[j as usize];
            let open = q.alive && q.is_carn() && q.sp != DSUC && q.def().base_radius >= SPECIES[DEINO].base_radius && (indoors::TOO_HUNGRY..75.0).contains(&q.hunger) && q.target_id.is_none() && q.committed_to.is_none() && q.flee_t <= 0.0 && !self.mending(&q);
            if !open || matches!(q.state, State::Sleeping | State::Feeding | State::Vendetta | State::Duelling | State::Courting) {
                continue;
            }
            let share = self.view_of(&q, &me);
            let d = dist(q.x, q.y, me.x, me.y);
            // (looking in from the light: a lamp in the room shows him from further off)
            let far = (q.vision() * self.vision_mult() * self.spy.as_ref().unwrap().kit.shows()).min(WINDOW_FAR);
            if share <= 0.0 || share >= 1.0 || d > far || !self.rng.chance((1.0 - 0.7 * d / far) * shows * (0.5 + 0.1 * q.stat(ALE)).min(1.3)) {
                continue;
            }
            let q = &mut self.creatures[j as usize];
            (q.target_id, q.committed_to, q.state) = (Some(me.id), Some(me.id), State::Hunting);
            (q.last_seen_x, q.last_seen_y, q.search_t, q.hunt_rest) = (me.x, me.y, 15.0, 0.0);
            q.heed = Heed::None;
            self.spy.as_mut().unwrap().note("Something outside has seen you through the window!");
            return;
        }
    }

    /// A grown T. rex roars as it goes for him: when it charges, not while it creeps, and again and again until it lets him be. (Only a sound: the island
    /// does not hear it.)
    pub(super) fn rex_roars(&mut self) {
        let Some(s) = self.spy.as_mut().filter(|s| s.end.is_none()) else { return };
        let (now, me) = (self.time, s.id);
        s.roared.retain(|r| now - r.1 < ROARS_AGAIN);
        for q in self.creatures.iter().filter(|q| q.sp == TREX && q.alive && q.growth() > 0.8 && q.state == State::Hunting && q.target_id == Some(me)) {
            if !s.roared.iter().any(|r| r.0 == q.id) {
                s.roared.push((q.id, now));
                s.cue_at("trex_roar", 1.0, q.x, q.y, ROAR_REACH);
            }
        }
    }

    /// How far off a middling hunter would see a man walking in the open, at this hour and in this weather.
    pub fn plain_to_see(&self) -> f32 {
        let night = sleep::night_depth(self.time_of_day());
        let eyes = (0..SPECIES.len()).filter(|&k| SPECIES[k].diet == Diet::Carn && k != DSUC).map(|k| SPECIES[k].vision * (1.0 - (1.0 - sleep::night_eyes(k)) * night));
        let (n, sum) = eyes.fold((0.0, 0.0), |a, v| (a.0 + 1.0, a.1 + v));
        sum / n * self.vision_mult()
    }

    /// The meter of how plain he is to see: the rules of `can_see`, for a middling hunter (Alertness 5) on level ground, from
    /// the side he shows most; or for a hunter killer, while there are any on the island, if that is further. It never tells whether
    /// anything is looking.
    pub fn meter_sight(&mut self) {
        let Some(s) = &self.spy else { return };
        let (x, y) = (s.x, s.y);
        let theirs = if self.killer_ids.iter().any(|i| self.get(*i).map_or(false, |c| c.alive)) { self.killer_sight(sleep::night_depth(self.time_of_day()), false) * s.seen() * self.kept_from_killers(s) } else { 0.0 };
        let far = (self.plain_to_see() * s.seen_still()).max(theirs) * if self.in_cover(x, y) { 0.5 } else { 1.0 };
        // (from close to, out in the open, it finds him anyway)
        let far = far.max(CLOSE);
        let shown = if !self.indoors(x, y) && s.kit.clouds.is_empty() {
            far
        } else {
            // (walls, windows, doors and smoke: the furthest of the places round him that has him in view)
            let seen_from = |a: f32, d: f32| {
                let (qx, qy) = (x + a.cos() * d, y + a.sin() * d);
                self.view_share(qx, qy, x, y) * far >= d && !self.smoke_between(qx, qy, x, y)
            };
            (1..=12).rev().map(|k| far * k as f32 / 12.0).find(|&d| (0..32).any(|k| seen_from(k as f32 * std::f32::consts::TAU / 32.0, d))).unwrap_or(0.0)
        };
        self.spy.as_mut().unwrap().kit.shown = shown;
    }

    /// What he notices: hunters after him in sight, things moving behind him, herds growing used to him.
    fn spy_senses(&mut self, dt: f32) {
        let Some(s) = self.spy.as_mut() else { return };
        s.look_t -= dt;
        if s.look_t > 0.0 {
            return;
        }
        let gone = 0.1 - s.look_t;
        s.look_t = 0.1;
        self.meter_sight();
        self.rex_roars();
        let s = self.spy.as_ref().unwrap();
        let (mut sensed, mut aware, mut met, mut seen) = (Vec::new(), false, Vec::new(), Vec::new());
        let mut near = Vec::new();
        let reach = SIGHT.max(self.spy_sight() * LOOKS.out);
        self.creature_grid.query(s.x, s.y, reach, &mut near);
        let keen = if s.sprinting { 0.4 } else if s.stance != Stance::Standing || !s.moving { 1.3 } else { 1.0 } * if s.kit.asleep { 0.0 } else { 1.0 };
        for &j in &near {
            let q = &self.creatures[j as usize];
            if !q.alive || q.id == s.id {
                continue;
            }
            let d = dist(s.x, s.y, q.x, q.y);
            // (one that makes as if it had gone is after him, but he can't know it)
            let after = (q.target_id == Some(s.id) && !self.feigns(q.id)) || (q.state == State::Vendetta && q.irate_at == Some(s.id));
            if self.lies_hidden(q) || self.creeps_unseen(q) {
                continue;
            }
            if d < reach + 40.0 && !s.kit.asleep && self.spy_sees(q.x, q.y, q.radius() * q.draw_scale()) {
                seen.push(q.id);
                aware |= after;
                continue;
            }
            if d < 260.0 && !q.is_carn() {
                met.extend(q.group);
            }
            // a stalker gives itself away only from close to, and barely; one lying still not at all
            let creeping = matches!(q.state, State::Sneaking | State::Stalking);
            let far = (SENSED + q.radius() * 2.0) * keen * if creeping { 0.34 } else { 1.0 };
            if q.speed_now < 3.0 || d > far || s.recalls(q.id, self.time) || self.wall_between(s.x, s.y, q.x, q.y) {
                continue;
            }
            let k = (1.0 - d / far) * (0.5 + q.radius() / 30.0).min(1.2) * if creeping { 0.35 } else { 1.0 };
            sensed.push(((q.y - s.y).atan2(q.x - s.x), k.clamp(0.05, 1.0)));
        }
        let s = self.spy.as_mut().unwrap();
        (s.sensed, s.aware) = (sensed, aware);
        let now = self.time;
        s.spotted.retain(|q| now - q.1 < RECALLS && !seen.contains(&q.0));
        s.spotted.extend(seen.into_iter().map(|id| (id, now)));
        for g in met {
            if s.used_to.len() < 400 {
                *s.used_to.entry(g).or_insert(0.0) += gone / 3.0;
            }
        }
    }

    /// After the island's step: tidies up after it, and sees whether he is still alive. (His stand-in's squeals are not his.)
    pub fn after_spy_step(&mut self) {
        let Some(s) = self.spy.as_ref() else { return };
        let (x, y) = (s.x, s.y);
        let his = |sp: usize, ex: f32, ey: f32| sp == DRYO && dist(ex, ey, x, y) < 3.0;
        self.sound_events.retain(|e| !(e.0 < heard::VOICES && his(e.3, e.1, e.2)));
        self.effects.retain(|e| !(matches!(e.kind, Fx::Alarm | Fx::Takedown) && his(e.sp, e.x, e.y)));
    }

    /// Takes the spy off the island if he has just died: he is no animal's death to count.
    /// The flames cost him this share of his health.
    pub(super) fn singe_spy(&mut self, share: f32) {
        let now = self.time;
        let Some(s) = self.spy.as_mut() else { return };
        // (a burn, not a wound that bleeds; it stops whatever he was doing about his others)
        s.health -= HEALTH * share;
        (s.hurt, s.healing, s.bandage_t) = (0.0, 0.0, 0.0);
        s.kit.burn = (s.kit.burn + share * 1.6).min(1.0);
        s.kit.alarm |= s.kit.asleep;
        if now - s.kit.singed > 1.5 {
            s.kit.singed = now;
            s.cue("spy_hurt", 0.8);
            s.note("You are burning! Get out of the flames, then bandage the burn.");
        }
    }

    pub(super) fn bury_spy(&mut self) {
        let Some(s) = self.spy.as_mut().filter(|s| s.end.is_none()) else { return };
        let Some(&i) = self.index.get(&s.id) else { return };
        if self.creatures[i].alive {
            return;
        }
        s.end = Some(End::Dead);
        s.health = 0.0;
        s.hurt = 0.0;
        let shot = self.squad.is_some() && self.creatures[i].cause == Hit::Bullet.cause();
        s.fate = if shot { "Shot by a commando".into() } else if s.by.is_empty() { if self.time - s.kit.singed < 3.0 { "Burnt to death" } else if s.kit.air.here >= smoke::CHOKES { "Suffocated by smoke" } else if s.bleeding > 0.0 { "Bled to death" } else if s.kit.wet < kit::PARCHED_AT { "Died of thirst" } else { "Died of hunger" }.into() } else { format!("Killed by a {}", s.by) };
        s.cue("spy_death", 0.9);
        let id = s.id;
        self.creatures.retain(|c| c.id != id);
        self.rebuild_index();
    }
}
