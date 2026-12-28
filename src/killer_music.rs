// The hunter killers' music (Jon, 26 Dec 2026), and when each piece of it plays:
//   music_hunter_theme       as he takes his first shard: the whole song, once (Jon, 27 Dec 2026; only its first 0:29 before)
//   music_hunter_seen_loop   from when he sees one of them until none has been in his sight for 30 seconds
//   music_hunter_fight_loop  instead of it, once one is in a fight with him (0:29 to 2:10, round and round): from when it has seen him
//                            (or breaks in on him or bombs him: World::killer_on_him) until it is dead, or has got clean away, or they
//                            have had no sight of each other for `HOLDS` seconds. One that only slips off to come again is still in it.
//                            (If the whole song is at that stretch already it plays on, and the loop takes over from it at 2:10.)
//   music_hunter_end         when that fight is over: it is dead, or has gone off, or has lost him (from 2:10)
// `Score` says which it is now; `Audio::hunt_sounds` plays it, and the roars. Nothing here touches the island.
// tools/cut_hunter_music.py cuts the pieces from his recordings.

use crate::sim::World;

/// Seconds of the whole song and of its end, and a bar of it: the end comes in on the first beat of one.
const THEME: f32 = 147.0;
const END: f32 = 17.0;
const BAR: f32 = 4.0 * 0.7059;
/// Where in the song the stretch for a fight begins and ends.
const FIGHT_PART: (f32, f32) = (28.405, 28.405 + 36.0 * BAR);
/// How long the music for having seen one goes on without one in sight (Jon's). It takes `FADES` to die away then.
const UNSEEN: f32 = 30.0;
/// A fight is over once there has been none for this long (one that only slips behind a tree isn't), and it runs on to the next bar.
const CALM: f32 = 4.0;
/// But it isn't over while they are at it (Jon, 27 Dec 2026: "keep it constant while the player is actively evading and fighting it"): so
/// long after they last had sight of each other, if it is still within `GONE`. (Until then it was, as soon as the hunter drew off for a
/// minute to come again, and the music left off and began again about twice in four minutes.)
const HOLDS: f32 = 110.0;
const GONE: f32 = 3500.0;

/// The music of a fight is so much louder: it has shots, blows and roars to stand up to. (Jon didn't hear it at 1.)
pub const FIGHT_GAIN: f32 = 1.25;

// (The whole song plays as loud as the fight. Its first half minute, as they come to the island, is much quieter than the rest, and is
// brought up to that in the file, as Jon asked on 27 Dec 2026. Mission Control speaks over it, and stays some 10 dB above it.)

/// A piece to play: by name, whether it goes round and round, how many seconds it takes to come up and to die away, and how loud it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    pub name: &'static str,
    pub looped: bool,
    pub rise: f32,
    pub fall: f32,
    pub gain: f32,
}

const THE_THEME: Piece = Piece { name: "music_hunter_theme", looped: false, rise: 0.0, fall: 0.6, gain: FIGHT_GAIN };
const THE_SEEN: Piece = Piece { name: "music_hunter_seen_loop", looped: true, rise: 2.0, fall: 5.0, gain: 1.0 };
const THE_FIGHT: Piece = Piece { name: "music_hunter_fight_loop", looped: true, rise: 0.0, fall: 0.9, gain: FIGHT_GAIN };
const THE_END: Piece = Piece { name: "music_hunter_end", looped: false, rise: 0.0, fall: 1.5, gain: FIGHT_GAIN };

/// For the testing room: each piece by itself, with what it is for.
pub const TO_TRY: [(&str, Piece); 4] = [("first shard, the whole song", THE_THEME), ("hunter in sight", THE_SEEN), ("fight", THE_FIGHT), ("fight over", THE_END)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Now {
    Quiet,
    Theme,
    Seen,
    Fight,
    End,
}

pub struct Score {
    now: Now,
    /// How long that has been so; and how far the song has got, which plays on while the game is paused.
    t: f32,
    song: f32,
    unseen: f32,
    calm: f32,
    /// How long ago they were last in touch.
    apart: f32,
    /// When he took his first shard, as last seen.
    first: Option<f32>,
}

/// Whether the music of a fight goes on though none is fighting him at the moment.
fn holds(now: Now, apart: f32, gap: f32) -> bool {
    now == Now::Fight && apart < HOLDS && gap < GONE
}

impl Score {
    pub fn new() -> Score {
        Score { now: Now::Quiet, t: 0.0, song: 0.0, unseen: 1e9, calm: 1e9, apart: 1e9, first: None }
    }

    /// What should be playing, `dt` later (0 while the game is paused), or `real` seconds. `over`: what it asked for last is a piece that
    /// has played to its end.
    pub fn follow(&mut self, w: &World, dt: f32, real: f32, over: bool) -> Option<Piece> {
        if w.spy.as_ref().map_or(true, |s| s.end.is_some()) {
            *self = Score::new();
            return None;
        }
        let first = w.first_shard();
        // (just now, and not in a run taken up again)
        let shard = first != self.first && first.map_or(false, |t| (0.0..3.0).contains(&(w.time - t)));
        self.first = first;
        self.song = if over { f32::MAX } else { self.song + real };
        let on = w.killer_on_him() || w.commando_on_him();
        self.apart = if on || w.killer_in_touch() { 0.0 } else { self.apart + dt };
        // (the music of a fight never begins by this: it only goes on)
        let holds = holds(self.now, self.apart, w.killer_gap());
        self.step(shard, w.killer_seen().is_some(), on || holds, dt)
    }

    fn step(&mut self, shard: bool, seen: bool, fight: bool, dt: f32) -> Option<Piece> {
        let was = self.t;
        self.t += dt;
        self.unseen = if seen { 0.0 } else { self.unseen + dt };
        self.calm = if fight { 0.0 } else { self.calm + dt };
        let next = match self.now {
            Now::Fight if fight => Now::Fight,
            // (on the beat)
            Now::Fight if self.calm > CALM && (self.t / BAR).floor() > (was / BAR).floor() => Now::End,
            Now::Fight => Now::Fight,
            // (it is at that stretch of itself anyway: it goes on)
            Now::Theme if fight && (FIGHT_PART.0..FIGHT_PART.1).contains(&self.song) => Now::Theme,
            _ if fight => Now::Fight,
            _ if shard => Now::Theme,
            Now::Theme if self.song < THEME => Now::Theme,
            Now::End if self.t < END => Now::End,
            _ if self.unseen < UNSEEN => Now::Seen,
            _ => Now::Quiet,
        };
        if next != self.now {
            (self.now, self.t, self.song) = (next, 0.0, 0.0);
        }
        match self.now {
            Now::Quiet => None,
            Now::Theme => Some(THE_THEME),
            Now::Seen => Some(THE_SEEN),
            Now::Fight => Some(THE_FIGHT),
            Now::End => Some(THE_END),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the score for `secs`, and says what it played, each once, with how long.
    fn play(s: &mut Score, secs: f32, shard: bool, seen: bool, fight: bool) -> Vec<(&'static str, f32)> {
        let mut out: Vec<(&'static str, f32)> = Vec::new();
        for i in 0..(secs * 60.0) as usize {
            s.song += 1.0 / 60.0;
            let name = s.step(shard && i == 0, seen, fight, 1.0 / 60.0).map_or("", |p| p.name);
            match out.last_mut() {
                Some(l) if l.0 == name => l.1 += 1.0 / 60.0,
                _ => out.push((name, 1.0 / 60.0)),
            }
        }
        out
    }

    fn names(v: &[(&'static str, f32)]) -> Vec<&'static str> {
        v.iter().map(|p| p.0).collect()
    }

    #[test]
    fn seen_goes_on_for_thirty_seconds_without_a_sight_of_it() {
        let mut s = Score::new();
        assert_eq!(names(&play(&mut s, 5.0, false, false, false)), [""]);
        assert_eq!(names(&play(&mut s, 10.0, false, true, false)), ["music_hunter_seen_loop"]);
        let after = play(&mut s, 60.0, false, false, false);
        assert_eq!(names(&after), ["music_hunter_seen_loop", ""]);
        assert!((after[0].1 - 30.0).abs() < 0.1, "{after:?}");
    }

    #[test]
    fn a_fight_takes_over_and_ends_on_the_beat() {
        let mut s = Score::new();
        play(&mut s, 3.0, false, true, false);
        assert_eq!(names(&play(&mut s, 40.0, false, true, true)), ["music_hunter_fight_loop"]);
        // (out of its sight for a moment: the fight goes on)
        assert_eq!(names(&play(&mut s, 1.5, false, true, false)), ["music_hunter_fight_loop"]);
        assert_eq!(names(&play(&mut s, 5.0, false, true, true)), ["music_hunter_fight_loop"]);
        let after = play(&mut s, 60.0, false, false, false);
        assert_eq!(names(&after), ["music_hunter_fight_loop", "music_hunter_end", "music_hunter_seen_loop", ""]);
        assert!(after[0].1 > CALM && after[0].1 < CALM + BAR + 0.1 && (after[1].1 - END).abs() < 0.1, "{after:?}");
        // (46.5 s of fight, then this)
        let bars = (46.5 + after[0].1) / BAR;
        assert!((bars - bars.round()).abs() < 0.02, "{bars}");
    }

    #[test]
    fn a_fight_goes_on_while_they_are_at_it() {
        // (they last had sight of each other so long ago, and it is so far off)
        let lasts = |now: Now, apart: f32, gap: f32| holds(now, apart, gap);
        assert!(lasts(Now::Fight, 0.0, 300.0) && lasts(Now::Fight, HOLDS - 1.0, 1500.0));
        assert!(!lasts(Now::Fight, HOLDS + 1.0, 300.0) && !lasts(Now::Fight, 5.0, GONE + 1.0));
        // (with none left alive it is over at once, and it never begins by this)
        assert!(!lasts(Now::Fight, 0.0, f32::MAX) && !lasts(Now::Seen, 0.0, 300.0) && !lasts(Now::End, 0.0, 300.0));
    }

    #[test]
    fn the_first_shard_has_the_whole_song_unless_he_is_in_a_fight() {
        let mut s = Score::new();
        let v = play(&mut s, 200.0, true, false, false);
        assert_eq!(names(&v), ["music_hunter_theme", ""]);
        assert!((v[0].1 - THEME).abs() < 0.1);
        let mut s = Score::new();
        assert_eq!(names(&play(&mut s, 9.0, true, true, true)), ["music_hunter_fight_loop"]);
        let mut s = Score::new();
        play(&mut s, 9.0, true, true, false);
        assert_eq!(names(&play(&mut s, 9.0, false, true, true)), ["music_hunter_fight_loop"]);
        // (a fight at the stretch that is for one: the song goes on, and at the end of that the loop takes over from it)
        let mut s = Score::new();
        play(&mut s, 60.0, true, false, false);
        let v = play(&mut s, 100.0, false, true, true);
        assert_eq!(names(&v), ["music_hunter_theme", "music_hunter_fight_loop"]);
        assert!((v[0].1 - (FIGHT_PART.1 - 60.0)).abs() < 0.1, "{v:?}");
        // (and one that is over before then leaves it be)
        let mut s = Score::new();
        play(&mut s, 60.0, true, false, false);
        assert_eq!(names(&play(&mut s, 20.0, false, true, true)), ["music_hunter_theme"]);
        assert_eq!(names(&play(&mut s, 60.0, false, false, false)), ["music_hunter_theme"]);
    }
}
