// The commando (Jon, 28 Dec 2026): "make an AI clone of me based on my fighting style, give the option in the test to spawn a hunter, or the
// commando, or both". In the testing room only. He is a second `Spy`: the same body, pack, guns and wounds, moved by the same `move_spy`. The
// world has one place for a man (`World::spy`), so while he acts the two change places (`swap_men`). A hunter that is there too has the player
// for its target and nobody else (Jon: "don't tune the hunter to fight two people at once yet, I want it laser focused on its target"): it
// neither hears the commando nor minds who shot it. He goes for either of them. What he does comes from recordings of Jon's fights with the hunter (21 of them); the numbers marked with a dagger (†) are measured there.
// He goes by what he sees, hears and remembers, as the player does; his own dice keep the rest of the game's as they were.

use super::*;
#[path = "squad.rs"]
pub mod squad;
#[path = "ambush.rs"]
pub mod ambush;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Whether the commando goes for a hunter too. (false: only for the player.)
const HUNTS_HUNTERS: bool = true;
/// What a man loses by a bullet of each gun, an arrow and the machete: he has 100, a hunter 400 and plates. A critical hit does no more than this times it.
const MAN_LOSES: ([f32; 2], f32, f32) = ([24.0, 12.0], 30.0, 34.0);
const MAN_CRIT: f32 = 1.6;
/// How far off he begins, and how far from a hunter that is there too.
const BEGINS: f32 = 280.0;
const APART: f32 = 220.0;

/// Seconds before he makes anything of what comes into sight, and how far his eye lags behind what moves.
const REACTS: f32 = 0.28;
const LAGS: f32 = 0.12;
/// How far off his hand is (radians), and how quickly that wanders.
const HAND: f32 = 0.115;
const WANDERS: f32 = 2.2;
/// How often he opens with the revolver†, from how near he fans it†, and how long he tries to get there before he takes the rifle.
const OPENS_REVOLVER: f32 = 0.71;
const FANS_FROM: (f32, f32) = (45.0, 145.0);
const GETS_NEAR: f32 = 7.0;
/// Seconds from the last round of the burst to the rifle†.
const SWAPS: (f32, f32) = (0.7, 2.0);
/// Rounds in a burst of the rifle†, between two of them†, and between bursts.
const BURST: (f32, f32) = (2.0, 11.0);
/// Seconds he takes aim before the first round at one that comes into sight, so that the circle on him gives warning (Jon, 28 Dec 2026).
const TAKES_AIM: f32 = 0.5;
const CLICKS: (f32, f32) = (0.26, 0.42);
const BREATHES: (f32, f32) = (0.5, 1.1);
/// How often he rolls in the first seconds of a fight† (which lets off his smoke), a second after that†, and out of a blow he sees coming†.
const ROLLS_FIRST: f32 = 0.55;
const ROLLS: f32 = 0.15;
const ROLLS_CLEAR: f32 = 0.15;
/// How often he tries to roll out of the way of green pulses (Jon, 30 Dec 2026: "a medium chance to try to dodge these"), once one is so near and
/// will pass so close.
const ROLLS_CLEAR_OF_GREEN: f32 = 0.5;
const GREEN_NEAR: f32 = 70.0;
const GREEN_WIDE: f32 = 26.0;
/// Which way he walks with an enemy in sight, by how far off it is: towards, away, across, still†.
const WALKS: [(f32, [f32; 4]); 4] = [(100.0, [0.16, 0.44, 0.20, 0.19]), (200.0, [0.24, 0.31, 0.23, 0.21]), (350.0, [0.24, 0.28, 0.30, 0.18]), (f32::MAX, [0.41, 0.25, 0.21, 0.13])];
/// He goes after one that turns its back†.
const CHASES: f32 = 0.78;
/// Seconds out of sight, and since the wound, before he bandages it†, and how often he thinks of it then†.
const BANDAGES: (f32, f32, f32) = (2.5, 10.0, 0.45);
/// How long he knows where one is that has just gone out of sight, and after how long he takes up the search afresh.
const FOLLOWS: f32 = 1.0;
const TRACKS_AFTER: f32 = 35.0;

/// Which way he walks.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Walk {
    To,
    Off,
    Across(f32),
    Still,
}

/// What he knows of an enemy.
#[derive(Clone, Copy, Debug)]
struct Memo {
    id: u32,
    x: f32,
    y: f32,
    /// Since when it has been in sight, if it is, and when he last knew where it was.
    since: Option<f32>,
    at: f32,
    /// It is running from him.
    runs: bool,
}

#[derive(Clone)]
struct Mind {
    rng: Rng,
    t: f32,
    foes: Vec<Memo>,
    after: u32,
    /// The error of his hand, and which way he looks.
    err: f32,
    aim: f32,
    walk: (Walk, f32),
    /// The opening: begun when, with the revolver, from how near, and whether it is over.
    began: Option<f32>,
    opens: bool,
    fans: f32,
    opened: bool,
    swap_at: f32,
    burst: u32,
    shot_at: f32,
    /// Since when he has been taking aim, for the next burst.
    aims_from: f32,
    roll_at: f32,
    hurt_at: f32,
    health: f32,
    patch_t: f32,
    way: Vec<(f32, f32)>,
    way_t: f32,
    to: (f32, f32),
    look_for: Option<(f32, f32)>,
    stuck: (f32, f32, f32),
    door_t: f32,
    /// In a squad: what the others call out over the radio (which hunter, where, how many seconds ago). None: he is alone, and picks up tracks.
    radio: Option<Vec<(u32, f32, f32, f32)>>,
    /// The charge he has made up his mind about, and whether he saw through it in time.
    dares: (u32, bool),
    /// The last salvo of green pulses that came at him, and whether he rolls clear of it.
    greens: (u32, bool),
}

#[derive(Clone)]
pub struct Commando {
    pub id: u32,
    him: u32,
    /// The man who isn't in the world's place for one: the commando, but for the moments in which they have changed places.
    pub other: Option<Box<Spy>>,
    mind: Mind,
    /// Rounds the player has hit him with, and he the player (for the checks).
    pub hits: (u32, u32),
}

impl Mind {
    fn new(seed: u64, foes: &[(u32, f32, f32)]) -> Mind {
        let mut rng = Rng::new(seed ^ 0xc0_4a4d0);
        let mut m = Mind { t: 0.0, foes: foes.iter().map(|f| Memo { id: f.0, x: f.1, y: f.2, since: None, at: 0.0, runs: false }).collect(), after: foes.first().map_or(0, |f| f.0), err: 0.0, aim: 0.0, walk: (Walk::To, 0.0), began: None, opens: true, fans: 0.0, opened: false, swap_at: 0.0, burst: 0, shot_at: 0.0, aims_from: 0.0, roll_at: f32::MAX, hurt_at: -100.0, health: HEALTH, patch_t: 0.0, way: Vec::new(), way_t: 0.0, to: (0.0, 0.0), look_for: None, stuck: (0.0, 0.0, 0.0), door_t: 0.0, radio: None, dares: (0, false), greens: (0, false), rng: Rng::new(0) };
        m.readies(&mut rng);
        m.rng = rng;
        m
    }

    /// Before a fight: how he will open it.
    fn readies(&mut self, rng: &mut Rng) {
        (self.began, self.opened, self.roll_at) = (None, false, f32::MAX);
        self.opens = rng.chance(OPENS_REVOLVER);
        self.fans = rng.range(FANS_FROM.0, FANS_FROM.1);
    }
}

impl Spy {
    /// Another man with the same pack: number `id`, at `at`, looking `aim`, with nothing in hand and nothing on his mind.
    fn copy_of_him(&self, id: u32, at: (f32, f32), aim: f32) -> Box<Spy> {
        let mut s = Box::new(self.clone());
        (s.id, s.x, s.y, s.aim) = (id, at.0, at.1, aim);
        s.stance = Stance::Standing;
        (s.sprinting, s.moving, s.aiming, s.fanning, s.swimming, s.winded) = (false, false, false, false, false, false);
        (s.aimed, s.fan_t, s.burst, s.up_t, s.dodge_t, s.dodge_cd, s.dodged, s.hurt) = (0.0, 0.0, 0, 0.0, 0.0, 0.0, 100.0, 100.0);
        (s.shot_cd, s.reload_t, s.bandage_t, s.scan_t, s.search_t, s.stunned, s.shocked, s.clean_bleed) = Default::default();
        (s.shots, s.clicks, s.kills, s.crit) = (0, 0, 0, (0.0, 0.0, 100.0));
        s.tool = Tool::Revolver;
        s.boat = None;
        s.dazed.clear();
        s.tracers.clear();
        s.spotted.clear();
        s.sensed.clear();
        s.notes.clear();
        s.cues.clear();
        s.strikes.clear();
        s.watches.clear();
        s.slain.clear();
        s.struck.clear();
        // (what lies about, and the doors, are the player's to keep: they change hands with him)
        s.ammo.clear();
        let k = &mut s.kit;
        (k.asleep, k.up, k.job, k.glasses, k.winding, k.burn, k.reek, k.swung, k.bow_cd) = (false, None, None, false, false, 0.0, 0.0, 100.0, 0.0);
        k.blades = None;
        k.loot.clear();
        k.fires.clear();
        k.clouds.clear();
        k.flights.clear();
        k.doors.clear();
        k.before.clear();
        k.batters.clear();
        s
    }
}

impl World {
    /// He comes to the testing room, whole and with the player's pack, round a corner from him; one who is there already begins again.
    pub fn send_commando(&mut self) {
        // (the last one goes, dead or alive)
        let last = self.commando.take().map(|k| k.id);
        self.creatures.retain(|c| Some(c.id) != last);
        self.rebuild_index();
        let Some(me) = self.spy.as_ref().filter(|s| s.end.is_none()).cloned() else { return };
        let mut c = self.new_creature(DRYO, me.x, me.y, 0.875, true, false);
        c.age = c.def().growth_s() * 1.2;
        c.breed_cd = f32::MAX;
        c.stats = [5.0, 5.0, 5.0, 5.0, 1.0, 5.0];
        c.temper = [5.0; 3];
        c.health = HEALTH;
        let mut rng = Rng::new(self.terrain.seed as u64 ^ (c.id as u64) << 20);
        let hunters: Vec<(u32, f32, f32)> = self.killer_ids.iter().filter_map(|&i| self.get(i)).map(|q| (q.id, q.x, q.y)).collect();
        let turn = rng.range(0.0, 6.28);
        let ways: Vec<(f32, f32)> = (0..64).map(|k| { let (a, r) = (turn + k as f32 * 2.4, BEGINS + 50.0 * ((k % 5) as f32 - 2.0)); (me.x + a.cos() * r, me.y + a.sin() * r) }).filter(|p| self.roomy(p.0, p.1, 16.0)).collect();
        let apart = |p: &&(f32, f32)| hunters.iter().all(|h| dist(h.1, h.2, p.0, p.1) > APART);
        let hidden = |p: &&(f32, f32)| self.view_share(me.x, me.y, p.0, p.1) <= 0.0;
        let Some(&at) = ways.iter().find(|p| apart(p) && hidden(p)).or(ways.iter().find(hidden)).or(ways.first()) else { return };
        (c.x, c.y) = at;
        c.depth = self.terrain.depth_at(at.0, at.1);
        let id = c.id;
        self.creatures.push(c);
        self.names.insert(id, "The commando".into());
        self.rebuild_index();
        let s = me.copy_of_him(id, at, (me.y - at.1).atan2(me.x - at.0));
        let mut foes = vec![(me.id, me.x, me.y)];
        if HUNTS_HUNTERS {
            foes.extend(hunters);
        }
        let mind = Mind::new(id as u64 * 7919 ^ self.terrain.seed as u64, &foes);
        self.commando = Some(Box::new(Commando { id, him: me.id, other: Some(s), mind, hits: (0, 0) }));
        self.swap_men();
        self.room_refill();
        self.swap_men();
    }

    /// The commando, if he has been sent for: alive, or lying where he fell.
    pub fn rival(&self) -> Option<&Spy> {
        self.commando.as_ref().and_then(|k| k.other.as_deref())
    }

    /// The circles on him, for the screen: how far he has wound up the revolver, and how near his next burst of the rifle is, 0 to 1. A full
    /// circle stays for as long as he goes on firing. None if he isn't about to.
    pub fn commando_aims(&self) -> (Option<f32>, Option<f32>) {
        let Some(k) = self.commando.as_ref() else { return (None, None) };
        let Some(s) = k.other.as_ref().filter(|s| s.end.is_none()) else { return (None, None) };
        let m = &k.mind;
        let winds = if s.fanning { Some(1.0) } else { (s.fan_t > 0.0).then(|| (s.fan_t / FAN_READY).min(1.0)) };
        let sees = m.foes.iter().any(|f| f.id == m.after && f.since.is_some());
        let busy = s.reload_t > 0.0 || s.bandage_t > 0.0 || s.dodge_t > 0.0 || !m.opened || s.gun().map_or(true, |g| s.loaded[g] == 0);
        let aims = if winds.is_some() || !sees || busy { None } else if m.burst > 0 { Some(1.0) } else { Some(((m.t - m.aims_from) / (m.shot_at - m.aims_from).max(0.05)).clamp(0.0, 1.0)) };
        (winds, aims)
    }

    /// Whether he is in the fight with the player: for the music.
    pub fn commando_on_him(&self) -> bool {
        self.commando.as_ref().map_or(false, |k| k.other.as_ref().map_or(false, |s| s.end.is_none()) && k.mind.after == k.him && k.mind.foes.iter().any(|f| f.id == k.him && k.mind.t - f.at < 4.0 && k.mind.t > 0.0 && k.mind.began.is_some()))
    }

    /// The two men change places. What is the island's and not a man's own goes to whoever is in the world: doors, things lying about, smoke. (Not
    /// his fires and what batters at his doors, which would run twice.)
    fn swap_men(&mut self) {
        let Some(k) = self.commando.as_mut() else { return };
        if k.other.is_none() || self.spy.is_none() {
            return;
        }
        std::mem::swap(&mut self.spy, &mut k.other);
        let (a, b) = (self.spy.as_mut().unwrap(), k.other.as_mut().unwrap());
        std::mem::swap(&mut a.ammo, &mut b.ammo);
        std::mem::swap(&mut a.kit.loot, &mut b.kit.loot);
        std::mem::swap(&mut a.kit.doors, &mut b.kit.doors);
        std::mem::swap(&mut a.kit.before, &mut b.kit.before);
        std::mem::swap(&mut a.kit.clouds, &mut b.kit.clouds);
    }

    /// Back in his own place, his noises are for the player to hear from where he is, and nobody reads his notes.
    fn passes_sounds(&mut self) {
        let (Some(me), Some(s)) = (self.spy.as_mut(), self.commando.as_mut().and_then(|k| k.other.as_mut())) else { return };
        s.notes.clear();
        s.slain.clear();
        s.struck.clear();
        for q in std::mem::take(&mut s.cues) {
            let reach = match q.name {
                _ if q.at.is_some() => 0.0,
                n if n == GUNS[0].fire || n == GUNS[1].fire => squad::GUNFIRE,
                n if n.starts_with("spy_step") => 320.0,
                "revolver_open" | "revolver_close" | "rifle_reload" | "weapon_switch" | "gun_empty" | "bandage" | "bow_fire" | "spy_dodge" => 420.0,
                "spy_hurt" | "spy_death" => 700.0,
                _ => continue,
            };
            me.cues.push(Cue { at: q.at.or(Some((s.x, s.y, reach))), ..q });
        }
    }

    /// The commando's part of a step, and the hunters' after it.
    pub(in crate::sim) fn men_step(&mut self, dt: f32) {
        // (a test battle: squad.rs)
        if let Some(mut q) = self.squad.take() {
            self.squad_acts(&mut q, dt);
            self.pack_step(&mut q, dt);
            self.player_resented(&mut q, dt);
            self.battle_tells(&mut q);
            self.battle_goes_on(&mut q, dt);
            self.squad = Some(q);
            self.player_out();
            return;
        }
        if self.commando.is_some() {
            let heard = self.hunt.as_ref().map_or(0, |h| h.noises.len());
            self.commando_acts(dt);
            // (they listen for the player only)
            if let Some(h) = self.hunt.as_mut() {
                h.noises.truncate(heard);
            }
        }
        self.hunt_step(dt);
    }

    fn commando_acts(&mut self, dt: f32) {
        // (shot dead since: he does nothing more)
        if self.rival().map_or(true, |s| s.end.is_some() || self.get(s.id).is_none()) {
            return;
        }
        self.swap_men();
        let o = self.commando_minds(dt);
        self.move_spy(&o, dt);
        // (the smoke has aged with the player's step already)
        for q in &mut self.spy.as_mut().unwrap().kit.clouds {
            q.age = (q.age - dt).max(0.0);
        }
        self.swap_men();
        self.passes_sounds();
    }

    /// He is taken off the island as the player is when he dies: he is no animal's death to count.
    pub(in crate::sim) fn bury_commando(&mut self) {
        self.bury_men();
        let Some(k) = self.commando.as_ref() else { return };
        if self.rival().map_or(true, |s| s.end.is_some()) || self.index.get(&k.id).map_or(true, |&i| self.creatures[i].alive) {
            return;
        }
        self.swap_men();
        self.bury_spy();
        self.swap_men();
        self.passes_sounds();
        if let Some((x, y)) = self.rival().map(|s| (s.x, s.y)) {
            self.drops_guns(x, y);
        }
        let fate = self.rival().map_or(String::new(), |s| s.fate.to_lowercase());
        if let Some(s) = self.spy.as_mut().filter(|s| s.end.is_none()) {
            s.note(format!("Testing room: the commando is dead ({fate})."));
        }
    }

    /// One man hits the other. `s` acts, and is out of the world; the one he hits is in the commando's place for the other.
    pub(super) fn man_shot(&mut self, s: &Spy, j: usize, crit: bool, angle: f32, how: Hit) {
        if how == Hit::Arrow && self.shot_misses(self.creatures[j].id) {
            return; // (bullets: spy.rs, `spy_fires`)
        }
        let base = match how {
            Hit::Bullet => MAN_LOSES.0[s.gun().unwrap_or(1)],
            Hit::Arrow => MAN_LOSES.1,
            Hit::Blade => MAN_LOSES.2,
        };
        let mine = self.is_commando(s.id);
        self.muster.friendly += 1;
        self.man_loses(j, base * if crit { MAN_CRIT } else { 1.0 }, angle, how.cause(), if mine { "commando" } else { "shot of yours" });
        if let Some(k) = self.commando.as_mut() {
            if mine { k.hits.1 += 1 } else { k.hits.0 += 1 }
        }
    }

    /// Harm to the man who isn't in the world just now.
    pub(super) fn man_loses(&mut self, j: usize, dmg: f32, angle: f32, cause: &'static str, by: &'static str) {
        if self.muster.spared == Some(self.creatures[j].id) {
            return;
        }
        let q = &mut self.creatures[j];
        q.health -= dmg;
        q.hurt_t = 0.45;
        if q.health <= 0.0 {
            (q.alive, q.cause) = (false, cause);
        }
        let q = *q;
        self.fx_as(Fx::BloodSpray, q.x, q.y, q.sp, angle, q.radius(), None);
        if let Some(o) = self.commando.as_mut().and_then(|k| k.other.as_mut()).filter(|o| o.id == q.id) {
            (o.by, o.by_id) = (by, 0);
        }
    }

    pub fn is_commando(&self, id: u32) -> bool {
        self.commando.as_ref().map_or(false, |k| k.id == id)
    }

    /// Either of the two men, whichever is in the world.
    pub(super) fn is_a_man(&self, id: u32) -> bool {
        self.commando.as_ref().map_or(false, |k| k.id == id || k.him == id) || self.muster.ids.contains(&id)
    }

    // ---------------------------------------------------------------- his mind (he is in the world's place for a man)

    fn commando_minds(&mut self, dt: f32) -> Orders {
        let k = self.commando.as_ref().unwrap();
        // (with the player dead the fight is over)
        let Some(him) = k.other.as_ref().filter(|s| s.end.is_none()).map(|s| (s.id, s.kit.heard())) else { return Orders::default() };
        let mut m = k.mind.clone();
        let o = self.fights_like_jon(&mut m, Some(him), dt);
        self.commando.as_mut().unwrap().mind = m;
        o
    }

    /// What Jon would do now in the place of the man in the world, against the hunters and `him` (who, and how far off he is heard).
    fn fights_like_jon(&self, m: &mut Mind, him: Option<(u32, f32)>, dt: f32) -> Orders {
        let mut rng = m.rng.clone();
        m.t += dt;
        self.commando_looks(m, &mut rng, him, dt);
        let mut o = self.commando_wants(m, &mut rng, dt);
        self.rolls_clear(m, &mut rng, &mut o);
        m.rng = rng;
        o
    }

    /// Green pulses that burst: he has an even chance to see in time that one will strike him, and rolls out of its way.
    pub(super) fn rolls_clear(&self, m: &mut Mind, rng: &mut Rng, o: &mut Orders) {
        let Some(h) = self.hunt.as_ref().filter(|h| self.pulses_burst(h)) else { return };
        let s = self.spy.as_ref().unwrap();
        let coming = h.show.greens.iter().find_map(|g| {
            let (dx, dy) = (s.x - g.x, s.y - g.y);
            let (along, off) = (dx * g.a.cos() + dy * g.a.sin(), dy * g.a.cos() - dx * g.a.sin());
            ((0.0..GREEN_NEAR).contains(&along) && off.abs() < GREEN_WIDE).then_some((g.salvo, g.a, off))
        });
        let Some((salvo, a, off)) = coming else { return };
        if m.greens.0 != salvo {
            m.greens = (salvo, rng.chance(ROLLS_CLEAR_OF_GREEN));
        }
        if m.greens.1 && s.dodge_t <= 0.0 {
            let side = if off < 0.0 { -1.0 } else { 1.0 };
            let ways = [side, -side].map(|q| a + q * std::f32::consts::FRAC_PI_2);
            let go = ways.into_iter().find(|w| self.walks_clear((s.x, s.y), (s.x + w.cos() * 60.0, s.y + w.sin() * 60.0))).unwrap_or(ways[0]);
            *o = Orders { go: (go.cos(), go.sin()), dodge: true, ..Default::default() };
        }
    }

    /// What he sees and hears.
    fn commando_looks(&self, m: &mut Mind, rng: &mut Rng, him: Option<(u32, f32)>, dt: f32) {
        let s = self.spy.as_ref().unwrap();
        let mut ids: Vec<u32> = him.iter().map(|h| h.0).collect();
        if HUNTS_HUNTERS || him.is_none() {
            ids.extend(&self.killer_ids);
        }
        if him.is_none() || !self.muster.ids.is_empty() {
            ids.extend(self.threats(s.x, s.y));
        }
        m.foes.retain(|f| ids.contains(&f.id) && self.get(f.id).map_or(false, |c| c.alive));
        for id in ids {
            let Some(c) = self.get(id).filter(|c| c.alive) else { continue };
            if !m.foes.iter().any(|f| f.id == id) {
                m.foes.push(Memo { id, x: c.x, y: c.y, since: None, at: -1000.0, runs: false });
            }
            let d = dist(s.x, s.y, c.x, c.y);
            // (a raptor creeping up on a patrol is hardly to be seen: ambush.rs)
            let creeps = self.creeps_unseen(c);
            let sees = !creeps && self.spy_sees(c.x, c.y, c.radius() * c.draw_scale());
            let f = m.foes.iter_mut().find(|f| f.id == id).unwrap();
            if sees {
                // (one that was gone for a moment only takes him no time to make out)
                let new = f.since.is_none();
                let startled = if new && m.t - f.at > FOLLOWS && self.of_a_patrol(c, s.id) && d < 200.0 { ambush::STARTLED } else { 0.0 };
                f.since.get_or_insert(if m.t - f.at < FOLLOWS { m.t - REACTS * 0.6 } else { m.t + startled });
                f.at = m.t;
                let e = if new { 1.0 } else { 1.0 - (-dt / LAGS).exp() };
                (f.x, f.y) = (f.x + (c.x - f.x) * e, f.y + (c.y - f.y) * e);
                let away = (c.x - s.x) * c.vx + (c.y - s.y) * c.vy;
                f.runs = c.speed_now > 60.0 && away > 0.6 * d * c.vx.hypot(c.vy);
                continue;
            }
            f.since = None;
            if m.t - f.at < FOLLOWS {
                (f.x, f.y) = (c.x, c.y);
                continue;
            }
            // (ears: the player's noises as far as they carry, and anything that moves close by)
            let loud = him.filter(|h| h.0 == id).map_or(0.0, |h| h.1);
            let near = c.speed_now > 4.0 && d < SENSED && !creeps;
            if m.t - f.at > FOLLOWS + 0.5 && (loud > d && loud * self.muffled(c.x, c.y, s.x, s.y) > d || near && !self.wall_between(s.x, s.y, c.x, c.y)) {
                let off = d * 0.1;
                (f.x, f.y, f.at) = (c.x + rng.range(-off, off), c.y + rng.range(-off, off), m.t - FOLLOWS);
                m.look_for = None;
            } else if let Some(calls) = &m.radio {
                if let Some(q) = calls.iter().find(|q| q.0 == id && q.3 < 2.0 && m.t - f.at > FOLLOWS + 0.5) {
                    (f.x, f.y, f.at) = (q.1 + rng.range(-25.0, 25.0), q.2 + rng.range(-25.0, 25.0), m.t - FOLLOWS);
                    m.look_for = None;
                }
            } else if m.t - f.at > TRACKS_AFTER {
                // (his tracks, a door left open: he takes up the search somewhere near)
                (f.x, f.y, f.at) = (c.x + rng.range(-160.0, 160.0), c.y + rng.range(-160.0, 160.0), m.t - FOLLOWS);
                m.look_for = None;
            }
        }
        // (the one he sees, the nearer the better, and he keeps to it; else the one he knew of last)
        let v = |f: &Memo| if f.since.is_some() { dist(f.x, f.y, s.x, s.y) - if f.id == m.after { 90.0 } else { 0.0 } } else { 10_000.0 + (m.t - f.at) * 100.0 - if f.id == m.after { 300.0 } else { 0.0 } };
        if let Some(f) = m.foes.iter().min_by(|a, b| v(a).total_cmp(&v(b))) {
            m.after = f.id;
        }
    }

    fn commando_wants(&self, m: &mut Mind, rng: &mut Rng, dt: f32) -> Orders {
        let s = self.spy.as_ref().unwrap();
        let mut o = Orders::default();
        let Some(f) = m.foes.iter().find(|f| f.id == m.after).copied() else { return o };
        let (x, y, t) = (s.x, s.y, m.t);
        if s.health < m.health - 3.0 {
            m.hurt_at = t;
        }
        m.health = s.health;
        // the wandering of his hand
        m.err += -m.err * WANDERS * dt + HAND * (2.0 * WANDERS * dt).sqrt() * normal(rng, 0.0, 1.0);
        let (d, to) = (dist(f.x, f.y, x, y), (f.y - y).atan2(f.x - x));
        let sees = f.since.map_or(false, |q| t - q > REACTS);
        let gone = t - f.at;
        let turn = |m: &mut Mind, a: f32| m.aim += turn_between(a, m.aim) * (1.0 - (-dt * 10.0f32).exp());
        let look = |m: &Mind| Some((x + m.aim.cos() * d.max(60.0), y + m.aim.sin() * d.max(60.0)));

        if sees || gone < FOLLOWS {
            turn(m, to + m.err);
            o.look = look(m);
            m.look_for = None;
            m.way.clear();
            if m.began.is_none() && sees {
                m.began = Some(t);
                (m.aims_from, m.shot_at) = (t, m.shot_at.max(t + TAKES_AIM));
                m.roll_at = if rng.chance(ROLLS_FIRST) { t + rng.range(0.2, 3.5) } else { f32::MAX };
            }
            self.commando_shoots(m, rng, s, &f, d, to, sees, &mut o);
            self.commando_steps(m, rng, s, &f, d, to, &mut o);
            let blow = s.strikes.iter().any(|q| q.1 < dt * 1.5) && rng.chance(ROLLS_CLEAR);
            if t >= m.roll_at || blow || d < 350.0 && m.opened && !s.fanning && rng.chance(ROLLS * dt) {
                o.dodge = s.fan_t <= 0.0 || blow;
                if o.dodge {
                    m.roll_at = f32::MAX;
                }
            }
            return o;
        }

        if !m.opened {
            // (not begun yet: he has his time again to get near)
            m.began = None;
        }
        // out of sight: he sees to his guns and his wounds, and goes after it
        if gone > 12.0 && m.opened && s.loaded[0] == GUNS[0].holds {
            let mut r = rng.clone();
            m.readies(&mut r);
            *rng = r;
        }
        m.patch_t -= dt;
        if s.bleeding > 0.0 && s.bandages > 0 && s.bandage_t <= 0.0 && gone > BANDAGES.0 && t - m.hurt_at > BANDAGES.1 && m.patch_t <= 0.0 {
            m.patch_t = 5.0;
            o.bandage = rng.chance(BANDAGES.2);
        }
        if s.reload_t <= 0.0 && s.bandage_t <= 0.0 && !o.bandage {
            if s.loaded[0] < GUNS[0].holds && s.spare[0] > 0 && gone > 1.5 {
                if s.tool == Tool::Revolver { o.reload = true } else { o.tool = Some(Tool::Revolver) }
            } else if s.loaded[1] < 10 && s.spare[1] > 0 {
                if s.tool == Tool::Rifle { o.reload = true } else { o.tool = Some(Tool::Rifle) }
            } else {
                o.tool = Some(self.commando_gun(m, s, d)).filter(|q| *q != s.tool);
            }
        }
        // (to where it was, then from place to place round about)
        if m.look_for.is_none() && dist(f.x, f.y, x, y) < 45.0 || m.look_for.map_or(false, |p| dist(p.0, p.1, x, y) < 40.0) {
            m.look_for = (0..30).map(|_| { let (a, r) = (rng.range(0.0, 6.28), rng.range(120.0, 420.0)); (f.x + a.cos() * r, f.y + a.sin() * r) }).find(|p| self.roomy(p.0, p.1, 12.0));
            m.way.clear();
            m.way_t = 0.0;
        }
        let goal = m.look_for.unwrap_or((f.x, f.y));
        let next = self.commando_way(m, rng, (x, y), goal, dt);
        let far = dist(goal.0, goal.1, x, y);
        let a = (next.1 - y).atan2(next.0 - x);
        o.go = (a.cos(), a.sin());
        // (looking to where it went, and about him as he goes)
        turn(m, if gone < 4.0 { to } else { a + (t * 0.9).sin() * 0.7 });
        o.look = look(m);
        o.sprint = far > 260.0 && s.stamina > 4.0 && !s.winded && s.reload_t <= 0.0 && s.bandage_t <= 0.0;
        let low = !o.sprint && m.look_for.is_none() && far < 170.0 && gone > 3.0;
        o.crouch = low != (s.stance == Stance::Crouched) && s.up_t <= 0.0 && !o.sprint;
        // a shut door in his way
        m.door_t -= dt;
        if m.door_t <= 0.0 && s.kit.job.is_none() {
            m.door_t = 0.6;
            if self.spy_prompt().map_or(false, |p| p.starts_with("[E] Open the door") || p.starts_with("Made fast")) {
                o.interact = true;
                m.way_t = 0.4;
            }
        }
        o
    }

    /// What he wants in his hands.
    fn commando_gun(&self, m: &Mind, s: &Spy, d: f32) -> Tool {
        let (six, rifle) = (s.ammo_for(0) > 0, s.ammo_for(1) > 0);
        if !m.opened && m.opens && s.loaded[0] == GUNS[0].holds || m.t < m.swap_at && six {
            Tool::Revolver
        } else if s.loaded[1] == 0 && s.loaded[0] > 0 && d < 140.0 {
            Tool::Revolver
        } else if rifle {
            Tool::Rifle
        } else if six {
            Tool::Revolver
        } else {
            // (no bow, whatever is in the pack: "he will not be firing a bow", Jon, 31 Dec 2026. Out of rounds he has the machete)
            Tool::Rifle
        }
    }

    fn commando_shoots(&self, m: &mut Mind, rng: &mut Rng, s: &Spy, f: &Memo, d: f32, to: f32, sees: bool, o: &mut Orders) {
        let t = m.t;
        let on = sees && turn_between(m.aim, to).abs() < 0.2;
        // the opening: the whole revolver, as fast as it will go
        if s.fanning {
            m.swap_at = t + rng.range(SWAPS.0, SWAPS.1);
            m.opened = true;
            return;
        }
        if !m.opened && m.opens && s.loaded[0] == GUNS[0].holds {
            let late = m.began.map_or(false, |b| t - b > GETS_NEAR);
            if late && d > m.fans {
                m.opened = true;
            } else {
                o.tool = Some(Tool::Revolver).filter(|q| *q != s.tool);
                // (hurt on his way there, he lets it off from where he is)
                let now = d < m.fans || (s.fan_t > 0.0 || t - m.hurt_at < 1.5) && d < GUNS[0].range * 0.8;
                o.aim = sees && now;
                return;
            }
        }
        m.opened = true;
        let want = self.commando_gun(m, s, d);
        if s.bandage_t > 0.0 || s.reload_t > 0.0 {
            return;
        }
        if want != s.tool {
            o.tool = Some(want);
            return;
        }
        let Some(g) = s.gun() else { return };
        if s.ammo_for(0) + s.ammo_for(1) == 0 {
            o.machete = d < 45.0;
            return;
        }
        if s.loaded[g] == 0 {
            // (the revolver takes three seconds: he does that when nothing is upon him)
            o.reload = s.spare[g] > 0 && (g == 1 || t >= m.swap_at && (d > 110.0 || f.runs));
            return;
        }
        if on && d < GUNS[g].range && t >= m.shot_at && s.shot_cd <= 0.0 && s.dodge_t <= 0.0 {
            o.fire = true;
            if m.burst == 0 {
                m.burst = rng.range(BURST.0, BURST.1) as u32;
            }
            m.burst -= 1;
            m.aims_from = t;
            m.shot_at = t + if m.burst > 0 { rng.range(CLICKS.0, CLICKS.1) } else { rng.range(BREATHES.0, BREATHES.1) } * if g == 0 { 2.0 } else { 1.0 };
        }
    }

    /// Where he walks with one in sight.
    fn commando_steps(&self, m: &mut Mind, rng: &mut Rng, s: &Spy, f: &Memo, d: f32, to: f32, o: &mut Orders) {
        let nears = !m.opened && m.opens && d > m.fans * 0.9;
        if m.t >= m.walk.1 {
            let mut w = WALKS.iter().find(|q| d < q.0).unwrap().1;
            if s.health < 35.0 {
                w[1] *= 2.0;
            }
            let mut u = rng.range(0.0, w.iter().sum());
            let k = w.iter().position(|q| { u -= q; u <= 0.0 }).unwrap_or(3);
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let mut walk = [Walk::To, Walk::Off, Walk::Across(side), Walk::Still][k];
            if f.runs && rng.chance(CHASES) {
                walk = Walk::To;
            }
            m.walk = (walk, m.t + rng.range(0.5, 1.0) * if rng.chance(0.3) { 3.5 } else { 1.0 });
        }
        let walk = if nears { Walk::To } else { m.walk.0 };
        let a = match walk {
            Walk::Still => return,
            Walk::To if d < 45.0 => return,
            Walk::To => to,
            Walk::Off => to + std::f32::consts::PI,
            Walk::Across(k) => to + k * std::f32::consts::FRAC_PI_2,
        };
        // (round what is in his way)
        let free = [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].into_iter().map(|e| a + e).find(|a| self.walks_clear((s.x, s.y), (s.x + a.cos() * 32.0, s.y + a.sin() * 32.0)));
        let Some(a) = free else {
            m.walk.1 = m.t;
            return;
        };
        o.go = (a.cos(), a.sin());
        o.sprint = f.runs && walk == Walk::To && d > 320.0 && !s.winded && s.stamina > 3.0;
        // (up from his crouch for the fight)
        o.crouch = s.stance == Stance::Crouched && !o.sprint;
    }

    /// Whether a man can walk straight from a to b.
    fn walks_clear(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let d = dist(a.0, a.1, b.0, b.1).max(0.01);
        let (nx, ny) = (-(b.1 - a.1) / d * 6.0, (b.0 - a.0) / d * 6.0);
        if self.wall_between(a.0, a.1, b.0, b.1) || self.wall_between(a.0 + nx, a.1 + ny, b.0 + nx, b.1 + ny) || self.wall_between(a.0 - nx, a.1 - ny, b.0 - nx, b.1 - ny) {
            return false;
        }
        let n = (d / 16.0).ceil() as usize;
        (1..=n).all(|k| {
            let u = k as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
            self.footing(x, y) && !self.rock_grid.any(x, y, 80.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 7.0)
        })
    }

    /// The next place to make for on his way to `goal`.
    fn commando_way(&self, m: &mut Mind, rng: &mut Rng, at: (f32, f32), goal: (f32, f32), dt: f32) -> (f32, f32) {
        // (held up: another way)
        m.stuck.2 += dt;
        if m.stuck.2 > 1.2 {
            if dist(m.stuck.0, m.stuck.1, at.0, at.1) < 6.0 {
                m.way = vec![(at.0 + rng.range(-40.0, 40.0), at.1 + rng.range(-40.0, 40.0))];
                m.way_t = 0.7;
            }
            m.stuck = (at.0, at.1, 0.0);
        }
        m.way_t -= dt;
        if m.way_t <= 0.0 || dist(m.to.0, m.to.1, goal.0, goal.1) > 40.0 && m.way_t < 1.2 {
            m.way = if self.walks_clear(at, goal) { vec![goal] } else { self.man_way(at, goal) };
            (m.way_t, m.to) = (2.0, goal);
        }
        while m.way.first().map_or(false, |p| dist(p.0, p.1, at.0, at.1) < 9.0) {
            m.way.remove(0);
        }
        while m.way.len() > 1 && self.walks_clear(at, m.way[1]) {
            m.way.remove(0);
        }
        m.way.first().copied().unwrap_or(goal)
    }

    /// A way on foot over a grid, round walls, rocks and water: to the goal, or as near to it as he can get (to a shut door, say).
    fn man_way(&self, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        const CELL: f32 = 15.0;
        const ROOM: f32 = 150.0;
        const MOST: usize = 3500;
        let (x0, y0) = (a.0.min(b.0) - ROOM, a.1.min(b.1) - ROOM);
        let (w, h) = ((((a.0 - b.0).abs() + ROOM * 2.0) / CELL) as i32 + 1, (((a.1 - b.1).abs() + ROOM * 2.0) / CELL) as i32 + 1);
        let at = |i: i32| (x0 + (i % w) as f32 * CELL, y0 + (i / w) as f32 * CELL);
        let sq = |p: (f32, f32)| ((p.1 - y0) / CELL).round() as i32 * w + ((p.0 - x0) / CELL).round() as i32;
        let (from, to) = (sq(a), sq(b));
        let left = |i: i32| { let p = at(i); dist(p.0, p.1, b.0, b.1) };
        let n = (w * h) as usize;
        let (mut cost, mut back, mut fit) = (vec![f32::MAX; n], vec![-1i32; n], vec![0u8; n]);
        let mut open = BinaryHeap::new();
        cost[from as usize] = 0.0;
        open.push((Reverse((left(from) * 10.0) as i64), from));
        let (mut best, mut seen) = ((f32::MAX, from), 0);
        while let Some((_, p)) = open.pop() {
            seen += 1;
            if left(p) < best.0 {
                best = (left(p), p);
            }
            if p == to || seen > MOST {
                break;
            }
            let (px, py) = at(p);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (i, j) = (p % w + dx, p / w + dy);
                if i < 0 || j < 0 || i >= w || j >= h {
                    continue;
                }
                let q = j * w + i;
                let (x, y) = at(q);
                let c = cost[p as usize] + CELL * ((dx * dx + dy * dy) as f32).sqrt();
                if c >= cost[q as usize] {
                    continue;
                }
                let k = &mut fit[q as usize];
                if *k == 0 {
                    let ok = self.footing(x, y) && !self.rock_grid.any(x, y, 80.0, |i| dist(x, y, self.rocks[i].x, self.rocks[i].y) < self.rocks[i].r + 7.0) && ![(5.5, 0.0), (-5.5, 0.0), (0.0, 5.5), (0.0, -5.5)].iter().any(|e| self.wall_between(x, y, x + e.0, y + e.1));
                    *k = 1 + ok as u8;
                }
                if *k == 1 || self.wall_between(px, py, x, y) {
                    continue;
                }
                (cost[q as usize], back[q as usize]) = (c, p);
                open.push((Reverse(((c + left(q)) * 10.0) as i64), q));
            }
        }
        let mut way = Vec::new();
        let mut q = best.1;
        if q == to {
            way.push(b);
        }
        while back[q as usize] >= 0 {
            way.push(at(q));
            q = back[q as usize];
        }
        way.reverse();
        way
    }
}

// ---------------------------------------------------------------- the checks

/// `--spy-test commando`: he plays Jon's part against the hunter, to be set against Jon's own fights; then he fights a copy of himself; then all three.
/// ISLA_TRIES fights of each; ISLA_PART=hunter|man|both for one of them.
pub fn main(seed: u32) {
    let tries = std::env::var("ISLA_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
    let part = std::env::var("ISLA_PART").unwrap_or_default();
    let on = |p: &str| part.is_empty() || part == p;
    if on("hunter") { World::commando_trial(seed, tries, test_room::Foes::Hunter) }
    if on("man") { World::commando_trial(seed, tries, test_room::Foes::Commando) }
    if on("both") { World::commando_trial(seed, tries, test_room::Foes::Both) }
}

impl World {
    fn commando_trial(seed: u32, tries: u32, foes: test_room::Foes) {
        use test_room::Foes;
        const STEP: f32 = 1.0 / 60.0;
        test_room::against(foes);
        let mut base = World::new(seed);
        if !base.open_room() {
            println!("no room on island {seed}");
            return;
        }
        let secs = 180.0;
        let (mut me_dead, mut hunter_dead, mut he_dead, mut kill_t, mut end_t) = (0, 0, 0, Vec::new(), Vec::new());
        let (mut shots, mut hits, mut near, mut walks) = ([0u32; 2], [0u32; 2], Vec::new(), [0.0f32; 5]);
        let (mut first_revolver, mut firsts, mut fanned, mut rolls, mut inside, mut all, mut slow, mut patched) = (0, 0, 0, 0, 0.0f32, 0.0f32, 0.0f32, 0);
        let mut fates: HashMap<String, u32> = HashMap::new();
        for n in 0..tries {
            let mut w = base.clone();
            w.rng = Rng::new(n as u64 * 977 + 3);
            if let Some(h) = w.hunt.as_mut() {
                h.reroll(n as u64 * 7 + 1);
            }
            w.spy.as_mut().unwrap().aim = n as f32 * 1.7;
            w.next_id += n * 13;
            w.room_foes();
            let my = w.spy.as_ref().unwrap().id;
            let mut m = Mind::new(n as u64 * 31 + 5, &[]);
            let (mut t, mut first, mut fan_was, mut roll_was) = (0.0f32, None::<f32>, false, false);
            let hunter = w.killer_ids.first().copied();
            let mut dead_t = [0.0f32; 2];
            while t < secs {
                let him = w.rival().filter(|s| s.end.is_none()).map(|s| (s.id, s.kit.heard()));
                let clock = std::time::Instant::now();
                let o = w.fights_like_jon(&mut m, him, STEP);
                let s = w.spy.as_ref().unwrap();
                let (was, gun, patch) = ([s.shots, w.commando.as_ref().map_or(0, |k| k.hits.0)], s.gun(), s.bandages);
                let hp = hunter.and_then(|i| w.get(i)).map_or(0.0, |c| c.health);
                w.weather = Weather::Mild;
                w.spy_frame(&o, STEP, || false);
                slow = slow.max(clock.elapsed().as_secs_f32() * 1000.0);
                t += STEP;
                let s = w.spy.as_ref().unwrap();
                patched += (s.bandages < patch) as u32;
                fanned += (s.fanning && !fan_was) as u32;
                rolls += (s.dodge_t > 0.0 && !roll_was) as u32;
                (fan_was, roll_was) = (s.fanning, s.dodge_t > 0.0);
                all += STEP;
                inside += w.indoors(s.x, s.y) as u32 as f32 * STEP;
                walks[if s.sprinting { 0 } else if s.stance == Stance::Crouched { 1 } else if !s.moving { 2 } else { 3 }] += STEP;
                if s.shots > was[0] {
                    if first.is_none() {
                        first = Some(t);
                        firsts += 1;
                        first_revolver += (gun == Some(0)) as u32;
                    }
                    let g = gun.unwrap_or(0);
                    shots[g] += 1;
                    let is = hunter.and_then(|i| w.get(i)).map_or(0.0, |c| c.health);
                    hits[g] += (is < hp - 4.0 || w.commando.as_ref().map_or(0, |k| k.hits.0) > was[1]) as u32;
                    if g == 1 {
                        near.push(m.foes.iter().find(|f| f.id == m.after).map_or(0.0, |f| dist(f.x, f.y, s.x, s.y)));
                    }
                }
                if std::env::var("ISLA_SHOW").is_ok() && (t / STEP) as u32 % 30 == 0 {
                    let line = |s: &Spy, m: &Mind| { let f = m.foes.iter().find(|f| f.id == m.after); format!("({:.0},{:.0}) hp {:.0} {:?} {}/{} {}{}{}bleed {:.0} sees {} d {:.0} {:?}", s.x, s.y, s.health, s.tool, s.loaded[0], s.loaded[1], if s.moving { "moves " } else { "" }, if s.reload_t > 0.0 { "reloads " } else { "" }, if s.bandage_t > 0.0 { "bandages " } else { "" }, s.bleeding, f.map_or(false, |f| f.since.is_some()), f.map_or(0.0, |f| dist(f.x, f.y, s.x, s.y)), m.walk.0) };
                    println!("{n} {t:.1} A {}", line(s, &m));
                    if let Some(k) = w.commando.as_ref() { println!("        B {}", line(k.other.as_ref().unwrap(), &k.mind)) }
                    if let Some(c) = hunter.and_then(|i| w.get(i)) { println!("        H ({:.0},{:.0}) hp {:.0} {:?}", c.x, c.y, c.health, w.hunt.as_ref().unwrap().killers.first().map(|k| k.plan)) }
                }
                let gone = [hunter.is_some() && hunter.map_or(false, |i| w.get(i).map_or(true, |c| !c.alive)), w.rival().map_or(false, |s| s.end.is_some())];
                for k in 0..2 {
                    if gone[k] && dead_t[k] == 0.0 {
                        dead_t[k] = t;
                    }
                }
                if s.end.is_some() || (hunter.is_none() || gone[0]) && (foes == Foes::Hunter || gone[1]) {
                    break;
                }
            }
            let s = w.spy.as_ref().unwrap();
            me_dead += s.end.is_some() as u32;
            if s.end.is_some() {
                *fates.entry(s.fate.clone()).or_insert(0) += 1;
            }
            hunter_dead += (dead_t[0] > 0.0) as u32;
            he_dead += (dead_t[1] > 0.0) as u32;
            if let Some(f) = first {
                if dead_t[0] > 0.0 { kill_t.push(dead_t[0] - f) }
            }
            end_t.push(t);
            if let Some(r) = w.rival().filter(|r| r.end.is_some()) {
                *fates.entry(format!("(the other) {}", r.fate)).or_insert(0) += 1;
            }
        }
        let mid = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) };
        let total: f32 = walks.iter().sum::<f32>().max(0.01);
        println!("{foes:?}: {tries} fights: the player's copy died {me_dead}, the hunter {hunter_dead}, the commando {he_dead}; first shot to the hunter's death {:.0} s, a fight {:.0} s", mid(&mut kill_t), mid(&mut end_t));
        println!("  first shot by revolver {first_revolver} of {firsts}; fanned {fanned}; rolls {:.1} a fight; revolver {}/{} hit, rifle {}/{} hit, rifle from {:.0}; bandaged {patched}", rolls as f32 / tries as f32, hits[0], shots[0], hits[1], shots[1], mid(&mut near));
        println!("  sprint {:.0}% crouch {:.0}% still {:.0}% walk {:.0}%, indoors {:.0}%; slowest frame {slow:.1} ms; {fates:?}", walks[0] / total * 100.0, walks[1] / total * 100.0, walks[2] / total * 100.0, walks[3] / total * 100.0, inside / all * 100.0);
    }
}
