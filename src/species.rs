// Species table: every number here is copied from SPECIES_DEF in the original HTML
// (evidence ev_d8e3f0df...). Colours are kept as the species identity colours.

use crate::terrain::Biome;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diet {
    Herb,
    Omni,
    Carn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    EarlyRains,
    HighWet,
    Bloom,
    DrySpell,
}

impl Season {
    /// Original SEASONS (L338-343): a 12-day year of four 3-day seasons in this order.
    pub const CYCLE: [Season; 4] = [Season::Bloom, Season::HighWet, Season::DrySpell, Season::EarlyRains];
    pub fn name(self) -> &'static str {
        match self {
            Season::EarlyRains => "Early Rains",
            Season::HighWet => "High Wet",
            Season::Bloom => "Bloom",
            Season::DrySpell => "Dry Migration",
        }
    }
    /// Original regrowMult (L339-342).
    pub fn regrow_mult(self) -> f32 {
        match self {
            Season::Bloom => 1.35,
            Season::HighWet => 1.25,
            Season::DrySpell => 0.72,
            Season::EarlyRains => 1.18,
        }
    }
    /// Original rainBias (L339-342): chance a weather change brings monsoon.
    pub fn rain_bias(self) -> f32 {
        match self {
            Season::Bloom => 0.25,
            Season::HighWet => 0.65,
            Season::DrySpell => 0.05,
            Season::EarlyRains => 0.45,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    Dryosaurus,
    Parasaurolophus,
    Ankylosaurus,
    Brachiosaurus,
    Oviraptor,
    Deinonychus,
    Baryonyx,
    Trex,
    Utahraptor,
    Troodon,
    Velociraptor,
    Psittacosaurus,
    Triceratops,
    Protoceratops,
    Struthiomimus,
    Deinosuchus,
    Stegosaurus,
    Pachycephalosaurus,
    Carnotaurus,
}

pub struct SpeciesDef {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub diet: Diet,
    pub color: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    pub scent: (u8, u8, u8, f32),
    pub base_radius: f32,
    pub max_speed: f32,
    pub max_health: f32,
    /// Body mass of a full-grown adult of average build, kg (rounded estimates in the range of published
    /// ones). An individual's own mass follows from its size: see Creature::mass.
    pub mass: f32,
    /// How intimidating the kind is by nature, 1-10: teeth, horns, claws, bearing. An individual's
    /// Hardiness and Strength, its growth and its health move it up or down: see Creature::fear.
    pub fearsome: f32,
    pub hunger_burn: f32,
    pub thirst_burn: f32,
    pub move_cost_mult: f32,
    pub vision: f32,
    pub initial_count: usize,
    pub growth_time: f32,
    pub breed_min_age: f32,
    pub breed_max_age: f32,
    pub lifespan: f32,
    pub mating_call_range: f32,
    pub breed_seasons: &'static [Season],
    pub preferred: &'static [Biome],
    pub solitary: bool,
    pub territorial_radius: f32,
    pub temperament: f32,
    pub clutch_size: usize,
    pub body: Body,
}

/// Life is stretched so an average lifespan is about one real hour at x1 speed
/// (original mean lifespan 1490 s x 2.4 = 3576 s). Growth and breeding ages scale with it.
pub const LIFE_SCALE: f32 = 2.4;
/// Lives (and breeding years) three times as long as that: about 3 real hours, or six of the island's days. (It was
/// half as long again; doubled with the 30-minute day, 22 Dec 2026, so that a life spans several days and seasons.)
pub const LIFESPAN_BOOST: f32 = 3.0;
/// Growing up is stretched further, so that most young spend at least one night beside their parents.
pub const CHILDHOOD: f32 = 3.5;

impl SpeciesDef {
    pub fn lifespan_s(&self) -> f32 {
        self.lifespan * LIFE_SCALE * LIFESPAN_BOOST
    }
    pub fn growth_s(&self) -> f32 {
        self.growth_time * LIFE_SCALE * CHILDHOOD
    }
    pub fn breed_min_s(&self) -> f32 {
        self.breed_min_age * LIFE_SCALE * CHILDHOOD
    }
    pub fn breed_max_s(&self) -> f32 {
        self.breed_max_age * LIFE_SCALE * LIFESPAN_BOOST
    }
}

use Biome::*;
use Season::*;

/// Number of species (the original's eight plus Utahraptor, Troodon, Velociraptor and Psittacosaurus,
/// added at the person's request, wave 2's Triceratops, Protoceratops, Struthiomimus and Deinosuchus, and
/// wave 3's Stegosaurus, Pachycephalosaurus and Carnotaurus).
pub const NSP: usize = 19;

pub const SPECIES: [SpeciesDef; NSP] = [
    SpeciesDef {
        id: "dryosaurus", name: "Dryosaurus", role: "Small Drift Herbivore", diet: Diet::Herb,
        color: (0xa3, 0xb8, 0x6c), accent: (0x6d, 0x7f, 0x3e), scent: (163, 184, 108, 0.48),
        base_radius: 8.0, max_speed: 69.0, max_health: 58.0, mass: 80.0, fearsome: 2.0, hunger_burn: 0.28, thirst_burn: 0.25,
        move_cost_mult: 0.34, vision: 255.0, initial_count: 52,
        growth_time: 90.0, breed_min_age: 90.0, breed_max_age: 820.0, lifespan: 1020.0,
        mating_call_range: 4600.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains],
        // (a clutch is 3 eggs plus up to 3 more when food is plentiful: see clutch_extra)
        solitary: false, territorial_radius: 42.0, temperament: 0.14, clutch_size: 3, body: Body::Dryosaurus,
    },
    SpeciesDef {
        id: "parasaurolophus", name: "Parasaurolophus", role: "Migratory Herd Herbivore", diet: Diet::Herb,
        color: (0x4e, 0xa8, 0x9b), accent: (0x2b, 0x6b, 0x62), scent: (78, 168, 155, 0.5),
        base_radius: 13.5, max_speed: 54.0, max_health: 136.0, mass: 2600.0, fearsome: 3.5, hunger_burn: 0.24, thirst_burn: 0.22,
        move_cost_mult: 0.34, vision: 250.0, initial_count: 48,
        growth_time: 120.0, breed_min_age: 120.0, breed_max_age: 1050.0, lifespan: 1300.0,
        mating_call_range: 4800.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[River, Coast, Plains],
        // (a clutch is 3 eggs plus up to 2 more when food is plentiful: see clutch_extra)
        solitary: false, territorial_radius: 56.0, temperament: 0.18, clutch_size: 3, body: Body::Parasaurolophus,
    },
    SpeciesDef {
        id: "ankylosaurus", name: "Ankylosaurus", role: "Solitary Armored Browser", diet: Diet::Herb,
        color: (0x82, 0x8a, 0x94), accent: (0xd9, 0x9a, 0x3c), scent: (217, 154, 60, 0.45),
        // max_health raised from the original 295 (the person asked for tougher Ankylosaurus)
        base_radius: 14.5, max_speed: 39.0, max_health: 420.0, mass: 5000.0, fearsome: 7.0, hunger_burn: 0.10, thirst_burn: 0.10,
        move_cost_mult: 0.20, vision: 230.0, initial_count: 24,
        growth_time: 135.0, breed_min_age: 135.0, breed_max_age: 1350.0, lifespan: 1650.0,
        mating_call_range: 22000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Highlands, Plains],
        solitary: true, territorial_radius: 145.0, temperament: 0.55, clutch_size: 2, body: Body::Ankylosaurus,
    },
    SpeciesDef {
        id: "brachiosaurus", name: "Brachiosaurus", role: "Mega-Herbivore Pod", diet: Diet::Herb,
        color: (0x7d, 0x99, 0x68), accent: (0x4d, 0x63, 0x3d), scent: (125, 153, 104, 0.5),
        base_radius: 24.0, max_speed: 30.0, max_health: 560.0, mass: 35000.0, fearsome: 4.0, hunger_burn: 0.16, thirst_burn: 0.15,
        move_cost_mult: 0.26, vision: 310.0, initial_count: 16,
        growth_time: 165.0, breed_min_age: 165.0, breed_max_age: 1650.0, lifespan: 2050.0,
        mating_call_range: 10500.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Jungle, Highlands, Plains],
        solitary: false, territorial_radius: 96.0, temperament: 0.15, clutch_size: 2, body: Body::Brachiosaurus,
    },
    SpeciesDef {
        id: "oviraptor", name: "Oviraptor", role: "Solitary Nest Raider", diet: Diet::Omni,
        color: (0xdf, 0x7b, 0x42), accent: (0xf5, 0xc4, 0x51), scent: (245, 196, 81, 0.5),
        // max_speed raised from the original 74 (the person asked for much faster Oviraptor)
        base_radius: 7.5, max_speed: 112.0, max_health: 112.0, mass: 33.0, fearsome: 3.0, hunger_burn: 0.34, thirst_burn: 0.11,
        move_cost_mult: 0.22, vision: 305.0, initial_count: 28,
        growth_time: 85.0, breed_min_age: 85.0, breed_max_age: 860.0, lifespan: 1060.0,
        mating_call_range: 10500.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains, Highlands, Coast],
        solitary: true, territorial_radius: 95.0, temperament: 0.42, clutch_size: 4, body: Body::Oviraptor,
    },
    SpeciesDef {
        id: "deinonychus", name: "Deinonychus", role: "Coordinated Pack Stalker", diet: Diet::Carn,
        color: (0x3c, 0x94, 0x72), accent: (0xe8, 0xad, 0x3c), scent: (232, 173, 60, 0.5),
        base_radius: 10.0, max_speed: 94.0, max_health: 120.0, mass: 75.0, fearsome: 5.0, hunger_burn: 0.15, thirst_burn: 0.17,
        move_cost_mult: 0.30, vision: 390.0, initial_count: 48,
        growth_time: 110.0, breed_min_age: 110.0, breed_max_age: 1080.0, lifespan: 1320.0,
        mating_call_range: 9200.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Jungle, Plains],
        solitary: false, territorial_radius: 68.0, temperament: 0.36, clutch_size: 2, body: Body::Deinonychus,
    },
    SpeciesDef {
        id: "baryonyx", name: "Baryonyx", role: "Territorial River Ambush", diet: Diet::Carn,
        color: (0x2b, 0x70, 0x76), accent: (0x90, 0xad, 0x7e), scent: (43, 112, 118, 0.5),
        base_radius: 15.0, max_speed: 60.0, max_health: 245.0, mass: 1700.0, fearsome: 6.5, hunger_burn: 0.09, thirst_burn: 0.08,
        move_cost_mult: 0.20, vision: 360.0, initial_count: 16,
        growth_time: 130.0, breed_min_age: 130.0, breed_max_age: 1320.0, lifespan: 1620.0,
        mating_call_range: 12500.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[River, Coast],
        solitary: true, territorial_radius: 195.0, temperament: 0.62, clutch_size: 2, body: Body::Baryonyx,
    },
    SpeciesDef {
        id: "trex", name: "Tyrannosaurus rex", role: "Solitary Apex Territorial", diet: Diet::Carn,
        color: (0x99, 0x3d, 0x37), accent: (0x54, 0x24, 0x21), scent: (220, 68, 60, 0.6),
        // max_health raised from the original 470 and top speed from 67, then 71 (the person asked for stronger T. rex, and on 27 Dec 2026 for a slightly faster one)
        base_radius: 21.0, max_speed: 75.0, max_health: 640.0, mass: 8000.0, fearsome: 9.0, hunger_burn: 0.075, thirst_burn: 0.095,
        move_cost_mult: 0.20, vision: 470.0, initial_count: 12,
        growth_time: 155.0, breed_min_age: 155.0, breed_max_age: 1550.0, lifespan: 1900.0,
        mating_call_range: 14500.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains, River, Jungle],
        solitary: true, territorial_radius: 280.0, temperament: 0.68, clutch_size: 2, body: Body::Trex,
    },
    // ---- added at the person's request (all values estimated, not from the original)
    SpeciesDef {
        id: "utahraptor", name: "Utahraptor", role: "Loose-Pack Heavy Raptor", diet: Diet::Carn,
        color: (0xa8, 0x6a, 0x3c), accent: (0x3b, 0x2a, 0x22), scent: (190, 110, 60, 0.55),
        base_radius: 13.0, max_speed: 78.0, max_health: 250.0, mass: 350.0, fearsome: 6.5, hunger_burn: 0.12, thirst_burn: 0.14,
        move_cost_mult: 0.28, vision: 400.0, initial_count: 24,
        growth_time: 125.0, breed_min_age: 125.0, breed_max_age: 1200.0, lifespan: 1450.0,
        mating_call_range: 10000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains, Jungle, River],
        solitary: false, territorial_radius: 90.0, temperament: 0.52, clutch_size: 2, body: Body::Utahraptor,
    },
    SpeciesDef {
        id: "troodon", name: "Troodon", role: "Wary Clever Omnivore", diet: Diet::Omni,
        color: (0x9c, 0xa4, 0x8e), accent: (0xe2, 0xcf, 0x7a), scent: (200, 190, 120, 0.4),
        base_radius: 6.5, max_speed: 88.0, max_health: 75.0, mass: 50.0, fearsome: 3.0, hunger_burn: 0.12, thirst_burn: 0.11,
        move_cost_mult: 0.22, vision: 430.0, initial_count: 18,
        growth_time: 80.0, breed_min_age: 80.0, breed_max_age: 820.0, lifespan: 1000.0,
        mating_call_range: 9000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Jungle, Plains, Highlands],
        solitary: true, territorial_radius: 130.0, temperament: 0.18, clutch_size: 2, body: Body::Troodon,
    },
    // the smallest, fastest and most tightly knit pack hunter: quick enough to run down Oviraptor and
    // Troodon (estimated)
    SpeciesDef {
        id: "velociraptor", name: "Velociraptor", role: "Swift Cohesive Pack Hunter", diet: Diet::Carn,
        color: (0xb5, 0x93, 0x5e), accent: (0x3e, 0x52, 0x6e), scent: (200, 160, 100, 0.5),
        base_radius: 6.0, max_speed: 122.0, max_health: 48.0, mass: 15.0, fearsome: 4.0, hunger_burn: 0.115, thirst_burn: 0.13,
        move_cost_mult: 0.24, vision: 400.0, initial_count: 20,
        growth_time: 70.0, breed_min_age: 70.0, breed_max_age: 760.0, lifespan: 920.0,
        mating_call_range: 9000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains, Highlands],
        solitary: false, territorial_radius: 50.0, temperament: 0.32, clutch_size: 2, body: Body::Velociraptor,
    },
    // an abundant, fast-breeding troop browser of the jungle floor and river banks: hides by freezing in
    // the undergrowth and scatters when flushed (estimated)
    SpeciesDef {
        id: "psittacosaurus", name: "Psittacosaurus", role: "Jungle Troop Browser", diet: Diet::Herb,
        color: (0xb3, 0x9c, 0x5c), accent: (0x6e, 0x4b, 0x2a), scent: (180, 160, 95, 0.45),
        base_radius: 6.5, max_speed: 63.0, max_health: 50.0, mass: 20.0, fearsome: 1.8, hunger_burn: 0.26, thirst_burn: 0.22,
        move_cost_mult: 0.3, vision: 235.0, initial_count: 42,
        growth_time: 50.0, breed_min_age: 50.0, breed_max_age: 620.0, lifespan: 760.0,
        mating_call_range: 4200.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Jungle],
        solitary: false, territorial_radius: 34.0, temperament: 0.1, clutch_size: 5, body: Body::Psittacosaurus,
    },
    // ---- wave 2 of the next update (docs/NEXT_UPDATE_PLAN.md; all values estimated)
    // the horned grazer of the open plains: fern prairie and cycads, in herds; a grown one stands and
    // fights with its horns, and is T. rex's chief quarry
    SpeciesDef {
        id: "triceratops", name: "Triceratops", role: "Horned Prairie Herd", diet: Diet::Herb,
        color: (0xb0, 0x7a, 0x44), accent: (0x6e, 0x45, 0x22), scent: (176, 122, 68, 0.5),
        base_radius: 19.0, max_speed: 42.0, max_health: 520.0, mass: 7000.0, fearsome: 7.5, hunger_burn: 0.15, thirst_burn: 0.13,
        move_cost_mult: 0.22, vision: 240.0, initial_count: 24,
        growth_time: 190.0, breed_min_age: 190.0, breed_max_age: 1450.0, lifespan: 1800.0,
        // (one breeding season: a slow-living giant)
        mating_call_range: 9000.0, breed_seasons: &[Bloom, HighWet], preferred: &[Plains],
        solitary: false, territorial_radius: 90.0, temperament: 0.5, clutch_size: 2, body: Body::Triceratops,
    },
    // a sheep-sized horned browser of coastal dunes and dry scrub (the Djadokhta beds, beside Velociraptor
    // and Oviraptor): gets most of its water from tough plants, and stands its ground with its beak
    SpeciesDef {
        id: "protoceratops", name: "Protoceratops", role: "Dune Herd Browser", diet: Diet::Herb,
        color: (0xd2, 0xa8, 0x72), accent: (0x8c, 0x5c, 0x36), scent: (210, 168, 114, 0.45),
        base_radius: 9.0, max_speed: 55.0, max_health: 120.0, mass: 85.0, fearsome: 3.5, hunger_burn: 0.24, thirst_burn: 0.14,
        move_cost_mult: 0.3, vision: 250.0, initial_count: 40,
        growth_time: 70.0, breed_min_age: 70.0, breed_max_age: 760.0, lifespan: 940.0,
        mating_call_range: 5000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Coast, Plains, Highlands],
        solitary: false, territorial_radius: 40.0, temperament: 0.45, clutch_size: 4, body: Body::Protoceratops,
    },
    // the ostrich-mimic: the fastest runner on the island, in loose flocks on the open plains; fruit,
    // seeds, shoots, eggs and small game (estimated)
    SpeciesDef {
        id: "struthiomimus", name: "Struthiomimus", role: "Swift Plains Omnivore", diet: Diet::Omni,
        color: (0xcc, 0xa8, 0x62), accent: (0x6e, 0x55, 0x3a), scent: (204, 168, 98, 0.45),
        base_radius: 9.0, max_speed: 126.0, max_health: 72.0, mass: 150.0, fearsome: 2.5, hunger_burn: 0.32, thirst_burn: 0.16,
        move_cost_mult: 0.22, vision: 400.0, initial_count: 24,
        growth_time: 75.0, breed_min_age: 75.0, breed_max_age: 700.0, lifespan: 860.0,
        mating_call_range: 8000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains],
        solitary: false, territorial_radius: 50.0, temperament: 0.15, clutch_size: 2, body: Body::Struthiomimus,
    },
    // the giant crocodylian: lies half-submerged in rivers and lakes and takes animals that come to drink;
    // eats seldom (a cold-blooded giant burns little), fishes when nothing comes (estimated)
    SpeciesDef {
        id: "deinosuchus", name: "Deinosuchus", role: "River Ambush Giant", diet: Diet::Carn,
        color: (0x55, 0x66, 0x3c), accent: (0x2c, 0x34, 0x20), scent: (85, 102, 60, 0.5),
        base_radius: 19.0, max_speed: 50.0, max_health: 600.0, mass: 5000.0, fearsome: 8.0, hunger_burn: 0.05, thirst_burn: 0.04,
        move_cost_mult: 0.16, vision: 340.0, initial_count: 12,
        growth_time: 170.0, breed_min_age: 170.0, breed_max_age: 1700.0, lifespan: 2100.0,
        mating_call_range: 14000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[River],
        solitary: true, territorial_radius: 220.0, temperament: 0.35, clutch_size: 3, body: Body::Deinosuchus,
    },
    // ---- wave 3 of the next update (docs/NEXT_UPDATE_PLAN.md; all values estimated)
    // the plated browser of the jungle edges: cycads and shrubs, low down, in small herds; a grown one turns
    // its spiked tail (the thagomizer) on an attacker
    SpeciesDef {
        id: "stegosaurus", name: "Stegosaurus", role: "Spiked Jungle-Edge Browser", diet: Diet::Herb,
        color: (0x86, 0x8a, 0x52), accent: (0xb4, 0x5c, 0x36), scent: (150, 140, 80, 0.5),
        base_radius: 18.0, max_speed: 34.0, max_health: 510.0, mass: 5000.0, fearsome: 6.5, hunger_burn: 0.14, thirst_burn: 0.13,
        move_cost_mult: 0.22, vision: 230.0, initial_count: 14,
        growth_time: 175.0, breed_min_age: 175.0, breed_max_age: 1400.0, lifespan: 1700.0,
        // (one breeding season, as Triceratops: a slow-living giant)
        mating_call_range: 9000.0, breed_seasons: &[Bloom, HighWet], preferred: &[Jungle, Plains],
        solitary: false, territorial_radius: 85.0, temperament: 0.5, clutch_size: 3, body: Body::Stegosaurus,
    },
    // the dome-headed forager of the uplands: tough highland plants, seeds and fruit, and the insects and
    // lizards it snaps up on the way; keen-eyed and quick, in small bands, and it butts what corners it
    SpeciesDef {
        id: "pachycephalosaurus", name: "Pachycephalosaurus", role: "Dome-Headed Upland Forager", diet: Diet::Herb,
        color: (0x9a, 0x80, 0x5c), accent: (0x5c, 0x4a, 0x3a), scent: (170, 140, 100, 0.45),
        base_radius: 11.0, max_speed: 64.0, max_health: 150.0, mass: 450.0, fearsome: 4.5, hunger_burn: 0.22, thirst_burn: 0.15,
        move_cost_mult: 0.28, vision: 290.0, initial_count: 16,
        growth_time: 95.0, breed_min_age: 95.0, breed_max_age: 900.0, lifespan: 1100.0,
        mating_call_range: 6000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Highlands, Plains],
        solitary: false, territorial_radius: 60.0, temperament: 0.4, clutch_size: 3, body: Body::Pachycephalosaurus,
    },
    // the horned abelisaur: a long-legged sprinter that runs down mid-sized prey on open ground, alone;
    // its stiff tail makes it a poor turner, and it is slow going in thick forest (estimated)
    SpeciesDef {
        id: "carnotaurus", name: "Carnotaurus", role: "Open-Plains Sprint Hunter", diet: Diet::Carn,
        color: (0xa2, 0x4c, 0x36), accent: (0x3c, 0x2c, 0x26), scent: (190, 80, 60, 0.55),
        base_radius: 15.5, max_speed: 96.0, max_health: 320.0, mass: 1500.0, fearsome: 6.5, hunger_burn: 0.10, thirst_burn: 0.12,
        move_cost_mult: 0.24, vision: 440.0, initial_count: 12,
        growth_time: 135.0, breed_min_age: 135.0, breed_max_age: 1300.0, lifespan: 1600.0,
        mating_call_range: 12000.0, breed_seasons: &[Bloom, HighWet, EarlyRains], preferred: &[Plains, Highlands, Coast],
        solitary: true, territorial_radius: 240.0, temperament: 0.5, clutch_size: 2, body: Body::Carnotaurus,
    },
];

pub const DRYO: usize = 0;
pub const PARA: usize = 1;
pub const ANKY: usize = 2;
pub const BRACH: usize = 3;
pub const OVI: usize = 4;
pub const DEINO: usize = 5;
pub const BARY: usize = 6;
pub const TREX: usize = 7;
pub const UTAH: usize = 8;
pub const TROO: usize = 9;
pub const VELO: usize = 10;
pub const PSIT: usize = 11;
pub const TRIC: usize = 12;
pub const PROTO: usize = 13;
pub const STRU: usize = 14;
pub const DSUC: usize = 15;
pub const STEG: usize = 16;
pub const PACH: usize = 17;
pub const CARN: usize = 18;

/// The pack-hunting raptors.
/// Extra eggs a clutch may hold on top of `clutch_size`, each more likely the more plant food the
/// island has (see the egg laying in sim.rs): Dryosaurus lay 3-6, Parasaurolophus 3-5 and Troodon 2-3; every other
/// kind lays exactly its clutch size.
pub fn clutch_extra(sp: usize) -> usize {
    match sp {
        DRYO => 3,
        PARA => 2,
        TROO => 1,
        _ => 0,
    }
}

pub fn pack_raptor(sp: usize) -> bool {
    matches!(sp, DEINO | UTAH | VELO)
}

// ------------------------------------------------------------------ wave 1: plants, water and habitat
// Ground-plant kinds (Plant::kind). Fish and crabs are animal food and are kept in sim.rs (FISH, CRAB).
/// Jungle understorey (soft leaves and shoots).
pub const P_JUNGLE: u8 = 0;
/// Plains forbs and low shrubs.
pub const P_PLAINS: u8 = 1;
/// River-bank plants.
pub const P_BANK: u8 = 2;
/// Tough highland scrub.
pub const P_HIGHLAND: u8 = 3;
/// Coastal plants.
pub const P_COAST: u8 = 4;
/// Fern prairie, out on the plains.
pub const P_FERN: u8 = 5;
/// Horsetails and soft herbs at river and pond margins.
pub const P_HORSETAIL: u8 = 6;
/// Cycads, at jungle edges and in the highlands.
pub const P_CYCAD: u8 = 7;
/// Fruiting shrubs (berries and seeds).
pub const P_FRUIT: u8 = 8;
pub const PLANT_KINDS: usize = 9;
pub const PLANT_NAMES: [&str; PLANT_KINDS] =
    ["jungle understorey", "plains forbs", "river-bank plants", "highland scrub", "coastal plants", "fern prairie", "horsetails and soft herbs", "cycads", "fruiting shrubs"];
/// Tree kinds (Tree::kind): 0 jungle, 1 plains, 2 highland, 3 coast, and conifers (high browse).
pub const T_CONIFER: u8 = 4;

/// How well a species digests a ground-plant kind: a multiple of what it gets out of each mouthful.
/// Each plant kind suits some species better than others (wave 1); 1.0 is the old, single rate.
pub fn digest(sp: usize, kind: u8) -> f32 {
    //            jungle plains bank  highl coast fern  horse cycad fruit
    let t: [f32; PLANT_KINDS] = match sp {
        // best shoots on the open plains: fern prairie and forbs
        DRYO => [0.85, 1.1, 0.9, 0.7, 0.8, 1.25, 0.95, 0.6, 0.95],
        // riverside herbs: horsetails above all
        PARA => [1.0, 0.9, 1.2, 0.8, 1.0, 1.0, 1.3, 0.8, 0.9],
        // tough ground plants: highland scrub and cycads
        ANKY => [0.85, 1.0, 0.85, 1.25, 0.9, 1.1, 0.85, 1.2, 0.85],
        // jungle floor: understorey, cycads (a parrot beak for tough seeds) and fruit
        PSIT => [1.1, 0.85, 1.0, 0.85, 0.9, 0.9, 1.0, 1.15, 1.05],
        // eggs, shellfish and seeds: fruit and cycad seeds
        OVI => [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.15, 1.3],
        TROO => [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.25],
        // (wave 2) fern prairie and cycads on the plains: shearing teeth for tough fronds
        TRIC => [0.8, 1.0, 0.85, 1.0, 0.85, 1.3, 0.9, 1.25, 0.85],
        // coastal dunes and dry scrub: tough, low plants
        PROTO => [0.8, 1.05, 0.85, 1.15, 1.3, 1.0, 0.85, 1.15, 0.9],
        // fruit, seeds and soft shoots of the plains
        STRU => [0.9, 1.1, 0.9, 0.9, 0.9, 1.05, 1.0, 0.9, 1.3],
        // (wave 3) cycads and shrubs at the jungle edge, cropped low with a small beak
        // (a narrow diet: little else suits it as well)
        STEG => [0.95, 0.85, 0.85, 0.8, 0.8, 1.0, 0.85, 1.3, 1.15],
        // tough highland plants above all, then seeds and fruit (the soft jungle understorey suits it poorly)
        PACH => [0.75, 1.0, 0.85, 1.3, 0.85, 0.95, 0.85, 1.05, 1.1],
        _ => [1.0; PLANT_KINDS],
    };
    t.get(kind as usize).copied().unwrap_or(1.0)
}

/// How much more a Brachiosaurus gets out of each mouthful of a tree kind (conifers are its staple).
pub fn digest_tree(sp: usize, kind: u8) -> f32 {
    if sp == BRACH && kind == T_CONIFER {
        1.3
    } else {
        1.0
    }
}

/// Water a species gets from its food: each unit of food also quenches this share of a unit of thirst
/// (scaled by its thirst/hunger burn). Dry-country animals get much more water from their food
/// (wave 1; the old single value was 0.25 for plant-eaters and nothing from meat).
pub fn food_water(sp: usize) -> f32 {
    match sp {
        VELO | OVI => 0.55,
        ANKY | PROTO => 0.5,
        STRU => 0.35,
        // (wave 3) an upland forager eating seeds, fruit and insects
        PACH => 0.4,
        DRYO | PSIT | BRACH | TROO | TRIC | STEG => 0.25,
        PARA => 0.15,
        // other hunters get a little from meat
        _ => 0.1,
    }
}

/// Dry-country species: they get by on rain ponds in the dry season instead of trekking to rivers.
pub fn dry_country(sp: usize) -> bool {
    matches!(sp, VELO | OVI | ANKY | PROTO)
}

/// The species that hunt small game (lizards, small mammals, frogs, large insects).
pub fn eats_small_game(sp: usize) -> bool {
    // (wave 3: Pachycephalosaurus, a plant-eater that snaps up insects and lizards)
    matches!(sp, TROO | VELO | OVI | STRU | PACH)
}

/// How much a species likes a place, from the literature (-1 shuns it .. +1 seeks it out). `dry` = far
/// from permanent water; `pond` = a rain pond holding water nearby. Herds and loners weigh this when
/// choosing where to go (wave 1).
pub fn habitat(sp: usize, b: Biome, season: Season, dry: bool, pond: bool) -> f32 {
    let open = matches!(b, Plains | Highlands);
    match sp {
        // open plains
        DRYO => match b {
            Plains => 1.0,
            Highlands => 0.1,
            Jungle => -0.3,
            _ => -0.2,
        },
        // rivers and coasts
        PARA | BARY => match b {
            River => 1.0,
            Coast => 0.7,
            Plains => if sp == PARA { 0.1 } else { -0.5 },
            _ => -0.5,
        },
        // highlands and dry inland
        ANKY => match b {
            Highlands => 1.0,
            Plains if dry => 0.6,
            Plains => 0.1,
            _ => -0.4,
        },
        // to the highlands in the Dry Migration season (sauropod isotope evidence); forest otherwise
        BRACH => match (season, b) {
            (Season::DrySpell, Highlands) => 1.0,
            (Season::DrySpell, _) => -0.3,
            (_, Jungle) => 0.6,
            (_, Highlands) => 0.3,
            (_, Plains) => 0.2,
            _ => -0.3,
        },
        // dry country and rain ponds (the Djadokhta dune fields)
        VELO | OVI => {
            let base = match b {
                _ if open && dry => 1.0,
                Plains | Highlands => 0.4,
                Coast => if sp == OVI { 0.4 } else { 0.0 },
                Jungle => -0.4,
                _ => -0.4,
            };
            base + if pond && open { 0.4 } else { 0.0 }
        }
        // forest floor / jungle floor
        PSIT => match b {
            Jungle => 1.0,
            River => 0.3,
            Plains => -0.6,
            _ => -0.3,
        },
        // (wave 2) Triceratops: open plains, fern prairie (Hell Creek floodplains), a little upland
        TRIC => match b {
            Plains => 1.0,
            Highlands => 0.2,
            River => 0.0,
            Jungle => -0.5,
            _ => -0.3,
        },
        // Protoceratops: coastal dunes and dry scrub (Djadokhta), near rain ponds in the dry season
        PROTO => {
            let base = match b {
                Coast => 0.9,
                _ if open && dry => 1.0,
                Plains | Highlands => 0.3,
                Jungle => -0.6,
                _ => -0.3,
            };
            base + if pond && open { 0.3 } else { 0.0 }
        }
        // Struthiomimus: open plains, where its speed counts
        STRU => match b {
            Plains => 1.0,
            Highlands => 0.3,
            Coast => 0.1,
            Jungle => -0.6,
            _ => -0.2,
        },
        // Deinosuchus: rivers and lakes, then coasts (it stays in the water; see sim.rs)
        DSUC => match b {
            River => 1.0,
            Coast => 0.4,
            _ => -0.8,
        },
        // (wave 3) Stegosaurus: the jungle edge, where forest meets open ground (low browse on both sides)
        STEG => match b {
            Jungle => 0.7,
            Plains => 0.6,
            Highlands => 0.2,
            River => 0.1,
            _ => -0.3,
        },
        // Pachycephalosaurus: the uplands, then open plains near them; it shuns the closed jungle
        PACH => match b {
            Highlands => 1.0,
            Plains => 0.2,
            Jungle => -0.6,
            _ => -0.3,
        },
        // Carnotaurus: open plains, where its speed counts; poor going in the jungle
        CARN => match b {
            Plains => 1.0,
            Highlands | Coast => 0.4,
            River => -0.2,
            Jungle => -0.6,
            _ => -0.3,
        },
        // Utahraptor: riverside forest and its edges, cover to ambush from (the Yellow Cat Member's wooded
        // rivers among open floodplain)
        UTAH => match b {
            Jungle => 0.6,
            River => 0.5,
            Plains => 0.1,
            _ => -0.3,
        },
        // (Troodon, Deinonychus and T. rex: no preference of their own in wave 1; they go where
        // their food is)
        _ => 0.0,
    }
}

/// A four-letter tag for the soak report (the name's first four letters; Deinosuchus is "Dsuc", since
/// Deinonychus has "Dein").
pub fn tag(sp: usize) -> &'static str {
    if sp == DSUC {
        "Dsuc"
    } else {
        &SPECIES[sp].name[..4]
    }
}
