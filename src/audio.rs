// Sound: the person's dinosaur recordings, re-pitched per species (small animals higher, giants deeper);
// footfalls and stomps made here, sized by body and quickened by pace; and looping island ambience
// (wind, insects, crickets, birds, surf, rain, running water) mixed from the biomes in view and the
// time of day. Everything is generated at 44.1 kHz (the mixer's own rate).

use crate::sim::*;
use crate::species::{BRACH, NSP, TREX};
use crate::terrain::*;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};

const RATE: u32 = 44100;

struct Pcm {
    rate: u32,
    samples: Vec<i16>,
}

/// Read a PCM WAV (16-bit; stereo is mixed down).
fn parse_wav(b: &[u8]) -> Option<Pcm> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12;
    let (mut rate, mut ch, mut bits) = (44100u32, 1u16, 16u16);
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let size = u32::from_le_bytes([b[pos + 4], b[pos + 5], b[pos + 6], b[pos + 7]]) as usize;
        let body = pos + 8;
        if id == b"fmt " && body + 16 <= b.len() {
            ch = u16::from_le_bytes([b[body + 2], b[body + 3]]);
            rate = u32::from_le_bytes([b[body + 4], b[body + 5], b[body + 6], b[body + 7]]);
            bits = u16::from_le_bytes([b[body + 14], b[body + 15]]);
        } else if id == b"data" {
            if bits != 16 {
                return None;
            }
            let end = (body + size).min(b.len());
            let raw: Vec<i16> = b[body..end].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            let samples = if ch == 2 { raw.chunks_exact(2).map(|p| ((p[0] as i32 + p[1] as i32) / 2) as i16).collect() } else { raw };
            return Some(Pcm { rate, samples });
        }
        pos = body + size + (size & 1);
    }
    None
}

fn write_wav(samples: &[i16], rate: u32) -> Vec<u8> {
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
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}

/// Float samples (about -1..1) to a 16-bit WAV at 44.1 kHz, gently limited so nothing clips harshly.
fn wav_from(f: &[f32]) -> Vec<u8> {
    let s: Vec<i16> = f.iter().map(|&x| (x.tanh() * 30000.0) as i16).collect();
    write_wav(&s, RATE)
}

/// Re-pitch by resampling to 44.1 kHz: factor > 1 is higher and shorter, < 1 deeper and longer.
fn repitch(p: &Pcm, factor: f32, gain: f32) -> Vec<u8> {
    let step = factor * p.rate as f32 / RATE as f32;
    let n = ((p.samples.len() as f32) / step) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 * step;
        let i0 = t as usize;
        let f = t - i0 as f32;
        let a = p.samples.get(i0).copied().unwrap_or(0) as f32;
        let b = p.samples.get(i0 + 1).copied().unwrap_or(0) as f32;
        out.push(((a + (b - a) * f) * gain).clamp(-32767.0, 32767.0) as i16);
    }
    // short fade out so clipped tails don't click
    let fade = (out.len() / 20).max(1);
    let len = out.len();
    for k in 0..fade.min(len) {
        let idx = len - 1 - k;
        out[idx] = (out[idx] as f32 * k as f32 / fade as f32) as i16;
    }
    write_wav(&out, RATE)
}

/// A small deterministic noise source.
struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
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

/// A generated footfall. Giants get a long sub-bass stomp with a ground rumble (its harmonics carry
/// on small speakers), heavy animals a deep thud, raptors a thud with claw scrape, small runners a light
/// patter. `run` makes it shorter, punchier and brighter; `wet` adds a splash.
fn footstep(weight: usize, run: bool, wet: bool, seed: u32) -> Vec<u8> {
    let (len, hz, decay, noise_amt, lp_k): (f32, f32, f32, f32, f32) = match weight {
        3 => (0.75, 38.0, 5.5, 0.35, 0.015),
        2 => (0.38, 62.0, 10.0, 0.4, 0.03),
        1 => (0.16, 120.0, 26.0, 0.55, 0.18),
        _ => (0.07, 300.0, 60.0, 0.75, 0.35),
    };
    let (len, decay, bright) = if run { (len * 0.7, decay * 1.35, 1.6) } else { (len, decay, 1.0) };
    let n = (len * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Noise(seed.wrapping_mul(2654435761) | 1);
    let (mut lp, mut lp2, mut phase) = (0.0f32, 0.0f32, 0.0f32);
    let seed_det = 1.0 + (seed % 7) as f32 * 0.03; // small variety between takes
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let white = rng.next();
        lp += (white - lp) * (lp_k * bright).min(0.9);
        lp2 += (white - lp2) * 0.5;
        let f = hz * seed_det * (1.0 - 0.4 * (t / len));
        phase += f / RATE as f32 * std::f32::consts::TAU;
        let attack = (t / if weight >= 2 { 0.006 } else { 0.002 }).min(1.0);
        let env = attack * (-t * decay).exp();
        // fundamental, 2nd and 3rd harmonics (audible "weight" on laptop speakers), and noise
        let body = phase.sin() + 0.5 * (2.0 * phase).sin() + 0.25 * (3.0 * phase).sin();
        let mut s = body * (1.0 - noise_amt) + lp * noise_amt * 6.0;
        if weight == 3 {
            // a lingering ground rumble after the impact
            s += lp * 4.0 * (-t * 2.5).exp() * 0.5;
        }
        if weight == 1 {
            // claws scraping
            s += lp2 * 0.25 * (-t * 40.0).exp();
        }
        if wet {
            s = s * 0.6 + lp2 * 0.9 * (-t * 9.0).exp();
        }
        let gain = match weight {
            3 => 1.6,
            2 => 1.2,
            1 => 0.9,
            _ => 0.7,
        } * if run { 1.2 } else { 1.0 };
        out.push(s * env * gain);
    }
    wav_from(&out)
}

/// An eating sound. kind 0: meat - wet tearing and bone crunches; 1: plants - soft rhythmic chewing
/// and leaf rustle; 2: fish - a snap of the jaws and a gulp.
fn eating(kind: usize, seed: u32) -> Vec<u8> {
    let len = [0.42f32, 0.5, 0.3][kind];
    let n = (len * RATE as f32) as usize;
    let mut rng = Noise(seed.wrapping_mul(747796405) | 1);
    let (mut lo, mut mid, mut phase) = (0.0f32, 0.0f32, 0.0f32);
    let mut out = Vec::with_capacity(n);
    // bite times within the sound
    let bites: &[f32] = match kind {
        0 => &[0.0, 0.11, 0.24],
        1 => &[0.0, 0.17, 0.34],
        _ => &[0.0, 0.12],
    };
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let w = rng.next();
        lo += (w - lo) * 0.04;
        mid += (w - mid) * 0.35;
        let band = mid - lo; // a crude band-pass: the crunchy middle of the noise
        let mut s = 0.0;
        for (k, &b) in bites.iter().enumerate() {
            let d = t - b - (seed % 5) as f32 * 0.004 * k as f32;
            if d < 0.0 {
                continue;
            }
            s += match kind {
                // a sharp crunch on a low, wet thud
                0 => band * 1.6 * (-d * 45.0).exp() + (std::f32::consts::TAU * 95.0 * d).sin() * 0.5 * (-d * 30.0).exp() + lo * 3.0 * (-d * 12.0).exp(),
                // a soft chew and the rustle of leaves
                1 => band * 0.7 * (-d * 22.0).exp() + mid * 0.15 * (-d * 8.0).exp(),
                // the jaws snap, then a gulp that drops in pitch
                _ => {
                    if k == 0 {
                        band * 1.4 * (-d * 70.0).exp()
                    } else {
                        phase += (220.0 - 300.0 * d).max(80.0) / RATE as f32 * std::f32::consts::TAU;
                        phase.sin() * 0.6 * (-d * 18.0).exp() + mid * 0.3 * (-d * 25.0).exp()
                    }
                }
            };
        }
        let attack = (t / 0.003).min(1.0);
        out.push(s * attack * 0.9);
    }
    wav_from(&out)
}

// ---------------------------------------------------------------- ambience

const AMB_LEN: f32 = 8.0;
const AMB_WIND: usize = 0;
const AMB_INSECTS: usize = 1;
const AMB_CRICKETS: usize = 2;
const AMB_BIRDS: usize = 3;
const AMB_SURF: usize = 4;
const AMB_RAIN: usize = 5;
const AMB_STREAM: usize = 6;
const AMB_COUNT: usize = 7;

/// Make one seamless 8-second loop: render a little extra and cross-fade the end into the start.
fn ambience(kind: usize) -> Vec<u8> {
    let n = (AMB_LEN * RATE as f32) as usize;
    let fade = RATE as usize / 2;
    let total = n + fade;
    let mut s = vec![0.0f32; total];
    let mut rng = Noise(0x9e37_79b9 ^ (kind as u32 * 7919));
    let tau = std::f32::consts::TAU;
    let sr = RATE as f32;
    match kind {
        AMB_WIND => {
            // pink-ish noise through two low-passes, with slow gusts
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (i, v) in s.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let w = rng.next();
                a += (w - a) * 0.02;
                b += (w - b) * 0.08;
                let gust = 0.55 + 0.3 * (tau * t / AMB_LEN).sin().powi(2) + 0.15 * (tau * 3.0 * t / AMB_LEN).sin();
                *v = (a * 3.5 + b * 0.6) * gust;
            }
        }
        AMB_INSECTS => {
            // two cicadas buzzing, swelling and fading on their own cycles
            for (i, v) in s.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let am1 = (tau * 92.0 * t).sin().abs().powi(4);
                let am2 = (tau * 113.0 * t).sin().abs().powi(4);
                let sw1 = 0.5 + 0.5 * (tau * t / AMB_LEN * 2.0).sin();
                let sw2 = 0.5 + 0.5 * (tau * t / AMB_LEN * 3.0 + 1.3).sin();
                let hiss = rng.next() * 0.08;
                *v = ((tau * 4200.0 * t).sin() * am1 * sw1 * 0.5 + (tau * 5300.0 * t).sin() * am2 * sw2 * 0.4 + hiss * (am1 + am2) * 0.3) * 0.45;
            }
        }
        AMB_CRICKETS => {
            // crickets: groups of three chirps, two singers on different rhythms
            for (i, v) in s.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let mut x = 0.0;
                for (freq, period, offset, amp) in [(4600.0f32, 0.8f32, 0.0f32, 0.5f32), (4100.0, 1.0, 0.33, 0.35), (3800.0, 2.0, 1.1, 0.25)] {
                    let p = (t + offset) % period;
                    for k in 0..3 {
                        let start = k as f32 * 0.055;
                        let d = p - start;
                        if (0.0..0.03).contains(&d) {
                            let env = (d / 0.03 * std::f32::consts::PI).sin();
                            x += (tau * freq * t).sin() * env * amp;
                        }
                    }
                }
                *v = x * 0.5;
            }
        }
        AMB_BIRDS => {
            // a few rising and falling whistles and a trill, scattered through the loop
            let mut events: Vec<(f32, f32, f32, f32, bool)> = Vec::new();
            for k in 0..9 {
                let at = (k as f32 + 0.3 + 0.4 * (rng.next() * 0.5 + 0.5)) * (AMB_LEN - 0.6) / 9.0;
                let f0 = 2200.0 + 1600.0 * (rng.next() * 0.5 + 0.5);
                let f1 = f0 * (0.7 + 0.7 * (rng.next() * 0.5 + 0.5));
                let dur = 0.08 + 0.12 * (rng.next() * 0.5 + 0.5);
                events.push((at, f0, f1, dur, k % 3 == 0));
            }
            let mut phase = 0.0f32;
            for (i, v) in s.iter_mut().enumerate() {
                let t = (i as f32 / sr) % AMB_LEN;
                let mut x = 0.0;
                for &(at, f0, f1, dur, trill) in &events {
                    let d = t - at;
                    let dur = if trill { dur * 3.0 } else { dur };
                    if (0.0..dur).contains(&d) {
                        let k = d / dur;
                        let mut f = f0 + (f1 - f0) * k;
                        if trill {
                            f += 500.0 * (tau * 28.0 * d).sin();
                        }
                        phase += f / sr * tau;
                        x += phase.sin() * (k * std::f32::consts::PI).sin() * 0.5;
                    }
                }
                *v = x;
            }
        }
        AMB_SURF => {
            // waves: low rumbling noise that swells and breaks twice per loop
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (i, v) in s.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let w = rng.next();
                a += (w - a) * 0.025;
                b += (w - b) * 0.2;
                let ph = (t / (AMB_LEN / 2.0)).fract();
                let swell = if ph < 0.6 { (ph / 0.6).powi(2) } else { (-(ph - 0.6) * 6.0).exp() };
                *v = a * 3.0 * (0.25 + 0.75 * swell) + b * 0.35 * swell;
            }
        }
        AMB_RAIN => {
            // steady hiss with patters of drops
            let (mut a, mut lo) = (0.0f32, 0.0f32);
            for v in s.iter_mut() {
                let w = rng.next();
                a += (w - a) * 0.4;
                lo += (w - lo) * 0.01;
                let drop = if rng.next() > 0.9993 { 0.6 } else { 0.0 };
                *v = (a - lo) * 0.45 + drop;
            }
        }
        _ => {
            // running water: babbling noise with quick wobbles
            let mut a = 0.0f32;
            for (i, v) in s.iter_mut().enumerate() {
                let t = i as f32 / sr;
                let w = rng.next();
                a += (w - a) * 0.15;
                let wob = 0.6 + 0.2 * (tau * 7.0 * t).sin() + 0.15 * (tau * 11.0 * t + 1.0).sin() + 0.1 * (tau * 17.0 * t + 2.0).sin();
                *v = a * 1.6 * wob;
            }
        }
    }
    let mut out: Vec<f32> = s[..n].to_vec();
    for i in 0..fade {
        let k = i as f32 / fade as f32;
        out[i] = s[i] * k + s[n + i] * (1.0 - k);
    }
    wav_from(&out)
}

macro_rules! wav {
    ($n:literal) => {
        include_bytes!(concat!("../assets/sounds/", $n, ".wav")).as_slice()
    };
}

const FILES: usize = 16;
fn recordings() -> [&'static [u8]; FILES] {
    [
        wav!("Dinosaur_Bellow"),
        wav!("Dinosaur_Bellow2"),
        wav!("Dinosaur_Growl"),
        wav!("Dinosaur_Growl2"),
        wav!("Dinosaur_Growl3"),
        wav!("Dinosaur_Growl4"),
        wav!("Dinosaur_Grunt"),
        wav!("Dinosaur_MultipleGrowl"),
        wav!("Dinosaur_PantingGrowl"),
        wav!("Dinosaur_SoftGrowl"),
        wav!("Dinosaur_SoftGrowl2"),
        wav!("Dinosaur_SoftGrowl3"),
        wav!("Dinosaur_SoftGrowl4"),
        wav!("Dinosaur_SoftGrowl5"),
        wav!("Dinosaur_SoftGrowl6"),
        wav!("Dinosaur_SoftGrowl7"),
    ]
}

const BELLOW: usize = 0;
const BELLOW2: usize = 1;
const GROWL: usize = 2;
const GROWL2: usize = 3;
const GROWL3: usize = 4;
const GROWL4: usize = 5;
const GRUNT: usize = 6;
const MULTI: usize = 7;
const PANT: usize = 8;
const SOFT: [usize; 7] = [9, 10, 11, 12, 13, 14, 15];

/// Per species: (pitch, loudness, [calls/roars], [alarms], [growls]).
const PLAN: [(f32, f32, &[usize], &[usize], &[usize]); NSP] = [
    (1.8, 0.55, &[SOFT[6], SOFT[3]], &[GRUNT], &[SOFT[0]]),                // Dryosaurus: high chirps
    (1.15, 0.8, &[SOFT[2], SOFT[4], SOFT[1]], &[GRUNT], &[SOFT[1]]),      // Parasaurolophus: honks
    (0.85, 0.7, &[SOFT[5]], &[GRUNT], &[GROWL2]),                           // Ankylosaurus: grunts
    (0.55, 1.0, &[SOFT[0], SOFT[1]], &[GRUNT], &[SOFT[5]]),                // Brachiosaurus: deep moans
    (2.0, 0.55, &[SOFT[3], SOFT[6]], &[GRUNT], &[GROWL4]),                 // Oviraptor: squawks
    (1.45, 0.75, &[GROWL3, GROWL4], &[GRUNT], &[PANT, GROWL3]),            // Deinonychus: rasping
    (0.95, 0.85, &[GROWL, GROWL2], &[GRUNT], &[GROWL]),                    // Baryonyx
    (0.72, 1.0, &[BELLOW, BELLOW2, MULTI], &[GRUNT], &[GROWL, MULTI]),     // T. rex: roars
    (1.15, 0.85, &[GROWL, GROWL3], &[GRUNT], &[PANT, GROWL2]),            // Utahraptor: deep rasping growls
    (2.3, 0.4, &[SOFT[6], SOFT[2]], &[GRUNT], &[SOFT[4]]),                // Troodon: soft high chirps
    (1.85, 0.6, &[GROWL4, SOFT[3]], &[GRUNT], &[PANT, GROWL4]),           // Velociraptor: quick high rasps and chitters
    (1.6, 0.45, &[SOFT[4], SOFT[6]], &[GRUNT], &[SOFT[0]]),               // Psittacosaurus: chirruping squeaks
    (0.7, 0.9, &[SOFT[5], SOFT[0]], &[GRUNT], &[GROWL2]),                  // Triceratops: deep snorting bellows
    (1.35, 0.55, &[SOFT[5], SOFT[2]], &[GRUNT], &[GROWL4]),               // Protoceratops: hoarse barks
    (2.1, 0.5, &[SOFT[3], SOFT[6]], &[GRUNT], &[SOFT[4]]),                // Struthiomimus: high booming chirrups
    (0.5, 0.9, &[GROWL, MULTI], &[GRUNT], &[GROWL, GROWL2]),               // Deinosuchus: low hisses and rumbles
    (0.75, 0.8, &[SOFT[5], SOFT[1]], &[GRUNT], &[GROWL2]),                 // Stegosaurus: low grunting moans
    (1.4, 0.6, &[SOFT[2], SOFT[5]], &[GRUNT], &[GROWL4]),                  // Pachycephalosaurus: hooting calls
    (0.95, 0.9, &[BELLOW2, GROWL3], &[GRUNT], &[GROWL, GROWL3]),            // Carnotaurus: harsh barking roars
];

pub struct Audio {
    /// [species][kind] where kind 0 = call/roar, 1 = alarm/grunt, 2 = growl (temper, biting)
    voices: Vec<Vec<Vec<Sound>>>,
    /// [weight class * 4 + run * 2 + wet][take]
    steps: Vec<Vec<Sound>>,
    /// [meat, plants, fish][take]
    eats: Vec<Vec<Sound>>,
    eat_budget: f32,
    eat_t: std::collections::HashMap<u32, f32>,
    ambient: Vec<Sound>,
    amb_vol: [f32; AMB_COUNT],
    amb_set: [f32; AMB_COUNT],
    amb_started: bool,
    pub muted: bool,
    cooldown: [f32; NSP],
    chatter_t: f32,
    step_budget: f32,
    step_idx: std::collections::HashMap<u32, i64>,
    rng: Noise,
    t: f32,
    /// How many sounds loaded (for the log).
    pub loaded: usize,
}

impl Audio {
    pub async fn load() -> Audio {
        let pcm: Vec<Option<Pcm>> = recordings().iter().map(|b| parse_wav(b)).collect();
        let mut loaded = 0;
        let mut voices = Vec::new();
        for (pitch, _, calls, alarms, growls) in PLAN.iter() {
            let mut kinds = Vec::new();
            for (k, list) in [calls, alarms, growls].iter().enumerate() {
                let mut v = Vec::new();
                for &f in list.iter() {
                    if let Some(Some(p)) = pcm.get(f) {
                        let pf = if k == 1 { pitch * 1.25 } else { *pitch };
                        if let Ok(s) = load_sound_from_bytes(&repitch(p, pf, 1.0)).await {
                            v.push(s);
                            loaded += 1;
                        }
                    }
                }
                kinds.push(v);
            }
            voices.push(kinds);
        }
        let mut steps = Vec::new();
        for w in 0..4usize {
            for run in [false, true] {
                for wet in [false, true] {
                    let mut v = Vec::new();
                    for take in 0..3u32 {
                        let seed = take + w as u32 * 11 + run as u32 * 37 + wet as u32 * 71;
                        if let Ok(s) = load_sound_from_bytes(&footstep(w, run, wet, seed)).await {
                            v.push(s);
                            loaded += 1;
                        }
                    }
                    steps.push(v);
                }
            }
        }
        let mut eats = Vec::new();
        for kind in 0..3usize {
            let mut v = Vec::new();
            for take in 0..3u32 {
                if let Ok(s) = load_sound_from_bytes(&eating(kind, take * 13 + kind as u32 * 101 + 7)).await {
                    v.push(s);
                    loaded += 1;
                }
            }
            eats.push(v);
        }
        let mut ambient = Vec::new();
        for k in 0..AMB_COUNT {
            if let Ok(s) = load_sound_from_bytes(&ambience(k)).await {
                ambient.push(s);
                loaded += 1;
            }
        }
        Audio {
            voices,
            steps,
            eats,
            eat_budget: 2.0,
            eat_t: Default::default(),
            ambient,
            amb_vol: [0.0; AMB_COUNT],
            amb_set: [-1.0; AMB_COUNT],
            amb_started: false,
            muted: false,
            cooldown: [0.0; NSP],
            chatter_t: 2.0,
            step_budget: 4.0,
            step_idx: Default::default(),
            rng: Noise(0x2545_f491),
            t: 0.0,
            loaded,
        }
    }

    fn play(&self, s: &Sound, volume: f32) {
        if self.muted || volume < 0.02 {
            return;
        }
        play_sound(s, PlaySoundParams { looped: false, volume: volume.min(1.2) });
    }

    /// How loud something at screen position (sx, sy) is: full in the middle of the view, fading
    /// towards (and `reach` times past) the edges, quieter when zoomed far out.
    fn loudness(sx: f32, sy: f32, sw: f32, sh: f32, zoom: f32, reach: f32) -> f32 {
        let dx = (sx - sw * 0.5) / (sw * 0.5 * reach);
        let dy = (sy - sh * 0.5) / (sh * 0.5 * reach);
        let d = (dx * dx + dy * dy).sqrt();
        (1.0 - d * 0.75).max(0.0) * (zoom / 0.7).clamp(0.2, 1.0)
    }

    fn voice(&mut self, sp: usize, kind: usize, vol: f32) {
        if sp >= NSP || self.cooldown[sp] > 0.0 {
            return;
        }
        let list = &self.voices[sp][kind.min(2)];
        if list.is_empty() {
            return;
        }
        let pick = (self.rng.next().abs() * list.len() as f32) as usize % list.len();
        let s = list[pick].clone();
        self.play(&s, vol * PLAN[sp].1);
        self.cooldown[sp] = if sp == TREX || sp == BRACH { 1.2 } else { 0.5 };
    }

    /// Play this frame's sounds: dinosaur voices for calls, roars, alarms and bites, now and then a
    /// voice from an animal in view, footfalls for animals walking in view, and the ambience.
    pub fn update(&mut self, world: &mut World, to_screen: impl Fn(f32, f32) -> (f32, f32), sw: f32, sh: f32, zoom: f32, dt: f32, live: bool, to_world: impl Fn(f32, f32) -> (f32, f32)) {
        self.t += dt;
        for c in self.cooldown.iter_mut() {
            *c = (*c - dt).max(0.0);
        }
        self.ambience_update(world, sw, sh, zoom, dt, &to_world);
        let events = std::mem::take(&mut world.sound_events);
        if !live {
            return;
        }
        let mut played = 0;
        for (kind, x, y, sp) in events {
            if played >= 3 || sp >= NSP {
                continue;
            }
            let (sx, sy) = to_screen(x, y);
            let reach = if sp == TREX || sp == BRACH { 2.2 } else { 1.4 };
            let vol = Self::loudness(sx, sy, sw, sh, zoom, reach) * if kind == 0 { 1.0 } else { 0.8 };
            if vol < 0.05 || self.cooldown[sp] > 0.0 {
                continue;
            }
            self.voice(sp, kind, vol);
            played += 1;
        }

        // the island's chatter: every few seconds an animal in view calls, grunts or growls
        self.chatter_t -= dt;
        if self.chatter_t <= 0.0 {
            self.chatter_t = 1.8 + 2.5 * (self.rng.next() * 0.5 + 0.5);
            let visible: Vec<&Creature> = world
                .creatures
                .iter()
                .filter(|c| c.state != State::Sleeping && {
                    let (sx, sy) = to_screen(c.x, c.y);
                    sx > 0.0 && sy > 0.0 && sx < sw && sy < sh
                })
                .collect();
            if !visible.is_empty() && zoom > 0.2 {
                let c = visible[(self.rng.next().abs() * visible.len() as f32) as usize % visible.len()];
                let (sx, sy) = to_screen(c.x, c.y);
                let carn = c.def().diet == crate::species::Diet::Carn;
                let kind = if carn && !(c.sp == TREX && self.rng.next() > 0.4) { 2 } else { 0 };
                let vol = Self::loudness(sx, sy, sw, sh, zoom, 1.4) * 0.6;
                let sp = c.sp;
                self.voice(sp, kind, vol);
            }
        }

        // eating: crunching at kills, munching in meadows and trees, gulps when fishing; each animal
        // every half second or so, about 6 a second in all, loudest first
        if zoom >= 0.35 {
            self.eat_budget = (self.eat_budget + dt * 6.0).min(3.0);
            let mut eaters: Vec<(f32, usize)> = Vec::new();
            for c in &world.creatures {
                let kind = match c.state {
                    State::Feeding | State::RaidingNest => 0,
                    State::Grazing => 1,
                    State::Fishing if c.speed_now < 3.0 => 2,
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
                *due = self.t + if kind == 1 { 0.55 } else { 0.45 } + (c.id % 5) as f32 * 0.04;
                let body = 0.35 + c.radius() / 40.0;
                let vol = Self::loudness(sx, sy, sw, sh, zoom, 1.0) * body * [0.75, 0.4, 0.6][kind];
                if vol > 0.04 {
                    eaters.push((vol, kind));
                }
            }
            if self.eat_t.len() > 4000 {
                self.eat_t.clear();
            }
            eaters.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let n = (self.eat_budget.floor() as usize).min(eaters.len());
            self.eat_budget -= n as f32;
            for (vol, kind) in eaters.into_iter().take(n) {
                let takes = &self.eats[kind];
                if takes.is_empty() {
                    continue;
                }
                let pick = (self.rng.next().abs() * takes.len() as f32) as usize % takes.len();
                let s = takes[pick].clone();
                self.play(&s, vol);
            }
        }

        // footfalls: one per step, heavier and louder for big bodies, quicker and harder when running
        if zoom < 0.3 {
            return;
        }
        let mut cands: Vec<(f32, usize)> = Vec::new();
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
            let r = c.radius();
            let w = weight_class(r);
            let pace = (c.speed_now / c.def().max_speed).clamp(0.0, 1.2);
            let run = pace > 0.62;
            let wet = c.depth > 0.08;
            let reach = [0.9, 1.1, 1.5, 2.2][w];
            let base = [0.22, 0.32, 0.6, 1.0][w];
            let vol = Self::loudness(sx, sy, sw, sh, zoom, reach) * base * (0.45 + 0.75 * pace);
            if vol > 0.03 {
                cands.push((vol, w * 4 + run as usize * 2 + wet as usize));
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
        for (vol, set) in cands.into_iter().take(n) {
            let takes = &self.steps[set];
            if takes.is_empty() {
                continue;
            }
            let pick = (self.rng.next().abs() * takes.len() as f32) as usize % takes.len();
            let s = takes[pick].clone();
            self.play(&s, vol);
        }
    }

    /// Mix the ambience from the land in view: wind on hills and open ground (stronger zoomed out and
    /// in the dry season), cicadas and birds by day in the jungle and on the plains, crickets at
    /// night, surf on the coast, running water near rivers and lakes, rain in the monsoon.
    fn ambience_update(&mut self, world: &World, sw: f32, sh: f32, zoom: f32, dt: f32, to_world: &impl Fn(f32, f32) -> (f32, f32)) {
        if self.ambient.len() < AMB_COUNT {
            return;
        }
        if !self.amb_started {
            for s in &self.ambient {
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
        let night = if tod > 0.58 && tod < 0.645 {
            (tod - 0.58) / 0.065
        } else if (0.645..0.94).contains(&tod) {
            1.0
        } else if tod >= 0.94 {
            1.0 - (tod - 0.94) / 0.06
        } else {
            0.0
        };
        let day = 1.0 - night;
        let morning = if tod < 0.2 { 1.0 + (0.2 - tod) * 4.0 } else { 1.0 };
        let near = ((zoom - 0.12) / 0.6).clamp(0.0, 1.0);
        let monsoon = world.weather == Weather::Monsoon;
        let dry = world.weather == Weather::Dry;
        let rain_damp = if monsoon { 0.5 } else { 1.0 };
        let mut target = [0.0f32; AMB_COUNT];
        target[AMB_WIND] = (0.14 + 0.55 * hills + 0.22 * plains + 0.2 * coast) * (0.7 + 0.6 * (1.0 - near)) * if dry { 1.3 } else { 1.0 };
        target[AMB_INSECTS] = (0.55 * jungle + 0.3 * plains) * day * near * rain_damp * if dry { 1.2 } else { 1.0 };
        target[AMB_CRICKETS] = (0.5 * jungle + 0.45 * plains + 0.2 * hills) * night * near * rain_damp;
        target[AMB_BIRDS] = (0.5 * jungle + 0.15 * plains + 0.1 * coast) * day * morning * near * rain_damp;
        target[AMB_SURF] = 0.7 * coast * (0.5 + 0.5 * near);
        target[AMB_RAIN] = if monsoon { 0.5 } else { 0.0 };
        target[AMB_STREAM] = 0.55 * water.min(0.6) / 0.6 * near;
        let master = if self.muted { 0.0 } else { 0.55 };
        let k = (dt * 1.2).min(1.0);
        for i in 0..AMB_COUNT {
            self.amb_vol[i] += (target[i] * master - self.amb_vol[i]) * k;
            if (self.amb_vol[i] - self.amb_set[i]).abs() > 0.004 {
                set_sound_volume(&self.ambient[i], self.amb_vol[i]);
                self.amb_set[i] = self.amb_vol[i];
            }
        }
    }
}

/// For the self-test, without touching a sound device: how many of the dinosaur recordings read,
/// how many pitched voices, footfalls and ambience loops come out as valid sound files, and whether
/// the giants' stomps are louder and deeper than small runners' footfalls.
pub fn sound_check() -> (usize, usize, usize, usize, bool, usize) {
    let pcm: Vec<Option<Pcm>> = recordings().iter().map(|b| parse_wav(b)).collect();
    let read = pcm.iter().filter(|p| p.is_some()).count();
    let mut voiced = 0;
    for (pitch, _, calls, alarms, growls) in PLAN.iter() {
        for list in [calls, alarms, growls] {
            for &f in list.iter() {
                if let Some(Some(p)) = pcm.get(f) {
                    let out = repitch(p, *pitch, 1.0);
                    if parse_wav(&out).map_or(false, |q| q.rate == RATE && !q.samples.is_empty()) {
                        voiced += 1;
                    }
                }
            }
        }
    }
    let mut steps = 0;
    for w in 0..4 {
        for run in [false, true] {
            for wet in [false, true] {
                if parse_wav(&footstep(w, run, wet, 1)).map_or(false, |q| !q.samples.is_empty()) {
                    steps += 1;
                }
            }
        }
    }
    let ambient = (0..AMB_COUNT).filter(|&k| parse_wav(&ambience(k)).map_or(false, |q| q.samples.len() > RATE as usize * 7)).count();
    // energy below ~120 Hz (a crude low-pass) of a giant's stomp vs a small runner's step
    let bass = |w: usize| {
        let p = parse_wav(&footstep(w, false, false, 1)).unwrap();
        let mut lp = 0.0f32;
        p.samples.iter().map(|&s| {
            lp += (s as f32 - lp) * 0.017;
            lp * lp
        }).sum::<f32>()
    };
    let eats = (0..3).filter(|&k| parse_wav(&eating(k, 1)).map_or(false, |q| q.samples.iter().any(|&s| s.abs() > 2000))).count();
    (read, voiced, steps, ambient, bass(3) > bass(0) * 20.0, eats)
}
