// What is kept about each hunter killer by itself. The clues it has come upon decide whether it breaks down a door that is shut
// fast; the rest only watches: a diary of what each senses, decides and does, for the recording (track.rs), and its part in the run,
// told on the end screen (spy_end.rs).

use super::*;

/// At a door that is shut fast, by him or from before he came, it weighs up the clues that he is about, whether he is in there or
/// not*. That takes time, and it knows it*: on next to nothing it breaks in seldom, on a hunch*; where all the evidence leads up to the
/// house it very likely does*. No clue comes to ENOUGH by itself: it takes four or five of them about the place, or two or three that
/// point at the house. Up to FEW it is a mere hunch, and in between the likelier the more there is. (One that is only shut it opens.)
pub(super) const ENOUGH: f32 = 1.5;
pub(super) const FEW: f32 = 0.6;
const BREAKS_IN: (f32, f32) = (0.05, 0.9);
/// How near a clue must be to count for a house, and how long it takes to fade.
const ABOUT: f32 = 900.0;
const FADES: f32 = 600.0;
/// One that points at the house itself (this near its walls, no older than this) counts for more.
const AT_IT: f32 = 90.0;
const JUST_NOW: f32 = 120.0;
const TELLING: f32 = 2.5;
/// One trail is one clue, however many steps of it there are, and so is one bout of noise: such clues come to this at the most.
const TRAIL: f32 = 0.75;
/// A house it has been through and found empty takes this off the clues round it.
const EMPTY: f32 = 0.7;
/// The same kind of clue from about the same place at about the same time is one clue.
const SAME: (f32, f32) = (200.0, 45.0);
/// It passes him by if it comes this near without finding him, and has passed when it is so far off again.
const PASSES: (f32, f32) = (500.0, 750.0);
/// How old a clue may be to have led it to him.
const LED: f32 = 180.0;
/// Lines of its story, and things in the diary, that are kept.
const LINES: usize = 120;
const DIARY: usize = 400;

/// How likely it is to break in where the clues come to so much.
pub(in crate::sim) fn breaks_in_on(clues: f32) -> f32 {
    BREAKS_IN.0 + (BREAKS_IN.1 - BREAKS_IN.0) * ((clues - FEW) / (ENOUGH - FEW)).clamp(0.0, 1.0)
}

impl Sign {
    /// What one is worth to it as a sign that he is about.
    fn worth(self) -> f32 {
        match self {
            Sign::Seen | Sign::Called | Sign::Cam => 0.5,
            Sign::Smoke => 0.4,
            Sign::Shot | Sign::Body | Sign::Fire => 0.35,
            Sign::Print | Sign::Blood | Sign::CamOff | Sign::Shard => 0.3,
            Sign::Wound | Sign::Deino | Sign::Wildfire => 0.25,
            Sign::Glimpse => 0.15,
            Sign::Noise => 0.1,
            Sign::Barricade => 0.0,
        }
    }
}

/// A clue it has come upon: where it pointed, when, and what is left of its worth.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Trace {
    what: Sign,
    x: f32,
    y: f32,
    t: f32,
    w: f32,
}

/// One hunter killer's part in the run. (Kept when it dies. Saved after the hunt itself: spy_ui::pack.)
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct File {
    pub id: u32,
    traces: Vec<Trace>,
    /// How often it found him, what had led it there each time, and for how long it had him in sight.
    pub found: Vec<(Option<Sign>, f32)>,
    pub watched: f32,
    /// The nearest it came to him, and the nearest while he slept; how often it passed him by.
    pub nearest: Option<f32>,
    pub nearest_asleep: Option<f32>,
    pub passed: u32,
    pub pulses: u32,
    pub hits: u32,
    pub bites: u32,
    pub grenades: u32,
    pub doors: u32,
    /// The animals it killed: which kind, and how many.
    pub prey: Vec<(u8, u32)>,
    /// How often it was forced to draw off, and how often it was hurt: by him, and by animals. What that cost it in health.
    pub fled: [u32; 2],
    pub hurts: [u32; 2],
    pub lost: f32,
    /// Meals it had while it was wounded: those that healed nothing, and those that healed a wound.
    pub meals: [u32; 2],
    pub slept: f32,
    /// How far it has walked, and its health when last seen to; what it died of, and when.
    pub went: f32,
    pub health: f32,
    pub died: Option<(f32, String)>,
    pub lines: Vec<(f32, String)>,
    /// While it is near him and hasn't found him: how near it has come, and whether he slept then.
    #[serde(skip)]
    near: Option<(f32, bool)>,
    /// What it was last about, and until when it has the pier to look along.
    #[serde(skip)]
    plan: String,
    #[serde(skip)]
    pub(super) pier: f32,
}

/// Something one of them sensed, decided or did, and where he was then. For the recording.
#[derive(Clone, Debug)]
pub struct Entry {
    pub t: f32,
    pub id: u32,
    pub what: &'static str,
    pub say: String,
    /// The place it is about, and how far off he really was.
    pub at: (f32, f32),
    pub d: f32,
}

/// The last things in the diary, and how many there were before those.
#[derive(Clone, Default, Debug)]
pub struct Diary {
    gone: usize,
    pub(in crate::sim) all: Vec<Entry>,
}

impl Diary {
    pub fn count(&self) -> usize {
        self.gone + self.all.len()
    }

    /// Those from number `n` on.
    pub fn since(&self, n: usize) -> &[Entry] {
        &self.all[n.saturating_sub(self.gone).min(self.all.len())..]
    }
}

impl File {
    pub(super) fn killed(&mut self, sp: usize) {
        match self.prey.iter_mut().find(|p| p.0 as usize == sp) {
            Some(p) => p.1 += 1,
            None => self.prey.push((sp as u8, 1)),
        }
    }

    pub(super) fn harmed(&mut self, lost: f32, by_him: bool) {
        self.hurts[!by_him as usize] += 1;
        self.lost += lost;
    }
}

/// So many of each kind, the most first: "3 Dryosaurus, 1 T. rex", or only the first `most` kinds of them "and 4 others".
fn kinds(files: &[File], most: usize) -> (u32, Vec<String>) {
    let mut all: Vec<(u8, u32)> = Vec::new();
    for (sp, n) in files.iter().flat_map(|f| f.prey.iter().copied()) {
        match all.iter_mut().find(|p| p.0 == sp) {
            Some(p) => p.1 += n,
            None => all.push((sp, n)),
        }
    }
    all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let rest: u32 = all.iter().skip(most).map(|p| p.1).sum();
    let mut say: Vec<String> = all.iter().take(most).map(|p| format!("{} {}", p.1, SPECIES[p.0 as usize].name)).collect();
    if rest > 0 {
        say.push(format!("{rest} other{}", if rest == 1 { "" } else { "s" }));
    }
    (all.iter().map(|p| p.1).sum(), say)
}

/// "5, 2 by you" (short: the end screen has little room beside its map).
fn whose([you, them]: [u32; 2]) -> String {
    match (you, you + them) {
        (_, 0) => "never".into(),
        (0, n) => format!("{n}, none by you"),
        (y, n) if y == n && n > 1 => format!("{n}, all by you"),
        (y, n) => format!("{n}, {y} by you"),
    }
}

impl Hunt {
    pub(super) fn file(&mut self, id: u32) -> &mut File {
        let i = self.files.iter().position(|f| f.id == id).unwrap_or_else(|| {
            self.files.push(File { id, ..Default::default() });
            self.files.len() - 1
        });
        &mut self.files[i]
    }

    /// Puts something in the diary.
    pub(super) fn jot(&mut self, t: f32, c: &Creature, what: &'static str, say: impl Into<String>, at: (f32, f32)) {
        let d = dist(c.x, c.y, self.him_at.0, self.him_at.1);
        self.diary.all.push(Entry { t, id: c.id, what, say: say.into(), at, d });
        if self.diary.all.len() > DIARY {
            self.diary.all.drain(..DIARY / 2);
            self.diary.gone += DIARY / 2;
        }
    }

    /// Adds a line to the story of its part in the run.
    pub(super) fn tell(&mut self, t: f32, id: u32, say: String) {
        let f = self.file(id);
        if f.lines.len() < LINES && f.lines.iter().rev().take(4).all(|l| l.1 != say || t - l.0 > 60.0) {
            f.lines.push((t, say));
        }
    }

    /// What the clues near a house come to for it.
    pub(in crate::sim) fn clues_about(&self, id: u32, (x, y): (f32, f32), wide: f32, now: f32) -> f32 {
        let Some(f) = self.files.iter().find(|f| f.id == id) else { return 0.0 };
        let (mut trail, mut sum) = (0.0f32, 0.0);
        for q in &f.traces {
            let (d, age) = (dist(q.x, q.y, x, y), now - q.t);
            let w = if d > ABOUT { 0.0 } else { q.w * (1.0 - age / FADES).max(0.0) * if d < wide + AT_IT && age < JUST_NOW { TELLING } else { 1.0 } };
            *(if matches!(q.what, Sign::Print | Sign::Blood | Sign::Noise) { &mut trail } else { &mut sum }) += w;
        }
        sum + trail.min(TRAIL)
    }

    /// It has been through a house, and he wasn't there.
    pub(super) fn wasnt_there(&mut self, id: u32, (x, y): (f32, f32)) {
        for q in self.file(id).traces.iter_mut().filter(|q| dist(q.x, q.y, x, y) < ABOUT) {
            q.w *= EMPTY;
        }
    }

    /// Whether he has made this door fast, or it was so when he came.
    pub(super) fn is_fast(&self, b: usize, k: usize) -> bool {
        self.fast.contains(&(b, k))
    }
}

fn metres(d: f32) -> String {
    format!("{:.0} m", (d / 30.0).max(1.0))
}

fn ago(t: f32) -> String {
    if t < 90.0 { format!("{t:.0} seconds") } else { format!("{:.0} minutes", t / 60.0) }
}

impl World {
    /// Hunter `k` has come upon a clue, whether or not it is news to it.
    pub(super) fn takes_note(&self, h: &mut Hunt, k: usize, q: &Clue) {
        let now = self.time;
        let id = h.killers[k].id;
        let Some(c) = self.get(id).copied() else { return };
        let f = h.file(id);
        f.traces.retain(|t| now - t.t < FADES);
        let one = !matches!(q.what, Sign::Body | Sign::Wound);
        if let Some(t) = f.traces.iter_mut().find(|t| one && t.what == q.what && now - t.t < SAME.1 && dist(t.x, t.y, q.x, q.y) < SAME.0) {
            (t.x, t.y, t.t) = (q.x, q.y, q.at.max(t.t));
            return;
        }
        f.traces.push(Trace { what: q.what, x: q.x, y: q.y, t: q.at, w: q.what.worth() });
        h.jot(now, &c, "clue", q.what.words(), (q.x, q.y));
        let far = metres(dist(c.x, c.y, q.x, q.y));
        let say = match q.what {
            Sign::Shard => format!("Learned where you were as you took a shard, {far} away."),
            Sign::Shot => format!("Heard your gunshot, {far} away."),
            Sign::Noise => format!("Heard a noise you made, {far} away."),
            Sign::Print | Sign::Blood => format!("Came upon your {}, {} old.", if q.what == Sign::Blood { "blood" } else { "footprints" }, ago(now - q.at)),
            Sign::Wound => "Saw an animal you had wounded.".into(),
            Sign::Body => "Found an animal you had killed.".into(),
            Sign::Deino => format!("A Deinonychus told it where you had been {} before.", ago(now - q.at)),
            Sign::Cam => "Its trail cam picked you up.".into(),
            Sign::CamOff => "One of its trail cams went dark.".into(),
            Sign::Fire => format!("Saw your fire, {far} away."),
            Sign::Smoke => format!("Saw the smoke of your fire coming out of a house, {far} away."),
            Sign::Wildfire => format!("Saw a wildfire break out, {far} away, and thought it might be your doing."),
            Sign::Called => "The other one called: it had found you.".into(),
            Sign::Glimpse => format!("Half saw you, {far} away."),
            // (told when it finds him: `finds_him`)
            Sign::Seen | Sign::Barricade => return,
        };
        h.tell(now, id, say);
    }

    /// It has found him: what had led it there is the last clue it had, but for the glimpse of him just before.
    pub(super) fn finds_him(&self, h: &mut Hunt, c: &Creature, asleep: bool) {
        let now = self.time;
        let led = h.file(c.id).traces.iter().filter(|t| now - t.t < LED && t.what != Sign::Glimpse).max_by(|a, b| a.t.total_cmp(&b.t)).map(|t| t.what);
        let by = led.map_or("by chance".to_string(), |l| format!("led by {}", l.leads()));
        let d = dist(c.x, c.y, h.him_at.0, h.him_at.1);
        h.jot(now, c, "finds", by.clone(), h.him_at);
        let f = h.file(c.id);
        f.found.push((led, now));
        f.near = None;
        h.tell(now, c.id, format!("Found you{}, {} away, {by}.", if asleep { " asleep" } else { "" }, metres(d)));
    }

    /// Once a second, how near each is, how far it has gone, and whether it has passed him by.
    pub(super) fn keeps_files(&self, h: &mut Hunt, asleep: bool) {
        let now = self.time;
        for i in 0..h.killers.len() {
            let (id, sees, plan, nap) = { let k = &h.killers[i]; (k.id, k.sees, k.plan, k.nap) };
            let Some(c) = self.get(id).copied() else { continue };
            let d = dist(c.x, c.y, h.him_at.0, h.him_at.1);
            let f = h.file(id);
            (f.went, f.health) = (c.travelled, c.health);
            f.nearest = Some(f.nearest.map_or(d, |n| n.min(d)));
            if asleep {
                f.nearest_asleep = Some(f.nearest_asleep.map_or(d, |n| n.min(d)));
            }
            let naps = plan == Plan::Sleep && nap > 0.0;
            f.slept += naps as u32 as f32;
            if sees || matches!(plan, Plan::Fight | Plan::Break) {
                f.near = None;
            } else if d < PASSES.0 && !naps {
                f.near = Some(f.near.filter(|n| n.0 < d).unwrap_or((d, asleep)));
            } else if let Some((n, slept)) = f.near.filter(|_| d > PASSES.1) {
                f.near = None;
                f.passed += 1;
                h.tell(now, id, format!("Passed {} from you{} without finding you.", metres(n), if slept { " as you slept" } else { "" }));
            }
        }
    }

    /// Notes a change of mind.
    pub(super) fn notes_plan(&self, h: &mut Hunt, k: &Killer, c: &Creature) {
        let plan = match k.plan {
            Plan::Trail(..) => "Trail".into(),
            Plan::Prey(id) => format!("Prey: {}", self.get(id).map_or("gone", |q| q.def().name)),
            p => format!("{p:?}"),
        };
        if h.file(c.id).plan == plan {
            return;
        }
        if let Some(d) = k.wits.door.filter(|d| d.blows > 0 && k.plan != Plan::House(d.house) && k.plan != Plan::Fight) {
            if let Some(o) = self.nav.as_ref().map(|n| &n.ruins.buildings[d.house].openings[d.which]).filter(|o| !o.breach && !o.open) {
                let p = &self.nav.as_ref().unwrap().ruins.buildings[d.house];
                h.jot(self.time, c, "door", format!("gives up on it after {} blows", d.blows), p.to_world(o.x, o.y));
            }
        }
        let why = k.lead.map_or("nothing to go on".into(), |l| format!("{} {:.0} s ago", l.what.words(), self.time - l.at));
        h.jot(self.time, c, "plan", format!("{plan}; {why}; health {:.0}, hunger {:.0}, sleep owed {:.0} s", c.health, k.hunger, k.owed), k.goal);
        h.file(c.id).plan = plan;
    }

    /// What each did, for the end screen: its number, how it ended, what it came to, and its story.
    pub fn killer_files(&self) -> Vec<(String, bool, Vec<String>, Vec<(f32, String)>)> {
        let Some(h) = &self.hunt else { return Vec::new() };
        h.files.iter().enumerate().map(|(n, f)| {
            let name = self.names.get(&f.id).cloned().unwrap_or_else(|| format!("Hunter killer {}", n + 1));
            let times = |n: usize| match n { 1 => "once".into(), 2 => "twice".into(), n => format!("{n} times") };
            let how = if f.found.is_empty() && f.watched >= 1.0 { format!("It had you in sight for {:.0} seconds.", f.watched) } else if f.found.is_empty() { "It never found you.".into() } else { format!("It found you {}, and had you in sight for {:.0} seconds.", times(f.found.len()), f.watched.max(1.0)) };
            let end = match &f.died {
                Some((_, of)) => format!("It died: {of}."),
                None => format!("It is still about, with {:.0}% of its health.", (f.health / VIGOUR * 100.0).clamp(1.0, 100.0)),
            };
            let mut near = f.nearest.map_or(String::new(), |d| format!("The nearest it came to you was {}", metres(d)));
            if let Some(d) = f.nearest_asleep.filter(|_| !near.is_empty()) {
                near += &format!(", and {} while you slept", metres(d));
            }
            if f.passed > 0 {
                near += &format!(". It passed you by {} without finding you", times(f.passed as usize));
            }
            let count = |n: u32, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
            let (many, prey) = kinds(std::slice::from_ref(f), usize::MAX);
            let hunted = if many == 0 { "It killed no animals.".into() } else { format!("It killed {}: {}.", count(many, "animal", "animals"), prey.join(", ")) };
            let hurt = if f.hurts == [0, 0] { "It was never hurt".to_string() } else { format!("It was hurt {} ({} by you) and lost {:.0} health", times((f.hurts[0] + f.hurts[1]) as usize), f.hurts[0], f.lost) };
            let fled = f.fled[0] + f.fled[1];
            let fled = if fled == 0 { ", and was never forced to retreat.".into() } else { format!(", and was forced to retreat {} ({} by you).", times(fled as usize), f.fled[0]) };
            let did = format!(
                "It walked {:.1} km, slept {:.1} hours, broke down {}, fired {} at you ({} hit), bit you {} and threw {}.",
                f.went / 30.0 / 1000.0, f.slept / DAY_SECONDS * 24.0, count(f.doors, "door", "doors"), count(f.pulses, "shot", "shots"), f.hits,
                if f.bites == 0 { "never".into() } else { times(f.bites as usize) }, count(f.grenades, "grenade", "grenades")
            );
            (name, f.died.is_none(), vec![format!("{how} {end}"), format!("{hunted} {hurt}{fled}"), format!("{near}. {did}")], f.lines.clone())
        }).collect()
    }

    /// Two files for a run nobody played, for pictures: `Journey::made_up`.
    pub fn made_up_files(&mut self) {
        self.land_killers();
        let Some(mut h) = self.hunt.take() else { return };
        let (now, him) = (self.time, self.spy.as_ref().map_or((0.0, 0.0), |s| (s.x, s.y)));
        h.him_at = him;
        for k in 0..h.killers.len() {
            let Some(mut c) = self.get(h.killers[k].id).copied() else { continue };
            for (n, what) in [Sign::Shard, Sign::Shot, Sign::Print, Sign::Smoke, Sign::Body].into_iter().enumerate() {
                self.takes_note(&mut h, k, &Clue { what, x: him.0 + 700.0 * n as f32, y: him.1, err: 0.0, at: now - 30.0 * (k + 1) as f32, head: None });
            }
            (c.x, c.y) = (him.0 + 150.0, him.1);
            if k == 0 {
                self.finds_him(&mut h, &c, true);
            }
            let f = h.file(c.id);
            (f.nearest, f.nearest_asleep, f.passed, f.watched, f.pulses, f.hits, f.bites) = (Some(140.0 + 400.0 * k as f32), Some(430.0), 1 + k as u32, 21.0, 6, 1, 1);
            (f.grenades, f.doors, f.slept, f.went, f.health) = (2, 1, 210.0, 52000.0, 260.0);
            (f.prey, f.fled, f.hurts, f.lost) = (vec![(PARA as u8, 2 + k as u32), (UTAH as u8, 2), (TRIC as u8, 1), (CARN as u8, 1)], [1, 2], [4, 9], 512.0);
            if k == 1 {
                f.died = Some((now, "a T. rex killed it".into()));
            }
        }
        self.hunt = Some(h);
    }

    /// The hunter killers in the numbers of the end screen: none if none ever came.
    pub fn killer_sums(&self) -> Vec<(&'static str, String)> {
        let Some(h) = self.hunt.as_ref().filter(|h| !h.files.is_empty()) else { return Vec::new() };
        let found: Vec<Option<Sign>> = h.files.iter().flat_map(|f| f.found.iter().map(|q| q.0)).collect();
        let watched: f32 = h.files.iter().map(|f| f.watched).sum();
        let mut by: Vec<(&str, u32)> = Vec::new();
        for q in &found {
            let what = q.map_or("chance", |s| s.leads());
            match by.iter_mut().find(|b| b.0 == what) {
                Some(b) => b.1 += 1,
                None => by.push((what, 1)),
            }
        }
        by.sort_by(|a, b| b.1.cmp(&a.1));
        let both = |f: &dyn Fn(&File) -> [u32; 2]| h.files.iter().map(|q| f(q)).fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]);
        let near = |f: &dyn Fn(&File) -> Option<f32>| h.files.iter().filter_map(|q| f(q)).min_by(|a, b| a.total_cmp(b));
        let mut out = vec![("Hunter killers", if found.is_empty() && watched >= 1.0 { "had you in sight from the start".into() } else if found.is_empty() { "never found you".into() } else { format!("found you {}", match found.len() { 1 => "once".into(), n => format!("{n} times") }) })];
        if let Some(b) = by.first() {
            out.push(("  mostly led to you by", b.0.into()));
            out.push(("  had you in sight", format!("{watched:.0} s")));
        }
        // (these three are Jon's*)
        let (many, prey) = kinds(&h.files, 3);
        out.push(("  animals they killed", if many == 0 { "none".into() } else { many.to_string() }));
        out.extend(prey.into_iter().map(|p| ("", p)));
        out.push(("  forced to retreat", whose(both(&|f| f.fled))));
        let lost: f32 = h.files.iter().map(|f| f.lost).sum();
        out.push(("  injuries they took", whose(both(&|f| f.hurts)).replace("never", "none")));
        out.push(("  health they lost", format!("{lost:.0}")));
        if let Some(d) = near(&|f| f.nearest) {
            out.push(("  nearest to you", format!("{}{}", metres(d), near(&|f| f.nearest_asleep).map_or(String::new(), |s| format!(", asleep {}", metres(s))))));
        }
        out
    }
}
