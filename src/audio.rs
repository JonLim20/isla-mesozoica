// Sound: the person's own generated recordings (assets/sounds, named as in the sound list). Every species has its
// own voices; footfalls are sized by body, pace and ground; blows by the weapon; and looping island ambience (wind,
// insects, crickets, birds, surf, rain, running water, rooms) is mixed from what is in view and the time of day.
//
// build.rs builds in every .mp3 directly in assets/sounds. Those in assets/sounds/unused wait for the feature that
// needs them: move the file up one folder, then play it by name, takes and all, with `Audio::cue("skip_to_day", 1.0)`.

use crate::ruins::Kind;
use crate::sim::*;
use crate::species::*;
use crate::terrain::*;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use std::collections::HashMap;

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
const BODIES: [&str; 4] = ["small", "raptor", "heavy", "giant"];
const GROUNDS: [&str; 5] = ["walk", "run", "water", "paving", "wood"];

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

/// A file's name without its take: "trex_call_2" is a take of "trex_call".
fn without_take(name: &str) -> &str {
    match name.rsplit_once('_') {
        Some((base, n)) if n.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => name,
    }
}

/// An MP3's samples (mixed down to one channel) and rate. The browser decodes them itself.
#[cfg(not(target_arch = "wasm32"))]
fn decode(mp3: &'static [u8]) -> Option<(Vec<f32>, u32)> {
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

/// A 16-bit WAV, which the desktop's mixer can read.
#[cfg(not(target_arch = "wasm32"))]
fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = samples.len() * 2;
    let mut v = Vec::with_capacity(44 + data_len);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data_len as u32).to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_all() -> Vec<Option<Sound>> {
    use rayon::prelude::*;
    let wavs: Vec<Option<Vec<u8>>> = FILES.par_iter().map(|(_, mp3)| decode(mp3).map(|(s, rate)| wav(&s, rate))).collect();
    let mut out = Vec::new();
    for w in wavs {
        out.push(match w {
            Some(w) => load_sound_from_bytes(&w).await.ok(),
            None => None,
        });
    }
    out
}

/// The browser decodes sounds in the background, so hand it all of them at once instead of waiting a frame or more
/// for each. One it can't decode never reports back: give up on the stragglers when none has come in for a while.
#[cfg(target_arch = "wasm32")]
async fn load_all() -> Vec<Option<Sound>> {
    use std::future::Future;
    use std::task::Poll;
    const PATIENCE: f32 = 8.0;
    let mut waiting: Vec<_> = FILES.iter().map(|(_, mp3)| Some(Box::pin(load_sound_from_bytes(mp3)))).collect();
    let mut out: Vec<Option<Sound>> = FILES.iter().map(|_| None).collect();
    let mut last = crate::clock::Instant::now();
    std::future::poll_fn(move |cx| {
        let mut left = 0;
        for (w, o) in waiting.iter_mut().zip(out.iter_mut()) {
            let Some(f) = w else { continue };
            if let Poll::Ready(r) = f.as_mut().poll(cx) {
                *o = r.ok();
                *w = None;
                last = crate::clock::Instant::now();
            } else {
                left += 1;
            }
        }
        if left == 0 || last.elapsed().as_secs_f32() > PATIENCE { Poll::Ready(std::mem::take(&mut out)) } else { Poll::Pending }
    })
    .await
}

pub struct Audio {
    /// Every sound by name, with its takes.
    bank: HashMap<&'static str, Vec<Sound>>,
    /// [species][voice, as in `heard`][take]
    voices: Vec<Vec<Vec<Sound>>>,
    /// [body class][ground][take]
    steps: Vec<Vec<Vec<Sound>>>,
    eat_budget: f32,
    eat_t: HashMap<u32, f32>,
    ambient: Vec<Option<Sound>>,
    amb_vol: [f32; AMB_COUNT],
    amb_set: [f32; AMB_COUNT],
    amb_started: bool,
    pub muted: bool,
    /// Until when each species' voices are busy.
    busy: [[f32; heard::VOICES]; NSP],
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
        let mut bank: HashMap<&'static str, Vec<Sound>> = HashMap::new();
        let mut loaded = 0;
        for ((name, _), s) in FILES.iter().zip(load_all().await) {
            if let Some(s) = s {
                bank.entry(without_take(name)).or_default().push(s);
                loaded += 1;
            }
        }
        let get = |name: String| bank.get(name.as_str()).cloned().unwrap_or_default();
        let voices = SPECIES
            .iter()
            .map(|d| {
                let mut v: Vec<Vec<Sound>> = VOICES.iter().map(|k| get(format!("{}_{}", d.id, k))).collect();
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
        let ambient = AMBIENCE.iter().map(|a| get(format!("amb_{a}_loop")).pop()).collect();
        Audio {
            voices,
            steps,
            bank,
            eat_budget: 2.0,
            eat_t: Default::default(),
            ambient,
            amb_vol: [0.0; AMB_COUNT],
            amb_set: [-1.0; AMB_COUNT],
            amb_started: false,
            muted: false,
            busy: [[0.0; heard::VOICES]; NSP],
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

    fn play(&self, s: &Sound, volume: f32) {
        if self.muted || volume < 0.02 {
            return;
        }
        play_sound(s, PlaySoundParams { looped: false, volume: volume.min(1.2) });
    }

    /// Play a sound by its name in the sound list, without the take number (it picks one).
    pub fn cue(&mut self, name: &str, volume: f32) {
        let r = self.roll();
        if let Some(takes) = self.bank.get(name) {
            self.play(&takes[(r * takes.len() as f32) as usize % takes.len()], volume);
        }
    }

    /// How loud something at screen position (sx, sy) is: full in the middle of the view, fading
    /// towards (and `reach` times past) the edges, quieter when zoomed far out.
    fn loudness(sx: f32, sy: f32, sw: f32, sh: f32, zoom: f32, reach: f32) -> f32 {
        let dx = (sx - sw * 0.5) / (sw * 0.5 * reach);
        let dy = (sy - sh * 0.5) / (sh * 0.5 * reach);
        let d = (dx * dx + dy * dy).sqrt();
        (1.0 - d * 0.75).max(0.0) * (zoom / 0.7).clamp(0.2, 1.0)
    }

    /// Whether the voice was heard.
    fn voice(&mut self, sp: usize, kind: usize, vol: f32) -> bool {
        let n = self.voices[sp][kind].len();
        if n == 0 || self.busy[sp][kind] > self.t {
            return false;
        }
        let pick = (self.roll() * n as f32) as usize % n;
        self.play(&self.voices[sp][kind][pick], vol * VOICE_LOUDNESS[sp]);
        // (calls last 1 to 4 seconds, longer for bigger animals; alarms and cries of pain are short)
        let size = SPECIES[sp].base_radius;
        self.busy[sp][kind] = self.t
            + match kind {
                heard::ALARM | heard::HURT => 0.6,
                heard::DEATH => 0.2,
                _ => (size / 9.0).clamp(1.0, 3.0),
            };
        true
    }

    /// Play this frame's sounds: dinosaur voices for calls, roars, alarms, wounds and deaths, blows and falls, now and
    /// then a voice from an animal in view, eating and drinking, footfalls for animals in view, and the ambience.
    pub fn update(&mut self, world: &mut World, to_screen: impl Fn(f32, f32) -> (f32, f32), sw: f32, sh: f32, zoom: f32, dt: f32, live: bool, to_world: impl Fn(f32, f32) -> (f32, f32)) {
        self.t += dt;
        self.ambience_update(world, sw, sh, zoom, dt, &to_world);
        let mut events = std::mem::take(&mut world.sound_events);
        if !live {
            return;
        }
        // at most three voices and three blows a frame: deaths first, then wounds, then cries for help, then the rest as they came
        events.sort_by_key(|e| match e.0 {
            heard::DEATH => 0,
            heard::HURT => 1,
            heard::DISTRESS | heard::YOUNG_LOST => 2,
            _ => 3,
        });
        let (mut voices, mut blows) = (0, 0);
        for (what, x, y, sp) in events {
            if sp >= NSP {
                continue;
            }
            let (sx, sy) = to_screen(x, y);
            let vol = Self::loudness(sx, sy, sw, sh, zoom, if far_heard(sp) { 2.2 } else { 1.4 });
            match what {
                heard::ARRIVAL => self.cue("event_arrival", 0.6),
                heard::EXTINCT => self.cue("event_extinct", 0.7),
                _ if vol < 0.05 => {}
                _ if what < heard::VOICES => {
                    let vol = vol * if matches!(what, heard::CALL | heard::DEATH | heard::DISTRESS) { 1.0 } else { 0.8 };
                    if voices < 3 && self.voice(sp, what, vol) {
                        voices += 1;
                    }
                }
                _ if blows < 3 => {
                    blows += 1;
                    let big = SPECIES[sp].base_radius >= 12.5;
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
                    self.cue(name, vol * if big { 0.8 } else { 0.5 });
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
                .filter(|c| !matches!(c.state, State::Sleeping | State::Sneaking | State::Stalking | State::LyingInWait | State::Ambushing | State::TrackingBlood) && {
                    let (sx, sy) = to_screen(c.x, c.y);
                    sx > 0.0 && sy > 0.0 && sx < sw && sy < sh
                })
                .collect();
            if !visible.is_empty() && zoom > 0.2 {
                let c = visible[(self.roll() * visible.len() as f32) as usize % visible.len()];
                let (sx, sy) = to_screen(c.x, c.y);
                let kind = if c.growth() < 0.6 {
                    heard::YOUNG
                } else if c.def().diet == Diet::Carn && !(c.sp == TREX && self.roll() > 0.7) {
                    heard::THREAT
                } else {
                    heard::CALL
                };
                let vol = Self::loudness(sx, sy, sw, sh, zoom, 1.4) * 0.6;
                self.voice(c.sp, kind, vol);
            }
        }

        // eating and drinking: tearing at kills, munching in meadows and trees, gulps when fishing, eggs cracking and
        // lapping at the water's edge; about 6 a second in all, loudest first
        if zoom >= 0.35 {
            self.eat_budget = (self.eat_budget + dt * 6.0).min(3.0);
            let mut eaters: Vec<(f32, &'static str)> = Vec::new();
            for c in &world.creatures {
                let big = weight_class(c.radius()) >= 2;
                // (what it sounds like, how loud, and the time from one to the next)
                let (name, loud, gap) = match c.state {
                    State::Feeding => (if big { "eat_meat_large" } else { "eat_meat_small" }, 0.75, 0.7),
                    State::RaidingNest if c.speed_now < 3.0 => ("eat_egg", 0.75, 1.2),
                    State::Grazing => (if big { "eat_plants_large" } else { "eat_plants_small" }, 0.4, if big { 0.9 } else { 0.6 }),
                    State::Fishing if c.speed_now < 3.0 => ("eat_fish", 0.6, 0.9),
                    State::Drinking if c.speed_now < 3.0 => (if big { "drink_large" } else { "drink_small" }, 0.5, if big { 2.4 } else { 1.6 }),
                    _ => continue,
                };
                let (sx, sy) = to_screen(c.x, c.y);
                if sx < -40.0 || sy < -40.0 || sx > sw + 40.0 || sy > sh + 40.0 {
                    continue;
                }
                let due = self.eat_t.entry(c.id).or_insert(self.t + (c.id % 7) as f32 * 0.07);
                if self.t < *due {
                    continue;
                }
                *due = self.t + gap + (c.id % 5) as f32 * 0.04;
                let body = 0.35 + c.radius() / 40.0;
                let vol = Self::loudness(sx, sy, sw, sh, zoom, 1.0) * body * loud;
                if vol > 0.04 {
                    eaters.push((vol, name));
                }
            }
            if self.eat_t.len() > 4000 {
                self.eat_t.clear();
            }
            eaters.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let n = (self.eat_budget.floor() as usize).min(eaters.len());
            self.eat_budget -= n as f32;
            for (vol, name) in eaters.into_iter().take(n) {
                self.cue(name, vol);
            }
        }

        // footfalls: one per step, heavier and louder for big bodies, quicker and harder when running
        if zoom < 0.3 {
            return;
        }
        let mut cands: Vec<(f32, usize, usize)> = Vec::new();
        for c in &world.creatures {
            if c.speed_now < 3.0 {
                continue;
            }
            let (sx, sy) = to_screen(c.x, c.y);
            if sx < -80.0 || sy < -80.0 || sx > sw + 80.0 || sy > sh + 80.0 {
                continue;
            }
            // one footfall each time a foot comes down (twice per stride)
            let idx = (c.walk_phase / std::f32::consts::FRAC_PI_2) as i64;
            let prev = self.step_idx.insert(c.id, idx);
            if prev.map_or(true, |p| p == idx) {
                continue;
            }
            let w = weight_class(c.radius());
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
            let reach = [0.9, 1.1, 1.5, 2.2][w];
            let base = [0.25, 0.32, 0.42, 0.6][w];
            let vol = Self::loudness(sx, sy, sw, sh, zoom, reach) * base * (0.45 + 0.75 * pace);
            if vol > 0.03 {
                cands.push((vol, w, ground));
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
        for (vol, w, ground) in cands.into_iter().take(n) {
            let n = self.steps[w][ground].len();
            if n > 0 {
                let pick = (self.roll() * n as f32) as usize % n;
                self.play(&self.steps[w][ground][pick], vol);
            }
        }
    }

    /// Mix the ambience from the land in view: wind on hills and open ground (stronger zoomed out and
    /// in the dry season) and a harder wind on the peaks, cicadas and birds by day in the jungle and on the plains,
    /// crickets at night and a hush in its darkest hours, surf on the coast, running water near rivers and lakes, rain in
    /// the monsoon. With the view close in on a room, the room's own sound, and rain on its roof.
    fn ambience_update(&mut self, world: &World, sw: f32, sh: f32, zoom: f32, dt: f32, to_world: &impl Fn(f32, f32) -> (f32, f32)) {
        if !self.amb_started {
            for s in self.ambient.iter().flatten() {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
            }
            self.amb_started = true;
        }
        let t = &world.terrain;
        let (mut jungle, mut plains, mut hills, mut coast, mut water, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for j in 0..4 {
            for i in 0..6 {
                let (x, y) = to_world(sw * (i as f32 + 0.5) / 6.0, sh * (j as f32 + 0.5) / 4.0);
                n += 1.0;
                if matches!(t.water_at(x, y), Water::River | Water::Lake) {
                    water += 1.0;
                    continue;
                }
                match t.biome_at(x, y) {
                    Biome::Jungle => jungle += 1.0,
                    Biome::Plains => plains += 1.0,
                    Biome::Highlands => hills += 1.0,
                    Biome::Coast | Biome::Ocean => coast += 1.0,
                    Biome::River => water += 1.0,
                }
            }
        }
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
                self.cue("buoy_bell", 0.3 * heard);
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
        let master = if self.muted { 0.0 } else { 0.55 };
        let k = (dt * 1.2).min(1.0);
        for i in 0..AMB_COUNT {
            self.amb_vol[i] += (target[i] * master - self.amb_vol[i]) * k;
            if (self.amb_vol[i] - self.amb_set[i]).abs() > 0.004 {
                if let Some(s) = &self.ambient[i] {
                    set_sound_volume(s, self.amb_vol[i]);
                }
                self.amb_set[i] = self.amb_vol[i];
            }
        }
    }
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
    let rest = "river_lunge shove fall_small fall_large egg_hatch eat_meat_small eat_meat_large eat_plants_small eat_plants_large eat_fish eat_egg drink_small drink_large event_arrival event_extinct ui_select ui_pause ui_resume ui_save skip_to_day skip_to_night story_nudge story_danger story_birth story_dawn story_crossing story_life_end buoy_bell";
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
    let idle = FILES.iter().map(|(n, _)| *n).filter(|n| !wanted.iter().any(|w| w == without_take(n))).collect();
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
