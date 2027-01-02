// Sound: the person's own generated recordings (assets/sounds, named as in the sound list). Every species has its
// own voices; footfalls are sized by body, pace and ground; blows by the weapon; and looping island ambience (wind,
// insects, crickets, birds, surf, rain, running water, rooms) is mixed from what is in view and the time of day.
//
// build.rs builds in every .mp3 directly in assets/sounds. Those in assets/sounds/unused wait for the feature that
// needs them: move the file up one folder, then play it by name, takes and all, with `Audio::cue("skip_to_day", 1.0)`.

use crate::killer_music::{Piece, Score};
use crate::ruins::Kind;
use crate::sim::*;
use crate::species::*;
use crate::terrain::*;
use crate::spatial::{engine, engine::Clip, engine::Playing, Heard, Listener};
use std::collections::HashMap;
use std::rc::Rc;

// (name, file) of every sound built in, in order of name
include!(concat!(env!("OUT_DIR"), "/sounds.rs"));

/// The end of each voice's file names, in the order of `heard`.
const VOICES: [&str; heard::VOICES] = ["call", "alarm", "threat", "pack", "shutout", "hurt", "death", "courtship", "young_call", "distress", "young_lost"];

/// How loud each species' voice is.
const VOICE_LOUDNESS: [f32; NSP] = [
    0.55, // Dryosaurus
    0.8,  // Parasaurolophus
    0.7,  // Ankylosaurus
    1.0,  // Brachiosaurus
    0.55, // Oviraptor
    0.75, // Deinonychus
    0.85, // Baryonyx
    1.0,  // T. rex
    0.85, // Utahraptor
    0.4,  // Troodon
    0.6,  // Velociraptor
    0.45, // Psittacosaurus
    0.9,  // Triceratops
    0.55, // Protoceratops
    0.5,  // Struthiomimus
    0.9,  // Deinosuchus
    0.8,  // Stegosaurus
    0.6,  // Pachycephalosaurus
    0.9,  // Carnotaurus
];

/// How loud a species' voice of this kind is of itself.
pub fn voice_volume(sp: usize, kind: usize) -> f32 {
    VOICE_LOUDNESS[sp] * if matches!(kind, heard::CALL | heard::DEATH | heard::DISTRESS) { 1.0 } else { 0.8 }
}

/// How loud an animal's footfalls are of themselves, at the pace it is going.
pub fn tread(c: &Creature) -> f32 {
    let pace = (c.speed_now / c.def().max_speed).clamp(0.0, 1.2);
    [0.25, 0.32, 0.42, 0.6][weight_class(c.radius())] * (0.45 + 0.75 * pace)
}

/// Whether a species is a giant, heard from further off.
fn far_heard(sp: usize) -> bool {
    sp == TREX || sp == BRACH
}

/// Body classes for footfalls: 0 small runners (Dryosaurus, Oviraptor), 1 raptors, 2 heavy
/// (Parasaurolophus, Ankylosaurus, Baryonyx), 3 giants (Brachiosaurus, T. rex).
pub fn weight_class(radius: f32) -> usize {
    if radius >= 19.0 {
        3
    } else if radius >= 12.5 {
        2
    } else if radius >= 9.0 {
        1
    } else {
        0
    }
}
/// How far a species' voice carries: from about 2600 for Troodon to 5000 for the giants.
fn voice_reach(sp: usize) -> f32 {
    if far_heard(sp) { 5000.0 } else { 1600.0 + 2400.0 * VOICE_LOUDNESS[sp] }
}
/// How far footfalls carry, by body class; eating and drinking; and blows and falls, of small and large animals.
pub const STEP_REACH: [f32; 4] = [900.0, 1200.0, 2000.0, 3200.0];
const EAT_REACH: f32 = 900.0;
/// A giant creeping up on the player on foot: within this, its tread is this loud at least, and comes before all others.
const LOOMS: f32 = 450.0;
const LOOMING: f32 = 1.0;
/// How far inland the player on foot hears the surf (it used to stop where the shore left the view), so that he can find
/// the coast by ear. Only what he hears: animals take no notice of it.
const SURF_REACH: f32 = 1500.0;
const BLOW_REACH: [f32; 2] = [1500.0, 2600.0];
/// Voices fainter than this are far off: at most one starts every 0.6 s, so that they don't blur into a drone.
const FAR: f32 = 0.1;
/// Time left for a sound to leave the mixer (and its echo to die down) before it is let go.
const TAIL: f32 = 0.5;

const BODIES: [&str; 4] = ["small", "raptor", "heavy", "giant"];
const GROUNDS: [&str; 5] = ["walk", "run", "water", "paving", "wood"];

/// Whether `c` is a giant stealing up on the player `me`, `d` away.
fn looming(c: &Creature, me: Option<u32>, d: f32) -> bool {
    weight_class(c.def().base_radius) == 3 && c.growth() > 0.8 && d < LOOMS && me.is_some() && c.target_id == me && matches!(c.state, State::Sneaking | State::Stalking | State::Ambushing)
}

/// The sound of a body's foot on a kind of ground (a pier's planks tell only small from large).
fn footfall(body: &str, ground: &str) -> String {
    match (body, ground) {
        ("small" | "raptor", "wood") => "step_small_wood".into(),
        (_, "wood") => "step_large_wood".into(),
        _ => format!("step_{body}_{ground}"),
    }
}

/// What a species' blows sound like.
fn weapon(sp: usize) -> &'static str {
    match sp {
        ANKY => "tail_club",
        STEG => "tail_spikes",
        TRIC | PROTO => "horn_charge",
        PACH => "head_butt",
        BRACH => "stomp_attack",
        DEINO | UTAH | VELO => "claw_slash",
        _ if SPECIES[sp].base_radius >= 12.5 => "bite_large",
        _ => "bite_small",
    }
}

const AMB_WIND: usize = 0;
const AMB_INSECTS: usize = 1;
const AMB_CRICKETS: usize = 2;
const AMB_BIRDS: usize = 3;
const AMB_SURF: usize = 4;
const AMB_RAIN: usize = 5;
const AMB_STREAM: usize = 6;
const AMB_HIGHWIND: usize = 7;
const AMB_NIGHT_DEEP: usize = 8;
const AMB_ROOM_SMALL: usize = 9;
const AMB_ROOM_LARGE: usize = 10;
const AMB_RAIN_ROOF: usize = 11;
const AMB_HARBOUR: usize = 12;
const AMB_PIER: usize = 13;
const AMB_COUNT: usize = 14;
const AMBIENCE: [&str; AMB_COUNT] = ["wind", "insects", "crickets", "birds", "surf", "rain", "stream", "highwind", "night_deep", "room_small", "room_large", "rain_roof", "harbour", "pier"];

/// The surf to somebody on foot: how loud (0-1), and how far to the right and to the top of the screen it comes from (-1 to 1).
#[derive(Clone, Copy, Default, Debug)]
struct Surf {
    loud: f32,
    side: f32,
    up: f32,
    /// How far off the sea is.
    d: f32,
}

/// Looks for the sea all round (x, y). The nearest water counts most, so along a straight shore the surf comes from
/// straight ahead, and on a spit from both sides.
fn surf_from(t: &Terrain, x: f32, y: f32) -> Surf {
    const WAYS: usize = 32;
    let mut s = Surf { d: SURF_REACH, ..Default::default() };
    let mut all = 0.0;
    for k in 0..WAYS {
        let (sin, cos) = (k as f32 * std::f32::consts::TAU / WAYS as f32).sin_cos();
        let mut d = 0.0;
        while d < SURF_REACH && t.is_land(x + cos * d, y + sin * d) {
            d += CELL_SIZE * 0.5;
        }
        if d < SURF_REACH {
            let w = 1.0 / d.max(CELL_SIZE).powi(2);
            all += w;
            s.side += cos * w;
            s.up -= sin * w;
            s.d = s.d.min(d);
        }
    }
    if all > 0.0 {
        // (0.85 is what a long straight shore comes to)
        (s.side, s.up) = ((s.side / all / 0.85).clamp(-1.0, 1.0), (s.up / all / 0.85).clamp(-1.0, 1.0));
        s.loud = (1.0 - s.d / SURF_REACH).powf(1.5);
    }
    s
}

/// A file's name without its take: "trex_call_2" is a take of "trex_call".
fn without_take(name: &str) -> &str {
    match name.rsplit_once('_') {
        // (these are five different ones, not takes)
        Some(("shard_recording", _)) => name,
        Some((base, n)) if n.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => name,
    }
}

/// An MP3's samples (mixed down to one channel) and rate. The browser decodes them itself.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode(mp3: &'static [u8]) -> Option<(Vec<f32>, u32)> {
    use symphonia::core::{audio::SampleBuffer, formats::FormatOptions, io::MediaSourceStream, probe::Hint};
    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(mp3)), Default::default());
    // (gapless: leave out the padding MP3 adds at both ends, so that loops join up)
    let options = FormatOptions { enable_gapless: true, ..Default::default() };
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe().format(&hint, stream, &options, &Default::default()).ok()?.format;
    let mut decoder = symphonia::default::get_codecs().make(&format.default_track()?.codec_params, &Default::default()).ok()?;
    let (mut out, mut rate) = (Vec::new(), 0);
    while let Ok(packet) = format.next_packet() {
        let Ok(part) = decoder.decode(&packet) else { continue };
        let spec = *part.spec();
        let n = spec.channels.count();
        rate = spec.rate;
        let mut buf = SampleBuffer::<f32>::new(part.capacity() as u64, spec);
        buf.copy_interleaved_ref(part);
        out.extend(buf.samples().chunks_exact(n).map(|f| f.iter().sum::<f32>() / n as f32));
    }
    (!out.is_empty()).then_some((out, rate))
}

/// A sound under way, and where it comes from.
struct Voice {
    playing: Playing,
    x: f32,
    y: f32,
    reach: f32,
    walled: bool,
    volume: f32,
    /// When it is over.
    end: f32,
}

/// How loud the hunter killers' music is: under what the island sounds like close by, so that he can still hear what is round
/// him. (Mixed and measured with `--sound-music`; see docs/HUNTER_KILLERS.md.) It sinks to the first of these while one of them
/// charges its rifle near him, to the second under a roar, and to the third while the game is paused.
/// (3.5 dB louder since 27 Dec 2026*: "make the first shard music a little bit louder", then of all of it "make it louder". It was 0.5.)
const HUNT_MUSIC: f32 = 0.75;
/// (0.5 and 0.8 until 27 Dec 2026: in a long fight that was a dip every few seconds.)
const UNDER: [f32; 3] = [0.72, 0.9, 0.45];
/// A roar carries a ninth of the island: how loud it still is at the edge of that, where any other sound would be long gone, and how
/// much louder half way. How low the distance dulls it at most, in Hz. How long it takes to break off.
const ROAR_FAR: (f32, f32) = (0.15, 0.3);
const ROAR_CLEAR: f32 = 900.0;
/// And louder by this at every distance* (Jon, 27 Dec 2026: "make its roar slightly louder at all ranges"): 3 dB.
const ROAR_LOUDER: f32 = 1.41;
const BREAKS_OFF: f32 = 0.25;
/// How loud the themes of the end screen and the menu are.
const MUSIC: f32 = 0.8;
/// How much longer than it lasts a theme is waited for: the browser may still have to fetch it when it is asked for.
const FETCHING: f32 = if cfg!(target_arch = "wasm32") { 20.0 } else { TAIL };
/// Jon's two themes for a victory, and where it is kept which of them played last ("1" or "2"), so that the next victory has the other.
const VICTORY: &str = "music_victory";
const VICTORY_SLOT: u32 = 8;

/// Plays while an island is raised from the sea, round and round*, and on through the menu if that comes next. (In the browser the page
/// begins it, as the game is busy then, and the game takes it over: `Ears.raise` in web/index.html.)
const LOADING: &str = "music_loading";

/// The music of the loading screen before the other sounds are there.
pub struct Raising(Playing);

impl Raising {
    /// Begin it at once: of all the sounds only this one is made ready for it. (In the browser the page has begun it already.)
    pub async fn begin() -> Option<Raising> {
        #[cfg(target_arch = "wasm32")]
        return engine::rising().map(Raising);
        #[cfg(not(target_arch = "wasm32"))]
        Raising::first().await
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn first() -> Option<Raising> {
        let k = FILES.iter().position(|f| f.0 == LOADING)?;
        let clip = engine::load(&FILES[k..k + 1]).await.pop()??;
        Some(Raising(engine::play(&clip, &Heard::PLAIN, MUSIC, true, false)))
    }
}

/// Which of the two plays, from 0: the other than last time, or with nothing kept, whichever `chance` (0-1) falls on.
fn next_victory(last: Option<&[u8]>, chance: f64) -> usize {
    match last {
        Some(b"1") => 1,
        Some(b"2") => 0,
        _ => (chance >= 0.5) as usize,
    }
}

/// A theme under way, on the end screen or in the menu.
struct Theme {
    playing: Playing,
    menu: bool,
    /// 0-1: it fades out rather than stops.
    loud: f32,
    /// Its screen has been left, or another theme has begun: it is fading out, and doesn't come back.
    left: bool,
    /// When it is over.
    end: f32,
}

/// One of the hunter killers' roars: whose and which, and how loud it is (0-1: it breaks off when they draw off or die).
struct RoarOn {
    which: (u32, u32),
    playing: Option<Playing>,
    loud: f32,
    end: f32,
}

/// A piece of the hunter killers' music that is playing, coming up or dying away.
struct Tune {
    piece: Piece,
    playing: Playing,
    loud: f32,
    end: f32,
}

/// The most sounds from the world at once.
const AT_ONCE: usize = 48;

pub struct Audio {
    /// Every sound by name, with its takes.
    bank: HashMap<&'static str, Vec<Rc<Clip>>>,
    /// [species][voice, as in `heard`][take]
    voices: Vec<Vec<Vec<Rc<Clip>>>>,
    /// [body class][ground][take]
    steps: Vec<Vec<Vec<Rc<Clip>>>>,
    eat_budget: f32,
    eat_t: HashMap<u32, f32>,
    ambient: Vec<Option<Playing>>,
    amb_vol: [f32; AMB_COUNT],
    amb_side: [f32; AMB_COUNT],
    /// The surf as the player on foot hears it, when to look for the sea again, and how high and clear it sounds now.
    surf: Surf,
    surf_t: f32,
    surf_tone: (f32, f32),
    /// Sounds from the world still playing: they follow the ears.
    under_way: Vec<Voice>,
    /// Sounds without a place (controls, news), and when each is over.
    plain: Vec<(Playing, f32)>,
    /// The theme of the end screen or the menu, and any still fading out before it.
    themes: Vec<Theme>,
    /// Whether the end screen is up, or the menu. Once it is left, its theme fades out.
    pub at_end: bool,
    pub at_menu: bool,
    /// In the testing room: this piece of the hunters' music (`killer_music::TO_TRY`), whatever goes on.
    pub trying: Option<usize>,
    ears: Listener,
    pub muted: bool,
    /// The player on foot: which animal stands in for him, and where his ears are. None: they hang above the view.
    pub spot: Option<(u32, f32, f32)>,
    /// Where the animals he heard this frame were (`spy_ui` marks those he can't see).
    pub noted: Vec<(f32, f32, bool)>,
    /// How far the world has gone quiet for him (0-1), as he takes aim.
    pub hush: f32,
    /// Sounds that go on round him (a fire, a helicopter), silent when not wanted.
    going_on: HashMap<&'static str, Playing>,
    /// The last flash of lightning heard of, and the thunder still on its way: when it is here, and how loud.
    flash: Option<f32>,
    claps: Vec<(f32, f32)>,
    /// The hunter killers' music: which piece is wanted, those that play, and how far they are held down for something he should hear.
    score: Score,
    tunes: Vec<Tune>,
    /// The piece without a loop that has been played to its end and is still the one wanted: it isn't begun again.
    played: Option<Piece>,
    under: f32,
    roars: Vec<RoarOn>,
    /// Whether the music has been sent for (the browser fetches it once a mission begins).
    fetched: bool,
    /// Until when each species' voices are busy, and how loud the one playing is.
    busy: [[(f32, f32); heard::VOICES]; NSP],
    /// Until when far-off voices wait for the last one.
    far_t: f32,
    chatter_t: f32,
    step_budget: f32,
    step_idx: HashMap<u32, i64>,
    rng: u32,
    t: f32,
    /// How many sounds loaded (for the log).
    pub loaded: usize,
}

impl Audio {
    pub async fn load() -> Audio {
        let mut bank: HashMap<&'static str, Vec<Rc<Clip>>> = HashMap::new();
        let mut loaded = 0;
        for ((name, _), s) in FILES.iter().zip(engine::load(&FILES).await) {
            if let Some(s) = s {
                bank.entry(without_take(name)).or_default().push(Rc::new(s));
                loaded += 1;
            }
        }
        let get = |name: String| bank.get(name.as_str()).cloned().unwrap_or_default();
        let voices = SPECIES
            .iter()
            .map(|d| {
                let mut v: Vec<Vec<Rc<Clip>>> = VOICES.iter().map(|k| get(format!("{}_{}", d.id, k))).collect();
                // (not every kind hunts in packs or roars at buildings)
                for k in [heard::PACK, heard::SHUT_OUT] {
                    if v[k].is_empty() {
                        v[k] = v[heard::CALL].clone();
                    }
                }
                v
            })
            .collect();
        let steps = BODIES.iter().map(|b| GROUNDS.iter().map(|g| get(footfall(b, g))).collect()).collect();
        let ambient = AMBIENCE.iter().map(|a| get(format!("amb_{a}_loop")).pop().map(|s| engine::play(&s, &Heard::PLAIN, 0.0, true, matches!(*a, "surf" | "stream")))).collect();
        Audio {
            voices,
            steps,
            bank,
            eat_budget: 2.0,
            eat_t: Default::default(),
            ambient,
            amb_vol: [0.0; AMB_COUNT],
            amb_side: [0.0; AMB_COUNT],
            surf: Surf::default(),
            surf_t: 0.0,
            surf_tone: (0.0, Heard::PLAIN.cutoff),
            under_way: Vec::new(),
            plain: Vec::new(),
            themes: Vec::new(),
            at_end: false,
            at_menu: false,
            trying: None,
            ears: Listener::above(0.0, 0.0, 1.0),
            muted: false,
            spot: None,
            noted: Vec::new(),
            hush: 0.0,
            going_on: HashMap::new(),
            flash: None,
            claps: Vec::new(),
            score: Score::new(),
            tunes: Vec::new(),
            played: None,
            under: 1.0,
            roars: Vec::new(),
            fetched: false,
            busy: [[(0.0, 0.0); heard::VOICES]; NSP],
            far_t: 0.0,
            chatter_t: 2.0,
            step_budget: 4.0,
            step_idx: Default::default(),
            rng: 0x2545_f491,
            t: 0.0,
            loaded,
        }
    }

    /// A random number from 0 to 1.
    fn roll(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    /// Play a sound by its name in the sound list, without the take number (it picks one). It comes from nowhere in
    /// particular: for controls and news. Sounds in the world go through `cue_at`.
    pub fn cue(&mut self, name: &str, volume: f32) {
        if name.starts_with("music_") {
            self.theme(name);
            return;
        }
        let Some(s) = self.take(name) else { return };
        if self.muted || volume < 0.02 {
            return;
        }
        let p = engine::play(&s, &Heard::PLAIN, volume.min(1.2), false, false);
        let end = self.t + p.lasts + TAIL;
        self.plain.push((p, end));
    }

    /// Begin a theme; one that was playing fades out. A victory's goes round and round, the others play once.
    fn theme(&mut self, name: &str) {
        let victory = name == VICTORY;
        let clip = if victory {
            let k = next_victory(crate::read_slot(VICTORY_SLOT).as_deref(), macroquad::miniquad::date::now().fract());
            crate::write_slot(VICTORY_SLOT, (k + 1).to_string().as_bytes());
            self.bank.get(name).and_then(|takes| takes.get(k)).cloned()
        } else {
            self.take(name)
        };
        let Some(s) = clip else { return };
        self.themes.iter_mut().for_each(|q| q.left = true);
        let playing = engine::play(&s, &Heard::PLAIN, if self.muted { 0.0 } else { MUSIC }, victory, false);
        let end = if victory { f32::MAX } else { self.t + playing.lasts + FETCHING };
        self.themes.push(Theme { playing, menu: name == "music_menu", loud: 1.0, left: false, end });
    }

    /// A new island is on its way: what plays falls silent for the music of the loading screen, which fades out once there are frames again.
    pub fn raise(&mut self) {
        for p in std::mem::take(&mut self.themes).into_iter().map(|q| q.playing).chain(std::mem::take(&mut self.tunes).into_iter().map(|q| q.playing)) {
            p.stop();
        }
        for p in self.ambient.iter_mut().flatten().chain(self.going_on.values_mut()) {
            p.update(&Heard { gain: 0.0, echo: 0.0, ..Heard::PLAIN }, 0.0);
        }
        self.amb_vol = [0.0; AMB_COUNT];
        // (silently with the sound off, so that it is there when that is turned on in the menu)
        #[cfg(target_arch = "wasm32")]
        let music = engine::rising();
        #[cfg(not(target_arch = "wasm32"))]
        let music = self.take(LOADING).map(|s| engine::play(&s, &Heard::PLAIN, if self.muted { 0.0 } else { MUSIC }, true, false));
        self.raised(music.map(Raising));
    }

    /// The music of the loading screen goes on as the menu's. If it isn't the menu that follows, it fades out from the first frame on.
    pub fn raised(&mut self, music: Option<Raising>) {
        self.themes.extend(music.map(|m| Theme { playing: m.0, menu: true, loud: 1.0, left: false, end: f32::MAX }));
    }

    /// Whether the menu has its music already: the loading screen's.
    pub fn menu_has_music(&self) -> bool {
        self.themes.iter().any(|q| q.menu && !q.left)
    }

    /// One of a sound's takes.
    fn take(&mut self, name: &str) -> Option<Rc<Clip>> {
        let r = self.roll();
        let takes = self.bank.get(name).or_else(|| self.bank.get(stand_in(name)?))?;
        takes.get((r * takes.len() as f32) as usize % takes.len().max(1)).cloned()
    }

    /// How loud something at (x, y) that carries as far as `reach` is, before walls (0 if it can't be heard).
    fn loudness(&self, x: f32, y: f32, reach: f32) -> f32 {
        self.ears.hears(x, y, reach, false).map_or(0.0, |h| h.gain)
    }

    /// Play a sound at a place in the world. `volume` is its own loudness; the distance does the rest.
    fn play_at(&mut self, s: &Clip, world: &World, x: f32, y: f32, reach: f32, volume: f32) {
        if self.muted || self.under_way.len() >= AT_ONCE {
            return;
        }
        let walled = self.ears.walls && world.wall_between(self.ears.x, self.ears.y, x, y);
        let Some(h) = self.ears.hears(x, y, reach, walled) else { return };
        if h.gain * volume < 0.012 {
            return;
        }
        let playing = engine::play(s, &h, volume, false, true);
        let end = self.t + playing.lasts + TAIL;
        self.under_way.push(Voice { playing, x, y, reach, walled, volume, end });
    }

    /// Writes down that an animal at (x, y) could be heard by a player on foot (with the sound off as well). `metal`: a hunter killer.
    fn note(&mut self, x: f32, y: f32, reach: f32, volume: f32, metal: bool) {
        if self.spot.is_some() && self.noted.len() < 64 && self.loudness(x, y, reach) * volume > 0.03 {
            self.noted.push((x, y, metal));
        }
    }

    /// A sound at a place in the world, by its name in the sound list.
    pub fn cue_at(&mut self, name: &str, world: &World, x: f32, y: f32, reach: f32, volume: f32) {
        if name.starts_with("killer_") {
            self.note(x, y, reach, volume, true);
        }
        if let Some(s) = self.take(name) {
            self.play_at(&s, world, x, y, reach, volume);
        }
    }

    /// Keep these going, and no others: each by name, its place and reach (None: in his ear), and loudness.
    pub fn keep_on(&mut self, world: &World, want: &[(&'static str, Option<(f32, f32, f32)>, f32)]) {
        for (name, p) in &mut self.going_on {
            if !want.iter().any(|w| w.0 == *name) {
                p.update(&Heard { gain: 0.0, echo: 0.0, ..Heard::PLAIN }, 0.0);
            }
        }
        for &(name, at, volume) in want {
            let h = match at {
                None => Some(Heard::PLAIN),
                Some((x, y, reach)) => self.ears.hears(x, y, reach, self.ears.walls && world.wall_between(self.ears.x, self.ears.y, x, y)),
            };
            let (h, v) = h.map_or((Heard { gain: 0.0, echo: 0.0, ..Heard::PLAIN }, 0.0), |h| (h, if self.muted { 0.0 } else { volume }));
            if let Some(p) = self.going_on.get_mut(name) {
                p.update(&h, v);
            } else if v > 0.0 {
                if let Some(s) = self.take(name) {
                    self.going_on.insert(name, engine::play(&s, &h, v, true, at.is_some()));
                }
            }
        }
    }

    /// Move the ears, and let what is playing follow: louder and clearer as they come nearer, and from the right side.
    fn follow(&mut self, ears: Listener) {
        self.ears = ears;
        let (t, muted) = (self.t, self.muted);
        self.under_way.retain(|v| v.end > t);
        self.plain.retain(|p| p.1 > t);
        for v in &mut self.under_way {
            let h = ears.hears(v.x, v.y, v.reach, v.walled && ears.walls).unwrap_or(Heard { gain: 0.0, echo: 0.0, ..Heard::PLAIN });
            let h = if self.hush > 0.0 { Heard { gain: h.gain * (1.0 - 0.65 * self.hush), cutoff: h.cutoff.min(18000.0 - 17000.0 * self.hush.sqrt()), ..h } } else { h };
            v.playing.update(&h, if muted { 0.0 } else { v.volume });
        }
        if muted {
            for (p, _) in &mut self.plain {
                p.update(&Heard::PLAIN, 0.0);
            }
        }
    }

    /// A theme plays to its end (a victory's goes round until then), or fades out in about a second and a half once its screen is left.
    fn music_update(&mut self, dt: f32) {
        for q in &mut self.themes {
            q.left |= !if q.menu { self.at_menu } else { self.at_end };
            if q.left {
                q.loud = (q.loud - dt / 1.5).max(0.0);
            }
            q.playing.update(&Heard::PLAIN, if self.muted { 0.0 } else { MUSIC * q.loud });
        }
        let (over, on): (Vec<Theme>, Vec<Theme>) = std::mem::take(&mut self.themes).into_iter().partition(|q| q.loud <= 0.0 || self.t > q.end);
        over.into_iter().for_each(|q| q.playing.stop());
        self.themes = on;
    }

    /// The hunter killers' roars and music. After `update`, every frame, in a mission or not: without them there is nothing to play.
    pub fn hunt_sounds(&mut self, world: &World, dt: f32, live: bool) {
        if world.spy.is_some() && !self.fetched {
            self.fetched = true;
            self.bank.iter().filter(|b| b.0.starts_with("music_") && *b.0 != LOADING).flat_map(|b| b.1).for_each(|c| engine::fetch(c));
        }
        let want = if self.at_end { None } else { self.score.follow(world, if live { dt } else { 0.0 }, dt, self.played.is_some()) };
        let want = self.trying.filter(|_| world.spy.is_some() && !self.at_end).map(|k| crate::killer_music::TO_TRY[k].1).or(want);
        self.roar(world, dt);
        // what he should hear holds the music down, at once; it comes back slowly
        let near = self.roars.iter().any(|r| r.loud > 0.5 && r.playing.is_some());
        let under = if !live { UNDER[2] } else if world.killer_charging(1300.0) { UNDER[0] } else if near { UNDER[1] } else { 1.0 };
        self.under += (under - self.under) * (dt * if under < self.under { 9.0 } else { 1.3 }).min(1.0);
        // (the score stands still while the game is paused, and went on asking for the closing piece: it came round again and again)
        self.played = self.played.filter(|p| want == Some(*p));
        if let Some(p) = want.filter(|p| self.played != Some(*p) && !self.tunes.iter().any(|t| t.piece == *p)) {
            if let Some(s) = self.take(p.name) {
                let loud = if p.rise > 0.0 { 0.0 } else { 1.0 };
                let playing = engine::play(&s, &Heard::PLAIN, if self.muted { 0.0 } else { HUNT_MUSIC * p.gain * loud * self.under }, p.looped, false);
                let end = if p.looped { f32::MAX } else { self.t + playing.lasts + TAIL };
                self.tunes.push(Tune { piece: p, playing, loud, end });
            }
        }
        let (hold, t, muted) = (self.under, self.t, self.muted);
        for q in &mut self.tunes {
            let (to, secs) = if want == Some(q.piece) { (1.0, q.piece.rise) } else { (0.0, if want.is_none() && world.spy.is_none() { 1.0 } else { q.piece.fall }) };
            let by = dt / secs.max(0.01);
            q.loud += (to - q.loud).clamp(-by, by);
            q.playing.update(&Heard::PLAIN, if muted { 0.0 } else { HUNT_MUSIC * q.piece.gain * q.loud * q.loud * hold });
        }
        let (over, on): (Vec<Tune>, Vec<Tune>) = std::mem::take(&mut self.tunes).into_iter().partition(|q| q.end < t || (q.loud <= 0.0 && want != Some(q.piece)));
        for q in over {
            if want == Some(q.piece) && !q.piece.looped {
                self.played = want;
            }
            q.playing.stop();
        }
        self.tunes = on;
    }

    /// Which piece of the hunter killers' music is playing, for the recording of a run.
    pub fn hunt_music(&self) -> Option<&'static str> {
        self.tunes.iter().rev().find(|q| q.loud > 0.0).map(|q| q.piece.name)
    }

    /// Their roars follow them about, and break off with them.
    fn roar(&mut self, world: &World, dt: f32) {
        let now = world.killer_roars();
        let reach = crate::sim::spy::killer::fight::yell_reach();
        for &(which, (x, y), take, since, _) in &now {
            if self.roars.iter().any(|r| r.which == which) {
                continue;
            }
            // (one that began some time ago, in a run taken up again, is not begun again)
            let clip = self.bank.get("killer_yell").and_then(|t| t.get(take % t.len())).cloned().filter(|_| since < 0.5);
            let (mut playing, mut end) = (None, self.t + 9.0);
            if let (Some(s), Some((h, v))) = (clip, self.roar_from(world, x, y, reach)) {
                let p = engine::play(&s, &h, if self.muted { 0.0 } else { v }, false, true);
                end = self.t + p.lasts + TAIL;
                playing = Some(p);
            }
            self.roars.push(RoarOn { which, playing, loud: 1.0, end });
        }
        for i in 0..self.roars.len() {
            let on = now.iter().find(|n| n.0 == self.roars[i].which);
            if let Some((h, v)) = on.and_then(|n| self.roar_from(world, n.1 .0, n.1 .1, reach)) {
                if self.spot.is_some() {
                    self.noted.extend(on.map(|n| (n.1 .0, n.1 .1, true)));
                }
                // (its rifle charging must be heard over its own voice)
                let to = if on.map_or(false, |n| n.4) { 0.5 } else { 1.0 };
                let r = &mut self.roars[i];
                r.loud += (to - r.loud) * (dt * 6.0).min(1.0);
                if let Some(p) = &mut r.playing {
                    p.update(&h, if self.muted { 0.0 } else { v * r.loud });
                }
            }
            // broken off, though not when it is all but over anyway
            let r = &mut self.roars[i];
            if on.is_none() && self.t < r.end - TAIL - 0.6 {
                r.loud -= dt / BREAKS_OFF;
                if let Some(p) = &mut r.playing {
                    p.update(&Heard { echo: 0.0, ..Heard::PLAIN }, 0.0);
                }
            }
        }
        let t = self.t;
        let (over, on): (Vec<RoarOn>, Vec<RoarOn>) = std::mem::take(&mut self.roars).into_iter().partition(|r| r.end < t || r.loud <= 0.0);
        over.into_iter().filter_map(|r| r.playing).for_each(|p| p.stop());
        self.roars = on;
    }

    /// How a roar at (x, y) is heard, and how loud.
    fn roar_from(&self, world: &World, x: f32, y: f32, reach: f32) -> Option<(Heard, f32)> {
        roar_heard(&self.ears, x, y, reach, self.ears.walls && world.wall_between(self.ears.x, self.ears.y, x, y))
    }

    /// Speak at (x, y), unless the species is still busy with a voice about as loud. Returns whether it was played.
    fn voice(&mut self, world: &World, sp: usize, kind: usize, x: f32, y: f32, vol: f32) -> bool {
        let n = self.voices[sp][kind].len();
        let reach = voice_reach(sp);
        let near = self.loudness(x, y, reach);
        let (until, playing) = self.busy[sp][kind];
        // (a voice far off never keeps a near one from being heard)
        if n == 0 || (until > self.t && near < playing * 2.0) {
            return false;
        }
        if near < FAR {
            if self.far_t > self.t {
                return false;
            }
            self.far_t = self.t + 0.6;
        }
        let pick = (self.roll() * n as f32) as usize % n;
        let s = self.voices[sp][kind][pick].clone();
        self.note(x, y, reach, vol * VOICE_LOUDNESS[sp], false);
        self.play_at(&s, world, x, y, reach, vol * VOICE_LOUDNESS[sp]);
        // (calls last 1 to 4 seconds, longer for bigger animals; alarms and cries of pain are short)
        let size = SPECIES[sp].base_radius;
        let wait = match kind {
            heard::ALARM | heard::HURT => 0.6,
            heard::DEATH => 0.2,
            _ => (size / 9.0).clamp(1.0, 3.0),
        };
        self.busy[sp][kind] = (self.t + wait, near);
        true
    }

    /// Thunder: after each flash, the later and the duller the further off it struck; and a storm mutters in between.
    fn thunder(&mut self, world: &World, dt: f32) {
        use crate::sim::wildfire::Storm;
        if let Some((x, y, at)) = world.wild.flash.filter(|f| Some(f.2) != self.flash && world.time - f.2 < 1.0) {
            self.flash = Some(at);
            let d = dist(self.ears.x, self.ears.y, x, y);
            // (sound goes 343 m a second, 30 units to the metre)
            self.claps.push((self.t + d / 10_300.0, 0.25 + 0.85 * (1.0 - d / 16_000.0).max(0.0).powi(2)));
        }
        let near = match world.wild.storm {
            Storm::None => 0.0,
            Storm::Gathers(t) => 1.0 - t / crate::sleep::HOUR,
            Storm::Rains => 1.0,
            Storm::Passes(t) => t / crate::sleep::HOUR,
        };
        if near > 0.0 && self.roll() < dt / 22.0 {
            let loud = 0.08 + 0.2 * near * self.roll();
            self.claps.push((self.t, loud));
        }
        let t = self.t;
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.claps).into_iter().partition(|c| c.0 <= t);
        self.claps = later;
        for (_, loud) in now {
            self.cue("thunder", loud);
        }
    }

    /// Play this frame's sounds: dinosaur voices for calls, roars, alarms, wounds and deaths, blows and falls, now and
    /// then a voice from an animal in view, eating and drinking, footfalls for animals in view, and the ambience.
    pub fn update(&mut self, world: &mut World, to_screen: impl Fn(f32, f32) -> (f32, f32), sw: f32, sh: f32, zoom: f32, dt: f32, live: bool, to_world: impl Fn(f32, f32) -> (f32, f32)) {
        self.t += dt;
        self.noted.clear();
        self.music_update(dt);
        let (ex, ey) = to_world(sw * 0.5, sh * 0.5);
        self.follow(self.spot.map_or(Listener::above(ex, ey, zoom), |(_, x, y)| Listener::on_foot(x, y)));
        let me = self.spot.map(|s| s.0);
        self.ambience_update(world, sw, sh, zoom, dt, &to_world);
        let mut events = std::mem::take(&mut world.sound_events);
        if !live {
            return;
        }
        self.thunder(world, dt);
        // at most three voices and three blows a frame: deaths first, then wounds, then cries for help, then the rest, the nearest first of each
        let ears = self.ears;
        let order = |e: &(usize, f32, f32, usize)| match e.0 {
            heard::DEATH => 0,
            heard::HURT => 1,
            heard::DISTRESS | heard::YOUNG_LOST => 2,
            _ => 3,
        };
        events.sort_by(|a, b| order(a).cmp(&order(b)).then(dist(ears.x, ears.y, a.1, a.2).total_cmp(&dist(ears.x, ears.y, b.1, b.2))));
        let (mut voices, mut blows) = (0, 0);
        for (what, x, y, sp) in events {
            if sp >= NSP {
                continue;
            }
            match what {
                heard::ARRIVAL => self.cue("event_arrival", 0.6),
                heard::EXTINCT => self.cue("event_extinct", 0.7),
                _ if what < heard::VOICES => {
                    let vol = if matches!(what, heard::CALL | heard::DEATH | heard::DISTRESS) { 1.0 } else { 0.8 };
                    if voices < 3 && self.voice(world, sp, what, x, y, vol) {
                        voices += 1;
                    }
                }
                _ if blows < 3 => {
                    let big = SPECIES[sp].base_radius >= 12.5;
                    let reach = BLOW_REACH[big as usize];
                    if self.loudness(x, y, reach) < 0.05 {
                        continue;
                    }
                    blows += 1;
                    let name = match what {
                        heard::BLOW if sp == DSUC && world.terrain.water_at(x, y) != Water::None => "river_lunge",
                        heard::BLOW => weapon(sp),
                        heard::SHOVE => match weapon(sp) {
                            // (a contest, not a hunt: hunters push without biting)
                            "bite_small" | "bite_large" | "claw_slash" => "shove",
                            w => w,
                        },
                        heard::FALL if big => "fall_large",
                        heard::FALL => "fall_small",
                        heard::HATCHING => "egg_hatch",
                        _ => continue,
                    };
                    self.note(x, y, reach, if big { 0.8 } else { 0.5 }, false);
                    self.cue_at(name, world, x, y, reach, if big { 0.8 } else { 0.5 });
                }
                _ => {}
            }
        }

        // the island's chatter: every few seconds an animal in view calls, grunts or growls (but a hunter on the
        // prowl keeps quiet)
        self.chatter_t -= dt;
        if self.chatter_t <= 0.0 {
            self.chatter_t = 1.8 + 2.5 * self.roll();
            let visible: Vec<&Creature> = world
                .creatures
                .iter()
                .filter(|c| Some(c.id) != me && !matches!(c.state, State::Sleeping | State::Sneaking | State::Stalking | State::LyingInWait | State::Ambushing | State::TrackingBlood) && {
                    let (sx, sy) = to_screen(c.x, c.y);
                    sx > 0.0 && sy > 0.0 && sx < sw && sy < sh
                })
                .collect();
            if !visible.is_empty() && zoom > 0.2 {
                let c = visible[(self.roll() * visible.len() as f32) as usize % visible.len()];
                let kind = if c.growth() < 0.6 {
                    heard::YOUNG
                } else if c.def().diet == Diet::Carn && !(c.sp == TREX && self.roll() > 0.7) {
                    heard::THREAT
                } else {
                    heard::CALL
                };
                self.voice(world, c.sp, kind, c.x, c.y, 0.6);
            }
        }

        // eating and drinking: tearing at kills, munching in meadows and trees, gulps when fishing, eggs cracking and
        // lapping at the water's edge; about 6 a second in all, loudest first
        if zoom >= 0.35 {
            self.eat_budget = (self.eat_budget + dt * 6.0).min(3.0);
            let mut eaters: Vec<(f32, f32, &Creature, &'static str)> = Vec::new();
            for c in &world.creatures {
                let big = weight_class(c.radius()) >= 2;
                // (what it sounds like, how loud, and the time from one to the next)
                let (name, loud, gap) = match c.state {
                    // (a rip of flesh or a breaking branch takes its time)
                    State::Feeding => (if big { "eat_meat_large" } else { "eat_meat_small" }, 0.75, if big { 1.7 } else { 1.1 }),
                    State::RaidingNest if c.speed_now < 3.0 => ("eat_egg", 0.75, 1.2),
                    State::Grazing => (if big { "eat_plants_large" } else { "eat_plants_small" }, 0.4, if big { 1.6 } else { 1.0 }),
                    State::Fishing if c.speed_now < 3.0 => ("eat_fish", 0.6, 1.0),
                    State::Drinking if c.speed_now < 3.0 => (if big { "drink_large" } else { "drink_small" }, 0.5, if big { 2.4 } else { 1.6 }),
                    _ => continue,
                };
                let near = self.loudness(c.x, c.y, EAT_REACH);
                if near <= 0.0 {
                    continue;
                }
                let due = self.eat_t.entry(c.id).or_insert(self.t + (c.id % 7) as f32 * 0.07);
                if self.t < *due {
                    continue;
                }
                *due = self.t + gap + (c.id % 5) as f32 * 0.04;
                let body = 0.35 + c.radius() / 40.0;
                let vol = body * loud;
                if vol * near > 0.04 {
                    eaters.push((vol * near, vol, c, name));
                }
            }
            if self.eat_t.len() > 4000 {
                self.eat_t.clear();
            }
            eaters.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let n = (self.eat_budget.floor() as usize).min(eaters.len());
            self.eat_budget -= n as f32;
            for (_, vol, c, name) in eaters.into_iter().take(n) {
                self.note(c.x, c.y, EAT_REACH, vol, world.killer_ids.contains(&c.id));
                self.cue_at(name, world, c.x, c.y, EAT_REACH, vol);
            }
        }

        // footfalls: one per step, heavier and louder for big bodies, quicker and harder when running
        if zoom < 0.3 {
            return;
        }
        let mut cands: Vec<(f32, f32, &Creature, usize, usize)> = Vec::new();
        for c in &world.creatures {
            if c.speed_now < 3.0 || Some(c.id) == me {
                continue;
            }
            let w = weight_class(c.radius());
            let near = self.loudness(c.x, c.y, STEP_REACH[w]);
            if near <= 0.0 {
                continue;
            }
            // one footfall each time a foot comes down (twice per stride)
            let idx = (c.walk_phase / std::f32::consts::FRAC_PI_2) as i64;
            let prev = self.step_idx.insert(c.id, idx);
            if prev.map_or(true, |p| p == idx) {
                continue;
            }
            let pace = (c.speed_now / c.def().max_speed).clamp(0.0, 1.2);
            let ground = if c.depth > 0.08 {
                2
            } else if world.hard_ground(c.x, c.y) {
                3
            } else if world.terrain.on_deck(c.x, c.y) {
                4
            } else if pace > 0.62 {
                1
            } else {
                0
            };
            let vol = tread(c);
            let looms = me.is_some() && looming(c, me, dist(c.x, c.y, self.ears.x, self.ears.y));
            let vol = if looms { vol.max(LOOMING) } else { vol };
            if vol * near > 0.03 {
                cands.push((vol * near + if looms { 10.0 } else { 0.0 }, vol, c, w, ground));
            }
        }
        if self.step_idx.len() > 4000 {
            self.step_idx.clear();
        }
        cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        // a budget of about 14 footfalls a second (bursts of up to 4), loudest first, so a running
        // herd doesn't pile hundreds of overlapping sounds onto the mixer
        self.step_budget = (self.step_budget + dt * 14.0).min(4.0);
        let n = (self.step_budget.floor() as usize).min(cands.len());
        self.step_budget -= n as f32;
        for (_, vol, c, w, ground) in cands.into_iter().take(n) {
            let n = self.steps[w][ground].len();
            if n > 0 {
                let pick = (self.roll() * n as f32) as usize % n;
                let s = self.steps[w][ground][pick].clone();
                if Some(c.id) != me {
                    self.note(c.x, c.y, STEP_REACH[w], vol, world.killer_ids.contains(&c.id));
                }
                self.play_at(&s, world, c.x, c.y, STEP_REACH[w], vol);
            }
        }
    }

    /// Mix the ambience from the land in view: wind on hills and open ground (stronger zoomed out and
    /// in the dry season) and a harder wind on the peaks, cicadas and birds by day in the jungle and on the plains,
    /// crickets at night and a hush in its darkest hours, surf on the coast, running water near rivers and lakes, rain in
    /// the monsoon. With the view close in on a room, the room's own sound, and rain on its roof.
    fn ambience_update(&mut self, world: &World, sw: f32, sh: f32, zoom: f32, dt: f32, to_world: &impl Fn(f32, f32) -> (f32, f32)) {
        let t = &world.terrain;
        let (mut jungle, mut plains, mut hills, mut coast, mut water, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // (which side of the view the sea and the running water are on, -1 to 1)
        let (mut sea_side, mut water_side) = (0.0f32, 0.0f32);
        for j in 0..4 {
            for i in 0..6 {
                let side = (i as f32 - 2.5) / 2.5;
                let (x, y) = to_world(sw * (i as f32 + 0.5) / 6.0, sh * (j as f32 + 0.5) / 4.0);
                n += 1.0;
                if matches!(t.water_at(x, y), Water::River | Water::Lake) {
                    water += 1.0;
                    water_side += side;
                    continue;
                }
                match t.biome_at(x, y) {
                    Biome::Jungle => jungle += 1.0,
                    Biome::Plains => plains += 1.0,
                    Biome::Highlands => hills += 1.0,
                    Biome::Coast | Biome::Ocean => {
                        coast += 1.0;
                        sea_side += side;
                    }
                    Biome::River => {
                        water += 1.0;
                        water_side += side;
                    }
                }
            }
        }
        let mut sides = [0.0f32; AMB_COUNT];
        sides[AMB_SURF] = sea_side / coast.max(1.0) * 0.7;
        sides[AMB_STREAM] = water_side / water.max(1.0) * 0.7;
        let (jungle, plains, hills, coast, water) = (jungle / n, plains / n, hills / n, coast / n, water / n);
        let tod = world.time_of_day();
        let night = crate::sim::sleep::night_depth(tod);
        let day = 1.0 - night;
        // 0 at sunset and sunrise, 1 in the middle of the night
        let sunset = crate::sim::sleep::SUNSET;
        let deep = (1.0 - ((tod - (1.0 + sunset) * 0.5) / ((1.0 - sunset) * 0.5)).abs()).clamp(0.0, 1.0);
        let morning = if tod < 0.2 { 1.0 + (0.2 - tod) * 4.0 } else { 1.0 };
        let near = ((zoom - 0.12) / 0.6).clamp(0.0, 1.0);
        let monsoon = world.weather == Weather::Monsoon;
        let dry = world.weather == Weather::Dry;
        let rain_damp = if monsoon { 0.5 } else { 1.0 };
        let (mx, my) = to_world(sw * 0.5, sh * 0.5);
        let peak = ((t.elev_at(mx, my) - 0.62) / 0.15).clamp(0.0, 1.0) * hills;
        // (the building in the middle of the view, once it fills a good part of it)
        let room = if zoom > 0.6 { world.nav.as_ref().and_then(|n| n.room_at(mx, my).map(|(b, _)| n.ruins.buildings[b].kind)) } else { None };
        let mut target = [0.0f32; AMB_COUNT];
        target[AMB_WIND] = (0.14 + 0.55 * hills + 0.22 * plains + 0.2 * coast) * (0.7 + 0.6 * (1.0 - near)) * if dry { 1.3 } else { 1.0 } * (1.0 - 0.6 * peak);
        target[AMB_HIGHWIND] = 0.6 * peak;
        target[AMB_INSECTS] = (0.55 * jungle + 0.3 * plains) * day * near * rain_damp * if dry { 1.2 } else { 1.0 };
        target[AMB_CRICKETS] = (0.5 * jungle + 0.45 * plains + 0.2 * hills) * night * near * rain_damp * (1.0 - 0.5 * deep);
        target[AMB_NIGHT_DEEP] = 0.5 * deep * near * rain_damp;
        target[AMB_BIRDS] = (0.5 * jungle + 0.15 * plains + 0.1 * coast) * day * morning * near * rain_damp;
        target[AMB_SURF] = 0.7 * coast * (0.5 + 0.5 * near);
        // (on foot it carries inland, from the side the sea is on, duller the further off)
        let (mut up, mut clear) = (0.0, Heard::PLAIN.cutoff);
        if let Some((_, x, y)) = self.spot {
            if self.t >= self.surf_t {
                self.surf_t = self.t + 0.25;
                self.surf = surf_from(t, x, y);
            }
            let s = self.surf;
            target[AMB_SURF] = 0.7 * s.loud;
            sides[AMB_SURF] = s.side * 0.85;
            clear = crate::spatial::clearness(s.d);
            // (the desktop can't change the tone of a sound that is playing)
            up = if cfg!(target_arch = "wasm32") { s.up } else { 0.0 };
        }
        target[AMB_RAIN] = if monsoon { 0.5 } else { 0.0 };
        target[AMB_STREAM] = 0.55 * water.min(0.6) / 0.6 * near;
        // the harbour front, and the sea under the pier; now and then the bell of a buoy lost somewhere off it
        if let Some(p) = world.nav.as_ref().and_then(|n| n.ruins.piers.first()) {
            let (front, out) = p.how_near(mx, my);
            target[AMB_HARBOUR] = 0.5 * (1.0 - front / 700.0).max(0.0) * near;
            target[AMB_PIER] = 0.55 * (1.0 - out / 350.0).max(0.0) * near;
            target[AMB_SURF] *= 1.0 - target[AMB_PIER];
            let heard = (1.0 - out / 900.0).max(0.0) * near;
            if heard > 0.05 && self.roll() < dt / 22.0 {
                // (out at sea, off the head of the pier)
                let (bx, by) = p.to_world(0.0, p.len + p.depth + 250.0);
                self.cue_at("buoy_bell", world, bx, by, 3000.0, 0.5);
            }
        }
        if let Some(kind) = room {
            for v in &mut target {
                *v *= 0.35;
            }
            let large = matches!(kind, Kind::Hospital | Kind::Warehouse | Kind::Factory | Kind::DryDock);
            target[if large { AMB_ROOM_LARGE } else { AMB_ROOM_SMALL }] = 0.5;
            if monsoon {
                target[AMB_RAIN] = 0.1;
                target[AMB_RAIN_ROOF] = 0.5;
            }
        }
        // (the island steps back for the theme of the end screen or the menu)
        let under = if self.themes.iter().any(|q| !q.left) { 0.35 } else { 1.0 };
        let master = if self.muted { 0.0 } else { 0.55 * (1.0 - 0.75 * self.hush) * under };
        let k = (dt * 1.2).min(1.0);
        self.surf_tone.0 += (up - self.surf_tone.0) * k;
        self.surf_tone.1 += (clear - self.surf_tone.1) * k;
        for i in 0..AMB_COUNT {
            self.amb_vol[i] += (target[i] * master - self.amb_vol[i]) * k;
            self.amb_side[i] += (sides[i] - self.amb_side[i]) * k;
            if let Some(p) = &mut self.ambient[i] {
                let h = Heard { side: self.amb_side[i], ..Heard::PLAIN };
                let h = if i == AMB_SURF { Heard { up: self.surf_tone.0, cutoff: self.surf_tone.1, ..h } } else { h };
                p.update(&h, self.amb_vol[i]);
            }
        }
    }
}

/// Most of the hunter killers' sounds aren't recorded yet: each of these is played by one there is. A file with the name on the left (as
/// `killer_laser_1.mp3`) in assets/sounds takes its place by itself. See docs/HUNTER_KILLERS.md for what each should be.
pub const STAND_INS: [(&str, &str); 21] = [
    ("killer_wonder", "deinonychus_alarm"),
    ("killer_lost", "deinonychus_shutout"),
    ("killer_contact", "utahraptor_threat"),
    ("killer_chatter", "deinonychus_pack"),
    ("killer_hurt", "utahraptor_hurt"),
    ("killer_laser", "radio_call"),
    ("killer_charge", "scan_room"),
    ("killer_pulse", "gun_echo_open"),
    ("killer_hit", "bone_break"),
    ("killer_green_charge", "scan_room"),
    ("killer_green", "locator_ping"),
    ("killer_green_hit", "bullet_hit_wall"),
    ("killer_flare", "smoke_burst"),
    ("killer_rush", "utahraptor_pack"),
    ("killer_trap", "battery_swap"),
    ("cam_alert", "shard_chirp"),
    ("cam_off", "battery_low"),
    ("trap_zap", "battery_low"),
    ("grenade_throw", "rock_throw"),
    ("grenade_beep", "ui_click"),
    ("grenade_blast", "rifle_fire"),
];

fn stand_in(name: &str) -> Option<&'static str> {
    STAND_INS.iter().find(|s| s.0 == name).map(|s| s.1)
}

/// A roar is the one sound that is still heard where it ends: it fades to a share of its loudness, not to nothing.
fn roar_heard(ears: &Listener, x: f32, y: f32, reach: f32, walled: bool) -> Option<(Heard, f32)> {
    let d = dist(ears.x, ears.y, x, y);
    // (a little past its reach it dies away)
    let edge = ((reach * 1.08 - d) / (reach * 0.08)).clamp(0.0, 1.0);
    if edge <= 0.0 {
        return None;
    }
    let h = ears.hears(x, y, 1e9, walled)?;
    let least = (ROAR_FAR.0 + ROAR_FAR.1 * (1.0 - d / reach).max(0.0).powi(2)) * if walled { 0.7 } else { 1.0 };
    let up = (least / h.gain.max(1e-6)).max(1.0);
    Some((Heard { gain: h.gain * up * edge, echo: h.echo * up.sqrt() * edge, cutoff: if walled { h.cutoff } else { h.cutoff.max(ROAR_CLEAR) }, ..h }, ROAR_LOUDER))
}

/// Every name the game plays, for checking that none is missing.
fn wanted() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (sp, d) in SPECIES.iter().enumerate() {
        for (k, name) in VOICES.iter().enumerate() {
            if k != heard::PACK && k != heard::SHUT_OUT {
                v.push(format!("{}_{}", d.id, name));
            }
        }
        v.push(weapon(sp).into());
    }
    for sp in [DEINO, UTAH, VELO] {
        v.push(format!("{}_pack", SPECIES[sp].id));
    }
    for sp in [DEINO, UTAH, VELO, BARY, TREX, CARN] {
        v.push(format!("{}_shutout", SPECIES[sp].id));
    }
    v.extend(BODIES.iter().flat_map(|b| GROUNDS.iter().map(move |g| footfall(b, g))));
    v.extend(AMBIENCE.iter().map(|a| format!("amb_{a}_loop")));
    let rest = "thunder river_lunge shove fall_small fall_large egg_hatch eat_meat_small eat_meat_large eat_plants_small eat_plants_large eat_fish eat_egg drink_small drink_large event_arrival event_extinct ui_select ui_pause ui_resume ui_save skip_to_day skip_to_night story_nudge story_danger story_birth story_dawn story_crossing story_life_end buoy_bell";
    let spy = "radio_hunters_two killer_death killer_retreat killer_yell killer_thunder radio_scream music_hunter_end music_hunter_fight_loop music_hunter_seen_loop music_hunter_theme ammo_pickup bandage bone_break bite_miss boat_horn boat_leave bullet_hit_armour bullet_hit_flesh bullet_hit_ground bullet_hit_wall craft_item gun_echo_indoor gun_echo_open gun_empty locator_on locator_ping map_mark music_loading music_lost music_menu music_victory parachute_fall_loop parachute_land parachute_open pickup_warning radio_arrived radio_call radio_confirm_dock radio_leaving radio_missed radio_too_early revolver_close revolver_fire revolver_open rifle_fire rifle_ready rifle_reload scan_empty scan_found scan_room shard_pickup shard_hum_loop spy_death spy_dodge spy_hurt spy_step_concrete spy_step_grass spy_step_leaves spy_step_mud spy_step_paving spy_step_rock spy_step_sand spy_step_water spy_step_wood spy_tired arrow_hit arrow_land_ground arrow_land_wall barricade_build_loop battery_low battery_swap binoculars boil_loop bow_fire cook_loop crank_loop dismantle_loop door_break door_close door_hit_large door_hit_small door_open door_scratch fire_light fire_loop fire_out flare_loop flask_fill grapple_throw headlamp_off headlamp_on heli_far_loop heli_leave heli_near_loop locator_lock machete_butcher machete_hit machete_swing nest_dismantle pickup_herb pickup_stone pickup_twig radio_confirm_hill reinforce_loop rock_throw sextant_adjust sleep_start sleep_wake smoke_burst smoke_cloud_loop sniff spy_climb spy_climb_strain spy_drink spy_eat brush_large brush_small spy_heartbeat_loop spy_treetop_loop stunned_large stunned_small trex_roar shard_chirp ui_click ui_close ui_error ui_open weapon_switch";
    v.extend(spy.split(' ').map(String::from));
    v.extend(rest.split(' ').map(String::from));
    v.sort();
    v.dedup();
    v
}

/// For the self-test, without touching a sound device: how many sounds are built in and how many of them decode to
/// something that can be heard, which of the names the game plays have no file, which files it never plays, and
/// whether the giants' stomps are bassier than small runners' footfalls.
#[cfg(not(target_arch = "wasm32"))]
pub fn sound_check() -> (usize, usize, Vec<String>, Vec<&'static str>, bool) {
    use rayon::prelude::*;
    let good = FILES.par_iter().filter(|(_, mp3)| decode(mp3).map_or(false, |(s, rate)| rate == 44100 && s.iter().any(|x| x.abs() > 0.05))).count();
    let wanted = wanted();
    let missing = wanted.iter().filter(|w| !FILES.iter().any(|(n, _)| without_take(n) == *w)).cloned().collect();
    let idle = FILES.iter().map(|(n, _)| *n).filter(|n| !n.starts_with("shard_recording") && !wanted.iter().any(|w| w == without_take(n))).collect();
    // the share of a sound's energy below about 120 Hz (a crude low-pass)
    let bass = |name: &str| {
        let Some((s, _)) = FILES.iter().find(|(n, _)| *n == name).and_then(|(_, mp3)| decode(mp3)) else { return 0.0 };
        let mut lp = 0.0f32;
        let low: f32 = s.iter().map(|x| { lp += (x - lp) * 0.017; lp * lp }).sum();
        low / s.iter().map(|x| x * x).sum::<f32>().max(1e-9)
    };
    (FILES.len(), good, missing, idle, bass("step_giant_walk_1") > bass("step_small_walk_1") * 2.0)
}
#[cfg(target_arch = "wasm32")]
pub fn sound_check() -> (usize, usize, Vec<String>, Vec<&'static str>, bool) {
    let missing = wanted().into_iter().filter(|w| !FILES.iter().any(|(n, _)| without_take(n) == w)).collect();
    (FILES.len(), FILES.len(), missing, Vec::new(), true)
}

/// Check option: write a WAV of a T. rex and a Deinonychus calling to a player on foot from eight ways round (`round`:
/// from the top of the screen, clockwise), or of a T. rex calling from further and further away, then from left to right, then behind a
/// wall, exactly as the desktop game prepares it, and print how loud each is and how long it took to prepare.
#[cfg(not(target_arch = "wasm32"))]
pub fn spatial_demo(file: &str, round: bool) {
    let find = |name: &str| FILES.iter().find(|(n, _)| *n == name).copied().unwrap();
    let ears = if round { Listener::on_foot(0.0, 0.0) } else { Listener::above(0.0, 0.0, 1.0) };
    let mut places = vec![
        (0.0, 0.0, false), (0.0, 500.0, false), (0.0, 1000.0, false), (0.0, 2000.0, false), (0.0, 4000.0, false),
        (-500.0, 0.0, false), (0.0, 0.0, false), (500.0, 0.0, false),
        (0.0, 300.0, false), (0.0, 300.0, true),
    ];
    if round {
        places = (0..8).map(|i| (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos()).map(|(s, c)| (s * 600.0, -c * 600.0, false)).collect();
    }
    let clips = engine::decode_all(&[find("trex_call_1"), find("deinonychus_call_1")][..if round { 2 } else { 1 }]);
    let mut out: Vec<(f32, f32)> = Vec::new();
    println!("{:>7} {:>7} {:>5}  {:>7} {:>7}  {:>6} {:>6}  {:>6}", "x", "y", "wall", "left dB", "right dB", "Hz", "echo", "ms");
    for (clip, &(x, y, wall)) in clips.iter().flatten().flat_map(|c| places.iter().map(move |p| (c, p))) {
        let h = ears.hears(x, y, 5000.0, wall).unwrap();
        let t0 = std::time::Instant::now();
        let s = engine::as_heard(clip, &h);
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        let (l, r) = h.ears();
        let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let db = |v: f32| 20.0 * (v * rms).max(1e-6).log10();
        println!("{x:>7.0} {y:>7.0} {wall:>5}  {:>7.1} {:>7.1}  {:>6.0} {:>6.3}  {ms:>6.1}", db(l), db(r), h.cutoff, h.echo);
        // (quieter than in the game, so that the nearest fits; the round, all at one distance, louder)
        let (n, ll, lr) = engine::lags(s.len(), &h);
        let at = |i: usize, lag: usize| i.checked_sub(lag).and_then(|i| s.get(i)).copied().unwrap_or(0.0);
        let loud = if round { 1.4 } else { 0.7 };
        out.extend((0..n).map(|i| (at(i, ll) * l * loud, at(i, lr) * r * loud)));
        out.extend(std::iter::repeat((0.0, 0.0)).take(engine::RATE as usize / 3));
    }
    std::fs::write(file, engine::wav(out.len(), |i| out[i])).unwrap();
}

/// For `--sound-music`: whether what he should hear is heard over the hunter killers' music. For each of a set of sounds, as loud as the
/// game would play it, how far its loudest moment stands above the music's usual level, in the octave where it does so most. (Some 3 dB
/// below it is still made out; 6 above it is plain.)
#[cfg(not(target_arch = "wasm32"))]
pub fn music_levels() {
    const OCTAVES: [f32; 7] = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
    /// The level in each octave, over pieces of 0.3 s: the usual one, and the highest.
    fn levels(s: &[f32], gain: f32) -> [(f32, f32); 7] {
        OCTAVES.map(|hz| {
            // (a band-pass filter an octave wide)
            let w = std::f32::consts::TAU * hz / engine::RATE as f32;
            let alpha = w.sin() / (2.0 * std::f32::consts::SQRT_2);
            let (b, a1, a2) = (alpha / (1.0 + alpha), -2.0 * w.cos() / (1.0 + alpha), (1.0 - alpha) / (1.0 + alpha));
            let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let out: Vec<f32> = s.iter().map(|&x| { let y = b * (x - x2) - a1 * y1 - a2 * y2; (x2, x1, y2, y1) = (x1, x, y1, y); y * gain }).collect();
            let mut v: Vec<f32> = out.chunks((engine::RATE as f32 * 0.3) as usize).map(|c| 10.0 * (c.iter().map(|q| q * q).sum::<f32>() / c.len() as f32).max(1e-12).log10()).collect();
            v.sort_by(f32::total_cmp);
            (v[v.len() / 2], v[v.len() - 1])
        })
    }
    let sound = |name: &str, h: &Heard, gain: f32| {
        let file = FILES.iter().find(|f| f.0 == name).or_else(|| FILES.iter().find(|f| without_take(f.0) == name)).copied().unwrap_or_else(|| panic!("no {name}"));
        let clip = engine::decode_all(&[file]).remove(0).unwrap();
        levels(&engine::as_heard(&clip, h), h.gain * gain)
    };
    let music = [("music_hunter_fight_loop", crate::killer_music::FIGHT_GAIN), ("music_hunter_seen_loop", 1.0), ("music_hunter_theme", crate::killer_music::FIGHT_GAIN)].map(|(m, q)| sound(m, &Heard::PLAIN, HUNT_MUSIC * q));
    let ears = Listener::on_foot(0.0, 0.0);
    let far = |d: f32, reach: f32| ears.hears(d, 0.0, reach, false).unwrap();
    let mut rows: Vec<(String, [(f32, f32); 7])> = Vec::new();
    for (a, v) in [("insects", 0.4), ("crickets", 0.4), ("birds", 0.4), ("wind", 0.25), ("rain", 0.5), ("surf", 0.6)] {
        rows.push((format!("ambience: {a}"), sound(&format!("amb_{a}_loop"), &Heard::PLAIN, v * 0.55)));
    }
    for (name, reach, gain, places) in [
        ("step_raptor_run", STEP_REACH[1], 0.32, &[100.0, 300.0, 600.0][..]),
        ("step_giant_walk", STEP_REACH[3], 0.6, &[300.0, 1000.0]),
        ("deinonychus_call", voice_reach(DEINO), VOICE_LOUDNESS[DEINO], &[300.0, 1000.0, 2000.0]),
        ("trex_call", voice_reach(TREX), VOICE_LOUDNESS[TREX], &[1000.0, 3000.0]),
        ("door_hit_large", 1500.0, 1.0, &[300.0]),
        ("scan_room", 1300.0, 1.0, &[300.0, 700.0]),
        ("gun_echo_open", 4000.0, 1.0, &[500.0, 2000.0]),
    ] {
        for &d in places {
            rows.push((format!("{name} at {d:.0}"), sound(name, &far(d, reach), gain)));
        }
    }
    rows.push(("his own steps, on leaves".into(), sound("spy_step_leaves", &Heard::PLAIN, 0.3)));
    rows.push(("his revolver".into(), sound("revolver_fire", &Heard::PLAIN, 0.9)));
    for take in ["radio_hunters_two_1", "radio_hunters_two_2"] {
        rows.push((format!("Mission Control: {take}"), sound(take, &Heard::PLAIN, 0.85)));
    }
    let reach = crate::sim::spy::killer::fight::yell_reach();
    for f in [0.05, 0.25, 0.5, 0.75, 0.99] {
        let (h, v) = roar_heard(&ears, f * reach, 0.0, reach, false).unwrap();
        rows.push((format!("killer_yell at {:.0}", f * reach), sound("killer_yell_1", &h, v)));
    }
    // (over the sounds of the jungle by day as well: what the roar must stand out from when there is no music)
    let jungle: [(f32, f32); 7] = std::array::from_fn(|k| (10.0 * rows[..4].iter().filter(|r| !r.0.contains("crickets")).map(|r| 10f32.powf(r.1[k].0 / 10.0)).sum::<f32>().log10(), 0.0));
    println!("{:36} {:>16} {:>16} {:>16} {:>16}", "", "over the fight", "over 'spotted'", "over the theme", "over the jungle");
    for (name, l) in &rows {
        let over = |m: &[(f32, f32); 7]| (0..7).map(|k| (l[k].1 - m[k].0, OCTAVES[k])).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let q = [over(&music[0]), over(&music[1]), over(&music[2]), over(&jungle)].map(|o| format!("{:+.0} dB at {:.0}", o.0, o.1));
        println!("{name:36} {:>16} {:>16} {:>16} {:>16}", q[0], q[1], q[2], q[3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first victory has either theme, and each one after it the other.
    #[test]
    fn victories_take_turns() {
        assert_eq!((next_victory(None, 0.2), next_victory(None, 0.7)), (0, 1));
        for chance in [0.2, 0.7] {
            assert_eq!((next_victory(Some(b"1"), chance), next_victory(Some(b"2"), chance)), (1, 0));
        }
        let takes: Vec<&str> = FILES.iter().map(|f| f.0).filter(|n| without_take(n) == VICTORY).collect();
        assert_eq!(takes, ["music_victory_1", "music_victory_2"]);
    }

    /// A roar comes from its own side, as loud in both ears from the north and the south (the sign on the screen tells those apart).
    #[test]
    fn a_roar_is_heard_on_its_own_side() {
        let ears = Listener::on_foot(0.0, 0.0);
        let reach = crate::sim::spy::killer::fight::yell_reach();
        let at = |x: f32, y: f32| roar_heard(&ears, x, y, reach, false).unwrap().0.ears();
        for d in [300.0, 1500.0, reach * 0.95] {
            let (east, west, north, south) = (at(d, 0.0), at(-d, 0.0), at(0.0, -d), at(0.0, d));
            println!("{d:.0} away: from the east {east:?}, the west {west:?}, the north {north:?}, the south {south:?}");
            assert!(east.1 > east.0 * 2.0 && west.0 > west.1 * 2.0);
            assert!((north.0 - north.1).abs() < 0.001 && (south.0 - south.1).abs() < 0.001);
        }
        assert!(roar_heard(&ears, reach * 1.1, 0.0, reach, false).is_none());
    }

    #[test]
    fn every_stand_in_is_a_sound_there_is() {
        for (name, by) in STAND_INS {
            assert!(FILES.iter().any(|(n, _)| without_take(n) == by), "{name} is played by {by}, which isn't there");
        }
    }

    #[test]
    fn surf_carries_inland_from_the_side_of_the_sea() {
        for seed in [3, 5, 12] {
            let w = World::new(seed);
            let t = &w.terrain;
            // (due west and due east along the middle, the first land from the edge)
            let y = WORLD_H * 0.5;
            let shore = |way: f32| {
                let mut x = if way > 0.0 { 0.0 } else { WORLD_W - 1.0 };
                while !(0..20).all(|k| t.is_land(x + way * k as f32 * 100.0, y)) {
                    x += way * 25.0;
                }
                x
            };
            for way in [1.0f32, -1.0] {
                let x = shore(way);
                let (near, inland) = (surf_from(t, x + way * 50.0, y), surf_from(t, x + way * 600.0, y));
                assert!(near.loud > 0.8 && inland.loud < near.loud, "island {seed}: {near:?} {inland:?}");
                assert!(near.side * way < 0.0, "island {seed}: {near:?}");
            }
            let (mut land, mut before, mut now) = (0, 0, 0);
            for j in (0..GRID_H).step_by(4) {
                for i in (0..GRID_W).step_by(4) {
                    let (x, y) = ((i as f32 + 0.5) * CELL_SIZE, (j as f32 + 0.5) * CELL_SIZE);
                    if t.is_land(x, y) {
                        let d = surf_from(t, x, y);
                        land += 1;
                        now += (d.loud > 0.03) as i32;
                        before += (0..24).any(|k| matches!(t.biome_at(x + ((k % 6) as f32 - 2.5) * 107.0, y + ((k / 6) as f32 - 1.5) * 90.0), Biome::Coast | Biome::Ocean)) as i32;
                    }
                }
            }
            println!("island {seed}: surf heard on {}% of the land, {}% before", now * 100 / land, before * 100 / land);
            assert!(now < land / 2, "not everywhere, or it tells nothing");
        }
    }

    #[test]
    fn only_a_giant_after_him_looms() {
        let mut w = World::new(3);
        let far = LOOMS + 1.0;
        for (sp, giant) in [(TREX, true), (DEINO, false)] {
            let c = w.creatures.iter_mut().find(|c| c.sp == sp).unwrap();
            c.age = c.def().growth_s() * 1.5;
            c.state = State::Sneaking;
            assert!(!looming(c, Some(9), 200.0), "after somebody else");
            c.target_id = Some(9);
            assert_eq!(looming(c, Some(9), 200.0), giant);
            assert!(!looming(c, Some(9), far));
            c.state = State::Hunting;
            assert!(!looming(c, Some(9), 200.0), "a chase is loud enough");
        }
    }
}
