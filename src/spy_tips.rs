// The Spy's Tale's tips: short lessons that come up when they are needed (hunger, nightfall, the first hunter), ask the player
// to do the thing, and go once it is done. They only watch: nothing here may change the simulation. What has been learned is kept
// from run to run, apart from the run itself. The pause menu switches them off, and on again from the beginning.
//
// A new lesson is an entry in `LESSONS`: when it is wanted, and its steps, each with its words and how to tell it is done.
// Words in [square brackets] are drawn as keys.

use super::*;
use crate::sim::spy::kit;
use crate::sim::spy::*;
use crate::spy_ui::Slot;
use std::collections::HashMap;

const TIPS_SLOT: u32 = 4;
/// Seconds between one lesson and the next, that a step stays up at least, that its "Done" shows, and that it stays if nothing is done.
const REST: f32 = 4.0;
const LEAST: f32 = 2.5;
const TICK: f32 = 1.0;
const PATIENCE: f32 = 90.0;
/// A lesson nobody took up comes back after this long, so many times in a run.
const AGAIN: f32 = 150.0;
const TIMES: u32 = 3;
/// How long an urgent one stays after its moment has passed.
const LINGERS: f32 = 3.0;

// what he has been seen to do
const SPRINT: u32 = 1;
const CROUCH: u32 = 1 << 1;
const MAP: u32 = 1 << 2;
const DODGE: u32 = 1 << 3;
const BANDAGE: u32 = 1 << 4;
const RELOAD: u32 = 1 << 5;
const EAT: u32 = 1 << 6;
const DRINK: u32 = 1 << 7;
const FILL: u32 = 1 << 8;
const COOK: u32 = 1 << 9;
const LAMP: u32 = 1 << 10;
const BED: u32 = 1 << 11;
const STARS: u32 = 1 << 12;
const SCAN: u32 = 1 << 13;
const PICK: u32 = 1 << 15;
const SMOKE: u32 = 1 << 16;
const SHUT: u32 = 1 << 17;
const WIND: u32 = 1 << 18;
const CLIMB: u32 = 1 << 19;
const AIM: u32 = 1 << 20;
const CUT: u32 = 1 << 21;

/// Something on the screen a step is about, to draw the eye to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Point {
    Nothing,
    Bar(Slot),
    /// Food 0, water 1, rest 2.
    Gauge(usize),
    Scanner,
    /// Twigs, stones and River Reeds he can see.
    Loot,
}

/// What a lesson goes by.
struct View<'a> {
    w: &'a World,
    s: &'a Spy,
    bar: &'a [Slot; 8],
    /// The sextant is out.
    sextant: bool,
    night: f32,
    inside: bool,
    /// The nearest hunter after him that he knows of.
    hunter: Option<f32>,
    /// What he has done since this step began, and which way he looked and where he stood then.
    did: u32,
    aim: f32,
    at: (f32, f32),
}

impl View<'_> {
    /// The number key of a thing on the toolbar, wherever the player has put it.
    fn key(&self, what: Slot) -> usize {
        self.bar.iter().position(|b| *b == what).map_or(0, |k| k + 1)
    }

    fn gone(&self) -> f32 {
        dist(self.s.x, self.s.y, self.at.0, self.at.1)
    }

    fn by_fire(&self) -> bool {
        self.s.kit.by_fire(self.s.x, self.s.y, 400.0)
    }

    fn foul(&self) -> bool {
        self.s.kit.dirty && self.s.kit.flask > 0
    }

    /// Things to pick up that he can see and carry.
    fn loot(&self) -> bool {
        let k = &self.s.kit;
        k.loot.iter().any(|l| dist(l.x, l.y, self.s.x, self.s.y) < 150.0 && self.w.spy_sees(l.x, l.y, 4.0))
    }
}

struct Step {
    say: fn(&View) -> String,
    done: fn(&View) -> bool,
    point: Point,
}

struct Lesson {
    id: &'static str,
    title: &'static str,
    /// Comes up at once, over any other, and with a hunter about; the rest wait for a quiet moment.
    urgent: bool,
    when: fn(&View) -> bool,
    /// Whether it still makes sense, once begun.
    holds: fn(&View) -> bool,
    /// Whoever has done all of this already doesn't need telling. (0: always told.)
    knows: u32,
    steps: &'static [Step],
}

const fn step(say: fn(&View) -> String, done: fn(&View) -> bool, point: Point) -> Step {
    Step { say, done, point }
}

const ALWAYS: fn(&View) -> bool = |_| true;

/// Lessons that are only for the Poacher's Tale, and those that are of no use in it.
const HIS: &[&str] = &["bait", "poacher", "egg", "blood", "snare"];
const NOT_HIS: &[&str] = &["steps", "radio", "room", "reload", "smoke", "noise", "aim"];

/// Whether he sees a body this near that the Company wants blood from.
fn wanted_body(v: &View, near: f32) -> bool {
    v.s.tale().map_or(false, |t| !t.blood_done() && v.w.bodies(v.s).any(|k| dist(k.x, k.y, v.s.x, v.s.y) < near && t.wants_of(k, v.w.time) && v.w.spy_sees(k.x, k.y, 10.0)))
}

/// In order of importance: of those wanted at once, the first is given.
const LESSONS: &[Lesson] = &[
    Lesson {
        id: "bait",
        title: "Meat buys you time",
        urgent: true,
        when: |v| v.s.kit.raw + v.s.kit.rations > 0 && v.hunter.map_or(false, |d| d < 260.0),
        holds: |v| v.s.kit.raw + v.s.kit.rations > 0 && v.hunter.is_some(),
        knows: 0,
        steps: &[step(|_| "[Q] throws a piece of meat to where your mouse points. A predator that sees it breaks off and eats, unless it is in a rage at you.".into(), |v| v.s.kit.flights.iter().any(|f| matches!(f.what, kit::Thrown::Meat(_))), Point::Nothing)],
    },
    Lesson {
        id: "poacher",
        title: "First steps",
        urgent: false,
        when: |v| v.w.time - v.s.landed < 300.0,
        holds: ALWAYS,
        knows: 0,
        steps: &[
            step(|_| "[W] [A] [S] [D] to walk. You look where the mouse points.".into(), |v| v.gone() > 45.0, Point::Nothing),
            step(|_| "Hold [Shift] as you walk to sprint, for about 13 seconds. Hunters hear it from further off.".into(), |v| v.did & SPRINT != 0, Point::Nothing),
            step(|_| "[C] to crouch: slower, but you are seen from less than half as far. [C] again to stand up.".into(), |v| v.did & CROUCH != 0, Point::Nothing),
            step(|_| "Raptors, Baryonyx, Carnotaurus, T. rex and Deinosuchus sometimes leave a glowing egg at their nests. It lies there for about a day, and its mother keeps coming back. After dark it shines from far off. [M] opens the map.".into(), |v| v.did & MAP != 0, Point::Nothing),
        ],
    },
    Lesson {
        id: "egg",
        title: "A glowing egg",
        urgent: false,
        when: |v| v.s.tale().map_or(false, |t| t.eggs.iter().any(|e| dist(e.x, e.y, v.s.x, v.s.y) < 260.0 && v.w.spy_sees(e.x, e.y, 5.0))),
        holds: |v| v.s.tale().map_or(false, |t| t.eggs.iter().any(|e| dist(e.x, e.y, v.s.x, v.s.y) < 500.0)),
        knows: 0,
        steps: &[step(|_| "Look round for its mother first: she comes for you if she catches you at it. Then stand by it and press [E]. It takes about 4 seconds. Meat, a snare or a tree nearby can save you.".into(), |v| matches!(v.s.kit.job, Some(j) if matches!(j.work, kit::Work::Egg(_))), Point::Nothing)],
    },
    Lesson {
        id: "blood",
        title: "Blood for the Company",
        urgent: false,
        when: |v| wanted_body(v, 300.0),
        holds: |v| wanted_body(v, 600.0),
        knows: 0,
        steps: &[step(|_| "A body with a drop of blood over it is on the Company's list, whoever killed it. Stand over it and press [F]. It takes 2 seconds, and each animal counts once. What is left of a body lies there for a day, so follow predators to their kills. [M] shows the list.".into(), |v| matches!(v.s.kit.job, Some(j) if j.work == kit::Work::Blood), Point::Nothing)],
    },
    Lesson {
        id: "snare",
        title: "Reeds for a snare",
        urgent: false,
        when: |v| v.s.kit.herbs >= 3 && v.s.bag().map_or(false, |g| g.snares == 0),
        holds: |v| v.s.kit.herbs >= 3,
        knows: 0,
        steps: &[step(|_| "[Tab], and make a snare from 3 River Reeds. [G] sets it at your feet, and a dodge drops one when something is close. It holds whatever steps in it for 2 seconds, but giants break it.".into(), |v| v.s.bag().map_or(true, |g| g.snares > 0), Point::Nothing)],
    },
    Lesson {
        id: "quarry",
        title: "Follow its tracks",
        urgent: false,
        when: |v| v.w.time - v.s.landed > 60.0 && v.hunter.is_none() && v.s.bag().map_or(false, |g| g.quarry.is_none()) && v.s.spotted.iter().any(|q| v.w.time - q.1 < 1.0 && v.w.get(q.0).map_or(false, |c| dist(c.x, c.y, v.s.x, v.s.y) > 150.0)),
        holds: |v| v.s.bag().is_some(),
        knows: 0,
        steps: &[step(|_| "Point at an animal, however far off, and press [E] to mark it. From then on you see the tracks it leaves, red where it bleeds. Hold [E] to stop.".into(), |v| v.s.bag().map_or(true, |g| g.quarry.is_some()), Point::Nothing)],
    },
    Lesson {
        id: "bleeding",
        title: "You are bleeding",
        urgent: true,
        when: |v| v.s.bleeding > 0.0 && v.s.bandages > 0,
        holds: |v| v.s.bleeding > 0.0 && v.s.bandages > 0,
        knows: BANDAGE,
        steps: &[step(|v| format!("Get clear, then press [{}] for a bandage. It stops the bleeding and gives back some health. It takes 3 seconds, and being hurt again spoils it.", v.key(Slot::Bandage)), |v| v.did & BANDAGE != 0, Point::Bar(Slot::Bandage))],
    },
    Lesson {
        id: "pulse",
        title: "A hunter killer is aiming at you",
        urgent: true,
        when: |v| v.w.killer_aims(),
        holds: |v| v.w.killer_seen().is_some(),
        knows: DODGE,
        steps: &[step(|_| "Its red line follows you, then stops moving just before it fires. Turn or press [Space] to roll at that moment, or put a wall between you. After a hit it draws off for a while.".into(), |v| v.did & DODGE != 0, Point::Nothing)],
    },
    Lesson {
        id: "hunted",
        title: "Something is hunting you",
        urgent: true,
        when: |v| v.hunter.is_some(),
        holds: |v| v.hunter.is_some() || !v.s.strikes.is_empty(),
        knows: DODGE,
        steps: &[step(|_| "A red arc beside you means a blow is on its way. Press [Space] at that moment to roll clear, holding a direction to choose which way.".into(), |v| v.did & DODGE != 0, Point::Nothing)],
    },
    Lesson {
        id: "reload",
        title: "Your gun is empty",
        urgent: true,
        when: |v| v.s.gun().map_or(false, |g| v.s.loaded[g] == 0 && v.s.spare[g] > 0),
        holds: |v| v.s.gun().map_or(false, |g| v.s.loaded[g] == 0 && v.s.spare[g] > 0),
        knows: RELOAD,
        steps: &[step(|_| "Press [R] to reload.".into(), |v| v.did & RELOAD != 0, Point::Nothing)],
    },
    Lesson {
        id: "smoke",
        title: "Smoke can save you",
        urgent: true,
        when: |v| v.s.kit.smoke_ready() && v.hunter.map_or(false, |d| d < 170.0),
        holds: |v| v.s.kit.smoke_ready() && v.hunter.is_some(),
        knows: SMOKE,
        steps: &[step(|_| "Let the hunter come close, then dodge with [Space]. That lets off a smoke bomb where you stand: it stuns everything in the cloud for 2 seconds, and nothing can see you through it. The next one is ready 4 hours later.".into(), |v| v.did & SMOKE != 0, Point::Nothing)],
    },
    Lesson {
        id: "treed",
        title: "Has it really gone?",
        urgent: true,
        when: |v| v.w.siege_lifts(),
        // (it stays up whether the hunter meant it or not, or it would give the game away)
        holds: |v| v.s.kit.up.is_some(),
        knows: 0,
        steps: &[step(|v| format!("It may have given up, or it may creep back and hide until you climb down. Listen for soft steps and rustling leaves, and search the bushes with the binoculars: [{}].", v.key(Slot::Hold(Tool::Binoculars))), |v| v.s.glassing(), Point::Bar(Slot::Hold(Tool::Binoculars)))],
    },
    Lesson {
        id: "sneak",
        title: "A hunter killer half sees you",
        urgent: true,
        when: |v| v.w.killer_wonders(),
        holds: |v| v.w.killer_wonders() || v.w.killer_seen().is_some(),
        knows: 0,
        steps: &[step(|v| match v.s.stance {
            Stance::Standing => "It sees only the way its head points. The sign over it fills as it makes you out, and turns red when it is sure. Crouch with [C], or lie flat with [Z], and get out of its view.",
            _ => "It can make you out inside the lit area, just as you are now. Keep still or keep out of it, and pass behind it.",
        }.into(), |v| v.w.killer_seen().is_some() && !v.w.killer_wonders(), Point::Nothing)],
    },
    Lesson {
        id: "tracks",
        title: "You are leaving tracks",
        urgent: false,
        when: |v| v.w.hunt.as_ref().map_or(false, |h| !h.killers.is_empty() && h.prints.len() > 12) && v.s.secured.len() > 0,
        holds: |v| v.w.hunt.as_ref().map_or(false, |h| !h.killers.is_empty()),
        knows: 0,
        steps: &[step(|_| "Hunter killers follow footprints, and they know where you were when you took that shard. Mud and sand show every step, grass only one here and there, and roads, rock and water none. One that has seen you or been shot by you can track you even there, for a while. Crouching with [C] leaves fainter ones.".into(), |v| v.w.takes_prints(v.s.x, v.s.y) <= 0.0 || v.s.stance != Stance::Standing, Point::Nothing)],
    },
    Lesson {
        id: "steps",
        title: "First steps",
        urgent: false,
        when: |v| v.w.time - v.s.landed < 300.0,
        holds: ALWAYS,
        knows: 0,
        steps: &[
            step(|_| "[W] [A] [S] [D] to walk. You look where the mouse points.".into(), |v| v.gone() > 45.0, Point::Nothing),
            step(|_| "Hold [Shift] as you walk to sprint. A sprint lasts about 10 seconds, and hunters hear it from further off.".into(), |v| v.did & SPRINT != 0, Point::Nothing),
            step(|_| "[C] to crouch: slower, but harder to see and to hear. [C] again to stand up.".into(), |v| v.did & CROUCH != 0, Point::Nothing),
            step(
                |v| {
                    if !v.s.tool.has(Tool::Scanner) {
                        format!("Your scanner leads to the first of five data shards. Press [{}] to take it in hand.", v.key(Slot::Hold(Tool::Scanner)))
                    } else if dist(v.s.x, v.s.y, v.s.shard.x, v.s.shard.y) > PING_RANGE {
                        "The scanner, bottom right, leads to the first of five data shards. It is far off, so the arc shows only roughly which way. Walk that way.".into()
                    } else {
                        "The scanner, bottom right, leads to the first of five data shards. The signal grows and pings faster the nearer you are. Walk, and watch it change.".into()
                    }
                },
                |v| v.s.tool.has(Tool::Scanner) && v.gone() > 160.0,
                Point::Scanner,
            ),
            step(|_| "[M] opens the map. The shard is inside a building, and the squares are settlements. The map never shows where you are.".into(), |v| v.did & MAP != 0, Point::Nothing),
        ],
    },
    Lesson {
        id: "ripple",
        title: "Something is moving",
        urgent: false,
        when: |v| !v.inside && v.s.sensed.iter().any(|q| q.1 > 0.25),
        holds: ALWAYS,
        knows: 0,
        steps: &[step(|_| "Ripples beside you mean something is moving where you aren't looking. Turn the mouse that way to see what it is.".into(), |v| (v.s.aim - v.aim).cos() < 0.3, Point::Nothing)],
    },
    Lesson {
        id: "radio",
        title: "Get off the island",
        urgent: false,
        when: |v| v.s.shard.taken && v.s.boat.is_none(),
        holds: |v| v.s.shard.taken,
        knows: 0,
        steps: &[
            step(
                |v| if v.s.tool == Tool::Both { "[Q] with the scanner in hand to radio for extraction.".into() } else if v.s.tool == Tool::Scanner { "[Left click] with the scanner in hand to radio for extraction.".into() } else { format!("Press [{}] for the scanner, then [Left click] to radio for extraction.", v.key(Slot::Hold(Tool::Scanner))) },
                |v| v.s.boat.is_some(),
                Point::Bar(Slot::Hold(Tool::Scanner)),
            ),
            step(
                |v| v.s.boat.map_or("Radio again for another lift.".into(), |b| format!("The {} comes to map square {}, and waits 7 minutes. The scanner counts the time. Find the square on the map: [M]", b.name(), v.w.pickup_square(v.s, b.air))),
                |v| v.did & MAP != 0,
                Point::Scanner,
            ),
        ],
    },
    Lesson {
        id: "thirst",
        title: "You are getting thirsty",
        urgent: false,
        when: |v| v.s.kit.wet < 0.3 && v.s.kit.flask > 0 && !v.s.kit.dirty,
        holds: |v| v.s.kit.flask > 0 && !v.s.kit.dirty,
        knows: DRINK,
        steps: &[step(|v| format!("Press [{}] to drink from your flask. You can walk as you drink. Going thirsty shortens your sprint and shakes your aim.", v.key(Slot::Water)), |v| v.did & DRINK != 0, Point::Bar(Slot::Water))],
    },
    Lesson {
        id: "hunger",
        title: "You are hungry",
        urgent: false,
        when: |v| v.s.kit.food < 0.05 && v.s.kit.rations > 0,
        holds: |v| v.s.kit.rations > 0,
        knows: EAT,
        steps: &[step(|v| format!("Press [{}] to eat a ration. One meal lasts about half a day. You have {}.", v.key(Slot::Food), v.s.kit.rations), |v| v.did & EAT != 0, Point::Bar(Slot::Food))],
    },
    Lesson {
        id: "night",
        title: "Night is falling",
        urgent: false,
        when: |v| v.night > 0.3 && v.w.time_of_day() > 0.5 && !v.s.kit.lamp_on && (v.s.kit.lamp > 0.0 || v.s.kit.spare > 0),
        holds: |v| v.night > 0.2,
        knows: LAMP,
        steps: &[step(|_| "You see much less in the dark. [L] switches on your headlamp. Animals see its light from about twice as far, so use it with care.".into(), |v| v.did & LAMP != 0, Point::Nothing)],
    },
    Lesson {
        id: "sleep",
        title: "A place to sleep",
        urgent: false,
        when: |v| v.s.kit.owed >= 5.0 || (v.night > 0.6 && v.s.kit.owed >= 2.0),
        holds: ALWAYS,
        knows: BED | SHUT,
        steps: &[
            step(|_| "You need about 7 hours of sleep a day. The open is a bad place for it: get inside a building, in a small room if you can.".into(), |v| v.inside, Point::Gauge(2)),
            step(|_| "Close the ways in. [E] shuts a door, or with 3 sticks fills a doorway that has none. Hold [E] at a shut door to make it stronger, for 2 more.".into(), |v| v.did & SHUT != 0, Point::Nothing),
            step(|_| "[B] to get into your sleeping bag. Time flies until you are rested or something comes near. It slows for a noise outside your window: [B] again sleeps on.".into(), |v| v.did & BED != 0, Point::Gauge(2)),
        ],
    },
    Lesson {
        id: "stars",
        title: "The stars are out",
        urgent: false,
        when: |v| v.night > 0.8 && !v.inside && v.w.weather != Weather::Monsoon && !v.s.swimming,
        holds: |v| v.night > 0.6 && v.w.weather != Weather::Monsoon,
        knows: STARS,
        steps: &[
            step(|_| "They can tell you where you are. Stand still in the open and press [T]".into(), |v| v.sextant || v.did & STARS != 0, Point::Nothing),
            step(|v| if v.sextant { "Do as the sextant says. The better your aim, the surer your place on the map." } else { "Stand still and press [T] to try again. Moving puts the sextant away." }.into(), |v| v.did & STARS != 0, Point::Nothing),
            step(|v| if v.s.shard.taken { "[M] for the map: you are somewhere inside the gold ring." } else { "[M] for the map: you are somewhere inside the gold ring, and the line from it points to the shard." }.into(), |v| v.did & MAP != 0, Point::Nothing),
        ],
    },
    Lesson {
        id: "room",
        title: "Search the building",
        urgent: false,
        when: |v| v.inside && !v.s.shard.found && !v.s.shard.taken,
        holds: |v| v.inside && !v.s.shard.found && !v.s.shard.taken,
        knows: SCAN,
        steps: &[
            step(
                |v| if v.s.tool == Tool::Both { "[Q] scans the room you are in. The shard shows only once its own room is scanned.".into() } else if v.s.tool == Tool::Scanner { "[Left click] scans the room you are in. The shard shows only once its own room is scanned.".into() } else { format!("Press [{}] for the scanner, then [Left click] to scan the room. The shard shows only once its own room is scanned.", v.key(Slot::Hold(Tool::Scanner))) },
                |v| v.did & SCAN != 0,
                Point::Bar(Slot::Hold(Tool::Scanner)),
            ),
        ],
    },
    Lesson {
        id: "fire",
        title: "Make it safe to eat and drink",
        urgent: false,
        when: |v| v.foul() || v.s.kit.raw > 0,
        holds: |v| v.foul() || v.s.kit.raw > 0,
        knows: COOK,
        steps: &[
            step(
                |v| {
                    let k = &v.s.kit;
                    let why = if v.foul() { "Water from the wild can make you ill until it is boiled." } else { "Raw meat has to be cooked, and hunters can smell it." };
                    format!("{why} A fire takes 3 sticks, found under trees, and 3 flint, found by boulders. Walk past them to pick them up. You have {} and {}.", k.twigs.min(3), k.stones.min(3))
                },
                |v| v.by_fire() || (v.s.kit.twigs >= 3 && v.s.kit.stones >= 3),
                Point::Loot,
            ),
            step(|_| "[Tab] and choose Fire. It is laid in front of you. Rain puts out a fire in the open.".into(), |v| v.by_fire(), Point::Nothing),
            step(|v| format!("Stand by the fire and press [E] to {}", match (v.s.kit.raw > 0, v.foul()) { (true, true) => "cook the meat and boil the water.", (true, false) => "cook the meat.", _ => "boil the water." }), |v| v.did & COOK != 0, Point::Nothing),
            step(|_| "Stay beside it for 10 seconds. A fire keeps small animals away but draws big hunters, most of all at night. Indoors, open a window or the smoke will choke you. [F] puts it out.".into(), |v| !v.foul() && v.s.kit.raw == 0, Point::Nothing),
        ],
    },
    Lesson {
        id: "choke",
        title: "The room is filling with smoke",
        urgent: true,
        when: |v| v.s.kit.air.here > smoke::HAZE,
        holds: |v| v.s.kit.air.here > smoke::HAZE,
        knows: 0,
        steps: &[step(|_| "It will suffocate you, and any animal in here. Face a window and press [E] to crack it open, put the fire out with [F], or get out. An open window also lets the smell of you and your cooking out to predators.".into(), |v| v.s.kit.air.here < smoke::HAZE, Point::Nothing)],
    },
    Lesson {
        id: "flask",
        title: "Your flask is running low",
        urgent: false,
        when: |v| v.s.kit.flask <= 1,
        holds: ALWAYS,
        knows: FILL,
        steps: &[step(|_| "Find a river or a lake, stand at the edge and press [E] to fill it. Boil the water at a fire before you drink.".into(), |v| v.did & FILL != 0, Point::Bar(Slot::Water))],
    },
    Lesson {
        id: "forage",
        title: "You are out of food",
        urgent: false,
        when: |v| v.s.kit.rations == 0 && v.s.kit.raw == 0 && v.s.kit.food < 0.6,
        holds: |v| v.s.kit.rations == 0,
        knows: CUT,
        steps: &[step(|_| "Meat comes from a carcass, whether you killed it or not. Stand still beside one and press [Middle click] or [V] to cut some. Then cook it at a fire, unless a wildfire has charred it. A dinosaur's nest gives food too: [F] takes it apart, if its mother lets you.".into(), |v| v.did & CUT != 0, Point::Bar(Slot::Food))],
    },
    Lesson {
        id: "bandages",
        title: "You are out of bandages",
        urgent: false,
        when: |v| v.s.bandages == 0,
        holds: ALWAYS,
        knows: 0,
        steps: &[
            step(|v| format!("3 River Reeds make one. They grow along the rivers. Walk past them to pick them. You have {}.", v.s.kit.herbs.min(3)), |v| v.s.kit.herbs >= 3 || v.s.bandages > 0, Point::Loot),
            step(|_| "[Tab] and choose Bandage.".into(), |v| v.s.bandages > 0, Point::Nothing),
        ],
    },
    Lesson {
        id: "noise",
        title: "That shot was heard",
        urgent: false,
        when: |v| v.s.shots > 0,
        holds: ALWAYS,
        knows: 0,
        steps: &[step(|_| "Gunfire scares small animals, but it brings big hunters from far away. Leave this place before they come.".into(), |v| v.gone() > 250.0, Point::Nothing)],
    },
    Lesson {
        id: "aim",
        title: "Make each round count",
        urgent: false,
        when: |v| v.s.shots > 0 && v.s.gun().map_or(false, |g| v.s.loaded[g] > 0),
        holds: |v| v.s.gun().map_or(false, |g| v.s.loaded[g] > 0),
        knows: AIM,
        steps: &[step(
            |v| if v.s.gun() == Some(0) { "Hold [Right click] for a second and the revolver fires every round at once: wild, but it dazes what is near. Let go sooner and nothing is fired." } else { "Hold [Right click] to aim. When the ring turns green the shot is ready: letting go fires it, and it is critical if it hits. Let go sooner, or change weapon, and nothing is fired." }.into(),
            |v| v.did & AIM != 0,
            Point::Nothing,
        )],
    },
    Lesson {
        id: "crank",
        title: "Wind your headlamp",
        urgent: false,
        when: |v| v.s.kit.lamp < 0.4 && v.hunter.is_none(),
        holds: |v| v.s.kit.lamp < 0.9,
        knows: WIND,
        steps: &[step(|_| "Stand still and hold [L] to wind it: 10 seconds give an hour of light. Hunters hear the whirr, so do it in a room with the doors and windows shut.".into(), |v| v.did & WIND != 0, Point::Nothing)],
    },
    Lesson {
        id: "gather",
        title: "Useful things lie about",
        urgent: false,
        when: |v| v.loot(),
        holds: |v| v.loot(),
        knows: PICK,
        steps: &[step(|_| "Sticks, flint and River Reeds make fires, barricades, arrows and bandages. Walk past them to pick them up, as long as you have room.".into(), |v| v.did & PICK != 0, Point::Loot)],
    },
    Lesson {
        id: "tree",
        title: "A tree you can climb",
        urgent: false,
        when: |v| v.night < 0.3 && v.w.spy_prompt().map_or(false, |p| p.contains("Climb the tree")),
        holds: |v| v.s.kit.up.is_some() || v.w.spy_prompt().map_or(false, |p| p.contains("Climb the tree")),
        knows: CLIMB,
        steps: &[step(|_| "[E] climbs it, at the price of half a drink and some food. You see much further from the top, and of all the dinosaurs only a Brachiosaurus can reach you there, though hunters may wait below. Hunter killers find you harder to see up there, but they can shoot you. Move to come down.".into(), |v| v.did & CLIMB != 0, Point::Nothing)],
    },
];

/// How he was a frame ago, to tell what he has done since.
#[derive(Clone, Copy, Default)]
struct Was {
    crouched: bool,
    flask: u32,
    things: u32,
    smoke: f32,
    shut: usize,
    fix: Option<(f32, f32)>,
    lamp: bool,
}

/// The lesson on the screen: which, its step, for how long, and what has happened since the step began.
#[derive(Clone, Copy)]
struct Shown {
    k: usize,
    step: usize,
    t: f32,
    did: u32,
    aim: f32,
    at: (f32, f32),
    /// Seconds since the step was done, and since the lesson stopped making sense.
    done: Option<f32>,
    moot: f32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Kept {
    on: bool,
    learned: Vec<String>,
}

pub struct Tips {
    kept: Kept,
    /// Whether to read and write what has been learned (not for pictures or tests).
    saves: bool,
    all: u32,
    was: Option<Was>,
    now: Option<Shown>,
    rest: f32,
    /// How far each lesson got before it was set aside, how often it has come and gone, and until when it stays away.
    left: HashMap<usize, (usize, u32, f32)>,
    t: f32,
    /// What has happened lately, for whoever records a play test and empties it: the lesson, its step (from 0), and "shown",
    /// "done", "skipped", "set aside" or "learned".
    pub news: Vec<(&'static str, usize, &'static str)>,
}

/// What the card says.
pub struct Card {
    pub title: &'static str,
    pub words: String,
    pub step: usize,
    pub steps: usize,
    pub done: bool,
    pub age: f32,
    pub urgent: bool,
    pub point: Point,
}

fn sight_line(s: &Spy) -> (f32, (f32, f32)) {
    (s.aim, (s.x, s.y))
}

impl Tips {
    pub fn new(saves: bool) -> Tips {
        let kept = if saves { read_slot(TIPS_SLOT).and_then(|b| serde_json::from_slice(&b).ok()) } else { None };
        Tips { kept: kept.unwrap_or(Kept { on: true, learned: Vec::new() }), saves, all: 0, was: None, now: None, rest: 1.5, left: HashMap::new(), t: 0.0, news: Vec::new() }
    }

    /// At the start of a run, or as one is carried on.
    pub fn begin(&mut self) {
        *self = Tips { kept: self.kept.clone(), saves: self.saves, ..Tips::new(false) };
    }

    pub fn on(&self) -> bool {
        self.kept.on
    }

    /// Whether there is a lesson of this name (for the transmissions, src/spy_mail.rs).
    #[cfg(test)]
    pub fn is_lesson(id: &str) -> bool {
        LESSONS.iter().any(|l| l.id == id)
    }

    /// Whether the moment for lesson `id` is now, learned or not, and with tips on or off.
    pub fn wanted(&self, id: &str, w: &World, bar: &[Slot; 8]) -> bool {
        let Some(s) = w.spy.as_ref() else { return false };
        let v = View { w, s, bar, sextant: false, night: dark(w), inside: w.indoors(s.x, s.y), hunter: w.hunter_seen(), did: 0, aim: s.aim, at: (s.x, s.y) };
        LESSONS.iter().any(|l| l.id == id && (l.when)(&v))
    }

    /// Off, or on again from the beginning.
    pub fn switch(&mut self) {
        self.kept = Kept { on: !self.kept.on, learned: Vec::new() };
        self.begin();
        self.write();
    }

    /// Whether the first lesson is still to come (it stands in for the list of keys).
    pub fn greets(&self) -> bool {
        self.kept.on && !self.knows("steps")
    }

    fn knows(&self, id: &str) -> bool {
        self.kept.learned.iter().any(|l| l == id)
    }

    fn write(&self) {
        if self.saves {
            write_slot(TIPS_SLOT, serde_json::to_string(&self.kept).unwrap_or_default().as_bytes());
        }
    }

    fn learn(&mut self, id: &str) {
        if !self.knows(id) {
            self.kept.learned.push(id.into());
            self.write();
        }
    }

    fn tell(&mut self, k: usize, step: usize, what: &'static str) {
        if self.news.len() >= 64 {
            self.news.remove(0);
        }
        self.news.push((LESSONS[k].id, step, what));
    }

    /// What he has done since the last frame.
    fn notice(&mut self, w: &World, s: &Spy, map: bool) -> u32 {
        use kit::Work;
        let k = &s.kit;
        let shut = w.nav.as_ref().map_or(0, |n| k.doors.iter().filter(|d| { let o = &n.ruins.buildings[d.b].openings[d.k]; !o.open && !o.breach }).count());
        let now = Was { crouched: s.stance == Stance::Crouched, flask: k.flask, things: k.twigs + k.stones + k.herbs, smoke: k.smoke_t, shut, fix: k.fixes.last().map(|f| (f.x, f.y)), lamp: k.lamp_on };
        let was = self.was.replace(now).unwrap_or(now);
        let job = k.job.map(|j| j.work);
        let mut did = 0;
        for (yes, what) in [
            (s.sprinting, SPRINT),
            (now.crouched && !was.crouched, CROUCH),
            (map, MAP),
            (s.dodge_t > 0.0, DODGE),
            (s.bandage_t > 0.0, BANDAGE),
            (s.reload_t > 0.0, RELOAD),
            (job == Some(Work::Eat), EAT),
            (job == Some(Work::Drink), DRINK),
            (job == Some(Work::Fill) || now.flask > was.flask, FILL),
            (k.fires.iter().any(|f| f.cook > 0.0), COOK),
            (now.lamp && !was.lamp, LAMP),
            (k.asleep, BED),
            (now.fix != was.fix, STARS),
            (s.scan_t > 0.0, SCAN),
            (now.things > was.things, PICK),
            (now.smoke > was.smoke, SMOKE),
            (now.shut > was.shut || matches!(job, Some(Work::Barricade(..) | Work::Reinforce(..))), SHUT),
            (k.winding, WIND),
            (k.up.is_some(), CLIMB),
            (s.aimed > 0.7 || s.fan_t > 0.3 || s.fanning, AIM),
            (job == Some(Work::Butcher), CUT),
        ] {
            if yes {
                did |= what;
            }
        }
        self.all |= did;
        did
    }

    /// A frame of watching him. `busy`: his eyes are on something else (the map, the list of things to make). Gives a sound to play.
    pub fn watch(&mut self, w: &World, bar: &[Slot; 8], map: bool, sextant: bool, busy: bool, dt: f32) -> Option<&'static str> {
        let s = w.spy.as_ref()?;
        let new = self.notice(w, s, map);
        self.t += dt;
        if !self.kept.on || s.end.is_some() {
            self.now = None;
            return None;
        }
        if s.kit.asleep && self.now.map_or(true, |n| LESSONS[n.k].id != "sleep") {
            self.set_aside(false);
            return None;
        }
        let mut v = View { w, s, bar, sextant, night: dark(w), inside: w.indoors(s.x, s.y), hunter: w.hunter_seen(), did: 0, aim: 0.0, at: (0.0, 0.0) };
        self.rest = (self.rest - dt).max(0.0);
        // the one that is up
        if let Some(mut n) = self.now {
            let l = &LESSONS[n.k];
            n.t += dt;
            n.did |= new;
            (v.did, v.aim, v.at) = (n.did, n.aim, n.at);
            if let Some(d) = n.done.as_mut() {
                *d += dt;
                if *d > TICK {
                    return self.next_step(n, &mut v);
                }
                self.now = Some(n);
                return None;
            }
            if n.t > LEAST && (l.steps[n.step].done)(&v) {
                n.done = Some(0.0);
                self.now = Some(n);
                self.tell(n.k, n.step, "done");
                return Some("ui_select");
            }
            // (done, though it hasn't been up long enough to read: it still counts)
            let done = (l.steps[n.step].done)(&v);
            n.moot = if done || (l.holds)(&v) { 0.0 } else { n.moot + dt };
            self.now = Some(n);
            if !l.urgent && v.hunter.is_some() {
                self.set_aside(false);
            } else if n.moot > if l.urgent { LINGERS } else { 1.0 } {
                // (he has had time to read it and walked away from it: it doesn't come up again at the next door)
                self.set_aside(!l.urgent && n.t > LEAST + 1.0);
            } else if n.t > PATIENCE {
                self.set_aside(true);
            }
        }
        // the next, or a more pressing one
        let up = self.now.map(|n| n.k);
        let pressed = up.map_or(false, |k| LESSONS[k].urgent);
        if pressed || (busy && up.is_none()) {
            return None;
        }
        for (k, l) in LESSONS.iter().enumerate() {
            let calm = up.is_none() && self.rest <= 0.0 && v.hunter.is_none() && s.bleeding <= 0.0;
            let (at, times, until) = self.left.get(&k).copied().unwrap_or((0, 0, 0.0));
            if !(l.urgent || calm) || times >= TIMES || self.t < until || self.knows(l.id) {
                continue;
            }
            // (one thing at a time: smoke is for the second hunter, once he can roll)
            if l.id == "smoke" && !self.knows("hunted") {
                continue;
            }
            if if s.tale().is_some() { NOT_HIS } else { HIS }.contains(&l.id) || !(l.when)(&v) {
                continue;
            }
            if l.knows != 0 && self.all & l.knows == l.knows {
                self.learn(l.id);
                continue;
            }
            self.set_aside(false);
            let (aim, here) = sight_line(s);
            let n = Shown { k, step: at, t: 0.0, did: 0, aim, at: here, done: None, moot: 0.0 };
            // (what is already so needn't be asked for)
            (v.did, v.aim, v.at) = (0, aim, here);
            return self.from_step(n, &v);
        }
        None
    }

    /// Shows `n`, or the first step after it that isn't done yet; past the last the lesson is learned.
    fn from_step(&mut self, mut n: Shown, v: &View) -> Option<&'static str> {
        let l = &LESSONS[n.k];
        while n.step < l.steps.len() && (l.steps[n.step].done)(v) {
            n.step += 1;
        }
        if n.step >= l.steps.len() {
            self.now = None;
            self.rest = REST;
            self.learn(l.id);
            self.tell(n.k, l.steps.len() - 1, "learned");
            return None;
        }
        self.now = Some(n);
        self.tell(n.k, n.step, "shown");
        Some("story_nudge")
    }

    fn next_step(&mut self, n: Shown, v: &mut View) -> Option<&'static str> {
        let (aim, here) = sight_line(v.s);
        (v.did, v.aim, v.at) = (0, aim, here);
        self.from_step(Shown { step: n.step + 1, t: 0.0, did: 0, aim, at: here, done: None, moot: 0.0, ..n }, v)
    }

    /// Takes the lesson off the screen for now; `ignored` if it was there long enough and nothing came of it.
    fn set_aside(&mut self, ignored: bool) {
        let Some(n) = self.now.take() else { return };
        let q = self.left.entry(n.k).or_insert((0, 0, 0.0));
        q.0 = n.step + n.done.is_some() as usize;
        // (that he is hunted is said the first time only)
        if q.0 >= LESSONS[n.k].steps.len() || LESSONS[n.k].id == "hunted" {
            self.learn(LESSONS[n.k].id);
            return;
        }
        if ignored {
            self.tell(n.k, n.step, "set aside");
            let q = self.left.get_mut(&n.k).unwrap();
            (q.1, q.2) = (q.1 + 1, self.t + AGAIN);
            self.rest = REST;
        }
    }

    /// Enter: he has read it, or doesn't want it. On to the next step.
    pub fn skip(&mut self) -> bool {
        let Some(mut n) = self.now.filter(|n| n.done.is_none()) else { return false };
        n.done = Some(TICK);
        self.now = Some(n);
        self.tell(n.k, n.step, "skipped");
        true
    }

    /// For a picture of lesson `id`: him in want of it, and it alone still to learn.
    pub fn stage(&mut self, id: &str, w: &mut World) {
        for l in LESSONS.iter().filter(|l| l.id != id) {
            self.learn(l.id);
        }
        let day = (w.time / DAY_SECONDS).floor() * DAY_SECONDS;
        if matches!(id, "night" | "sleep" | "stars") {
            w.time = day + DAY_SECONDS * if id == "night" { 0.655 } else { 0.75 };
            w.weather = Weather::Mild;
        }
        let Some(s) = w.spy.as_mut() else { return };
        match id {
            "bleeding" => (s.bleeding, s.health) = (50.0, 64.0),
            "reload" => (s.tool, s.loaded[0]) = (Tool::Revolver, 0),
            "thirst" => s.kit.wet = 0.2,
            "hunger" => s.kit.food = 0.0,
            "sleep" => s.kit.owed = 5.5,
            "fire" => (s.kit.dirty, s.kit.twigs) = (true, 1),
            "flask" => s.kit.flask = 1,
            "forage" => (s.kit.rations, s.kit.food) = (0, 0.2),
            "bandages" => s.bandages = 0,
            "noise" | "aim" => (s.shots, s.tool) = (1, Tool::Rifle),
            "crank" => s.kit.lamp = 0.1,
            "radio" => s.shard.taken = true,
            _ => {}
        }
        self.rest = 0.0;
    }

    pub fn card(&self, w: &World, bar: &[Slot; 8], sextant: bool) -> Option<Card> {
        let n = self.now?;
        let s = w.spy.as_ref()?;
        let l = &LESSONS[n.k];
        let v = View { w, s, bar, sextant, night: dark(w), inside: w.indoors(s.x, s.y), hunter: None, did: n.did, aim: n.aim, at: n.at };
        let q = &l.steps[n.step];
        Some(Card { title: if s.bag().is_some() && l.id == "crank" { "Wind your flashlight" } else { l.title }, words: if s.bag().is_some() { (q.say)(&v).replace("headlamp", "flashlight") } else { (q.say)(&v) }, step: n.step, steps: l.steps.len(), done: n.done.is_some(), age: n.t, urgent: l.urgent, point: if n.done.is_some() { Point::Nothing } else { q.point } })
    }
}

fn dark(w: &World) -> f32 {
    night_depth(w.time_of_day())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: [Slot; 8] = [Slot::Hold(Tool::Revolver), Slot::Hold(Tool::Bow), Slot::Hold(Tool::Rifle), Slot::Hold(Tool::Scanner), Slot::Hold(Tool::Binoculars), Slot::Bandage, Slot::Food, Slot::Water];

    const STEP: f32 = 1.0 / 60.0;

    struct Play {
        w: World,
        tips: Tips,
        map: bool,
    }

    impl Play {
        /// On an island with nothing on it to disturb him, and only these lessons still to learn.
        fn new(ids: &[&str]) -> Play {
            let mut w = World::new(3);
            assert!(w.land_spy());
            let me = w.spy.as_ref().unwrap().id;
            w.creatures.retain(|c| c.id == me);
            w.rebuild_index();
            let mut tips = Tips::new(false);
            assert!(ids.iter().all(|i| LESSONS.iter().any(|l| l.id == *i)));
            for l in LESSONS.iter().filter(|l| !ids.contains(&l.id)) {
                tips.learn(l.id);
            }
            Play { w, tips, map: false }
        }

        fn spy(&mut self) -> &mut Spy {
            self.w.spy.as_mut().unwrap()
        }

        fn stand(&mut self, at: (f32, f32)) {
            (self.spy().x, self.spy().y) = at;
            (self.w.creatures[0].x, self.w.creatures[0].y) = at;
            self.w.rebuild_index();
        }

        /// One order, then `secs` of nothing.
        fn act(&mut self, o: Orders, secs: f32) {
            for k in 0..(secs * 60.0) as i32 {
                let o = if k == 0 { o } else { Orders { go: o.go, sprint: o.sprint, ..Default::default() } };
                self.w.move_spy(&o, STEP);
                self.w.time += STEP;
                self.tips.watch(&self.w, &BAR, self.map, false, self.map, STEP);
            }
        }

        fn wait(&mut self, secs: f32) {
            self.act(Orders::default(), secs);
        }

        fn up(&self) -> Option<(&'static str, usize, bool)> {
            self.tips.now.map(|n| (LESSONS[n.k].id, n.step, n.done.is_some()))
        }
    }

    #[test]
    fn hunger_comes_and_goes_with_a_meal() {
        let mut p = Play::new(&["hunger"]);
        p.wait(10.0);
        assert_eq!(p.up(), None);
        p.spy().kit.food = 0.0;
        p.wait(1.0);
        assert_eq!(p.up(), Some(("hunger", 0, false)));
        assert!(p.tips.card(&p.w, &BAR, false).unwrap().words.contains("[7]"));
        p.wait(4.0);
        p.act(Orders { eat: true, ..Default::default() }, 0.5);
        assert_eq!(p.up(), Some(("hunger", 0, true)));
        p.wait(4.0);
        assert!(p.up().is_none() && p.tips.knows("hunger") && p.spy().kit.food > 0.9);
        p.spy().kit.food = 0.0;
        p.wait(10.0);
        assert_eq!(p.up(), None);
    }

    #[test]
    fn whoever_knows_is_not_told() {
        let mut p = Play::new(&["hunger", "thirst"]);
        p.spy().kit.food = 0.5;
        p.act(Orders { eat: true, ..Default::default() }, 4.0);
        p.spy().kit.food = 0.0;
        p.wait(10.0);
        assert!(p.up().is_none() && p.tips.knows("hunger") && !p.tips.knows("thirst"));
    }

    #[test]
    fn night_brings_the_lamp() {
        let mut p = Play::new(&["night"]);
        p.w.time = DAY_SECONDS * 0.60;
        p.wait(10.0);
        assert_eq!(p.up(), None);
        p.w.time = DAY_SECONDS * 0.66;
        p.wait(5.0);
        assert_eq!(p.up(), Some(("night", 0, false)));
        p.act(Orders { lamp: true, ..Default::default() }, 0.2);
        assert_eq!(p.up(), Some(("night", 0, true)));
    }

    #[test]
    fn a_wound_pushes_in_and_the_rest_carries_on_after() {
        let mut p = Play::new(&["steps", "bleeding"]);
        p.wait(5.0);
        assert_eq!(p.up(), Some(("steps", 0, false)));
        // (first whichever way is open where he came down)
        let (x, y) = (p.spy().x, p.spy().y);
        let open = |s: f32| (1..12).all(|k| p.w.terrain.is_land(x + s * k as f32 * 15.0, y) && p.w.terrain.depth_at(x + s * k as f32 * 15.0, y) < 0.05);
        let on = if open(1.0) { 1.0 } else { -1.0 };
        p.act(Orders { go: (on, 0.0), ..Default::default() }, 4.0);
        p.act(Orders { go: (-on, 0.0), sprint: true, ..Default::default() }, 4.0);
        assert_eq!(p.up(), Some(("steps", 2, false)));
        p.spy().bleeding = 60.0;
        p.wait(0.5);
        assert_eq!(p.up(), Some(("bleeding", 0, false)));
        p.wait(3.0);
        p.act(Orders { bandage: true, ..Default::default() }, 5.0);
        assert!(p.tips.knows("bleeding"));
        p.wait(5.0);
        assert_eq!(p.up(), Some(("steps", 2, false)));
        p.act(Orders { crouch: true, ..Default::default() }, 5.0);
        assert_eq!(p.up(), Some(("steps", 3, false)));
        // (Enter passes over a step)
        assert!(p.tips.skip());
        p.wait(4.0);
        assert_eq!(p.up(), Some(("steps", 4, false)));
        p.map = true;
        p.wait(2.0);
        assert!(p.tips.knows("steps"));
    }

    #[test]
    fn foul_water_leads_through_the_fire() {
        let mut p = Play::new(&["fire"]);
        p.w.weather = Weather::Mild;
        p.spy().kit.dirty = true;
        p.wait(4.0);
        assert_eq!(p.up(), Some(("fire", 0, false)));
        (p.spy().kit.twigs, p.spy().kit.stones) = (3, 3);
        p.wait(2.0);
        assert_eq!(p.up(), Some(("fire", 1, false)));
        p.wait(2.0);
        // (somewhere a fire can be laid)
        for k in 0..12 {
            if p.spy().kit.fires.is_empty() {
                p.spy().aim = k as f32 * 0.5;
                p.act(Orders { craft: Some(kit::Craft::Fire), ..Default::default() }, 2.5);
            }
        }
        assert!(!p.spy().kit.fires.is_empty());
        p.wait(2.0);
        assert_eq!(p.up(), Some(("fire", 2, false)));
        p.wait(2.0);
        p.spy().kit.loot.clear();
        p.act(Orders { interact: true, ..Default::default() }, 4.5);
        assert_eq!(p.up(), Some(("fire", 3, false)));
        p.wait(9.0);
        assert!(p.tips.knows("fire") && !p.spy().kit.dirty);
    }

    #[test]
    fn an_ignored_one_goes_and_comes_back_a_few_times() {
        let mut p = Play::new(&["thirst"]);
        let mut came = 0;
        let mut was = false;
        for _ in 0..1200 {
            p.spy().kit.wet = 0.2;
            p.wait(1.0);
            came += (p.up().is_some() && !was) as u32;
            was = p.up().is_some();
        }
        assert_eq!((came, p.tips.knows("thirst")), (TIMES, false));
    }

    #[test]
    fn walking_out_of_a_room_puts_its_lesson_off() {
        let mut p = Play::new(&["room"]);
        let out = (p.spy().x, p.spy().y);
        let nav = p.w.nav.clone().unwrap();
        let (b, h) = nav.ruins.buildings.iter().enumerate().find(|(b, _)| nav.fits[*b][0] >= 9.0).unwrap();
        let mid = h.to_world(h.rooms[0].mid().0, h.rooms[0].mid().1);
        assert_eq!(nav.room_at(mid.0, mid.1), Some((b, 0)));
        let mut shown = 0;
        for _ in 0..12 {
            p.stand(mid);
            p.wait(8.0);
            shown += p.up().is_some() as i32;
            p.stand(out);
            p.wait(8.0);
            assert_eq!(p.up(), None);
        }
        assert_eq!(shown, 2, "in 192 seconds");
    }

    #[test]
    fn off_means_off() {
        let mut p = Play::new(&["hunger"]);
        p.tips.switch();
        p.spy().kit.food = 0.0;
        p.wait(10.0);
        assert!(p.up().is_none() && !p.tips.greets());
        p.tips.switch();
        assert!(p.tips.greets());
    }

    /// Every lesson can say each of its steps. (That watching changes nothing is seen to by `watch` taking the island by `&`.)
    #[test]
    fn every_step_can_be_said() {
        let mut p = Play::new(&[]);
        for (k, l) in LESSONS.iter().enumerate() {
            for step in 0..l.steps.len() {
                p.tips.now = Some(Shown { k, step, t: 0.0, did: 0, aim: 0.0, at: (0.0, 0.0), done: None, moot: 0.0 });
                let c = p.tips.card(&p.w, &BAR, false).unwrap();
                assert!(c.words.matches('[').count() == c.words.matches(']').count() && !c.words.contains("[0]"), "{}", c.words);
            }
        }
    }
}
