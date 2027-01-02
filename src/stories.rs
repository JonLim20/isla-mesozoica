// The animals' life stories (Jon, 24 Dec 2026): what has happened to each animal, the moments on the island
// worth telling, the stories told each dawn, and who is worth noticing when paths cross.
//
// All of it only watches. Nothing here changes an animal, rolls the island's dice or is read by any animal's
// choices, so an island runs exactly the same with its stories as without them. The rest of the simulation
// drops a note in the inbox where something happens (a blow, a kill, a clutch); everything else is noticed by
// looking the animals over once a second. Forecast copies of the island (`quiet`) keep no stories.

use super::*;

/// No animal (ids start at 1).
pub const NOBODY: u32 = 0;
/// Moments kept per life, lives of the dead kept, tales kept for the dawn, and dawns kept.
const MOMENTS: usize = 40;
const DEAD_KEPT: usize = 300;
const DEAD_FRESH: usize = 80;
const TALES: usize = 1200;
const DAWNS: usize = 7;
/// A tale this strong is worth a nudge while it happens.
pub const NUDGE: f32 = 52.0;
/// A past this remarkable is worth telling when paths cross.
pub const REMARKABLE: f32 = 60.0;
/// A hunt is over when the hunter hasn't pressed it for this long.
const HUNT_OVER: f32 = 15.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kind {
    Founder,
    /// Already grown when its story began to be kept (an island from before there were stories).
    Unknown,
    Hatched,
    Ashore,
    Grown,
    Elder,
    /// Laid (or fathered) a clutch of `n` with `who`.
    Clutch,
    /// The same when hardly any of its kind are left (`m` living).
    Hope,
    /// `n` young hatched, with `who`.
    Young,
    EggStolen,
    LostYoung,
    /// Lost its mother, mate or companion `who` (to `who2`, if a killer is known).
    LostMother,
    LostMate,
    LostFriend,
    Friend,
    /// Outran the hunter `who`, never bitten.
    Outran,
    /// Got away from the hunter `who` after `n` bites, down to `m` percent of its health.
    Escaped,
    /// Sat in shelter until the hunter `who` gave up.
    HeldOut,
    /// `who` drove off `who2`, which was after it.
    Saved,
    /// Drove off the hunter `who` (that was after `who2`).
    DroveOff,
    FirstKill,
    /// Brought down `who`, `n` tenths of its own weight, with `m` of its pack beside it.
    BigKill,
    /// Its `n`th kill, `who`.
    KillCount,
    /// Killed the hunter `who` that came for it.
    KilledFoe,
    KilledRival,
    BeatRival,
    LostGround,
    /// Turned on `who` to fight to the death.
    Vendetta,
    BrokeLeg,
    LegMended,
    Lame,
    LostEye,
    Blinded,
    LostLimb,
    /// Learned to fear the kind `sp`.
    Fears,
    NearStarved,
    NearThirst,
    LastOfKind,
    LastPair,
    LastPack,
    Died,
    /// Died, the last of its kind.
    Extinct,
    /// A spiteful animal (spite.rs) that the spy got away from: into a rage, for the `n`th time, and along his footprints.
    Rage,
    /// It came up with him again.
    RageMet,
    /// It let him go, for the reason `n` (`LET_GO`).
    RageOver,
    /// It killed him.
    RageKilled,
    /// It set out on the trail of its enemy `who` (grudge.rs).
    Grudge,
}

/// Why a spiteful animal let the spy go.
pub const LET_GO: [&str; 9] = ["hunger", "hurt", "far", "pack", "mightier", "trail", "other", "gone", "robbed"];

impl Kind {
    /// The sound of its nudge.
    pub fn sound(self) -> &'static str {
        match self {
            Kind::Hope | Kind::Young | Kind::Clutch => "story_birth",
            Kind::RageKilled | Kind::Died | Kind::Extinct | Kind::Escaped | Kind::KilledFoe | Kind::KilledRival | Kind::BigKill | Kind::LostGround => "story_danger",
            _ => "story_nudge",
        }
    }
}

/// Something that happened to an animal.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Moment {
    pub t: f32,
    pub kind: Kind,
    pub who: u32,
    pub sp: u8,
    pub who2: u32,
    pub sp2: u8,
    pub n: u16,
    pub m: u16,
    pub x: f32,
    pub y: f32,
}

impl Moment {
    fn new(kind: Kind) -> Moment {
        Moment { t: 0.0, kind, who: NOBODY, sp: 0, who2: NOBODY, sp2: 0, n: 0, m: 0, x: 0.0, y: 0.0 }
    }
    fn with(mut self, who: u32, sp: usize) -> Moment {
        self.who = who;
        self.sp = sp as u8;
        self
    }
    fn and(mut self, who: u32, sp: usize) -> Moment {
        self.who2 = who;
        self.sp2 = sp as u8;
        self
    }
    fn count(mut self, n: usize, m: usize) -> Moment {
        self.n = n.min(u16::MAX as usize) as u16;
        self.m = m.min(u16::MAX as usize) as u16;
        self
    }
}

/// How a life ended.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct End {
    pub t: f32,
    /// Index into `ENDS`.
    pub cause: u8,
    pub by: u32,
    pub by_sp: u8,
    pub x: f32,
    pub y: f32,
    pub kills: u32,
}

impl End {
    /// Whether the spy killed it.
    pub fn by_spy(&self) -> bool {
        self.cause as usize > OTHER
    }
}

/// (the spy's own ways of killing come after "other", so that the places of the older ones hold in old saves)
const OTHER: usize = 8;
const ENDS: [&str; 15] = ["predation", "starvation", "thirst", "wounds", "old age", "a rival T. rex", "killed by its prey", "a fight to the death", "other", "gunshot", "arrow", "machete", "smoke", "fire", "burns"];

/// What was last seen of an animal, to notice what has changed.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
struct Last {
    grown: bool,
    elder: bool,
    leg: bool,
    lame: bool,
    limb: bool,
    eyes: u8,
    hungry: bool,
    dry: bool,
    friend: u32,
    friends: u8,
    fears: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Life {
    pub id: u32,
    pub sp: u8,
    pub male: bool,
    /// When it hatched, by the island's clock (before 0 for the founders).
    pub born: f32,
    pub generation: u32,
    pub mother: u32,
    pub father: u32,
    pub young: Vec<u32>,
    pub lost_young: u16,
    /// Hunts it has come through bitten, and unbitten.
    pub escapes: u16,
    pub outran: u16,
    pub drove_off: u16,
    pub kills: u32,
    pub moments: Vec<Moment>,
    pub end: Option<End>,
    last: Last,
}

/// A life looked back on: who it was, what stood out, whom it leaves, and what happened when.
#[derive(Default)]
pub struct Obituary {
    pub sort: String,
    pub life: String,
    pub left: String,
    pub lines: Vec<(f32, String)>,
}

/// Something worth telling: what happened, to whom, and how much it matters (0-100+).
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Tale {
    pub id: u32,
    pub score: f32,
    pub what: Moment,
}

/// One of the stories told at dawn.
#[derive(Clone, Serialize, Deserialize)]
pub struct Told {
    pub id: u32,
    pub sp: u8,
    pub title: String,
    pub text: String,
    /// The others in it, to go to.
    pub others: Vec<(u32, u8)>,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Dawn {
    pub day: u32,
    pub told: Vec<Told>,
}

/// A hunt under way, from the hunted animal's side.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Hunt {
    by: u32,
    by_sp: u8,
    start: f32,
    last: f32,
    /// The closest the hunter came, beyond touching.
    gap: f32,
    bites: u16,
    /// Its lowest health, in percent.
    low: f32,
    held: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Stories {
    started: bool,
    pub lives: IdMap<Life>,
    pub tales: VecDeque<Tale>,
    pub dawns: VecDeque<Dawn>,
    /// No nudges while things happen: everything waits for dawn.
    pub hush: bool,
    hunts: IdMap<Hunt>,
    /// Nest number -> father.
    fathers: IdMap<u32>,
    /// Who killed whom, this step.
    killers: Vec<(u32, u32, u8)>,
    inbox: Vec<(u32, Moment, f32)>,
    looked: f32,
    /// The most of each kind there have been since "the last of its kind" was last told, and the most packs.
    most: Vec<u32>,
    most_packs: Vec<u32>,
    /// The day whose dawn was last told.
    dawn_day: u32,
}

/// How much a moment matters by its kind alone (tales add the circumstances).
fn weight(k: Kind) -> f32 {
    match k {
        Kind::Founder | Kind::Unknown | Kind::Hatched | Kind::Ashore => 1000.0,
        Kind::Died | Kind::Extinct => 900.0,
        Kind::LastOfKind | Kind::LastPair | Kind::LastPack | Kind::Hope => 90.0,
        Kind::KilledFoe | Kind::KilledRival | Kind::LostGround => 70.0,
        Kind::Saved | Kind::LostLimb | Kind::Blinded | Kind::LostEye | Kind::Lame | Kind::BeatRival => 60.0,
        Kind::LostMother | Kind::LostMate | Kind::Escaped | Kind::BigKill => 50.0,
        Kind::FirstKill | Kind::BrokeLeg | Kind::KillCount | Kind::HeldOut | Kind::LostFriend => 40.0,
        Kind::Grown | Kind::Elder | Kind::Young | Kind::DroveOff | Kind::LegMended => 35.0,
        Kind::NearStarved | Kind::NearThirst | Kind::LostYoung | Kind::EggStolen => 25.0,
        Kind::RageKilled => 95.0,
        Kind::Rage | Kind::RageMet | Kind::RageOver | Kind::Grudge => 65.0,
        Kind::Clutch | Kind::Friend | Kind::Vendetta | Kind::Fears | Kind::Outran => 15.0,
    }
}

/// Moments of these kinds that follow one another are told as one.
fn runs_on(k: Kind) -> bool {
    matches!(k, Kind::Outran | Kind::LostYoung | Kind::EggStolen | Kind::DroveOff)
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {}", one) } else { format!("{} {}", n, many) }
}

fn nth(n: usize) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{}{}", n, end)
}

fn times(n: usize) -> String {
    match n {
        1 => "once".into(),
        2 => "twice".into(),
        n => format!("{} times", n),
    }
}

/// "an Oviraptor", "a Dryosaurus"; words that start with a vowel sound here all start with a vowel but U.
pub fn a_an(s: &str) -> String {
    format!("{} {}", if s.starts_with(['A', 'E', 'I', 'O', 'a', 'e', 'i', 'o']) { "an" } else { "a" }, s)
}

/// (he, him, his) or (she, her, her).
fn pronouns(male: bool) -> (&'static str, &'static str, &'static str) {
    if male { ("he", "him", "his") } else { ("she", "her", "her") }
}

/// The day and the clock at `t`: "Day 3, 14:20".
pub fn when(t: f32) -> String {
    let (d, h) = day_clock(t);
    format!("Day {}, {}", d, h)
}

fn day_clock(t: f32) -> (u32, String) {
    // (the same reckoning as World::day and the clock in the top bar: a day starts at 06:00)
    let h = ((t / DAY_SECONDS).rem_euclid(1.0) * 24.0 + 6.0) % 24.0;
    ((t.max(0.0) / DAY_SECONDS) as u32 + 1, format!("{:02}:{:02}", h as u32, (h.fract() * 60.0) as u32))
}

impl Life {
    fn of(c: &Creature, now: f32) -> Life {
        let mut last = Last { friend: c.companion().unwrap_or(NOBODY), fears: 0, ..Default::default() };
        last.see(c);
        Life {
            id: c.id,
            sp: c.sp as u8,
            male: c.male,
            born: now - c.age,
            generation: c.generation,
            mother: c.mother_id().unwrap_or(NOBODY),
            father: NOBODY,
            young: Vec::new(),
            lost_young: 0,
            escapes: 0,
            outran: 0,
            drove_off: 0,
            kills: c.total_kills(),
            moments: Vec::new(),
            end: None,
            last,
        }
    }

    fn add(&mut self, m: Moment) {
        if let Some(p) = self.moments.last_mut() {
            if p.kind == m.kind && runs_on(m.kind) {
                p.n += m.n.max(1);
                *p = Moment { n: p.n, ..m };
                return;
            }
        }
        // (the same thing with the same animal within a minute and a half is one event, not two)
        if self.moments.iter().rev().take(4).any(|p| p.kind == m.kind && p.who == m.who && m.t - p.t < 90.0) {
            return;
        }
        if m.kind == Kind::Young {
            // the clutch has hatched: one line tells both
            if let Some(k) = self.moments.iter().position(|p| p.kind == Kind::Clutch && p.who == m.who) {
                self.moments.remove(k);
            }
        }
        if matches!(m.kind, Kind::KilledFoe | Kind::KilledRival | Kind::Died | Kind::Extinct) {
            // (the end of a fight to the death tells of its start too)
            if let Some(k) = self.moments.iter().rposition(|p| p.kind == Kind::Vendetta && p.who == m.who && m.t - p.t < 120.0) {
                self.moments.remove(k);
            }
        }
        self.moments.push(m);
        if self.moments.len() > MOMENTS {
            let k = (0..self.moments.len() - 1).min_by(|&a, &b| weight(self.moments[a].kind).partial_cmp(&weight(self.moments[b].kind)).unwrap()).unwrap();
            self.moments.remove(k);
        }
    }

    /// Those it has had a clutch with, the latest first.
    pub fn mates(&self) -> Vec<u32> {
        let mut v = Vec::new();
        for m in self.moments.iter().rev().filter(|m| matches!(m.kind, Kind::Clutch | Kind::Hope | Kind::Young) && m.who != NOBODY) {
            if !v.contains(&m.who) {
                v.push(m.who);
            }
        }
        v
    }

    /// When the spy last got away from it, and it went after him.
    pub fn raged_at(&self) -> Option<f32> {
        self.moments.iter().rev().find(|m| m.kind == Kind::Rage).map(|m| m.t)
    }

    /// Whether it was in a rage at the spy at `t`: he had got away from it, or it had just come up with him, and it hadn't let him go.
    fn raging(&self, t: f32) -> bool {
        self.moments.iter().rev().find(|m| m.t <= t && matches!(m.kind, Kind::Rage | Kind::RageMet | Kind::RageOver | Kind::RageKilled)).map_or(false, |m| matches!(m.kind, Kind::Rage | Kind::RageMet))
    }

    fn has(&self, k: Kind) -> bool {
        self.moments.iter().any(|m| m.kind == k)
    }
    /// Adult or not when it died, or now.
    fn age_at(&self, now: f32) -> f32 {
        (self.end.map_or(now, |e| e.t) - self.born).max(0.0)
    }
}

impl Last {
    /// Takes note of how the animal is, without comment.
    fn see(&mut self, c: &Creature) {
        self.grown = c.growth() >= 1.0;
        self.elder = c.is_elder();
        self.leg = c.broken_leg > 0.0;
        self.lame = c.lame;
        self.limb = c.lost_limb;
        self.eyes = c.eyes_lost;
        self.fears = fears_of(c);
    }
}

fn fears_of(c: &Creature) -> u32 {
    (0..NSP).filter(|&sp| c.is_phobic(sp)).fold(0, |f, sp| f | 1 << sp)
}

/// Notes dropped by the simulation where things happen.
impl Stories {
    fn note(&mut self, id: u32, m: Moment, score: f32) {
        self.inbox.push((id, m, score));
    }

    /// A hunter's blow has landed on `v`.
    pub(super) fn blow(&mut self, now: f32, v: &Creature, by: u32, by_sp: usize) {
        let h = self.hunts.entry(v.id).or_insert(Hunt { by, by_sp: by_sp as u8, start: now, last: now, gap: 0.0, bites: 0, low: 100.0, held: false });
        h.by = by;
        h.by_sp = by_sp as u8;
        h.last = now;
        h.gap = 0.0;
        h.bites += 1;
        h.low = h.low.min(v.health / v.max_health() * 100.0).max(1.0);
    }

    /// `c` has killed `v`.
    pub(super) fn kill(&mut self, c: &Creature, v: &Creature) {
        self.killers.push((v.id, c.id, c.sp as u8));
        let m = |k| Moment::new(k).with(v.id, v.sp);
        // (a hunt that ends with the hunter dead is no narrow escape)
        self.hunts.retain(|_, h| h.by != v.id);
        if c.sp == v.sp || !c.is_carn() && !v.is_carn() {
            self.note(c.id, m(Kind::KilledRival), if c.sp == TREX { 90.0 } else if c.is_carn() { 48.0 } else { 40.0 });
            return;
        }
        if !c.is_carn() && v.is_carn() {
            self.note(c.id, m(Kind::KilledFoe), if v.sp == TREX { 90.0 } else { 45.0 + 8.0 * (v.mass() / c.mass()).min(3.0) });
            return;
        }
        let n = c.total_kills() as usize;
        let ratio = v.mass() / c.mass().max(0.1);
        if ratio >= 1.5 {
            self.note(c.id, m(Kind::BigKill).count((ratio * 10.0) as usize, 0), 22.0 + 4.0 * ratio.min(6.0));
        } else if n == 1 {
            self.note(c.id, m(Kind::FirstKill), 20.0);
        } else if matches!(n, 10 | 25 | 50 | 100 | 200) {
            self.note(c.id, m(Kind::KillCount).count(n, 0), 25.0 + (n as f32).sqrt() * 2.0);
        }
    }

    /// `c` has driven the hunter `q` off, which was after `prey`.
    pub(super) fn drove(&mut self, c: &Creature, q: &Creature, prey: Option<u32>) {
        let prey = prey.filter(|&p| p != c.id).unwrap_or(NOBODY);
        let odds = (q.might() / c.might().max(0.1)).min(4.0);
        self.note(c.id, Moment::new(Kind::DroveOff).with(q.id, q.sp).and(prey, c.sp).count(1, 0), 22.0 + 8.0 * odds);
        if prey != NOBODY {
            self.note(prey, Moment::new(Kind::Saved).with(c.id, c.sp).and(q.id, q.sp), 38.0 + 6.0 * odds);
        }
    }

    /// What a spiteful animal's rage at the spy has come to.
    pub(super) fn rage(&mut self, id: u32, kind: Kind, why: &str) {
        let n = match kind {
            Kind::Rage => 1 + self.lives.get(&id).map_or(0, |l| l.moments.iter().filter(|m| m.kind == Kind::Rage).count()),
            _ => LET_GO.iter().position(|w| *w == why).unwrap_or(6),
        };
        self.note(id, Moment::new(kind).count(n, 0), if kind == Kind::RageKilled { 95.0 } else { 45.0 });
    }

    /// `id` has set out on the trail of its enemy.
    pub(super) fn grudge(&mut self, id: u32, o: &Creature) {
        self.note(id, Moment::new(Kind::Grudge).with(o.id, o.sp), 40.0);
    }

    pub(super) fn turned(&mut self, id: u32, foe: u32, foe_sp: usize) {
        self.note(id, Moment::new(Kind::Vendetta).with(foe, foe_sp), 24.0);
    }

    /// `c` has run from its rival `o`.
    pub(super) fn ground_lost(&mut self, c: &Creature, o: &Creature) {
        self.note(c.id, Moment::new(Kind::LostGround).with(o.id, o.sp), if c.is_elder() { 85.0 } else { 55.0 });
        self.note(o.id, Moment::new(Kind::BeatRival).with(c.id, c.sp), 30.0);
    }

    pub(super) fn clutch(&mut self, nest: u32, father: &Creature, mother: &Creature, eggs: usize, living: usize) {
        self.fathers.insert(nest, father.id);
        let (k, score) = if living <= 6 { (Kind::Hope, 95.0 - 3.0 * living as f32) } else { (Kind::Clutch, 6.0) };
        self.note(mother.id, Moment::new(k).with(father.id, father.sp).count(eggs, living), score);
        self.note(father.id, Moment::new(k).with(mother.id, mother.sp).count(eggs, living), 0.0);
    }

    pub(super) fn egg_stolen(&mut self, mother: u32, by: &Creature) {
        self.note(mother, Moment::new(Kind::EggStolen).with(by.id, by.sp).count(1, 0), 16.0);
    }

    pub(super) fn hatched(&mut self, now: f32, n: &Nest, young: &Creature) {
        let father = self.fathers.get(&n.id).copied().unwrap_or(NOBODY);
        let mut l = Life::of(young, now);
        l.mother = n.mother;
        l.father = father;
        l.moments.push(Moment { t: now, x: young.x, y: young.y, ..Moment::new(Kind::Hatched).with(n.mother, n.sp).and(father, n.sp) });
        self.lives.insert(young.id, l);
        for p in [n.mother, father] {
            if let Some(l) = self.lives.get_mut(&p) {
                l.young.push(young.id);
            }
        }
    }

    /// The whole clutch is out.
    pub(super) fn clutch_out(&mut self, n: &Nest, living: usize) {
        let father = self.fathers.remove(&n.id).unwrap_or(NOBODY);
        let score = if living <= 12 { 70.0 - 2.0 * living as f32 } else { 12.0 + n.eggs as f32 };
        self.note(n.mother, Moment::new(Kind::Young).with(father, n.sp).count(n.eggs, 0), score);
        if father != NOBODY {
            self.note(father, Moment::new(Kind::Young).with(n.mother, n.sp).count(n.eggs, 0), 0.0);
        }
    }

    pub(super) fn ashore(&mut self, now: f32, c: &Creature) {
        let mut l = Life::of(c, now);
        l.moments.push(Moment { t: now, x: c.x, y: c.y, ..Moment::new(Kind::Ashore) });
        self.lives.insert(c.id, l);
    }
}

impl World {
    /// The stories' turn, at the end of every step (just before the dead are cleared away).
    pub(super) fn tell_stories(&mut self) {
        let mut s = std::mem::take(&mut self.stories);
        if self.quiet {
            // (a forecast: nobody is there to be told)
            return;
        }
        self.keep_stories(&mut s);
        self.stories = s;
    }

    fn keep_stories(&self, s: &mut Stories) {
        if !s.started {
            s.started = true;
            s.looked = self.time;
            s.most = vec![0; NSP];
            s.most_packs = vec![0; NSP];
            s.dawn_day = self.day();
            let new = self.time < DAY_SECONDS * 0.1 + 5.0;
            for c in &self.creatures {
                if !s.lives.contains_key(&c.id) {
                    let mut l = Life::of(c, self.time);
                    l.moments.push(Moment { t: self.time, x: c.x, y: c.y, ..Moment::new(if new { Kind::Founder } else { Kind::Unknown }) });
                    s.lives.insert(c.id, l);
                }
            }
        }
        for (id, m, score) in std::mem::take(&mut s.inbox) {
            self.record(s, id, m, score);
        }
        if self.creatures.iter().any(|c| !c.alive) {
            self.bury(s);
        }
        s.killers.clear();
        if self.time - s.looked >= 1.0 {
            s.looked = self.time;
            self.look_over(s);
        }
        let day = self.day();
        if day != s.dawn_day {
            s.dawn_day = day;
            self.dawn(s, day);
        }
    }

    /// Puts a moment in an animal's life, and among the tales if it is worth telling.
    fn record(&self, s: &mut Stories, id: u32, mut m: Moment, mut score: f32) {
        m.t = self.time;
        let own = self.get(id);
        if let Some(c) = own {
            m.x = c.x;
            m.y = c.y;
        }
        if let (Kind::BigKill, Some(c)) = (m.kind, own) {
            m.m = self.creatures.iter().filter(|o| o.alive && o.id != id && c.group.is_some() && o.group == c.group && dist(o.x, o.y, c.x, c.y) < 400.0).count() as u16;
        }
        let Some(l) = s.lives.get_mut(&id) else { return };
        match m.kind {
            Kind::Outran => l.outran += 1,
            Kind::Escaped => l.escapes += 1,
            Kind::DroveOff => l.drove_off += 1,
            Kind::LostYoung => l.lost_young += 1,
            _ => {}
        }
        l.add(m);
        // (animals the person has named or bookmarked matter more)
        if self.names.contains_key(&id) || self.is_bookmarked(id) {
            score *= 1.6;
        }
        if score >= 15.0 {
            s.tales.push_back(Tale { id, score, what: m });
            if s.tales.len() > TALES {
                s.tales.pop_front();
            }
        }
    }

    /// The deaths of this step.
    fn bury(&self, s: &mut Stories) {
        let mut left = [0usize; NSP];
        for c in self.creatures.iter().filter(|c| c.alive) {
            left[c.sp] += 1;
        }
        let mut gone = [false; NSP];
        for d in self.creatures.iter().filter(|c| !c.alive) {
            let killer = s.killers.iter().find(|k| k.0 == d.id).map(|k| (k.1, k.2));
            // (one that dies of its wounds owes them to the hunter that was last at it)
            let hunt = s.hunts.remove(&d.id);
            let by = killer.or_else(|| hunt.filter(|h| d.cause == "wounds" && h.bites > 0).map(|h| (h.by, h.by_sp)));
            let (by, by_sp) = by.unwrap_or((NOBODY, 0));
            let cause = ENDS.iter().position(|&e| e == d.cause).unwrap_or(OTHER) as u8;
            let last = left[d.sp] == 0 && !gone[d.sp];
            gone[d.sp] = true;
            // how much its past makes of its death
            let past = self.past(s, d.id).first().map_or(0.0, |p| p.0);
            let mut score: f32 = if d.growth() < 1.0 { 8.0 } else { 14.0 + past * 0.5 };
            if self.names.contains_key(&d.id) || self.is_bookmarked(d.id) {
                score = score.max(60.0); // (x1.6 for an animal the person knows)
            }
            if last {
                score = 110.0;
            }
            if let Some(l) = s.lives.get_mut(&d.id) {
                l.kills = d.total_kills();
                l.end = Some(End { t: self.time, cause, by, by_sp, x: d.x, y: d.y, kills: d.total_kills() });
            }
            self.record(s, d.id, Moment::new(if last { Kind::Extinct } else { Kind::Died }).with(by, by_sp as usize).count(cause as usize, 0), score);
            // those it leaves behind
            for o in self.creatures.iter().filter(|o| o.alive && o.sp == d.sp) {
                let Some(b) = o.tie_to(d.id) else { continue };
                let (k, score) = match b.tie {
                    Tie::Mother if o.growth() < 1.0 => (Kind::LostMother, 28.0),
                    Tie::Mate => (Kind::LostMate, 20.0),
                    Tie::Companion if b.s >= 12.0 => (Kind::LostFriend, 16.0),
                    _ => continue,
                };
                self.record(s, o.id, Moment::new(k).with(d.id, d.sp).and(by, by_sp as usize), score);
            }
            if d.growth() < 1.0 {
                if let Some(m) = s.lives.get(&d.id).map(|l| l.mother).filter(|&m| self.get(m).is_some()) {
                    self.record(s, m, Moment::new(Kind::LostYoung).with(d.id, d.sp).and(by, by_sp as usize).count(1, 0), 14.0);
                }
            }
        }
        // a kind down to its last one or two
        for sp in (0..NSP).filter(|&sp| gone[sp]) {
            if s.most[sp] < 3 || left[sp] == 0 || left[sp] > 2 {
                continue;
            }
            let rest: Vec<&Creature> = self.creatures.iter().filter(|c| c.alive && c.sp == sp).collect();
            if rest.len() == 1 {
                s.most[sp] = 1;
                self.record(s, rest[0].id, Moment::new(Kind::LastOfKind), 98.0);
            } else if rest[0].male != rest[1].male && rest.iter().all(|c| c.is_adult()) {
                let (f, m) = if rest[0].male { (rest[1], rest[0]) } else { (rest[0], rest[1]) };
                self.record(s, f.id, Moment::new(Kind::LastPair).with(m.id, m.sp), 88.0);
            }
        }
        self.forget(s);
    }

    /// Lets go of the least remarkable of the long dead.
    fn forget(&self, s: &mut Stories) {
        let mut dead: Vec<(f32, u32)> = s.lives.values().filter_map(|l| l.end.map(|e| (e.t, l.id))).collect();
        if dead.len() <= DEAD_KEPT + 40 {
            return;
        }
        dead.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut old: Vec<(f32, u32)> = dead[DEAD_FRESH..]
            .iter()
            .filter(|d| !self.names.contains_key(&d.1) && !self.is_bookmarked(d.1))
            .map(|d| (self.past(s, d.1).iter().map(|p| p.0).sum(), d.1))
            .collect();
        old.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for d in old.iter().take(dead.len() - DEAD_KEPT) {
            s.lives.remove(&d.1);
        }
    }

    /// Once a second: hunts under way, and what has changed about each animal.
    fn look_over(&self, s: &mut Stories) {
        let now = self.time;
        for c in self.creatures.iter().filter(|c| c.alive) {
            // hunts
            if matches!(c.state, State::Hunting | State::Vendetta | State::Besieging) || c.state == State::LyingInWait && c.siege.left > 0.0 {
                let id = if c.state == State::Vendetta { c.irate_at } else { c.target_id };
                if let Some(p) = id.and_then(|id| self.get(id)).filter(|p| p.alive && c.is_carn() && !p.is_carn()) {
                    let gap = dist(c.x, c.y, p.x, p.y) - c.radius() - p.radius();
                    let siege = c.state != State::Hunting && c.state != State::Vendetta;
                    if gap < 260.0 || siege {
                        let h = s.hunts.entry(p.id).or_insert(Hunt { by: c.id, by_sp: c.sp as u8, start: now, last: now, gap, bites: 0, low: 100.0, held: false });
                        h.last = now;
                        h.held |= siege;
                        if gap < h.gap {
                            h.gap = gap;
                            if h.bites == 0 {
                                h.by = c.id;
                                h.by_sp = c.sp as u8;
                            }
                        }
                    }
                }
            }
            let Some(l) = s.lives.get_mut(&c.id) else { continue };
            l.kills = c.total_kills();
            let was = l.last;
            l.last.see(c);
            l.last.hungry = c.hunger < 8.0 || was.hungry && c.hunger < 50.0;
            l.last.dry = c.thirst < 8.0 || was.dry && c.thirst < 60.0;
            let mut news: Vec<(Moment, f32)> = Vec::new();
            let mut say = |k: Kind, score: f32| news.push((Moment::new(k), score));
            if l.last.grown && !was.grown {
                say(Kind::Grown, 5.0);
            }
            if l.last.elder && !was.elder {
                say(Kind::Elder, 10.0);
            }
            if was.hungry && !l.last.hungry {
                say(Kind::NearStarved, 24.0);
            }
            if was.dry && !l.last.dry {
                say(Kind::NearThirst, 24.0);
            }
            if l.last.lame && !was.lame {
                say(Kind::Lame, 26.0);
            } else if was.leg && !l.last.leg {
                say(Kind::LegMended, 26.0);
            }
            let by = s.hunts.get(&c.id).filter(|h| h.bites > 0).map_or((NOBODY, 0), |h| (h.by, h.by_sp as usize));
            let mut hurt = |k: Kind, score: f32| news.push((Moment::new(k).with(by.0, by.1), score));
            if l.last.leg && !was.leg {
                hurt(Kind::BrokeLeg, 20.0);
            }
            if l.last.eyes > was.eyes {
                if l.last.eyes == 2 { hurt(Kind::Blinded, 45.0) } else { hurt(Kind::LostEye, 30.0) }
            }
            if l.last.limb && !was.limb {
                hurt(Kind::LostLimb, 34.0);
            }
            let new = l.last.fears & !was.fears;
            if new != 0 {
                news.push((Moment::new(Kind::Fears).with(NOBODY, new.trailing_zeros() as usize), 8.0));
            }
            // a companion of some days' standing (the first few it ever has)
            if was.friends < 2 {
                if let Some(b) = c.companion().and_then(|id| c.tie_to(id)).filter(|b| b.s >= 18.0 && b.id != was.friend) {
                    l.last.friend = b.id;
                    if b.id != l.mother {
                        l.last.friends += 1;
                        news.push((Moment::new(Kind::Friend).with(b.id, b.sp as usize), 10.0));
                    }
                }
            }
            for (m, score) in news {
                self.record(s, c.id, m, score);
            }
        }
        // hunts that have come to nothing
        let mut over: Vec<(u32, Hunt)> = s.hunts.iter().filter(|(_, h)| now - h.last > HUNT_OVER).map(|(id, h)| (*id, *h)).collect();
        over.sort_by_key(|o| o.0);
        for (id, h) in over {
            s.hunts.remove(&id);
            let Some(v) = self.get(id).filter(|v| v.alive) else { continue };
            let m = |k| Moment::new(k).with(h.by, h.by_sp as usize);
            let small = if v.growth() < 1.0 { 8.0 } else { 0.0 };
            if self.get(h.by).is_none() {
                continue;
            }
            if h.bites > 0 {
                self.record(s, id, m(Kind::Escaped).count(h.bites as usize, h.low as usize), 20.0 + small + 3.0 * h.bites.min(6) as f32 + 0.32 * (100.0 - h.low));
            } else if h.held {
                self.record(s, id, m(Kind::HeldOut), 42.0 + small);
            } else if h.gap < 40.0 && h.last - h.start >= 3.0 {
                self.record(s, id, m(Kind::Outran).count(1, 0), 14.0 + small);
            }
        }
        for sp in 0..NSP {
            s.most[sp] = s.most[sp].max(self.count(sp) as u32);
        }
        // down to one pack or herd
        if (now / BEAT) as u32 != ((now - 1.0) / BEAT) as u32 {
            for sp in (0..NSP).filter(|&sp| !SPECIES[sp].solitary) {
                let packs: Vec<&Group> = self.groups.iter().filter(|g| g.sp == sp && g.count >= 2).collect();
                let n = packs.len() as u32;
                if n == 1 && s.most_packs[sp] >= 3 && self.count(sp) <= packs[0].count + 2 {
                    s.most_packs[sp] = 1;
                    let g = packs[0];
                    let head = g.leader.and_then(|id| self.get(id)).or_else(|| self.creatures.iter().find(|c| c.alive && c.group == Some(g.id)));
                    if let Some(c) = head {
                        self.record(s, c.id, Moment::new(Kind::LastPack).count(g.count, 0), 84.0);
                    }
                }
                s.most_packs[sp] = s.most_packs[sp].max(n);
            }
        }
    }

    // ------------------------------------------------------------------ telling

    fn who(&self, id: u32, sp: u8) -> String {
        match if id == NOBODY { a_an(SPECIES[sp as usize].name) } else { self.name_of(id, sp as usize) } {
            n if n == "The spy" => "the spy".into(),
            n => n,
        }
    }

    /// What happened, as the rest of a sentence about `id`: "got away from Deinonychus #12 after 3 bites".
    pub fn moment_text(&self, l: &Life, m: &Moment) -> String {
        let (_, him, his) = pronouns(l.male);
        let who = || self.who(m.who, m.sp);
        let kin = SPECIES[l.sp as usize].name;
        let n = m.n as usize;
        let lost_to = || if m.who2 != NOBODY { format!(", to {}", self.who(m.who2, m.sp2)) } else { String::new() };
        let hurt_by = || if m.who != NOBODY { format!(" in an attack by {}", who()) } else { String::new() };
        match m.kind {
            Kind::Founder => format!("was here when the island woke, one of its first {}", kin),
            Kind::Unknown => format!("was already living here when {} story began to be kept", his),
            Kind::Hatched if m.who2 != NOBODY => format!("hatched, the young of {} and {}", who(), self.who(m.who2, m.sp2)),
            Kind::Hatched => format!("hatched, the young of {}", who()),
            Kind::Ashore => "washed ashore, worn out by the sea".into(),
            Kind::Grown => format!("reached {} full size", his),
            Kind::Elder => "became an elder".into(),
            Kind::Clutch if l.male => format!("fathered a clutch of {} with {}", n, who()),
            Kind::Clutch => format!("laid a clutch of {} with {}", n, who()),
            Kind::Hope => format!("{} a clutch of {} with {}, when only {} {} were left on the island", if l.male { "fathered" } else { "laid" }, n, who(), m.m, kin),
            Kind::Young if m.who != NOBODY => format!("saw {} hatch, {} and {}'s", plural(n, "young one", "young"), if l.male { "his" } else { "hers" }, who()),
            Kind::Young => format!("saw {} of {} young hatch", n, his),
            Kind::EggStolen => format!("lost {} to {}", plural(n, "egg", "eggs"), who()),
            Kind::LostYoung if n == 1 => format!("lost a young one, {}{}", who(), lost_to()),
            Kind::LostYoung => format!("lost {} of {} young", n, his),
            Kind::LostMother => format!("lost {} mother, {}{}", his, who(), lost_to()),
            Kind::LostMate => format!("lost {} mate, {}{}", his, who(), lost_to()),
            Kind::LostFriend => format!("lost {} companion, {}{}", his, who(), lost_to()),
            Kind::Friend => format!("grew close to {}", who()),
            Kind::Outran if n > 1 => format!("got clear of hunters {}, the last of them {}", times(n), who()),
            Kind::Outran => format!("outran {}", who()),
            Kind::Escaped => format!("got away from {} after {}{}", who(), plural(n, "bite", "bites"), if m.m < 60 { format!(", down to {}% of {} health", m.m, his) } else { String::new() }),
            Kind::HeldOut => format!("stayed inside, out of reach, until {} gave up", who()),
            Kind::Saved => format!("was saved by {}, which drove off {}", who(), self.who(m.who2, m.sp2)),
            Kind::DroveOff if n > 1 => format!("drove off hunters {}, the last of them {}", times(n), who()),
            Kind::DroveOff if m.who2 != NOBODY => format!("drove {} off {}", who(), self.who(m.who2, m.sp2)),
            Kind::DroveOff => format!("drove off {}", who()),
            Kind::FirstKill => format!("made {} first kill, {}", his, who()),
            Kind::BigKill => {
                let k = m.n as f32 / 10.0;
                let k = if k < 10.0 { format!("{:.1}", k) } else { format!("{:.0}", k) };
                format!("brought down {}{}, {} times {} own weight", who(), if m.m > 0 { " with the pack" } else { "" }, k, his)
            }
            Kind::KillCount => format!("made {} {} kill, {}", his, nth(n), who()),
            Kind::KilledFoe => format!("killed {}, a hunter that came for {}", who(), him),
            Kind::KilledRival if m.sp != l.sp => format!("killed {} in a fight to the death", who()),
            Kind::KilledRival => format!("killed {} rival {}", his, who()),
            Kind::BeatRival => format!("drove {} rival {} from {} ground", his, who(), his),
            Kind::LostGround => format!("lost {} ground to {}", his, who()),
            Kind::Vendetta => format!("turned on {} to fight to the death", who()),
            Kind::BrokeLeg => format!("broke a leg{}", hurt_by()),
            Kind::LegMended => format!("could run again: {} broken leg had mended", his),
            Kind::Lame => format!("was left with a limp: {} broken leg set badly", his),
            Kind::LostEye => format!("lost an eye{}", hurt_by()),
            Kind::Blinded => format!("was blinded{}", hurt_by()),
            Kind::LostLimb => format!("lost a limb{}", hurt_by()),
            Kind::Fears => format!("learned to fear {}", SPECIES[m.sp as usize].name),
            Kind::NearStarved => "found food again after nearly starving".into(),
            Kind::NearThirst => "reached water after nearly dying of thirst".into(),
            Kind::LastOfKind => format!("became the last {} on the island", kin),
            Kind::LastPair => format!("and {} became the last two {} on the island", who(), kin),
            Kind::LastPack => format!("belongs to the last group of {} on the island, {} strong", kin, n),
            Kind::Rage if n > 1 => format!("was given the slip again, and went after the spy for the {} time, still burning with rage", nth(n)),
            // (the spy is never "him" here: told to the player, "the spy" becomes "you")
            Kind::Rage => "flew into a burning rage when the spy got away, and set out along the spy's footprints".into(),
            Kind::RageMet => format!("caught up with the spy, {his} rage as hot as ever"),
            Kind::RageOver => match LET_GO[n.min(LET_GO.len() - 1)] {
                "hunger" => format!("gave up on the spy when hunger and thirst grew stronger than {his} rage"),
                "hurt" => "gave up on the spy, too badly hurt to go on".into(),
                "far" => format!("gave up on the spy after a long way, {his} rage burned out"),
                "pack" => format!("gave up on the spy rather than leave {his} pack behind"),
                "mightier" => format!("gave up on the spy when something mightier stood in {his} way"),
                "trail" => format!("lost the spy's trail, and had to swallow {his} rage"),
                "gone" => format!("never had {his} revenge: the spy got off the island"),
                "robbed" => format!("never had {his} revenge: something else had killed the spy"),
                _ => "gave up on the spy".into(),
            },
            Kind::Grudge => format!("bore a grudge against {}, and set out in a rage along the trail", who()),
            Kind::RageKilled => format!("caught and killed the spy, and {his} rage was spent"),
            Kind::Died | Kind::Extinct => {
                let by = (m.who != NOBODY).then(|| match m.who {
                    w if w == l.mother => format!("{} own mother, {}", his, who()),
                    w if w == l.father => format!("{} own father, {}", his, who()),
                    _ => who(),
                });
                let how = match (ENDS[(n).min(ENDS.len() - 1)], by) {
                    ("old age", _) => "died of old age".into(),
                    ("starvation", _) => "starved".into(),
                    ("thirst", _) => "died of thirst".into(),
                    ("gunshot", _) => "was shot by the spy".into(),
                    ("arrow", _) => "was killed by the spy with an arrow".into(),
                    ("machete", _) => "was killed by the spy with a machete".into(),
                    ("smoke", _) => "suffocated in the smoke of the spy's fire".into(),
                    ("fire", _) => "was caught by a wildfire".into(),
                    ("burns", _) => format!("died of {} burns", his),
                    ("wounds", Some(b)) => format!("died of the wounds {} gave {}", b, him),
                    ("wounds", None) => format!("died of {} wounds", his),
                    ("killed by its prey", Some(b)) => format!("was killed by {} own prey, {}", his, b),
                    ("a rival T. rex", Some(b)) => format!("was killed by {} rival {}", his, b),
                    ("a fight to the death", Some(b)) => format!("was killed by {} in a fight to the death", b),
                    (_, Some(b)) => format!("was killed by {}", b),
                    _ => "died".into(),
                };
                // (one that still had it in for the spy)
                let how: String = if !l.raging(m.t) {
                    how
                } else if how.contains("the spy") {
                    format!("{how}, {his} rage still burning")
                } else {
                    format!("{how}, {his} rage at the spy still burning")
                };
                if m.kind == Kind::Extinct { format!("{}, the last {} on the island", how, kin) } else { how }
            }
        }
    }

    /// The same as a line of a life story: "Got away from Deinonychus #12 after 3 bites."
    pub fn moment_line(&self, l: &Life, m: &Moment) -> String {
        if m.kind == Kind::LastPair {
            return format!("With {}, became one of the last two {} on the island.", self.who(m.who, m.sp), SPECIES[l.sp as usize].name);
        }
        cap(&self.moment_text(l, m)) + "."
    }

    /// A tale in one sentence, for a nudge.
    pub fn tale_text(&self, t: &Tale) -> Option<String> {
        let l = self.stories.lives.get(&t.id)?;
        Some(format!("{} {}.", self.name_of(t.id, l.sp as usize), self.moment_text(l, &t.what)))
    }

    /// What is remarkable about an animal's life so far, most remarkable first: how much (0-100), and in words
    /// that follow its name ("has survived 4 attacks").
    pub fn past(&self, s: &Stories, id: u32) -> Vec<(f32, String)> {
        let Some(l) = s.lives.get(&id) else { return Vec::new() };
        let (_, him, his) = pronouns(l.male);
        let mut v: Vec<(f32, String)> = Vec::new();
        let find = |k: Kind| l.moments.iter().rev().find(|m| m.kind == k);
        if let Some(m) = find(Kind::LastOfKind).filter(|_| self.count(l.sp as usize) == 1) {
            v.push((100.0, self.moment_text(l, m).replace("became", "is")));
        }
        if let Some(m) = find(Kind::KilledFoe) {
            v.push((if m.sp as usize == TREX { 90.0 } else { 62.0 }, format!("once {}", self.moment_text(l, m))));
        }
        if let Some(m) = find(Kind::KilledRival) {
            v.push((70.0, self.moment_text(l, m)));
        } else if let Some(m) = find(Kind::LostGround) {
            v.push((45.0, self.moment_text(l, m)));
        } else if let Some(m) = find(Kind::BeatRival) {
            v.push((48.0, self.moment_text(l, m)));
        }
        if let Some(m) = find(Kind::RageKilled) {
            v.push((95.0, self.moment_text(l, m)));
        } else if let Some(m) = find(Kind::RageOver) {
            v.push((58.0, format!("once hunted the spy in a burning rage, but {}", self.moment_text(l, m).replacen("gave up on the spy", "gave up", 1))));
        } else if l.has(Kind::Rage) {
            v.push((58.0, if l.end.is_some() { "had a burning rage at the spy".into() } else { "has a burning rage at the spy".into() }));
        }
        if l.escapes >= 2 {
            v.push(((30.0 + 8.0 * l.escapes as f32).min(85.0), format!("has survived being caught by hunters {}", times(l.escapes as usize))));
        } else if let Some(m) = find(Kind::Escaped).filter(|m| m.m < 35) {
            v.push((40.0, format!("once {}", self.moment_text(l, m))));
        }
        if l.kills >= 10 {
            v.push(((30.0 + 1.5 * l.kills as f32).min(80.0), format!("has made {} kills", l.kills)));
        }
        if let Some(m) = find(Kind::BigKill).filter(|m| m.n >= 30) {
            v.push((52.0, format!("once {}", self.moment_text(l, m))));
        }
        if l.drove_off >= 2 {
            v.push(((30.0 + 6.0 * l.drove_off as f32).min(75.0), format!("has driven off hunters {}", times(l.drove_off as usize))));
        }
        if l.has(Kind::Blinded) {
            v.push((70.0, "is blind".into()));
        } else if let Some(m) = find(Kind::LostLimb).or(find(Kind::LostEye)) {
            v.push((50.0, self.moment_text(l, m)));
        }
        if l.has(Kind::Lame) {
            v.push((45.0, format!("has walked with a limp since {} leg was broken", his)));
        } else if l.has(Kind::LegMended) {
            v.push((35.0, "has recovered from a broken leg".into()));
        }
        if let Some(m) = find(Kind::LostMother) {
            v.push((34.0, self.moment_text(l, m)));
        }
        if let Some(m) = find(Kind::HeldOut) {
            v.push((36.0, format!("once {}", self.moment_text(l, m))));
        }
        if let Some(m) = find(Kind::Saved) {
            v.push((44.0, self.moment_text(l, m).replacen("was saved", "was once saved", 1)));
        }
        if l.young.len() >= 6 {
            v.push(((18.0 + 2.0 * l.young.len() as f32).min(60.0), format!("has {} {} young", if l.male { "fathered" } else { "hatched" }, l.young.len())));
        }
        if l.last.elder {
            v.push((30.0, "has lived to be an elder".into()));
        }
        if l.has(Kind::Ashore) {
            v.push((26.0, format!("came ashore from the sea, which nearly had {}", him)));
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v
    }

    /// A paragraph about a life: who it is or was, and what stands out.
    pub fn life_summary(&self, l: &Life) -> String {
        let (he, _, his) = pronouns(l.male);
        let living = l.young.iter().filter(|&&y| self.get(y).is_some()).count();
        let mut out = match l.end {
            Some(e) => {
                let m = l.moments.iter().rev().find(|m| matches!(m.kind, Kind::Died | Kind::Extinct));
                format!("{} {} on day {}, aged {:.1} days.", self.name_of(l.id, l.sp as usize), m.map_or("died".into(), |m| self.moment_text(l, m)), day_clock(e.t).0, l.age_at(self.time) / DAY_SECONDS)
            }
            None => String::new(),
        };
        let past = self.past(&self.stories, l.id);
        for (k, p) in past.iter().filter(|p| !p.1.ends_with(" young")).take(3).enumerate() {
            // (once it is gone, "has survived" becomes "had survived")
            let p = if l.end.is_some() { p.1.replacen("has ", "had ", 1).replacen("is ", "was ", if p.1.starts_with("is ") { 1 } else { 0 }) } else { p.1.clone() };
            let name = if k == 0 && l.end.is_none() { self.name_of(l.id, l.sp as usize) } else { cap(he) };
            out += &format!(" {} {}.", name, p);
        }
        if !l.young.is_empty() {
            out += &match (l.young.len(), living) {
                (1, 1) => format!(" {} one young is alive.", cap(his)),
                (1, _) => format!(" {} one young did not live.", cap(his)),
                (n, 0) => format!(" None of {} {} young are alive.", his, n),
                (n, k) if n == k => format!(" All {} of {} young are alive.", n, his),
                (n, k) => format!(" Of {} {} young, {} {} alive.", his, n, k, if k == 1 { "is" } else { "are" }),
            };
        }
        if out.is_empty() {
            out = "Nothing out of the ordinary has happened yet.".into();
        }
        out.trim().to_string()
    }

    /// The life of an animal the spy has killed, told to him.
    pub fn obituary(&self, id: u32) -> Option<Obituary> {
        let l = self.stories.lives.get(&id)?;
        let you = |s: String| s.replace("the spy's", "your").replace("the spy", "you");
        let end = l.end.map_or(self.time, |e| e.t);
        let left: Vec<String> = self.heirs(id).into_iter().take(4).map(|(o, what)| format!("{} {} {}", pronouns(l.male).2, what, self.get(o).map_or(String::new(), |c| self.name_of(o, c.sp)))).collect();
        Some(Obituary {
            sort: cap(&self.sort(l, end)) + ".",
            life: you(self.life_summary(l)),
            left: match left.split_last() {
                None => "It leaves no family or companions living.".into(),
                Some((one, [])) => format!("It leaves behind {one}."),
                Some((last, rest)) => format!("It leaves behind {} and {last}.", rest.join(", ")),
            },
            lines: l.moments.iter().map(|m| (m.t, you(self.moment_line(l, m)))).collect(),
        })
    }

    /// Who could carry on the story of an animal that has died: its living young, then their young, then its
    /// mate, companion or mother.
    pub fn heirs(&self, id: u32) -> Vec<(u32, &'static str)> {
        let s = &self.stories;
        let Some(l) = s.lives.get(&id) else { return Vec::new() };
        let mut out: Vec<(u32, &'static str)> = Vec::new();
        let mut add = |id: u32, what: &'static str| {
            if self.get(id).is_some() && !out.iter().any(|o| o.0 == id) {
                out.push((id, what));
            }
        };
        let sex = |id: u32, m: &'static str, f: &'static str| if s.lives.get(&id).map_or(false, |l| l.male) { m } else { f };
        // (the youngest last: one that has come through its first days is the likelier to have a story ahead)
        for &y in &l.young {
            add(y, sex(y, "son", "daughter"));
        }
        for y in l.young.iter().filter_map(|y| s.lives.get(y)) {
            for &g in &y.young {
                add(g, sex(g, "grandson", "granddaughter"));
            }
        }
        for m in l.mates() {
            add(m, "mate");
        }
        for m in l.moments.iter().rev().filter(|m| m.kind == Kind::Friend) {
            add(m.who, "companion");
        }
        add(l.mother, "mother");
        for b in s.lives.values().filter(|b| b.mother == l.mother && l.mother != NOBODY && b.id != id && b.end.is_none()) {
            add(b.id, sex(b.id, "brother", "sister"));
        }
        out
    }

    /// Who an animal is, for a story: "a young female Dryosaurus".
    fn sort(&self, l: &Life, now: f32) -> String {
        let def = &SPECIES[l.sp as usize];
        let age = l.age_at(now);
        let stage = if age < def.growth_s() { "young " } else if age / def.lifespan_s() >= ELDER_FRAC { "elderly " } else { "" };
        // (an animal's own name doesn't say what it is; "Dryosaurus #12" does)
        let kind = if self.names.contains_key(&l.id) { format!(" {}", def.name) } else { String::new() };
        a_an(&format!("{}{}{}", stage, if l.male { "male" } else { "female" }, kind))
    }

    fn place(&self, x: f32, y: f32) -> String {
        if self.terrain.on_deck(x, y) {
            return "on the pier".into();
        }
        if let Some(p) = self.nav.as_ref().and_then(|n| n.place_name(x, y)) {
            return format!("in {}", a_an(&p.to_lowercase()));
        }
        match self.terrain.biome_at(x, y) {
            Biome::Ocean | Biome::Coast => "on the coast".into(),
            Biome::Plains => "out on the plains".into(),
            Biome::Jungle => "in the jungle".into(),
            Biome::River => "by the water".into(),
            Biome::Highlands => "up in the highlands".into(),
        }
    }

    /// Dawn: the best three or four stories of the night, or of the day before it if the night was quiet.
    fn dawn(&self, s: &mut Stories, day: u32) {
        let dawn = (day - 1) as f32 * DAY_SECONDS;
        let dusk = dawn - DAY_SECONDS / 3.0;
        let mut told: Vec<Tale> = Vec::new();
        for (from, to, want) in [(dusk, dawn + 1.0, 4), (dawn - DAY_SECONDS, dusk, 3)] {
            while told.len() < want {
                let known = |id: u32| id != NOBODY && told.iter().any(|b| b.id == id || b.what.who == id || b.what.who2 == id);
                let best = s
                    .tales
                    .iter()
                    .filter(|t| t.what.t >= from && t.what.t < to && t.score >= 20.0 && s.lives.contains_key(&t.id))
                    .filter(|t| !known(t.id) && !known(t.what.who))
                    .map(|t| {
                        // (four different stories: not the same thing happening four times)
                        let same = told.iter().filter(|b| b.what.kind == t.what.kind).count() as f32;
                        let kin = told.iter().filter(|b| s.lives[&b.id].sp == s.lives[&t.id].sp).count() as f32;
                        (t.score - 30.0 * same - 10.0 * kin, *t)
                    })
                    .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.id.cmp(&a.1.id)));
                match best {
                    Some((_, t)) => told.push(t),
                    None => break,
                }
            }
        }
        if told.is_empty() {
            return;
        }
        let told = told.iter().filter_map(|t| self.short_story(s, t)).collect();
        s.dawns.push_front(Dawn { day, told });
        s.dawns.truncate(DAWNS);
    }

    /// Two to four sentences: what happened, what was behind it, and how things stand this morning.
    fn short_story(&self, s: &Stories, t: &Tale) -> Option<Told> {
        let l = s.lives.get(&t.id)?;
        let m = &t.what;
        let name = self.name_of(t.id, l.sp as usize);
        let (he, _, his) = pronouns(l.male);
        let (_, clock) = day_clock(m.t);
        let night = night_at(m.t);
        let title = match m.kind {
            Kind::Extinct => format!("The last {}", SPECIES[l.sp as usize].name),
            Kind::LastOfKind => format!("Alone: {}", name),
            Kind::LastPair | Kind::Hope => format!("Hope for the {}", SPECIES[l.sp as usize].name),
            Kind::LastPack => format!("The last of the {} together", SPECIES[l.sp as usize].name),
            Kind::Died => format!("The end of {}", name),
            Kind::Escaped | Kind::Outran | Kind::HeldOut => format!("A narrow escape for {}", name),
            Kind::Saved => format!("A rescue for {}", name),
            Kind::DroveOff => format!("{} stands firm", name),
            Kind::KilledFoe => format!("{} turns the tables", name),
            Kind::KilledRival | Kind::BeatRival | Kind::LostGround | Kind::Vendetta => format!("A fight for {}", name),
            Kind::FirstKill | Kind::BigKill | Kind::KillCount => format!("A hunt by {}", name),
            Kind::LostMother | Kind::LostMate | Kind::LostFriend | Kind::LostYoung | Kind::EggStolen => format!("A loss for {}", name),
            Kind::Rage | Kind::RageMet | Kind::RageOver | Kind::RageKilled | Kind::Grudge => format!("The rage of {}", name),
            Kind::Young | Kind::Clutch => format!("New life for {}", name),
            _ => name.clone(),
        };
        let what = self.moment_text(l, m);
        let mut text = if m.kind == Kind::LastPair {
            format!("Since {}, {} {}.", clock, name, what)
        } else {
            format!("At {} {}, {}, {}, {}.", clock, self.place(m.x, m.y), name, self.sort(l, m.t), what)
        };
        // what was behind it: the most remarkable other thing in its life
        // (not one about the same animal: that is most likely this very story again)
        let foe = (m.who != NOBODY).then(|| self.name_of(m.who, m.sp as usize));
        let before: Vec<String> = self.past(s, t.id).into_iter().map(|p| p.1).filter(|p| !p.contains(&what) && !what.contains(p.as_str()) && !foe.as_ref().map_or(false, |f| p.contains(f.as_str()))).collect();
        if let Some(p) = before.first() {
            let p = if l.end.is_some() { p.replacen("has ", "had ", 1) } else { p.clone() };
            text += &format!(" {} {}.", cap(he), p);
        } else if l.has(Kind::Hatched) && m.t - l.born < DAY_SECONDS * 0.6 {
            text += &format!(" {} had hatched only {} before.", cap(he), plural((((m.t - l.born) / sleep::HOUR).round() as usize).max(1), "hour", "hours"));
        }
        // and since
        if matches!(m.kind, Kind::Died | Kind::Extinct) {
            let living = l.young.iter().filter(|&&y| self.get(y).is_some()).count();
            if living > 0 {
                text += &format!(" {} of {} young {} on.", living, his, if living == 1 { "lives" } else { "live" });
            }
        } else if let Some(e) = l.end {
            let end = l.moments.iter().rev().find(|m| m.kind == Kind::Died || m.kind == Kind::Extinct);
            let (_, at) = day_clock(e.t);
            text += &format!(" {} did not see the morning: {} {} at {}.", cap(he), he, end.map_or("died".into(), |m| self.moment_text(l, m)), at);
        } else if let Some(c) = self.get(t.id) {
            let how = if c.health < c.max_health() * 0.5 { "badly hurt but alive" } else if c.is_injured() { "alive, with wounds still to mend" } else { "alive and well" };
            let with = c.companion().and_then(|id| self.get(id)).filter(|o| o.id != m.who && dist(c.x, c.y, o.x, o.y) < 250.0).map_or(String::new(), |o| format!(", with {} beside {}", self.name_of(o.id, o.sp), pronouns(l.male).1));
            text += &format!(" This morning {} is {}{}.", he, how, with);
        }
        if !night {
            text = text.replacen("At ", "Yesterday at ", 1);
        }
        let mut others: Vec<(u32, u8)> = Vec::new();
        for o in [(m.who, m.sp), (m.who2, m.sp2)] {
            if o.0 != NOBODY && s.lives.contains_key(&o.0) {
                others.push(o);
            }
        }
        Some(Told { id: t.id, sp: l.sp, title, text, others, x: m.x, y: m.y })
    }

    /// Someone worth noticing near the animal being followed: one it shares a past with, or one whose own past
    /// is remarkable. `skip` says whether an animal has been told of lately. (who, what to say about it)
    pub fn crossing(&self, id: u32, skip: impl Fn(u32) -> bool) -> Option<(u32, String)> {
        let c = self.get(id)?;
        let s = &self.stories;
        let l = s.lives.get(&id)?;
        if c.state == State::Sleeping {
            return None;
        }
        let r = 230.0 + c.radius();
        let mut near = Vec::new();
        self.creature_grid.query(c.x, c.y, r, &mut near);
        let mut best: Option<(f32, u32, String)> = None;
        for o in near.iter().filter_map(|&j| self.creatures.get(j as usize)) {
            if !o.alive || o.id == id || skip(o.id) || dist(c.x, c.y, o.x, o.y) > r || self.view_blocked(c.x, c.y, o.x, o.y, o.radius()) {
                continue;
            }
            let Some(ol) = s.lives.get(&o.id) else { continue };
            let (_, him, his) = pronouns(l.male);
            let (ohe, _, _) = pronouns(ol.male);
            let together = c.group.is_some() && c.group == o.group;
            let me = self.name_of(id, c.sp);
            let one = if o.is_carn() && o.sp != c.sp { "the hunter" } else { "the one" };
            // a past they share
            let shared = l.moments.iter().rev().find_map(|m| {
                let day = day_clock(m.t).0;
                match m.kind {
                    Kind::Escaped if m.who == o.id => Some((95.0, format!("the hunter that caught {} on day {}, and lost {}", him, day, him))),
                    Kind::LostMother if m.who2 == o.id => Some((99.0, format!("{} that killed {} mother on day {}", one, his, day))),
                    Kind::LostMate if m.who2 == o.id => Some((98.0, format!("{} that killed {} mate on day {}", one, his, day))),
                    Kind::LostFriend if m.who2 == o.id => Some((97.0, format!("{} that killed {} companion on day {}", one, his, day))),
                    Kind::LostYoung if m.who2 == o.id => Some((96.0, format!("{} that killed one of {} young", one, his))),
                    Kind::LostGround if m.who == o.id => Some((94.0, format!("the rival that took {} ground on day {}", his, day))),
                    Kind::BeatRival if m.who == o.id => Some((90.0, format!("the rival {} drove off on day {}", pronouns(l.male).0, day))),
                    Kind::Saved if m.who == o.id && !together => Some((92.0, format!("the one that saved {} on day {}", him, day))),
                    _ => None,
                }
            });
            let kin = if together || o.growth() < 1.0 || c.growth() < 1.0 {
                None
            } else if l.young.contains(&o.id) {
                Some((88.0, format!("{} own {}, grown now", his, if o.male { "son" } else { "daughter" })))
            } else if l.mother == o.id {
                Some((89.0, format!("{} own mother", his)))
            } else if l.father == o.id {
                Some((86.0, format!("{} own father", his)))
            } else if l.mother != NOBODY && l.mother == ol.mother {
                Some((80.0, format!("{} {}, from {}", his, if o.male { "brother" } else { "sister" }, if ol.father == l.father && (ol.born - l.born).abs() < 5.0 { "the same nest" } else { "the same mother" })))
            } else {
                None
            };
            let found = match shared.or(kin) {
                Some((k, what)) => Some((k, format!("{} has come face to face with {}: {}.", me, self.name_of(o.id, o.sp), what))),
                None if together => None,
                None => {
                    let past = self.past(s, o.id);
                    past.first().filter(|p| p.0 >= REMARKABLE).map(|p| {
                        let more = past.get(1).filter(|q| q.0 >= 40.0).map_or(String::new(), |q| format!(" {} {}.", cap(ohe), q.1));
                        (p.0 * 0.8, format!("{} is near {}, which {}.{}", me, self.name_of(o.id, o.sp), p.1, more))
                    })
                }
            };
            if let Some((k, text)) = found {
                if best.as_ref().map_or(true, |b| k > b.0) {
                    best = Some((k, o.id, text));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }
}

/// Whether it was night (the last third of the island's day) at `t`.
fn night_at(t: f32) -> bool {
    (t / DAY_SECONDS).rem_euclid(1.0) >= 2.0 / 3.0
}

impl World {
    /// `--soak <days>` with ISLA_STORIES=1: every dawn's stories, the nudges there would have been, a few
    /// whole lives and what crossing paths would say, to read through.
    pub fn stories_report(&self) {
        let s = &self.stories;
        let dead = s.lives.values().filter(|l| l.end.is_some()).count();
        println!("STORIES {} lives ({} of the dead), {} tales kept", s.lives.len(), dead, s.tales.len());
        let mut kinds: HashMap<String, u32> = HashMap::new();
        for m in s.lives.values().flat_map(|l| &l.moments) {
            *kinds.entry(format!("{:?}", m.kind)).or_default() += 1;
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        println!("MOMENTS {}", kinds.iter().map(|k| format!("{} {}", k.0, k.1)).collect::<Vec<_>>().join("  "));
        let span = s.tales.back().map_or(0.0, |t| t.what.t) - s.tales.front().map_or(0.0, |t| t.what.t);
        let over = |k: f32| s.tales.iter().filter(|t| t.score >= k).count();
        println!("SCORES of the tales kept, over {:.2} days: 40+ {}, 50+ {}, 60+ {}, 70+ {}, 80+ {}", span / DAY_SECONDS, over(40.0), over(50.0), over(60.0), over(70.0), over(80.0));
        println!("NUDGES among the tales kept:");
        for t in s.tales.iter().filter(|t| t.score >= NUDGE) {
            println!("  {} [{:.0}] {}", when(t.what.t), t.score, self.tale_text(t).unwrap_or_default());
        }
        for d in &s.dawns {
            println!("DAWN of day {}", d.day);
            for t in &d.told {
                println!("  {}\n      {}", t.title, t.text);
            }
        }
        let mut by: Vec<(f32, u32)> = s.lives.keys().map(|&id| (self.past(s, id).iter().map(|p| p.0).sum(), id)).collect();
        by.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let living = by.iter().filter(|b| self.get(b.1).is_some());
        println!("REMARKABLE {} of {} living", living.clone().filter(|b| self.past(s, b.1).first().map_or(false, |p| p.0 >= REMARKABLE)).count(), self.creatures.len());
        for &(_, id) in by.iter().take(2).chain(by.iter().filter(|b| self.get(b.1).is_none()).take(2)).chain(living.skip(40).step_by(60).take(4)) {
            let l = &s.lives[&id];
            println!("LIFE {}: {}", self.name_of(id, l.sp as usize), self.life_summary(l));
            for m in &l.moments {
                println!("    {}  {}", when(m.t), self.moment_line(l, m));
            }
            println!("    heirs: {}", self.heirs(id).iter().take(6).map(|h| format!("{} {}", h.1, h.0)).collect::<Vec<_>>().join(", "));
        }
        let cross: Vec<String> = self.creatures.iter().filter_map(|c| self.crossing(c.id, |_| false)).map(|c| c.1).collect();
        println!("CROSSINGS right now: {} of {}", cross.len(), self.creatures.len());
        for c in cross.iter().step_by((cross.len() / 25).max(1)) {
            println!("  {}", c);
        }
    }
}
