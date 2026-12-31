// The battle room's screen (Jon, 30 Dec 2026: "make me a test room where i can see for myself how they fight"): the commandos of the Company
// against hunter killers, a T. rex and a Carnotaurus, looked on from above like the Tracking Test. The battle is in squad.rs. It only watches,
// and sets up new battles. Nothing here is saved.
use crate::render::Cam;
use crate::sim::spy::commando::squad::{patrol, Setup, Squad, Whose, LATE};
use crate::sim::spy::killer::{Plan, VIGOUR};
use crate::sim::World;
use macroquad::prelude::*;

const GOLD: Color = Color::new(1.0, 0.85, 0.5, 1.0);
const CREAM: Color = Color::new(0.95, 0.91, 0.80, 1.0);
const GREY: Color = Color::new(0.7, 0.71, 0.66, 1.0);
const RED: Color = Color::new(1.0, 0.45, 0.35, 1.0);
const BLUE: Color = Color::new(0.55, 0.80, 1.0, 1.0);
const GREEN: Color = Color::new(0.62, 0.95, 0.55, 1.0);
const AMBER: Color = Color::new(1.0, 0.68, 0.22, 1.0);

#[derive(Clone, Copy, PartialEq)]
pub enum Press {
    /// Begin again, like this.
    Begin(Setup),
    /// Keep the view on the fighting.
    Follow,
    /// All of the island at once.
    Island,
    /// A new Poacher; and whether he comes back by himself.
    Poacher,
    Returns,
    Marks,
    /// The list shows the groups, or else the hunters.
    Groups(bool),
    Small,
    Look(u32),
    Leave,
    /// On the panel, but on nothing.
    Nothing,
}

/// How the screen is set: whether the marks are drawn, the panel is folded up, and the view goes with the fighting.
#[derive(Clone, Copy)]
pub struct Looks {
    pub marks: bool,
    pub small: bool,
    pub follows: bool,
    pub groups: bool,
}

impl Default for Looks {
    fn default() -> Looks {
        Looks { marks: true, small: false, follows: true, groups: true }
    }
}

/// Health, and whom each hunter and dinosaur is after. (Over the animals.)
pub fn draw_marks(world: &World, cam: &Cam) {
    let Some(q) = &world.squad else { return };
    // (from high up only who is where, not how he is)
    let high = cam.zoom < 0.15;
    let bar = |x: f32, y: f32, share: f32, col: Color| {
        if high {
            return;
        }
        let s = cam.to_screen(x, y);
        draw_rectangle(s.x - 15.0, s.y, 30.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(s.x - 14.0, s.y + 1.0, 28.0 * share.clamp(0.0, 1.0), 2.0, col);
    };
    let at = |id: u32| world.get(id).filter(|c| c.alive).map(|c| (c.x, c.y));
    // the ways they have come: the older, the fainter
    for p in &q.paths {
        let col = match p.whose { Whose::Hunter(_) => RED, Whose::Group(_) => BLUE, Whose::Player(_) => GREEN };
        let n = p.at.len() as f32;
        for (k, w) in p.at.windows(2).enumerate() {
            let (a, b) = (cam.to_screen(w[0].0, w[0].1), cam.to_screen(w[1].0, w[1].1));
            let a_ = (k as f32 + 1.0) / n;
            if high {
                draw_line(a.x, a.y, b.x, b.y, 4.0, Color::new(0.0, 0.0, 0.0, 0.10 + 0.35 * a_));
            }
            draw_line(a.x, a.y, b.x, b.y, if high { 2.2 } else { 1.6 }, Color { a: if high { 0.25 + 0.65 * a_ } else { 0.08 + 0.42 * a_ }, ..col });
        }
    }
    for &(hunter, man) in &world.muster.after {
        if let (Some(a), Some(b)) = (at(hunter), at(man)) {
            line(cam, a, b, RED);
        }
    }
    for &id in &world.muster.beasts {
        let Some(c) = world.get(id).filter(|c| c.alive) else { continue };
        bar(c.x, c.y - c.radius() * 1.9, c.health / c.max_health(), GOLD);
        if let Some(b) = c.target_id.or(c.irate_at).and_then(at) {
            line(cam, (c.x, c.y), b, GOLD);
        }
    }
    for &id in &world.killer_ids {
        if let Some(c) = world.get(id).filter(|c| c.alive) {
            bar(c.x, c.y - 34.0, c.health / VIGOUR, RED);
            if cam.zoom < 0.45 {
                let p = cam.to_screen(c.x, c.y);
                draw_circle(p.x, p.y, 6.0, RED);
                let n = world.killer_ids.iter().position(|&k| k == id).unwrap_or(0) + 1;
                label(&format!("Hunter {n}"), p.x + 10.0, p.y + 5.0, RED);
            }
        }
    }
    for i in q.living(world) {
        let s = q.men[i].body.as_ref().unwrap();
        let him = q.men[i].player.is_some();
        let v = &q.men[i].nerve;
        let col = if him { GREEN } else if v.runs { AMBER } else { BLUE };
        bar(s.x, s.y - 30.0, s.health / 100.0, col);
        let p = cam.to_screen(s.x, s.y - 30.0);
        if v.panic > 0.01 && !him && !high {
            // (his panic, under his health)
            draw_rectangle(p.x - 15.0, p.y + 4.0, 30.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_rectangle(p.x - 14.0, p.y + 5.0, 28.0 * v.panic.min(1.0), 2.0, AMBER);
        }
        let word = if him { "Poacher" } else if v.calm { "going back" } else if v.runs { "runs" } else if s.kit.asleep { "asleep" } else if q.watch.groups[q.men[i].team].rest.is_some() { match v.duty { Some(patrol::Duty::Eats) => "eating", Some(patrol::Duty::Watches) => "on watch", _ => "" } } else { "" };
        if !word.is_empty() && (him || cam.zoom > 0.3) {
            let w = measure_text(word, None, 15, 1.0).width;
            label(word, p.x - w * 0.5, p.y - 5.0 - if high { 8.0 } else { 0.0 }, col);
        }
        if cam.zoom < 0.45 {
            // (from high up a man is hardly to be seen)
            let p = cam.to_screen(s.x, s.y);
            draw_circle_lines(p.x, p.y, if him { 10.0 } else { 7.0 }, if him { 3.0 } else { 1.5 }, col);
        }
    }
    if high {
        for g in 0..q.watch.groups.len() {
            let first = q.living(world).into_iter().find(|&i| q.men[i].team == g && q.men[i].player.is_none() && !q.men[i].nerve.runs).and_then(|i| world.get(q.men[i].id));
            if let Some(c) = first {
                let p = cam.to_screen(c.x, c.y);
                label(&format!("Group {}", g + 1), p.x + 11.0, p.y + 5.0, BLUE);
            }
        }
    }
    // where a group holds its ground
    for d in q.watch.groups.iter().filter_map(|g| g.stand) {
        let p = cam.to_screen(d.at.0, d.at.1);
        draw_circle_lines(p.x, p.y, d.wide * cam.zoom, 1.2, Color { a: 0.4, ..BLUE });
    }
    // where each group is going, and where those that ran are to meet
    let troops = q.troops(world);
    for (g, group) in q.watch.groups.iter().enumerate() {
        let Some(t) = group.tracker.as_ref().filter(|_| group.rest.is_none() && group.stand.is_none() && (q.watch.split || g >= q.watch.portal)) else { continue };
        let Some(c) = troops.iter().find(|&&i| q.men[i].team == g && !q.men[i].nerve.runs).and_then(|&i| world.get(q.men[i].id)) else { continue };
        line(cam, (c.x, c.y), match group.beat { Some((b, _, _)) => q.watch.beats[b].0, None => t.goal() }, if t.on_trail() { GREEN } else { BLUE });
    }
    if let Some((r, _, _)) = q.watch.refuge.filter(|_| troops.iter().any(|&i| q.men[i].nerve.runs)) {
        let p = cam.to_screen(r.0, r.1);
        draw_circle_lines(p.x, p.y, 12.0, 2.0, AMBER);
        draw_text("Regroup here", p.x + 16.0, p.y + 5.0, 15.0, AMBER);
    }
}

/// A word on the map, that can be read on any ground.
fn label(what: &str, x: f32, y: f32, col: Color) {
    draw_text(what, x + 1.0, y + 1.0, 16.0, Color::new(0.0, 0.0, 0.0, 0.9));
    draw_text(what, x, y, 16.0, col);
}

fn line(cam: &Cam, a: (f32, f32), b: (f32, f32), col: Color) {
    let (p, q) = (cam.to_screen(a.0, a.1), cam.to_screen(b.0, b.1));
    draw_line(p.x, p.y, q.x, q.y, 1.2, Color { a: 0.35, ..col });
}

fn clock(secs: f32) -> String {
    format!("{}:{:02}", secs as i32 / 60, secs as i32 % 60)
}

/// How it stands, in a few words.
fn verdict(w: &World, q: &Squad) -> (String, Color) {
    let men = q.troops(w).len();
    let beasts = w.muster.beasts.iter().filter(|&&id| w.get(id).map_or(false, |c| c.alive)).count();
    let him = q.player().and_then(|p| q.men[p].body.as_ref()).map(|s| s.end.is_none());
    let t = clock(w.time - q.began());
    match (men, w.killer_ids.len(), him) {
        (0, 0, _) => ("Nobody is left to hunt him".into(), GOLD),
        (0, _, Some(true)) => (format!("Hunted by them alone. {t}"), RED),
        (0, _, _) => ("The hunters have won".into(), RED),
        (_, 0, Some(true)) => (format!("Commandos hunt on. {t}"), BLUE),
        (_, 0, _) if beasts == 0 => ("The commandos have won".into(), BLUE),
        (_, 0, _) => ("Dinosaurs about".into(), BLUE),
        _ if !q.watch.split => (format!("Portal fight. {t}"), CREAM),
        (_, _, Some(true)) => (format!("Poacher hunt. {t}"), CREAM),
        (_, _, Some(false)) => (format!("Poacher dead. {t}"), CREAM),
        _ => (format!("Fighting for {t}"), CREAM),
    }
}

/// The panel. `click` is this frame's click, if there was one.
pub fn draw_panel(world: &World, looks: &Looks, click: Option<Vec2>) -> Option<Press> {
    let q = world.squad.as_ref()?;
    let (sw, sh) = (screen_width(), screen_height());
    let w = 372.0f32.min(sw - 16.0);
    let top = crate::killer_ui::PANEL_TOP;
    let foes = world.killer_ids.len() + world.muster.beasts.iter().filter(|&&id| world.get(id).is_some()).count();
    let groups: Vec<usize> = (0..q.watch.groups.len()).filter(|&g| q.men.iter().enumerate().any(|(i, m)| m.team == g && m.player.is_none() && m.body.as_ref().map_or(false, |s| s.end.is_none()) && q.men[i].id != 0)).collect();
    let foes = if looks.groups { groups.len() } else { foes } + q.player().is_some() as usize;
    let told: Vec<&(f32, String)> = q.told.iter().rev().take((((sh - top - 464.0 - foes as f32 * 18.0) / 17.0).max(0.0) as usize).min(8)).collect();
    let high = if looks.small { 66.0 } else { 402.0 + foes as f32 * 18.0 + told.len() as f32 * 17.0 };
    let x = 8.0;
    let all = Rect::new(x, top, w, high);
    draw_rectangle(all.x, all.y, all.w, all.h, Color::new(0.05, 0.07, 0.08, 0.86));
    draw_rectangle_lines(all.x, all.y, all.w, all.h, 2.0, Color { a: 0.5, ..GOLD });
    let mut press = None;
    let m = vec2(mouse_position().0, mouse_position().1);
    let mut button = |r: Rect, label: &str, on: bool, what: Press| {
        let hot = r.contains(m);
        draw_rectangle(r.x, r.y, r.w, r.h, if on { Color::new(0.30, 0.26, 0.14, 1.0) } else if hot { Color::new(0.18, 0.24, 0.21, 1.0) } else { Color::new(0.10, 0.14, 0.14, 1.0) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if hot || on { GOLD } else { Color { a: 0.4, ..GOLD } });
        let s = measure_text(label, None, 16, 1.0);
        draw_text(label, (r.x + (r.w - s.width) * 0.5).round(), r.y + r.h * 0.5 + 5.0, 16.0, CREAM);
        if click.map_or(false, |c| r.contains(c)) {
            press = Some(what);
        }
    };
    let mut y = top + 22.0;
    draw_text("Battle room", x + 12.0, y, 22.0, GOLD);
    button(Rect::new(x + w - 74.0, top + 6.0, 62.0, 22.0), if looks.small { "More" } else { "Less" }, false, Press::Small);
    y += 24.0;
    let troops = q.troops(world);
    let men = troops.len();
    let (say, col) = verdict(world, q);
    draw_text(&format!("{men} of {} men, {} hunter{}. {say}", q.men.iter().filter(|m| m.player.is_none()).count(), world.killer_ids.len(), if world.killer_ids.len() == 1 { "" } else { "s" }), x + 12.0, y, 16.0, col);
    if !looks.small {
        y += 14.0;
        let s = q.setup;
        let (g, bw) = (6.0, w - 24.0);
        let half = (bw - g) / 2.0;
        let mut pair = |y: f32, a: (&str, bool, Setup), b: (&str, bool, Setup)| {
            button(Rect::new(x + 12.0, y, half, 24.0), a.0, a.1, Press::Begin(a.2));
            button(Rect::new(x + 12.0 + half + g, y, half, 24.0), b.0, b.1, Press::Begin(b.2));
        };
        pair(y, ("12 commandos", s.men == 12, Setup { men: 12, ..s }), ("24 commandos", s.men == 24, Setup { men: 24, ..s }));
        y += 28.0;
        pair(y, ("2 hunters at portal", s.near == 2, Setup { near: 3 - s.near, ..s }), ("and 6 from far off", s.late > 0, Setup { late: if s.late > 0 { 0 } else { LATE }, ..s }));
        y += 28.0;
        pair(y, ("1,100 dinosaurs", s.wild, Setup { wild: !s.wild, ..s }), ("T. rex, Carno near", s.beasts, Setup { beasts: !s.beasts, ..s }));
        y += 28.0;
        pair(y, ("48 more in 8 patrols", s.patrols, Setup { patrols: !s.patrols, ..s }), ("The Poacher to find", s.player, Setup { player: !s.player, ..s }));
        y += 28.0;
        let new = s.smart == (true, true);
        pair(y, ("They fight as teams", new, Setup { smart: (true, true), ..s }), ("Each for himself", !new, Setup { smart: (false, false), ..s }));
        y += 28.0;
        pair(y, ("By day", !s.night, Setup { night: false, ..s }), ("From nightfall", s.night, Setup { night: true, ..s }));
        y += 36.0;
        // (once the battle is on)
        let him = q.player().and_then(|p| q.men[p].body.as_ref()).map(|s| s.end.is_none());
        let again = match him { Some(true) => "Poacher: elsewhere", Some(false) => "Bring Poacher back", None => "Bring a Poacher" };
        let rows = [[(again, him == Some(false), Press::Poacher), ("He always comes back", q.returns, Press::Returns)], [("Follow fight", looks.follows, Press::Follow), ("Whole island", false, Press::Island)], [("Fight again", false, Press::Begin(s)), ("Marks", looks.marks, Press::Marks)]];
        let list = [("The groups", looks.groups, Press::Groups(true)), ("The hunters", !looks.groups, Press::Groups(false))];
        for row in rows.into_iter().chain([list]) {
            for (k, (label, on, what)) in row.into_iter().enumerate() {
                button(Rect::new(x + 12.0 + k as f32 * (half + g), y, half, 24.0), label, on, what);
            }
            y += 28.0;
        }
        y += 18.0;
        let name = |id: u32| q.men.iter().position(|m| m.id == id).map(|i| q.name(i));
        let mut row = |id: u32, text: String, col: Color| {
            draw_text(&text, x + 12.0, y, 15.0, col);
            button(Rect::new(x + w - 62.0, y - 13.0, 50.0, 17.0), "Show", false, Press::Look(id));
            y += 18.0;
        };
        for (n, &id) in world.killer_ids.iter().enumerate().filter(|_| !looks.groups) {
            let hp = world.get(id).map_or(0.0, |c| c.health / VIGOUR);
            let plan = world.hunt.as_ref().and_then(|h| h.killers.iter().find(|k| k.id == id)).map(|k| k.plan);
            if world.muster.mends.contains(&id) {
                row(id, format!("Hunter {}, {:.0}%: {}", n + 1, hp * 100.0, if matches!(plan, Some(Plan::Feed | Plan::Prey(_))) { "heals, eating" } else { "keeps away to heal" }), RED);
                continue;
            }
            let does = match plan {
                Some(Plan::Fight) => "fights",
                Some(Plan::Feed) => "heals, after",
                _ => "looks for",
            };
            let whom = world.muster.after.iter().find(|a| a.0 == id).and_then(|a| name(a.1));
            row(id, format!("Hunter {}, {:.0}%: {}", n + 1, hp * 100.0, whom.map_or("no trail yet".into(), |m| format!("{does} {m}"))), RED);
        }
        for &id in world.muster.beasts.iter().filter(|_| !looks.groups) {
            let Some(c) = world.get(id) else { continue };
            let whom = c.target_id.or(c.irate_at).and_then(name);
            let does = if world.is_dazed(id) { "stunned".into() } else if world.comes_to_guns(c) { "coming to the gunfire".into() } else { whom.map_or(c.state.name().to_lowercase(), |m| format!("after {m}")) };
            row(id, format!("{}, {:.0}%: {does}", if c.def().id == "trex" { "T. rex" } else { c.def().name }, c.health / c.max_health() * 100.0), GOLD);
        }
        if let Some(s) = q.player().and_then(|p| q.men[p].body.as_ref()) {
            let n = if q.poachers > 1 { format!(" (number {})", q.poachers) } else { String::new() };
            row(s.id, if s.end.is_some() { format!("The Poacher{n} is dead") } else { format!("The Poacher{n}, {:.0}%", s.health) }, GREEN);
        }
        for &g in groups.iter().filter(|_| looks.groups) {
            let of: Vec<usize> = troops.iter().copied().filter(|&i| q.men[i].team == g).collect();
            let Some(&first) = of.iter().find(|&&i| !q.men[i].nerve.runs).or(of.first()) else { continue };
            let group = &q.watch.groups[g];
            let (runs, asleep) = (of.iter().filter(|&&i| q.men[i].nerve.runs).count(), of.iter().filter(|&&i| patrol::asleep(&q.men[i])).count());
            // (a dinosaur in the way is not a fight with those they are here for)
            let against = |dinosaur: bool| of.iter().any(|&i| q.men[i].fights(world, dinosaur));
            let does: String = if runs == of.len() {
                "running for their lives".into()
            } else if against(false) {
                "fighting".into()
            } else if let Some(d) = group.stand {
                if d.ahead.is_some() { "two go ahead, covered" } else if d.bounds > 0 { "going forward by turns" } else { "holding their ground" }.into()
            } else if group.camp.is_some() && group.rest.is_some() {
                let on = |d| of.iter().filter(|&&i| q.men[i].nerve.duty == Some(d)).count();
                let eat = on(patrol::Duty::Eats);
                format!("in camp, {} on watch, {}", on(patrol::Duty::Watches), if eat > 0 { format!("{eat} eating") } else { format!("{asleep} asleep") })
            } else if group.rest.is_some() {
                format!("resting, {asleep} asleep")
            } else if g < q.watch.portal && !q.watch.split {
                "at the portal".into()
            } else if let Some((b, _, there)) = group.beat {
                let town = world.town_at(q.watch.beats[b].0 .0, q.watch.beats[b].0 .1).is_some();
                match (there.is_some(), town) { (true, true) => "searching a settlement", (true, false) => "looking round", (false, true) => "on patrol, to a settlement", _ => "on patrol" }.into()
            } else {
                group.tracker.as_ref().map_or("searching", |t| t.words(world.time)).to_string()
            };
            let does = if runs < of.len() && !against(false) && against(true) { "shooting a dinosaur".into() } else { does };
            let some = if runs > 0 && runs < of.len() { format!(", {runs} running") } else { String::new() };
            row(q.men[first].id, format!("Group {}, {} men: {does}{some}", g + 1, of.len()), if group.again { AMBER } else { BLUE });
        }
        for (t, s) in told {
            draw_text(&format!("{} {s}", clock(*t)), x + 12.0, y, 14.0, GREY);
            y += 17.0;
        }
        y += 2.0;
        button(Rect::new(x + 12.0, y - 8.0, bw, 25.0), "Leave (to a new island)", false, Press::Leave);
    }
    press.or_else(|| click.filter(|c| all.contains(*c)).map(|_| Press::Nothing))
}
