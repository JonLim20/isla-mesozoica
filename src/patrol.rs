// The commandos after the player (Jon, 30 Dec 2026). When the hunters that came upon them at the portal are dead, those left split up by
// groups to look for him, and three more groups of six are about the island. Each group
//   - tracks him as a hunter killer does (killer_tracks.rs), at a walk, like him;
//   - sleeps five hours a day: by night in a camp round a fire, where they eat and take turns on watch, by day half of them at a time;
//   - throws grenades;
//   - holds its ground (Jon: "less chasey, i.e. they consolidate and hold their ground before moving forward"): when one of them sees a hunter or a
//     dinosaur they close up where they are, each with his own place, half of them behind something, and shoot from there. Nobody runs after it.
//     When nothing has been seen for a while, and all are there, loaded and bandaged, they go forward together a short way, and hold again;
//   - spreads out through a settlement, house by house, but never far from its leader, and what one of them sees all of them know.
// And each man has his nerve: every one of them that dies near him takes some of it ("a panic meter ... they break and flee when full, coalescing
// far away when safe"). He is no part of his group then. Once he has seen nothing for a while he pulls himself together and goes back to it, or to
// the nearest that has room; those who have none to go back to meet in one place, and go on from there as a group. No group has more than six.
//   - In a fight they work by how many they are: two of six go forward first and cover the others from the ground, and two of six lie down to shoot.
// A child of squad.rs. The numbers are mine, but for the five hours, the groups of six and what they do by twos.
use super::*;
use crate::sim::spy::decoy::Decoy;
use killer::fight::Nade;
use crate::sim::spy::kit::Fire;
use killer::tracks::{Route, Tracker, Word};

pub const PATROLS: usize = 8;
pub const PATROL: usize = 6;
/// No group is larger (Jon, 31 Dec 2026: "the maximum commando group should be 6"): those at the portal are so many groups from the start, and nobody
/// joins one that is full.
pub const MOST: usize = 6;
/// How a group works together, by how many are left of it: so many go forward first and cover the others from a crouch or lying down, and so many lie
/// down in a shootout (Jon: "in a group of 6 2 might choose to go prone ... 2 members go forward and crouch/prone, covering the others as they move
/// up"). One man alone does neither, and of two one covers and nobody lies.
fn van_of(n: usize) -> usize {
    match n { 0 | 1 => 0, 2 | 3 => 1, _ => 2 }
}
fn lie_of(n: usize) -> usize {
    match n { 0..=2 => 0, 3..=5 => 1, _ => 2 }
}
/// They lie for so long before others may, this often; not when a foe is nearer than the first or their place farther than the second.
const LIES_FOR: (f32, f32) = (7.0, 13.0);
const MIGHT_LIE: f32 = 0.8;
const LIES_AT: (f32, f32) = (260.0, 75.0);
/// Those who went first cover the others for so long; and they are waited for no longer than this.
const COVERS: f32 = 6.5;
const VAN_TAKES: f32 = 8.0;
/// In a fight they go forward too, one bound at a time, when they have stood for so long and what they fight is so far off; so far each time, so often,
/// and only if there are so many of them, in fair health.
const PRESS_AFTER: f32 = 8.0;
const PRESS_AT: (f32, f32) = (360.0, 800.0);
const PRESS: f32 = 120.0;
const PRESSES: u32 = 2;
const PRESS_WITH: usize = 3;
/// One who has pulled himself together is back with a group so near to it.
const REJOINS: f32 = 200.0;
/// Hours of sleep a day, and in seconds an hour of the island.
pub const SLEEPS: f32 = 5.0;
/// The country is swept in places so far apart; they are at each for so long, in a settlement and elsewhere; come so near it to be there; and give up one
/// they can't get to. With fresh word of him (`NO_NEWS`) they go by that instead.
const BEATS: f32 = 1700.0;
const AT_PLACE: (f32, f32) = (40.0, 9.0);
const IS_THERE: f32 = 150.0;
const GIVES_UP: f32 = 300.0;
const LOOKS_ROUND: f32 = 130.0;
/// Dinosaurs that could turn on them (Jon, 31 Dec 2026: "commandoes try to avoid dinos that could go hostile, but won't hesitate to mow them down in a
/// hail of fire if its faster than going around"): seen from so far, in their way if they would pass so near. What a man's fire does in a second, and
/// what the noise is worth, in seconds.
const SEES_BEAST: f32 = 700.0;
const BERTH: f32 = 260.0;
const FIRE: f32 = 45.0;
const NOISE_COSTS: f32 = 14.0;
const A_WALK: f32 = 45.0;
/// The player's stand-in gets away from one nearer than the first, and goes round one nearer than the second.
const KEEPS_CLEAR: (f32, f32) = (260.0, 520.0);
/// Commandos heal very slowly (Jon): so much a second, once nothing has been seen for so long. The whole of it in an island day.
const HEALS: (f32, f32) = (0.055, 20.0);
/// A patrol carries more than its men have in their pouches: with nothing seen for so long each gets so many rounds a second again, for rifle and revolver.
const REFILLS: (f32, f32, f32) = (20.0, 0.5, 0.12);
const AN_HOUR: f32 = DAY_SECONDS / 24.0;
/// They lie down when they owe so much by day, or by night.
const TIRED: (f32, f32) = (4.0, 1.5);
/// Nothing seen of anybody for so long, and no word of him, before they do.
const CALM: f32 = 45.0;
const NO_NEWS: f32 = 90.0;
/// They sweep the country round where he was last seen for so long, and how much that counts against the way there.
const LAST_SEEN: f32 = 900.0;
const LIKELY: f32 = 4000.0;
/// How far word of him carries over the radio to the other groups, how far out it is, and how often it is given.
const RADIO: f32 = 5000.0;
const ROUGHLY: f32 = 150.0;
const GIVES_WORD: f32 = 8.0;
/// They spread out no farther than this from the one who leads, and spend so long on a house; they don't come back to it for so long.
const SPREADS: f32 = 450.0;
const A_HOUSE: f32 = 22.0;
const AGAIN: f32 = 300.0;
/// Holding their ground: for so long after the last of it they saw (and no longer than the second, if some of them never get ready), how far apart they
/// stand at most, how far they go forward at a time towards where it was, how long they stop there, and how often they do so before they go on
/// looking for the player. And how near somebody else's fight is theirs too.
const HOLDS: (f32, f32) = (12.0, 30.0);
/// (By the root of how many they are: a pulse that bursts hurts everything within 60 units.)
const CLOSE: f32 = 56.0;
const FORWARD: f32 = 170.0;
const STOPS: f32 = 5.0;
const BOUNDS: u32 = 3;
const THEIRS_TOO: f32 = 600.0;
/// Grenades: how many each man has, how near and far he throws, and how soon after another of them, and again himself.
const GRENADES: u32 = 2;
const THROWS: (f32, f32) = (135.0, 330.0);
const NEXT: (f32, f32) = (2.5, 9.0);
/// Panic, 0 to 1: a death near him counts for this, and this shared out among those who are left near him; how near; and how much of it
/// he gets over in an hour of the island.
const DEATH: (f32, f32) = (0.12, 0.6);
const NEARBY: f32 = 700.0;
const GETS_OVER: f32 = 0.12;
/// How far those that run go, how long they wait there with nothing about, and what is left of their panic then.
const RUNS: (f32, f32) = (1500.0, 2800.0);
const CATCHES_BREATH: f32 = 25.0;
const SHAKEN: f32 = 0.35;

/// The camps (Jon, 30 Dec 2026: "the commando teams camp and eat at night taking shifts to stand watch"). Dark enough to make one, and light enough to
/// leave it; how long a watch is (two hours of the island) and that one man in so many stands it; how far from the fire they lie and sit, and stand
/// watch; how long a meal takes; how far off their fire may be seen by hunters, how often one is looked for, and how far they go back to a camp.
const DARK: (f32, f32) = (0.4, 0.2);
const A_WATCH: f32 = 2.0 * AN_HOUR;
const ONE_IN: usize = 3;
const ROUND_FIRE: f32 = 46.0;
const OUTPOST: f32 = 135.0;
const A_MEAL: f32 = 20.0;
const FIRE_SHOWS: f32 = 900.0;
const FIRE_AGAIN: f32 = 4.0;
const GOES_BACK: f32 = 1200.0;

/// A camp for the night.
#[derive(Clone, Copy)]
pub struct Camp {
    pub fire: Fire,
    since: f32,
    shows_t: f32,
}

/// What a man does in camp.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Duty {
    Eats,
    Watches,
    Sleeps,
    /// By the fire: he has slept enough.
    Sits,
}

/// The man they are after: a stand-in for the player, who walks about the island and runs from what he sees.
#[derive(Clone, Default)]
pub struct Runner {
    walk: Decoy,
    /// He runs, for so much longer, that way.
    runs: f32,
    dir: f32,
}

impl Runner {
    pub fn reseed(&mut self, dice: u64) {
        self.walk.reseed(dice);
    }
}

/// Where a group holds its ground.
#[derive(Clone, Copy)]
pub struct Stand {
    pub at: (f32, f32),
    /// Where the enemy was last, and when.
    foe: (f32, f32),
    seen: f32,
    /// Since when they have been at this place, and how often they have gone forward from the first.
    since: f32,
    pub bounds: u32,
    /// How far from the middle they stand at most.
    pub wide: f32,
    /// Where the first of them are going, the others covering them, and since when.
    pub ahead: Option<((f32, f32), f32)>,
    /// Whose turn it is to go first; how often they have gone forward under fire; until when the same ones may lie, and from which of them on.
    turn: u32,
    pressed: u32,
    lie_t: f32,
    lie_from: Option<usize>,
}

#[derive(Clone, Default)]
pub struct Group {
    pub stand: Option<Stand>,
    pub tracker: Option<Tracker>,
    /// With no word of him they go from place to place: which they make for (`Watch::beats`), since when, and since when they have been there.
    pub beat: Option<(usize, f32, Option<f32>)>,
    /// Round a dinosaur that could turn on them: by way of there, until then.
    pub skirts: Option<((f32, f32), f32)>,
    /// How many seconds they have gone out of their way like that since they set out: their patience.
    detour: f32,
    /// Since when they have been resting.
    pub rest: Option<f32>,
    pub camp: Option<Camp>,
    think_t: f32,
    word_t: f32,
    /// The houses they have been through, and when.
    checked: Vec<(usize, f32)>,
    /// Those that ran, formed up again.
    pub again: bool,
}

/// What there is to a man besides his mind.
#[derive(Clone)]
pub struct Nerve {
    /// 0 to 1; and how much deaths count for him.
    pub panic: f32,
    takes: f32,
    pub runs: bool,
    /// Hours of sleep he owes.
    pub owed: f32,
    grenades: u32,
    nade_t: f32,
    /// The house he is to look into, whether he is at its door yet, and since when.
    house: Option<(usize, bool, f32)>,
    /// His own place when they hold, and for which of their places it was chosen.
    post: Option<((f32, f32), (f32, f32))>,
    route: Route,
    /// How long he has been at tonight's meal, and what he does in camp.
    meal: f32,
    pub duty: Option<Duty>,
    /// He is one of those who go first; until when he covers the others; whether it is his turn to lie down.
    van: bool,
    covers: f32,
    lies: bool,
    /// He ran, has pulled himself together and is on his way back to his group (still `runs`: he is no part of it yet).
    pub calm: bool,
    ran_at: f32,
    /// Seconds until he is down, if he is coming by parachute. (relief.rs)
    pub falls: f32,
}

impl Nerve {
    pub(super) fn grenades(&self) -> u32 {
        self.grenades
    }
    pub(super) fn set_grenades(&mut self, n: u32) {
        self.grenades = n.min(GRENADES);
    }
    pub fn new(rng: &mut Rng, owed: f32) -> Nerve {
        Nerve { panic: 0.0, takes: rng.range(0.8, 1.25), runs: false, owed, grenades: GRENADES, nade_t: 0.0, house: None, post: None, route: Route::default(), meal: 0.0, duty: None, van: false, covers: 0.0, lies: false, calm: false, ran_at: -1e9, falls: 0.0 }
    }
}

/// What the groups have in common, and the count of it all.
#[derive(Clone, Default)]
pub struct Watch {
    pub groups: Vec<Group>,
    pub split: bool,
    /// How many of the groups began at the portal.
    pub portal: usize,
    /// Bounds under fire, seconds that men have lain in a fight, and how many have come back to a group.
    pub pressed: u32,
    pub lain: f32,
    pub back: u32,
    nade_t: f32,
    /// Where those that ran are to meet, since when, and the group they are there.
    pub refuge: Option<((f32, f32), f32, Option<usize>)>,
    buried: Vec<u32>,
    /// How often a group made a stand, and went forward from one.
    pub stands: u32,
    pub forward: u32,
    pub thrown: u32,
    pub ran: u32,
    pub formed: u32,
    pub slept: f32,
    /// Camps made, meals eaten in them, and the hours men have stood watch.
    pub camps: u32,
    pub meals: u32,
    pub watched: f32,
    pub houses: u32,
    /// The places the groups sweep between them (the settlements, and the country in between), and when any of them was last there.
    pub beats: Vec<((f32, f32), f32)>,
    /// Where the player was last seen or heard, and when.
    pub last: Option<((f32, f32), f32)>,
    /// How many of them they have been to; dinosaurs they went round, and shot because that was quicker.
    pub combed: u32,
    pub skirted: u32,
    pub mown: u32,
    /// When they first had the player in sight, and for how long in all.
    pub found: Option<f32>,
    pub in_sight: f32,
    pub trailed: f32,
}

impl Man {
    /// He knows of a foe just now.
    pub fn fights(&self, w: &World, dinosaur: bool) -> bool {
        self.mind.foes.iter().any(|f| self.mind.t - f.at < 6.0 && (w.get(f.id).is_some() && !w.is_killer(f.id)) == dinosaur)
    }
}

impl Squad {
    /// The player's stand-in, while he lives.
    pub fn player(&self) -> Option<usize> {
        self.men.iter().position(|m| m.player.is_some())
    }
    /// The commandos still on their feet.
    pub fn troops(&self, w: &World) -> Vec<usize> {
        self.living(w).into_iter().filter(|&i| self.men[i].player.is_none()).collect()
    }
    /// How many commandos are alive, between steps too.
    pub fn troops_all(&self, w: &World) -> usize {
        self.men.iter().filter(|m| m.player.is_none() && m.body.as_ref().map_or(false, |s| s.end.is_none()) && w.get(m.id).map_or(false, |c| c.alive)).count()
    }
    pub fn name(&self, i: usize) -> String {
        if self.men[i].player.is_some() { "The Poacher".into() } else { format!("Commando {}", i + 1) }
    }
}

impl World {
    /// Places for the patrols: on land, far from the portal and from each other.
    pub(super) fn patrol_places(&self, from: (f32, f32), rng: &mut Rng) -> Vec<(f32, f32)> {
        let mut at: Vec<(f32, f32)> = Vec::new();
        for _ in 0..PATROLS {
            let far = |p: &(f32, f32)| at.iter().chain([&from]).map(|q| dist(p.0, p.1, q.0, q.1)).fold(9000.0, f32::min);
            let best = (0..160).map(|_| (rng.range(900.0, WORLD_W - 900.0), rng.range(900.0, WORLD_H - 900.0))).filter(|p| self.roomy(p.0, p.1, 60.0)).max_by(|a, b| far(a).total_cmp(&far(b)));
            at.extend(best);
        }
        at
    }

    /// Before the men's part of a step: deaths and nerve, rest, and where each group goes.
    pub(super) fn patrols_think(&mut self, q: &mut Squad, dt: f32) {
        let now = self.time;
        let troops = q.troops(self);
        q.watch.nade_t -= dt;
        self.nerves(q, &troops, dt);
        // (the portal: they stay together until the hunters there are dead, or nothing has been seen of it for a while)
        if !q.watch.split {
            let gone = q.first.iter().all(|&f| self.get(f).map_or(true, |c| !c.alive));
            let quiet = now - q.began > 60.0 && troops.iter().filter(|&&i| q.men[i].team < q.watch.portal).all(|&i| q.men[i].mind.foes.iter().all(|f| q.men[i].mind.t - f.at > CALM));
            if gone || quiet {
                q.watch.split = true;
                q.told.push((now - q.began, "They split up by groups to look for the Poacher".into()));
            }
        }
        self.stands(q, &troops);
        self.fires_burn(q, &troops, dt);
        for g in 0..q.watch.groups.len() {
            let mates: Vec<usize> = troops.iter().copied().filter(|&i| q.men[i].team == g && !q.men[i].nerve.runs).collect();
            // (the last of a group joins the nearest)
            if let [i] = mates[..] {
                let me = self.get(q.men[i].id).map_or((0.0, 0.0), |c| (c.x, c.y));
                let far = |j: usize| self.get(q.men[j].id).map_or(f32::MAX, |c| dist(c.x, c.y, me.0, me.1));
                if let Some(j) = troops.iter().copied().filter(|&j| j != i && !q.men[j].nerve.runs && q.men[j].team != g && troops.iter().filter(|&&k| q.men[k].team == q.men[j].team && !q.men[k].nerve.runs).count() < MOST).min_by(|&a, &b| far(a).total_cmp(&far(b))) {
                    q.men[i].team = q.men[j].team;
                    q.men[i].nerve.house = None;
                    continue;
                }
            }
            q.watch.groups[g].think_t -= dt;
            if mates.is_empty() || q.watch.groups[g].think_t > 0.0 || q.watch.groups[g].stand.is_some() || g < q.watch.portal && !q.watch.split {
                continue;
            }
            q.watch.groups[g].think_t += 0.5;
            let mut group = std::mem::take(&mut q.watch.groups[g]);
            self.camps(q, g, &mut group, &mates);
            self.rests(q, &mut group, &mates);
            let awake: Vec<(u32, f32)> = mates.iter().filter(|&&i| !asleep(&q.men[i])).map(|&i| (q.men[i].id, q.men[i].mind.aim)).collect();
            // (while they rest it keeps what it knows)
            if let Some(mut t) = if group.rest.is_none() { group.tracker.take() } else { None } {
                let mut none = Default::default();
                let marks = match q.player().map(|p| q.men[p].id) {
                    Some(id) => q.pack.track(id),
                    None => &mut none,
                };
                self.tracker_thinks(&mut t, &awake, marks, 0.5);
                q.watch.trailed += 0.5 * t.on_trail() as u32 as f32;
                group.tracker = Some(t);
            }
            self.beats(q, g, &mut group, &mates);
            self.skirts(q, &mut group, &mates);
            group.checked.retain(|c| now - c.1 < AGAIN);
            q.watch.groups[g] = group;
        }
    }

    /// Where each group holds its ground, and when it goes forward.
    fn stands(&mut self, q: &mut Squad, troops: &[usize]) {
        let now = self.time;
        for g in 0..q.watch.groups.len() {
            let mates: Vec<usize> = troops.iter().copied().filter(|&i| q.men[i].team == g && !q.men[i].nerve.runs).collect();
            if mates.is_empty() {
                q.watch.groups[g].stand = None;
                continue;
            }
            let places: Vec<(f32, f32)> = mates.iter().filter_map(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)).collect();
            // (the player is no reason to stop)
            let own = mates.iter().flat_map(|&i| q.men[i].mind.foes.iter()).find(|f| f.since.is_some() && self.is_killer(f.id)).map(|f| (f.x, f.y));
            let near = || q.calls.iter().filter(|c| self.is_killer(c.0)).map(|c| (c.1, c.2)).find(|c| places.iter().any(|p| dist(p.0, p.1, c.0, c.1) < THEIRS_TOO));
            let foe = own.or_else(near);
            let middle = |w: &World| {
                // (of those who are together; the place itself must have room for them)
                let (x, y) = places[0];
                let some: Vec<_> = places.iter().filter(|p| dist(p.0, p.1, x, y) < SPREADS).collect();
                let n = some.len() as f32;
                let m = (some.iter().map(|p| p.0).sum::<f32>() / n, some.iter().map(|p| p.1).sum::<f32>() / n);
                if w.roomy(m.0, m.1, 25.0) { m } else { *some.iter().min_by(|a, b| dist(a.0, a.1, m.0, m.1).total_cmp(&dist(b.0, b.1, m.0, m.1))).unwrap().to_owned() }
            };
            match (q.watch.groups[g].stand, foe) {
                (None, Some(f)) => {
                    q.watch.stands += 1;
                    q.watch.groups[g].stand = Some(Stand { at: middle(self), foe: f, seen: now, since: now, bounds: 0, wide: CLOSE * (mates.len() as f32).sqrt(), ahead: None, turn: 0, pressed: 0, lie_t: 0.0, lie_from: None });
                    q.watch.groups[g].rest = None;
                    for &i in &mates {
                        wakes(&mut q.men[i]);
                        q.men[i].nerve.house = None;
                    }
                }
                (Some(mut s), Some(f)) => {
                    // (met on their way forward: here, then)
                    if s.bounds > 0 && now - s.seen > STOPS && dist(middle(self).0, middle(self).1, s.at.0, s.at.1) > s.wide {
                        s.at = middle(self);
                    }
                    (s.foe, s.seen, s.bounds) = (f, now, 0);
                    // (forward under fire, if they are enough for it)
                    let d = dist(f.0, f.1, s.at.0, s.at.1);
                    let sound = mates.iter().filter_map(|&i| q.men[i].body.as_ref()).filter(|b| b.health > 50.0 && b.stunned <= 0.0).count();
                    if s.ahead.is_none() && s.pressed < PRESSES && now - s.since > PRESS_AFTER && mates.len() >= PRESS_WITH && sound * 3 >= mates.len() * 2 && (PRESS_AT.0..PRESS_AT.1).contains(&d) {
                        s.ahead = self.next_bound(&s, PRESS).map(|p| (p, now));
                        s.pressed += 1;
                        q.watch.pressed += s.ahead.is_some() as u32;
                    }
                    q.watch.groups[g].stand = Some(s);
                }
                (Some(mut s), None) => {
                    let there = places.iter().all(|p| dist(p.0, p.1, s.at.0, s.at.1) < s.wide + 60.0);
                    let fit = mates.iter().filter_map(|&i| q.men[i].body.as_ref()).all(|b| b.reload_t <= 0.0 && b.bandage_t <= 0.0 && (b.bleeding <= 0.0 || b.bandages == 0) && (b.loaded[1] >= 15 || b.spare[1] == 0));
                    let quiet = now - s.seen;
                    let waited = if s.bounds == 0 { quiet > HOLDS.0 } else { now - s.since > STOPS };
                    if s.ahead.is_some() {
                        // (the first of them are on their way: `shares_out` brings the others up)
                        self.shares_out(q, g, &mates);
                        continue;
                    }
                    if !(waited && there && fit) && now - s.since.max(s.seen) < HOLDS.1 {
                        continue;
                    }
                    let d = dist(s.foe.0, s.foe.1, s.at.0, s.at.1);
                    if s.bounds >= BOUNDS || d < 90.0 {
                        q.watch.groups[g].stand = None;
                        continue;
                    }
                    // (forward: some of them first, the others after them)
                    match self.next_bound(&s, FORWARD) {
                        Some(p) if van_of(mates.len()) > 0 => {
                            (s.ahead, s.bounds) = (Some((p, now)), s.bounds + 1);
                            q.watch.groups[g].stand = Some(s);
                            q.watch.forward += 1;
                        }
                        Some(p) => q.watch.groups[g].stand = Some(Stand { at: p, since: now, bounds: s.bounds + 1, ..s }),
                        None => q.watch.groups[g].stand = None,
                    }
                }
                (None, None) => {}
            }
            self.shares_out(q, g, &mates);
        }
    }

    /// The next place on the way to where the enemy was.
    fn next_bound(&self, s: &Stand, far: f32) -> Option<(f32, f32)> {
        let a = (s.foe.1 - s.at.1).atan2(s.foe.0 - s.at.0);
        let r = far.min(dist(s.foe.0, s.foe.1, s.at.0, s.at.1));
        [0.0f32, 0.4, -0.4, 0.8, -0.8].into_iter().map(|e| (s.at.0 + (a + e).cos() * r, s.at.1 + (a + e).sin() * r)).find(|p| self.roomy(p.0, p.1, 25.0))
    }

    /// Who of a group goes first, who covers, and who lies down: by how many they are.
    fn shares_out(&mut self, q: &mut Squad, g: usize, mates: &[usize]) {
        let (now, n) = (self.time, mates.len());
        for &i in mates {
            (q.men[i].nerve.van, q.men[i].nerve.lies) = (false, false);
        }
        let Some(mut s) = q.watch.groups[g].stand else { return };
        let van: Vec<usize> = (0..van_of(n)).map(|k| mates[(s.turn as usize * van_of(n) + k) % n]).collect();
        if let Some((p, since)) = s.ahead {
            let there = van.iter().all(|&i| self.get(q.men[i].id).map_or(true, |c| dist(c.x, c.y, p.0, p.1) < 85.0));
            if there || now - since > VAN_TAKES {
                // (down, and the others come up to them)
                for &i in &van {
                    q.men[i].nerve.covers = now + COVERS;
                }
                (s.at, s.since, s.ahead, s.turn) = (p, now, None, s.turn + 1);
            } else {
                for &i in &van {
                    q.men[i].nerve.van = true;
                }
            }
        }
        if now > s.lie_t {
            s.lie_t = now + q.rng.range(LIES_FOR.0, LIES_FOR.1);
            s.lie_from = if q.rng.chance(MIGHT_LIE) { Some(q.rng.below(n)) } else { None };
        }
        if let Some(from) = s.lie_from {
            // (not next to each other in the list: they stand on different sides)
            for k in 0..lie_of(n) {
                q.men[mates[(from + k * (n / 2).max(1)) % n]].nerve.lies = true;
            }
        }
        // (of those who cover the first lies, and the other kneels)
        if let Some(&i) = van.first().filter(|_| n > 2) {
            q.men[i].nerve.lies |= q.men[i].nerve.covers > now;
        }
        q.watch.groups[g].stand = Some(s);
    }

    /// How he holds himself among the others in a fight: lying down when it is his turn, kneeling while he covers, else as he would (squad.rs).
    pub(super) fn man_lies(&self, q: &mut Squad, i: usize, m: &Mind, friends: &[(f32, f32)], o: &mut Orders, dt: f32) {
        let s = self.spy.as_ref().unwrap();
        let v = &q.men[i].nerve;
        let holds = q.watch.groups.get(q.men[i].team).map_or(false, |g| g.stand.is_some()) && !v.runs;
        let near = m.foes.iter().filter(|f| m.t - f.at < 1.5).map(|f| dist(f.x, f.y, s.x, s.y)).fold(f32::MAX, f32::min);
        let covers = v.covers > self.time;
        let post = v.post.map_or(f32::MAX, |p| dist(p.0 .0, p.0 .1, s.x, s.y));
        // (not behind a friend; and once he is down he keeps his head down when pulses come, for getting up takes longer than they do)
        let clear = self.friend_in_way((s.x, s.y), m.aim, friends, 640.0, false).is_none();
        let down = holds && !v.van && (v.lies || covers) && near > LIES_AT.0 && post < LIES_AT.1 && clear && (!o.dodge || s.stance == Stance::Prone) && s.dodge_t <= 0.0 && !s.swimming && !self.indoors(s.x, s.y);
        let lies = down && v.lies;
        if down {
            (o.go, o.sprint, o.dodge) = ((0.0, 0.0), false, false);
        }
        if lies {
            (o.crouch, o.prone) = (false, s.stance != Stance::Prone && s.up_t <= 0.0);
            q.watch.lain += dt * (s.stance == Stance::Prone) as u32 as f32;
        } else if s.stance == Stance::Prone {
            // (up: to a crouch, or on his feet if he has to move)
            (o.crouch, o.prone) = if down { (true, false) } else { (false, true) };
        } else if down {
            o.crouch = s.stance != Stance::Crouched && s.up_t <= 0.0;
        }
    }

    /// The group one who ran goes back to: his own, if any of it are left and it has room, or else the nearest that has.
    fn home(&self, q: &Squad, i: usize) -> Option<(usize, (f32, f32))> {
        let at = self.get(q.men[i].id).map(|c| (c.x, c.y))?;
        let mut all: Vec<(usize, usize, (f32, f32))> = Vec::new();
        for (j, m) in q.men.iter().enumerate() {
            if j == i || m.player.is_some() || m.nerve.runs {
                continue;
            }
            let Some(c) = self.get(m.id).filter(|c| c.alive) else { continue };
            match all.iter_mut().find(|a| a.0 == m.team) {
                Some(a) => a.1 += 1,
                None => all.push((m.team, 1, (c.x, c.y))),
            }
        }
        all.iter().filter(|a| a.1 < MOST).min_by(|a, b| {
            let v = |a: &(usize, usize, (f32, f32))| if a.0 == q.men[i].team { 0.0 } else { dist(a.2 .0, a.2 .1, at.0, at.1) };
            v(a).total_cmp(&v(b))
        }).map(|a| (a.0, a.2))
    }

    /// His own place while his group holds its ground: near its middle, apart from the others; every other man behind something, seen from
    /// where the enemy was, and the rest with a view of it.
    pub(super) fn man_post(&self, q: &mut Squad, i: usize) -> Option<(f32, f32)> {
        let mut s = q.watch.groups[q.men[i].team].stand?;
        if let Some((p, _)) = s.ahead.filter(|_| q.men[i].nerve.van) {
            (s.at, s.wide) = (p, 60.0);
        }
        if let Some((p, _)) = q.men[i].nerve.post.filter(|p| p.1 == s.at) {
            return Some(p);
        }
        let taken: Vec<(f32, f32)> = q.men.iter().enumerate().filter(|(j, m)| *j != i && m.body.as_ref().map_or(false, |b| b.end.is_none())).filter_map(|(_, m)| m.nerve.post.filter(|p| p.1 == s.at).map(|p| p.0)).collect();
        let (x, y) = self.get(q.men[i].id).map_or(s.at, |c| (c.x, c.y));
        let mut best = (f32::MIN, s.at);
        for _ in 0..24 {
            let (a, r) = (q.rng.range(0.0, std::f32::consts::TAU), s.wide * q.rng.f().sqrt());
            let p = (s.at.0 + a.cos() * r, s.at.1 + a.sin() * r);
            if !self.roomy(p.0, p.1, 10.0) {
                continue;
            }
            let seen = self.view_share(s.foe.0, s.foe.1, p.0, p.1) > 0.0 && self.line_of_sight(s.foe.0, s.foe.1, p.0, p.1) && !self.view_blocked(s.foe.0, s.foe.1, p.0, p.1, 8.0);
            let near = taken.iter().map(|t| dist(t.0, t.1, p.0, p.1)).fold(80.0, f32::min);
            let v = near * 2.0 - dist(x, y, p.0, p.1) * 0.3 + if seen == (i % 2 == 0) { 70.0 } else { 0.0 };
            if v > best.0 {
                best = (v, p);
            }
        }
        q.men[i].nerve.post = Some((best.1, s.at));
        Some(best.1)
    }

    /// Nothing in sight, but they hold: at his place, low, seeing to his guns and wounds, and looking his way. `None`: they don't hold.
    pub(super) fn man_holds(&mut self, q: &mut Squad, i: usize, m: &mut Mind, rng: &mut Rng, dt: f32) -> Option<Orders> {
        let post = self.man_post(q, i)?;
        let stand = q.watch.groups[q.men[i].team].stand?;
        let (x, y) = self.spy.as_ref().map(|s| (s.x, s.y))?;
        let far = dist(post.0, post.1, x, y);
        let next = if far > 20.0 { Some(self.man_goes(q, i, m, rng, post, dt)) } else { None };
        let s = self.spy.as_ref().unwrap();
        let mut o = sees_to_himself(s);
        m.opened = true;
        // (two of three watch where it was, the others the rest of the way round)
        let to = (stand.foe.1 - y).atan2(stand.foe.0 - x);
        let mut a = if i % 3 < 2 { to } else { (y - stand.at.1).atan2(x - stand.at.0) } + (m.t * 0.8 + i as f32).sin() * 0.7;
        if let Some(n) = next {
            a = (n.1 - y).atan2(n.0 - x);
            o.go = (a.cos(), a.sin());
            o.sprint = far > 150.0 && s.stamina > 4.0 && !s.winded && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        }
        o.crouch = next.is_none() != (s.stance == Stance::Crouched) && s.up_t <= 0.0;
        m.aim += turn_between(a, m.aim) * (1.0 - (-dt * 6.0f32).exp());
        o.look = Some((x + m.aim.cos() * 100.0, y + m.aim.sin() * 100.0));
        Some(o)
    }

    fn nerves(&mut self, q: &mut Squad, troops: &[usize], dt: f32) {
        let now = self.time;
        let dead: Vec<(u32, f32, f32)> = q.men.iter().filter(|m| m.player.is_none() && !q.watch.buried.contains(&m.id)).filter_map(|m| m.body.as_ref().filter(|s| s.end.is_some()).map(|s| (m.id, s.x, s.y))).collect();
        for &(id, x, y) in &dead {
            q.watch.buried.push(id);
            let near: Vec<usize> = troops.iter().copied().filter(|&i| self.get(q.men[i].id).map_or(false, |c| dist(c.x, c.y, x, y) < NEARBY)).collect();
            for &i in &near {
                let v = &mut q.men[i].nerve;
                v.panic = (v.panic + v.takes * (DEATH.0 + DEATH.1 / near.len() as f32)).min(1.0);
            }
        }
        for &i in troops {
            let knows = q.men[i].mind.foes.iter().any(|f| q.men[i].mind.t - f.at < CALM);
            let quiet = q.men[i].mind.foes.iter().all(|f| q.men[i].mind.t - f.at > CATCHES_BREATH) && now - q.men[i].nerve.ran_at > CATCHES_BREATH;
            let v = &mut q.men[i].nerve;
            v.nade_t -= dt;
            if v.runs {
                // (Jon, 31 Dec 2026: "no longer part of the group, until they regain their composure and head back to rejoin")
                if v.calm && v.panic >= 1.0 {
                    (v.calm, v.ran_at) = (false, now);
                } else if !v.calm && quiet {
                    (v.calm, v.panic) = (true, SHAKEN);
                    let name = q.name(i);
                    q.told.push((now - q.began, format!("{name} has pulled himself together")));
                } else if v.calm {
                    let me = self.get(q.men[i].id).map_or((0.0, 0.0), |c| (c.x, c.y));
                    if let Some((g, _)) = self.home(q, i).filter(|h| dist(h.1 .0, h.1 .1, me.0, me.1) < REJOINS) {
                        let m = &mut q.men[i];
                        (m.nerve.runs, m.nerve.calm, m.nerve.post, m.team) = (false, false, None, g);
                        q.watch.back += 1;
                        let name = q.name(i);
                        q.told.push((now - q.began, format!("{name} is back, with group {}", g + 1)));
                    }
                }
                continue;
            }
            if v.panic >= 1.0 {
                (v.runs, v.calm, v.van, v.lies, v.ran_at) = (true, false, false, false, now);
                v.house = None;
                q.watch.ran += 1;
                let name = q.name(i);
                q.told.push((now - q.began, format!("{name} has lost his nerve and runs")));
                self.finds_refuge(q, i);
            } else if !knows {
                v.panic = (v.panic - GETS_OVER * dt / AN_HOUR).max(0.0);
            }
        }
        // those that ran: together again
        let Some(((x, y), _, group)) = q.watch.refuge else { return };
        let there: Vec<usize> = troops.iter().copied().filter(|&i| q.men[i].nerve.runs && self.get(q.men[i].id).map_or(false, |c| dist(c.x, c.y, x, y) < 260.0)).collect();
        let still_run = troops.iter().filter(|&&i| q.men[i].nerve.runs).count();
        let safe = there.iter().all(|&i| q.men[i].mind.foes.iter().all(|f| q.men[i].mind.t - f.at > CATCHES_BREATH));
        // (only those who have no group to go back to make a new one)
        let lost: Vec<usize> = if safe { there.iter().copied().filter(|&i| q.men[i].nerve.calm && self.home(q, i).is_none()).take(MOST).collect() } else { Vec::new() };
        if there.is_empty() {
            if still_run == 0 {
                q.watch.refuge = None;
            }
            return;
        }
        if !safe {
            // (found there as well: on to another place)
            if there.iter().any(|&i| q.men[i].mind.foes.iter().any(|f| q.men[i].mind.t - f.at < 1.0)) {
                q.watch.refuge = None;
                self.finds_refuge(q, there[0]);
            }
            return;
        }
        if lost.is_empty() {
            return;
        }
        // (`home` has seen to it that every group there is is full)
        let _ = group;
        let g = {
            let mut fresh = self.a_group(q);
            fresh.again = true;
            q.watch.groups.push(fresh);
            q.watch.formed += 1;
            q.told.push((now - q.began, "Those who ran have formed up again, far off".into()));
            q.watch.groups.len() - 1
        };
        for i in lost {
            let m = &mut q.men[i];
            (m.nerve.runs, m.nerve.calm, m.nerve.panic, m.team) = (false, false, SHAKEN, g);
        }
        q.watch.refuge = Some(((x, y), now, Some(g)));
    }

    /// Somewhere far from all that is after them.
    fn finds_refuge(&mut self, q: &mut Squad, i: usize) {
        let Some(me) = self.get(q.men[i].id).map(|c| (c.x, c.y)) else { return };
        let danger: Vec<(f32, f32)> = q.men.iter().flat_map(|m| m.mind.foes.iter().filter(|f| m.mind.t - f.at < 60.0).map(|f| (f.x, f.y))).chain([me]).collect();
        let safe = |p: (f32, f32)| danger.iter().map(|d| dist(d.0, d.1, p.0, p.1)).fold(f32::MAX, f32::min);
        if q.watch.refuge.map_or(false, |r| safe(r.0) > 1200.0 && dist(r.0 .0, r.0 .1, me.0, me.1) < RUNS.1 * 1.5) {
            return;
        }
        let mut best = (f32::MIN, None);
        for _ in 0..80 {
            let (a, r) = (q.rng.range(0.0, std::f32::consts::TAU), q.rng.range(RUNS.0, RUNS.1));
            let p = (me.0 + a.cos() * r, me.1 + a.sin() * r);
            if self.roomy(p.0, p.1, 40.0) {
                let v = safe(p) - 0.4 * r;
                if v > best.0 && self.long_way(me, p).is_some() {
                    best = (v, Some(p));
                }
            }
        }
        if let Some(p) = best.1 {
            q.watch.refuge = Some((p, self.time, None));
        }
    }

    /// A group that knows nothing yet.
    pub(super) fn a_group(&mut self, q: &mut Squad) -> Group {
        let dice = q.rng.below(1 << 30) as u64 + 1;
        let tracker = self.hunt.as_ref().and_then(|h| Tracker::new(h, dice)).or_else(|| q.watch.groups.iter().find_map(|g| g.tracker.clone()));
        Group { tracker, ..Default::default() }
    }

    /// Nothing seen for a while, and no fresh word of the player.
    fn is_calm(&self, q: &Squad, g: &Group, mates: &[usize]) -> bool {
        mates.iter().all(|&i| q.men[i].mind.foes.iter().all(|f| q.men[i].mind.t - f.at > CALM)) && g.tracker.as_ref().map_or(true, |t| !t.on_trail() && t.news(self.time) > NO_NEWS)
    }

    /// Dry land out of doors, with room for a man.
    fn good_ground(&self, p: (f32, f32)) -> bool {
        self.roomy(p.0, p.1, 10.0) && !self.drinkable_at(p.0, p.1) && self.wet_to(p.0, p.1) <= 0.0
    }

    /// How many of twelve places round a fire at `c` are good (six by it, six where the watch stands).
    fn camp_room(&self, c: (f32, f32)) -> u32 {
        (0..12).filter(|&n| {
            let (a, r) = ((n % 6) as f32 * std::f32::consts::TAU / 6.0, if n < 6 { ROUND_FIRE } else { OUTPOST });
            self.good_ground((c.0 + a.cos() * r, c.1 + a.sin() * r))
        }).count() as u32
    }

    /// The place of the `k`th of `of` men, `r` from the fire at `c`: as near to it as there is good ground.
    fn camp_place(&self, k: usize, of: usize, c: (f32, f32), r: f32) -> (f32, f32) {
        let a = k as f32 / of.max(1) as f32 * std::f32::consts::TAU;
        let at = |e: f32, r: f32| (c.0 + (a + e).cos() * r, c.1 + (a + e).sin() * r);
        [(0.0f32, 1.0f32), (0.3, 1.0), (-0.3, 1.0), (0.0, 0.7), (0.0, 1.3), (0.0, 0.5)].into_iter().map(|e| at(e.0, r * e.1)).find(|p| self.good_ground(*p)).unwrap_or(at(0.0, r))
    }

    /// Night falls, and all is quiet: they light a fire, eat, and sleep in turns until it gets light.
    fn camps(&mut self, q: &mut Squad, n: usize, g: &mut Group, mates: &[usize]) {
        let now = self.time;
        let dark = sleep::night_depth(self.time_of_day());
        let places: Vec<(f32, f32)> = mates.iter().filter_map(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)).collect();
        let Some(&(x, y)) = places.first() else { return };
        if let Some(c) = g.camp {
            if dark < DARK.1 || dist(x, y, c.fire.x, c.fire.y) > GOES_BACK {
                g.camp = None;
                g.rest = None;
                for &i in mates {
                    wakes(&mut q.men[i]);
                    q.men[i].nerve.duty = None;
                }
                q.told.push((now - q.began, format!("Group {} breaks camp", n + 1)));
                return;
            }
        }
        if !self.is_calm(q, g, mates) {
            return;
        }
        if g.camp.is_none() && dark > DARK.0 {
            // (room for all of them, out of doors and on dry land: the best of the places near by)
            let spots: Vec<(f32, f32)> = (0..90).map(|t| { let (a, r) = (q.rng.range(0.0, std::f32::consts::TAU), t as f32 * 5.0); (x + a.cos() * r, y + a.sin() * r) }).collect();
            let at = spots.into_iter().filter(|p| self.good_ground(*p)).map(|p| (self.camp_room(p), p)).fold(None, |best: Option<(u32, (f32, f32))>, o| if best.map_or(true, |b| o.0 > b.0) { Some(o) } else { best });
            let at = at.filter(|b| b.0 >= 9).map(|b| b.1);
            let Some(at) = at else { return };
            g.camp = Some(Camp { fire: Fire::lit(at.0, at.1), since: now, shows_t: FIRE_AGAIN });
            for &i in mates {
                (q.men[i].nerve.meal, q.men[i].nerve.house) = (0.0, None);
            }
            q.watch.camps += 1;
            q.told.push((now - q.began, format!("Group {} makes camp for the night", n + 1)));
        }
        let Some(c) = g.camp else { return };
        g.rest.get_or_insert(now);
        // whose watch it is; a pair takes turns
        let turn = ((now - c.since) / A_WATCH) as usize;
        let every = ONE_IN.min(mates.len().max(1));
        for (k, &i) in mates.iter().enumerate() {
            // (in his own place, or as near as he gets)
            let place = self.camp_place(k, mates.len(), (c.fire.x, c.fire.y), ROUND_FIRE);
            let there = self.get(q.men[i].id).map_or(false, |m| dist(m.x, m.y, place.0, place.1) < 18.0 || now - c.since > A_MEAL * 1.5 && dist(m.x, m.y, c.fire.x, c.fire.y) < ROUND_FIRE + 40.0);
            let man = &mut q.men[i];
            let duty = if (k + turn) % every == 0 {
                Duty::Watches
            } else if man.nerve.meal < A_MEAL {
                Duty::Eats
            } else if man.nerve.owed > if asleep(man) { 0.0 } else { 0.5 } {
                Duty::Sleeps
            } else {
                Duty::Sits
            };
            man.nerve.duty = Some(duty);
            let owed = man.nerve.owed;
            if let Some(s) = man.body.as_mut() {
                if duty != Duty::Sleeps {
                    s.kit.asleep = false;
                } else if there && !s.kit.asleep && !s.moving && !s.swimming && s.reload_t <= 0.0 && s.bandage_t <= 0.0 {
                    (s.kit.asleep, s.kit.alarm, s.kit.owed) = (true, false, owed);
                }
            }
        }
    }

    /// Their fires burn, and by night a hunter that knows of nobody sees them from afar. (Rain is left out, as the battles have none.)
    fn fires_burn(&mut self, q: &mut Squad, troops: &[usize], dt: f32) {
        for g in 0..q.watch.groups.len() {
            let Some(mut c) = q.watch.groups[g].camp else { continue };
            let man = troops.iter().copied().filter(|&i| q.men[i].team == g).filter_map(|i| self.get(q.men[i].id)).map(|m| (dist(m.x, m.y, c.fire.x, c.fire.y), m.id)).min_by(|a, b| a.0.total_cmp(&b.0));
            // (they keep it going as long as they are there)
            let Some((_, man)) = man.filter(|m| m.0 < GOES_BACK) else {
                q.watch.groups[g].camp = None;
                continue;
            };
            c.shows_t -= dt;
            if c.shows_t <= 0.0 {
                c.shows_t = FIRE_AGAIN;
                self.pack_sees_fire(q, man, (c.fire.x, c.fire.y), FIRE_SHOWS);
            }
            q.watch.groups[g].camp = Some(c);
        }
    }

    /// When they lie down, and who.
    fn rests(&mut self, q: &mut Squad, g: &mut Group, mates: &[usize]) {
        let now = self.time;
        let calm = self.is_calm(q, g, mates);
        if g.camp.is_some() && calm {
            return; // (as they do in camp)
        }
        let owed = mates.iter().map(|&i| q.men[i].nerve.owed).sum::<f32>() / mates.len() as f32;
        let night = sleep::night_depth(self.time_of_day()) > 0.4;
        match g.rest {
            None if calm && owed > if night { TIRED.1 } else { TIRED.0 } => g.rest = Some(now),
            Some(_) if !calm => {
                g.rest = None;
                for &i in mates {
                    wakes(&mut q.men[i]);
                }
            }
            Some(_) => {
                let abed = mates.iter().filter(|&&i| asleep(&q.men[i])).count();
                let mut tired: Vec<usize> = mates.iter().copied().filter(|&i| q.men[i].nerve.owed > 0.5 && !asleep(&q.men[i])).collect();
                if tired.is_empty() && abed == 0 {
                    g.rest = None;
                    return;
                }
                // (never all of them)
                tired.sort_by(|&a, &b| q.men[b].nerve.owed.total_cmp(&q.men[a].nerve.owed));
                for &i in tired.iter().take((mates.len() / 2).max(1).saturating_sub(abed)) {
                    let (owed, ready) = (q.men[i].nerve.owed, q.men[i].body.as_ref().map_or(false, |s| !s.moving && !s.swimming && s.reload_t <= 0.0 && s.bandage_t <= 0.0));
                    if let Some(s) = q.men[i].body.as_mut().filter(|_| ready) {
                        (s.kit.asleep, s.kit.alarm, s.kit.owed) = (true, false, owed);
                    }
                }
            }
            _ => {}
        }
    }

    /// His sleep and his rations: `m` is in the world.
    pub(super) fn man_keeps(&mut self, q: &mut Squad, i: usize, dt: f32) {
        let s = self.spy.as_mut().unwrap();
        (s.kit.food, s.kit.wet, s.kit.ill) = (1.0, 1.0, 0.0);
        if q.men[i].player.is_some() {
            s.kit.owed = 0.0;
            return;
        }
        let rests = q.watch.groups.get(q.men[i].team).map_or(false, |g| g.rest.is_some());
        let v = &mut q.men[i].nerve;
        let hours = dt / AN_HOUR;
        if s.kit.asleep {
            v.owed = (v.owed - hours).max(0.0);
            q.watch.slept += hours;
            if q.calls.iter().any(|c| dist(c.1, c.2, s.x, s.y) < COMES) {
                s.kit.asleep = false;
            }
        } else {
            v.owed += hours * SLEEPS / (24.0 - SLEEPS);
            if v.duty == Some(Duty::Watches) && rests {
                q.watch.watched += hours;
            }
        }
        s.kit.owed = v.owed;
        let (id, bleeds) = (s.id, s.bleeding > 0.0);
        let m = &q.men[i].mind;
        if m.foes.iter().all(|f| m.t - f.at > REFILLS.0) {
            for (g, rate) in [(1, REFILLS.1), (0, REFILLS.2)] {
                if s.spare[g] < GUNS[g].most && q.rng.chance(rate * dt) {
                    s.spare[g] += 1;
                }
            }
        }
        if !bleeds && m.foes.iter().all(|f| m.t - f.at > HEALS.1) {
            if let Some(&j) = self.index.get(&id) {
                let c = &mut self.creatures[j];
                if c.alive && c.health < HEALTH {
                    c.health = (c.health + HEALS.0 * dt).min(HEALTH);
                    self.spy.as_mut().unwrap().health = c.health;
                }
            }
        }
    }

    /// Where a group goes that has no word of him: to the place nobody has been to for longest, not too far off, where no other group is going.
    fn beats(&mut self, q: &mut Squad, g: usize, group: &mut Group, mates: &[usize]) {
        let now = self.time;
        if q.watch.beats.is_empty() {
            let mut all: Vec<(f32, f32)> = self.nav.as_ref().map_or(Vec::new(), |n| n.ruins.settlements.iter().map(|s| (s.x, s.y)).collect());
            let n = (WORLD_W / BEATS) as i32;
            for k in 0..n * n {
                let p = (((k % n) as f32 + 0.5) * WORLD_W / n as f32, ((k / n) as f32 + 0.5) * WORLD_H / n as f32);
                // (a dry place near it)
                let at = (0..12).map(|t| { let (a, r) = (t as f32 * 2.4, t as f32 * 45.0); (p.0 + a.cos() * r, p.1 + a.sin() * r) }).find(|&p| self.good_ground(p));
                if let Some(at) = at.filter(|a| all.iter().all(|o| dist(o.0, o.1, a.0, a.1) > BEATS * 0.6)) {
                    all.push(at);
                }
            }
            q.watch.beats = all.into_iter().map(|p| (p, -1e4)).collect();
        }
        let Some(me) = mates.iter().find(|&&i| !asleep(&q.men[i])).and_then(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)) else { return };
        for b in &mut q.watch.beats {
            if dist(b.0 .0, b.0 .1, me.0, me.1) < IS_THERE * 2.0 && group.beat.map_or(true, |k| k.2.is_some()) {
                b.1 = now;
            }
        }
        let led = group.tracker.as_ref().map_or(false, |t| t.on_trail() || t.news(now) < NO_NEWS);
        if group.rest.is_some() || led {
            group.beat = None;
            return;
        }
        if let Some(b) = self.port_beat(q, g) {
            // (they hold the port: betrayal.rs)
            let p = q.watch.beats[b].0;
            let there = group.beat.filter(|k| k.0 == b).and_then(|k| k.2).or((dist(p.0, p.1, me.0, me.1) < IS_THERE).then_some(now));
            group.beat = Some((b, now, there));
            return;
        }
        if let Some((b, since, there)) = group.beat {
            let (p, _) = q.watch.beats[b];
            let town = self.town_at(p.0, p.1).is_some();
            match there {
                None if dist(p.0, p.1, me.0, me.1) < IS_THERE => {
                    group.beat = Some((b, since, Some(now)));
                    q.watch.combed += 1;
                }
                None if now - since > GIVES_UP => (q.watch.beats[b].1, group.beat) = (now, None),
                Some(t) if now - t > if town { AT_PLACE.0 } else { AT_PLACE.1 } => (q.watch.beats[b].1, group.beat) = (now, None),
                _ => return,
            }
            if group.beat.is_some() {
                return;
            }
        }
        let taken: Vec<usize> = q.watch.groups.iter().enumerate().filter(|(o, _)| *o != g).filter_map(|(_, o)| o.beat.map(|b| b.0)).collect();
        // (the country round where he was last seen first, farther out the longer ago that is: he gets away at a walk)
        let last = q.watch.last.filter(|l| now - l.1 < LAST_SEEN);
        let likely = |p: (f32, f32)| last.map_or(0.0, |(l, at)| (LIKELY - (dist(p.0, p.1, l.0, l.1) - (now - at) * 25.0).max(0.0)).max(0.0));
        let worth = |(n, b): &(usize, &((f32, f32), f32))| (now - b.1).min(1500.0) * 3.0 - dist(b.0 .0, b.0 .1, me.0, me.1) + (*n as f32 * 7.3 + g as f32).sin() * 500.0 + likely(b.0) - taken.iter().map(|&t| (2500.0 - dist(q.watch.beats[t].0 .0, q.watch.beats[t].0 .1, b.0 .0, b.0 .1)).max(0.0)).fold(0.0, f32::max);
        let next = q.watch.beats.iter().enumerate().filter(|(n, b)| !taken.contains(n) && dist(b.0 .0, b.0 .1, me.0, me.1) > IS_THERE * 2.0).max_by(|a, b| worth(a).total_cmp(&worth(b))).map(|b| b.0);
        (group.beat, group.detour) = (next.map(|b| (b, now, None)), 0.0);
    }

    /// A dinosaur in their way that could turn on them: round it, or through it if that is quicker.
    fn skirts(&mut self, q: &mut Squad, group: &mut Group, mates: &[usize]) {
        let now = self.time;
        let mows = std::mem::take(&mut self.muster.mows);
        self.muster.mows = mows.into_iter().filter(|&id| self.get(id).map_or(false, |c| c.alive)).collect();
        let Some(me) = mates.iter().find(|&&i| !asleep(&q.men[i])).and_then(|&i| self.get(q.men[i].id)).map(|c| (c.x, c.y)) else { return };
        if group.skirts.map_or(false, |s| now > s.1 || dist(s.0 .0, s.0 .1, me.0, me.1) < 50.0) {
            group.skirts = None;
        }
        if group.rest.is_some() {
            return;
        }
        let goal = match group.beat { Some((b, _, None)) => q.watch.beats[b].0, Some(_) => return, None => group.tracker.as_ref().map_or(me, |t| t.goal()) };
        let left = dist(goal.0, goal.1, me.0, me.1);
        if left < 120.0 {
            return;
        }
        // (it wears off once nothing is in their way)
        group.detour = if group.skirts.is_some() { group.detour + 0.5 } else { (group.detour - 0.1).max(0.0) };
        let to = group.skirts.map_or(goal, |s| s.0);
        let a = (to.1 - me.1).atan2(to.0 - me.0);
        let ahead = SEES_BEAST.min(dist(to.0, to.1, me.0, me.1));
        // (how near they would pass it, going on as they are)
        let passes = |c: &Creature| {
            let (dx, dy) = (c.x - me.0, c.y - me.1);
            let along = (dx * a.cos() + dy * a.sin()).clamp(0.0, ahead);
            dist(c.x, c.y, me.0 + a.cos() * along, me.1 + a.sin() * along)
        };
        let known = |id: u32| self.muster.beasts.contains(&id) || self.muster.ids.contains(&id) || self.is_killer(id);
        let mut way: Vec<Creature> = self.creatures.iter().filter(|c| dist(c.x, c.y, me.0, me.1) < SEES_BEAST && squad::could_turn(c) && !known(c.id) && !self.creeps_near(c, me) && !self.muster.mows.contains(&c.id) && passes(c) < BERTH && self.line_of_sight(me.0, me.1, c.x, c.y)).copied().collect();
        way.sort_by(|a, b| dist(a.x, a.y, me.0, me.1).total_cmp(&dist(b.x, b.y, me.0, me.1)));
        let Some(first) = way.first().copied() else { return };
        // (to either side, wide of all of them)
        let b = (first.y - me.1).atan2(first.x - me.0);
        let side = |s: f32| {
            let e = b + s * std::f32::consts::FRAC_PI_2;
            (1..=10).map(|n: i32| BERTH * (0.85 + n as f32 * 0.25)).map(|r| (first.x + e.cos() * r, first.y + e.sin() * r)).find(|p| self.good_ground(*p) && way.iter().all(|c| dist(c.x, c.y, p.0, p.1) > BERTH * 0.95))
                .map(|p| (dist(me.0, me.1, p.0, p.1) + dist(p.0, p.1, goal.0, goal.1) - left, p))
        };
        let round = [side(1.0), side(-1.0)].into_iter().flatten().min_by(|a, b| a.0.total_cmp(&b.0));
        let kills = way.iter().map(|c| c.health).sum::<f32>() / (FIRE * mates.len() as f32) + NOISE_COSTS - group.detour * 0.6;
        match round {
            Some((more, p)) if more / A_WALK <= kills => {
                q.watch.skirted += group.skirts.is_none() as u32;
                group.skirts = Some((p, now + 14.0));
            }
            _ => {
                q.watch.mown += way.len() as u32;
                self.muster.mows.extend(way.iter().map(|c| c.id));
            }
        }
    }

    /// The player's stand-in: about the island, and away from whoever he sees.
    pub(super) fn runner_wants(&mut self, r: &mut Runner, dt: f32) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        let foes: Vec<(f32, f32)> = self.muster.ids.iter().filter(|&&id| id != s.id).chain(&self.killer_ids).chain(&self.muster.beasts).chain(&self.muster.menaces).filter_map(|&id| self.get(id)).filter(|c| c.alive && dist(c.x, c.y, x, y) < 480.0 && self.spy_sees(c.x, c.y, 10.0)).map(|c| (c.x, c.y)).collect();
        let (bleeds, fresh) = (s.bleeding > 0.0 && s.bandages > 0 && s.bandage_t <= 0.0 && foes.is_empty(), s.stamina > 5.0 && !s.winded);
        if !foes.is_empty() {
            let (mut ax, mut ay) = (0.0, 0.0);
            for f in &foes {
                let d = dist(f.0, f.1, x, y).max(20.0);
                (ax, ay) = (ax + (x - f.0) / d / d, ay + (y - f.1) / d / d);
            }
            if r.runs < 3.5 {
                r.walk.elsewhere();
                let a = ay.atan2(ax);
                r.dir = [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5, 2.2, -2.2].into_iter().map(|e| a + e).find(|a| self.walks_clear((x, y), (x + a.cos() * 90.0, y + a.sin() * 90.0))).unwrap_or(a);
                r.runs = 4.0;
            }
        }
        r.runs -= dt;
        if r.runs > 0.0 {
            // (round what is in his way)
            if !self.walks_clear((x, y), (x + r.dir.cos() * 40.0, y + r.dir.sin() * 40.0)) {
                r.dir += 0.7;
            }
            return Orders { go: (r.dir.cos(), r.dir.sin()), sprint: fresh, look: Some((x + r.dir.cos() * 90.0, y + r.dir.sin() * 90.0)), ..Default::default() };
        }
        // (Jon, 31 Dec 2026: "the poacher is no longer fighting dinosaurs to survive, he is actively trying not to get caught": those that could turn on
        // him he goes round, low, before they notice him)
        let near = self.creatures.iter().filter(|c| squad::could_turn(c) && !self.is_killer(c.id)).map(|c| (dist(c.x, c.y, x, y), c.x, c.y)).filter(|c| c.0 < KEEPS_CLEAR.1 && self.spy_sees(c.1, c.2, 10.0)).min_by(|a, b| a.0.total_cmp(&b.0));
        let mut o = self.decoy_walks(&mut r.walk, dt);
        if let Some((d, cx, cy)) = near {
            let away = (y - cy).atan2(x - cx);
            let go = o.go.1.atan2(o.go.0);
            // (straight off if it is near, else past it)
            let side = if turn_between(go, away) > 0.0 { 1.0 } else { -1.0 };
            let a = if d < KEEPS_CLEAR.0 { away } else { away + side * 1.35 };
            if turn_between(go, away).abs() > 1.35 || d < KEEPS_CLEAR.0 {
                let a = [0.0f32, 0.4, -0.4, 0.9, -0.9, 1.4, -1.4].into_iter().map(|e| a + e).find(|a| self.walks_clear((x, y), (x + a.cos() * 70.0, y + a.sin() * 70.0))).unwrap_or(a);
                o.go = (a.cos(), a.sin());
            }
            o.look = Some((cx, cy));
        }
        let s = self.spy.as_ref().unwrap();
        o.crouch = near.is_some() != (s.stance == Stance::Crouched) && s.up_t <= 0.0;
        o.bandage = bleeds;
        o
    }

    /// Man `i` sees or hears the player: his group knows, and the others within reach of the radio.
    pub(super) fn gives_word(&mut self, q: &mut Squad, i: usize, dt: f32) {
        let Some(p) = q.player().filter(|_| !q.truce()) else { return };
        let him = q.men[p].id;
        let m = &q.men[i].mind;
        let Some(f) = m.foes.iter().find(|f| f.id == him && m.t - f.at < 0.1).copied() else { return };
        let sees = f.since.is_some();
        let now = self.time;
        if sees {
            q.watch.in_sight += dt;
            if q.watch.found.is_none() {
                q.watch.found = Some(now - q.began);
                let name = q.name(i);
                q.told.push((now - q.began, format!("{name} has seen the Poacher")));
            }
        }
        let team = q.men[i].team;
        if now < q.watch.groups[team].word_t {
            return;
        }
        q.watch.groups[team].word_t = now + if sees { 1.0 } else { 3.0 };
        q.watch.last = Some(((f.x, f.y), now));
        let head = self.get(him).filter(|c| sees && c.speed_now > 10.0).map(|c| c.vy.atan2(c.vx));
        let at = |w: &World, q: &Squad, g: usize| q.troops(w).into_iter().find(|&j| q.men[j].team == g).and_then(|j| w.get(q.men[j].id)).map(|c| (c.x, c.y));
        for g in 0..q.watch.groups.len() {
            let Some(p) = at(self, q, g) else { continue };
            let other = g != team;
            if other && (dist(p.0, p.1, f.x, f.y) > RADIO || now < q.watch.groups[g].word_t) {
                continue;
            }
            let Some(mut t) = q.watch.groups[g].tracker.take() else { continue };
            if other {
                q.watch.groups[g].word_t = now + GIVES_WORD;
                let off = (q.rng.range(-ROUGHLY, ROUGHLY), q.rng.range(-ROUGHLY, ROUGHLY));
                self.tracker_hears(&mut t, Word::Radio, (f.x + off.0, f.y + off.1), ROUGHLY, None);
            } else {
                self.tracker_hears(&mut t, if sees { Word::Seen } else { Word::Radio }, (f.x, f.y), if sees { 8.0 } else { 60.0 }, head);
            }
            q.watch.groups[g].tracker = Some(t);
        }
    }

    /// The next step on the way to `to`, for him: by the map if it is far.
    fn man_goes(&mut self, q: &mut Squad, i: usize, m: &mut Mind, rng: &mut Rng, to: (f32, f32), dt: f32) -> (f32, f32) {
        let at = self.spy.as_ref().map_or(to, |s| (s.x, s.y));
        let next = self.route_next(&mut q.men[i].nerve.route, at, to, dt);
        self.commando_way(m, rng, at, next, dt)
    }

    /// He has lost his nerve: away, to where the others that ran are to meet. Only what stands in his way he shoots at.
    pub(super) fn man_runs(&mut self, q: &mut Squad, i: usize, m: &mut Mind, rng: &mut Rng, friends: &[(f32, f32)], dt: f32) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        let near = m.foes.iter().filter(|f| f.since.is_some()).map(|f| dist(f.x, f.y, x, y)).fold(f32::MAX, f32::min);
        // (once he has calmed down he fights like the others, on his way back)
        let calm = q.men[i].nerve.calm;
        if near < if calm { 420.0 } else { 95.0 } {
            return self.squad_wants(m, rng, friends, None, dt);
        }
        if q.watch.refuge.is_none() {
            self.finds_refuge(q, i);
        }
        let home = if calm { self.home(q, i).map(|h| h.1) } else { None };
        let to = home.or(q.watch.refuge.map(|r| r.0)).unwrap_or((x, y));
        let s = self.spy.as_ref().unwrap();
        let mut o = Orders { crouch: s.stance == Stance::Crouched, ..Default::default() };
        let chased = m.foes.iter().any(|f| m.t - f.at < 12.0);
        let fresh = s.stamina > 4.0 && !s.winded && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        let winds = s.stamina > 12.0;
        o.dodge = s.strikes.iter().any(|q| q.1 < dt * 1.5) && rng.chance(ROLLS_OUT);
        if !chased && s.bandages > 0 && s.bandage_t <= 0.0 && (s.bleeding > 0.0 || s.health < 60.0 && s.healing <= 0.0) {
            o.bandage = true;
        }
        let mut a = m.aim;
        if dist(to.0, to.1, x, y) > 70.0 {
            let next = self.man_goes(q, i, m, rng, to, dt);
            a = (next.1 - y).atan2(next.0 - x);
            o.go = (a.cos(), a.sin());
            o.sprint = fresh && (chased || home.is_some() && winds);
        } else {
            a += dt * 0.7;
        }
        m.aim += turn_between(a, m.aim) * (1.0 - (-dt * 6.0f32).exp());
        o.look = Some((x + m.aim.cos() * 100.0, y + m.aim.sin() * 100.0));
        o
    }

    /// A grenade, at one that stands still or has just gone behind something, where none of his friends is; and away from any that lies near him.
    pub(super) fn man_throws(&mut self, q: &mut Squad, i: usize, m: &Mind, rng: &mut Rng, friends: &[(f32, f32)], o: &mut Orders, dt: f32) {
        let s = self.spy.as_ref().unwrap();
        let (x, y) = (s.x, s.y);
        let blast = killer::fight::BLAST;
        if let Some(h) = self.hunt.as_ref() {
            if let Some(n) = h.show.nades.iter().filter(|n| n.t > 0.5 && dist(n.x, n.y, x, y) < blast + 20.0).min_by(|a, b| dist(a.x, a.y, x, y).total_cmp(&dist(b.x, b.y, x, y))) {
                let a = (y - n.y).atan2(x - n.x);
                let free = [0.0f32, 0.6, -0.6, 1.2, -1.2].into_iter().map(|e| a + e).find(|a| self.walks_clear((x, y), (x + a.cos() * 50.0, y + a.sin() * 50.0))).unwrap_or(a);
                (o.go, o.sprint, o.aim, o.fire, o.reload, o.bandage) = ((free.cos(), free.sin()), true, false, false, false, false);
                return;
            }
        }
        let v = &q.men[i].nerve;
        if v.grenades == 0 || v.nade_t > 0.0 || q.watch.nade_t > 0.0 || s.reload_t > 0.0 || s.bandage_t > 0.0 || s.dodge_t > 0.0 || s.swimming || self.indoors(x, y) {
            return;
        }
        let Some(f) = m.foes.iter().find(|f| f.id == m.after).copied() else { return };
        let d = dist(f.x, f.y, x, y);
        let gone = m.t - f.at;
        let still = f.since.is_some() && self.get(f.id).map_or(false, |c| c.speed_now < 30.0);
        if !(THROWS.0..THROWS.1).contains(&d) || !(still || f.since.is_none() && (0.6..4.0).contains(&gone)) || friends.iter().any(|p| dist(p.0, p.1, f.x, f.y) < blast + 30.0) || self.wall_between(x, y, f.x, f.y) || !rng.chance(1.5 * dt) {
            return;
        }
        let off = d * 0.06;
        let at = (f.x + rng.range(-off, off), f.y + rng.range(-off, off));
        let me = q.men[i].id;
        if let Some(h) = self.hunt.as_mut() {
            h.show.nades.push(Nade::mans((x, y), at, me));
            self.spy.as_mut().unwrap().cue_at("grenade_throw", 0.9, x, y, 900.0);
            let v = &mut q.men[i].nerve;
            (v.grenades, v.nade_t, q.watch.nade_t) = (v.grenades - 1, NEXT.1, NEXT.0);
            q.watch.thrown += 1;
            (o.fire, o.aim) = (false, false);
        }
    }

    /// Nothing to fight: on after the player, with his group.
    pub(super) fn squad_seeks(&mut self, q: &mut Squad, i: usize, m: &mut Mind, rng: &mut Rng, dt: f32) -> Orders {
        let now = self.time;
        let me = self.get(q.men[i].id).copied().unwrap();
        let (x, y) = (me.x, me.y);
        let team = q.men[i].team;
        // (the first of them still alive leads)
        let mates: Vec<usize> = (0..q.men.len()).filter(|&j| q.men[j].player.is_none() && q.men[j].team == team && !q.men[j].nerve.runs && (j == i || !asleep(&q.men[j])) && (j == i || q.men[j].body.as_ref().map_or(false, |s| s.end.is_none()))).collect();
        let leads = mates[0] == i;
        let waits = team < q.watch.portal && !q.watch.split;
        let group = &q.watch.groups[team];
        let rests = group.rest.is_some();
        let camp = group.camp.filter(|_| rests).zip(q.men[i].nerve.duty).map(|(c, d)| ((c.fire.x, c.fire.y), d));
        // (all of his group, asleep or not, so that nobody's place changes)
        let same: Vec<usize> = (0..q.men.len()).filter(|&j| q.men[j].player.is_none() && q.men[j].team == team && !q.men[j].nerve.runs && (j == i || q.men[j].body.as_ref().map_or(false, |s| s.end.is_none()))).collect();
        let (goal, stands) = match group.beat {
            // (at a place they stay a while: the leader in the middle, the others through its houses, or round about)
            Some((b, _, there)) => (q.watch.beats[b].0, there.is_some()),
            None => group.tracker.as_ref().map_or((q.from, true), |t| (t.goal(), t.stands())),
        };
        let round = group.beat.map_or(false, |b| b.2.is_some());
        let by = group.skirts.map(|s| s.0);
        let k = mates.iter().position(|&j| j == i).unwrap_or(0) as f32;
        let at = if leads { (x, y) } else { self.get(q.men[mates[0]].id).map_or((x, y), |c| (c.x, c.y)) };
        let (mut to, mut near) = if waits {
            // (round about the portal)
            // (each group on its own side of it)
            let a = (team as f32 + (k + 0.5) / same.len().max(1) as f32) / q.watch.portal.max(1) as f32 * std::f32::consts::TAU;
            ((q.from.0 + a.cos() * 150.0, q.from.1 + a.sin() * 150.0), 45.0)
        } else if let Some((c, duty)) = camp {
            let r = if duty == Duty::Watches { OUTPOST } else { ROUND_FIRE };
            // (each his own side of the fire; those on watch as far from each other as they can)
            (self.camp_place(same.iter().position(|&j| j == i).unwrap_or(0), same.len(), c, r), 14.0)
        } else if rests {
            let a = i as f32 * 2.4;
            (if leads { (x, y) } else { (at.0 + a.cos() * 70.0, at.1 + a.sin() * 70.0) }, 30.0)
        } else if leads {
            (if stands { (x, y) } else { by.unwrap_or(goal) }, 20.0)
        } else if round {
            // (out to all sides, to look round)
            let a = i as f32 * 2.4 + (now * 0.02);
            ((at.0 + a.cos() * LOOKS_ROUND, at.1 + a.sin() * LOOKS_ROUND), 40.0)
        } else {
            // (behind the leader, to either side)
            let a = (at.1 - goal.1).atan2(at.0 - goal.0) + if k as u32 % 2 == 0 { 0.8 } else { -0.8 };
            let r = 60.0 * ((k + 1.0) / 2.0).floor();
            ((at.0 + a.cos() * r, at.1 + a.sin() * r), 22.0)
        };
        // a settlement: each takes a house
        let far = dist(at.0, at.1, x, y);
        let town = self.town_at(at.0, at.1).filter(|&t| !waits && !rests && !leads && self.town_at(goal.0, goal.1) == Some(t));
        if town.is_none() || far > SPREADS * 1.4 {
            q.men[i].nerve.house = None;
        } else if let Some(nav) = self.nav.clone() {
            if q.men[i].nerve.house.is_none() {
                let taken: Vec<usize> = q.men.iter().filter(|o| o.team == team).filter_map(|o| o.nerve.house.map(|h| h.0)).chain(q.watch.groups[team].checked.iter().map(|c| c.0)).chain(q.watch.groups[team].tracker.as_ref().and_then(|t| t.house())).collect();
                let next = nav.ruins.buildings.iter().enumerate().filter(|(b, p)| !p.rooms.is_empty() && !taken.contains(b) && dist(p.x, p.y, at.0, at.1) < SPREADS).min_by(|a, b| dist(a.1.x, a.1.y, x, y).total_cmp(&dist(b.1.x, b.1.y, x, y))).map(|p| p.0);
                q.men[i].nerve.house = next.map(|b| (b, false, now));
            }
            if let Some((b, inside, since)) = q.men[i].nerve.house {
                let p = &nav.ruins.buildings[b];
                to = if inside { let c = p.rooms[0].mid(); p.to_world(c.0, c.1) } else { self.before_door(&me, b) };
                near = 18.0;
                let there = dist(to.0, to.1, x, y) < 30.0;
                if there && !inside {
                    q.men[i].nerve.house = Some((b, true, now));
                } else if there || now - since > A_HOUSE {
                    q.men[i].nerve.house = None;
                    q.watch.groups[team].checked.push((b, now));
                    q.watch.houses += 1;
                }
            }
        }
        let next = if dist(to.0, to.1, x, y) > near { Some(self.man_goes(q, i, m, rng, to, dt)) } else { None };
        let s = self.spy.as_ref().unwrap();
        let mut o = sees_to_himself(s);
        if m.opened && s.loaded[0] == GUNS[0].holds {
            let mut r = rng.clone();
            m.readies(&mut r);
            *rng = r;
        }
        let mut a = if next.is_none() && (rests || waits) { (y - at.1).atan2(x - at.0) } else { m.aim };
        if let Some((c, duty)) = camp.filter(|_| next.is_none()) {
            // (the watch looks out into the dark, the others into the fire)
            a = if duty == Duty::Watches { (y - c.1).atan2(x - c.0) } else { (c.1 - y).atan2(c.0 - x) };
        }
        if let Some(n) = next {
            a = (n.1 - y).atan2(n.0 - x);
            o.go = (a.cos(), a.sin());
        }
        // (at a walk, as he does; only one that has been left behind runs)
        o.sprint = !leads && far > 200.0 && q.men[i].nerve.house.is_none() && s.stamina > 4.0 && !s.winded && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        let sits = camp.map_or(false, |c| c.1 != Duty::Watches) && next.is_none();
        o.crouch = sits != (s.stance == Stance::Crouched) && s.up_t <= 0.0;
        if sits && camp.map_or(false, |c| c.1 == Duty::Eats) {
            let v = &mut q.men[i].nerve;
            let begins = v.meal <= 0.0;
            q.watch.meals += (v.meal < A_MEAL && v.meal + dt >= A_MEAL) as u32;
            v.meal += dt;
            if begins {
                self.spy.as_mut().unwrap().cue_at("spy_eat", 0.5, x, y, 300.0);
            }
        }
        let s = self.spy.as_ref().unwrap();
        // (the last of them looks behind)
        let back = if !leads && mates.last() == Some(&i) && next.is_some() { std::f32::consts::PI } else { 0.0 };
        let see = a + back + (m.t * 0.9 + i as f32).sin() * if sits { 0.2 } else if next.is_none() { 1.3 } else { 0.6 };
        m.aim += turn_between(see, m.aim) * (1.0 - (-dt * 6.0f32).exp());
        o.look = Some((x + m.aim.cos() * 100.0, y + m.aim.sin() * 100.0));
        m.door_t -= dt;
        if m.door_t <= 0.0 && s.kit.job.is_none() {
            m.door_t = 0.6;
            o.interact = self.spy_prompt().map_or(false, |p| p.starts_with("[E] Open the door") || p.starts_with("Made fast"));
        }
        o
    }
}

/// His wounds, and his guns.
fn sees_to_himself(s: &Spy) -> Orders {
    let mut o = Orders::default();
    if s.bandages > 0 && s.bandage_t <= 0.0 && (s.bleeding > 0.0 || s.health < 70.0 && s.healing <= 0.0) {
        o.bandage = true;
    } else if s.reload_t <= 0.0 && s.bandage_t <= 0.0 {
        if s.loaded[0] < GUNS[0].holds && s.spare[0] > 0 {
            if s.tool == Tool::Revolver { o.reload = true } else { o.tool = Some(Tool::Revolver) }
        } else if s.loaded[1] < 20 && s.spare[1] > 0 {
            if s.tool == Tool::Rifle { o.reload = true } else { o.tool = Some(Tool::Rifle) }
        }
    }
    o
}

pub fn asleep(m: &Man) -> bool {
    m.body.as_ref().map_or(false, |s| s.kit.asleep)
}

fn wakes(m: &mut Man) {
    if let Some(s) = m.body.as_mut() {
        s.kit.asleep = false;
    }
}
