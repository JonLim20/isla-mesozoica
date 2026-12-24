// Where sounds are heard from: a listener on (or above) the island, the rules that turn a distance into loudness,
// side, muffling and echo, and the engine that plays them. Every sound in the world follows the same rules, so two
// animals of a kind can be told apart by ear, the nearer from the further.
//
// Only what the player hears: nothing here touches the animals.

/// Where the ears are. Today they hang above the middle of the view, higher the further it is zoomed out. A player on
/// foot would have them at their own place, with `LOW` for a height and `walls` true.
#[derive(Clone, Copy)]
pub struct Listener {
    pub x: f32,
    pub y: f32,
    pub height: f32,
    /// Close enough to the ground for walls to muffle.
    pub walls: bool,
}

/// The distance at which a sound has its own loudness.
pub const REF: f32 = 300.0;
/// How fast it fades beyond that: twice as far is 9 dB less. (In the open air it would be 6, a STEEPNESS of 1, which
/// sounded too much alike near and far.) The most it grows close by.
const STEEPNESS: f32 = 1.5;
const LOUDEST: f32 = 1.15;
/// The lowest and highest the ears hang.
pub const LOW: f32 = 160.0;
const HIGH: f32 = 800.0;
/// How high they hang at zoom 1.
const HEIGHT: f32 = 220.0;
/// Below this zoom the view is too high up for walls to matter (as for the sound of rooms).
pub const WALLS_ZOOM: f32 = 0.6;
/// The most of a sound that goes to one side (1 would leave the other ear silent).
const WIDEST: f32 = 0.85;
/// A sound's highest pitches, in Hz, up to REF away; they go down as the distance goes up, as they do through air
/// and leaves.
const CLEAR: f32 = 18000.0;
const DULLEST: f32 = 500.0;
const DULLING: f32 = 1.4;
/// Echo. It fades half as fast (in dB) as the sound itself, and there is hardly any closer than DRY, so near sounds are
/// dry and far ones mostly echo.
const ECHO: f32 = 0.22;
const DRY: f32 = 210.0;
/// What a wall in between leaves of the loudness, and the highest pitch it lets through.
const WALL_LOUD: f32 = 0.55;
const WALL_CLEAR: f32 = 1100.0;

/// How a sound reaches the two ears.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Heard {
    /// How much of its own loudness is left (1 at REF).
    pub gain: f32,
    /// -1 all left, 1 all right.
    pub side: f32,
    /// Highest pitch, Hz.
    pub cutoff: f32,
    /// Echo, as a share of the sound's own loudness.
    pub echo: f32,
}

impl Heard {
    /// Heard as recorded, in both ears alike: controls and news.
    pub const PLAIN: Heard = Heard { gain: 1.0, side: 0.0, cutoff: CLEAR, echo: 0.0 };

    /// Volume in the left and right ear; together they carry the same power wherever the sound is.
    pub fn ears(&self) -> (f32, f32) {
        let a = (self.side.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        (a.cos() * std::f32::consts::SQRT_2 * self.gain, a.sin() * std::f32::consts::SQRT_2 * self.gain)
    }
}

impl Listener {
    pub fn above(x: f32, y: f32, zoom: f32) -> Listener {
        Listener { x, y, height: (HEIGHT / zoom.max(0.01)).clamp(LOW, HIGH), walls: zoom > WALLS_ZOOM }
    }

    /// How something at (x, y) is heard, if it is heard at all: nothing carries further than `reach`.
    pub fn hears(&self, x: f32, y: f32, reach: f32, walled: bool) -> Option<Heard> {
        let (dx, dy) = (x - self.x, y - self.y);
        let d = (dx * dx + dy * dy + self.height * self.height).sqrt();
        if d >= reach {
            return None;
        }
        // (the last stretch before `reach` fades to nothing, so that sounds don't cut out)
        let edge = ((reach - d) / (reach * 0.25)).min(1.0);
        let gain = (REF / d).powf(STEEPNESS).min(LOUDEST);
        let mut h = Heard { gain: gain * edge, side: dx / d * WIDEST, cutoff: (CLEAR * (REF / d).powf(DULLING)).clamp(DULLEST, CLEAR), echo: ECHO * gain.sqrt() * (1.0 - DRY / d).max(0.0) * edge };
        if walled {
            h.gain *= WALL_LOUD;
            h.cutoff = h.cutoff.min(WALL_CLEAR);
        }
        Some(h)
    }
}

/// Sounds playing on the desktop. The mixer only knows volumes, so a sound is prepared as it starts (dulled, echo added)
/// in two halves, one for each ear, whose volumes then follow the listener. That takes some milliseconds, so a thread
/// of its own does it and holds the mixer.
#[cfg(not(target_arch = "wasm32"))]
pub mod engine {
    use super::Heard;
    use quad_snd::{AudioContext, PlaySoundParams, Playback, Sound};
    use std::cell::{Cell, OnceCell};
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    pub const RATE: u32 = 44100;
    const ECHO_LASTS: f32 = 0.9;
    /// A sound the thread gets to later than this is skipped: it would no longer fit what is seen.
    const LATE: Duration = Duration::from_millis(300);

    /// A recording: one channel at RATE.
    pub struct Clip(Arc<Vec<i16>>);

    pub struct Playing {
        id: u32,
        /// The volumes last given to the mixer.
        set: [f32; 2],
        /// Seconds it lasts, echo and all.
        pub lasts: f32,
    }

    enum Order {
        Play { id: u32, clip: Arc<Vec<i16>>, heard: Heard, volumes: [f32; 2], looped: bool, sided: bool, asked: Instant },
        Set(u32, [f32; 2]),
    }

    thread_local! {
        static MIXER: OnceCell<mpsc::Sender<Order>> = const { OnceCell::new() };
        static NEXT: Cell<u32> = const { Cell::new(0) };
    }

    fn order(o: Order) {
        MIXER.with(|m| {
            // (without a sound card the thread ends and the game goes on in silence)
            let _ = m
                .get_or_init(|| {
                    let (tx, rx) = mpsc::channel();
                    std::thread::spawn(move || mix(rx));
                    tx
                })
                .send(o);
        });
    }

    fn mix(orders: mpsc::Receiver<Order>) {
        struct Under {
            id: u32,
            halves: Vec<(Sound, Playback)>,
            over: Option<Instant>,
        }
        let ctx = AudioContext::new();
        let mut under: Vec<Under> = Vec::new();
        while let Ok(o) = orders.recv() {
            match o {
                Order::Play { id, clip, heard, volumes, looped, sided, asked } => {
                    if !looped && asked.elapsed() > LATE {
                        continue;
                    }
                    let s = prepare(&clip, &heard);
                    let sounds = if sided {
                        vec![Sound::load(&ctx, &wav(s.len(), |i| (s[i], 0.0))), Sound::load(&ctx, &wav(s.len(), |i| (0.0, s[i])))]
                    } else {
                        vec![Sound::load(&ctx, &wav(s.len(), |i| (s[i], s[i])))]
                    };
                    // (loaded first, then started together)
                    let halves = sounds.into_iter().zip(volumes).map(|(s, volume)| (s.play(&ctx, PlaySoundParams { looped, volume }), s)).map(|(p, s)| (s, p)).collect();
                    let over = (!looped).then(|| Instant::now() + Duration::from_secs_f32(s.len() as f32 / RATE as f32 + 0.5));
                    under.push(Under { id, halves, over });
                }
                Order::Set(id, volumes) => {
                    if let Some(u) = under.iter().find(|u| u.id == id) {
                        for ((_, p), v) in u.halves.iter().zip(volumes) {
                            p.set_volume(&ctx, v);
                        }
                    }
                }
            }
            let now = Instant::now();
            under.retain(|u| {
                let over = u.over.map_or(false, |t| t < now);
                if over {
                    u.halves.iter().for_each(|(s, _)| s.delete(&ctx));
                }
                !over
            });
        }
    }

    pub async fn load(files: &'static [(&'static str, &'static [u8])]) -> Vec<Option<Clip>> {
        decode_all(files)
    }

    pub fn decode_all(files: &[(&'static str, &'static [u8])]) -> Vec<Option<Clip>> {
        use rayon::prelude::*;
        files
            .par_iter()
            .map(|(_, mp3)| {
                let (s, rate) = crate::audio::decode(mp3)?;
                (rate == RATE).then(|| Clip(Arc::new(s.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16).collect())))
            })
            .collect()
    }

    /// The recording as heard from where it is: its high pitches taken off, and its echo after it.
    fn prepare(clip: &[i16], h: &Heard) -> Vec<f32> {
        let mut out: Vec<f32> = clip.iter().map(|&s| s as f32 / 32768.0).collect();
        if h.cutoff < super::CLEAR * 0.95 {
            low_pass(&mut out, h.cutoff);
        }
        if h.echo > 0.0 && h.gain > 0.0 {
            // (the ears' volumes scale the echo too, so it is made louder here by as much)
            let wet = (h.echo / h.gain).min(1.5);
            let echo = echo(&out);
            out.resize(echo.len(), 0.0);
            for (o, e) in out.iter_mut().zip(&echo) {
                *o += e * wet;
            }
        }
        out
    }

    /// The same, for the check option.
    pub fn as_heard(clip: &Clip, h: &Heard) -> Vec<f32> {
        prepare(&clip.0, h)
    }

    /// The same 12 dB an octave filter as the browser's.
    fn low_pass(s: &mut [f32], cutoff: f32) {
        let w = std::f32::consts::TAU * cutoff / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin * std::f32::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        let (b0, b1, a1, a2) = ((1.0 - cos) * 0.5 / a0, (1.0 - cos) / a0, -2.0 * cos / a0, (1.0 - alpha) / a0);
        let (mut z1, mut z2) = (0.0f32, 0.0f32);
        for x in s {
            let y = b0 * *x + z1;
            z1 = b1 * *x - a1 * y + z2;
            z2 = b0 * *x - a2 * y;
            *x = y;
        }
    }

    /// Echo off trees and hills, about 0.9 s long: four loops of delay, smeared, at about the loudness of the sound itself.
    fn echo(dry: &[f32]) -> Vec<f32> {
        let n = dry.len() + (RATE as f32 * ECHO_LASTS) as usize;
        let mut out = vec![0.0f32; n];
        for (delay, keep) in [(1687usize, 0.84f32), (1949, 0.82), (2203, 0.8), (2467, 0.78)] {
            let mut line = vec![0.0f32; delay];
            let (mut i, mut dull) = (0, 0.0f32);
            for (k, o) in out.iter_mut().enumerate() {
                let y = line[i];
                dull += (y - dull) * 0.6;
                line[i] = dry.get(k).copied().unwrap_or(0.0) + dull * keep;
                *o += y * 0.36;
                i = if i + 1 == delay { 0 } else { i + 1 };
            }
        }
        for delay in [556usize, 225] {
            let mut line = vec![0.0f32; delay];
            let mut i = 0;
            for o in &mut out {
                let (x, y) = (*o, line[i]);
                *o = y - 0.5 * x;
                line[i] = x + 0.5 * *o;
                i = if i + 1 == delay { 0 } else { i + 1 };
            }
        }
        out
    }

    /// A 16-bit WAV in stereo, which the mixer can read.
    pub fn wav(n: usize, sample: impl Fn(usize) -> (f32, f32)) -> Vec<u8> {
        let data_len = n * 4;
        let mut v = Vec::with_capacity(44 + data_len);
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&RATE.to_le_bytes());
        v.extend_from_slice(&(RATE * 4).to_le_bytes());
        v.extend_from_slice(&4u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&(data_len as u32).to_le_bytes());
        for i in 0..n {
            let (l, r) = sample(i);
            for s in [l, r] {
                v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
        }
        v
    }

    /// Start a sound. `sided` if it may come from one side.
    pub fn play(clip: &Clip, h: &Heard, volume: f32, looped: bool, sided: bool) -> Playing {
        let id = NEXT.with(|n| n.replace(n.get().wrapping_add(1)));
        let (l, r) = h.ears();
        let set = [l * volume, r * volume];
        order(Order::Play { id, clip: clip.0.clone(), heard: *h, volumes: set, looped, sided, asked: Instant::now() });
        Playing { id, set, lasts: clip.0.len() as f32 / RATE as f32 + if h.echo > 0.0 { ECHO_LASTS } else { 0.0 } }
    }

    impl Playing {
        /// Follow the listener, or change the volume (the muffling and echo stay as they were when it started).
        pub fn update(&mut self, h: &Heard, volume: f32) {
            let (l, r) = h.ears();
            let v = [l * volume, r * volume];
            if (0..2).any(|i| (v[i] - self.set[i]).abs() > 0.004 || (v[i] == 0.0 && self.set[i] != 0.0)) {
                order(Order::Set(self.id, v));
                self.set = v;
            }
        }
    }
}

/// Sounds playing in the browser: its own audio graph, set up in web/index.html (`Ears`).
#[cfg(target_arch = "wasm32")]
pub mod engine {
    use super::Heard;

    extern "C" {
        fn isla_ears_add(ptr: *const u8, len: u32) -> u32;
        /// Seconds it lasts, 0 while it is being decoded, -1 if it can't be.
        fn isla_ears_ready(clip: u32) -> f32;
        fn isla_ears_play(clip: u32, left: f32, right: f32, cutoff: f32, echo: f32, looped: i32) -> u32;
        fn isla_ears_set(playing: u32, left: f32, right: f32, cutoff: f32, echo: f32);
    }

    pub struct Clip(u32, f32);

    pub struct Playing {
        id: u32,
        set: [f32; 4],
        pub lasts: f32,
    }

    /// The browser decodes sounds in the background, so hand it all of them at once, then wait. If none has come in for
    /// a while, give up on the stragglers.
    pub async fn load(files: &'static [(&'static str, &'static [u8])]) -> Vec<Option<Clip>> {
        const PATIENCE: f32 = 8.0;
        let ids: Vec<u32> = files.iter().map(|(_, mp3)| unsafe { isla_ears_add(mp3.as_ptr(), mp3.len() as u32) }).collect();
        let mut out: Vec<Option<Clip>> = files.iter().map(|_| None).collect();
        let mut last = crate::clock::Instant::now();
        loop {
            let mut left = 0;
            for (id, o) in ids.iter().zip(out.iter_mut()).filter(|(_, o)| o.is_none()) {
                let s = unsafe { isla_ears_ready(*id) };
                if s > 0.0 {
                    *o = Some(Clip(*id, s));
                    last = crate::clock::Instant::now();
                } else if s == 0.0 {
                    left += 1;
                }
            }
            if left == 0 || last.elapsed().as_secs_f32() > PATIENCE {
                return out;
            }
            macroquad::prelude::next_frame().await;
        }
    }

    fn values(h: &Heard, volume: f32) -> [f32; 4] {
        let (l, r) = h.ears();
        [l * volume, r * volume, h.cutoff, h.echo * volume]
    }

    pub fn play(clip: &Clip, h: &Heard, volume: f32, looped: bool, _sided: bool) -> Playing {
        let v = values(h, volume);
        let id = unsafe { isla_ears_play(clip.0, v[0], v[1], v[2], v[3], looped as i32) };
        Playing { id, set: v, lasts: clip.1 }
    }

    impl Playing {
        /// Follow the listener, or change the volume.
        pub fn update(&mut self, h: &Heard, volume: f32) {
            let v = values(h, volume);
            let moved = |i: usize, by: f32| (v[i] - self.set[i]).abs() > by || (v[i] == 0.0 && self.set[i] != 0.0);
            if moved(0, 0.004) || moved(1, 0.004) || moved(3, 0.004) || moved(2, self.set[2] * 0.03) {
                unsafe { isla_ears_set(self.id, v[0], v[1], v[2], v[3]) };
                self.set = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARS: Listener = Listener { x: 1000.0, y: 1000.0, height: LOW, walls: true };
    fn at(d: f32) -> Heard {
        EARS.hears(1000.0 + d, 1000.0, 5000.0, false).unwrap()
    }

    #[test]
    fn further_is_quieter_duller_and_more_echo() {
        let mut last = at(0.0);
        for d in [300.0, 600.0, 1200.0, 2400.0, 4000.0, 4900.0] {
            let h = at(d);
            assert!(h.gain < last.gain && h.cutoff <= last.cutoff && h.echo / h.gain > last.echo / last.gain, "at {d}: {h:?} after {last:?}");
            last = h;
        }
        assert!(EARS.hears(6001.0, 1000.0, 5000.0, false).is_none());
    }

    #[test]
    fn twice_as_far_is_nine_decibels_less() {
        let r = 20.0 * (at(1200.0).gain / at(2400.0).gain).log10();
        assert!((r - 9.0).abs() < 0.3, "{r}");
    }

    #[test]
    fn sides_mirror_and_keep_their_power() {
        let (r, l) = (at(500.0), EARS.hears(500.0, 1000.0, 5000.0, false).unwrap());
        let ((rl, rr), (ll, lr)) = (r.ears(), l.ears());
        assert!(rr > rl * 1.5 && ll > lr * 1.5 && (rr - ll).abs() < 1e-4 && (rl - lr).abs() < 1e-4);
        assert!((rl * rl + rr * rr - 2.0 * r.gain * r.gain).abs() < 1e-4);
        let (a, b) = Heard::PLAIN.ears();
        assert!((a - 1.0).abs() < 1e-5 && (b - 1.0).abs() < 1e-5);
    }

    #[test]
    fn walls_muffle() {
        let w = EARS.hears(1400.0, 1000.0, 5000.0, true).unwrap();
        assert!(w.gain < at(400.0).gain && w.cutoff < at(400.0).cutoff);
    }
}
