// Memory of individuals (Jon, 22 Dec 2026): who an animal knows, how it came to know them, and how
// strongly. Up to four ties each: its mother, a mate, a companion, the very hunter that bit it, the prey
// that hurt it, a rival, or a neighbour it has lost to and gives way to.
//
// Also what an animal is attending to (for turning its head) and its reason for what it is doing (for the
// panels). Those two only read the island, so looking at an animal never changes what happens to it.

use super::*;

/// How one animal knows another.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Tie {
    #[default]
    None,
    Mother,
    Mate,
    /// A herd-mate it has spent calm time beside, or one that drove a hunter off it.
    Companion,
    /// A hunter that has bitten it.
    Attacker,
    /// A plant-eater that has hurt this hunter.
    Quarry,
    /// One of its own sort it has traded blows with and not backed down from.
    Rival,
    /// One it has lost a contest to: it gives way to it.
    Better,
    /// A hunter it saw strike one of its own herd.
    Seen,
}

/// One remembered animal. `s` is the strength, 0-30: about the days of memory left (see `fade_ties`).
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Bond {
    pub id: u32,
    pub s: f32,
    pub sp: u8,
    pub tie: Tie,
    /// Days since what it remembers last happened.
    pub days: u8,
}

pub const TIES: usize = 4;
pub type Ties = [Bond; TIES];
pub const TIE_MAX: f32 = 30.0;
/// A blow, a lost contest, a clutch together, and a hunter driven off add this much.
pub const TIE_BLOW: f32 = 8.0;
/// A hunter's bite is remembered far longer than a squabble; seeing one strike a herd-mate, less.
pub const TIE_BITE: f32 = 24.0;
pub const TIE_SEEN: f32 = 9.0;
pub const TIE_LOST: f32 = 8.0;
pub const TIE_CLUTCH: f32 = 12.0;
pub const TIE_RESCUE: f32 = 10.0;
/// Calm time beside a herd-mate adds this each time an animal takes stock (every SOCIAL_T seconds).
pub const TIE_CALM: f32 = 0.35;
pub const SOCIAL_T: f32 = 2.0;
/// From this strength a herd-mate counts as a companion (about a day's calm time together).
pub const TIE_FRIEND: f32 = 4.0;
/// How grown a youngster is when it stops keeping by its mother.
pub const LEAVES_MOTHER: f32 = 0.72;

/// How many individuals an animal can keep in mind: 2 below Intelligence 4, 3 below 7, else 4.
pub fn tie_room(c: &Creature) -> usize {
    let int = c.stat(INT);
    if int < 4.0 {
        2
    } else if int < 7.0 {
        3
    } else {
        TIES
    }
}

/// `c` learns something about the individual `o`. The same animal is never held twice: a blow turns a
/// companion into a rival, and so on. A new tie takes an empty slot, or the weakest one if that is fainter.
pub fn learn(c: &mut Creature, o_id: u32, o_sp: usize, tie: Tie, add: f32) {
    if o_id == c.id {
        return;
    }
    if let Some(b) = c.ties.iter_mut().find(|b| b.tie != Tie::None && b.id == o_id) {
        // (a youngster never forgets who its mother is; one that has backed down stays backed down when
        // struck again, until it wins or the memory fades)
        if b.tie == Tie::Mother || (b.tie == Tie::Mate && tie == Tie::Companion) || (b.tie == Tie::Attacker && tie == Tie::Seen) {
            return;
        }
        // calm time beside an old rival wears the grudge away before any friendship starts
        if tie == Tie::Companion && matches!(b.tie, Tie::Rival | Tie::Better | Tie::Attacker | Tie::Seen | Tie::Quarry) {
            b.s -= add;
            if b.s <= 0.0 {
                *b = Bond { id: o_id, s: add, sp: o_sp as u8, tie, days: 0 };
            }
            return;
        }
        if b.tie == tie || (b.tie == Tie::Better && tie == Tie::Rival) {
            b.s = (b.s + add).min(TIE_MAX);
        } else {
            b.tie = tie;
            b.s = if tie == Tie::Better || tie == Tie::Rival { b.s.max(add) } else { add };
        }
        b.days = 0;
        return;
    }
    let new = Bond { id: o_id, s: add.min(TIE_MAX), sp: o_sp as u8, tie, days: 0 };
    let held = c.ties.iter().filter(|b| b.tie != Tie::None).count();
    if held < tie_room(c) {
        if let Some(b) = c.ties.iter_mut().find(|b| b.tie == Tie::None) {
            *b = new;
        }
    } else if let Some(b) = c.ties.iter_mut().filter(|b| b.tie != Tie::None && b.tie != Tie::Mother).min_by(|a, b| a.s.partial_cmp(&b.s).unwrap()) {
        if b.s <= new.s {
            *b = new;
        }
    }
}

/// `v` has taken a blow from `a` and lived: it remembers which animal it was.
pub fn learn_blow(v: &mut Creature, a: &Creature) {
    let tie = match (v.is_carn(), a.is_carn()) {
        (false, true) => Tie::Attacker,
        (true, false) => Tie::Quarry,
        _ => Tie::Rival,
    };
    learn(v, a.id, a.sp, tie, if tie == Tie::Attacker { TIE_BITE } else { TIE_BLOW });
}

/// A day passes: ties fade by 1 (companions apart by 2; an Intelligence of 7+ halves both). A mother is
/// remembered in full until her young is grown; after that she is a companion like any other.
pub fn fade_ties(c: &mut Creature) {
    let slow = if c.stat(INT) >= 7.0 { 0.5 } else { 1.0 };
    let sour = if c.vindictive() { grudge::REMEMBERS } else { 1.0 };
    let grown = c.growth() >= 1.0;
    for b in c.ties.iter_mut().filter(|b| b.tie != Tie::None) {
        b.days = b.days.saturating_add(1);
        if b.tie == Tie::Mother {
            if grown {
                b.tie = Tie::Companion;
                b.s = 12.0;
            }
            continue;
        }
        b.s -= slow * match b.tie {
            Tie::Companion => 2.0,
            Tie::Rival | Tie::Quarry | Tie::Attacker => sour,
            _ => 1.0,
        };
        if b.s <= 0.0 {
            *b = Bond::default();
        }
    }
}

impl Creature {
    pub fn tie_to(&self, id: u32) -> Option<&Bond> {
        self.ties.iter().find(|b| b.tie != Tie::None && b.id == id)
    }
    /// Strength (0-1) of a particular kind of tie to an individual; 0 if there is none.
    pub fn tie_of(&self, id: u32, tie: Tie) -> f32 {
        self.ties.iter().find(|b| b.tie == tie && b.id == id).map_or(0.0, |b| b.s / TIE_MAX)
    }
    /// How much it dreads this very hunter (0-1): one that bit it, or that it saw strike its herd.
    pub fn dread(&self, id: u32) -> f32 {
        self.tie_of(id, Tie::Attacker).max(self.tie_of(id, Tie::Seen))
    }
    pub fn mother_id(&self) -> Option<u32> {
        self.ties.iter().find(|b| b.tie == Tie::Mother).map(|b| b.id)
    }
    /// Its closest companion.
    pub fn companion(&self) -> Option<u32> {
        self.ties
            .iter()
            .filter(|b| b.tie == Tie::Companion && b.s >= TIE_FRIEND)
            .max_by(|a, b| a.s.partial_cmp(&b.s).unwrap())
            .map(|b| b.id)
    }
    /// Family or friend: no reason for temper or for keeping a distance.
    pub fn dear(&self, id: u32) -> bool {
        self.tie_to(id).map_or(false, |b| matches!(b.tie, Tie::Mother | Tie::Mate) || (b.tie == Tie::Companion && b.s >= TIE_FRIEND))
    }
}

/// How long ago, by the island's clock, for something remembered this many beats (BEAT seconds each).
fn ago(beats: u8) -> String {
    match (beats as f32 * BEAT / sleep::HOUR).round() as u32 {
        0 => "just now".into(),
        1 => "an hour ago".into(),
        n if n < 24 => format!("{} hours ago", n),
        n if n < 48 => "yesterday".into(),
        n => format!("{} days ago", n / 24),
    }
}

impl World {
    /// The mother a youngster still keeps by, if she is alive and within 2,000.
    pub(super) fn mother_near(&self, c: &Creature) -> Option<(f32, f32, f32)> {
        if c.growth() >= LEAVES_MOTHER {
            return None;
        }
        let m = self.get(c.mother_id()?)?;
        let d = dist(c.x, c.y, m.x, m.y);
        (d < 2000.0).then_some((m.x, m.y, d))
    }

    /// Every SOCIAL_T seconds (each animal at its own moment) a calm herd member grows closer to the
    /// herd-mate beside it: the companion it has if that one is near, or else the nearest.
    pub(super) fn take_stock(&mut self, c: &mut Creature, dt: f32) {
        let phase = (c.id % 101) as f32 / 101.0 * SOCIAL_T;
        if ((self.time + phase) / SOCIAL_T).floor() == ((self.time - dt + phase) / SOCIAL_T).floor() {
            return;
        }
        let calm = |s: State| matches!(s, State::CalmGrazing | State::Resting | State::Sleeping | State::Sentry | State::Grazing);
        let Some(gid) = c.group else { return };
        if !calm(c.state) {
            return;
        }
        let old = c.companion().and_then(|id| self.get(id)).filter(|o| dist(c.x, c.y, o.x, o.y) < 130.0 + c.radius() && calm(o.state)).map(|o| o.id);
        let id = old.or_else(|| {
            let r = 90.0 + c.radius() * 2.0;
            let mut near = Vec::new();
            self.creature_grid.query(c.x, c.y, r, &mut near);
            near.iter()
                .map(|&j| &self.creatures[j as usize])
                .filter(|o| o.alive && o.id != c.id && o.group == Some(gid) && calm(o.state))
                .map(|o| (o.id, dist(c.x, c.y, o.x, o.y)))
                .filter(|o| o.1 < r)
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                .map(|o| o.0)
        });
        if let Some(&j) = id.and_then(|id| self.index.get(&id)) {
            let (oid, osp) = (self.creatures[j].id, self.creatures[j].sp);
            // (a sociable animal grows attached up to half as fast again, a loner as much slower)
            let k = 1.0 + 0.5 * c.lean(SOC);
            learn(c, oid, osp, Tie::Companion, TIE_CALM * k);
            let k = 1.0 + 0.5 * self.creatures[j].lean(SOC);
            learn(&mut self.creatures[j], c.id, c.sp, Tie::Companion, TIE_CALM * k);
        }
    }

    /// `saver` has driven a hunter off `saved`: the saved one remembers who did it.
    pub(super) fn thank(&mut self, saved: Option<u32>, saver: &Creature) {
        let Some(&j) = saved.filter(|&id| id != saver.id).and_then(|id| self.index.get(&id)) else { return };
        let v = &mut self.creatures[j];
        if v.alive && !v.is_carn() {
            learn(v, saver.id, saver.sp, Tie::Companion, TIE_RESCUE);
            self.probe.rescues += 1;
        }
    }

    /// The day's fading, and letting go of the dead.
    pub(super) fn fade_all_ties(&mut self) {
        let index = &self.index;
        for c in self.creatures.iter_mut() {
            fade_ties(c);
            for b in c.ties.iter_mut() {
                if b.tie != Tie::None && !index.contains_key(&b.id) {
                    *b = Bond::default();
                }
            }
        }
    }

    /// The ties of every animal that has any, to save after the rest of the island (where older builds of
    /// the game ignore them), and putting them back.
    pub fn ties_out(&self) -> Vec<(u32, Ties)> {
        self.creatures.iter().filter(|c| c.ties.iter().any(|b| b.tie != Tie::None)).map(|c| (c.id, c.ties)).collect()
    }
    pub fn ties_in(&mut self, all: Vec<(u32, Ties)>) {
        let all: HashMap<u32, Ties> = all.into_iter().collect();
        for c in self.creatures.iter_mut() {
            if let Some(t) = all.get(&c.id) {
                c.ties = *t;
            }
        }
    }

    // ------------------------------------------------------------ what it is attending to

    /// The point an animal is looking at, or None for straight ahead. Only called for animals drawn on
    /// screen; it reads the island and changes nothing.
    pub fn attention(&self, c: &Creature) -> Option<(f32, f32)> {
        let at = |id: Option<u32>| id.and_then(|id| self.get(id)).map(|o| (o.x, o.y));
        // a glance: true for `on` seconds in every `every`, each animal on its own clock
        let own = (c.id % 89) as f32 * 0.31;
        let glance = |every: f32, on: f32| (self.time + own) % every < on;
        match c.state {
            State::Sleeping | State::Courting => return None,
            State::Hunting | State::Stalking | State::Sneaking => return at(c.target_id),
            State::Besieging | State::LyingInWait if c.siege.left > 0.0 => return Some(c.siege.door),
            State::Irate | State::Duelling | State::Vendetta => return at(c.irate_at),
            // over its shoulder now and then
            State::Fleeing => return glance(2.6, 0.8).then_some((c.fx, c.fy)),
            State::Wary | State::Freezing | State::HoldingOut => return Some((c.fx, c.fy)),
            State::Defending | State::Mobbing => return None,
            State::SeekingMate => return at(c.target_id),
            _ => {}
        }
        let busy = matches!(c.state, State::Grazing | State::Drinking | State::Feeding | State::Fishing);
        // the neighbour it is making up its mind about
        if c.mind.stage != wary::Stage::None && (!busy || glance(2.4, 1.3)) {
            return at(Some(c.mind.of));
        }
        // a hunter in view holds its eye (an animal eating or drinking looks up at it now and then)
        if let Some(h) = self.sight_of(c).and_then(|s| s.hunters.as_ref()).and_then(|h| h.iter().min_by(|a, b| dist(c.x, c.y, a.x, a.y).partial_cmp(&dist(c.x, c.y, b.x, b.y)).unwrap())) {
            if !busy || glance(4.0, 1.4) {
                return Some((h.x, h.y));
            }
        }
        if matches!(c.state, State::Investigating | State::Answering) {
            return Some(c.heed_at);
        }
        // a cry it has just heard
        if c.unease > cries::LOOKS_UP && (!busy || glance(3.0, 1.6)) {
            return Some(c.unease_at);
        }
        if c.lure != Lure::None {
            return Some(c.curio);
        }
        // stopped to look before going down to drink, or on sentry: one side, then the other
        if c.pause_t > 0.0 || c.state == State::Sentry {
            let a = c.heading + if (self.time * 0.9 + own).sin() > 0.0 { 0.95 } else { -0.95 };
            return Some((c.x + a.cos() * 200.0, c.y + a.sin() * 200.0));
        }
        if busy {
            return None;
        }
        // an old enemy in sight
        if let Some(o) = c.ties.iter().filter(|b| matches!(b.tie, Tie::Attacker | Tie::Seen | Tie::Rival | Tie::Better | Tie::Quarry)).filter_map(|b| self.get(b.id)).find(|o| dist(c.x, c.y, o.x, o.y) < c.vision() * 0.8) {
            if glance(5.0, 3.0) {
                return Some((o.x, o.y));
            }
        }
        // a mother on the move looks back for the young one trailing furthest
        if !c.male && c.is_adult() && c.speed_now > 3.0 && glance(3.6, 1.2) {
            if let Some(y) = self.trailing_young(c) {
                return Some((y.x, y.y));
            }
        }
        // idle glances: at its mother, a companion, or whatever is moving nearby; mostly straight ahead
        let turn = ((c.id as u64).wrapping_mul(2_654_435_761).wrapping_add(((self.time + own) / 2.5) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) % 8;
        match turn {
            0 | 1 => at(c.mother_id().or(c.companion())).filter(|p| dist(c.x, c.y, p.0, p.1) < 500.0),
            2 => {
                let mut near = Vec::new();
                self.creature_grid.query(c.x, c.y, 260.0, &mut near);
                near.iter()
                    .filter_map(|&j| self.creatures.get(j as usize))
                    .filter(|o| o.alive && o.id != c.id && o.speed_now > 10.0 && self.view_share(c.x, c.y, o.x, o.y) > 0.0)
                    .map(|o| (o.x, o.y, dist(c.x, c.y, o.x, o.y), 260.0 * self.noticed(c, o)))
                    .filter(|o| o.2 < o.3)
                    .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap())
                    .map(|o| (o.0, o.1))
            }
            _ => None,
        }
    }

    /// Her young one furthest behind, 90 to 700 away.
    fn trailing_young(&self, c: &Creature) -> Option<&Creature> {
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, 700.0, &mut near);
        near.iter()
            .filter_map(|&j| self.creatures.get(j as usize))
            .filter(|o| o.alive && o.growth() < LEAVES_MOTHER && o.mother_id() == Some(c.id))
            .map(|o| (o, dist(c.x, c.y, o.x, o.y)))
            .filter(|o| o.1 > 90.0 && o.1 < 700.0)
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|o| o.0)
    }

    // ------------------------------------------------------------ why it is doing what it is doing

    /// "which attacked it 3 days ago", for an individual it has a history with ("" otherwise).
    fn history_with(&self, c: &Creature, id: u32) -> String {
        c.tie_to(id).map_or(String::new(), |b| match b.tie {
            Tie::Attacker => format!(", which bit it {}", ago(b.days)),
            Tie::Seen => format!(", which it saw attack its herd {}", ago(b.days)),
            Tie::Quarry => format!(", which hurt it {}", ago(b.days)),
            Tie::Rival => format!(", its rival since a clash {}", ago(b.days)),
            Tie::Better => format!(", which beat it {}", ago(b.days)),
            Tie::Mate => ", its mate".into(),
            Tie::Mother => ", its mother".into(),
            Tie::Companion | Tie::None => String::new(),
        })
    }

    /// The living animal nearest a point (within 160 of it), other than `c`: who a wary animal is minding.
    fn who_at(&self, c: &Creature, x: f32, y: f32) -> Option<&Creature> {
        let mut near = Vec::new();
        self.creature_grid.query(x, y, 160.0, &mut near);
        near.iter()
            .filter_map(|&j| self.creatures.get(j as usize))
            .filter(|o| o.alive && o.id != c.id && o.group.map_or(true, |g| Some(g) != c.group))
            .filter(|o| dist(x, y, o.x, o.y) < 160.0)
            .min_by(|a, b| dist(x, y, a.x, a.y).partial_cmp(&dist(x, y, b.x, b.y)).unwrap())
    }

    /// One plain sentence on why the animal is doing what it is doing, from the facts its choice was made
    /// on (empty when there is nothing to add to the name of the state). It reads the island and changes nothing.
    pub fn thought(&self, c: &Creature) -> String {
        let named = |id: u32| self.get(id).map(|o| self.name_of(o.id, o.sp));
        let foe = |id: Option<u32>| id.and_then(|id| named(id).map(|n| format!("{}{}", n, self.history_with(c, id))));
        let mum = self.mother_near(c);
        let pal = c.companion().and_then(|id| self.get(id)).filter(|o| dist(c.x, c.y, o.x, o.y) < 160.0 + c.radius()).map(|o| self.name_of(o.id, o.sp));
        if c.pause_t > 0.0 {
            return if in_danger(c, c.x, c.y) { "Stopping short of the water: it remembers danger here".into() } else { "Stopping to look before it goes down to drink".into() };
        }
        if c.lure != Lure::None && c.state == State::Wandering {
            let what = World::lure_name(c.lure);
            return if dist(c.x, c.y, c.curio.0, c.curio.1) <= 80.0 + c.radius() { format!("Curious: taking a look at {}", what) } else { format!("Curious: off to look at {}", what) };
        }
        if let Some(s) = self.minds_what(c) {
            return s;
        }
        match c.state {
            State::Vendetta => foe(c.irate_at).map_or("Fighting for its life".into(), |f| format!("Past caring about its wounds: fighting {}", f)),
            State::Fleeing => {
                let id = self.sight_of(c).and_then(|s| s.danger).and_then(|d| d.3).or_else(|| self.who_at(c, c.fx, c.fy).map(|o| o.id));
                foe(id).map_or("Running until it feels safe".into(), |f| format!("Running from {}", f))
            }
            State::Freezing => "Keeping dead still, trusting its cover".into(),
            State::HoldingOut => match self.sight_of(c).and_then(|s| s.danger).and_then(|d| d.3).and_then(named) {
                Some(n) => format!("{} is too big for the doorway: staying put", n),
                None => "Waiting to be sure the hunter has gone from the door".into(),
            },
            State::Sheltering => "Keeping dry until the rain stops".into(),
            State::Wary => match self.who_at(c, c.fx, c.fy) {
                Some(o) if c.tie_of(o.id, Tie::Better) > 0.0 => format!("Giving way to {}{}", self.name_of(o.id, o.sp), self.history_with(c, o.id)),
                Some(o) if c.is_phobic(o.sp) => format!("Keeping away from {}: it has learned to fear its kind", self.name_of(o.id, o.sp)),
                Some(o) if c.temper[NRV] > 0.0 && c.temper[NRV] <= 3.0 => format!("Nervous of {}{}", self.name_of(o.id, o.sp), self.history_with(c, o.id)),
                Some(o) => format!("Keeping its distance from {}{}", self.name_of(o.id, o.sp), self.history_with(c, o.id)),
                None => "Keeping its distance until it feels safe".into(),
            },
            State::Defending | State::Mobbing => {
                let id = self.sight_of(c).and_then(|s| s.danger).and_then(|d| d.3);
                foe(id).map_or("Facing the threat rather than running".into(), |f| format!("Facing up to {}", f))
            }
            State::Hunting | State::Stalking | State::Sneaking => match c.target_id.and_then(|id| self.get(id)) {
                Some(p) => {
                    let n = self.name_of(p.id, p.sp);
                    if c.committed_to == Some(p.id) {
                        format!("Has drawn blood on {} and means to finish it", n)
                    } else if c.tie_of(p.id, Tie::Quarry) > 0.0 {
                        format!("After {}{}", n, self.history_with(c, p.id))
                    } else if c.kills_by[p.sp] > 0 {
                        format!("After {}: it has killed {} of its kind", n, c.kills_by[p.sp])
                    } else {
                        format!("After {}", n)
                    }
                }
                None => "Hungry, and looking for prey".into(),
            },
            _ if self.under_tree(c.id) => match c.state {
                State::LyingInWait | State::Sneaking => "Hiding until the man comes down from his tree".into(),
                State::Fleeing => "Hurt from up in the tree: getting out of range".into(),
                State::Searching => "Walking off from the tree".into(),
                _ => "Its prey is up a tree and it can't get at him".into(),
            },
            State::Besieging => match named(c.target_id.unwrap_or(0)) {
                Some(n) => format!("{} is in there and it can't get in", n),
                None => "Its prey is in there and it can't get in".into(),
            },
            State::LyingInWait if c.siege.left > 0.0 => match named(c.target_id.unwrap_or(0)) {
                Some(n) => format!("Hidden, waiting for {} to come out", n),
                None => "Hidden, waiting for its prey to come out".into(),
            },
            State::LyingInWait if self.lies_in_wait_for_him(c) => "Spiteful: lying in wait for the man who got away".into(),
            State::LyingInWait | State::Ambushing => "Waiting for something to come close".into(),
            State::Investigating if self.tracks_him(c) => "Spiteful: following the tracks of the man who got away".into(),
            State::Investigating => "Heard something crying out: there may be a meal in it".into(),
            State::Answering => match named(c.heed_id) {
                Some(n) => format!("{}, its young, is crying out", n),
                None => "Its young is crying out".into(),
            },
            State::Searching => "Lost sight of its prey: checking where it last saw it".into(),
            State::TrackingBlood => "Following fresh blood".into(),
            State::TrackingHerd => "Following the scent of a herd".into(),
            State::Eyeing | State::Warning => "Keeping an eye on a neighbour".into(),
            State::Avenging => "It has a score to settle".into(),
            State::Irate => foe(c.irate_at).map_or("Too crowded for its liking".into(), |f| format!("Has had enough of {}", f)),
            State::Duelling => foe(c.irate_at).map_or("Fighting for its ground".into(), |f| format!("Fighting {} for its ground", f)),
            State::SeekingWater => {
                let dodged = self.nearest_water(c.x, c.y, false).map_or(false, |w| shuns(c, w.0, w.1) && dist(w.0, w.1, c.tx, c.ty) > 120.0);
                if dodged {
                    "Walking further to drink: it remembers danger at the nearest water".into()
                } else {
                    "Thirsty, and making for the nearest water".into()
                }
            }
            State::Drinking => pal.map_or(String::new(), |p| format!("Drinking, with {} close by", p)),
            State::SeekingMate | State::Courting => match c.target_id.and_then(|id| named(id).map(|n| (id, n))) {
                Some((id, n)) if c.tie_of(id, Tie::Mate) > 0.0 => format!("Going back to {}, its mate from before", n),
                Some((_, n)) => format!("Courting {}", n),
                None => "Being courted".into(),
            },
            State::GuardingNest => "Staying by its eggs".into(),
            State::Sentry => "Keeping watch while the others eat or sleep".into(),
            State::SeekingShelter => "Sleepy, and making for a sheltered spot".into(),
            State::Roused => match c.wakings {
                0 | 1 => "Something woke it; it is looking round".into(),
                n => format!("Awake again, for the {}{} time", n, match n { 2 => "nd", 3 => "rd", _ => "th" }),
            },
            State::Sleeping => {
                let awake = c.group.and_then(|g| self.groups.iter().find(|x| x.id == g)).map_or(0, |g| g.count.saturating_sub(g.asleep.max(1)));
                match awake {
                    0 => String::new(),
                    1 => "Asleep while one of its group stays awake".into(),
                    n => format!("Asleep while {} of its group stay awake", n),
                }
            }
            State::Resting => match (mum, pal) {
                (Some(m), _) if m.2 < 250.0 => "Resting near its mother".into(),
                (_, Some(p)) => format!("Resting beside {}, its companion", p),
                _ => "Tired, and taking a rest".into(),
            },
            State::CalmGrazing | State::Migrating | State::Wandering => {
                let moving = c.state == State::Migrating;
                if let Some(m) = mum {
                    return if m.2 < 250.0 { "Keeping close to its mother".into() } else { "Trying to catch up with its mother".into() };
                }
                if c.unease > cries::LOOKS_UP {
                    return "Nervous: it heard something cry out".into();
                }
                if c.straggling {
                    return "Fallen behind, and making its way back to the others".into();
                }
                match (pal, moving) {
                    (Some(p), false) => format!("At ease beside {}, its companion", p),
                    (Some(p), true) => format!("Moving on with the others, {} beside it", p),
                    (None, true) => "Moving on with the others".into(),
                    (None, false) if c.hunger > 70.0 && c.thirst > 60.0 => "Fed, watered and in no hurry".into(),
                    (None, false) => "Nothing pressing on its mind".into(),
                }
            }
            State::Grazing | State::Foraging => {
                if c.def().diet == Diet::Herb && in_danger(c, c.x, c.y) && c.hunger < desperate(c) && c.lean(NRV) > 0.3 {
                    "Steady enough to feed where it was once frightened".into()
                } else if c.hunger < 30.0 {
                    "Very hungry: food comes first".into()
                } else {
                    pal.map_or("Hungry, and after food".into(), |p| format!("Hungry; {} is close by", p))
                }
            }
            State::Feeding => "Eating its fill while it can".into(),
            State::Fishing => "Hungry, and fishing".into(),
            State::RaidingNest => "After an unguarded nest".into(),
            State::SnappingInsects | State::HuntingSmallGame => "Making do with small game".into(),
        }
    }

    /// Who the animal knows, one line each, strongest first.
    pub fn ties_text(&self, c: &Creature) -> Vec<String> {
        let mut v: Vec<&Bond> = c.ties.iter().filter(|b| b.tie != Tie::None && (b.tie != Tie::Companion || b.s >= TIE_FRIEND)).collect();
        v.sort_by(|a, b| b.s.partial_cmp(&a.s).unwrap());
        v.iter()
            .filter(|b| self.get(b.id).is_some())
            .map(|b| {
                let n = self.name_of(b.id, b.sp as usize);
                match b.tie {
                    Tie::Mother => format!("Mother: {}", n),
                    Tie::Mate => format!("Mate: {}", n),
                    Tie::Companion => format!("Companion: {}", n),
                    Tie::Attacker => format!("Bitten by {} {}", n, ago(b.days)),
                    Tie::Seen => format!("Saw {} attack {}", n, ago(b.days)),
                    Tie::Quarry => format!("Hurt by {} {}", n, ago(b.days)),
                    Tie::Rival => format!("Rival: {} ({})", n, ago(b.days)),
                    Tie::Better => format!("Gives way to {} (lost {})", n, ago(b.days)),
                    Tie::None => String::new(),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn animal(w: &mut World, sp: usize, int: f32) -> Creature {
        let mut c = w.new_creature(sp, 0.0, 0.0, 1.0, false, false);
        c.age = c.def().growth_s() * 1.1;
        c.stats = [5.0, 5.0, 5.0, int, 5.0, 5.0];
        c.health = c.max_health();
        c
    }

    #[test]
    fn remembers_which_hunter_bit_it_and_forgets_in_time() {
        let mut w = World::new(1);
        let (mut prey, hunter, other) = (animal(&mut w, PARA, 5.0), animal(&mut w, TREX, 5.0), animal(&mut w, TREX, 5.0));
        learn_blow(&mut prey, &hunter);
        assert!(prey.tie_of(hunter.id, Tie::Attacker) > 0.0);
        assert_eq!(prey.tie_of(other.id, Tie::Attacker), 0.0);
        for _ in 0..TIE_BITE as usize {
            fade_ties(&mut prey);
        }
        assert!(prey.tie_to(hunter.id).is_none());
    }

    #[test]
    fn a_dull_animal_keeps_fewer_in_mind_and_never_drops_its_mother() {
        let mut w = World::new(1);
        let mut c = animal(&mut w, DRYO, 2.0);
        learn(&mut c, 9001, DRYO, Tie::Mother, TIE_MAX);
        for id in 9002..9010 {
            learn(&mut c, id, TREX, Tie::Attacker, TIE_BLOW);
        }
        assert_eq!(c.ties.iter().filter(|b| b.tie != Tie::None).count(), 2);
        assert_eq!(c.mother_id(), Some(9001));
        assert!(c.tie_of(9009, Tie::Attacker) > 0.0);
    }

    #[test]
    fn looking_at_an_animal_changes_nothing() {
        let (mut a, mut b) = (World::new(3), World::new(3));
        for _ in 0..240 {
            a.step(DT);
            b.step(DT);
            for c in &a.creatures {
                let _ = (a.thought(c), a.attention(c), a.ties_text(c));
            }
        }
        assert_eq!(a.creatures.len(), b.creatures.len());
        assert!(a.creatures.iter().zip(&b.creatures).all(|(p, q)| p.id == q.id && p.x == q.x && p.health == q.health));
    }
}
