// The hunter killers' music (Jon, 26 Dec 2026), and when each piece of it plays:
//   music_hunter_start       as he takes his first shard (0:00 to 0:29 of the song)
//   music_hunter_seen_loop   from when he sees one of them until none has been in his sight for 30 seconds
//   music_hunter_fight_loop  instead of it, once one is in a fight with him (0:29 to 2:10, round and round): from when it has seen him
//                            until it goes back to looking for him, and while it breaks in on him or bombs him (World::killer_on_him)
//   music_hunter_end         when that fight is over: it is dead, or has gone off, or has lost him (from 2:10)
// `Score` says which it is now; `Audio::hunt_sounds` plays it, and the roars. Nothing here touches the island.
// tools/cut_hunter_music.py cuts the pieces from his recordings.

use crate::sim::World;

/// Seconds of the start and the end, and a bar of the song: the end comes in on the first beat of one.
const START: f32 = 31.2;
const END: f32 = 17.0;
const BAR: f32 = 4.0 * 0.7059;
/// How long the music for having seen one goes on without one in sight (Jon's). It takes `FADES` to die away then.
const UNSEEN: f32 = 30.0;
/// A fight is over once there has been none for this long (one that only slips behind a tree isn't), and it runs on to the next bar.
const CALM: f32 = 4.0;

/// The music of a fight is so much louder: it has shots, blows and roars to stand up to. (Jon didn't hear it at 1.)
pub const FIGHT_GAIN: f32 = 1.25;

/// And the start, as they come to the island: a much quieter piece than the others, brought up to a little over the fight (Jon, 27 Dec
/// 2026). Mission Control speaks over it, and stays some 13 dB above it.
pub const START_GAIN: f32 = 2.5;

/// A piece to play: by name, whether it goes round and round, how many seconds it takes to come up and to die away, and how loud it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    pub name: &'static str,
    pub looped: bool,
    pub rise: f32,
    pub fall: f32,
    pub gain: f32,
}

const THE_START: Piece = Piece { name: "music_hunter_start", looped: false, rise: 0.0, fall: 0.6, gain: START_GAIN };
const THE_SEEN: Piece = Piece { name: "music_hunter_seen_loop", looped: true, rise: 2.0, fall: 5.0, gain: 1.0 };
const THE_FIGHT: Piece = Piece { name: "music_hunter_fight_loop", looped: true, rise: 0.0, fall: 0.9, gain: FIGHT_GAIN };
const THE_END: Piece = Piece { name: "music_hunter_end", looped: false, rise: 0.0, fall: 1.5, gain: FIGHT_GAIN };

#[derive(Clone, Copy, PartialEq, Debug)]
enum Now {
    Quiet,
    Start,
    Seen,
    Fight,
    End,
}

pub struct Score {
    now: Now,
    /// How long that has been so.
    t: f32,
    unseen: f32,
    calm: f32,
    /// When he took his first shard, as last seen.
    first: Option<f32>,
}

impl Score {
    pub fn new() -> Score {
        Score { now: Now::Quiet, t: 0.0, unseen: 1e9, calm: 1e9, first: None }
    }

    /// What should be playing, `dt` later.
    pub fn follow(&mut self, w: &World, dt: f32) -> Option<Piece> {
        if w.spy.as_ref().map_or(true, |s| s.end.is_some()) {
            *self = Score::new();
            return None;
        }
        let first = w.first_shard();
        // (just now, and not in a run taken up again)
        let shard = first != self.first && first.map_or(false, |t| (0.0..3.0).contains(&(w.time - t)));
        self.first = first;
        self.step(shard, w.killer_seen().is_some(), w.killer_on_him(), dt)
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
            _ if fight => Now::Fight,
            _ if shard => Now::Start,
            Now::Start if self.t < START => Now::Start,
            Now::End if self.t < END => Now::End,
            _ if self.unseen < UNSEEN => Now::Seen,
            _ => Now::Quiet,
        };
        if next != self.now {
            (self.now, self.t) = (next, 0.0);
        }
        match self.now {
            Now::Quiet => None,
            Now::Start => Some(THE_START),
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
    fn the_first_shard_has_its_start_unless_he_is_in_a_fight() {
        let mut s = Score::new();
        let v = play(&mut s, 50.0, true, false, false);
        assert_eq!(names(&v), ["music_hunter_start", ""]);
        assert!((v[0].1 - START).abs() < 0.1);
        let mut s = Score::new();
        assert_eq!(names(&play(&mut s, 9.0, true, true, true)), ["music_hunter_fight_loop"]);
        let mut s = Score::new();
        play(&mut s, 9.0, true, true, false);
        assert_eq!(names(&play(&mut s, 9.0, false, true, true)), ["music_hunter_fight_loop"]);
    }
}
