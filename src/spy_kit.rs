// What the spy carries, finds, makes and lives on: twigs, stones and River Reeds (`herbs` in the code), the bow, the machete, smoke, fires,
// food, water and sleep, the headlamp and its crank, the scent he leaves, treetops, and finding himself by the stars.
//
// The numbers at the top are starting values, there to be changed. Those marked * are Dr. Lim's own.

use super::*;

const HOUR: f32 = DAY_SECONDS / 24.0;
/// The most of each he can carry.*
pub const MOST_TWIGS: u32 = 12;
pub const MOST_STONES: u32 = 8;
pub const MOST_HERBS: u32 = 9;
pub const MOST_ARROWS: u32 = 10;
pub const MOST_FOOD: u32 = 5;
/// Meals in his pack as he lands*. (3 until 26 Dec 2026: in Jon's recordings he never had fewer than 2 left.)
const LANDS_WITH: u32 = 2;
pub const FLASK: u32 = 4;
pub const MOST_BATTERIES: u32 = 2;
/// What lies about the island for him to find.
const TWIGS: usize = 2600;
/// How fast old twigs rot and new ones fall: lower is faster. (Many tries come to nothing, so a place is really renewed in about half a day.)
const TWIGS_LAST: f32 = 500.0;
const STONES: usize = 1300;
/// How many buildings in a hundred have a stone or two of rubble lying by them.
const RUBBLE: f32 = 0.12;
/// Only a tree this big can be climbed: every jungle tree, about two in three on the plains, no palm or bush.
pub const CLIMBABLE: f32 = 24.0;
const HERBS: usize = 1000;
/// Taking a nest apart: how long, what it gives (food and twigs*), and from how far its mother sees it.
const NEST_SECS: f32 = 5.0;
const NEST_FOOD: u32 = 1;
const NEST_TWIGS: u32 = 3;
const NEST_WATCHED: f32 = 400.0;
/// Butchering, how often the machete is heard.
const CUT_EVERY: f32 = 0.75;
/// The bow: how far, how hard, how long to draw, and how far off an arrow's landing is heard. On anything bigger than small
/// game it only stings.
pub const BOW_RANGE: f32 = 300.0;
const ARROW_HURTS: f32 = 30.0;
const ARROW_STINGS: f32 = 0.3;
/// A critical arrow does so many times the damage*.
const ARROW_CRIT: f32 = 2.0;
pub const BOW_GAP: f32 = 1.1;
const SMALL_GAME: f32 = 10.0;
const ARROW_KEPT: f32 = 0.6;
/// The machete.
pub const BLADE_REACH: f32 = 28.0;
const BLADE_HURTS: f32 = 40.0;
const BLADE_GAP: f32 = 0.7;
/// The same swimming, when every swing is slower.
const BLADE_GAP_WET: f32 = 1.0;
/// It breaks off a bite from an animal no bigger than this, the biggest a Utahraptor grows*, which can't bite again for so many seconds.
pub const JOLTS: f32 = 13.0;
const JOLTED: f32 = 0.92;
/// An arrow that lands: how far it startles prey, and how far hunters hear it.
const ARROW_STARTLES: f32 = 70.0;
const ARROW_HEARD: f32 = 220.0;
/// Smoke: how wide, how long it hangs, how long it stuns*, and how far downwind his scent gives him away all the same.
pub const SMOKE_R: f32 = 80.0;
/// How near a giant after him is when the screen reminds him of it.
pub const SMOKE_THINKS: f32 = 320.0;
pub const SMOKE_SECS: f32 = 14.0;
const SMOKE_STUNS: f32 = 2.0;
/// A dodge lets one off where he stands, and then not again for so long.*
pub const SMOKE_AGAIN: f32 = 4.0 * HOUR;
const SCENT_THROUGH_SMOKE: f32 = 260.0;
/// Fires: how long one lasts*, what a twig adds, how near he must be to cook, how long that takes, how far a fire keeps the
/// smaller plant- and egg-eaters off, and how far it draws the bigger hunters by day and by night.
pub const FIRE_LASTS: f32 = 6.0 * HOUR;
const TWIG_ADDS: f32 = 2.0 * HOUR;
pub const FIRE_NEAR: f32 = 55.0;
/// A fire is at least this far from any wall.
const FIRE_CLEAR: f32 = 16.0;
pub const DOUSES: &str = "[F] Put the fire out";
const DOUSES_OR_LIGHTS: &str = "[F] Put the fire out    Hold [F] Set the brush alight";
/// Well rested: so long at rest by a fire, as near as this, lifts his pace and his stamina this much for so long after he leaves.
pub const SNUG_AFTER: f32 = 3.0 * HOUR;
pub const SNUG_LASTS: f32 = 3.0 * HOUR;
const SNUG_NEAR: f32 = 120.0;
pub const FRESH_LEGS: f32 = 1.1;
pub const FRESH_WIND: f32 = 1.25;
/// What a burn as bad as can be costs him: this share of his speed, and this much more thirst. Left alone it takes this long to heal; a
/// bandage of River Reeds sees to it at once.
const BURNT_SLOWS: f32 = 0.35;
const BURNT_PARCHES: f32 = 1.0;
const BURNT_HEALS: f32 = DAY_SECONDS;
pub const COOK_SECS: f32 = 10.0;
pub const FIRE_KEEPS_OFF: f32 = 190.0;
const FIRE_DRAWS: [f32; 2] = [350.0, 900.0];
/// Food and water, 1 being full, which is how he lands. A full one of either lasts half a day*; a meal fills him, a drink half.
const LASTS: f32 = 0.5;
const DRINK_GIVES: f32 = 0.5;
/// Taking it easy, hunger, thirst and tiredness come on slower*: at a share of the usual pace standing still (or asleep), and
/// crouched or crawling.
const AT_REST: f32 = 0.6;
const AT_EASE: f32 = 0.8;
/// How far below nothing he can go before it eats into his health, and how fast that is.
const STARVES_AT: f32 = -1.5;
pub const PARCHED_AT: f32 = -1.0;
const WASTES: f32 = 0.12;
/// What nothing left to eat, or to drink, costs his health an hour from the moment the gauge is empty.
const EMPTY_COSTS: [f32; 2] = [3.0, 5.0];
/// How bad being out of food, water or sleep is at once, as a share of how bad it gets.
const AT_ONCE: f32 = 0.35;
/// Dirty water: how often it makes him ill, and for how long.
const DIRTY_ILL: f32 = 0.5;
const ILL_SECS: f32 = 150.0;
/// Hours of sleep he needs a day*, which is also how many an empty gauge takes to fill*; and how many he owes when it is at its worst.
pub const SLEEP_NEED: f32 = 7.0;
pub const OWES: f32 = 7.0;
const WORN_OUT: f32 = 13.0;
/// Worn out, his eyes fall shut this often, and for so long at first and at the worst.
const NOD_EVERY: f32 = 45.0;
const NODS: (f32, f32) = (1.2, 2.8);
/// How much faster time goes while he sleeps.
pub const SLEEP_SPEED: usize = 12;
/// How long a full headlamp lasts, how long he winds its crank for an hour of light, and how much light is left when it starts to
/// fade and flicker (a share of a full one: the last half hour).
pub const LAMP_HOURS: f32 = 3.0;
const LAMP_LASTS: f32 = LAMP_HOURS * HOUR;
const WIND_SECS: f32 = 10.0;
pub const FADES: f32 = 0.5 / LAMP_HOURS;
/// How far off hunters hear the crank in the open, how often one may, and what is left of it outside a room with no way open.
/// (Any wall halves it: `muffled`.)
const CRANK_LOUD: f32 = 400.0;
const CRANK_EVERY: f32 = 1.5;
const SHUT_IN: f32 = 0.5;
/// How much further off animals see him with the lamp on in the dark, and up a tree.
const LAMP_SHOWS: f32 = 1.1;
const ALOFT_SHOWS: f32 = 0.45;
/// Climbing up or down.
const CLIMB_SECS: f32 = 4.0;
/// What getting to the top of a tree takes out of him, in food and in water*: a seventh of a meal and half a drink. Coming down
/// is free.
const CLIMB_COSTS: (f32, f32) = (0.15, 0.25);
/// The scent he leaves: how long it lasts, how near a hunter must come to it, and how far it carries down the wind.
const TRAIL_LASTS: f32 = 150.0;
const TRAIL_NEAR: f32 = 90.0;
const REEK_REACH: f32 = 210.0;
/// Swimming this long washes it all off.*
const WASH_SECS: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Craft {
    Fire,
    Bow,
    Arrow,
    Bandage,
    /// The solar charger he had before 26 Dec 2026: only here so that older runs load.
    Charger,
    /// The Poacher's.
    Snare,
}

pub const CRAFTS: [Craft; 4] = [Craft::Fire, Craft::Bow, Craft::Arrow, Craft::Bandage];
const HIS: [Craft; 4] = [Craft::Fire, Craft::Snare, Craft::Arrow, Craft::Bandage];

impl Craft {
    /// Its name, and the twigs, stones and River Reeds it takes.
    pub fn what(self) -> (&'static str, [u32; 3]) {
        match self {
            Craft::Fire => ("Fire", [3, 3, 0]),
            Craft::Bow => ("Bow", [6, 0, 2]),
            Craft::Arrow => ("Arrow", [1, 1, 0]),
            Craft::Bandage => ("Bandage", [0, 0, 3]),
            Craft::Charger => ("", [0, 0, 0]),
            Craft::Snare => ("Snare", [0, 0, 3]),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Find {
    Twig,
    Stone,
    Herb,
    Arrow,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Loot {
    pub x: f32,
    pub y: f32,
    pub what: Find,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Fire {
    pub x: f32,
    pub y: f32,
    /// Seconds it has left to burn (0: cold stones), and seconds of cooking and boiling still to do.
    pub left: f32,
    pub cook: f32,
    draws_t: f32,
}

impl Spy {
    /// What a nest taken apart gives: twigs, and from a dinosaur's (`eggs`) food too.
    fn nest_gives(&mut self, eggs: bool) {
        let k = &mut self.kit;
        let room = k.food_room().min(if eggs { NEST_FOOD } else { 0 });
        k.rations += room;
        k.twigs = (k.twigs + NEST_TWIGS).min(k.most(Find::Twig));
        self.cue("nest_dismantle", 0.7);
        self.note(if room > 0 {
            "The nest is gone: 1 food and 3 sticks from it."
        } else if eggs {
            "The nest is gone: 3 sticks. You can't carry more food."
        } else {
            "The lair is gone: 3 sticks from it."
        });
    }
}

/// Rest by a fire, and the good it does him. (Saved after his other things, like the air, so that older runs can still be read.)
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Snug {
    /// How long he has rested by a fire.
    pub rest: f32,
    /// How long he is still well rested, and whether he has left the place and the time is running.
    pub left: f32,
    gone: bool,
    /// Resting now.
    pub now: bool,
}

impl Snug {
    /// `by` when he is well rested, or 1.
    pub fn lifts(&self, by: f32) -> f32 {
        if self.left > 0.0 { by } else { 1.0 }
    }
}

fn never() -> f32 {
    -1e9
}

impl Fire {
    pub fn lit(x: f32, y: f32) -> Fire {
        Fire { x, y, left: FIRE_LASTS, cook: 0.0, draws_t: 2.0 }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub age: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Thrown {
    /// (He throws no stones since 27 Dec 2026, and no smoke since 26 Dec 2026: only here so that older runs load.)
    Rock,
    Smoke,
    /// An arrow, and the animal in its way.
    Arrow(Option<u32>, bool),
    /// The same, to be critical where it strikes. (Last, so that older runs can still be read.)
    Keen(Option<u32>, bool),
    /// The Poacher's meat, raw or cooked.
    Meat(bool),
}

/// Something in the air: from, to, how long it has been going and how long it takes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Flight {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub t: f32,
    pub secs: f32,
    pub what: Thrown,
}

/// Up a tree: which, how far (0-1), and whether he is on his way down.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Climb {
    pub tree: usize,
    pub t: f32,
    pub down: bool,
}

/// Something that takes a while and stops if he moves.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Work {
    Make(Craft),
    Barricade(usize, usize),
    Reinforce(usize, usize),
    Dismantle(usize, usize),
    Den(usize),
    Butcher,
    Eat,
    Drink,
    Fill,
    /// A dinosaur's nest.
    Eggs(u32),
    /// Taking a hunter killer's trail cam out. (Last, so that older runs still load.)
    Cam(usize),
    /// Bashing in a door that somebody else made fast.
    Bash(usize, usize),
    /// Taking a glowing egg.
    Egg(u32),
    /// Drawing blood from a body for the Company.
    Blood,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Job {
    pub work: Work,
    pub left: f32,
    pub total: f32,
    noise_t: f32,
}

impl Job {
    pub fn name(&self) -> &'static str {
        match self.work {
            Work::Make(Craft::Fire) => "Laying a fire",
            Work::Make(_) => "Making it",
            Work::Barricade(..) => "Building a barricade",
            Work::Reinforce(..) => "Reinforcing",
            Work::Dismantle(..) => "Taking it down",
            Work::Den(_) => "Taking the lair apart",
            Work::Eggs(_) => "Taking the nest apart",
            Work::Butcher => "Butchering",
            Work::Blood => "Taking a blood sample",
            Work::Eat => "Eating",
            Work::Drink => "Drinking",
            Work::Fill => "Filling the flask",
            Work::Cam(_) => "Disabling the trail cam",
            Work::Bash(..) => "Bashing the door in",
            Work::Egg(_) => "Taking the egg",
        }
    }
}

/// Where he worked out he was, from the stars: how sure of it (a radius), and the bearing to the shard from there.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Fix {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub bearing: Option<f32>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Kit {
    pub twigs: u32,
    pub stones: u32,
    pub herbs: u32,
    pub arrows: u32,
    pub bow: bool,
    /// (The smoke bombs he had until 26 Dec 2026: of no use, kept so that older runs load.)
    smoke: u32,
    pub rations: u32,
    pub raw: u32,
    /// Drinks in the flask, and whether they need boiling.
    pub flask: u32,
    pub dirty: bool,
    /// Food and water in him, in days (below 0 he goes without).
    pub food: f32,
    pub wet: f32,
    pub ill: f32,
    /// Hours of sleep he owes.
    pub owed: f32,
    pub asleep: bool,
    /// Something happened that would wake anyone.
    pub alarm: bool,
    pub lamp_on: bool,
    pub lamp: f32,
    /// Fresh batteries he has found.
    pub spare: u32,
    /// (With the charger and its charge, of no use since the crank: kept so that older runs load.)
    flat: u32,
    /// The lamp in the dark, as animals see it (0-1).
    glare: f32,
    charger: Option<(f32, f32)>,
    charge: f32,
    pub up: Option<Climb>,
    pub job: Option<Job>,
    pub glasses: bool,
    pub loot: Vec<Loot>,
    pub fires: Vec<Fire>,
    /// How long he has held a brand to the brush, and when he last was in flames.
    #[serde(skip)]
    pub torch_t: f32,
    /// How badly he is burnt, 0 to 1: slower and thirstier until he bandages it (saved at the end of a run).
    #[serde(skip)]
    pub burn: f32,
    #[serde(skip, default = "never")]
    pub singed: f32,
    pub clouds: Vec<Cloud>,
    pub flights: Vec<Flight>,
    pub doors: Vec<doors::Door>,
    /// Those that were made fast before he came, for as long as they are. (Saved after the rest: spy_ui::pack.)
    #[serde(skip)]
    pub before: Vec<(usize, usize)>,
    pub(super) batters: Vec<doors::Batter>,
    /// His scent on the ground: where, and how old.
    trail: Vec<(f32, f32, f32)>,
    /// Seconds he goes on smelling of blood or cooking.
    pub reek: f32,
    smell_t: f32,
    pub washed: f32,
    pub fixes: Vec<Fix>,
    blade_cd: f32,
    /// Seconds since he last swung the machete.
    pub swung: f32,
    pub bow_cd: f32,
    /// Smoke indoors, and open windows. (Saved apart: see `smoke::Air`.)
    #[serde(skip)]
    pub air: smoke::Air,
    /// Half woken by a noise outside his window.
    #[serde(skip)]
    pub stir: stir::Stir,
    #[serde(skip)]
    pub snug: Snug,
    /// Seconds until a dodge lets off smoke again. (Saved apart.)
    #[serde(skip)]
    pub smoke_t: f32,
    /// Winding the crank, and seconds of it until its noise next carries.
    #[serde(skip)]
    pub winding: bool,
    #[serde(skip)]
    crank_t: f32,
    /// The noise he is making, for the screen: how far off middling ears hear it, and for how long it still stands.
    #[serde(skip)]
    din: (f32, f32),
    /// How far off a middling hunter could make him out now, for the screen.
    #[serde(skip)]
    pub shown: f32,
    /// For how long he has kept still.
    #[serde(skip)]
    pub still: f32,
    /// He is the Poacher (poacher.rs), and what his machete is doing.
    #[serde(skip)]
    pub blades: Option<super::poacher::Blades>,
    /// His own body, snares, bait and eggs (poach.rs): in his tale and the testing room. (Saved apart: keep.rs.)
    #[serde(skip)]
    pub bag: Option<Box<super::poach::Satchel>>,
}

impl Kit {
    pub(super) fn blade_ready(&self) -> bool {
        self.blade_cd <= 0.0
    }

    pub(super) fn blade_rests(&mut self, secs: f32) {
        self.blade_cd = secs;
    }

    fn new(loot: Vec<Loot>) -> Kit {
        Kit {
            twigs: 0,
            stones: 0,
            herbs: 0,
            arrows: 0,
            bow: false,
            smoke: 0,
            rations: LANDS_WITH,
            raw: 0,
            flask: FLASK,
            dirty: false,
            food: 1.0,
            wet: 1.0,
            ill: 0.0,
            owed: 0.0,
            asleep: false,
            alarm: false,
            lamp_on: false,
            lamp: 1.0,
            spare: 0,
            flat: 0,
            glare: 0.0,
            charger: None,
            charge: 0.0,
            up: None,
            job: None,
            glasses: false,
            loot,
            fires: Vec::new(),
            torch_t: 0.0,
            burn: 0.0,
            singed: never(),
            clouds: Vec::new(),
            flights: Vec::new(),
            doors: Vec::new(),
            before: Vec::new(),
            batters: Vec::new(),
            trail: Vec::new(),
            reek: 0.0,
            smell_t: 0.0,
            washed: 0.0,
            fixes: Vec::new(),
            blade_cd: 0.0,
            swung: 100.0,
            blades: None,
            bag: None,
            bow_cd: 0.0,
            air: smoke::Air::default(),
            stir: Default::default(),
            snug: Snug::default(),
            smoke_t: 0.0,
            winding: false,
            crank_t: 0.0,
            din: (0.0, 0.0),
            shown: 0.0,
            still: 0.0,
        }
    }

    /// Puts away what a run from before the crank had for the solar charger.
    pub fn without_charger(&mut self) {
        (self.charger, self.charge, self.flat) = (None, 0.0, 0);
        self.job = self.job.filter(|j| j.work != Work::Make(Craft::Charger));
    }

    /// How bright his lamp is, 0 (off) to 1: in its last half hour it fades, and dips now and then.
    pub fn beam(&self, time: f32) -> f32 {
        if !self.lamp_on {
            return 0.0;
        }
        let left = (self.lamp / FADES).min(1.0);
        if left >= 1.0 {
            return 1.0;
        }
        // (three waves out of step: dips that come irregularly, more often and deeper the less is left)
        let wave = (time * 9.7).sin() + (time * 5.3 + 1.0).sin() + (time * 2.1 + 2.0).sin();
        (0.35 + 0.65 * left) * if wave > 0.6 + 1.6 * left { 0.45 } else { 1.0 }
    }

    /// He makes a noise heard `reach` away: the meter shows it for `secs`, unless it shows a louder one.
    pub(super) fn sounds(&mut self, reach: f32, secs: f32) {
        if reach >= self.din.0 || self.din.1 <= 0.0 {
            self.din = (reach, secs);
        }
    }

    /// How far off he is heard at the moment. (Not his arrows: they are heard where they land.)
    pub fn heard(&self) -> f32 {
        self.din.0
    }

    pub fn smoke_ready(&self) -> bool {
        // (the Poacher has none)
        self.smoke_t <= 0.0 && self.blades.is_none()
    }

    pub fn aloft(&self) -> bool {
        self.up.map_or(false, |u| u.t >= 1.0)
    }

    pub fn by_fire(&self, x: f32, y: f32, r: f32) -> bool {
        self.fires.iter().any(|f| f.left > 0.0 && dist(f.x, f.y, x, y) < r)
    }

    /// How hungry, thirsty and short of sleep he is, 0 to 1 each.
    pub fn wants(&self) -> [f32; 3] {
        let from = |x: f32| if x < 0.0 { 0.0 } else { (AT_ONCE + (1.0 - AT_ONCE) * x).min(1.0) };
        [from(-self.food), from(-self.wet * 1.3), from((self.owed - OWES) / (WORN_OUT - OWES))]
    }

    /// How far shut his eyes are at `time`, 0 to 1, when he has gone without sleep too long.
    pub fn nodding(&self, time: f32) -> f32 {
        let tired = self.wants()[2];
        if tired <= 0.0 || self.asleep {
            return 0.0;
        }
        let (at, long) = (time.rem_euclid(NOD_EVERY), NODS.0 + (NODS.1 - NODS.0) * tired);
        if at < long { ((at / long * std::f32::consts::PI).sin() * 1.8).min(1.0) } else { 0.0 }
    }

    /// What is left of his sprint, his walk, his sight, and how much more his hands shake.
    pub fn wind(&self) -> f32 {
        let [food, wet, tired] = self.wants();
        // (never so little that he can't get his breath back)
        ((1.0 - 0.4 * food - 0.5 * wet) * (1.0 - 0.4 * tired) * if self.ill > 0.0 { 0.6 } else { 1.0 }).max(0.35) * self.snug.lifts(FRESH_WIND)
    }

    pub fn legs(&self) -> f32 {
        let [food, wet, tired] = self.wants();
        (1.0 - 0.25 * tired - 0.12 * food - 0.12 * wet) * self.snug.lifts(FRESH_LEGS) * (1.0 - BURNT_SLOWS * self.burn)
    }

    pub fn eyes(&self) -> f32 {
        1.0 - 0.35 * self.wants()[2]
    }

    pub fn shake(&self) -> f32 {
        let [food, wet, tired] = self.wants();
        1.0 + food + wet + tired + if self.ill > 0.0 { 0.5 } else { 0.0 }
    }

    /// What the lamp and a treetop make of how far off he is seen. (Asleep he lies flat.)
    pub(super) fn shows(&self) -> f32 {
        self.shows_flat() * if self.aloft() { ALOFT_SHOWS } else { 1.0 }
    }

    /// The same without the treetop.
    pub(super) fn shows_flat(&self) -> f32 {
        (1.0 + LAMP_SHOWS * self.glare) * if self.asleep { 0.3 } else { 1.0 }
    }

    /// The most he can carry of a thing.
    pub fn most(&self, what: Find) -> u32 {
        let his = self.bag.is_some();
        match what {
            Find::Twig => if his { super::poach::MOST[0] } else { MOST_TWIGS },
            Find::Stone => if his { super::poach::MOST[1] } else { MOST_STONES },
            Find::Herb => if his { super::poach::MOST[2] } else { MOST_HERBS },
            Find::Arrow => if his { super::poach::MOST[3] } else { MOST_ARROWS },
        }
    }

    /// How many more pieces of raw meat, and of food ready to eat, he has room for. (The Poacher carries the raw ones apart.)
    pub fn raw_room(&self) -> u32 {
        if self.bag.is_some() { super::poach::MOST_RAW.saturating_sub(self.raw) } else { MOST_FOOD.saturating_sub(self.raw + self.rations) }
    }

    pub fn food_room(&self) -> u32 {
        if self.bag.is_some() { MOST_FOOD.saturating_sub(self.rations) } else { self.raw_room() }
    }

    /// What there is to make.
    pub fn crafts(&self) -> &'static [Craft; 4] {
        if self.bag.is_some() { &HIS } else { &CRAFTS }
    }

    fn store(&mut self, what: Find) -> (&mut u32, u32, &'static str, &'static str) {
        let most = self.most(what);
        match what {
            Find::Twig => (&mut self.twigs, most, "stick", "pickup_twig"),
            Find::Stone => (&mut self.stones, most, "flint", "pickup_stone"),
            Find::Herb => (&mut self.herbs, most, "River Reed", "pickup_herb"),
            Find::Arrow => (&mut self.arrows, most, "arrow", "pickup_twig"),
        }
    }

    fn can_pay(&self, c: [u32; 3]) -> bool {
        self.twigs >= c[0] && self.stones >= c[1] && self.herbs >= c[2]
    }

    /// Whether he could make this now, and if not, why.
    pub fn can_make(&self, c: Craft, bandages: u32) -> Result<(), &'static str> {
        match c {
            Craft::Bow if self.bow => Err("You have a bow."),
            Craft::Arrow if self.arrows >= self.most(Find::Arrow) => Err("You can't carry more arrows."),
            Craft::Bandage if bandages >= MOST_BANDAGES => Err("You can't carry more bandages."),
            Craft::Charger => Err("Not enough to make that."),
            Craft::Snare if self.bag.as_ref().map_or(true, |g| g.snares >= super::poach::MOST_SNARES) => Err("You can't carry more snares."),
            _ if !self.can_pay(c.what().1) => Err("Not enough to make that."),
            _ => Ok(()),
        }
    }

    pub(super) fn start(&mut self, work: Work, secs: f32) {
        self.job = Some(Job { work, left: secs, total: secs, noise_t: 0.0 });
    }
}

/// What E would do for him here.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hand {
    Cook(usize),
    Feed(usize),
    Relight(usize),
    Fill,
    Climb(usize),
    Cam(usize),
    Egg(u32),
}

/// And F.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Undo {
    Douse(usize),
    Stones(usize),
    Den(usize),
    /// A dinosaur's nest, by its number.
    Eggs(u32),
    Snare(usize),
}

impl World {
    /// Everything he lands with, and what lies about for him.
    pub(super) fn pack_kit(&mut self) -> Kit {
        let mut loot = Vec::with_capacity(TWIGS + STONES + HERBS);
        // twigs under trees, stones round boulders and along the hills, River Reeds by the rivers
        for (what, n, base) in [(Find::Twig, TWIGS, self.trees.len()), (Find::Stone, STONES, self.rocks.len())] {
            for _ in 0..if base == 0 { 0 } else { n * 2 } {
                if loot.iter().filter(|l: &&Loot| l.what == what).count() >= n {
                    break;
                }
                let k = self.rng.below(base);
                let (x, y, r) = if what == Find::Twig { (self.trees[k].x, self.trees[k].y, self.trees[k].r) } else { (self.rocks[k].x, self.rocks[k].y, self.rocks[k].r + 6.0) };
                if what == Find::Stone && self.rocks[k].kind >= crate::ruins::PORTAL {
                    continue;
                }
                let (x, y) = self.beside(x, y, r);
                if self.bare(x, y) {
                    loot.push(Loot { x, y, what });
                }
            }
        }
        // (and now and then a stone among the ruins)
        if let Some(nav) = self.nav.clone() {
            for h in &nav.ruins.buildings {
                if !self.rng.chance(RUBBLE) {
                    continue;
                }
                let side = self.rng.below(4);
                let along = self.rng.range(-0.45, 0.45);
                for _ in 0..1 + self.rng.below(2) {
                    let (off, slip) = (self.rng.range(10.0, 26.0), self.rng.range(-14.0, 14.0));
                    let (lx, ly) = match side {
                        0 => (along * h.w + slip, h.h * 0.5 + off),
                        1 => (along * h.w + slip, -h.h * 0.5 - off),
                        2 => (h.w * 0.5 + off, along * h.h + slip),
                        _ => (-h.w * 0.5 - off, along * h.h + slip),
                    };
                    let (x, y) = h.to_world(lx, ly);
                    if self.bare(x, y) {
                        loot.push(Loot { x, y, what: Find::Stone });
                    }
                }
            }
        }
        let banks = self.terrain.water_points.len();
        for _ in 0..if banks == 0 { 0 } else { HERBS * 8 } {
            if loot.iter().filter(|l| l.what == Find::Herb).count() >= HERBS {
                break;
            }
            let p = self.terrain.water_points[self.rng.below(banks)];
            let (a, d) = (self.rng.range(0.0, std::f32::consts::TAU), self.rng.range(5.0, 60.0));
            let (x, y) = (p.x + a.cos() * d, p.y + a.sin() * d);
            if p.permanent && self.bare(x, y) {
                loot.push(Loot { x, y, what: Find::Herb });
            }
        }
        Kit::new(loot)
    }

    /// Dry open ground, where something can lie.
    fn bare(&self, x: f32, y: f32) -> bool {
        self.terrain.is_land(x, y) && self.terrain.depth_at(x, y) < 0.05 && !self.indoors(x, y) && !self.rock_grid.any(x, y, 60.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 5.0)
    }

    /// A place just outside a tree or boulder of radius `r`.
    fn beside(&mut self, x: f32, y: f32, r: f32) -> (f32, f32) {
        let (a, d) = (self.rng.range(0.0, std::f32::consts::TAU), r + self.rng.range(0.0, 45.0));
        (x + a.cos() * d, y + a.sin() * d)
    }

    /// Twigs go on falling under the trees while old ones rot, so a place he has picked clean fills up again. It all
    /// happens where he isn't looking.
    pub(super) fn litter(&mut self, dt: f32) {
        if self.trees.is_empty() || self.rng.range(0.0, 1.0) > dt * TWIGS as f32 / TWIGS_LAST {
            return;
        }
        let k = self.rng.below(self.trees.len());
        let (x, y) = self.beside(self.trees[k].x, self.trees[k].y, self.trees[k].r);
        if !self.bare(x, y) || self.spy_sees(x, y, 5.0) {
            return;
        }
        let Some(s) = &self.spy else { return };
        let (lying, twigs) = (s.kit.loot.len(), s.kit.loot.iter().filter(|l| l.what == Find::Twig).count());
        if twigs >= TWIGS {
            let i = self.rng.below(lying);
            let old = self.spy.as_ref().unwrap().kit.loot[i];
            if old.what != Find::Twig || self.spy_sees(old.x, old.y, 5.0) {
                return;
            }
            self.spy.as_mut().unwrap().kit.loot.swap_remove(i);
        }
        self.spy.as_mut().unwrap().kit.loot.push(Loot { x, y, what: Find::Twig });
    }

    /// Whether smoke hangs between two places.
    pub fn smoke_between(&self, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        self.spy.as_ref().map_or(false, |s| {
            s.kit.clouds.iter().any(|q| {
                let (dx, dy) = (bx - ax, by - ay);
                let t = (((q.x - ax) * dx + (q.y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                dist(ax + dx * t, ay + dy * t, q.x, q.y) < SMOKE_R * 0.9
            }) || self.thick_between(s, ax, ay, bx, by)
        })
    }

    /// Whether smoke hides `o` from `c`. It doesn't hide the spy's smell from a nose downwind of him.
    pub(in crate::sim) fn smoke_hides(&self, c: &Creature, o: &Creature) -> bool {
        if !self.smoke_between(c.x, c.y, o.x, o.y) {
            return false;
        }
        let d = dist(c.x, c.y, o.x, o.y).max(1.0);
        let (wx, wy) = self.wind_now;
        let downwind = ((c.x - o.x) * wx + (c.y - o.y) * wy) / d;
        !(self.is_spy(o.id) && downwind > 0.4 && d < SCENT_THROUGH_SMOKE)
    }

    /// Asleep, or up a tree: what is left of what he was asked to do.
    pub(super) fn held_still(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) -> Orders {
        let stir = o.go != (0.0, 0.0) || o.dodge || o.interact || o.bag;
        if s.kit.asleep {
            let hunted = self.creatures.iter().any(|q| q.alive && dist(q.x, q.y, c.x, c.y) < 260.0 && (q.target_id == Some(s.id) || q.irate_at == Some(s.id)) && q.speed_now > 3.0 && !self.wall_between(q.x, q.y, c.x, c.y));
            let why = if s.hurt < 0.2 || hunted || s.kit.alarm { Some("Something woke you!") } else if s.kit.owed <= 0.0 { Some("You wake rested.") } else if stir || o.fire { Some("Awake.") } else { None };
            if let Some(why) = why {
                s.kit.asleep = false;
                s.kit.alarm = false;
                s.cue("sleep_wake", 0.6);
                s.note(why);
            }
            (c.vx, c.vy) = (0.0, 0.0);
            return Orders::default();
        }
        let u = s.kit.up.as_mut().unwrap();
        if !u.down && u.t >= 1.0 && stir {
            u.down = true;
            s.cue("spy_climb", 0.5);
        }
        let u = s.kit.up.as_mut().unwrap();
        let was = u.t;
        u.t = (u.t + if u.down { -dt } else { dt } / CLIMB_SECS).clamp(0.0, 1.0);
        if (was * 4.0) as i32 != (u.t * 4.0) as i32 {
            s.cues.push(Cue { name: "spy_climb", volume: 0.4, at: None });
        }
        if u.down && u.t <= 0.0 {
            s.kit.up = None;
        }
        (c.vx, c.vy) = (0.0, 0.0);
        let still = Orders { look: o.look, ..Default::default() };
        if !s.kit.aloft() {
            return still;
        }
        Orders { aim: o.aim, fire: o.fire, scan: o.scan, reload: o.reload, tool: o.tool, bandage: o.bandage, eat: o.eat, drink: o.drink, lamp: o.lamp, wind: o.wind, ..still }
    }

    /// A step of everything in his pack.
    pub(super) fn spy_kit(&mut self, s: &mut Spy, c: &mut Creature, o: &mut Orders, dt: f32) {
        self.wear(s, c, o, dt);
        self.burn(s, c, dt);
        if !o.torch {
            s.kit.torch_t = 0.0;
        }
        self.fly(s, c, dt);
        self.smell(s, c, dt);
        self.work(s, c, o, dt);
        self.arms(s, c, o, dt);
        self.crank(s, c, o, dt);
        if s.kit.winding {
            return;
        }
        if s.kit.job.is_some() || s.kit.asleep || s.bandage_t > 0.0 {
            return;
        }
        if o.eat {
            if s.kit.rations == 0 {
                s.note(if s.kit.raw > 0 { "Only raw meat. Cook it at a fire." } else { "Nothing to eat." });
            } else if s.kit.food > 0.75 {
                s.note("Not hungry yet.");
            } else {
                s.kit.start(Work::Eat, 3.0);
                s.cue("spy_eat", 0.6);
            }
        } else if o.drink {
            if s.kit.flask == 0 {
                s.note("The flask is empty.");
            } else if s.kit.wet > 0.9 {
                s.note("Not thirsty yet.");
            } else {
                s.kit.start(Work::Drink, 1.5);
                s.cue("spy_drink", 0.6);
            }
        } else if let Some(k) = o.craft {
            self.make(s, c, k);
        } else if o.bag {
            let hunter = self.creatures.iter().any(|q| q.alive && dist(q.x, q.y, c.x, c.y) < 300.0 && (q.target_id == Some(s.id) || q.irate_at == Some(s.id)) && self.spy_wary_of(s, q));
            if s.swimming || c.depth > 0.05 {
                s.note("Not in the water.");
            } else if hunter {
                s.note("Not with that about.");
            } else if s.kit.owed < 0.5 {
                s.note(format!("Not tired yet. Try again in {} min.", ((0.5 - s.kit.owed) * (24.0 - SLEEP_NEED) / SLEEP_NEED / AT_REST * HOUR / 60.0).ceil().max(1.0)));
            } else {
                s.kit.asleep = true;
                s.kit.alarm = false;
                s.cue("sleep_start", 0.6);
                s.note("Asleep. Any key to move wakes you.");
            }
        } else if o.interact {
            if let Some(h) = self.at_hand(s, c.x, c.y) {
                self.lend_hand(s, c, h);
            }
        } else if o.torch {
            self.torch(s, c, dt);
        } else if o.take_apart {
            match self.to_undo(s, c.x, c.y) {
                Some(Undo::Douse(i)) => {
                    s.kit.fires[i].left = 0.0;
                    s.kit.fires[i].cook = 0.0;
                    s.cue("fire_out", 0.7);
                }
                Some(Undo::Stones(i)) => {
                    s.kit.fires.remove(i);
                    s.kit.stones = (s.kit.stones + 3).min(s.kit.most(Find::Stone));
                    s.cue("pickup_stone", 0.6);
                }
                Some(Undo::Eggs(id)) => {
                    s.kit.start(Work::Eggs(id), NEST_SECS);
                    s.cue("nest_dismantle", 0.7);
                }
                Some(Undo::Snare(i)) => {
                    if let Some(g) = s.kit.bag.as_mut() {
                        g.laid.remove(i);
                        g.snares += 1;
                    }
                    s.cue("pickup_herb", 0.6);
                }
                Some(Undo::Den(i)) => {
                    s.kit.start(Work::Den(i), NEST_SECS);
                    s.cue("nest_dismantle", 0.7);
                }
                None => {}
            }
        }
    }

    /// Whether he would have noticed `q` (for going to sleep).
    fn spy_wary_of(&self, s: &Spy, q: &Creature) -> bool {
        !self.wall_between(s.x, s.y, q.x, q.y)
    }

    /// The hours passing: hunger, thirst, tiredness, batteries.
    fn wear(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) {
        let night = sleep::night_depth(self.time_of_day());
        let inside = self.indoors(c.x, c.y);
        let pace = if s.kit.asleep || !s.moving { AT_REST } else if s.stance != Stance::Standing { AT_EASE } else { 1.0 };
        let k = &mut s.kit;
        k.din.1 -= dt;
        if k.din.1 <= 0.0 {
            k.din.0 = if k.din.0 < 10.0 { 0.0 } else { k.din.0 * (-6.0 * dt).exp() };
        }
        let day = dt / DAY_SECONDS;
        let hours = dt / HOUR;
        let was = (k.food, k.wet, k.owed);
        k.food -= day / LASTS * pace;
        k.wet -= day / LASTS * pace * (1.0 + BURNT_PARCHES * k.burn);
        k.burn = (k.burn - dt / BURNT_HEALS).max(0.0);
        if let Some(u) = k.up.filter(|u| !u.down && u.t < 1.0) {
            let part = (dt / CLIMB_SECS).min(1.0 - u.t);
            k.food -= CLIMB_COSTS.0 * part;
            k.wet -= CLIMB_COSTS.1 * part;
        }
        k.ill = (k.ill - dt).max(0.0);
        k.owed = if k.asleep { (k.owed - hours).max(0.0) } else { k.owed + hours * SLEEP_NEED / (24.0 - SLEEP_NEED) * pace };
        k.alarm &= k.asleep;
        k.blade_cd -= dt;
        k.bow_cd -= dt;
        k.swung += dt;
        k.reek = (k.reek - dt).max(0.0);
        let mut notes = Vec::new();
        for (now, was, low, none) in [
            (k.food, was.0, "You are getting hungry.", "Nothing left in you: slower, shaky, and losing health. Eat."),
            (k.wet, was.1, "You are getting thirsty.", "Parched: slower, shaky, and losing health. Drink."),
            (1.0 - k.owed / OWES, 1.0 - was.2 / OWES, "You are getting tired.", "Worn out: slow, seeing less, and your eyes fall shut. Sleep."),
        ] {
            if now <= 0.0 && was > 0.0 {
                notes.push(none);
            } else if now <= 0.25 && was > 0.25 {
                notes.push(low);
            }
        }
        if k.food < STARVES_AT && was.0 >= STARVES_AT {
            notes.push("You are starving.");
        }
        if k.wet < PARCHED_AT && was.1 >= PARCHED_AT {
            notes.push("You are dying of thirst.");
        }
        if k.food < STARVES_AT || k.wet < PARCHED_AT {
            c.health -= WASTES * dt;
        } else {
            c.health -= (EMPTY_COSTS[0] * (k.food <= 0.0) as i32 as f32 + EMPTY_COSTS[1] * (k.wet <= 0.0) as i32 as f32) * hours;
        }
        // (nothing heals on an empty stomach)
        if k.asleep && k.food > 0.0 && k.wet > 0.0 {
            c.health = (c.health + 4.0 * hours).min(HEALTH);
        }
        // the lamp
        if o.lamp {
            if k.lamp_on {
                k.lamp_on = false;
                s.cues.push(Cue { name: "headlamp_off", volume: 0.5, at: None });
            } else if k.lamp > 0.0 {
                k.lamp_on = true;
                s.cues.push(Cue { name: "headlamp_on", volume: 0.5, at: None });
            } else if k.spare > 0 {
                (k.spare, k.lamp, k.lamp_on) = (k.spare - 1, 1.0, true);
                s.cues.push(Cue { name: "battery_swap", volume: 0.6, at: None });
                notes.push("Fresh battery in the headlamp.");
            } else {
                notes.push("The headlamp is dead. Stand still and hold [L] to wind it.");
                s.cues.push(Cue { name: "ui_error", volume: 0.3, at: None });
            }
        }
        if k.asleep {
            k.lamp_on = false;
        }
        if k.lamp_on {
            let was = k.lamp;
            k.lamp = (k.lamp - dt / LAMP_LASTS).max(0.0);
            if (was > FADES && k.lamp <= FADES) || k.lamp <= 0.0 {
                s.cues.push(Cue { name: "battery_low", volume: 0.5, at: None });
                notes.push(if k.lamp <= 0.0 { "The headlamp is dead. Hold [L] to wind it." } else { "The headlamp is fading. Hold [L] to wind it." });
            }
            k.lamp_on = k.lamp > 0.0;
        }
        k.glare = k.beam(self.time) * if inside { night.max(0.4) } else { night };
        // a good swim takes the scent off
        k.washed = if s.swimming { k.washed + dt } else { 0.0 };
        if k.washed >= WASH_SECS && k.washed - dt < WASH_SECS {
            k.trail.clear();
            k.reek = 0.0;
            self.blood.retain(|b| dist(b.x, b.y, c.x, c.y) > 900.0);
            notes.push("The water has washed your scent away.");
        }
        k.glasses = o.aim && s.tool == Tool::Binoculars && !s.swimming && !s.sprinting && k.job.is_none();
        for n in notes {
            s.note(n);
        }
    }

    /// Where a fire before him goes: in the room he is in, and clear of its walls. None: there is no space for one.
    fn fire_place(&self, s: &Spy, c: &Creature) -> Option<(f32, f32)> {
        let (x, y) = Self::before_him(s, c);
        let Some(nav) = &self.nav else { return Some((x, y)) };
        if let Some(room) = nav.room_at(c.x, c.y) {
            return Some(Self::off_walls(nav, room, x, y));
        }
        (0..=4).map(|k| 1.0 - k as f32 * 0.25).map(|f| (c.x + (x - c.x) * f, c.y + (y - c.y) * f)).find(|p| nav.room_to_stand(p.0, p.1) >= FIRE_CLEAR && nav.room_at(p.0, p.1).is_none() && !self.wall_between(c.x, c.y, p.0, p.1))
    }

    fn off_walls(nav: &indoors::Nav, (b, r): (usize, usize), x: f32, y: f32) -> (f32, f32) {
        let h = &nav.ruins.buildings[b];
        let q = &h.rooms[r];
        let (u, v) = h.to_local(x, y);
        let (mx, my) = (FIRE_CLEAR.min(q.w() * 0.5), FIRE_CLEAR.min(q.h() * 0.5));
        let (nu, nv) = (u.max(q.x0 + mx).min(q.x1 - mx), v.max(q.y0 + my).min(q.y1 - my));
        if (nu, nv) == (u, v) { (x, y) } else { h.to_world(nu, nv) }
    }

    /// Whether F would put a fire out here.
    pub(super) fn can_douse(&self, s: &Spy, x: f32, y: f32) -> bool {
        matches!(self.to_undo(s, x, y), Some(Undo::Douse(_)))
    }

    /// Whether he looks at a fire in reach more squarely than at `other`.
    pub(super) fn faces_fire(&self, s: &Spy, x: f32, y: f32, other: (f32, f32)) -> bool {
        let off = |p: (f32, f32)| turn_between((p.1 - y).atan2(p.0 - x), s.aim).abs();
        s.kit.fires.iter().any(|f| f.left > 0.0 && dist(f.x, f.y, x, y) < FIRE_NEAR && off((f.x, f.y)) < 0.6 && off((f.x, f.y)) < off(other) && !self.wall_between(f.x, f.y, x, y))
    }

    /// Resting by a fire.
    fn by_the_fire(&self, s: &mut Spy, c: &Creature, dt: f32) {
        let by = s.kit.fires.iter().any(|f| f.left > 0.0 && dist(f.x, f.y, c.x, c.y) < SNUG_NEAR && !self.wall_between(f.x, f.y, c.x, c.y));
        let inside = self.indoors(c.x, c.y);
        let still = s.kit.asleep || (!s.moving && !s.swimming && s.kit.up.is_none());
        let q = &mut s.kit.snug;
        q.now = by && still;
        if q.now {
            q.rest = (q.rest + dt).min(SNUG_AFTER);
        } else if !by {
            q.rest = (q.rest - dt).max(0.0);
        }
        if q.now && q.rest >= SNUG_AFTER {
            let new = q.left <= 0.0;
            (q.left, q.gone) = (SNUG_LASTS, false);
            if new {
                s.note("Well rested: quicker on your feet, with more breath, until 3 hours after you leave.");
            }
        } else if q.left > 0.0 {
            q.gone |= !by && !inside;
            if q.gone {
                q.left -= dt;
                if q.left <= 0.0 {
                    q.left = 0.0;
                    s.note("You no longer feel well rested.");
                }
            }
        }
    }

    fn burn(&mut self, s: &mut Spy, c: &Creature, dt: f32) {
        self.by_the_fire(s, c, dt);
        // (one lit in a wall, before that was looked to, moves out into its room)
        if let Some(nav) = &self.nav {
            for f in &mut s.kit.fires {
                if let Some(room) = nav.room_at(f.x, f.y) {
                    (f.x, f.y) = Self::off_walls(nav, room, f.x, f.y);
                }
            }
        }
        let night = sleep::night_depth(self.time_of_day());
        for i in 0..s.kit.fires.len() {
            let mut f = s.kit.fires[i];
            if f.left <= 0.0 {
                continue;
            }
            let rained = self.weather == Weather::Monsoon && !self.indoors(f.x, f.y);
            f.left -= dt * if rained { 25.0 } else { 1.0 };
            if f.left <= 0.0 {
                (f.left, f.cook) = (0.0, 0.0);
                s.cue_at("fire_out", 0.7, f.x, f.y, 500.0);
                s.note(if rained { "The rain has put your fire out." } else { "Your fire has burnt out." });
            }
            // cooking waits if he walks off
            if f.cook > 0.0 && dist(c.x, c.y, f.x, f.y) < FIRE_NEAR {
                f.cook -= dt;
                s.kit.reek = s.kit.reek.max(40.0);
                if f.cook <= 0.0 {
                    f.cook = 0.0;
                    let (meat, water) = (s.kit.raw, s.kit.dirty && s.kit.flask > 0);
                    // (what the Poacher has no room for once cooked he keeps raw)
                    let done = if s.kit.bag.is_some() { meat.min(s.kit.food_room()) } else { meat };
                    s.kit.rations = (s.kit.rations + done).min(MOST_FOOD);
                    s.kit.raw = if s.kit.bag.is_some() { meat - done } else { 0 };
                    s.kit.dirty = false;
                    s.cue("craft_item", 0.6);
                    s.note(match (meat > 0, water) {
                        (true, true) => "The meat is cooked and the water boiled.",
                        (true, false) => "The meat is cooked.",
                        _ => "The water is safe to drink.",
                    });
                }
            }
            f.draws_t -= dt;
            if f.draws_t <= 0.0 {
                f.draws_t = 4.0;
                let reach = (FIRE_DRAWS[0] + (FIRE_DRAWS[1] - FIRE_DRAWS[0]) * night) * if self.indoors(f.x, f.y) { 0.5 } else { 1.0 };
                self.hunters_check(f.x, f.y, reach, 0.25, 70.0, true);
            }
            s.kit.fires[i] = f;
        }
    }

    fn fly(&mut self, s: &mut Spy, c: &Creature, dt: f32) {
        for q in &mut s.kit.clouds {
            q.age += dt;
        }
        s.kit.clouds.retain(|q| q.age < SMOKE_SECS);
        if s.kit.smoke_t > 0.0 {
            s.kit.smoke_t -= dt;
            if s.kit.smoke_t <= 0.0 {
                s.note("Your smoke is ready again.");
            }
        }
        let mut landed = Vec::new();
        for f in &mut s.kit.flights {
            f.t += dt;
            if f.t >= f.secs {
                landed.push(*f);
            }
        }
        s.kit.flights.retain(|f| f.t < f.secs);
        for f in landed {
            let (x, y) = f.to;
            match f.what {
                Thrown::Rock => {}
                Thrown::Arrow(at, wall) | Thrown::Keen(at, wall) => {
                    let crit = matches!(f.what, Thrown::Keen(..));
                    let mark = at.and_then(|id| self.index.get(&id).copied()).filter(|&j| self.creatures[j].alive && dist(self.creatures[j].x, self.creatures[j].y, x, y) < self.creatures[j].radius() + 30.0);
                    if let Some(j) = mark {
                        let q = self.creatures[j];
                        s.cue_at("arrow_hit", 0.8, x, y, 900.0);
                        let dmg = ARROW_HURTS * if q.def().base_radius <= SMALL_GAME { 1.0 } else { ARROW_STINGS } * if crit { ARROW_CRIT } else { 1.0 };
                        if crit {
                            s.crit = (x, y, 0.0);
                        }
                        self.shoot(s, c, j, dmg, (f.to.1 - f.from.1).atan2(f.to.0 - f.from.0), crit, Hit::Arrow);
                        self.hunt_shot(j);
                    } else {
                        s.cue_at(if wall { "arrow_land_wall" } else { "arrow_land_ground" }, 0.8, x, y, 700.0);
                        self.knock(s.id, x, y, ARROW_STARTLES, ARROW_HEARD);
                        self.trap_struck(x, y);
                        if let Some(i) = self.cam_at(x, y) {
                            self.cam_shot(s, i, true);
                        }
                    }
                    if self.rng.chance(ARROW_KEPT) && self.terrain.is_land(x, y) {
                        s.kit.loot.push(Loot { x, y, what: Find::Arrow });
                    }
                }
                Thrown::Smoke => self.smoke_burst(s, x, y),
                Thrown::Meat(raw) => self.meat_lands(s, x, y, raw),
            }
        }
    }

    /// A dodge lets off his smoke, if it is ready: where he was, with whatever is upon him in it.
    pub(in crate::sim) fn smoke_dodge(&mut self, s: &mut Spy, c: &Creature) {
        if s.kit.smoke_ready() {
            s.kit.smoke_t = SMOKE_AGAIN;
            s.note("Smoke! Ready again in 4 hours.");
            self.smoke_burst(s, c.x, c.y);
        }
    }

    /// A cloud goes up at (x, y), and stuns all in it.
    fn smoke_burst(&mut self, s: &mut Spy, x: f32, y: f32) {
        s.cue_at("smoke_burst", 1.0, x, y, 1500.0);
        s.kit.clouds.push(Cloud { x, y, age: 0.0 });
        let mut near = Vec::new();
        self.creature_grid.query(x, y, SMOKE_R + 60.0, &mut near);
        let mut big = None;
        for &j in &near {
            let q = self.creatures[j as usize];
            if q.alive && q.id != s.id && !self.is_a_man(q.id) && dist(q.x, q.y, x, y) - q.radius() < SMOKE_R && !self.wall_between(x, y, q.x, q.y) {
                s.dazed.push((q.id, SMOKE_STUNS));
                s.strikes.retain(|k| k.0 != q.id);
                big = Some(big.unwrap_or(false) || q.radius() > 14.0);
            }
        }
        if let Some(b) = big {
            s.cue_at(if b { "stunned_large" } else { "stunned_small" }, 0.8, x, y, 900.0);
        }
    }

    /// Something lands with a clatter at (x, y): small plant-eaters by it bolt, and hunters come to look, even one that was
    /// after him but has lost sight of him.
    fn knock(&mut self, me: u32, x: f32, y: f32, startles: f32, heard: f32) {
        let man = self.index.get(&me).map(|&i| self.creatures[i]);
        let mut near = Vec::new();
        self.creature_grid.query(x, y, heard, &mut near);
        for &j in &near {
            let mut q = self.creatures[j as usize];
            let d = dist(q.x, q.y, x, y);
            if !q.alive || q.id == me || matches!(q.state, State::Vendetta | State::Duelling) {
                continue;
            }
            if !q.is_carn() && q.def().base_radius <= SCARED_PREY && d < startles * self.muffled(x, y, q.x, q.y).max(0.4) {
                self.startled(&mut q);
                (q.fx, q.fy) = (x, y);
                q.flee_t = 3.0;
                q.state = State::Fleeing;
                (q.tx, q.ty) = self.flee_point(&q);
                self.creatures[j as usize] = q;
            } else if q.is_carn() && q.target_id == Some(me) && d < heard && man.map_or(false, |m| !self.can_see(&q, &m, q.vision())) {
                q.target_id = None;
                q.committed_to = None;
                q.search_t = 0.0;
                (q.heed, q.heed_id, q.heed_at, q.heed_t) = (Heed::Meal, 0, (x, y), 12.0);
                self.creatures[j as usize] = q;
            }
        }
        self.hunters_check(x, y, heard, 0.9, 90.0, false);
    }

    /// Blood, raw meat and cooking leave a trail, and carry down the wind to hungry hunters.
    fn smell(&mut self, s: &mut Spy, c: &Creature, dt: f32) {
        let k = &mut s.kit;
        for t in &mut k.trail {
            t.2 += dt;
        }
        k.trail.retain(|t| t.2 < TRAIL_LASTS);
        let strong = if s.bleeding > 0.0 || k.reek > 0.0 { 1.0 } else if k.raw > 0 { if k.bag.is_some() { 0.7 * (1.0 + (k.raw - 1) as f32 / 3.0) } else { 0.7 } } else { 0.0 };
        if strong > 0.0 && !s.swimming && k.trail.last().map_or(true, |t| dist(t.0, t.1, c.x, c.y) > 25.0) {
            k.trail.push((c.x, c.y, 0.0));
        }
        k.smell_t -= dt;
        if k.smell_t > 0.0 || (strong <= 0.0 && k.trail.is_empty() && k.air.open.is_empty()) {
            return;
        }
        k.smell_t = 2.0;
        // (from a room it only gets out by a door or an open window, and an open window lets out his own smell as well)
        let room = self.nav.as_ref().and_then(|n| n.room_at(c.x, c.y));
        let out = room.map_or(Vec::new(), |r| self.smell_from(s, r, strong));
        let (wx, wy) = self.wind_now;
        for j in 0..self.creatures.len() {
            let q = self.creatures[j];
            let open = q.alive && q.is_carn() && q.sp != DSUC && q.hunger < 75.0 && q.target_id.is_none() && q.committed_to.is_none() && q.flee_t <= 0.0 && !matches!(q.state, State::Sleeping | State::Feeding | State::Vendetta | State::Duelling | State::Courting);
            if !open || (q.x - c.x).abs() > 3000.0 || (q.y - c.y).abs() > 3000.0 {
                continue;
            }
            let d = dist(q.x, q.y, c.x, c.y).max(1.0);
            let reaches = |&((x, y), strong): &((f32, f32), f32)| {
                let d = dist(q.x, q.y, x, y).max(1.0);
                let downwind = ((q.x - x) * wx + (q.y - y) * wy) / d;
                strong > 0.0 && d < REEK_REACH * strong * (1.0 + 0.7 * downwind) * (0.7 + 0.06 * q.stat(ALE)) * self.muffled(x, y, q.x, q.y)
            };
            let shut_off = room.map_or(false, |r| self.nav.as_ref().and_then(|n| n.room_at(q.x, q.y)).map(|k| k.0) != Some(r.0));
            let on_wind = if shut_off {
                out.iter().filter(|p| reaches(p)).min_by(|a, b| dist(a.0 .0, a.0 .1, q.x, q.y).total_cmp(&dist(b.0 .0, b.0 .1, q.x, q.y))).map(|p| p.0)
            } else {
                Some(((c.x, c.y), strong)).filter(reaches).map(|p| p.0)
            };
            let to = if on_wind.is_some() {
                on_wind
            } else {
                // (a trail it has crossed: on along it, towards the fresher end)
                let t = &s.kit.trail;
                t.iter().rposition(|p| dist(p.0, p.1, q.x, q.y) < TRAIL_NEAR && !self.wall_between(p.0, p.1, q.x, q.y)).map(|i| { let p = t[(i + 8).min(t.len() - 1)]; (p.0, p.1) })
            };
            if let Some(at) = to.filter(|_| self.rng.chance(0.5)) {
                if q.heed == Heed::None && d < 700.0 {
                    s.cues.push(Cue { name: "sniff", volume: 0.7, at: Some((q.x, q.y, 400.0)) });
                }
                let q = &mut self.creatures[j];
                (q.heed, q.heed_id, q.heed_at, q.heed_t) = (Heed::Meal, 0, at, 12.0);
                q.hunt_rest = 0.0;
            }
        }
    }

    /// Whatever his hands are busy with.
    fn work(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) {
        let Some(mut j) = s.kit.job else { return };
        let on_the_move = matches!(j.work, Work::Eat | Work::Drink);
        if (s.moving && !on_the_move) || o.dodge || o.fire || s.hurt < 0.1 {
            s.kit.job = None;
            return;
        }
        // (cut after cut, for as long as it takes)
        if j.work == Work::Butcher && j.left > CUT_EVERY * 0.5 && (j.left / CUT_EVERY).ceil() != ((j.left - dt) / CUT_EVERY).ceil() {
            s.cue("machete_butcher", 0.6);
        }
        j.left -= dt;
        j.noise_t -= dt;
        let loud = match j.work {
            Work::Barricade(..) | Work::Reinforce(..) => 300.0,
            Work::Bash(..) => doors::BASH_HEARD,
            Work::Dismantle(..) | Work::Den(_) | Work::Eggs(_) | Work::Egg(_) => 220.0,
            Work::Butcher => 120.0,
            _ => 0.0,
        };
        s.kit.sounds(loud, 0.2);
        if j.noise_t <= 0.0 {
            j.noise_t = if matches!(j.work, Work::Bash(..)) { doors::BASH_SECS / 3.0 } else { 1.5 };
            if let (Work::Bash(..), true) = (j.work, j.left > 0.0) {
                s.cue("door_hit_small", 0.9);
            }
            if loud > 0.0 {
                self.hunters_hear(c.x, c.y, loud);
            }
            if let Work::Eggs(id) = j.work {
                self.robbed(s, c, id);
            }
            if let Work::Egg(id) = j.work {
                if let Some(e) = s.tale().and_then(|t| t.eggs.iter().find(|e| e.id == id)).copied() {
                    self.robs(s, c, e.sp, e.mother);
                }
            }
        }
        if j.left > 0.0 {
            s.kit.job = Some(j);
            return;
        }
        s.kit.job = None;
        match j.work {
            Work::Eat => {
                s.kit.rations -= 1;
                s.kit.food = (s.kit.food.max(-0.5) + 1.0).min(1.25);
            }
            Work::Drink => {
                s.kit.flask -= 1;
                s.kit.wet = (s.kit.wet.max(-0.5) + DRINK_GIVES).min(1.25);
                if s.kit.dirty && self.rng.chance(DIRTY_ILL) {
                    s.kit.ill = ILL_SECS;
                    s.note("That water has made you ill. Boil it at a fire first.");
                }
                s.kit.dirty &= s.kit.flask > 0;
            }
            Work::Fill => {
                s.kit.flask = FLASK;
                s.kit.dirty = true;
                s.cue("flask_fill", 0.6);
                s.note("Flask full. Boil it at a fire before you drink.");
            }
            Work::Cam(i) => self.cam_done(s, i),
            Work::Egg(id) => self.egg_taken(s, id),
            Work::Blood => self.blood_taken(s),
            Work::Butcher => {
                if let Some(k) = self.meat_at(c.x, c.y) {
                    self.carcasses[k].meat -= 12.0;
                    s.cue("machete_butcher", 0.7);
                    // (Jon, 27 Dec 2026: what a wildfire has charred needs no cooking)
                    if self.carcasses[k].charred {
                        s.kit.rations += 1;
                        s.kit.reek = s.kit.reek.max(30.0);
                        s.note("The fire has cooked it already. Ready to eat.");
                    } else {
                        s.kit.raw += 1;
                        s.kit.reek = s.kit.reek.max(60.0);
                        s.note("Raw meat. Cook it at a fire; hunters can smell it.");
                    }
                }
            }
            Work::Den(k) => {
                if let Some(d) = self.colonies.get_mut(k) {
                    // (the list is known by number, so the den stays in it, empty and out of the way)
                    (d.count, d.cap, d.x, d.y) = (0.0, 0.0, -9.0e5, -9.0e5);
                    s.nest_gives(false);
                }
            }
            Work::Eggs(id) => {
                if let Some(n) = self.nests.iter().position(|n| n.id == id) {
                    // (its mother finds it gone, as when the eggs are eaten)
                    self.nests.remove(n);
                    s.nest_gives(true);
                }
            }
            Work::Barricade(b, k) | Work::Reinforce(b, k) | Work::Dismantle(b, k) | Work::Bash(b, k) => self.door_done(s, c, j.work, b, k),
            Work::Make(k) => self.made(s, c, k),
        }
    }

    fn make(&mut self, s: &mut Spy, c: &Creature, k: Craft) {
        if let Err(why) = s.kit.can_make(k, s.bandages) {
            s.note(why);
            s.cue("ui_error", 0.3);
            return;
        }
        if k == Craft::Fire {
            let Some((x, y)) = self.fire_place(s, c) else {
                s.note("Too close to the wall.");
                return;
            };
            if !self.terrain.is_land(x, y) || self.terrain.depth_at(x, y) > 0.02 || self.wall_between(c.x, c.y, x, y) {
                s.note("Not there.");
                return;
            }
            if self.weather == Weather::Monsoon && !self.indoors(x, y) {
                s.note("Too wet out here for a fire.");
                return;
            }
        }
        s.kit.start(Work::Make(k), if k == Craft::Bow { 4.0 } else { 2.0 } * if s.kit.bag.is_some() { super::poach::DEFT } else { 1.0 });
        s.cue("craft_item", 0.6);
    }

    fn before_him(s: &Spy, c: &Creature) -> (f32, f32) {
        (c.x + s.aim.cos() * 22.0, c.y + s.aim.sin() * 22.0)
    }

    fn made(&mut self, s: &mut Spy, c: &Creature, k: Craft) {
        let cost = k.what().1;
        if s.kit.can_make(k, s.bandages).is_err() {
            return;
        }
        s.kit.twigs -= cost[0];
        s.kit.stones -= cost[1];
        s.kit.herbs -= cost[2];
        let (x, y) = Self::before_him(s, c);
        match k {
            Craft::Fire => {
                let (x, y) = self.fire_place(s, c).unwrap_or((x, y));
                s.kit.fires.push(Fire::lit(x, y));
                s.cue("fire_light", 0.8);
            }
            Craft::Bow => {
                s.kit.bow = true;
                s.note("A bow. It is silent, and good only for small game.");
            }
            // (the Poacher makes two at a time)
            Craft::Arrow => s.kit.arrows = (s.kit.arrows + if s.kit.bag.is_some() { 2 } else { 1 }).min(s.kit.most(Find::Arrow)),
            Craft::Snare => s.kit.bag.iter_mut().for_each(|g| g.snares += 1),
            Craft::Bandage => s.bandages += 1,
            Craft::Charger => {}
        }
    }

    /// Lets an arrow go, with this chance of being critical if it hits.
    pub(super) fn loose(&mut self, s: &mut Spy, c: &Creature, o: &Orders, crit: f32) {
        if s.kit.arrows == 0 {
            s.note("No arrows. One takes a stick and a flint.");
            s.cue("ui_error", 0.3);
            s.kit.bow_cd = 0.4;
            return;
        }
        s.kit.arrows -= 1;
        s.kit.bow_cd = BOW_GAP;
        let far = o.look.map_or(BOW_RANGE, |l| dist(l.0, l.1, c.x, c.y)).clamp(30.0, BOW_RANGE);
        let shaky = if s.stance == Stance::Standing { 1.0 } else { 0.6 } * if s.aiming || crit >= 1.0 { 0.5 } else { 1.0 } * if c.speed_now > 4.0 { 2.0 } else { 1.0 };
        let a = s.aim + normal(&mut self.rng, 0.0, 0.02 * shaky * s.kit.shake());
        let (mut end, mut wall, mut hit) = self.ray(c, a, far);
        if let Some((_, d)) = self.cam_in_way(c, a, end) {
            (end, wall, hit) = (d, true, None);
        }
        let to = (c.x + a.cos() * end, c.y + a.sin() * end);
        let (id, keen) = (hit.map(|j| self.creatures[j].id), self.rng.chance(crit));
        s.aimed = 0.0;
        s.kit.flights.push(Flight { from: (c.x, c.y), to, t: 0.0, secs: end / 620.0, what: if keen { Thrown::Keen(id, wall) } else { Thrown::Arrow(id, wall) } });
        s.cue("bow_fire", 0.6);
    }

    /// Bow and machete.
    fn arms(&mut self, s: &mut Spy, c: &mut Creature, o: &Orders, dt: f32) {
        if s.swimming && !s.kit.asleep && (o.fire || o.dodge || o.reload) {
            s.note("Not while swimming. Only the machete works: V or middle click.");
        }
        if s.kit.asleep || s.dodge_t > 0.0 || s.up_t > 0.0 || s.bandage_t > 0.0 {
            return;
        }
        // (in the kata both hands are on the machete)
        let whirls = s.kit.blades.map_or(false, |b| b.kata.is_some());
        if !whirls && s.tool == Tool::Bow && !s.swimming && o.fire && s.kit.bow_cd <= 0.0 && s.shot_cd <= 0.0 {
            self.loose(s, c, o, CRIT);
        }
        if s.kit.blades.is_some() && self.poacher_blade(s, c, o, dt) {
            return;
        }
        if o.machete && s.kit.blade_cd <= 0.0 && s.kit.job.is_none() {
            s.kit.blade_cd = if s.swimming { BLADE_GAP_WET } else { BLADE_GAP };
            s.kit.swung = 0.0;
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, BLADE_REACH + 60.0, &mut near);
            let hit = near.iter().map(|&j| j as usize).filter(|&j| {
                let q = &self.creatures[j];
                let d = dist(q.x, q.y, c.x, c.y) - q.radius();
                q.alive && q.id != s.id && d < BLADE_REACH && (d < 4.0 || turn_between((q.y - c.y).atan2(q.x - c.x), s.aim).abs() < 1.1) && !self.wall_between(c.x, c.y, q.x, q.y)
            }).min_by(|&a, &b| dist(self.creatures[a].x, self.creatures[a].y, c.x, c.y).total_cmp(&dist(self.creatures[b].x, self.creatures[b].y, c.x, c.y)));
            if let Some(j) = hit {
                s.cue("machete_hit", 0.8);
                let a = s.aim;
                self.shoot(s, c, j, BLADE_HURTS, a, false, Hit::Blade);
                self.jolts(s, j);
                self.hunt_shot(j);
                s.kit.reek = s.kit.reek.max(30.0);
            } else if self.meat_at(c.x, c.y).is_some() && !s.moving && !s.swimming {
                if s.kit.raw_room() == 0 {
                    s.note("You can't carry more food.");
                } else {
                    s.kit.start(Work::Butcher, 3.0);
                    s.cue("machete_butcher", 0.7);
                }
            } else {
                s.cue("machete_swing", 0.6);
            }
        }
    }

    /// A stroke of the blade that lands breaks off the bite or blow that animal is winding up for*, unless it is bigger than a grown
    /// Utahraptor* (or a hunter killer, which is). The bite is spent: it has to wait as long as after any other before the next.
    pub(super) fn jolts(&mut self, s: &mut Spy, j: usize) {
        let q = self.creatures[j];
        if !q.alive || self.is_killer(q.id) || self.is_a_man(q.id) || q.radius() > JOLTS || !s.strikes.iter().any(|k| k.0 == q.id) {
            return;
        }
        s.strikes.retain(|k| k.0 != q.id);
        self.creatures[j].attack_cd = q.attack_cd.max(JOLTED);
        s.jolted = Some((q.x, q.y, 0.0));
    }

    /// While he is at a nest: its mother goes for him if she is near and sees him, and so does any other grown one of a kind that
    /// can hurt him. Asleep she may wake.
    fn robbed(&mut self, s: &Spy, c: &Creature, id: u32) {
        if let Some((sp, mother)) = self.nests.iter().find(|n| n.id == id).map(|n| (n.sp, n.mother)) {
            self.robs(s, c, sp, mother);
        }
    }

    fn robs(&mut self, s: &Spy, c: &Creature, sp: usize, mother: u32) {
        for j in 0..self.creatures.len() {
            let mut q = self.creatures[j];
            let hers = q.id == mother;
            if !q.alive || q.id == s.id || q.sp != sp || !(hers || ((q.is_carn() || armoured(&q)) && q.growth() >= 0.7)) || dist(q.x, q.y, c.x, c.y) > if hers { NEST_WATCHED } else { NEST_WATCHED * 0.5 } || q.irate_at == Some(s.id) {
                continue;
            }
            if q.state == State::Sleeping {
                if !hers || !self.rng.chance(0.1 + 0.04 * q.stat(ALE)) {
                    continue;
                }
            } else if self.view_of(&q, c) <= 0.0 {
                continue;
            }
            self.startled(&mut q);
            self.enrage(&mut q, c);
            self.creatures[j] = q;
        }
    }

    /// A carcass with meat on it within reach.
    pub(super) fn meat_at(&self, x: f32, y: f32) -> Option<usize> {
        self.carcasses.iter().position(|q| q.meat >= 12.0 && dist(q.x, q.y, x, y) < REACH + SPECIES[q.sp].base_radius * q.scale.max(0.5))
    }

    fn at_hand(&self, s: &Spy, x: f32, y: f32) -> Option<Hand> {
        let k = &s.kit;
        let near = |a: f32, b: f32, r: f32| dist(a, b, x, y) < r && !self.wall_between(a, b, x, y);
        if let Some(i) = self.cam_at_hand(s).filter(|_| dist(x, y, s.x, s.y) < 1.0) {
            return Some(Hand::Cam(i));
        }
        if let Some(e) = self.egg_at(s, x, y) {
            return Some(Hand::Egg(e.id));
        }
        if let Some(i) = k.fires.iter().position(|f| near(f.x, f.y, FIRE_NEAR)) {
            let f = &k.fires[i];
            if f.left <= 0.0 {
                return (k.twigs >= 3).then_some(Hand::Relight(i));
            }
            if f.cook <= 0.0 && (k.raw > 0 || (k.dirty && k.flask > 0)) {
                return Some(Hand::Cook(i));
            }
            if f.left < FIRE_LASTS - TWIG_ADDS * 0.5 && k.twigs > 0 {
                return Some(Hand::Feed(i));
            }
        }
        let water = |r: f32| (0..8).any(|a| { let a = a as f32 * std::f32::consts::FRAC_PI_4; self.drinkable_at(x + a.cos() * r, y + a.sin() * r) });
        if k.flask < FLASK && (self.drinkable_at(x, y) || water(24.0)) {
            return Some(Hand::Fill);
        }
        // (a big enough one that he is looking at, from just outside its crown inwards: the one most in front of him)
        let mut tree: Option<(f32, usize)> = None;
        self.tree_grid.any(x, y, 90.0, |i| {
            let t = &self.trees[i];
            let d = dist(t.x, t.y, x, y);
            let off = if d < 8.0 { 0.0 } else { turn_between((t.y - y).atan2(t.x - x), s.aim).abs() };
            let score = off + d / 60.0;
            if t.r >= CLIMBABLE && d < t.r + 12.0 && off < if d < t.r { 1.2 } else { 0.8 } && tree.map_or(true, |b| score < b.0) && !self.wall_between(t.x, t.y, x, y) {
                tree = Some((score, i));
            }
            false
        });
        tree.filter(|_| !s.swimming).map(|t| Hand::Climb(t.1))
    }

    /// Where the thing is that E would act on.
    pub(super) fn at_hand_place(&self, s: &Spy, x: f32, y: f32) -> Option<(f32, f32)> {
        let k = &s.kit;
        Some(match self.at_hand(s, x, y)? {
            Hand::Cook(i) | Hand::Feed(i) | Hand::Relight(i) => (k.fires[i].x, k.fires[i].y),
            Hand::Climb(i) => (self.trees[i].x, self.trees[i].y),
            Hand::Cam(i) => { let q = self.hunt.as_ref()?.cams.get(i)?; (q.x, q.y) }
            Hand::Egg(_) => self.egg_at(s, x, y).map(|e| (e.x, e.y))?,
            Hand::Fill => return None,
        })
    }

    /// Picks up the sticks, flints, River Reeds and arrows within reach, as many as he has room for.
    pub(in crate::sim) fn gather(&self, s: &mut Spy) {
        if !s.kit.loot.iter().any(|l| dist(l.x, l.y, s.x, s.y) < REACH) {
            return;
        }
        for what in [Find::Twig, Find::Stone, Find::Herb, Find::Arrow] {
            let mut n = 0;
            let mut j = 0;
            while j < s.kit.loot.len() {
                let l = s.kit.loot[j];
                let (have, most, _, _) = s.kit.store(what);
                if l.what == what && *have < most && dist(l.x, l.y, s.x, s.y) < REACH && !self.wall_between(l.x, l.y, s.x, s.y) {
                    *have += 1;
                    n += 1;
                    s.kit.loot.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            if n > 0 {
                let (have, most, name, cue) = s.kit.store(what);
                let line = format!("{n} {name}{} ({} of {most})", if n == 1 { "" } else { "s" }, *have);
                s.cue(cue, 0.6);
                s.note(line);
            }
        }
    }

    fn lend_hand(&mut self, s: &mut Spy, c: &mut Creature, h: Hand) {
        match h {
            Hand::Cook(i) => {
                s.kit.fires[i].cook = COOK_SECS;
                s.note("Stay by the fire while it cooks.");
            }
            Hand::Feed(i) => {
                s.kit.twigs -= 1;
                s.kit.fires[i].left = (s.kit.fires[i].left + TWIG_ADDS).min(FIRE_LASTS);
                s.cue("fire_light", 0.4);
            }
            Hand::Relight(i) => {
                let f = s.kit.fires[i];
                if self.weather == Weather::Monsoon && !self.indoors(f.x, f.y) {
                    s.note("Too wet out here for a fire.");
                    return;
                }
                s.kit.twigs -= 3;
                s.kit.fires[i].left = FIRE_LASTS;
                s.cue("fire_light", 0.8);
            }
            Hand::Fill => s.kit.start(Work::Fill, 2.0),
            Hand::Egg(id) => {
                s.kit.start(Work::Egg(id), super::poach::EGG_SECS);
                s.cue("nest_dismantle", 0.7);
            }
            Hand::Cam(i) => s.kit.start(Work::Cam(i), killer::CAM_SECS),
            Hand::Climb(i) => {
                (c.x, c.y) = (self.trees[i].x, self.trees[i].y);
                s.kit.up = Some(Climb { tree: i, t: 0.0, down: false });
                s.stance = Stance::Standing;
                s.cue("grapple_throw", 0.7);
                s.cue("spy_climb_strain", 0.7);
            }
        }
    }

    /// L held: he winds the headlamp's crank, both hands busy and standing still. It whirrs, and hunters come to see: the walls of
    /// a room keep some of that in, and more with every way out shut.
    pub(in crate::sim) fn crank(&mut self, s: &mut Spy, c: &Creature, o: &Orders, dt: f32) {
        let busy = s.moving || s.swimming || s.dodge_t > 0.0 || s.up_t > 0.0 || s.bandage_t > 0.0 || s.reload_t > 0.0 || s.scan_t > 0.0 || s.kit.asleep || s.kit.job.is_some();
        let other = o.fire || o.aim || o.dodge || o.machete || o.scan || o.interact || o.hold || o.reload || o.bandage || o.eat || o.drink;
        let was = s.kit.winding;
        s.kit.winding = o.wind && !busy && !other && s.hurt >= 0.1 && s.kit.lamp < 1.0;
        if !s.kit.winding {
            if was && s.kit.lamp >= 1.0 {
                s.note("The headlamp is full.");
            }
            return;
        }
        s.kit.lamp = (s.kit.lamp + dt * HOUR / WIND_SECS / LAMP_LASTS).min(1.0);
        let room = self.nav.as_ref().and_then(|n| n.room_at(c.x, c.y));
        let shut = room.map_or(false, |r| self.outlets(&s.kit.air.open, r).is_empty());
        let loud = CRANK_LOUD * if shut { SHUT_IN } else { 1.0 };
        s.kit.sounds(loud, 0.2);
        // (the time to the next noise is kept from one go to the next: short goes are no quieter)
        s.kit.crank_t -= dt;
        if s.kit.crank_t <= 0.0 {
            s.kit.crank_t = CRANK_EVERY;
            self.hunters_hear(c.x, c.y, loud);
        }
    }

    /// F held at a campfire: he carries fire from it into the brush.
    fn torch(&mut self, s: &mut Spy, c: &Creature, dt: f32) {
        let Some(Undo::Douse(i)) = self.to_undo(s, c.x, c.y) else { return };
        let (was, f) = (s.kit.torch_t, s.kit.fires[i]);
        s.kit.torch_t += dt;
        if was > wildfire::TORCH_SECS || s.kit.torch_t < wildfire::TORCH_SECS {
            return;
        }
        s.kit.torch_t = wildfire::TORCH_SECS + 1.0;
        if self.indoors(f.x, f.y) {
            s.note("Not in here.");
        } else if self.weather == Weather::Monsoon {
            s.note("Nothing will catch in this rain.");
        } else if self.start_fire(f.x, f.y, wildfire::TORCH_REACH) {
            s.cue("fire_light", 1.0);
            s.note("The brush is alight. Run!");
        } else {
            s.note("Nothing here will catch: too damp, or too bare.");
        }
    }

    fn to_undo(&self, s: &Spy, x: f32, y: f32) -> Option<Undo> {
        if let Some(i) = s.bag().filter(|g| g.snares < super::poach::MOST_SNARES).and_then(|g| g.laid.iter().position(|t| dist(t.x, t.y, x, y) < REACH && !self.wall_between(t.x, t.y, x, y))) {
            return Some(Undo::Snare(i));
        }
        if let Some(i) = s.kit.fires.iter().position(|f| dist(f.x, f.y, x, y) < FIRE_NEAR && !self.wall_between(f.x, f.y, x, y)) {
            return Some(if s.kit.fires[i].left > 0.0 { Undo::Douse(i) } else { Undo::Stones(i) });
        }
        if let Some(n) = self.nests.iter().find(|n| dist(n.x, n.y, x, y) < 48.0 && !self.wall_between(n.x, n.y, x, y)) {
            return Some(Undo::Eggs(n.id));
        }
        self.colonies.iter().position(|k| dist(k.x, k.y, x, y) < 48.0 && !self.wall_between(k.x, k.y, x, y)).map(Undo::Den)
    }

    /// The things here that E would act on: where, how wide, and what to call them.
    pub(super) fn kit_focus(&self, s: &Spy) -> Option<(Vec<(f32, f32, f32)>, &'static str)> {
        if s.kit.asleep || s.kit.job.is_some() || s.kit.up.is_some() {
            return None;
        }
        let k = &s.kit;
        Some(match self.at_hand(s, s.x, s.y)? {
            Hand::Cook(i) => (vec![(k.fires[i].x, k.fires[i].y, 18.0)], "Cook"),
            Hand::Feed(i) => (vec![(k.fires[i].x, k.fires[i].y, 18.0)], "Add a stick"),
            Hand::Relight(i) => (vec![(k.fires[i].x, k.fires[i].y, 18.0)], "Relight"),
            Hand::Fill => return None,
            Hand::Egg(_) => { let e = self.egg_at(s, s.x, s.y)?; (vec![(e.x, e.y, 13.0)], "Glowing egg") }
            Hand::Cam(i) => { let q = self.hunt.as_ref()?.cams.get(i)?; (vec![(q.x, q.y, 12.0)], "Trail cam") }
            Hand::Climb(i) => (vec![(self.trees[i].x, self.trees[i].y, self.trees[i].r * 0.75)], "Climb"),
        })
    }

    /// What E and F would do here, for the screen.
    pub(super) fn kit_prompt(&self, s: &Spy) -> Option<String> {
        if s.kit.asleep || s.kit.job.is_some() {
            return None;
        }
        if s.kit.up.is_some() {
            return s.kit.aloft().then(|| "[E] Climb down".into());
        }
        let e = self.at_hand(s, s.x, s.y).map(|h| match h {
            Hand::Cook(_) => match (s.kit.raw > 0, s.kit.dirty && s.kit.flask > 0) {
                (true, true) => "[E] Cook the meat and boil the water".into(),
                (true, false) => "[E] Cook the meat".into(),
                _ => "[E] Boil the water".into(),
            },
            Hand::Feed(_) => "[E] Add a stick".into(),
            Hand::Relight(_) => "[E] Relight it (3 sticks)".into(),
            Hand::Fill => "[E] Fill the flask".into(),
            Hand::Egg(_) => "[E] Take the glowing egg".into(),
            Hand::Cam(_) => "[E] Disable the trail cam (2 seconds)".into(),
            Hand::Climb(_) => "[E] Climb the tree (takes food and water)".into(),
        });
        let f = self.to_undo(s, s.x, s.y).map(|u| match u {
            Undo::Douse(_) if self.wild.off || self.indoors(s.x, s.y) => DOUSES,
            Undo::Douse(_) => DOUSES_OR_LIGHTS,
            Undo::Snare(_) => "[F] Take the snare up",
            Undo::Stones(_) => "[F] Take the flint back",
            Undo::Den(_) => "[F] Take the lair apart (sticks)",
            Undo::Eggs(_) => "[F] Take the nest apart (eggs and sticks)",
        });
        let meat = self.meat_at(s.x, s.y).map(|k| if self.carcasses[k].charred { "[Middle click] Cut cooked meat" } else { "[Middle click] Cut meat" });
        let all: Vec<String> = e.into_iter().chain(f.map(String::from)).chain(meat.map(String::from)).collect();
        (!all.is_empty()).then(|| all.join("    "))
    }

    // ---------------------------------------------------------------- the stars

    /// Whether he can take his place from the stars now, and if not, why.
    pub fn stars_out(&self) -> Result<(), &'static str> {
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none()) else { return Err("") };
        if s.kit.asleep || s.swimming || s.moving {
            Err("Stand still to use the sextant.")
        } else if self.indoors(s.x, s.y) {
            Err("No stars in here.")
        } else if self.weather == Weather::Monsoon {
            Err("Cloud and rain hide the stars.")
        } else if sleep::night_depth(self.time_of_day()) < 0.7 {
            Err("The stars aren't out yet.")
        } else {
            Ok(())
        }
    }

    /// How much a high place sharpens a sighting: 1 at sea level, less the higher he is.
    pub fn sharpness(&self) -> f32 {
        let Some(s) = &self.spy else { return 1.0 };
        let high = (self.terrain.height_at(s.x, s.y) / self.terrain.height_at(s.hilltop.0, s.hilltop.1).max(1.0)).clamp(0.0, 1.0) + if s.kit.aloft() { 0.2 } else { 0.0 };
        1.0 - 0.6 * high.min(1.0)
    }

    /// Marks on his map where two stars put him, `miss` (each about -1 to 1) being how far he was off with each, and
    /// `off` how far off the scanner's dial was (radians).
    pub fn take_fix(&mut self, miss: (f32, f32), off: f32) {
        let sharp = self.sharpness();
        let k = 1300.0 * sharp;
        let Some(s) = self.spy.as_mut() else { return };
        // (even a perfect sighting is only as good as the instrument)
        let r = 90.0 + 160.0 * sharp + k * miss.0.hypot(miss.1);
        let (x, y) = (s.x + miss.0 * k, s.y + miss.1 * k);
        let bearing = (!s.shard.taken).then(|| (s.shard.y - s.y).atan2(s.shard.x - s.x) + off);
        s.kit.fixes.push(Fix { x, y, r, bearing });
        if s.kit.fixes.len() > 4 {
            s.kit.fixes.remove(0);
        }
        s.cue("locator_lock", 0.7);
        s.note(format!("The stars put you near map square {}.", square(x, y)));
    }

    // ---------------------------------------------------------------- sounds that go on

    /// What should be sounding round him: name, place and reach (None: in his ear), loudness.
    pub fn spy_loops(&self) -> Vec<(&'static str, Option<(f32, f32, f32)>, f32)> {
        let Some(s) = self.spy.as_ref().filter(|s| s.end.is_none()) else { return Vec::new() };
        let mut v = Vec::new();
        if s.shard.found && !s.shard.taken {
            v.push(("shard_hum_loop", Some((s.shard.x, s.shard.y, 300.0)), 0.5));
        }
        for f in s.kit.fires.iter().filter(|f| f.left > 0.0).take(2) {
            v.push(("fire_loop", Some((f.x, f.y, 600.0)), 0.6));
            if f.cook > 0.0 {
                v.push((if s.kit.raw > 0 { "cook_loop" } else { "boil_loop" }, Some((f.x, f.y, 400.0)), 0.6));
            }
        }
        if let Some(q) = self.wild.nearest(s.x, s.y, 900.0) {
            v.push(("fire_loop", Some((q.0, q.1, 1200.0)), 1.0));
        }
        match s.kit.job.map(|j| j.work) {
            Some(Work::Barricade(..)) => v.push(("barricade_build_loop", None, 0.7)),
            Some(Work::Reinforce(..)) => v.push(("reinforce_loop", None, 0.7)),
            Some(Work::Dismantle(..)) => v.push(("dismantle_loop", None, 0.7)),
            _ => {}
        }
        if s.kit.winding {
            v.push(("crank_loop", None, 0.7));
        }
        if let Some(q) = s.kit.clouds.first() {
            v.push(("smoke_cloud_loop", Some((q.x, q.y, 500.0)), 0.5));
        }
        if s.kit.aloft() {
            v.push(("spy_treetop_loop", None, 0.35));
        }
        if s.health < 30.0 {
            v.push(("spy_heartbeat_loop", None, 0.5));
        }
        if let Some(b) = s.boat.filter(|b| b.air) {
            let (x, y) = s.hilltop;
            v.push(("flare_loop", Some((x, y, 500.0)), 0.5));
            if self.time > b.comes - BOAT_SAIL {
                let near = dist(s.x, s.y, x, y) < 900.0;
                v.push((if near { "heli_near_loop" } else { "heli_far_loop" }, Some((x, y, 5000.0)), 0.8));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wood he has picked clean has most of its twigs back after a day, and there are never more than at first.
    /// (Taken over six islands: the richest place is rich partly by luck, so on one alone it may well come back poorer.)
    #[test]
    fn twigs_come_back() {
        let (mut were, mut are) = (0, 0);
        for seed in 1..=6 {
            let mut w = World::new(seed);
            assert!(w.land_spy());
            let (x, y) = {
                let s = w.spy.as_ref().unwrap();
                // (the richest place well away from him)
                let far = |l: &&Loot| l.what == Find::Twig && dist(l.x, l.y, s.x, s.y) > 3000.0;
                let around = |a: &Loot| s.kit.loot.iter().filter(|l| l.what == Find::Twig && dist(l.x, l.y, a.x, a.y) < 1200.0).count();
                s.kit.loot.iter().filter(far).max_by_key(|a| around(a)).map(|l| (l.x, l.y)).unwrap()
            };
            let count = |w: &World, r: f32| w.spy.as_ref().unwrap().kit.loot.iter().filter(|l| l.what == Find::Twig && dist(l.x, l.y, x, y) < r).count();
            let (all, before) = (count(&w, 1e9), count(&w, 1200.0));
            w.spy.as_mut().unwrap().kit.loot.retain(|l| l.what != Find::Twig || dist(l.x, l.y, x, y) >= 1200.0);
            let mut seen = Vec::new();
            for k in 1..=108000 {
                w.litter(1.0 / 60.0);
                if k % 27000 == 0 {
                    seen.push(count(&w, 1200.0));
                }
            }
            println!("{before} twigs, then none, and every 6 hours after: {seen:?}; on the island {all} and {}", count(&w, 1e9));
            assert!(count(&w, 1e9) <= all.max(TWIGS));
            were += before;
            are += seen[3];
        }
        assert!(are * 20 > were * 11, "{are} of {were}");
    }
}
