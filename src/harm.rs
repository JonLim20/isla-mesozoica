// What gave an animal its injuries (Jon, 2 Jan 2027: "If a dino is injured, it should say how it got injured"): noted down with
// each wound, and read out on its card. It only watches: nothing here changes what the animals do, and no dice are thrown.

use super::*;

/// What did it. The number is the species of the other animal.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum By {
    /// From a save made before this was written down.
    #[default]
    Unknown,
    /// A hunter that came for it.
    Hunter(u8),
    /// The prey it was after, striking back.
    Quarry(u8),
    /// A plant-eater that stood its ground, and a herd that set on it.
    Defender(u8),
    Mob(u8),
    /// A rival of its own kind, a fight to the death, and a shove in a bad temper.
    Rival(u8),
    Fight(u8),
    Shove(u8),
    Bullet,
    Arrow,
    Blade,
    Snare,
    Killer,
    Fire,
}

impl By {
    /// How it got hurt, after "Broken leg: ".
    pub fn words(self) -> String {
        let name = |s: u8| SPECIES.get(s as usize).map_or("dinosaur", |d| d.name);
        let a = |s: u8| stories::a_an(name(s));
        match self {
            By::Unknown => "cause not recorded".into(),
            By::Hunter(s) if s as usize == DSUC => format!("seized by {} hunting it", a(s)),
            By::Hunter(s) => format!("bitten by {} hunting it", a(s)),
            By::Quarry(s) => {
                let blow = match s as usize {
                    ANKY => "hit by the tail club of",
                    TRIC => "gored by the horns of",
                    STEG => "pierced by the tail spikes of",
                    BRACH => "trampled by",
                    _ => "struck by",
                };
                format!("{blow} the {} it was hunting", name(s))
            }
            By::Defender(s) => format!("struck by {} defending itself", a(s)),
            By::Mob(s) => format!("mobbed by {} herd", a(s)),
            By::Rival(s) => format!("bitten by a rival {}", name(s)),
            By::Fight(s) => format!("in a fight with {}", a(s)),
            By::Shove(s) => format!("shoved by {}", a(s)),
            By::Bullet => "shot".into(),
            By::Arrow => "hit by an arrow".into(),
            By::Blade => "cut by a machete".into(),
            By::Snare => "caught in a snare".into(),
            By::Killer => "attacked by a hunter killer".into(),
            By::Fire => "caught in a wildfire".into(),
        }
    }
}

/// What gave it each injury it has. (Burns come only from fire.)
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Harm {
    pub minor: By,
    pub serious: By,
    /// A broken leg, and the limp it may leave.
    pub leg: By,
    pub eye: By,
    pub limb: By,
    /// The blow that lamed it for a moment (`fracture_t`).
    pub crack: By,
}

impl Creature {
    /// Its injuries in plain words, a line for each thing that hurt it: "Serious wound (240s), broken leg (512s): bitten by a
    /// Utahraptor hunting it".
    pub fn injury_lines(&self) -> Vec<String> {
        let h = &self.harm;
        let mut v: Vec<(By, Vec<String>)> = Vec::new();
        let mut add = |by: By, what: String| match v.iter_mut().find(|q| q.0 == by) {
            Some(q) => q.1.push(what),
            None => v.push((by, vec![what])),
        };
        if self.wound_serious > 0.0 {
            add(h.serious, format!("serious wound ({:.0}s)", self.wound_serious));
        }
        if self.wound_minor > 0.0 {
            add(h.minor, format!("minor wound ({:.0}s)", self.wound_minor));
        }
        if self.broken_leg > 0.0 {
            add(h.leg, format!("broken leg ({:.0}s)", self.broken_leg));
        }
        if self.fracture_t > 0.0 && h.crack != By::Unknown {
            add(h.crack, format!("fracture ({:.0}s)", self.fracture_t));
        }
        if self.lame {
            add(h.leg, "permanent limp".into());
        }
        if self.lost_limb {
            add(h.limb, "lost a limb".into());
        }
        match self.eyes_lost {
            0 => {}
            1 => add(h.eye, "lost an eye".into()),
            _ => add(h.eye, "blind".into()),
        }
        if self.burn > 0.0 {
            add(By::Fire, format!("{} ({:.0}%)", if self.burn > wildfire::BURN_FESTERS { "bad burns" } else { "burns" }, self.burn * 100.0));
        }
        let capital = |s: String| s[..1].to_uppercase() + &s[1..];
        v.into_iter().map(|(by, what)| capital(format!("{}: {}", what.join(", "), by.words()))).collect()
    }
    /// All of them on one line.
    pub fn injury_text(&self) -> String {
        self.injury_lines().join("; ")
    }
}

impl World {
    /// What hurt whom, to be saved.
    pub fn harms_out(&self) -> Vec<(u32, Harm)> {
        self.creatures.iter().filter(|c| c.harm != Harm::default() && (c.is_injured() || c.fracture_t > 0.0)).map(|c| (c.id, c.harm)).collect()
    }
    /// And back from a save.
    pub fn harms_in(&mut self, v: Vec<(u32, Harm)>) {
        for (id, h) in v {
            if let Some(&i) = self.index.get(&id) {
                self.creatures[i].harm = h;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever hurts an animal over some days on the island, each injury it has says how it came by it.
    #[test]
    fn every_injury_says_how() {
        let mut w = World::new(3);
        let mut seen: std::collections::BTreeMap<String, u32> = Default::default();
        for k in 0..(DAY_SECONDS * 0.3 / 0.05) as u32 {
            w.step(0.05);
            if k % 100 == 0 {
                for c in &w.creatures {
                    assert!(!c.is_injured() || !c.injury_lines().is_empty());
                    for l in c.injury_lines() {
                        assert!(!l.contains("not recorded"), "{}: {l}", c.def().name);
                        *seen.entry(l.split(": ").nth(1).unwrap().to_string()).or_default() += 1;
                    }
                }
            }
        }
        println!("{seen:#?}");
        assert!(seen.len() > 5);
    }

    #[test]
    fn one_line_for_each_cause() {
        let mut w = World::new(3);
        let c = &mut w.creatures[0];
        (c.wound_serious, c.broken_leg, c.burn, c.eyes_lost) = (240.0, 500.0, 0.2, 1);
        c.harm = Harm { serious: By::Hunter(UTAH as u8), leg: By::Hunter(UTAH as u8), eye: By::Quarry(ANKY as u8), ..Default::default() };
        let id = c.id;
        let said = ["Serious wound (240s), broken leg (500s): bitten by a Utahraptor hunting it", "Lost an eye: hit by the tail club of the Ankylosaurus it was hunting", "Burns (20%): caught in a wildfire"];
        assert_eq!(c.injury_lines(), said);
        // (and after a save)
        let kept = w.harms_out();
        assert_eq!(kept.len(), 1);
        w.creatures[0].harm = Harm::default();
        w.harms_in(kept);
        assert_eq!(w.get(id).unwrap().injury_lines(), said);
    }
}
