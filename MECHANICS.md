# Isla Mesozoica - mechanics sheet

> **Update (round 5):** the person added the **complete original**, `isla_mesozoica_ecological_simulator (1).html`
> (3769 lines, sha256 dffe313c..., evidence ev_c291e052...). Values taken from it are cited below as
> **F-L<line>**. Older citations (plain `L<line>`) refer to the excerpt read first.

> **Units since 22 Dec 2026:** the island's day is now 30 minutes, not 45 s. In every section written before "Day, night and
> sleep" (near the end), a "day" is the old 45 s, and test lengths in days are old days (40 of them make one new day).

## From the full original (round 5)
| value | number | source |
|---|---|---|
| Season year | Bloom, High Wet, Dry Migration, Early Rains, 10 minutes each (was 3 old days, 135 s) | F-L337-343, F-L642-646 |
| Regrowth by season | Bloom 1.35, High Wet 1.25, Dry Migration 0.72, Early Rains 1.18 | F-L339-342 |
| Regrowth by weather | Monsoon x1.35, Dry x0.68 | F-L1438 |
| Weather changes | every 32-76 s. Dry Migration: dry 62%, else mild. Otherwise monsoon < rainBias, dry < rainBias + 0.14, else mild | F-L1421-1435 |
| Rain bias | Bloom 0.25, High Wet 0.65, Dry Migration 0.05, Early Rains 0.45 | F-L339-342 |
| First weather change | after 38 s | F-L570 |
| Thirst by weather | Dry x1.24, Monsoon x0.78 | F-L1606 |
| Sight in monsoon | x0.85 | F-L1672 |
| Breeding seasons | never in Dry Migration; own seasons (the original's out-of-season breeding below minPop is gone: no species minimums) | F-L657-670 |
| Clutch | clutchSize (no extra egg when scarce: no species minimums) | F-L1916-1917 |
| Incubation | 36 + 0.9 x base radius s (x2.4 life scale here) | F-L1927 |
| Mother cooldown | 46 s, x4.8 here (no shorter cooldown when scarce) | F-L1931 |
| Father cooldown | 44 s, x4.8 here (no shorter cooldown when scarce) | F-L2003 |
| Old age | past lifespan, death chance (0.015 + 0.04 x excess/160) per s (excess x2.4 here) | F-L1636-1642 |
| Attack damage | T. rex 92, Baryonyx 44 (x1.15 in a river), Deinonychus 26, x(0.65 + 0.35 growth); then x Strength here | F-L2105-2107 |
| Attack cooldown | T. rex 1.25 s, others 0.92 s | F-L2111 |
| Attack reach | own radius + prey radius + 18 | F-L2097 |
| Bleeding | Deinonychus bites bleed 6.5 s at 2.4 HP/s; speed x0.78; no healing | F-L1594-1597, F-L2109, F-L1769 |
| Ankylosaurus tail club | 48 damage (x Strength here) and a 14 s fracture (speed x0.62) | F-L1803-1817, F-L1768 |
| Kill bonus | +30 hunger at the kill | F-L2112-2114 |
| Stalk / burst | stalk unaware prey beyond 235 at 0.72 speed; sprint x1.18 (T. rex x1.16) once prey is aware or within 235 | F-L2116-2126 |
| Deinonychus flanking | aim at prey + 0.45 x velocity -/+ 0.22 x the gap sideways (alternating) beyond 85 | F-L2127-2134 |
| Pack target | shared by the pack; dropped beyond 1050 from the pack (1300 here) | F-L2079-2090, F-L1367-1373 |
| Prey lists | T. rex: plant-eaters (healthy adult Brachiosaurus excepted), Oviraptor only below 32 hunger. Deinonychus: Dryosaurus, Parasaurolophus, Oviraptor, young Ankylosaurus. Baryonyx: Dryosaurus, Parasaurolophus, Oviraptor | F-L1710-1721 |
| Spare scarce prey | removed: hunters no longer spare a species for being few (the original spared Oviraptor and Ankylosaurus at minPop) | F-L1724-1727 |
| Hunting appetite | carnivores hunt below 78 hunger (here Deinonychus only; others below 60) | F-L1685 |
| Scent tracking | T. rex 3800, Deinonychus 2600 (x Alertness here, x2 when very hungry) | F-L2148-2149 |
| Group split | pods over 5, herds over 9, drifts over 10, packs over 6 split in two | F-L1311-1323, F-L1360-1365 |
| Group names | Herd I-XVI, Drift A-P, Pod n, Pack Alpha-Kappa | F-L455-457 |
| Overlays | Actions, Scent, Herds, Territories, Canopy | F-L128-134, F-L599-605 |

### Deinonychus behaviour (round 5; built from the rules above)
- **Opportunistic**: peckish below 78 hunger. When not truly hungry (60+), a target only counts if its
  "opportunity" is at least 200. Opportunity adds: young +220, elder +120, hurt +200, bleeding +260,
  distracted (drinking, grazing, resting, courting) +150, straying 250+ from its herd or alone +250. It
  subtracts 350 if the prey is alert.
- **Solo or pack**: alone it takes only prey up to 100 max HP (Dryosaurus, Oviraptor, the young). Big
  prey always calls the pack. Otherwise it calls the pack 15% of the time, or 45% when hungry (log entry
  plus a hunting call). In a pack hunt, members with id % 3 = 1 or 2 circle 220 out at +/-1.2 rad while
  the third drives straight in; at the rush they use the original flanking intercept.
- **Patient**: stalks unaware prey at 0.45 speed (downwind stealth) or 0.72. If the prey spots it
  beyond 235, it **lies in wait** in the nearest cover (within 160) for 40 + 3 x Intelligence s until
  the herd settles, then resumes. Prey notice it at x0.4 range in cover (x0.7 in the open). Stealth
  chance = Intelligence/10 x 0.9 + 0.25.
- Chase time counts only during the rush (limit 18 + 3 x Aggression s).

### Round 6: fatigue and sleep, fish and crabs, realism
| value | number | source |
|---|---|---|
| Fatigue gain (replaced, see "Day, night and sleep") | (0.28 + 0.85 x speed fraction)/s while active | F-L1616 |
| Fatigue recovery | sleeping -5.2/s, resting or brooding -2.4/s | F-L1611-1614 |
| Starting fatigue | random 0-26 | F-L1159 |
| Sleep (replaced, see "Day, night and sleep") | when fatigue > 74, for 14-28 s | F-L2327-2331 |
| Rest | when fatigue > 46, chance 0.03/s, for 8-18 s | F-L2332-2336 |
| Exhausted | fatigue > 82: speed x0.78 | F-L1770 |
| Danger wakes | sleep and rest end when a threat appears | F-L1786-1788 |
| Sentry | herd on alert: 25% of members stand sentry (now in turns of 5 s, see below) | F-L2348-2350 |
| Resting Baryonyx | lies in ambush in the water | F-L2335 |
| Fish | in rivers and lakes; now scarcer and easily fished out (see "Fish, herds, Velociraptor and flicker fixes") | F-L937-956, F-L1442 |
| Crabs | on half of the coast | F-L946-948 |
| Baryonyx fishing | nearest fish or crab within 1350 unless prey within 190; eating also quenches thirst | F-L2042-2076 |
| Oviraptor | also eats crabs (never fish) | F-L2214-2221 |
| Crowd-aware grazing | plants with another grazer within 48 are less attractive | F-L2289-2293 |
| Young carnivores | below 0.72 growth and 55 hunger, snap up insects and small prey | F-L2142-2146 |

Added for realism (estimated):
- (Replaced by "Day, night and sleep", 22 Dec 2026.) Fatigue gain is x3 the original, shaped by the day. Most species tire x2 at night and x0.6 by day,
  so they sleep at night. Deinonychus tire x1.8 at midday and x0.7 otherwise, so they hunt at dawn,
  dusk and night.
- Sleeping burns x0.55 hunger, resting or sentry x0.75.
- Sleepers notice danger at x0.35 range; sentries at x1.25. Hunters rate a sleeping target +220
  opportunity and an exhausted one +100.
- Herds sleep in shifts: in a herd of 3 or more, at least a quarter stay awake as sentries.
- A Baryonyx lying in wait in the water is as hidden as one in cover (notice x0.4).
- Dry Migration (or dry weather): relocating herds score +900 for permanent water within 1200 and
  -400 without, so they trek to the rivers, where Baryonyx wait.
- `--soak 40`: every species stayed above its minPop (Dryosaurus 90, Parasaurolophus 87, Ankylosaurus
  51, Brachiosaurus 24, Oviraptor 50, Deinonychus 55, Baryonyx 34, T. rex 10). The run had about 5,500
  naps, 3,500 food from fish and crabs, 312 stampedes and 124 kills.

### Round 7: no population caps (the person's request)
The original's maxPop values are gone; nothing stops a species growing. Numbers are set by the island
instead (density-dependent breeding, all estimated):
- **Crowding**: a breeding male needs few of his own kind nearby. Within 1500 (1600 for predators): at
  most 11 for herd species, 4 for solitary ones, 7 for Deinonychus. A herd alone is fine; herds packed
  together stop breeding.
- **Plant food**: grazers need 55 plant food per mouth within 500. Brachiosaurus need 40 tree foliage per
  browser within 600. Oviraptor (omnivores) only need hunger above 60.
- **Prey**: predators must be well fed (Deinonychus above 82, Baryonyx 68, T. rex 60) and have enough
  prey in their territory. Deinonychus need 3 prey per raptor within 2200, T. rex 6 per rex within 3200.
- Mothers must be above 52 hunger.
- **Plant regrowth** halved to 0.06/s (`PLANT_REGROW`), so grazing pressure, not a cap, limits
  plant-eaters, and overgrazing shows sooner.
- (Since removed: minPop used to give scarce species extra eggs, shorter cooldowns and protection from
  hunters. See "No species minimums or maximums" below.)
- The census shows plain counts; the bar compares each species with the most numerous one.
- `--soak 100`, day 100: Dryosaurus 148, Parasaurolophus 172, Ankylosaurus 42, Brachiosaurus 22, Oviraptor
  24, Deinonychus 58, Baryonyx 26, T. rex 32 (524 animals, against 220 at the start). Plant-eaters
  plateau; predators follow their prey.

Fixed: a crash on the Fearsomeness tooltip (it asked for a 7th stored stat), and a crash when a herd's
sleep count briefly exceeded its size.

### Round 8: finishing the job, injuries, memory, phobias, kills, blood (asked for; all estimated)
- **Commitment.** A hunter that draws blood marks that prey (`committed_to`) and keeps after it: its
  chase limit grows by 10 + 2 x Intelligence s (15 more once the prey is under 30% health), it follows
  out to 3x its sight, and it doesn't stalk, lie in wait or sleep until the prey dies or it gives up.
  It breaks off when hurt below 22% + 2% per Intelligence point of its health (45% + 2.5% per point
  against an adult Ankylosaurus or grown Brachiosaurus, which hit back), unless Aggression is 9+ (or 7+
  with Intelligence under 4). Timid hunters (Aggression under 4) sometimes bite only to intimidate.
- **Carnivore intelligence** (all scale with Intelligence): it leads moving prey by 0.2 + 0.05 x Int s,
  avoids prey that outruns it (score -8 x speed gap x Int/10), prefers prey that is wading or labouring
  uphill (+80 x Int), and a clever hunter (Int 5+) shadows bleeding prey at 140 until it weakens.
  Experience adds +4% damage per kill of that species (up to +40%) and +30 to its choice score.
- **Injuries.** Every bite, counter-blow, mob strike and about one shove in four wounds the animal:
  minor (60-150 s, x0.9 speed, bleeds 2-4 s) or serious (300-600 s, x0.75 speed, x0.85 attack, bleeds
  6-12 s). A broken leg (chance (1.5% + 6% x severity) x the attacker's weight ratio, up to 4) lasts
  400-900 s at x0.35 speed and x0.7 attack, then mends 60% of the time or leaves a lifelong limp (x0.8).
  Rare and permanent: losing an eye (x0.65 sight; both: blind, x0.15 sight, x0.6 attack) and losing a
  limb (x0.6 speed, x0.8 attack). Sleep and rest heal wounds twice as fast. Wounds from shoves and
  mobbing can bleed but never bleed an animal to death.
  **How it came by them** (Jon, 2 Jan 2027; `src/harm.rs`): each wound, broken leg, limp, lost eye or limb and burn notes what did it, and
  the animal's card has a line for each cause: "Serious wound (240s), broken leg (512s): bitten by a Utahraptor hunting it". A new wound
  of the same kind takes over from the old one. Kept in saves; injuries in older saves say "cause not recorded". It only watches.
- **Bleeding and blood trails.** Bleeding costs 2.4 health/s and drips blood every 0.35 s on the move
  (1.2 s standing). Drops dry and fade over 90 s (2.5x faster in the monsoon). A hungry carnivore that
  smells fresh blood (within sight x (1 + 0.08 x Alertness), under 60 s old) follows the trail.
- **Memory.** Each animal remembers one meadow, watering place, fishing spot and hunting ground (where it
  last ate, drank, fished or killed). Within 400 of a known place of that kind it eats, drinks and fishes
  3% better per use (up to +30%), and with nothing in sight it heads back there.
- **Phobias.** Losing to a species (driven off, bitten, beaten in a shove) counts a loss; after
  3 + Aggression/2 losses it fears that species: it keeps away from them (wary range x1.8) and won't hunt
  them. Never of its own kind.
- **Kills.** Each carnivore counts its kills by species; the panel lists them and the log numbers them.
- **Mobbing.** Herd animals only charge a predator that is hunting them or on top of them; a struck
  predator (unless Aggression 9+ and above half health) backs off for 6 s and drops that hunt.
- **Sleep.** A hunter stays awake only while the prey it marked is alive and near; a stale mark is
  forgotten. A worn-out carnivore (fatigue over 88, not starving, no blood drawn) sleeps before a new hunt;
  a T. rex sleeps before tracking another herd when fatigue is over 78, and in the breeding season looks
  for a mate before tracking (hunger under 55 instead of 72).
- `--soak 80`, day 80: Dryosaurus 161, Parasaurolophus 194, Ankylosaurus 48, Brachiosaurus 37, Oviraptor
  20, Deinonychus 36, Baryonyx 23, T. rex 14 (533 animals). Predators dip and recover with their prey.

### Map art, sounds, Deinonychus look (round 8)
- Zoomed in (above x0.22, fading in to x0.42), the ground gets pixel-art tiles 110 units across from the
  person's sprite pack: grass on plains (dry grass in the dry season), leafy and flowered tiles in the
  jungle, sand on the coast, stone and dirt on hills, volcanic rock on peaks. Each tile fades where its
  neighbours are another biome, so the painted blend still shapes the edges; rivers and lakes stay painted.
- Trees (above x0.25) are sprites: rainforest giants in the jungle, palms on coasts and plains, small dark
  trees on hills, dulled when browsed. Undergrowth is fern clumps; food plants are plant sprites sized by
  the food left and browned by weak roots. Rocks, mushrooms and flowers are scattered as scenery.
- Dinosaur voices use the person's recordings, pitched per species (Dryosaurus x1.8 ... T. rex x0.72);
  calls and roars play their call, alarms a higher grunt, temper a growl; at most 3 a frame, one per
  species every 0.6 s, louder near the middle of the view and when zoomed in. Footfalls are synthesised:
  light, medium or heavy stomps by body size, splashy in water, one per half stride for up to 4 nearby
  walkers. X turns sound off and on. No sound in pictures or tests.
- Deinonychus are now near-black with bold stripes, yellow slit eyes, a quill crest and brow ridges,
  feathered arms (spread when hunting), sickle claws on both feet, a feather-fan tail, and bared teeth on
  the hunt. Injuries show: gashes, drips while bleeding, an X for a lost eye, a stump for a lost limb and a
  limp.

### Round 9: saving, blended ground, sound that plays, ambience (asked for; estimated)
- **Save and load.** F6 (or the Save button) writes the whole island to `isla_save.bin` beside the game's
  program: every animal with its stats, injuries, memories, phobias and kills, herds, plants and their
  vigour, trees, nests, carcasses, blood, names, bookmarks, the log, the clock, season and weather, plus the
  camera, selection and speed. F9 (or Load) brings it back. The file is written to a temporary name first,
  so a failed save never spoils the last good one; a save from another version is refused with a message.
  About 3.5 MB.
- **Blended ground.** Each pixel-art ground tile is re-made with a soft, wobbly rim that fades out over its
  outer half; tiles are drawn 1.7x their 110-unit grid cell, nudged up to a fifth of a tile off the grid and
  mirrored at random, so neighbours overlap and melt into one surface with no seams. Lake colour and water
  depth are smoothed too, so a river running through a lake no longer shows as a stepped line.
- **Sound now plays.** The build had the game library's sound switched off, so nothing could be heard;
  it is on now. Everything is made at 44.1 kHz.
- **Voices** (the person's recordings): calls, roars (T. rex and Baryonyx on the hunt and at a kill), alarm
  grunts, growls while biting or shoving, courtship calls; and every 2-4.5 s a random animal in view calls,
  grunts or growls. Loudness by species (T. rex and Brachiosaurus 1.0 ... Dryosaurus 0.55); giants are heard
  from further off screen (2.2x) than others (1.4x).
- **Footfalls by body and pace.** Four body classes by radius: small runners (under 9: patter), raptors
  (9-12.5: thud with claw scrape), heavy (12.5-19: deep thud) and giants (19+: a long sub-bass stomp
  with a ground rumble, with harmonics so it carries on small speakers). One footfall each time a foot comes
  down, so the rhythm follows walking speed; above 62% of top speed a running take is used (shorter,
  harder, brighter). Volume = body weight (0.22 / 0.32 / 0.6 / 1.0) x (0.45 + 0.75 x pace) x nearness.
  In water the step splashes. Up to 6 footfalls a frame, loudest first.
- **Ambience by biome and time.** Seven 8-second loops made by the program, mixed from 24 points sampled
  across the view: wind (hills, open plains and coast; stronger zoomed out and in the dry season),
  cicadas (jungle and plains by day), birdsong (jungle by day, busiest in the morning), crickets (night),
  surf (coast), running water (rivers and lakes in view) and rain (monsoon, which quietens insects and
  birds). Volumes glide over about a second as the view moves.

### Round 27: water from plants, plant-eaters shun places of danger (asked for; all estimated)
- **Water from plants.** Every mouthful of leaves, fruit or foliage also quenches a little thirst: the
  hunger it gives x PLANT_WATER (0.25) x the animal's thirst burn / hunger burn. An animal living on
  plants alone would get a quarter of the water it needs from them; it still has to drink. (Crabs give
  none.)
- **Places of danger** (a fifth kind of remembered place, shown as "place of danger" in the inspector):
  - A plant-eater bitten by a hunter (in a hunt, or in a fight to the death) remembers the spot for 6
    days; one that sees a hunter's blow land on any animal within its sight remembers it for 3 (not
    while asleep). Repeats at the same place (within 350) add up, to at most 15 days; each fades a day
    at a time.
  - It uses one of the four memory slots, replacing the weakest memory if that is no stronger.
  - Unless it is desperate (hunger below 25), a plant-eater won't graze, browse or walk to food within
    450 of a place of danger, won't head for a remembered meadow inside one, and stops eating and moves
    on if it learns its plant is in one. Rough forage is unaffected.
- Results, `--soak 400`, islands 11-18 (round 26 -> 27): a species at 4 or fewer 2 -> 1 times (Utahraptor
  3 on island 13 in both; the Psittacosaurus bust on island 18 is gone, lowest 29). Each 400-day run,
  plant-eaters learned about 7,000 places of danger by being attacked and 11,000 by watching.
  Plant-eater starvation stayed low (Psittacosaurus 207 -> 135, Dryosaurus 245 -> 191).

### Round 26: fights to the death, plant-eaters that don't starve (asked for; all estimated)
- **Fighting to the death** (new state "Fighting to the death", a red badge). Every blow an animal takes
  from another - a hunter's bite, prey striking back (counter-blow, mobbing, standing its ground), a
  temper shove, a rival rex's bite, or a blow in a fight to the death - gives it a chance to turn on
  the one that hit it and fight it to the death:
  - chance = ((Aggression - 1) / 9)^1.3 x odds^2, at most 95%, rolled for each blow.
  - odds = own might / the attacker's, up to 2 (might = fearsomeness x the cube root of body mass; see
    "Fearsomeness by nature, and weight" below). The old x3 for armoured giants is gone: real mass covers it.
  - Aggression 5 against an equal: 35% a blow; Aggression 8: 70%; Aggression 2: 6%. Against a foe twice
    as mighty a quarter of that; against one half as mighty, four times (up to 85%).
  - It goes for its foe at full speed and strikes its full bite, butt or club (armour, the Velociraptor's
    edge on Psittacosaurus and the Psittacosaurus' poor beak against Velociraptor count as usual;
    Deinonychus and Utahraptor bites bleed). No floors: either can die. It ignores wounds, panic, hunger,
    other threats and its herd until the fight ends. (T. rex breaks off a losing fight: see "T. rex picks its fights".)
  - It stops only when the foe dies, or gets away: beyond its sight (at least 500) x 1.1, or fleeing and
    not caught within 12 + 2 x Aggression seconds. One already fighting to the death keeps its foe;
    pack- and herd-mates never turn on each other.
  - Each blow it lands gives its foe the same roll. A foe that doesn't turn and isn't already fighting
    back runs for 6 s.
  - A hunter that turns no longer breaks off at its hurt limit, and a hunter struck by prey that turns
    isn't driven off. Standing-ground lunges and counter-blows hit a foe fighting it to the death.
  - Deaths: hunter kills prey = predation (+30 hunger, as for any kill); prey kills hunter = killed by its
    prey; rex kills rex = a rival T. rex; anything else = "a fight to the death" (Other in the History
    window). The soak prints fights per species (turned / won / died fighting / foe got away) and who
    killed each species.
  - Without the armour weight, hunters fought giants to the death and Brachiosaurus fell to 2 on several
    islands; with odds^1.2 instead of odds^2, Utahraptor and Velociraptor fell further.
- **Plant-eaters browse efficiently and don't starve unless crippled** (Dryosaurus, Parasaurolophus,
  Ankylosaurus, Brachiosaurus, Psittacosaurus):
  - They crop twice as fast (HERB_BITE) and get 1.5x the hunger from each mouthful (HERB_GAIN).
  - Below hunger 45, with no meal in sight or remembered, one smells out the nearest plant (or, for a
    Brachiosaurus, tree) with any food left, out to 2.5x its sight (HERB_SEARCH, at most 2,400).
  - Below hunger 40, one that can see and walk crops rough forage wherever it goes: max(3x its resting
    burn, 1.25x what it is burning right then), up to 40 - enough to live on, never enough to breed on.
    Not while fleeing or fighting, in water, blind (both eyes), or crippled (injury speed under 0.35, such
    as a broken leg). With truly nothing about it wanders and forages.
  - So starvation is left to the crippled and blind that can't reach a bush in time.
  - With grazers no longer starving, the herds filled the island right to the breeding bar, and
    Parasaurolophus (bar 540) crowded Psittacosaurus (600) off it (Psittacosaurus to 5 on three islands).
    A grazer kind below 1.5 x its minPop now ignores the island-wide food bar (its meadow's still applies).
  - "Starvation" and "thirst" no longer stick to an animal that has eaten or drunk again, so a later death
    is put down to its real cause.
- Results, `--soak 400`, islands 11-18 (before -> after):
  - Plant-eaters starved: Brachiosaurus 694 -> 141, Dryosaurus 1576 -> 245, Parasaurolophus 1335 -> 136,
    Psittacosaurus 1025 -> 207 (nearly all now crippled animals).
  - A species at 4 or fewer: 7 times (T. rex 2 and 4, Deinonychus 4 and 4, Utahraptor 4, 3 and 3) -> 2
    times (Utahraptor 3, Psittacosaurus 3 after a Velociraptor boom; both rebounded). Days below a
    quarter of minPop: 0 -> 2.
  - Island total: about 460 -> 560 animals; Parasaurolophus roughly doubled (about 140-200 late), and
    Velociraptor rose with them.
  - About 7 fights to the death a day per island. Ankylosaurus now die mostly fighting each other (1,464
    fight deaths, 582 of old age; was 1,279 of old age) but hold 20-24 at their lowest. Hunters killed by
    their prey: Deinonychus 348 -> 971, Velociraptor 454 -> 1,045, Utahraptor 98 -> 535, T. rex 18 ->
    439, with their numbers holding (they starve less and win most fights they start).

### Round 25: sneaking and ambush charges, tighter raptor packs, slower Baryonyx breeding, leaf litter (asked for; all estimated)
- **Sneaking.** Within 1.9 x 235 = 446 of prey that hasn't noticed it (a pack on a pack hunt: 2.4 x 235
  = 564), a hunter stops stalking and *sneaks*: it creeps in at 0.28 + 0.025 x Agility of top speed
  (state "Sneaking"). The prey notices a sneaking hunter only from a fraction of its usual range:
  0.56 - 0.036 x Agility (Agility 1 x0.52, 5 x0.38, 10 x0.2), x0.75 more while it holds stock-still, x0.65
  more in cover, and x(radius / 10)^0.3 for its size (Velociraptor x0.86, T. rex about x1.25). Herd mates
  and sentries each look for themselves, so a herd is still harder to creep up on than a lone animal.
  Wary Troodon see through a sneak better: they get only 60% of the concealment.
- **When to charge (Intelligence).** Each hunt the hunter draws a misjudgment of how close it can creep
  unseen: up to +/-55% x (1 - Intelligence / 10) (Intelligence 10 is spot on, 5 up to 28% off). It plans
  to charge at 1.12 x (the range the prey would notice it at, as it misjudges it) + 12. Too near and it is
  spotted first: the prey bolts with a head start and the hunter gets no burst. Too far and the charge
  falls short and turns into an ordinary chase.
- **Holding still.** A sneaking hunter holds still (in nearby cover if there is any) while the prey is too
  good a mark to rush yet (the old patient wait: Intelligence 3+ or a pack, patience left, not hungry), or
  - with Intelligence 4+, except T. rex - while it can see it would be noticed before its burst could reach
  the prey (planned charge distance > 1.2 x burst reach), waiting for the wind, light or prey to change.
  Burst reach = (charging speed - prey's speed) x burst time + prey's speed x 0.5 s + bite reach.
- **The charge.** Breaking from a sneak gives a burst: x(1.2 + 0.015 x Agility) on top of the pursuit
  x1.18, for 1.3 + 0.1 x Agility s (Agility 5: x1.275 for 1.8 s). It ends early on the first bite.
- **Packs sneak together.** On a pack hunt every member sneaks; each pack's cleverest grown member leads.
  The leader goes straight in, the others creep out to their own bearings round the quarry (about 45
  or 65 degrees to either side), stop at their own planned charge distance and wait. The leader picks
  the moment; its charge calls the whole pack in at once (each with its own burst). If any member is
  spotted at close quarters the whole pack rushes in rather than lying in wait.
- **Tighter Deinonychus and Velociraptor packs.** Every grown member that isn't full (hunger < 95) or
  spent (fatigue < 75) joins its pack's hunt, waking for it if need be. Pack-hunt calls are more likely
  (Deinonychus 70% hungry / 35% not, was 50 / 20; Velociraptor 90 / 60, was 75 / 40). A member hunting
  alone only takes prey within 620 (Velociraptor 480) of the pack's centre and lets it go past 1.5x that.
  Members keep closer: slots within +/-70 (Velociraptor +/-55) of the pack's centre (was +/-110), the
  group leash is a quarter shorter, and stragglers hurry back faster (0.72-0.75 of top speed when far
  behind, 0.5 beyond 70; 0.55 when resting more than 100 away).
- **Baryonyx breed less often.** 2x longer rests between clutches, a fuller belly to breed (hunger > 74,
  was 68) and more prey about (3.2 per Baryonyx within 2400, was 2). None of this applies while Baryonyx
  are below their minimum population.
- **Translucent sneakers.** A sneaking hunter is drawn at half opacity (`SNEAK_OPACITY` in render.rs),
  solid again the moment it charges. The whole animal fades, tail included; the root of the tail under the torso is
  left out while it is see-through, so it doesn't show through the back.
- **Leaf litter.** Eating animals throw up leaf flurries more often (browsing a tree 2.6/s, was 1.2;
  grazing 2/s, was 0.9; herd members nibbling 0.5/s, was none) with chewed scraps among the leaves, and
  leave torn leaves lying on the ground round the plant (at 45% of that rate): green with a dark edge,
  browning and fading over 22 s (at most 300 patches at once). Litter is drawn under the animals.
- Checks: `ISLA_SNEAK=1 --screenshot f.png` pauses beside a hunter sneaking up on prey
  (`ISLA_SNEAK=<species number>` for one kind, `ISLA_SNEAK=leaves` beside leaf litter); `ISLA_SEED=<n>
  --soak <days>` runs another island; the soak prints ambush counts. Saves from before this round don't load
  (save version 6).
- Balance (`--soak 300` on 14 islands, ISLA_SEED 20261217, 7, 42, 1234, 99, 555, 2024, 31337, 11, 23, 77,
  314, 4096, 8080; days 30-300; before -> after this round): days with 5 or fewer T. rex 185 -> 54,
  Deinonychus 21 -> 11, Utahraptor 132 -> 146, Velociraptor 2 -> 10 (of 3780); every dip recovered. Mean
  Baryonyx 65 -> 47, about a quarter fewer Baryonyx clutches island-wide. Prey means: Dryosaurus 47 -> 47,
  Parasaurolophus 52 -> 74, Ankylosaurus 60 -> 62, Brachiosaurus 26 -> 26, Oviraptor 61 -> 44, Troodon
  38 -> 35, Psittacosaurus 52 -> 51. About 40% of sneaks are given away before the charge; about a third of
  charges end in a bite.

### Round 24: legs hidden, Velociraptor crashes fixed (asked for; all estimated)
- **Legs and arms are hidden** in the parts art (`SHOW_LIMBS = false` in render.rs brings the painted ones
  back). Each animal shows only its head, torso, tail and, for long necks, its neck. The drawn shapes (R)
  keep their legs.
- **Why Velociraptors kept crashing.** In the last 1200-day test they averaged 14.5 and spent 171 days below
  6. The deaths were wounds 121, starvation 113 and killed by prey 64, and they laid only 151 clutches.
  - Small prey standing its ground can't take a hunter below 20%, but the bleeding its blows left could
    still kill a 48-health raptor. Now that bleeding stops before 12% health, as it does after mobbing.
  - A pack of up to 8 sharing one kill left each raptor hungry. Each mouthful now fills a Velociraptor
    1.4x as much, since a Dryosaurus is a big meal for an animal that size.
  - Grown Ankylosaurus and Brachiosaurus lunged at any hunting predator within reach. Now they lunge only at
    one coming for them, or right beside them. This applies to every hunter.
  - The island-wide prey check counted every hunter's appetite against them. Velociraptors live on small
    game, so they now keep breeding down to 1.3 prey per hunter (others 1.5).
  - minPop rose from 12 to 16, so hunters spare them sooner and they recover sooner.
- **1200-day test** (`--soak 1200`):

  | Species | Average | Range | Days below 6 |
  |---|---|---|---|
  | Velociraptor | 38 (was 14.5) | 4-95 | 15 (was 171) |
  | Utahraptor | 17.8 | 2-41 | |
  | Dryosaurus | 36 | 6-79 | |
  | Psittacosaurus | 51 | 7-146 | |

  - Old age is now the commonest Velociraptor death (267).
  - Stronger feeding (x1.8 and 1.3 → 1.1) was tried first. Velociraptors then peaked at 124 and Utahraptor
    fell to an average of 11, so it was eased back.
  - T. rex averaged 10 in this run (15.7 in the one before) and Utahraptor spent 168 days below 6; both
    still recover.

### Round 23: Utahraptor parts, painted legs and textured necks (asked for; art only)
- **Utahraptor** now uses the person's `utahraptor.png` (heads, torsos and tails, four versions each).
  `tools/cut_parts.ps1` cuts it at full size into `assets/sprites/dino_parts_utah.png` as parts row 11. All
  12 species are now drawn from parts.
- **Legs and arms are painted, not taken from the sheets.** Each limb has a dark outline, a muscled upper
  leg tapering to the lower leg, a lighter highlight, and a foot with pale claws. It is coloured from the
  animal's torso (lifted x1.3, since the torso's average takes in its dark stripes) and steps in time with
  its walk.
  - Two-legged animals: hind legs out and back, short arms held forward. The arms are feathered on Oviraptor
    and the raptors, and raptors and Troodon carry the raised sickle claw.
  - Four-legged animals (Parasaurolophus, Ankylosaurus, Brachiosaurus) stand over their legs, so only short,
    thick lower legs with 4 claws show.
  - Lengths and thicknesses per species are in body radii (`leg_style` in render.rs). For example, T. rex
    has hind legs 0.95 long and 0.42 thick, with arms only 0.26 long.
- **Long necks are textured** (Brachiosaurus above all): the neck tapers from 42% of the torso's width at the
  shoulders to 22% at the head. It has a dark outline, a shaded underside, curved skin folds across it, a
  lighter ridge down the back and mottled spots.

### Round 22: no more one-bite bush hopping, prey keep clear of hunters, kill records for all, parts art (asked for; all estimated)
- **Why grazers hopped from bush to bush.** A plant was chosen once it had 4 food on it. An animal only kept
  eating while the plant had over 20% of its fill. So a plant between the two got one bite, was dropped, and
  the next plant along got the same treatment; among stripped bushes animals starved this way.
  - Now a plant is only worth walking to with a quarter of its fill left (a tenth when hunger < 35, and at
    least 4 food).
  - Once there, the animal eats until only 8% is left (at least 2).
  - Brachiosaurus trees work the same way (walk to one with 25% or 10% of its foliage; browse down to 8%).
- **Keeping clear of hunters it can see** (plant-eaters, Oviraptor and Troodon, when not fleeing or fighting).
  - Each hunter it can actually see (hills, foliage and boulders hide them), within its sight, gets a berth
    of 140 + 4 x the hunter's radius.
  - The berth is x1.3 for a hunter that is up and about (not sleeping, resting or eating) and x1.4 for one
    it has learned to fear. Grown Ankylosaurus and Brachiosaurus only mind T. rex; hatchling hunters
    (under 40% grown) are ignored.
  - Plants inside 1.3 x a berth lose 60 + 0.3 per unit inside from their score (x0.3 when hunger < 22).
  - On the move, a path that would pass inside a berth bends to the far side of the hunter (berth + 40
    clear). A goal inside a berth is approached only to its edge unless hunger or thirst is below 22.
- **Kill record for every animal** in the creature panel: its kills by species ("none yet" if none).
  - Plant-eaters' kills while standing their ground now count on the record too.
  - It also shows how many hunters it has driven off, by mobbing or standing its ground until the hunter
    breaks away.
- **Parts art** from the person's newmodelparts.png. `tools/cut_parts.ps1` cuts out the 220 parts
  (11 species x head, torso, forelimb, hindlimb, tail x 4 versions) into `assets/sprites/dino_parts.png`.
  - Each animal is put together from its parts: the torso spans the body length, and all parts keep the
    sheet's proportions (heads at x0.78, legs at x0.8).
  - The tail is tucked under the back and swings ±0.16 rad while walking. Hips sit at the torso's sides
    with feet out and back, swinging in step. Long necks are drawn as a band in the torso's colour, and
    the head goes in front, snout forward.
  - Versions are inherited through the animal's look: torso by pattern, head by crest, tail by tail length,
    legs by pattern + spikes.
  - Utahraptor isn't on the sheet and keeps its drawn shapes. Far-off animals stay as simple silhouettes.
  - R switches between the parts art and the drawn shapes. The drawing code from before is kept, and a copy
    is in `backup/art-before-model-parts/`.

### Round 21: Velociraptor and Psittacosaurus (asked for; all estimated)
- **Velociraptor** (radius 6, top speed 122, the fastest animal on the island; health 48; bite 17).
  - Lives: hunger 0.115/s, lifespan 920, grows up in 70, clutches of 2 in Bloom and Early Rains. Prefers
    plains, coast and jungle. Five packs of 4 at the start.
  - Packs work like Deinonychus packs but tighter: they split only above 8. A pack calls a hunt for any
    prey over 45 health, and otherwise with a 75% chance when hungry (40% when not).
  - Prey: Dryosaurus, Psittacosaurus, Oviraptor and Troodon; the young (under 45% grown) of other
    plant-eaters, except Ankylosaurus and Brachiosaurus. A pack on the hunt also takes a Parasaurolophus
    when hungry (< 45) or the Parasaurolophus is hurt (< 60% health).
  - It keeps away from every bigger hunter.
  - Breeds when fed (hunger > 62) and with 2 prey per raptor within 2000. Other hunters there count as
    0.2 of a rival each, because they share its small game.
- **Psittacosaurus** (radius 6.5, speed 63 (60 until 24 Dec 2026), health 50).
  - Lives: hunger 0.26/s, lifespan 760, grows up in 50. Clutches of 5 (4 before 24 Dec 2026) in Bloom, High Wet and Early Rains.
    Seven troops of 6 at the start, in jungle and river country; troops split above 8.
  - Foraging: it prefers the low plants of jungle and river margins (+18 to their score, -15 on plains,
    +10 under cover).
  - **Freeze**: in cover, when a hunter is about but hasn't singled it out (not hunting it within 220),
    and is still more than 110 away, it goes stock-still (state "Frozen still in cover"). A frozen animal
    in cover is seen only within 30% of a hunter's sight (others in cover: 50%). It won't freeze for a
    hunter that is merely in view when hunger < 30 or thirst < 25.
  - **Scatter**: once flushed, each bolts at its own angle, up to 75° either side of straight away, instead
    of running with the troop.
  - **Confusion**: a hunter chasing a scattering Psittacosaurus with 2 or more others bolting within 170 of
    it may lose its mark, at (0.55 - 0.035 x Intelligence) a second, +10% for each extra one up to 6. It
    then pauses 1.2 s before picking another. This doesn't happen once it has drawn blood, or at biting
    range.
- **Island-wide food check for breeding**: ground plant food on the whole island is divided by the grazing
  mouths (every plant-eater but Brachiosaurus, weighted by size), every 2 s.
  - Psittacosaurus breed only while it is at least 520; Dryosaurus, Parasaurolophus and Ankylosaurus at
    least 480; Oviraptor and Troodon (also well fed) at least 480. This is as well as the meadow check.
  - This stops herds moving to fresh meadows and breeding on while the whole island is grazed bare (the
    cause of the long boom-and-bust swings). It starts near 1000.
  - `--soak` prints it as food/mouth.
- **Island-wide prey check for hunters**: huntable animals on the whole island (everything but hunters and
  grown Ankylosaurus and Brachiosaurus) are divided by the hunters, each weighted by appetite (Baryonyx at
  half, as they mostly fish).
  - Hunters breed only while this is at least 1.5. A new island starts near 2.2.
  - Without it, each kind counted only its own rivals. In a 480-day test T. rex reached 44, Baryonyx 63 and
    Deinonychus 49 together, and held Dryosaurus at 2-3 for 300 days.
  - Baryonyx now also need 2 huntable animals per Baryonyx within 2400 to breed.
- **Island-wide foliage check for Brachiosaurus**: tree foliage on the island per Brachiosaurus (weighted by
  size). Pods breed only while it is at least 1200; a new island starts near 2500. Without it, the
  long-lived giants reached 92.
- `--soak` prints all three island measures each day (food/mouth, prey/hunter, foliage/brach).
- **A scarce species can always rebuild**:
  - Below its minimum population it skips all the island-wide checks.
  - Below a quarter of its minimum, a small group washes ashore with a 25% chance each day, even if a pair
    is left: four for herd, troop and pack species, a male and a female for solitary ones. They arrive as
    young adults, hungry, at 80% health.
  - (Two lone survivors that never met had kept Psittacosaurus at 1-2 for over 500 days.)
- **Troodon keep apart**: a Troodon breeds only with no more than 2 others within 1500 (other solitary
  kinds: 4). Being fed was its only condition before, which let it lay 951 clutches and reach about 100.
- **1200-day test** (`--soak 1200`, seed 20261217, with all of the above). Every species lasted the whole
  run, with no long spells near extinction. Ranges over the run (sampled every 40 days):

  | Species | Range |
  |---|---|
  | Dryosaurus | 8-65 |
  | Parasaurolophus | 12-64 |
  | Ankylosaurus | 6-59 |
  | Brachiosaurus | 15-42 |
  | Oviraptor | 6-52 |
  | Deinonychus | 7-46 |
  | Baryonyx | 6-38 |
  | T. rex | 2-39 |
  | Utahraptor | 12-51 |
  | Troodon | 5-31 |
  | Velociraptor | 2-40 |
  | Psittacosaurus | 13-158 |

  - Populations still rise and fall: prey and hunters swing out of step over roughly 100-200 days. But
    every crash recovers.
  - Ankylosaurus drifted down over the run, from about 50 to 6-16.
  - The earlier attempts collapsed. Before the island-wide prey check, Dryosaurus sat at 2-3 for 300 days;
    before the rebuild rules, Psittacosaurus sat at 1-2 for 500 days.
- **Bleeding scales with body size**: 2.4 health a second x (max health / 120), between 0.4 and 1. Small
  animals no longer bleed out from scratches.

### Round 20: no more nibbling squabbles (asked for; all estimated)
- **Why T. rexes were nibbling.** A temper shove can't take its victim below 15% of its health. A rex
  shoved a neighbour, broke its leg and dozed off beside it. The crippled victim couldn't get away, so
  each time the rex woke its temper rose again. Every new shove was then clipped by the 15% floor to a
  tiny amount of damage. This repeated until old age.
- **The fix:**
  - A neighbour below 40% health, slowed by a serious wound, broken leg, limp or lost limb
    (injury speed < 0.7), or fleeing, no longer raises anyone's temper.
  - An animal that is itself below 40% health or crippled doesn't get irate either, and it never hits
    back after a shove; it flees for 8 s instead (was 5 s).
  - After a shove the shover turns and walks about 320 units away (10 s), not standing over the other.
  - Whether a weak animal gets eaten is decided by hunger and hunting, not temper.
- `--soak 90`: shoves fell from 2443 to 1911.
  - Day 90 census: T. rex 26 (was 12), Deinonychus 27, Utahraptor 6 (lowest 3), Dryosaurus 212,
    Parasaurolophus 198, Ankylosaurus 50, Brachiosaurus 43, Oviraptor 108, Baryonyx 50, Troodon 60.
  - Utahraptor ran low in this run, possibly from more T. rexes competing for the same prey.

### Round 19: standing ground remade, full-strength temper, longer lives (asked for; all estimated)
- **Standing its ground** (state Defending): the animal holds its place and turns to face the nearest
  threat. No more side-stepping. When that threat attacks (it is hunting or duelling, or it comes within
  touching distance + 14), the animal lunges at it. The lunge reaches its own radius x1.8 + the foe's
  radius + 35.
  - In contact it strikes once every 1.2 s, and only one blow at a time lands on a predator (0.45 s
    gap).
  - Armoured and giant defenders strike for 55% of their bite and can kill. Other plant-eaters strike for
    40% and can't take a hunter below 20% health.
  - A hunter knocked below 50% health (Aggression < 9), or below 30% health whatever its Aggression,
    breaks off for 6 s. It is then let go: a fleeing hunter is not chased.
  - The animal keeps standing until the threat dies, leaves its line of sight, or its own nerve fails.
- **Temper at full strength**: an irate shove now does the animal's full attack damage (it was 25%). The
  floor is 15% of the victim's health (was 25%). Prey that defends now counters a hunter's bite with its
  full attack (was half).
- **Herding**:
  - Migrating members close in 58% of the way when > 200 from their slot, 42% when > 90, 35% otherwise.
  - Calm grazers close in 45% when > 160, 22% when > 60.
  - Slot scatter is ±35 (most ±110).
  - Foraging plant-eaters pay 0.05 per unit for food far from the herd (was 0.03).
- **Predators on predators** (never Troodon, never their own pack):
  - At hunger < 20 (desperate): any predator whose might is at most 1/0.9 of its own; a weakened one on the
    same terms as any other quarry (see "Fearsomeness by nature, and weight").
  - At hunger < 45: another species that is weak or smaller (< 0.85x) and less mighty.
  - At hunger < 40: its own species if weak and less mighty.
- **Commitment**:
  - A defender keeps standing until health < 35% or panic ≥ 70.
  - A fleeing animal keeps fleeing for at least 1 s.
  - A hunter that loses sight has a 2 s grace: stalkers and hunters keep their state, ambushers hold
    their place.
  - Wary range is x0.6 while drinking, eating or grazing, so a meal isn't dropped for a distant shape.
- **Armoured prey**:
  - Hunters quit an adult Ankylosaurus or grown Brachiosaurus below (45% + 2.5% x Intelligence) health.
  - Only Aggression ≥ 9.6 fights on regardless (≥ 9 for other prey).
  - Raptor packs attack an adult Ankylosaurus only with Aggression ≥ 8.
- **Lifespans x1.5** (LIFESPAN_BOOST), and the breeding age limit with it. Growth is unchanged. The
  self-test measures a mean lifespan of 1.44 real hours at x1.
- **Balance check** (`--soak 90`). At day 90: Dryosaurus 92, Parasaurolophus 174, Ankylosaurus 44,
  Brachiosaurus 42, Oviraptor 60, Deinonychus 38, Baryonyx 47, T. rex 12, Utahraptor 29, Troodon 81.
  - 259 kills, 872 births.
  - Main deaths: Brachiosaurus starvation 22, Parasaurolophus starvation 16, Deinonychus starvation 16.
    Only 13 hunters were killed by their prey.
  - An earlier version, with stronger defender blows that also hit fleeing hunters, killed 35+
    raptors and 12 T. rex and left 2 T. rex alive.

### Round 18: speed-ups, food-or-water dithering fixed
- **Food or water**: an animal that has set off for a meal (feeding, grazing, fishing, raiding a nest, or
  walking to a carcass) finishes it unless its thirst falls to 18 or below; one heading for water keeps
  going until it drinks unless its hunger falls to 12 or below. Before, a hungry, thirsty animal could
  flip between a carcass and the water every few seconds as its hunger crossed 40.
- **Performance** (measured with `--bench`, which now also reports the slowest frame and step and splits
  a step into its parts): head counts and "who is hunting whom" are worked out once a step instead of by
  scanning every animal for every check (these grew with the square of the population); a rival at a
  carcass is looked for nearby only; a calm animal does its full look-round for danger every third step
  (still about 20 times a second at normal speed; alert, fleeing or fighting animals look every step); an
  animal already grazing checks only the plant at its mouth. A step with about 340-375 animals takes
  about 0.8-1.0 ms, three-quarters of it in the animals' own decisions.

### Round 17: predators turn on each other, harsher wounds you can see, hungrier island (asked for; all estimated)
- **The T. rex stand-off**: two duelling rexes were held apart by their habit of steering 1,300 apart,
  so they stared each other down until both starved. Duellists now close in, and a duellist with hunger
  under 22 breaks off to hunt.
- **Predators eat their own and turn on each other**: a carnivore eats a carcass of its own species when
  its hunger is under 40. A hungry predator (under 30) will hunt another predator - of any species,
  including its own, but never a pack-mate - if that one is weakened (under half health, a serious wound,
  a broken leg or a lost limb), less fearsome than itself and not much bigger.
- **Carcasses rot faster**: 0.14 meat a second (was 0.08), gone after 7 minutes (was 10).
- **Wounds cost stats, and you can see it**: minor wound -1 Strength and Agility; serious -2 Strength and
  Agility, -1 Hardiness; broken leg -4 Agility; limp -2 Agility; lost limb -2 Strength, -3 Agility; each
  lost eye -2.5 Alertness; below 40% health -1 Strength and Agility. The panel's stat bars show what age
  took (brown) and what wounds take now (red), the number turns red, and the tooltip names the wounds.
  Maximum health still uses the unwounded Hardiness.
- **Harsher wound effects** on top of the stat losses: speed - minor x0.75, serious x0.5, broken leg
  x0.22, limp x0.6, lost limb x0.4; attack - minor x0.85, serious x0.6, broken leg x0.5, limp x0.8, lost
  limb x0.6, one eye x0.8, blind x0.45. To keep the hunters alive (raptors fell to 4 otherwise), wounds
  heal sooner: minor 40-90 s (was 60-150), serious 150-300 s (was 300-600).
- **Fearsomeness falls with health**: worked out from the wounded stats, x (0.55 + 0.45 x health fraction). A weakened animal is an inviting target. Body size uses the stats it was born with,
  so wounds and age never make it look smaller.
- **Deinonychus**: top speed 94 (original 82), bite 34 (original 26), packs split above 7 (original 6;
  9 starved them), breed above hunger 64, and even a pair goes for a Brachiosaurus cut off from its pod
  (+250) unless starving.
- **Hunger**: everyone 15% hungrier than the original rates (30% was tried and starved the island);
  Oviraptor x3 (0.39). Oviraptor now graze plants at full rate and raid nests only when properly hungry
  (under 60).
- **Eating shows**: blood flies when a carcass is torn at, and leaves scatter when a plant or tree is
  browsed.
- **No more circling food**: close to a still target (food, water, a mate) an animal turns straight to it,
  and neighbours' personal space pushes it aside less the nearer it is to where it's going.
- **Ankylosaurus** call for mates across 22,000 (was 11,500: the whole island).
- `--soak 60`, day 60: Dryosaurus 80, Parasaurolophus 97, Ankylosaurus 36, Brachiosaurus 35, Oviraptor
  55, Deinonychus 23, Baryonyx 33, T. rex 8, Utahraptor 11, Troodon 14.

### Round 15: panic, harder Ankylosaurus, worse wounds (asked for; all estimated)
- **Panic meter (0-100)** (round 16: halved, and only from fleeing and wounds). It builds steadily while
  fleeing or backing away: 4.5 x (1.5 - 0.11 x Aggression, at least 0.3) x (0.4 + 0.12 x the
  fearsomeness of the most fearsome enemy within 350; 3 when none is seen) per second. Each wound or bleed
  adds a little: half the percentage of its health lost, x the same (1.5 - 0.11 x Aggression) factor
  (losing 20% of its health adds about 10 for an average animal). Hunger and thirst don't count. Standing
  ground, mobbing or fighting add nothing by themselves. Otherwise it drains at 6 + 0.6 x Aggression a
  second. So a bold animal panics slowly, a timid one quickly, and a T. rex on its heels is far worse
  than a Deinonychus.- **Stumbling**: above 60 panic, a running animal stumbles with a chance of (panic - 60) / 40 x 0.35 (STUMBLE_RATE; 0.45 until 21 Dec 2026) a
  second: it loses most of its speed and does nothing at all for 0.6-1.4 s (a lurch and a puff of dust).
- **Blind flight**: above 75 panic, each time it picks where to run there is a (panic - 75) / 25 x 0.7
  chance (at most 70%) it bolts the wrong way - towards the steepest climb or into water - where it is
  slowed and easily caught.
- The panel shows a Panic bar and "(stumbling)" or "(panicking)"; panicking animals show trembling marks.
  The soak counts stumbles and blind bolts (round 16: about 430 and 1,170 in 60 days).
- **Ankylosaurus hit much harder**: the tail-club counter-blow is 105 (original 48) with a 22 s fracture,
  and its own strikes (fighting off predators, shoves) use a club of 70 (was 1.6 x body radius, about 23).
- **Wounds**: serious if over 12% of health (was 18%), otherwise a (3 x severity + 8%) chance (was 1.5 x
  severity). Bigger debuffs: speed - minor x0.82, serious x0.6, broken leg x0.28, limp x0.7, lost limb
  x0.5; attack - minor x0.9, serious x0.7, broken leg x0.6, limp x0.85, lost limb x0.7, one eye x0.85,
  blind x0.5; one lost eye cuts sight to x0.55.
- **Courtship**: a male seeking a mate moves at 70% (was 55%) and a wandering female heads to meet him
  halfway (solitary species were too spread out to find each other).
- `--soak 60`, day 60: Dryosaurus 102, Parasaurolophus 165, Ankylosaurus 38, Brachiosaurus 45, Oviraptor
  85, Deinonychus 45, Baryonyx 33, T. rex 7 (with young), Utahraptor 11, Troodon 38.

### Round 14: rex rivalry, egg thieves, water, waiting packs (asked for; all estimated)
- **T. rex rivals.** Two grown males that meet (outside courtship) weigh up: resolve = Aggression +
  3 x (own health fraction - rival's) + 0.75 x (own fearsomeness - rival's) +/- 1. At 6+ a rex attacks
  ("Fighting a rival"): bites at 55% of full strength with no holding back until the rival flees, dies or
  gets 700 away, and quits itself only below 35% - 4% per Aggression point of its health (Aggression 9+
  fights to the death; since 23 Dec 2026 it quits sooner, see "T. rex picks its fights"). A rex that is attacked fights back or, if its resolve is low, flees far (35 s,
  about 1,500 units, no sleeping on the way); one that is merely crowded by a stronger male just gives it
  room. Females, and a male with a female, simply keep their distance (no squabbles). Neither duellist
  sleeps mid-fight, a sleeping animal no longer wakes to shove a neighbour and doze straight off, and a
  female lets a courting male approach (before, rexes steered 1,300 apart even from a suitor and so never
  laid a clutch).
- **Oviraptor**: top speed 112, and they (and Troodon) start sharper (Oviraptor +2 Agility,
  Intelligence and Alertness; Troodon +1 Agility, +3 Intelligence, +2 Alertness; their young mostly
  inherit it). They smell nests at 2.2-2.8x sight, lurk 260 from a watched nest (in cover if any) and
  dash in when the guard is asleep, more than 160 from its nest, or looking more than 80 degrees away; they
  snatch an egg (worth 35) and run for 5 s. With no nest about they shadow the nearest herd of
  plant-eaters (setting off at 600, stopping at 340). A hunter's nest is robbed only when its parent is
  over 450 away, and a scarce species' eggs are left alone unless the raider is starving.
- **Guarding is tiring**: a parent on guard gains fatigue (0.55/s) and above 85 dozes off beside its
  eggs for 10-18 s.
- **Alertness and sleep**: a sleeper notices danger at 15% + 6% per Alertness point of its waking range
  (was a flat 35%); a sleeping guard may wake (3% x Alertness a second) when a raider creeps within 220.
- **Water**: fleeing animals pick a dry line (checked 150, 270 and 400 ahead) and only take to rivers,
  lakes or full ponds when there's no dry way out; clever ones weigh water at 600 x depth + 260. Baryonyx
  prefer it. Thirsty animals heading for water no longer steer round others.
- **Packs waiting at a herd's edge**: a raptor pack on a hunt that can afford to wait (hunger over 40)
  rings the herd, each member on its own bearing 1.5x striking distance from the quarry, and waits until
  the moment is right (opportunity over 40 + 25 x Intelligence) or patience runs out (it drains 1.3x as
  fast for a pack). Prey that spot them raise the alarm and flee as usual.
- Raptors were short of food after these changes, so their needs are eased: hunger burn Deinonychus 0.15
  (original 0.17), Utahraptor 0.12; they breed above hunger 72 / 68 (were 82 / 75).
- Boulders are no longer placed on drinking places, food plants or trees (animals were stuck trying to
  reach them).
- `--soak 60`, day 60: Dryosaurus 88, Parasaurolophus 205, Ankylosaurus 30, Brachiosaurus 42, Oviraptor
  44, Deinonychus 28, Baryonyx 33, T. rex 8 (2 clutches), Utahraptor 10, Troodon 40. The soak now also
  prints clutches laid and young hatched per species.

### Round 13: stronger T. rex, bolder raptor packs (asked for; all estimated)
- **T. rex**: health 640 (original 470), top speed 75 (original 67; 71 until 27 Dec 2026, when Jon asked for slightly more), bite 118 (original 92), and its
  wounds land 30% lighter.
- **Raptor packs take on giants.** In a pack hunt, a Deinonychus pack of 3+ or a Utahraptor band of 2+
  will go for an adult Brachiosaurus. (A sound, grown Ankylosaurus only when close to starving, since 24 Dec 2026.)
  Big game (health over 300) scores +110 per pack member, and a full Deinonychus pack is tempted by it
  even when not hungry. Packs call each other in more often (Deinonychus 50% hungry / 20% otherwise,
  Utahraptor 35% / 10%).
- **Courage in numbers.** A raptor on a pack hunt fights on until below 30% + 1.2% per Intelligence point
  of its health, and one with Aggression 6.5+ doesn't break off at all; a pack raptor struck by a
  mobbing herd backs off only if its Aggression is under 7 or it is under 35% health.
- A grown Brachiosaurus can't catch every member of a pack: its counter-blow lands on a pack raptor 35% of
  the time.
- `--soak 60`, day 60: Dryosaurus 130, Parasaurolophus 112, Ankylosaurus 38, Brachiosaurus 61, Oviraptor
  82, Deinonychus 32, Baryonyx 24, T. rex 12, Utahraptor 18, Troodon 57; 3 adult Brachiosaurus fell to
  predators (2 to T. rex, at least 1 to a Deinonychus pack).

### Round 12: new species, sight and stalking, scavenging, rocks (asked for; all estimated)
- **Ankylosaurus** are tougher: health 420 (original 295), armour lets through 30% of a bite (original
  45%), wounds land half as hard, and the tail club hits for 62 (original 48) with an 18 s fracture.
- **Oviraptor** top speed 96 (original 74).
- **T. rex and Brachiosaurus**: a rex will take an adult Brachiosaurus that is below 70% health, cut off
  from its pod (no other within 450), or when the rex is hungry (under 35) and bold (Aggression 6+). Its
  size no longer rules a giant out. A lone weak giant scores +150 (+200 if hurt), a healthy one with its
  pod -150.
- **Baryonyx** scavenge carrion lying in or within 260 of water before fishing (12/s, worth 1.3x hunger,
  unless something more fearsome is feeding there). When hungry (under 50) they go after any smaller
  non-hunter they can see (within 70% of sight) instead of fishing.
- **Stalking and patience.** Patience = 8 + 6.5 x Intelligence s (+20 Deinonychus, +15 Troodon,
  +8 Utahraptor). A hunter (Intelligence 3+) within 1-1.7x striking distance of unaware prey waits in the
  nearest cover until the moment is right: until the prey's opportunity score (grazing, drinking,
  straying, tired, hurt, young, asleep) beats 60 + 30 x Intelligence, or patience runs out.
- **Line of sight.** Tree canopies, thick undergrowth (not for animals of radius 18+, which stand above
  it) and boulders block sight, besides hills; within 60-70 animals smell and hear each other anyway.
  This works both ways: prey don't see hunters behind cover either. Fleeing animals prefer cover more the
  cleverer they are (+60 + 14 x Intelligence).
- **Searching.** A hunter that loses sight of its prey runs on to where it was last seen (staying "on the
  chase" for the first 1.2 s), then searches: clever ones (Intelligence 5+) check the nearest bushes,
  others cast about 60-180 around. It searches for 5 + 1.4 x Aggression + 0.5 x temper + 1.2 x
  Intelligence s (+8 once it has drawn blood), then gives up.
- **Boulders**: up to 2,600 tries, kept 30 apart, in every biome (most on the hills), radius 14-34 (x1.3 on hills). Animals steer
  round them and can't walk through them.
- **Utahraptor** (new): radius 13, top speed 78, health 250 (230 until 24 Dec 2026), bite 46, sight 400, 24 at the start in eight
  bands of three (12 in four until 23 Dec 2026). Bands split above 4 (Deinonychus 6), call each other in less often (25% when hungry, 6%
  otherwise, always for prey over 220 health), drop a pack target 900 from the band (Deinonychus 1300),
  and only one in four flanks. Prefers Parasaurolophus (+180); also takes Dryosaurus, Oviraptor, Troodon
  and young Ankylosaurus or Brachiosaurus. Its claws leave 5 s bleeding wounds. Fears only T. rex and
  Baryonyx; Deinonychus fear it. Art: rust-brown with a dark saddle, pale rosettes and chest, banded tail
  with a dark plume, white-tipped arm feathers, a snout ridge and quill ruff, orange slit eyes, huge
  sickle claws.
- **Troodon** (new): radius 6.5, top speed 84, health 68 (62 until 24 Dec 2026), sight 430, 18 at the start, solitary
  omnivore (plants, crabs, eggs). Keeps 160 from small animals and 320 from big ones and hunters, is wary
  of predators at 1.7x the usual range, never squares up to an intruder (it slips away), and hunts only
  when desperate (hunger under 25), and only small prey. Art: slender, long neck and tail with a pale tuft,
  speckles and pale flank stripes, folded feathered arms, small sickle claws, big amber eyes.
- **Deinonychus** are drawn at 86% of their size (the simulation size is unchanged).
- **Eating sounds**: crunching at kills and nest raids, munching while grazing or browsing, a snap and
  gulp when fishing; each animal every half second or so, about 6 a second in all, loudest first.
- **Ponds**: a pond hollow swallowed by a river or lake, or by the sea, is dropped. Ponds are drawn in
  soft layers that deepen towards the middle, with no outline, and ground tiles stay off them while full.
- `--soak 60`, day 60: Dryosaurus 76, Parasaurolophus 134, Ankylosaurus 33, Brachiosaurus 43, Oviraptor
  56, Deinonychus 18, Baryonyx 24, T. rex 12, Utahraptor 36, Troodon 46. A simulation step takes about
  1 ms with 400 animals.

### Steadier, more natural behaviour (round 11; measured with `--audit <days>`)
`--audit` runs the island and counts, per species and per animal-minute: action changes, flip-flops
(A -> B -> A within 3 s), sharp spins on the move (over 86 degrees in a quarter second), animals piled on
top of each other, time in the sea, impossible speeds, chases of one target over 45 s, sleeping or grazing
while being chased, and time stuck while meant to be going somewhere. Fixes, all estimated:
- **T. rex** no longer wakes, takes a step towards a herd and dozes off again (about 21 times a minute
  before): a sleeping or resting rex finishes its sleep, and only sets off tracking once fatigue is under
  66; a hungry carnivore that is asleep sleeps on unless starving (hunger 30 or less) or it has drawn blood.
- **Grazers** stay with the plant they're eating until it's down to 20% (Brachiosaurus: the tree they're
  browsing), instead of hopping to a neighbour whenever their scores leapfrog; one walking to a plant keeps
  to it unless another is clearly better (+15).
- **Keeping its distance**: once wary of a predator an animal stays wary out to 1.35x the range that made
  it wary. An animal already squaring up to an intruder doesn't flick to backing away; one that decides to
  back off from a stronger rival keeps backing off for 3 s.
- **Remembered places**: an animal heads back to a remembered meadow, fishing spot or hunting ground only
  when it has strayed over 500 (600 for hunting grounds) from it, and keeps going until within 150, so it
  doesn't step off and straight back. Baryonyx roam the banks up to 220 from water before returning.
- **Turning**: the direction an animal travels can swing at most 1.6 + 0.25 x Agility + 18 / body radius
  radians a second (x1.5 when fleeing, hunting or mobbing), and a sharp turn costs up to half its speed, so
  animals arc round instead of reversing on the spot; the body turns no faster than 1.4x that.
- **Fleeing**: every fleeing animal (not only clever ones) veers along the shore when its straight line
  away runs into the sea, instead of running in place at the water's edge.
- Result over 12 days: action changes per minute fell from 11.6 to 5.7 (Dryosaurus), 11.2 to 5.4
  (Parasaurolophus) and 30.1 to 6.4 (T. rex); spins fell 3-6x (Dryosaurus 3.7 to 1.0, Parasaurolophus 3.7 to
  0.6); the worst flip-flop is now 0.7 a minute (two rexes sizing each other up) against 20.9 before.
- `--soak 60`, day 60: Dryosaurus 120, Parasaurolophus 130, Ankylosaurus 40, Brachiosaurus 81 (browsers
  that finish a tree eat better; foliage still caps their breeding), Oviraptor 55, Deinonychus 21,
  Baryonyx 20, T. rex 9.

### Performance (round 10)
Measured with `--bench` (times each part of a frame at five zoom levels; `ISLA_BENCH_DAYS` picks the
island's age). The lag came from drawing, not the simulation: the map switched between picture sheets
thousands of times a frame and the graphics batches were small. Now scenery, plants, undergrowth and trees
are drawn grouped by sheet (shadows, rocks, plant sheet, tree sheet, shapes), batches hold 60,000 vertices,
dinosaurs under 4.5 pixels across are drawn as a three-shape silhouette, old blood is cleared 500 drops at a
time, footfall sounds are limited to about 14 a second, and day-skipping does at most ~25 ms of work a
frame (in the browser; on the desktop it now runs on a thread of its own: see "Herd cohesion, avoiding
hunters, clutches and CPU cores"). At zoom 0.5 a frame went from 39 ms to under 9 ms; on day 45 (375 animals) every zoom level draws in
about 8 ms, with a simulation step of about 1 ms.

### Resource overlay (V)
Every second, food in each 200 x 200 area is summed. Ground plants show yellow-green, tree foliage
teal, active drinking water blue, overgrazing brown; carcasses get a red ring (arc = meat left) and nests
a yellow ring. Herds (Y) show each group's name, size, destination, alarm and pack hunt target.
Territory (U) shows every solitary adult's personal space.

### Balance (`--soak 40`, seed 20261217)
Every species stayed above its minPop: on day 40 Dryosaurus 72, Parasaurolophus 57, Ankylosaurus 51,
Brachiosaurus 30, Oviraptor 52, Deinonychus 52, Baryonyx 34, T. rex 24. That run had 169 pack hunts, 293
waits in cover and 168 kills.

Source of truth: `W:\ArtCraft\isla_miedo\isla_mesozoica_ecological_simulator.html` (evidence
ev_d8e3f0df...). That file is an excerpt: whole sections were cut out and marked "... existing code ...".
`missingcode.html` is byte-identical to it (same SHA-256 a136f759...), so it adds nothing.
Everything marked **estimated** below was looked for in that excerpt and wasn't there.

### How the original was read (no decompiling possible)
The original isn't a compiled program. It's plain JavaScript in a web page, so it has no function
addresses and nothing for Ghidra to decompile:
- core_target_open: "A script or web page".
- native_strings_find and native_functions_list: refused, "not native machine code"
  (triage ev_066bdbc9...).
- js_app_map: 0 functions found, because the excerpt has no `<script>` wrapper (ev_4b38c353...).

The full source was read line by line instead (core_text_read, ev_d8e3f0df..., all 293 of 293 lines).
Sources below cite **line numbers in that file** (`L14`) in place of function addresses. Finding fnd_1.

## World
| value | number | source |
|---|---|---|
| World size | 26450 x 18600 (was 21600 x 15200; made 50% bigger by area, see below) | L6-7 WORLD_W / WORLD_H |
| Terrain cell | 50 | L8 CELL_SIZE |
| Grid | 529 x 372 (was 432 x 304) | L9-10 ceil(W/50), ceil(H/50) |
| Sea level (elevation) | 0.20 | L132 `if (elev > 0.20)` |
| Coast band | elevation < 0.232 | changed on purpose: the original's L142 `elev < 0.30` is narrowed for natural beaches, as the person asked |
| Highlands | elevation > 0.56 | estimated (the threshold line was cut from the excerpt) |
| Height of elevation 1.0 | 1500 world units | estimated (used for slopes; the original has no slope rule) |
| Drinking spots | every 6th fresh-water cell (`(gx+gy)%6==0`) | L135-140 |
| Plants | 8200 x area scale (12,287) | L151 |
| Brush cover | 3200 x area scale, radius 18-38 | L157-159 |
| Trees | 4600 x area scale placement attempts | L165 |
| Spatial hashes | plants 280, trees 300, cover 280, creatures 340 | L108-111 |
| Original water layout (replaced) | 7 oases (r 4.0-4.5 cells), 4 permanent springs (r 3.8-4.2 cells) at fixed spots, one peak at 0.24 of the grid | L114-128; replaced by the natural generator below, as the person asked |

### Line references for the other sections
- Species table: L14-95 (SPECIES_DEF). Every per-species number below is copied exactly.
- Camera: L97-106 (start 0.52/0.50, zoom 0.72, min 0.065, max 2.4, vx/vy). Min zoom is now 0.053 so the
  bigger island still fits on screen.
- Starting groups: L172-193. Baryonyx spacing L199-210, T. rex L212-223, Ankylosaurus L226-234,
  Oviraptor L236-245. Spawn scale 0.86 + rand x 0.14 (T. rex 0.88 + rand x 0.12), L208/221/232/243.
  Sexes alternate as in the original: Baryonyx even index male, the others even index female.
- findSpacedLandPoint(prefs, rules, 75, 900), L207: 75 tries is copied. The meaning of 900 isn't in the
  excerpt, so it's used as an edge margin (estimated).
- Herd relocation scoring: L247-263. Overcrowding: L265-275. Herd joining (1900): L276-280.
- T. rex herd-scent tracking (hunger < 72, range 5600): L282-287.
- Fast-forward (dt 0.25, 45 s/day, 75 steps/chunk): L288-291.

### Natural terrain (new, as requested)
The original used one fixed peak and hand-placed rivers, oases and springs at fixed grid fractions. This
version uses a domain-warped fractal landmass with a noisy coastline, ridged mountain chains, 2-3 volcanic
cones at random spots, and a blur pass. A priority flood fills hollows and gives every cell a downhill
neighbour. Rain flows down that slope, so rivers form where enough water collects (more than 340 cells'
worth; wider past 1600 and 6000). Lakes form in hollows deeper than 0.010, and puddles under 4 cells
are removed. 9 seasonal ponds are carved into lowland hollows, replacing the original's 7 fixed oases.
Moisture comes from distance to fresh water plus noise and an east-side rain bias, and it decides jungle
or plains. (This is now the *classic* generator, `ISLA_TERRAIN=classic`; its seed-20261217 island is the
reference the natural generator is calibrated to. On it only 2 of the 9 ponds survive: most dents become
lakes or meet a river.)

### Random natural islands, calibrated to the reference (asked for by the person)
Every new island (each start, and F5) has its own shape, but the same land area and roughly the same
proportions of biomes, fresh water and resources as the reference island (the classic generator's island
for seed 20261217, the one the tests and screenshots use).
- **Shape** (all from the seed): the landmass is turned to any angle, stretched x0.84-1.2, set off-centre
  (up to 0.1 of the map), and 0 to 2 lobes are softly joined to it (peninsulas, a second massif). Coast
  warp and wiggle vary, and its shores fade out along a rounded, ragged line before the map's edge. The
  shape is sized so its own coastline encloses about the reference's land. Ridges vary in spacing and
  height; 2-3 volcanic cones are set on solid land. Rain comes from a random quarter (the reference's
  from the east).
- **Calibration:**
  - Heights: every cell's height is replaced by the reference's height at the same rank (257 stored
    quantiles, `src/ref_elev_q.in`), keeping the island's own order. So land (45.8% of the map), beaches
    (elevation < 0.232) and highlands (> 0.56) come out the same.
  - One landmass: stray islets are sunk and the heights matched again, until only one island is left.
  - Lakes (superseded 25 Dec 2026, see "One to three lakes" below): the hollow depth that floods as many cells as the reference's lakes (556), between 0.004 and
    0.12 (the reference uses 0.010).
  - Rivers: the gathering of rain that gives as many river cells as the reference (3598); widths scale
    with it (the reference: 340, wider past 1600 and 6000).
  - Seasonal ponds: placed in lowland hollows clear of rivers, lakes and the sea (carved after the
    lakes are found, so they don't become lakes) until they cover the reference's 82 cells; the last is
    made just big enough.
  - Jungle: moisture is shifted so jungle is 57.4% of the lowland, as on the reference.
- Plants (8200), brush cover (3200), trees, boulders, fish and crabs are set out by biome as before, so
  they follow. 16 islands (`--terrain-stats 16`): land 45.8% on all; coast 7.6-8.1%, plains 32.8-33.1%,
  jungle 44.2-44.5%, fresh water 7.0-7.1%, highlands 7.5-7.9% of land; river 3596-3599 cells, lake
  554-556 (one island with an unusually deep basin keeps 1128), ponds 82-92 cells; fish 396-457, crabs
  293-346, trees 1369-1522, boulders 184-238 (reference: 394, 324, 1420, 202). The classic generator on the
  same 16 seeds: land 39.9-49.5%, highlands 0.8-7.9%, lakes 209-5755 cells, 0-6 ponds.
- A natural island takes about 0.2 s to make. Saves keep their own island.
- Test options: `--terrain-stats <n>` (the reference and n islands side by side; it also writes the
  reference's measured heights to `ref_elev_q.measured`, to refresh `src/ref_elev_q.in` if the classic
  generator ever changes), `--terrain-png <seed> file.png` (a picture of an island, no window needed),
  `ISLA_TERRAIN=classic` (the old generator, desktop only).
- Not soak-tested for balance (the person asked to skip a detailed ecological test of it).

## Time
| value | number | source |
|---|---|---|
| Day length | 45 s | `totalSeconds = days * 45` |
| Fast-forward step | 0.25 s | `const dt = 0.25` |
| Fast-forward chunk | 75 steps per frame | `stepsPerChunk = 75` |
| Season length | 6 days | estimated |
| Season cycle | Early Rains, High Wet, Bloom, Dry Spell | names from breedSeasons and `weather === 'dry'`; order estimated |
| Weather | Mild / Monsoon / Dry, rolled daily by season | estimated |
| Seasonal ponds | fill in Mild/Monsoon, dry in Dry (2 days to change) | behaviour from comment; rate estimated |
| Plant regrowth | 0.12 food/s, x1.6 monsoon, x0.35 dry, x1.3 bloom | estimated |
| Night | 21:00-05:00, herbivores rest (burn x0.6) | estimated |

## Camera
| value | number | source |
|---|---|---|
| Start | (0.52 W, 0.50 H) | cam.x / cam.y |
| Zoom | 0.72 (min 0.065, max 2.4) | cam |
| Pan inertia | vx / vy smoothing 8/s | cam has vx/vy; rate estimated |
| Pan speed | 900 screen px/s | estimated |

## Species (all from SPECIES_DEF)
| species | radius | max speed | health | hunger burn | thirst burn | move cost | vision | start | min | max | lifespan |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dryosaurus | 8 | 66 | 54 | 0.28 | 0.25 | 0.34 | 255 | 52 | 32 | 100 | 1020 |
| Parasaurolophus | 13.5 | 54 | 136 | 0.24 | 0.22 | 0.34 | 250 | 48 | 30 | 92 | 1300 |
| Ankylosaurus | 14.5 | 39 | 295 | 0.10 | 0.10 | 0.20 | 230 | 24 | 18 | 52 | 1650 |
| Brachiosaurus | 24 | 30 | 560 | 0.16 | 0.15 | 0.26 | 310 | 16 | 12 | 36 | 2050 |
| Oviraptor | 7.5 | 74 | 88 | 0.13 | 0.11 | 0.22 | 305 | 28 | 20 | 60 | 1060 |
| Deinonychus | 10 | 82 | 112 | 0.17 | 0.17 | 0.30 | 390 | 24 | 16 | 56 | 1320 |
| Baryonyx | 15 | 60 | 245 | 0.09 | 0.08 | 0.20 | 360 | 16 | 12 | 36 | 1620 |
| T. rex | 21 | 67 | 470 | 0.075 | 0.095 | 0.20 | 470 | 12 | 8 | 28 | 1900 |

Growth time, breeding ages, mating-call range, breeding seasons, preferred biomes, solitary, territorial
radius, temperament, clutch size (2) and colours are copied as well (see `src/species.rs`).

Starting groups (original): Parasaurolophus 8 herds of 6, Dryosaurus 6 drifts of 6 + 2 of 5 (one each staged
near the camera), Brachiosaurus 4 pods of 4, Deinonychus 6 packs of 4. Solitary spacing: Baryonyx 1550 apart
and 750 from packs. T. rex 1150 from the stage, 2250 from rexes, 1250 from other predators and 850 from packs.
Ankylosaurus 560 apart and 520 from predators. Oviraptor 420 apart and 580 from predators and packs. Scale
0.86-1.0 (rex 0.88-1.0).

## Movement and needs
- Desired speed = max speed x pace (flee/hunt 1.0, thirsty 0.55-0.8, mate 0.55, migrate 0.5, stalk 0.5,
  forage 0.4, wander 0.35, graze 0-0.42), estimated.
- Acceleration: 3/s smoothing, estimated. Wading in fresh water x0.55 (Baryonyx x0.9), estimated.
- Juvenile speed x(0.6 + 0.4 growth). Very hungry or thirsty x0.8. Badly hurt x0.7. Final hunting sprint
  x1.1. All estimated.
- **Uphill (new rule):** speed / (1 + 3.0 x grade). Downhill x(1 + 0.6 x min(grade, 0.25)).
- **Hunger:** hungerBurn x rest x (1 + 2 x moveCostMult x speed fraction x effort). **Effort** = 1 + 8 x
  uphill grade (new rule). The formula's shape is estimated; hungerBurn and moveCostMult are original.
- Thirst: thirstBurn x weather (dry 1.4, monsoon 0.7) x (1 + moveCostMult x speed fraction x effort),
  estimated.
- Hunger and thirst run 0-100 (100 = full); `c.hunger < 72` means hungry (original). Starving costs 1.2%
  of max health per second, no water 2%, and well fed regains 0.4%. All estimated.
- Herds relocate when the grazing timer ends, food runs low, or they're overcrowded. Overcrowded means
  another herd within 760 (same species) or 500 (other species) when yours is smaller or has the higher
  id, except at a river in dry weather (original). Target scoring (original): travel under 600 scores
  -1.4 per unit, travel over 6400 scores -0.25 per unit, another herd closer than 1450 scores -2.4 per
  unit, else +0.25 x min(distance, 3200). Added: food, water nearby, and -1.2 per unit of climb.
- Orphans join the nearest herd of their species within 1900 (original).
- T. rex tracks herd scent up to 5600 when hunger < 72 (original). Deinonychus packs track herds up to 6000
  (estimated).

## Hunting and breeding (all estimated: these sections were cut from the original)
- Carnivores hunt below 60 hunger. They eat carcasses first. Chases give up after 30 s, then rest 20 s.
- Bite: radius x 1.6 x size every 1.1 s. Ankylosaurus armour x0.45. Adult Ankylosaurus strikes back 18,
  adult Brachiosaurus 22. Only a T. rex attacks those adults.
- Prey in brush cover are seen at half range. Baryonyx fishes in rivers (+0.9 hunger/s).
- Oviraptor raids other species' nests (+25 hunger per egg, one every 4 s).
- Breeding happens in the species' seasons, between breedMinAge and breedMaxAge. It needs hunger > 55,
  thirst > 50, health > 60% and population under maxPop. Males answer within matingCallRange (original
  numbers). A clutch of 2 hatches after 60 s + 25% of growth time. Mother cooldown 360 s, father 180 s.
- When a species falls below minPop, 2-3 migrants arrive once a day.

## Round 3 additions (asked for by the person; all numbers are design choices, not from the original)

### Lifespan retime
- Lifespans, growth times and breeding ages are x2.4 (`LIFE_SCALE`). The original mean lifespan of 1490 s
  becomes 3576 s, about one real hour at x1. Natural death comes at lifespan x (0.9 + 0.025 x Hardiness).
- Breeding cooldowns stretch too: mother 864 s, father 432 s. Incubation is 60 s + 25% of growth time.
- Breeding stops once the population plus eggs already laid would pass maxPop.

### Personal stats (1-10)
- Newborn stats: per stat, 65% inherited (mother 50%, father 25%, average 25%) plus a normal(0, 0.7)
  nudge; otherwise a fresh normal(5.5, 1.7). Rounded and clamped to 1-10. Founders roll normal(5.5, 1.7).
  A fresh roll adds the species' starting bonus (`species_bonus` in `src/sim.rs`), for hatchlings too since
  28 Dec 2026; before, only founders and newcomers had it, and it was gone from a species within about 8 days.
- **Gifted hatchlings** (Jon, 28 Dec 2026): one hatchling in three (`GIFTED`), of any species, gets one of its six
  stats at 8, 9 or 10 (60%, 30%, 10%) unless it is already higher, and can pass it on.
  Tested on 8 islands x 24 days: hatchlings with a stat of 8+ went from 76% to 89%, with two or more from 39% to 58%;
  average stats rose by about 0.35, the islands held as many animals as before.
- Age decline from 70% of lifespan: loss = min((life - 0.7)/0.3, 1.3) x 3.5 x (1.15 - 0.09 x base
  Hardiness), applied to every stat (minimum 1). Hardiness 10 loses about 0.9 at most; Hardiness 1 loses
  about 4.8.
- Hardiness: max HP x (0.7 + 0.06 H), slows decline, extends lifespan.
- Strength: bite damage x (0.6 + 0.08 S); counter-strikes scale too.
- Agility: max speed x (0.8 + 0.04 A).
- Intelligence: chance to stalk from downwind = I/10 x 0.9. Stalking stealth cuts the prey's notice range
  by 4.5% per point. Flee routes avoid climbs, deep water and the sea and seek cover (chance I/10).
  Grazers prefer healthy patches.
- Aggression: chase persistence 18 + 3 Ag s; bolder hunters accept worse odds; Ag >= 6 parents
  stand their ground at the nest. Faster temper, less wary.
- Alertness: sight x (0.75 + 0.05 Al); herd-scent tracking range x (0.7 + 0.06 Al).
- Fearsomeness F = the kind's own x (0.75 + 0.045 x (Hardiness + Strength)/2) x (0.6 + 0.4 growth) x health
  factor. Hunters score prey -165 x (its might / their side's, up to 2) x (1.3 - 0.1 Ag); prey keep
  further from fearsome predators. Drawn x(0.85 + 0.015 x (Hardiness + Strength)) bigger, which is cosmetic only.
- Looks: hue +/-0.12, brightness 0.78-1.22, pattern (plain, stripes, spots, saddle), tail, head, neck
  and crest proportions, spine spikes. 70% inherited from the parents.

### Senses and wind
- Wind veers slowly: base + 0.9 sin(t/600) + 0.4 sin(t/170).
- Notice range = sight x (1 + 0.3 x downwind). Hills that block the line of sight cut it to
  x (0.3 + 0.4 downwind): scent only; walls do the same, and a window shortens it (see Windows). A stalker in cover cuts it x0.65.
- Prey flee hunters that target them or come close. They keep away (walking) from any visible predator
  within sight x (0.3 + 0.03 F) x (1.2 - 0.04 Ag), halved for well-fed predators.

### Personal space and temper
- Radius = territorialRadius (original) x (0.35 + 0.05 Ag) + 2 body radii; T. rex x2.5.
- Temper rises (0.08 + 0.05 Ag) x (0.6 + temperament) per second while an intruder is inside without a
  reason (one behind a wall or a window doesn't count). It's faster for other species (x1.4), if the intruder is approaching (x1.3) and rex-on-rex (x2);
  shared water or carcass x0.3. It falls 0.5/s otherwise. Hungry or thirsty animals ignore it.
- At temper 5: roar and charge, unless the intruder's side is mightier than its own x (0.93 + 0.067 Ag) (then back off). A
  shove deals 25% of a bite but never takes the victim below 25% health. The victim flees, or retaliates
  if its Aggression beats the shover's by a random 0-3.
- Steering: predators keep 450 apart, rexes 1300 (unless mating). Rexes skip herds another rex is
  working. Rivals give way at carcasses. Hunters avoid prey another hunter has claimed. Deinonychus packs
  avoid other packs' targets.

### Vegetation and water
- Plant vigour 0.15-1 (0.05 before the balance pass): below 15% food it drops 0.006/s (overgrazing);
  above 33% (was 50%) it recovers 0.0012/s x weather. Regrowth = 0.12 x weather x vigour. Overgrazed ground is drawn as bare patches.
- River depth = ln(flow/200)/ln(80), 0.12-1, with banks x0.55. Lake depth = (filled - ground)/0.035.
  Wading speed x (1 - 0.75 x (depth - 0.01 x body radius)), minimum 0.22; Baryonyx x (1 - 0.25 x depth).
  Swimming adds up to 60% to the movement hunger cost.

### Washed ashore (replaced in wave 1 by recolonisation from the sea, below)
- (Before wave 1) Each day, per species: 0.6% chance, or 35% if there's no adult breeding pair. The arrival
  landed on the coast at hunger 12-28, thirst 30-50 and 70% health, with Hardiness normal(8, 1.2) clamped to
  6-10. It took the missing sex when there was no pair.

### Forecast
- 3 copies of the island run 10, 30 or 90 days on background threads with different random seeds. Each
  day records counts per species, juveniles/adults/elders, births, deaths, kills and mean stats.

### Round 4 additions (asked for by the person; design choices, estimated)
- **Calorie need**: hunger burn x (body radius / 14)^1.5 (since 22 Dec 2026 ^0.3 below radius 14, where it was 1:
  see "Appetite follows body size"). An adult Brachiosaurus is about
  x2, a T. rex about x1.7, Baryonyx and Ankylosaurus barely above 1, small species 0.8-0.9. Brachiosaurus
  eat foliage at 7 x that factor per second, and tree foliage regrows 0.08/s.
- **Fight or flight**: courage = Aggression/10 x (0.5 + odds) + 0.03 x herd size (up to 8) + 0.5
  (armoured or giant adults, or a parent with Aggression 6+ on a nest). odds = own might /
  (predator's might x sqrt(pack size)), up to 2.5. Courage < 1: flee. Otherwise stand
  ground and close ranks. With Aggression 8+ and odds > 0.8, charge and strike the predator for 30% of
  a bite every 1.5 s, which never takes it below 30% health. A hurt predator (< 45% health, Aggression
  < 7) facing defenders breaks off for 15 s.
- **Herd stampede**: one member noticing a threat raises the herd alarm (8 s), which reaches every member
  within 2500. Other plant-eaters' herds within 700 hear it too. A fresh alarm sends the herd 1800 units
  directly away from the threat; Brachiosaurus pods hold their ground. Fleeing members steer 35% toward
  the herd's centre to stay together.
- Threats now include a hungry predator running toward the animal (above 60% of its top speed); a
  careful stalk doesn't count. Baryonyx only take prey in or within 120 of water.
- Tooltips: hover a stat in the creature panel for what it does for that animal (with its numbers and
  any loss to age), or a column header in the Elders / Bookmarks windows.
- `--soak 40`: every species stayed near or above its minPop (Deinonychus dipped to 15 against 16),
  with 300 stampedes and 82 kills.

### Balance check (`--soak 60`, seed 20261217)
Every species stayed between its minPop and maxPop for 60 days: 142 kills, 390 births, 3 washed ashore,
about 40 temper shoves a day, and 24 of 8200 plants overgrazed at day 60.

### Balance pass: no catastrophic crashes (1000-day tests)
Asked for by the person: species may dwindle, but should rebound on their own as prey and predators
change, without regularly coming close to extinction. Tested with `--soak 1000` on several islands
(`ISLA_SEED`), using the per-species SUMMARY the soak now prints. Causes found and changes made:
- **Overgrazed ground never came back.** Vigour fell to 5%, and at 5% a meadow regrew too slowly to reach
  the 50% it needed to regain vigour, so stripped ground stayed dead and the island's plant food
  ratcheted down (a third or more of all plants by day 1000; the island shrank from ~390 to ~255
  animals). Now the floor is 15% and vigour returns above 33% full.
- **Crowding held solitary kinds at their minimum.** Calling mates from across the island gathers them,
  and more than 4 of their kind within 1500 stopped breeding (Troodon: 2), whatever their numbers.
  Solitary kinds now allow 6 (Troodon 4), and any species below its minPop allows twice its limit.
- **Hunters bred until prey crashed.** The island-wide bar was 1.5 prey per hunter (Velociraptor 1.3) and
  the island sat right at it. Now 2.2 (Velociraptor 2.1; Baryonyx, mostly fish-fed, 1.5). A hunter kind
  below 1.5 x minPop is exempt, so slow-breeding apex hunters keep a margin.
- **Hunters all starved at once after a crash.** An adult hunter with no meal and hunger under 30 now
  lives on small game and scraps (2.5 x its resting burn, up to 40): alive, but too hungry to breed, so
  hunters dwindle through age instead of dying together.
- **Scarce prey were hunted out.** A species at up to 1.15 x minPop is now spared unless the hunter's
  hunger is under 20 (was 34; nest raiders 30), and it never draws a pack call.
- **Scarce hunters couldn't rebuild.** Below minPop a hunter breeds at 8 less hunger and with half the
  usual prey in its territory.
- **Plant-eaters overshot their meadows.** They stop breeding at 540 island food per grazing mouth
  (Psittacosaurus 600), up from 480 (520).
- **Starving hunters chased until they dropped.** A hunter under 12 hunger that hasn't drawn blood now
  breaks off and forages instead (T. rex starvation deaths fell from ~56 to ~16 per 1000 days).
- Tried and dropped: easing Utahraptor's breeding bar to Deinonychus', and giving hunters the low-numbers
  egg bonus below 1.5 x minPop. Each helped one apex hunter and pushed the other down: T. rex and
  Utahraptor compete for the same large prey.

Results, `--soak 1000` (baseline: 4 islands; final: 8 other islands, seeds 9-16):
- Days with a species below a quarter of its minPop, per island: 61 -> 2.1.
- Migrants washed ashore per island: 230 -> 90 (about 70 of those are the ordinary random arrivals).
- Island total: shrank from ~390 to ~255 animals -> holds at ~495 early, ~450 late; lowest 134 -> 282.
- Islands where a species fell to 3 or fewer: every plant-eater, Baryonyx and Oviraptor 0/8; Troodon and
  Deinonychus 1/8 (a day or less); Velociraptor 2/8 (about a day); T. rex 4/8 and Utahraptor 5/8, the
  remaining weak spot (13 and 40 days per island, against 90 and 62 before).
- Numbers still swing (spread about 0.2-0.5 of the mean): booms and busts remain, without the crashes.

### Herd cohesion, avoiding hunters, clutches and CPU cores (asked for by the person; design choices)

- Cohesion (every herd, troop and pack): a member's leash is 200 + 16 per member (Brachiosaurus 260 +
  16), up to 12 members. On the move, a member beyond the leash heads for the body of the group (120
  ahead of its centre) at 0.62 of top speed, and one more than 0.55 x leash ahead of the centre eases
  off to 0.22. A tired member (fatigue 74-95) beyond the leash walks back before it sleeps. Plants beyond
  the leash lose (0.12 + 0.02 x Int) per unit of the overshoot from their score, scaled down with hunger
  (none below hunger 25). Fleeing with the herd blends 0.25 + 0.04 x Int (up to 0.6) of the way to its
  centre (was 0.35). In 1000-day tests the share of members more than 400 from their group's centre fell
  from 52-64% to 15-25%.
- Avoiding hunters it can see (plant- and egg-eaters; only hunters in actual sight count, so one
  behind a hill, a boulder or in cover can still be walked into):
  - Berth: (140 + 4 x hunter radius) x1.3 if awake x1.4 if phobic, then x(0.8 + 0.06 x Int), or out to
    (0.11 x Int - 0.15) of the hunter's own sight if that is more (x0.6 resting or eating, 0 asleep),
    so a clever animal keeps out of the hunter's view. It judges a moving hunter by where it will be
    0.12 x Int seconds ahead.
  - Detour: it goes round the nearest hunter in its path; with chance Int/10 it weighs both sides
    against every hunter in view and takes the safer.
  - Swerve: on the move (fleeing too), it veers from hunters within 70 + 14 x Int + 6 x Alertness,
    weighted (1 - d/reach)^2 x (0.2 + 0.16 x Int), x1.5 for one on the hunt.
  - Flight: the escape heading adds every other hunter in view (weight grows with Int: none at 2, full
    at 8), and the clever flight line also keeps clear of them all.
  - Wary distance x(0.75 + 0.07 x Int); with hunters about, plants in cover get +5 per Int point over 3;
    in a herd of 3+, a member with a hunter in view slips round to the far side of the group (none at
    Int 3, half way at 6, all the way at 9).
  - Result (1000-day tests): with a hunter in sight, plant-eaters of Int 7-10 came within 120 of it
    10-10.5% of the time, Int 1-3 13.4-14.8%; catch risk x1.11-1.14 for Int <= 3, x0.92-0.99 for Int >= 7.
- Clutches: Dryosaurus 3 eggs + up to 3, Parasaurolophus 3 + up to 2 (both 2 + before 24 Dec 2026). Each extra egg comes with chance
  (food per grazing mouth - 600) / 600, 0 to 1 (always when the species is below its minimum). Fixed
  bigger clutches let Parasaurolophus overgraze the island and starve Psittacosaurus down to 4-6. Tests:
  Dryosaurus hatchlings +35%.
- CPU cores (desktop): each step first works out every animal's view of the hunters around it (the
  danger scan and the hunters each can see) across all cores, about 30% of a step's work. Day-skipping
  (N/M) runs on its own thread while the window keeps drawing from a copy refreshed ten times a second;
  names, bookmarks and log lines made meanwhile are passed to it. The forecast (G) runs one copy of the
  island per core, 3 to 8. The browser has no threads, so there everything runs one after another.
- Message panel: as wide as the button row (742, less on a narrow window), with long messages wrapped.

### Fish, herds, Velociraptor and flicker fixes (asked for by the person; design choices)

- **Fish, a little scarcer and easily fished out.** A quarter of the permanent-water spots hold bank plants
  instead of a shoal, and a shoal holds 32 (was 40). Shoals regrow 0.15/s (was 0.24, with x1.8 below 20%),
  scaled by a stock vigour: a shoal fished below 15% loses vigour (0.01/s, never below 0.35), which comes
  back (0.002/s) only while it is more than a third full, so an overfished pool stays poor for a while.
  A Baryonyx fishes 9/s (was 7.2). Crabs are unchanged.
- **Baryonyx and fish.** With fish scarcer, Baryonyx turned on the land animals and boomed (to over 100,
  hunting Dryosaurus and Psittacosaurus down). They now breed only while the island's fish come to at
  least 300 per Baryonyx (weighted by size; about 40 of them on a full stock), unless they are fewer than
  twice their minimum (a hard stop let one big generation grow old together and die off at once).
- **Small herds (Dryosaurus drifts, Psittacosaurus troops):**
  - The young keep to the middle: their places in the group are drawn in to 35% of the usual distance
    for a hatchling, growing out to the full spread; fleeing, they pull 0.25 more towards the centre.
  - A member cut off on its own (outside the leash, no group-mate within 150) makes for the nearest
    group-mate rather than the group's centre (after a scatter that may be empty ground, or where the
    hunter is), calling now and then, so a scattered troop gathers up again.
  - On the move, the group waits for its stragglers: while its rearmost member trails more than the
    leash behind, everyone ahead of the centre eases to 0.3 of top speed.
  - A Dryosaurus drift wheels away as one: each fleeing member turns its line 45% (+3% per Int point, up
    to 75%) onto the drift's shared escape line, straight away from the alarm from the drift's centre.
  - A drift or troop moves on when the food within 450 of it on plants worth walking to (a quarter full
    and at least 4) runs low; bare stubs used to count, which kept drifts on stripped ground where hungry
    Dryosaurus spent 70% of their time walking 100-300 between meals and 4% eating. (Bigger herds keep
    the old count: moving them on as readily left T. rex, which track herds by scent, arriving late.)
- **Dryosaurus band together for safety.** A drift of 4 or fewer within 1600 of another joins it (up to
  10 together); drifts split above 11 (was 10); a lone Dryosaurus joins a drift up to 3500 away (was
  1900). A hunter other than T. rex scores a Dryosaurus within 250 of its drift's centre 35 lower per
  member over 3 (up to -280): many eyes, and too many bodies to single one out.
- **Sentries take turns.** A quarter of an alerted herd stands sentry at a time, changing every 5 s (they
  were picked by a fresh roll every step, so each member flicked between watching and grazing).
- **Velociraptor and Psittacosaurus.** Psittacosaurus are the Velociraptor's staple: +240 to its score,
  hunted whenever the raptor's hunger is under 82 (not only when hungry or the mark is easy), always
  calling the pack in, confused by a scattering troop 40% as often, and spotted frozen in cover from 42%
  of sight (others 30%). In a fight a Velociraptor bites a Psittacosaurus for x1.35, takes 40% of its
  counter-bite and half its defensive lunges, fights on to 18% health (bold or in a pack: to the end),
  and is only driven off below 20% health.
- **Packs finish the job.** When a member of a Deinonychus or Velociraptor pack bites a quarry, the whole
  pack is called onto it. While a pack-mate has drawn blood, no member drops out over the chase's length,
  the distance from the pack or a scattering troop, and one member giving up no longer calls off the
  rest. A pack presses home rather than shadowing a bleeding quarry (a lone clever hunter still does).
  (A pack would bite once and then drift off: one member giving up ended the hunt for all, and the biter
  hung back to let the wound bleed.)
- **Flicker fixes** (an animal switching to something else and back within a second):
  - Snapping up small prey: an adult hunter started below hunger 30 and stopped at 30, so one mouthful
    took it over and a moment's hunger brought it back - every step. It now keeps at it up to 39 (young:
    55 to 72), and a starving hunter that has given up the chase forages on until 22 (was 12 both ways).
    Snapping flickers in 400-day tests: about 200,000 -> about 500.
  - A hunter keeps a quarry it is after while its hunger is within 8 of the mark that made it fair game.
  - A male after a mate keeps at it down to hunger 50 and thirst 45 (starts at 55 and 50), keeps to his
    chosen female down to her hunger 45, and re-makes the crowding and food check every 2 s.
  - A hunter sets off along a blood trail for a drop more than 80 away and follows it on to within 25.
- Results (`--soak 400`, islands 11-14, before -> after): Dryosaurus lowest 24/6/28/15 -> 21/14/29/22,
  days below minPop 4/34/1/7% -> 5/16/1/3%; Psittacosaurus lowest 22/16/9/35 -> 21/14/23/22, days below
  minPop 2/14/14/0% -> 1/9/1/1%; Velociraptor kills of Psittacosaurus up about 40%; Baryonyx back to
  their usual numbers; no species spent a day below a quarter of its minPop (4 before). T. rex fell to 2
  on one island (6-7 before): still the weak spot the 1000-day tests found.
- Soak report additions: flickers (all, through snapping, and the commonest pairs), Velociraptor kills of
  Psittacosaurus, Baryonyx kills, what hungry Dryosaurus were doing, and fish per Baryonyx in the day line.

### Safer ground, rain ponds and straighter paths (asked for by the person; design choices)

- **Memory of danger and good meadows, made sturdier** (so Dryosaurus and Psittacosaurus settle into the
  safer parts of the island on their own):
  - Stronger and longer: bitten 10 days (was 6), saw a blow land 5 (was 3), up to 30 (was 15); still
    fading a day at a time. The berth round a place of danger is 400 + 10 per day of memory left (450 to
    700; was a flat 450).
  - Never crowded out: up to 2 of the 4 memory slots hold places of danger, and a new one always gets in
    (it used to need a slot no stronger than itself, so an animal with four well-used meadows and
    watering places could learn no danger at all). A new meadow or watering place never pushes out a
    place of danger.
  - Learning sours meadows: a remembered meadow inside a newly learned place of danger loses as many
    visits as the days of fear learned, and a meal eaten inside a feared place doesn't count as a meadow.
  - Herds learn together: when a plant-eater herd hears a fresh alarm call from its own herd or a herd
    close by, every waking member remembers the place for 2 days.
  - Herds steer by what their members know: when a plant-eater herd picks where to go next it pools its
    members' memories. Each remembered place of danger costs a place 40 per day of memory (fading out to
    its berth + 700) and a route through it 12 per day; a remembered meadow nobody fears adds up to 22
    per visit (up to 15 visits, fading out to 700). Its three best known meadows are always among the
    places it weighs.
  - Herds leave feared ground: a plant-eater herd (not Brachiosaurus, which hold their feeding grounds)
    moves on when the days of danger its members remember round its centre add up to more than 3 per
    member + 6.
  - Safer water: a plant-eater that isn't parched (thirst 15+) or starving passes up water inside a place
    it fears for the nearest it doesn't fear, if that is no more than twice as far (+600).
- **Rain ponds.** Now and then rain fills a shallow pond on open land (plains, jungle or highlands, not in
  or beside other water, not round a tree or boulder), the best of 14 places, favouring dry country far
  from rivers and lakes, at least 2500 from another. Chance a day: High Wet 32%, Early Rains 26%, Bloom
  18%, Dry Migration 2% (x1.6 in a monsoon); at most 4 at once. 70-140 across when full; it fills in half a
  day, holds, and shrinks over the last 40% of a 19-24 day life (dry weather ages it 1.5x as fast), so most
  last about 19 days. Animals drink from it (it counts as water for herds choosing where to go, except in
  the dry season's trek to permanent water); plants under it are drowned until it recedes, and plants
  within 3x its size grow 1.6x as fast while it is more than a fifth full. Shown on the map, the minimap
  and the resource overlay (a ring that empties as it dries). Saved after the history, where older builds
  ignore it. Test option: `ISLA_POND=1` (or a share of its life, e.g. `0.8`) with `--screenshot`.
- **Straighter paths** (animals took long, roundabout routes to food, water, mates and prey):
  - Turning was tied to the step size: the wanted heading could swing turn_rate x dt a step, but the
    velocity then moved only 3 x dt of the way to it, so the real turning speed went with dt squared.
    At the soak's 0.25 s steps that was 0.75 of the intended rate; at the window's frame-time steps
    (1/60 s) about a fifteenth (a quarter of a radian a second), so animals swept wide arcs to anything not
    straight ahead. Direction and speed are now handled apart: the direction turns at the intended rate
    and the speed eases toward what it wants. Path straightness (net distance / distance walked, trips of
    200+) at 1/60 s steps, before -> after: foraging 0.81 -> 0.98, hunting 0.91 -> 0.99, seeking a mate
    0.89 -> 0.99, seeking water 0.91 -> 0.97, wandering 0.94 -> 0.98.
  - A plant-eater bending its way round a hunter overwrote its goal with the detour's waypoint; the next
    step's detour was worked out from that waypoint and pushed it aside again, so the goal crept off.
    The detour now bends only that step's heading.
  - `--soak` now reports path straightness by activity, and `ISLA_DT=<seconds>` steps a soak at a smaller
    size (e.g. 0.0166667, as the window does at x1), since behaviour that only shows at small steps is
    otherwise invisible to the soak.
- Results, `--soak 400`, islands 11-18 (before -> after): Dryosaurus lowest 30-43 -> 32-42, killed per 100
  head-days 1.98 -> 1.90; Psittacosaurus lowest 26-29 -> 21-28 (one island a day below its minimum),
  starved 135 -> 113 in all. Every species stayed above a quarter of its minimum on every island; hunters
  dipped lower on a few islands (Velociraptor 5 and T. rex 5 once each, against 14 and 7) and rebounded.
  About 60 rain ponds filled per 400 days, lasting 19 days on average, with about 1,000 visits to drink.
  At the window's step size (`ISLA_DT=0.0166667 --soak 100`, islands 11-12) every species held, the
  lowest a Psittacosaurus dip to 21 (3% of days below its minimum), and paths stayed straight (0.94-0.99).

### Hiding the interface (asked for by the person)
- I hides the whole interface for a clear view of the island (a reminder shows for 4 s); I again
  brings it back. O (or the Interface button in the top bar) opens a checklist to hide any of: the top
  bar, species census, creature panel, island events, buttons and overlays, minimap and the key help bar.
  The island events (messages) and the minimap start hidden, and the phone view's species list starts
  folded; a new island (F5) keeps whatever the person has chosen.
  The panels left move up when the top bar is hidden. Pop-up windows (H, L, G, J) still open as usual.
- Test option: `ISLA_UI=menu` (the checklist), `ISLA_UI=none` (all hidden), `ISLA_UI=all` (all shown) or
  digits 0-6 to show all but those parts, with `--screenshot`.

### Night light panel (asked for by Jon, 22 Dec 2026)
- A slider for how much light is left in full night, from 0% (pitch dark) to 100% (as bright as day), in
  1% steps; 55% is the level the game has always used and is where it starts. It is for finding the right
  darkness for the later player mode.
- Open it with Q, the Night light button beside the overlays, or the Night light button in the phone view.
  It shows the chosen level, the light on screen now (dusk runs from about 21:17 to 22:43, dawn from about
  05:17 to 06:43) and the clock.
- Hold night keeps the picture at full night at any hour.
  The island's clock runs on underneath. -1 and +1 step finely; Reset goes back to 55%.
- **Picture only:** the animals' senses, sleep and hunting don't use it. The level lasts through a new island
  or a loaded save, but not a restart. Rain and dry-season haze are drawn over it as before.
- Test options with `--screenshot`: `ISLA_UI=night` or `phone-night`, and `ISLA_NIGHT=<0-100>` (holds night
  at that level).

### Psittacosaurus: harder to find, harder to catch (asked for by the person; estimated)
Before this, about 80% of Psittacosaurus died to hunters, and T. rex - which caught about half of those it
went after - killed nearly as many as Velociraptor, their specialist hunter.
- **Countershading.** Psittacosaurus skin (Vinther et al. 2016) was dark above and pale below, shading
  suited to the dim, diffuse light under a forest canopy. In the jungle, unless it is running, a hunter
  picks one out from 80% as far.
- **Freeze or run.** It still freezes in the undergrowth for a hunter that is merely about, but only while
  that hunter couldn't pick it out there (checked against the hunter's real sight of a frozen animal in
  cover, not a flat 110). It bolts at once from a hunter that is coming its way and could see it, while it
  still has a lead, instead of freezing until it is singled out at close range (it was then caught by
  almost anything faster than itself).
- **Thicket to thicket.** Fleeing, it makes for the nearest thicket within 280 that doesn't lie back toward
  the hunter (off its line by at most 100 degrees, not the one it is in) and slips on from one to the next,
  so the hunter keeps losing sight of it (small forest browsers such as duikers and chevrotains live this
  way).
- **Going to ground.** With a hunter on its trail it freezes only once that hunter has lost sight of it and
  it is more than 140 from where it was last seen (a hunter searches round that spot first).
- **Cutting aside** (the "turning gambit" of small prey): with the hunter at its heels (within its reach +
  30 + 0.35 s of its speed) it swerves about 75 degrees off the hunter's line, on the side it is already on.
  Big hunters can't turn as tightly; Velociraptor turns as tightly as it does. (It did little: bites land
  by distance, and a sideways dodge mostly lets the hunter close.)
- **T. rex switches prey.** A grown rex goes after a Psittacosaurus only when hungry (below 40), as it
  does Troodon, or while they are plentiful (more than twice their minimum, 48), when they are met often
  enough to be worth taking. A young rex (under half grown) takes them readily, as young tyrannosaurs
  hunted small game their parents passed over. (Ignoring them outright let an early boom of
  Psittacosaurus feed a Deinonychus boom that cut them to 2 on island 11; prey switching keeps the rex as
  a check while they are many and spares them when they are few.)
- `--soak` prints the escapes (seconds spent cutting aside, dashes for a thicket, times gone to ground) and,
  per hunter species, Psittacosaurus hunted / killed.
- Results, `--soak 400` on the classic islands 11-18 (before -> after):
  - Psittacosaurus: average count 47 -> 52; lowest 21-28 -> 20-30, days below the minimum 0-1% -> 0-2%;
    killed per 100 head-days 2.84 -> 2.73 (fewer killed for their numbers); dying of old age 10.5% ->
    12.6% of deaths.
  - Killed by T. rex 1,059 -> 681; its success on Psittacosaurus it went after is now 40% (53% in a
    300-day check of islands 11-12 before). Deinonychus took up some of the slack (892 -> 1,282 kills;
    success 16%, 17% before). Velociraptor kills 1,470 -> 1,669.
  - Escapes over the 8 runs: about 36,800 dashes for a thicket, 5,000 s cutting aside, 200 times gone to
    ground out of a pursuer's sight.
  - Other species: hunters' lows rose (T. rex 5-11 -> 7-11, Velociraptor 5-19 -> 14-20). Utahraptor fell
    to 3 on island 13 (13% of days below its minimum; it was 9 before this change, but 3 on the same
    island in rounds 26-27) and Baryonyx dipped to 9-10 on two islands (4-6% of days below its minimum);
    both recovered. Every other species stayed at or near its earlier lows.
  - First tries, for the record: freezing wherever the hunter couldn't see it (next to where it was last
    seen) got it found by the searching hunter, and the plain thicket dash and cutting aside each cut
    predation only 5-10%.

### Carcasses last 3 days (asked for by the person)
- A carcass now disappears after at most **3 in-game days** (135 s, one season), down from 420 s
  (about 9.3 days). It still rots at 0.14 meat a second and goes sooner if eaten or rotted down.

### A 50% bigger island, same starting dinosaurs (asked for by the person)
- The map's sides are x1.225 (sqrt 1.5): 26450 x 18600 world units, 529 x 372 cells, so the island's
  land area is about 1.5x (`AREA_SCALE` = 1.4985 in `terrain.rs`). The generator works in map
  fractions, so the shape keeps its proportions (land is still 45.8% of the map).
- Everything set out on the land is scaled by `AREA_SCALE` so its density is unchanged: plants (12,287),
  brush cover, tree and boulder placement attempts, the scenery, and the fresh water the natural
  generator aims for (river 5391, lake 833, pond 123 cells). Drinking spots, fish and crabs follow.
  `--terrain-stats 6`: fish 584-676, crabs 477-501, trees 2076-2199, boulders 280-327.
- The starting dinosaurs are **unchanged** (312, the same groups and head counts), so the island opens
  at two thirds of the old density. Ranges in world units (sight, scent, mating calls, crowding) are
  unchanged too.
- Saves are now version 7: saves from the smaller map are turned away cleanly instead of loading onto a
  map of the wrong size.
- The classic generator (`ISLA_TERRAIN=classic`) also grows, but its fixed thresholds give it more river
  than 1.5x (the reference shows 6372 river cells); only the natural generator is calibrated.
- **Psittacosaurus breeders** (superseded: PR #13 removed this rule along with the species minimums, and wave 1
  replaced the island-wide food bar; the results below are from before both). With half as much food again and the same starting animals, every plant
  eater booms in the first month (Psittacosaurus to about 200 by day 25). That generation, born within a
  few weeks, passes breeding age (day ~50 of a 61-day life) together; while their head count still
  looked healthy, the island-wide food bar (HERB_FOOD_PSIT, with meadows full of Parasaurolophus and
  Dryosaurus) kept them from replacing themselves, and on 2 of 8 islands the troops fell to 2-3 by day
  95. Psittacosaurus now count only animals young enough to breed (juveniles and adults not past
  breeding age, `World::psit_breeders`) against the "below 1.5 x minPop ignores the island-wide bar"
  rule. (Counting heads against a 2 x minPop bar, as Baryonyx do, fixed only one of the two islands.)
- Results, `--soak 120` on natural islands 20261217, 14684, 86351, 25374, 96521, 68248, 90827, 55555
  (old map -> bigger map; worst low over the 8 islands, islands with any day below minPop, mean late
  average): Dryosaurus 30 -> 35, 1 -> 0, 92 -> 121; Parasaurolophus 41 -> 37, 0 -> 0, 100 -> 183;
  Ankylosaurus 17 -> 21, 1 -> 0; Brachiosaurus 13 -> 13, 0 -> 0, 29 -> 41; Oviraptor 16 -> 14, 5 -> 3;
  Deinonychus 13 -> 17, 2 -> 0; Baryonyx 12 -> 13, 0 -> 0; T. rex 2 -> 4, 4 -> 1, 16 -> 26; Utahraptor
  9 -> 5, 0 -> 1 (island 14684, back to 13 by day 120); Troodon 9 -> 13, 1 -> 0; Velociraptor 10 -> 14,
  3 -> 3, 37 -> 58; Psittacosaurus 27 -> 22, 0 -> 1 (one day), 64 -> 90. T. rex on island 20261217 bred
  poorly (3 young, low 4, 50% of days below its minimum) while it did better than before on the other 7.

### No species minimums or maximums (asked for by the person)
Every species-wide population limit is gone, along with the `min_pop` value itself. A species' numbers now
come only from food, crowding, predators, age, disease of old age and breeding, the same rules for every
head count. Removed:
- Breeding in Early Rains and Bloom outside the species' own seasons while below minPop.
- The extra egg and shorter cooldowns (mother 24 s, father 22 s) below minPop; Baryonyx's longer rests
  now always apply.
- Exemptions while scarce: twice the crowding limit; 8 less hunger and half the territory prey for
  hunters; the island-wide food, foliage and prey-per-hunter bars (below minPop, or 1.5x minPop for
  hunters and grazers); the fish-per-Baryonyx bar (below 2x minPop).
- Sparing scarce prey: hunters no longer pass over a species at up to 1.15x minPop, packs are no longer
  kept off it, and nest raiders no longer leave its eggs alone.
- T. rex's switch to Psittacosaurus while they were plentiful (over 2x minPop). A grown rex now takes one
  only below 40 hunger; young rexes still take them readily.
- The rescue group that washed ashore with a 25% chance a day below a quarter of minPop.
- The bigger island's Psittacosaurus-breeders rule (only animals young enough to breed counted toward
  the 1.5x minPop exemption), since the exemption itself is gone.
Kept (not limits on a species' numbers): the rare single animal washing ashore (likelier with no breeding
pair; replaced by recolonisation from the sea in wave 1), herd and pack sizes at which groups split, and the local crowding and food checks for breeding.
The census, History and Forecast windows now mark a species red or orange only with fewer than 2 animals
(no breeding pair possible). Test reports count days with 4 or fewer and days with none. Not soak-tested.

### Wave 1 of the next update: environment, small game, recolonisation (agreed plan; all estimated)
The first of three waves in `docs/NEXT_UPDATE_PLAN.md`, with today's 12 species. Species are meant to make
it on their own merits: habitat, diet, water needs and behaviour. Booms, busts and extinctions are results.

**Plant kinds** (`species::P_*`, `species::digest`). Ground plants now come in nine kinds, each easier for
some species to digest: each mouthful is worth `digest(species, kind)` times what it was (1.0 = the old,
single rate). Grazers also prefer the plants they digest best (+60 x (digest - 1) to a plant's score) and,
except Psittacosaurus (which keep their own jungle-floor rule), plants in their habitat (+14 x habitat).

| kind | where | food when full | Dryo | Para | Anky | Psit | Ovir | Troo |
|---|---|---|---|---|---|---|---|---|
| jungle understorey | jungle interior | 30 | 0.85 | 1.0 | 0.85 | 1.1 | 1.0 | 1.0 |
| plains forbs | plains | 22 | 1.1 | 0.9 | 1.0 | 0.85 | 1.0 | 1.0 |
| river-bank plants | river, seasonal water | 26 | 0.9 | 1.2 | 0.85 | 1.0 | 1.0 | 1.0 |
| highland scrub | highlands | 13 | 0.7 | 0.8 | 1.25 | 0.85 | 1.0 | 1.0 |
| coastal plants | coast | 9 | 0.8 | 1.0 | 0.9 | 0.9 | 1.0 | 1.0 |
| fern prairie (new) | 42% of plains spots, 10% of highland | 24 / 16 | 1.25 | 1.0 | 1.1 | 0.9 | 1.0 | 1.0 |
| horsetails and soft herbs (new) | half the bank plants; 60% of plains spots within 260 of water | 26 | 0.95 | 1.3 | 0.85 | 1.0 | 1.0 | 1.0 |
| cycads (new) | 40% at jungle edges (non-jungle within 450); 35% of highland spots | 24 / 16 | 0.6 | 0.8 | 1.2 | 1.15 | 1.15 | 1.0 |
| fruiting shrubs (new) | ~15% of jungle, 10% of plains, 7.5% of coast spots | 22 / 18 / 12 | 0.95 | 0.9 | 0.85 | 1.05 | 1.3 | 1.25 |

Brachiosaurus and the hunters digest every ground plant at 1.0. **Conifers** (tree kind 4, `T_CONIFER`), the
high browse, are 55% of highland trees (placed with a 75% chance, 20-32 across); a Brachiosaurus gets 1.3x
from each mouthful of conifer and weighs them 1.3x when choosing a tree. (The sprite pack has no conifer: they
are drawn with its tallest crowns, darkened.) The total number of plant spots is unchanged (8200 x area).

**More rain ponds, especially on the plains.** At most 8 at once (was 4); daily chance High Wet 0.6, Early
Rains 0.5, Bloom 0.34, Dry Migration 0.04 (was 0.32 / 0.26 / 0.18 / 0.02; still x1.6 in a monsoon); at least
2200 apart (was 2500); a place on the plains scores +1500 when the pond's site is chosen.

**Water from food** (`species::food_water`, replaces PLANT_WATER 0.25). Each unit of food also quenches
`food_water x thirst_burn / hunger_burn` of thirst - from plants, carrion, kills' meat and small game alike:
Velociraptor and Oviraptor 0.55, Ankylosaurus 0.5 (dry-country animals); Dryosaurus, Psittacosaurus,
Brachiosaurus and Troodon 0.25 (as before); Parasaurolophus 0.15; other hunters 0.1 (meat gave none before).
Dry-country species (Velociraptor, Oviraptor, Ankylosaurus) don't trek to permanent rivers in the Dry
Migration season: a herd or pack of theirs gets +300 for any water (rain ponds included) within 2000 instead of
+900 / -400 for permanent water within 1200. Brachiosaurus pods count permanent water within 2600 (not 1200)
in the dry season, since they head up into the hills.

**Habitat use, from the literature** (`species::habitat`, -1 shuns .. +1 seeks out). Herds and packs add
habitat x 700 to each place they weigh when choosing where to go; loners pick the best of 8 places round their
home range by habitat (+0.3 in a preferred biome, + a random 0-0.6). "Dry" = over 1500 from permanent water;
"pond" = a rain pond holding water within 1500.
- Dryosaurus: plains +1, highlands +0.1, jungle -0.3, elsewhere -0.2 (open plains).
- Parasaurolophus and Baryonyx: river +1, coast +0.7, plains +0.1 (Baryonyx -0.5), elsewhere -0.5.
- Ankylosaurus: highlands +1, dry plains +0.6, other plains +0.1, elsewhere -0.4 (highlands and dry inland).
- Brachiosaurus: in Dry Migration (and from the last day of High Wet, since the hills are a long walk)
  highlands +1, elsewhere -0.3 (sauropod isotope evidence); otherwise jungle +0.6, highlands +0.3, plains
  +0.2, elsewhere -0.3. In that time a pod also weighs highland places for half its 22 candidates, minds the
  climb x0.3 instead of x1.2, and a pod grazing calmly on the wrong ground (lowland then, highland after)
  looks for a new place about every 10 s.
- Velociraptor and Oviraptor: dry plains or highlands +1, other plains/highlands +0.4, coast +0.4 for
  Oviraptor (0 for Velociraptor), jungle and river -0.4; +0.4 on open ground near a rain pond (Djadokhta).
- Psittacosaurus: jungle +1, river +0.3, plains -0.6, elsewhere -0.3 (forest floor).
- Troodon, Deinonychus, Utahraptor, T. rex: no preference of their own (they go where their food is).
The starting biomes (`preferred`) follow the same lists.

**Risky drinking places and open ground.** An animal drinking has its head down: the range at which it
notices a hunter is x0.75. Out on the plains, with the hunter not in cover, it is x(1 + 0.02 x Alertness).
A lone ambusher (T. rex, Utahraptor, Deinonychus not in a pack of 2+), hungry (15-65) with nothing in sight,
now and then (25% a second) makes for cover within 220 of the nearest drinking place within 2500 (state
"Making for an ambush by water"), then lies in wait there for 60-120 s; a hunter lying in wait in cover is
noticed at x0.4 range (as before).

**Local breeding checks** (replace the four island-wide ones). Each check now uses only what an animal meets in
its home range: within HOME_RANGE_HERB 2000 (plant-eaters and omnivores), HOME_RANGE_BRACH 2600, HOME_RANGE_CARN
3200 (hunters and Baryonyx' fish). The bars were rescaled from the island-wide ones by what animals on a test
island actually sense of their own range compared with the island figure (`ISLA_LOCAL_DEBUG=1` with `--soak`
prints both): herds crowd their meadows (x0.8), pods their forest (x0.4), Baryonyx their rivers (x0.6), and
hunters keep to where the prey is (x1.3).
- Grazers: food per grazing mouth (weighted by appetite and size) in the home range >= HERB_FOOD 430
  (was 540 island-wide); Psittacosaurus HERB_FOOD_PSIT 540 (was 600). The meadow check (55 / 64 within 500)
  is unchanged.
- Omnivores (Oviraptor, Troodon): plant food per mouth in the home range, counting grazers and omnivores
  as mouths, >= OMNI_FOOD 250 (was 480 food per grazing mouth island-wide; lower than a grazer's bar since an
  omnivore also lives on eggs, carrion, shellfish and small game), and hunger over 60.
- Brachiosaurus: foliage per Brachiosaurus in the home range >= FOLIAGE_PER_BRACH 480 (was 1200 island-wide),
  plus the 40-per-browser check within 600 as before.
- (Since 22 Dec 2026 mouths and hunters are now weighed by kind: see "Living together without newcomers".)
- Hunters: huntable animals per appetite-weighted hunter of every kind in the home range >= PREY_PER_HUNTER
  2.9 (was 2.2 island-wide); Velociraptor 2.7 (was 2.1); Baryonyx 2.0 (was 1.5). The territory check
  (prey per same-species rival) is unchanged.
- Baryonyx: fish per Baryonyx in the home range >= FISH_PER_BARY 180 (was 300 island-wide).
- Dryosaurus and Parasaurolophus extra eggs: the chance rises from none at CLUTCH_PLENTY 480 food per mouth
  in the mother's home range to certain at 960 (was 600 / 1200 island-wide).
The island-wide figures are still worked out, but only for the soak report.

**Recolonisation from the sea** (the only outside help; replaces the rare strays washing ashore).
- Once a day, each species with no breeding pair (an adult male and female young enough to breed) and no
  recolonisation under way starts one: a stretch of beach is chosen (a coast point, named by compass point
  from the island's middle) and logged ("No breeding pair of X is left: newcomers begin washing ashore on the
  south beach").
- Newcomers come ashore one at a time within 260 of that point, the first 2-6 s after it starts and then every
  8-16 s, alternating sexes (whichever the newcomers are short of). Herd and pack kinds form a new group there.
  Each is a grown adult under its breeding limit, Hardiness normal(8, 1.2) clamped to 6-10, hunger 30-45,
  thirst 35-50, 80% health, marked "washed ashore". A solitary newcomer makes its home 1500-4500 inland from
  the beach (in its preferred country if one of 12 tries finds it), so newcomers spread out instead of
  crowding each other out of breeding on the one beach.
- It ends when the newcomers alone (not the island's survivors) make 5 breeding pairs (RECOL_PAIRS): at least
  5 living adult males and 5 females of breeding age from this recolonisation. Usually 10-12 come ashore over
  2-3 days. The end is logged too. Every recolonisation is kept in `World::recol_log` (species, start and end
  day, beach, arrivals) and saved; the soak report lists them.
- **Off switch:** F7 in the game, `--no-immigration` or `ISLA_IMMIGRATION=off` at start. Off ends any
  recolonisation under way: extinctions are then final.
- The old rule (0.6% a day per species, 35% with no breeding pair) is gone, so a species with a breeding pair
  gets no newcomers at all.

**Small game** (`src/smallgame.rs`; art: Jon's approved `small_game_animals.png` / `small_game_homes.png`).
- Colony sites: plains burrows (plains and highlands, 110 x area), jungle logs (70 x area), leaf-litter mounds
  (jungle and coast, 80 x area) and pond reeds (50-130 from a river, lake or seasonal-pond point, 60 x area),
  at least 320 apart; about 430 on a new island. Capacity 14 / 12 / 16 / 12 (x0.8-1.2). Two-thirds start with
  residents (40-90% full); the rest are empty sites.
- Residents: burrows hold sandy lizards or small mammals, logs small mammals, green lizards or beetles, leaf
  litter roaches, beetles or green lizards, reeds frogs. A hidden head count regrows logistically at
  SG_REGROW 0.35 a day x season (High Wet 1.5, Early Rains 1.3, Bloom 1.0, Dry Migration 0.35) x weather
  (monsoon 1.2, dry 0.7). An empty site stays empty until a neighbour spreads into it: once a day a colony
  over 60% full has a 35% chance to send 2 founders to the nearest empty site of its kind within 1600.
- Flushing: a hunter, egg-eater or any animal of radius 12+ within 45 + 3 x its radius of a colony with
  residents makes 1-3 of them burst out (up to a third of the count) and dash away from it, after freezing
  alert for 0.4 s, at lizard 115, small mammal 125, frog 80, beetle 55, roach 95 (x0.85-1.15), for 1.4-2.8 s
  before they reach cover and vanish (they are not removed from the count). One moving slower than 30% of its
  top speed (creeping) gets in to x sneak_conceal (Agility) of that range first. The colony then hides for 6 s.
- Hunting it (Troodon, Velociraptor, Oviraptor): Velociraptor (grown past half size) turns to small game when
  hungry (under 55, or under 80 once at it) and no proper prey is in sight; Troodon and Oviraptor only when they
  find no eggs, carrion or plants in reach. It picks the best colony of 2+ residents within 1.6 x its sight,
  walks there, creeps the last 260 at 0.22 speed, and waits while the residents are hiding. A runner within half
  its sight is chased; within reach (radius + 22 + 2.5 x Agility) it pounces (1 s between pounces): the
  chance is 0.1 + 0.05 x Agility, +0.2 if timed while the runner is still frozen (its first 0.55 s). A catch
  removes one from the colony and fills lizard 7, small mammal 9, frog 5, beetle 3, roach 2 hunger (x its
  calorie multiplier); a miss makes the runner jink. Colonies hunted down below 2 are ignored and drawn quiet.
- Velociraptor no longer gets the abstract "small game and scraps" subsistence (up to 40 hunger): it lives on
  real small game instead. The other hunters keep it; young carnivores still snap up insects.
- Drawn when zoomed in: each colony's home (busy when it holds 30% of capacity and at least 2, else quiet;
  empty sites fainter), and the runners turned to their heading with the alert pose, then three running frames.
  `ISLA_SMALLGAME=1` with `--screenshot` shows a colony with residents just burst out.

**New dinosaur art for wave 2** is in the repo: `assets/sprites/source/new_species_parts.png` (Jon's 1344 x 756
sheet: heads, torsos, tails of Triceratops, Stegosaurus, Pachycephalosaurus, Struthiomimus, Carnotaurus,
Deinosuchus, Protoceratops). Not used yet.

**Soak report additions** (lines starting WAVE1): recolonisations per species; the day each species first lost
its last breeding pair; time spent by biome; plant food eaten by kind; water ambushes and bites on drinkers;
small-game flushes, pounces and catches. `ISLA_SOAK_MAPS=<folder>` writes a heat map per species of where it
spent its time.

**Balance results (`--soak 1000`, islands 1-16, recolonisation on).** Mean over the last 200 days (range across
islands), islands where the species needed recolonising, and the plan's long-run range:

| Species | Mean last 200 d (range) | Islands recolonised (events) | Plan range |
|---|---|---|---|
| Dryosaurus | 41 (8-176) | 11 (51) | 60-140 |
| Parasaurolophus | 212 (15-421) | 1 (3) | 60-150 |
| Ankylosaurus | 22 (7-45) | 7 (14) | 15-35 |
| Brachiosaurus | 39 (10-65) | 3 (3) | 15-40 |
| Oviraptor | 84 (14-202) | 8 (15) | 15-40 |
| Deinonychus | 49 (9-152) | 14 (42) | 12-30 |
| Baryonyx | 31 (9-72) | 5 (16) | 8-20 |
| T. rex | 55 (10-106) | 9 (16) | 6-20 |
| Utahraptor | 30 (7-86) | 13 (40) | 6-18 |
| Troodon | 30 (9-68) | 8 (18) | 12-30 |
| Velociraptor | 47 (10-103) | 8 (21) | 15-45 |
| Psittacosaurus | 262 (13-412) | 1 (2) | 60-150 |

- No species was lost for good: every one was still on every island at day 1000 (lowest final count 4).
- What it shows: Parasaurolophus and Psittacosaurus boom well past their plan ranges, the hunters follow them up,
  and Dryosaurus, the plains specialist, is squeezed. It sits near 10-20 on most islands from about day 300 and
  needs recolonising on 11 of 16 (it dies mostly to Utahraptor, Deinonychus and Velociraptor, rarely of hunger).
  Brachiosaurus still spend only 2-9% of their time in the highlands: the dry-season climb rarely finishes
  within a 3-day season. These are the first things for the next balance pass. (At 250 days, before the booms,
  every species sat inside or near its plan range.)
- Troodon's breeding check now counts omnivores as mouths at a bar of 250 (was grazing mouths only, at 390),
  and newcomers from the sea settle 1500-4500 inland: before, Troodon needed recolonising on all 16 islands.

SAVE_VERSION 8 (new plant and tree kinds, colonies, recolonisations): older saves no longer load.

### Wave 2 of the next update: Triceratops, Protoceratops, Struthiomimus, Deinosuchus (agreed plan; all estimated)
The second of three waves in `docs/NEXT_UPDATE_PLAN.md`: four new species (16 in all, 406 at the start), each
meant to make it on its own merits. Booms, busts and extinctions are results.

| | Triceratops | Protoceratops | Struthiomimus | Deinosuchus |
|---|---|---|---|---|
| diet, way of life | plant-eater, herds (split over 8) | plant-eater, herds (split over 10) | omnivore, flocks (split over 10) | hunter, solitary, in the water |
| start | 24 (4 herds of 6, plains) | 40 (5 herds of 8, coast and dry country) | 24 (4 flocks of 6, plains) | 6 (rivers, 2400 apart, 1000 from Baryonyx) |
| radius, top speed, health | 19, 42, 520 | 9, 50, 96 | 9, 126 (fastest runner), 72 | 19, 50 (x1.15 in water), 600 |
| hunger, thirst burn | 0.15, 0.13 | 0.24, 0.14 | 0.32, 0.16 | 0.05, 0.04 |
| sight | 240 | 250 | 400 | 340 |
| grown and breeding at, lifespan | 190, 1800 | 70, 940 | 75, 860 | 170, 2100 |
| breeding seasons, clutch | Bloom only, 2 (rests 1.8x between clutches) | Bloom and Early Rains, 4 (was 3) | Bloom and Early Rains, 2 (rests 2.5x) | High Wet and Early Rains, 3 |
| bite | horns 78 x (0.65 + 0.35 growth) | beak 22 x ... | 1.6 x radius (as other plant-eaters) | 105 x ..., x1.25 from the water |
| starting stats | | Hardiness +1, Aggression +2 | Agility +2, Alertness +2 | Hardiness, Strength, Intelligence +1 |

**Diets and habitat** (`species::digest`, `species::habitat`, `species::food_water`):
- Triceratops: fern prairie 1.3, cycads 1.25 (plants on the plains); habitat plains +1, highlands +0.2, river 0,
  jungle -0.5, elsewhere -0.3; water from food 0.25.
- Protoceratops: coastal plants 1.3, highland scrub and cycads 1.15, plains forbs 1.05; habitat dry open ground
  +1, coast +0.9, other open ground +0.3, jungle -0.6, elsewhere -0.3, +0.3 on open ground near a rain pond
  (the Djadokhta dunes, beside Velociraptor and Oviraptor); a dry-country species with water from food 0.5.
- Struthiomimus: fruit 1.3, plains forbs 1.1, fern 1.05; habitat plains +1, highlands +0.3, coast +0.1,
  jungle -0.6; water from food 0.35. It hunts small game (as Troodon and Oviraptor do) and takes eggs only
  below 35 hunger. Since it lives mostly on plants and seeds in flocks, it counts as a grazing mouth and
  faces the grazers' breeding check (430 food per grazing mouth within 2000), not the solitary omnivores'.
- Deinosuchus: river +1, coast +0.4, elsewhere -0.8; it keeps to the water at any hunger.

**Defences.**
- Grown Triceratops (70%+) are armoured (`sim::armoured`, with grown Ankylosaurus and Brachiosaurus): not
  counted as huntable in breeding checks, weigh x3 in a fight, fear only T. rex and Deinosuchus, and gore an
  attacker for 85 x (0.6 + 0.08 Strength) (a pack member 50% of the time). Its wounds land x0.8.
- Protoceratops stand their ground: they count as brave in fight or flight (+0.5 courage, as defenders and
  nesting parents do), so a herd faces raptors and flees T. rex.
- Struthiomimus outrun everything on open ground (126; Velociraptor 122 before its burst). Protoceratops herds
  and Struthiomimus flocks keep together as Dryosaurus drifts do (`small_herd`).
- Deinosuchus' wounds land x0.6 (bony armour in its hide).

**Who hunts whom.** T. rex: Triceratops above all (+150 to its score), Protoceratops only when under 40 hunger
or still under half grown (as with Psittacosaurus), Struthiomimus only when under 40 hunger. Deinonychus and
Utahraptor: Protoceratops and Struthiomimus, young Triceratops, or grown ones in a pack hunt. Baryonyx:
Protoceratops and Struthiomimus. Velociraptor: Protoceratops, young Struthiomimus, or grown ones in a pack
hunt. Every hunter keeps at least two kinds of prey.

**Deinosuchus, the river ambusher.** It hunts below 50 hunger. Its prey must be in the water, drinking, or
within 160 of it; it takes anything that comes but a grown Brachiosaurus or a big hunter. With nothing in sight
it lies in wait in the water for 60-150 s (a hunter lying in wait half-submerged is noticed at x0.4 range, a
drinking animal notices at x0.75), then moves on to the water nearest a point 600-1800 away. It lets go of a
quarry that gets more than 200 from water. A bite from the water does x1.25, and the bitten animal is held
(speed x0.62) for 4 s. Below 35 hunger, with no prey near, it fishes and scavenges at the water as Baryonyx
does. It rests lying in wait in the water. It breeds only when fed over 55, with 2.9 prey per hunter in its
home range, 4 prey per rival within 2600, and no more than 2 others of its kind within 1600 (territorial).

**Jon's rule: aggressive herd plant-eaters break away (21 Dec 2026).** A grown (80%+) member of a plant-eater
herd or flock of 4+ (Dryosaurus, Parasaurolophus, Brachiosaurus, Psittacosaurus, Triceratops, Protoceratops,
Struthiomimus) with Aggression 7+ breaks away with a chance a day of 0.5 x ((Aggression - 6) / 4)^2:
Aggression 7 3%, 8 12.5%, 9 28%, 10 50% (`FISSION_DAY`). Not while the herd is alarmed. Its nearest herd-mates
go with it, up to a third of the herd (at least one), and they set off as a new herd; it is logged ("X breaks
away from its herd with 2 others"). So that herds don't only ever shrink, the Dryosaurus rule for joining up
now applies to every herd plant-eater: a herd of up to half its kind's split size joins a bigger herd of its
kind within 1600 if together they are no more than the split size (Dryosaurus as before: 4 or fewer, up to 10),
unless a grown member of Aggression 7+ is in it: the breakaways keep apart. The soak report prints a FISSION
line (breakaways, herds at the end and their mean size).

**Art.** Jon's sheet (`assets/sprites/source/new_species_parts.png`) is cut by `tools/cut_new_parts.py` into
`assets/sprites/dino_parts_new.png` (rows 12-18, all seven species, so wave 3's are ready). The tail fix (plan
section 8): tails start at the torso's width and taper along the curve (`draw_tail`, TAIL_TAPER 1.45); the
fourth (spiky or feathered) tails of the new sheet are never slimmed; Deinosuchus' and Stegosaurus' torsos carry
a `bodyw` in the index, the width at the waist (between the legs), which the tail root is sized from instead of
the leg span.

**Interface.** The census packs its rows to fit 16 species (with a creature selected, rows of 16-21 px).
`ISLA_SPECIES=<0-15>` with `ISLA_PICK=<n>` picks a species' n-th adult for a screenshot. The soak report tags
Deinosuchus "Dsuc" (Deinonychus keeps "Dein").

**Herd members no longer swing back and forth (Jon saw animals vacillating, 21 Dec 2026).** Measured with a new
soak line ("target reversals": the animal's target swings round behind it within a second while its state
stays the same), the commonest cause by far was a herd or pack member on the edge of its group's leash: one
step it was past the leash and headed for the body of the group, the next it was inside and headed for its
own place ahead, and so on many times a second (about 11,000 times in 20 days on one island), and in a drift
or troop the same between a nearby group-mate and its place. A member now counts as straggling from when it
passes the leash until it is back within 60% of it (`Creature::straggling`), and a straggler that has reached
a group-mate (within 80) stays with the group until it falls 250 behind one (`Creature::with_mate`). Target
reversals fell by about 85% (20 days, island 2: Velociraptor packs on the move 2,941 to 286, Parasaurolophus
herds 1,621 to 281, Deinonychus packs 1,245 to 143). Baryonyx traced while fishing (at the soak step and at a
60 fps step) move smoothly to a shoal, eat their fill in about 2 s and leave; no back-and-forth was found there.

**Stumbling** of panicking animals is slightly rarer: (panic - 60) / 40 x 0.35 a second (`STUMBLE_RATE`, was
0.45).

**Carcasses look like the dead animal (Jon, 21 Dec 2026).** With the parts art on, a carcass is drawn from its
own species' head, torso and tail (versions picked by where it lies), made plainly dead: drained of colour and
greyed (more as it ages), the tail limp and still, the head flopped to one side, a dark pool of blood under it
that spreads and dries brown over its 3 days, torn red flesh as it is fed on, the spine and ribs showing once
it is about half eaten, the whole body fading as the meat goes, and flies circling over it. Far out, or with the
drawn shapes (R), the old drawing is used. `ISLA_CARCASS=1` with `--screenshot` lays out four species' carcasses
at full, 60%, 25% and 5% meat.

**Injuries you can see (Jon, 24 Dec 2026: "more obvious signs of dino injury").** Drawing only (`src/hurt.rs`): how
injuries work is unchanged. A hurt animal has drops of blood over it while the
pointer is on it or it is selected (Jon: "injury indicators only appear when hover over the animal"): one for hurt, two for badly hurt (under 60%
health, a serious wound or a broken leg), three, beating, for close to death (under 30%), and a snapped bone for a
broken leg. It has them until its health is back over 85%; weakness from hunger alone doesn't count. On the body,
claw rakes and stains (1, 3 or 5 sets) are red while it bleeds and darken as they close; blood drips from its flanks,
and the drops it leaves on the ground are 30% bigger. A broken, lame, lost or strained leg gives a heavy lurch at each
step, and an animal close to death is paler and reels. A lost eye is a dark, bleeding socket and a lost limb a stump
(neither showed with the parts art before); these last for life and have no drops. The signs on the
body are always there. `ISLA_HURT=1` with `--screenshot` lays out five
species in seven states (`ISLA_ZOOM=<n>`); `ISLA_HURT=all`, or `all1` to `all6` for one state, hurts every animal on
the island for any other picture.

**Small game checked (Jon asked whether small hunters struggle to catch it).** A new soak line counts the
runners each hunter goes after, its pounces, its catches and the runners that reach cover. Over 60 days on two
islands Velociraptor went after 900 and 1,075 runners, pounced 742 and 877 times and caught 376 and 485 (about
51-55% of pounces, 42-45% of runners chased); 521 and 588 reached cover. Troodon, Oviraptor and Struthiomimus
almost never hunt small game (a handful of pounces in 1,000 days), because they turn to it only with no eggs,
carrion or plants in reach, not because it outruns them. Small game was left at its speed.

**Results: 16 islands, 1,000 days each (seeds 1-16, recolonisation on, 21 Dec 2026).** Mean of each island's
last 200 days, then the range of those island means, the lowest count on day 1,000, and how many islands needed
recolonising from the sea (and how many landings in all):

| Species | mean | island range | lowest on day 1,000 | recolonised (islands / landings) |
|---|---|---|---|---|
| Dryosaurus | 24 | 9-79 | 3 | 13 / 74 |
| Parasaurolophus | 104 | 8-199 | 7 | 2 / 12 |
| Ankylosaurus | 12 | 9-17 | 6 | 15 / 48 |
| Brachiosaurus | 35 | 9-68 | 7 | 4 / 7 |
| Oviraptor | 48 | 20-85 | 4 | 7 / 16 |
| Deinonychus | 26 | 8-77 | 4 | 13 / 59 |
| Baryonyx | 19 | 9-51 | 5 | 8 / 14 |
| Tyrannosaurus rex | 64 | 12-113 | 18 | 9 / 17 |
| Utahraptor | 31 | 9-92 | 4 | 11 / 33 |
| Troodon | 38 | 8-87 | 7 | 7 / 9 |
| Velociraptor | 29 | 11-71 | 3 | 13 / 42 |
| Psittacosaurus | 69 | 14-157 | 10 | 9 / 37 |
| **Triceratops** | 35 | 10-141 | 5 | 11 / 25 |
| **Protoceratops** | 107 | 9-243 | 2 | 4 / 17 |
| **Struthiomimus** | 237 | 85-365 | 124 | 5 / 6 |
| **Deinosuchus** | 8 | 6-11 | 4 | 16 / 102 |

- Struthiomimus does best of the four: mostly old age (21,818 deaths), then raptors and T. rex (15,926 kills).
- Protoceratops is the island's main prey (28,631 kills: T. rex 8,306, Utahraptor 8,041, Deinonychus 7,043,
  Velociraptor 3,618, Deinosuchus 1,036) and mostly holds on without help.
- Triceratops swings widely; old age leads, then T. rex (1,290 kills) and its own rivals (820).
- Deinosuchus only just hangs on (needed help on every island); its main killer is its own kind (480, in fights
  to the death), then T. rex (300). Jon then asked for calmer rivals that keep well apart outside mating (below).
- Breakaways (Jon's rule), per island on average: Struthiomimus 443, Protoceratops 446, Parasaurolophus 353,
  Psittacosaurus 327, Dryosaurus 188, Triceratops 78, Brachiosaurus 64; herds still average 3.5-5.4 animals.
- Small game over 1,000 days on island 1: Velociraptor chased 34,081 runners, pounced 29,096 times and caught
  14,633 (50% of pounces).
- Target reversals still left over 1,000 days come mostly from Protoceratops foraging and Struthiomimus on the
  move (about 100 a day on an island), far fewer per animal than the herd flicker that was fixed.

**Deinosuchus keep apart (Jon, 21 Dec 2026).** Outside mating (not looking for a mate or courting, and not the
one it courts) a grown Deinosuchus keeps well clear of grown ones of its own kind: it picks its next stretch of
water with no grown rival within 1,200 (`DSUC_APART`; up to 8 tries, else the best it found), cuts a wait short
when one is within 900, and when one comes inside its personal space it slips away to other water (hungry or not)
instead of squaring up or shoving. Its temperament is calmer, 0.35 (was 0.6), so its temper rises more slowly.
Over 8 islands x 1,000 days (seeds 1-8, against the same seeds before the change): Deinosuchus killed by its own
kind 235 to 7; Deinosuchus mean of the last 200 days 8 to 15 (island range 7-27); landings from the sea 49 to 23.
Knock-on: with more crocodiles, Parasaurolophus lost more at the water (about 50 more kills an island) and T. rex
rose (54 to 71); Parasaurolophus fell from a mean of 138 to 43, and was at 5-10 on day 1,000 on four islands.
Protoceratops 92 to 121, Psittacosaurus 46 to 124, Troodon 37 to 68, Triceratops 44 to 25.

Saves: `SAVE_VERSION` 9 (wave 2 saves don't load older ones).

### Wave 3 of the next update: Stegosaurus, Pachycephalosaurus, Carnotaurus (agreed plan; all estimated)
The last of the three waves in `docs/NEXT_UPDATE_PLAN.md`: three new species (19 in all, 442 at the start), each
meant to make it on its own merits. Nothing caps or rescues any species; recolonisation from the sea is the only
outside help, as before.

| | Stegosaurus | Pachycephalosaurus | Carnotaurus |
|---|---|---|---|
| diet, way of life | plant-eater, small herds (split over 6) | plant-eater that also takes small game, bands (split over 7) | hunter, solitary |
| start | 14 (herds of 5, 5 and 4, jungle edge) | 16 (4 bands of 4, highlands) | 6 (plains, 2400 apart, 1200 from T. rex) |
| radius, top speed, health | 18, 34, 510 (470 until 24 Dec 2026) | 11, 64, 150 (58, 115) | 15.5, 96, 320 (290) |
| hunger, thirst burn | 0.14, 0.13 | 0.22, 0.15 | 0.10, 0.12 |
| sight | 230 | 290 | 440 |
| grown and breeding at, lifespan | 175, 1700 | 95, 1100 | 135, 1600 |
| breeding seasons, clutch | Bloom only, 3 (was 2; rests 2x between clutches) | Bloom and Early Rains, 3 (was 2) | High Wet and Early Rains, 2 |
| bite | tail 60 x (0.65 + 0.35 growth) | dome 34 x ... | 64 x ... |
| starting stats | Hardiness, Strength +1 | Hardiness, Agility, Alertness +1 | Strength +1, Agility +2 |

**Diets and habitat** (`species::digest`, `species::habitat`, `species::food_water`):
- Stegosaurus: cycads 1.3, fruiting shrubs 1.15, fern 1.0, everything else 0.8-0.95 (a narrow diet of low
  browse at the jungle edge); habitat jungle +0.7, plains +0.6, highlands +0.2, river +0.1, elsewhere -0.3, so herds settle where the
  two meet; water from food 0.25.
- Pachycephalosaurus: highland scrub 1.3, fruit 1.1, cycads 1.05, jungle understorey 0.75; habitat highlands +1,
  plains +0.2, jungle -0.6, elsewhere -0.3; water from food 0.4. It snaps up a small animal that bursts out within half its sight when it is under
  70 hunger, and works a small-game colony under 60 hunger when no plants are in reach (`eats_small_game`). Its
  bands keep together as Dryosaurus drifts do (`small_herd`).
- Carnotaurus: habitat plains +1, highlands and coast +0.4, river -0.2, jungle -0.6 (its wandering follows it).

**Defences.**
- A grown Stegosaurus (70%+) is armoured (`sim::armoured`, with Ankylosaurus, Brachiosaurus and Triceratops):
  it stands its ground, fears only T. rex and, at the water, Deinosuchus, and swings its thagomizer at an
  attacker for 90 x (0.6 + 0.08 Strength) (a pack member 50% of the time). The spikes go deep: the hunter bleeds
  for 8 s and limps (x0.62) for 8 s. Its own wounds land x0.85 (bony studs over its throat and hips).
- Pachycephalosaurus run from hunters (the dome was most likely for sparring with rivals), but a butt landed when
  cornered and standing its ground dazes the hunter (x0.62 speed) for 2.5 s.
- Carnotaurus, chasing, runs x1.08 on plains, coast and highlands and x0.85 in jungle, and turns at x0.8 (a
  stiff tail). Grown Carnotaurus keep 900 apart (T. rex 1300).

**Who hunts whom.** Carnotaurus: Dryosaurus, Parasaurolophus, Protoceratops, Pachycephalosaurus, Psittacosaurus,
Oviraptor, Troodon, the giants (Ankylosaurus, Brachiosaurus, Triceratops, Stegosaurus) under 55% grown, and
Struthiomimus only under 45 hunger or young. Carnotaurus' temperament is 0.5 (temper rises more slowly than T. rex's
0.68). T. rex: Stegosaurus and Pachycephalosaurus as any plant-eater. Deinonychus and Utahraptor: Pachycephalosaurus, and Stegosaurus as
Triceratops (young, or grown in a pack hunt by a bold one). Baryonyx: Pachycephalosaurus. Velociraptor: young
Pachycephalosaurus, or grown ones in a pack hunt. Deinonychus now fear Carnotaurus. Carnotaurus breeds only fed
over 60, with 2.9 prey per hunter in its home range and 5 prey per rival within 3000.

**Art.** Rows 13 (Stegosaurus), 14 (Pachycephalosaurus) and 16 (Carnotaurus) of `dino_parts_new.png`, cut from
Jon's sheet in wave 2. Every Stegosaurus tail is left unslimmed (as Ankylosaurus' club), alive or dead, so the
spikes keep their shape; its torso's tail root is sized from its `bodyw` (the body between the plates).

**Interface.** With a creature selected, the census goes to two columns of short names when 19 rows would be
under 16 px (on most screens), so the creature panel no longer covers the last rows. `ISLA_SPECIES` runs 0-18.
`ISLA_CARCASS=1` lays out Triceratops, Stegosaurus, Carnotaurus and Pachycephalosaurus carcasses.

Saves: `SAVE_VERSION` 10 (wave 3 saves don't load older ones).

**Tuning on the way (all to adaptations, none to numbers).** A first 250-day run had Carnotaurus hardly breeding:
they bunched on the plains and failed the crowding check, so grown Carnotaurus now keep 900 apart. The first
1,000-day runs (islands 1-4) had Stegosaurus at 46-235 (plan 12-35) and Triceratops squeezed: Stegosaurus now
breeds in Bloom only and rests 2x between clutches (as the slow-living Triceratops), with a narrower diet. Then
Pachycephalosaurus boomed (a mean of 150-200, living mostly in the jungle and squeezing Psittacosaurus): it now
runs from hunters instead of standing its ground, pounces on small game only under 70 hunger, digests the soft
jungle understorey poorly and shuns the jungle, is lighter and slower (health 115, was 150; speed 58, was 64), and
T. rex takes it as any plant-eater. Carnotaurus' temperament went from 0.6 to 0.5.

**Results: 16 islands, 1,000 days each (seeds 1-16, recolonisation on, 21 Dec 2026).** Mean of each island's
last 200 days, the range of those island means, the lowest count on day 1,000, and how many islands needed
recolonising from the sea (recolonisation events in all, and newcomers):

| Species | mean | island range | lowest on day 1,000 | recolonised (islands / events, newcomers) |
|---|---|---|---|---|
| Dryosaurus | 25 | 8-70 | 7 | 13 / 77, 797 |
| Parasaurolophus | 73 | 7-176 | 6 | 4 / 19, 200 |
| Ankylosaurus | 12 | 8-17 | 6 | 15 / 52, 605 |
| Brachiosaurus | 37 | 12-72 | 10 | 1 / 1, 10 |
| Oviraptor | 50 | 11-113 | 10 | 8 / 15, 155 |
| Deinonychus | 14 | 8-47 | 3 | 16 / 94, 977 |
| Baryonyx | 22 | 9-39 | 9 | 6 / 8, 82 |
| Tyrannosaurus rex | 55 | 8-99 | 8 | 12 / 24, 250 |
| Utahraptor | 32 | 7-79 | 4 | 14 / 50, 506 |
| Troodon | 31 | 12-74 | 6 | 7 / 10, 100 |
| Velociraptor | 18 | 10-37 | 4 | 15 / 60, 658 |
| Psittacosaurus | 64 | 13-139 | 8 | 9 / 46, 472 |
| Triceratops | 35 | 7-130 | 5 | 9 / 28, 283 |
| Protoceratops | 102 | 16-220 | 14 | 4 / 4, 43 |
| Struthiomimus | 232 | 124-354 | 121 | 4 / 4, 40 |
| Deinosuchus | 13 | 8-20 | 7 | 16 / 65, 654 |
| **Stegosaurus** | 29 | 8-130 | 4 | 13 / 41, 422 |
| **Pachycephalosaurus** | 23 | 8-84 | 3 | 14 / 65, 672 |
| **Carnotaurus** | 16 | 9-28 | 4 | 16 / 49, 493 |

- All three new species end inside or near their plan ranges (Stegosaurus 12-35, Pachycephalosaurus 10-30,
  Carnotaurus 4-14) on most islands, but all three lose their last breeding pair at some point on most islands
  and come back from the sea: they are the watch list's weak niches, as the plan expected.
- Stegosaurus: old age leads (2,227 deaths), then hunters (1,283: T. rex 824) and fights to the death (1,129,
  mostly with its own kind, 556). It lives mostly at the jungle edge on cycads (45% of its plant food).
- Pachycephalosaurus is mainly prey (8,150 of about 11,500 deaths: T. rex 2,481, Utahraptor 1,950, Carnotaurus
  1,431, Deinonychus 1,254, Velociraptor 800).
- Carnotaurus: old age leads (1,290), then fights to the death (906; with its own kind 346) and prey that fight
  back (739: Triceratops, Ankylosaurus, Stegosaurus); T. rex kills 657. It spends about half its time on the plains.
- Parasaurolophus, watched since PR #21 (a mean of 43 then on 8 islands), is at 73 here and needed help on 4
  islands of 16; Carnotaurus now takes a share of it (4,302 kills over the 16 islands).
- Compared with the wave 2 results above: Psittacosaurus is lower (64; 69 in wave 2, 124 after PR #21), Deinonychus
  lower (14, was 26), Triceratops about the same (35).

### Backing away, T. rex the apex predator, a rounder Stegosaurus (Jon, 21 Dec 2026; all estimated)
**Standing its ground, it sometimes gives a little ground.** An animal standing its ground now and then backs
away slowly, still facing the threat: each animal keeps its own 7-second clock and, in about one spell in three,
backs off for the first 2 s at 18% of its top speed (`backing_off`, `BACK_AWAY_FRAC`), but only onto land. It
lunges as before the moment a hunter coming for it is in reach, backing off or not. While standing its ground its
body keeps facing the threat instead of turning to the way it moves.

**T. rex is the apex predator.** (The three rules below were replaced on 22 Dec 2026 by fearsomeness and weight:
see the next section.) Before this, the commonest death of a T. rex was the prey it tackled (3,100 of
about 6,800 deaths on the 16 wave 3 islands: Triceratops 1,316, Stegosaurus 789, Ankylosaurus 774), and
Deinosuchus (468), Brachiosaurus and even Carnotaurus (71) killed grown rexes. Now:
- nothing hunts a grown (70%+) T. rex: no hunter counts one as prey, the croc and hungry hunters included
  (rival rexes still fight, and any animal it provokes may still fight it to the death);
- a grown rex takes 60% of a prey animal's counter-blow (horns, tail club, thagomizer) and of a defender's lunge
  (`REX_HIDE`);
- a Carnotaurus fears a grown T. rex and gives way to it (it joins the threat scan, as the pack raptors do).

Over 16 islands x 1,000 days (seeds 1-16, against the wave 3 results above): T. rex deaths from the prey it
tackled fell from 3,100 to 2,415 (Ankylosaurus 827, Triceratops 817, Stegosaurus 615), now level with old age
(2,005); Carnotaurus kills on rexes 71 to 40. Deinosuchus kills rose (468 to 676): with grown rexes no longer
its prey, these are now fights a rex picks or is provoked into at the water. T. rex mean of the last 200 days
55 to 59 (island range 19-104, lowest on day 1,000 20, was 8), needing help from the sea on 11 islands (was 12).
Other species stayed close to the wave 3 results: Stegosaurus 32 (10-107), Pachycephalosaurus 21 (9-75),
Carnotaurus 15 (8-24), Parasaurolophus 81 (10-203), Triceratops 31, Psittacosaurus 74, Deinonychus 16.

**A rounder Stegosaurus.** Jon's Stegosaurus torso read as a block. It is now drawn as a strip of slices
(`draw_torso_rounded`) whose width eases from full over the middle of the back to 74% at the shoulders and 80% at
the hips, alive and as a carcass. The art itself is unchanged.

### Fearsomeness by nature, and weight (Jon, 22 Dec 2026; all estimated)
Jon's rule: animals give precedence to T. rex, and to each other, purely by how intimidating each is by nature
and how much it weighs, never because a rule names a species. Before this, fearsomeness was only an animal's own
Hardiness and Strength, so a tough Dryosaurus outranked an average T. rex, and the rex needed exceptions. Those are
gone (nothing may hunt a grown rex; `REX_HIDE`; Carnotaurus gives way to it), and so are the species lists of who
fears whom and the x3 fight weight of armoured giants.

- **Fearsomeness** = the kind's own (1-10, `SpeciesDef::fearsome`) x (0.75 + 0.045 x (Hardiness + Strength)/2)
  x (0.6 + 0.4 x growth) x (0.55 + 0.45 x health fraction).
- **Mass** = the kind's adult mass (`SpeciesDef::mass`, rounded estimates) x size cubed.
- **Might** = fearsomeness x cube root of mass (kg). A raptor pack counts its members: x sqrt(pack size).

| Average adult | Fearsomeness | Mass (kg) | Might |
|---|---|---|---|
| Tyrannosaurus rex | 9 | 8,000 | 180 |
| Triceratops | 7.5 | 7,000 | 143 |
| Deinosuchus | 8 | 5,000 | 137 |
| Brachiosaurus | 4 | 35,000 | 131 |
| Ankylosaurus | 7 | 5,000 | 119 |
| Stegosaurus | 6.5 | 5,000 | 111 |
| Baryonyx | 6.5 | 1,700 | 77 |
| Carnotaurus | 6.5 | 1,500 | 74 |
| Parasaurolophus | 3.5 | 2,600 | 48 |
| Utahraptor | 6.5 | 350 | 46 |
| Pachycephalosaurus | 4.5 | 450 | 34 |
| Deinonychus | 5 | 75 | 21 |
| Protoceratops | 3.5 | 85 | 15 |
| Struthiomimus | 2.5 | 150 | 13 |
| Troodon | 3 | 50 | 11 |
| Velociraptor | 4 | 15 | 10 |
| Oviraptor | 3 | 33 | 10 |
| Dryosaurus | 2 | 80 | 9 |
| Psittacosaurus | 1.8 | 20 | 5 |

What might decides, for every animal:
- **Hunting**: on top of its tastes (the prey lists stay), a hunter attacks only at odds (its side's might / the
  quarry's) of at least (1.05 - 0.07 Aggression) x (0.6 + 0.4 x hunger / 60, up to 1): 0.67 for an average fed
  hunter, 0.4 for a starving one. This replaces "Aggression 8+ packs take on armoured adults".
- **Hunter on hunter**: as before (desperate, weak, smaller), but by might. A crippled one is judged at the usual
  odds, so a starving Carnotaurus leaves a healthy rex alone and may try a dying one.
- **Keeping clear**: a hunter keeps clear of one whose side is over 1.5x as mighty as its own (all hunters look out
  now, not just raptors and Carnotaurus); a plant- or egg-eater minds one over 0.65 of its own might, or any after it.
- **Giving way** at a carcass (any species, not just its own) and in squabbles: when the other side's might is over
  its own x (0.93 + 0.067 Aggression).
- **Fight or flight, and fights to the death**: odds are the ratio of might.
- **Bulk against blows** (`blow_share`): a counter-blow, defender's lunge, mobbing blow, shove or blow in a fight to
  the death lands at the cube root of (striker's mass / struck one's), 0.3 to 1. Triceratops on a rex 96%,
  Parasaurolophus 69%, Protoceratops 30%. A hunter's bite on its prey isn't blunted.

`cargo test --release might` checks the ranking, that a hurt or young rex loses its standing, and the blows.

**Test**: 8 islands x 400 days (seeds 1-8) against the previous version. Mean of the last 200 days (island range),
and newcomers from the sea:

| Species | Before | Now | Arrivals before / now |
|---|---|---|---|
| Dryosaurus | 62.3 (10-116) | 44.2 (12-94) | 40 / 75 |
| Parasaurolophus | 147.7 (72-212) | 98.5 (24-204) | 0 / 0 |
| Ankylosaurus | 13.4 (8-19) | 20.5 (9-54) | 101 / 76 |
| Brachiosaurus | 60.7 (10-76) | 65.7 (40-108) | 10 / 0 |
| Oviraptor | 30.5 (10-57) | 24.1 (13-41) | 43 / 63 |
| Deinonychus | 17.8 (11-57) | 69.4 (41-101) | 229 / 0 |
| Baryonyx | 38.7 (14-76) | 28.2 (13-42) | 10 / 0 |
| Tyrannosaurus rex | 22.8 (8-45) | 29.7 (15-67) | 93 / 41 |
| Utahraptor | 50.3 (15-98) | 19.4 (9-50) | 20 / 122 |
| Troodon | 45.5 (27-70) | 22.2 (11-47) | 10 / 41 |
| Velociraptor | 33.8 (10-84) | 23.4 (8-54) | 66 / 124 |
| Psittacosaurus | 69.9 (25-135) | 66.2 (11-164) | 32 / 91 |
| Triceratops | 46.3 (9-107) | 47.8 (14-110) | 32 / 10 |
| Protoceratops | 106.0 (10-188) | 71.3 (18-120) | 20 / 20 |
| Struthiomimus | 75.8 (17-189) | 184.2 (36-334) | 20 / 0 |
| Deinosuchus | 12.1 (9-18) | 11.3 (8-13) | 122 / 211 |
| Stegosaurus | 36.7 (14-101) | 26.4 (7-83) | 43 / 116 |
| Pachycephalosaurus | 43.1 (11-69) | 29.8 (13-52) | 71 / 103 |
| Carnotaurus | 17.8 (10-26) | 17.6 (13-22) | 103 / 91 |

- T. rex killed by the big plant-eaters (Triceratops, Ankylosaurus, Stegosaurus, Brachiosaurus): 308 to 113. By
  Carnotaurus 3 and 3, by Utahraptor 13 to 0, by Deinosuchus 80 to 88 (its nearest rival in might among hunters).
- Deinonychus rose most: packs no longer throw themselves at Brachiosaurus unless bold or starving, and live largely
  on Struthiomimus, which rose too. Utahraptor fell and needed more help from the sea.
- Shorter and fewer runs than the 16 x 1,000 days of the wave tests; ranges are wide, so small shifts are noise.

### Remembering each other, and visible thought (Jon, 22 Dec 2026; all estimated)
Animals used to remember places and kinds of dinosaur, but never individuals. Now each holds up to four **ties**
(`src/bonds.rs`): 2 below Intelligence 4, 3 below 7, else 4. A tie has a strength of 0-30, fades by 1 a day
(companions apart 2; half as fast at Intelligence 7+), and goes when the other animal dies. With its slots full, an
animal lets go of its faintest tie, if that is no stronger than the new one, but never of its mother.

| Tie | How it forms | What it does |
|---|---|---|
| Mother | hatching (kept until grown, then a companion) | until 72% grown a youngster keeps by her instead of the middle of the herd; one of a solitary kind trails after her. Not raptor packs, which are close already |
| Mate | a clutch together, +12 | he will go up to twice as far for an earlier mate; his mother, young or rivals are his last choice |
| Companion | calm time side by side, +0.35 every 2 s, counts from 4; or driving a hunter off the other, +10 | they drift together in the herd, follow each other in a breakaway, and raise no temper |
| Bitten by | surviving a hunter's bite, 24 | wary of that very hunter from up to x1.5 as far, berth up to x1.4 |
| Saw attack | seeing a hunter strike a herd-mate, 9 | the same, by its strength |
| Hurt by | prey that struck this hunter, 8 | that very animal is a less tempting mark (up to -250 x (1.3 - 0.1 Aggression)) |
| Rival | trading blows without backing down, 8 | temper rises faster with it (up to x(1 + 0.1 Aggression)) |
| Gives way to | running from a shove, 8 | backs off from that one without a fight |

Calm time beside an old foe wears the grudge away first. No tie looks at species or numbers left: it is all what
the animal itself has lived through.

- **Looking before drinking**: a plant- or egg-eater of Intelligence 4+, or any that remembers danger there, stops
  0.8 + 0.1 x Intelligence s (+0.8 s if it fears the place) 90-240 short of the water, at most every 40 s and never
  when parched (thirst 12 or less). While it stands it looks round every step, and minds hunters from the full
  distance, not the 0.6 of one intent on its drink.
- **Turning heads** (`World::attention`, `head_turn` in render.rs): the head turns up to 60 degrees towards its
  prey, foe or suitor; a hunter in view; an old enemy; a youngster trailing behind its mother; a companion; or
  something moving nearby. A long neck bends with it. Sentries look from side to side, and a runner looks back.
  Drawing only: worked out about 4 times a second, and only for animals close enough on screen to show a head.
- **Why it does it** (`World::thought`): a line under "Doing" in both panels, built from the facts the choice was
  made on, such as "Walking further to drink: it remembers danger at the nearest water". The panels also list whom
  it knows. Neither changes the simulation (`cargo test --release bonds` checks that, the fading and the slots).
- Ties are saved after the rain ponds, so old saves load (their animals start with none), and older builds of the
  game can load new saves.
- `ISLA_LOOK=<n>` with `--screenshot` selects the n-th good-sized animal looking to one side.

**Test**: 8 islands x 300 days (seeds 11-18) against the previous version. Mean of the last 200 days (island range),
and newcomers from the sea:

| Species | Before | Now | Arrivals before / now |
|---|---|---|---|
| Dryosaurus | 68.5 (38-99) | 62.4 (30-130) | 0 / 10 |
| Parasaurolophus | 115.7 (77-140) | 129.9 (42-182) | 0 / 0 |
| Ankylosaurus | 16.6 (8-22) | 18.1 (12-29) | 54 / 33 |
| Brachiosaurus | 60.7 (49-78) | 61.7 (40-84) | 0 / 0 |
| Oviraptor | 28.4 (15-44) | 37.9 (24-70) | 31 / 0 |
| Deinonychus | 82.5 (36-101) | 61.5 (14-100) | 0 / 10 |
| Baryonyx | 28.4 (16-46) | 29.8 (9-50) | 0 / 20 |
| Tyrannosaurus rex | 19.0 (8-33) | 25.4 (15-45) | 41 / 21 |
| Utahraptor | 22.4 (6-39) | 21.5 (13-53) | 40 / 61 |
| Troodon | 22.0 (8-41) | 22.2 (14-37) | 41 / 41 |
| Velociraptor | 31.1 (17-60) | 37.7 (14-73) | 31 / 32 |
| Psittacosaurus | 96.6 (22-134) | 108.0 (29-201) | 20 / 24 |
| Triceratops | 43.1 (11-79) | 58.5 (9-94) | 20 / 21 |
| Protoceratops | 67.8 (16-141) | 90.5 (21-183) | 23 / 20 |
| Struthiomimus | 93.2 (14-194) | 57.0 (25-134) | 20 / 0 |
| Deinosuchus | 10.5 (8-14) | 13.2 (10-19) | 140 / 110 |
| Stegosaurus | 25.9 (11-90) | 17.1 (9-30) | 72 / 75 |
| Pachycephalosaurus | 48.6 (11-95) | 34.2 (9-109) | 65 / 123 |
| Carnotaurus | 15.0 (9-23) | 15.2 (6-26) | 113 / 92 |

- All animals together: 896 to 902. Nearly every species' ranges overlap widely, so with 8 islands most of these
  shifts can't be told from chance; the largest falls (Struthiomimus, Deinonychus, Stegosaurus, Pachycephalosaurus)
  and rises (Protoceratops, Triceratops, T. rex) are the ones to watch in a longer run.
- At the end of a run about a third of all animals had a companion, 17% a mate and 8% their mother; 10% had seen a
  known hunter strike their herd, 9% gave way to someone. Only a handful had been bitten by a hunter and lived.
- Speed: four islands run for 6 and for 30 days, three times each, took the same time as before within the spread
  between repeats (30 days: 55-61 s before, 56 s now).

### Utahraptor, an ambusher that picks its fights (Jon, 22 Dec 2026; all estimated)
The long test of "Fearsomeness by nature, and weight" (PR #24) confirmed that Utahraptor dropped: a mean of 9 in the
last 200 days, against 32 in the wave 3 test, with nearly every island needing newcomers. It mostly died fighting
grown giants (Brachiosaurus, Triceratops, Stegosaurus, Ankylosaurus) and T. rex: judging prey by might alone had let average
bands attack grown horned and spiked giants that only very bold bands tried before. Jon asked for behaviours that
help it survive, from what is known about it:

- **Ambush.** A band now lies in wait in cover by drinking places, as lone ones did. (Built heavily, with leg
  proportions of an ambusher rather than a runner: Kirkland et al. 1993; Paul 2016.)
- **Habitat.** It favours forest and riverbanks (jungle +0.6, river +0.5, plains +0.1, elsewhere -0.3), after the
  wooded rivers and open floodplain of the Yellow Cat Member where it is found.
- **Giants only in trouble.** A band attacks a grown Ankylosaurus, Brachiosaurus, Triceratops or Stegosaurus only
  when it is under 60% health, seriously wounded, lamed or in deep water (`in_trouble`), and the odds still suit it.
  (The Stikes Quarry block holds Utahraptor of all ages with an iguanodont, thought mired in quicksand: Kirkland et
  al. 2016. Whether they hunted together there is not settled.)
- **Raptor grip.** Any pack raptor pins prey no heavier than itself: it can't strike back and is slowed for 2.5 s
  (Fowler et al. 2011, on Deinonychus and its relatives). By mass, this helps the heavy Utahraptor most.

**Test: 7 islands x 1,000 days** (seeds 1-7; stopped there at Jon's request, so not the full 16), PR #24 against this
change, both without PR #25's memory of each other or PR #27's temperament. Mean of the last 200 days (island range), and newcomers:

| Species | PR #24 | Now | Arrivals before / now |
|---|---|---|---|
| Dryosaurus | 12.7 (8-21) | 15.3 (10-24) | 532 / 376 |
| Parasaurolophus | 46.1 (9-113) | 60.7 (10-132) | 194 / 214 |
| Ankylosaurus | 12.1 (9-17) | 12.7 (7-23) | 378 / 400 |
| Brachiosaurus | 33.4 (7-72) | 45.8 (12-57) | 62 / 20 |
| Oviraptor | 25.7 (11-49) | 33.4 (12-93) | 152 / 166 |
| Deinonychus | 36.3 (9-88) | 30.1 (7-61) | 157 / 91 |
| Baryonyx | 16.4 (10-25) | 23.3 (9-58) | 84 / 92 |
| Tyrannosaurus rex | 58.5 (10-109) | 59.9 (31-98) | 61 / 40 |
| Utahraptor | 9.3 (7-13) | 18.5 (9-44) | 504 / 230 |
| Troodon | 35.8 (15-65) | 36.2 (13-81) | 100 / 81 |
| Velociraptor | 25.0 (10-48) | 28.3 (11-45) | 331 / 457 |
| Psittacosaurus | 29.9 (14-50) | 77.7 (27-174) | 247 / 110 |
| Triceratops | 46.5 (8-116) | 37.6 (9-106) | 96 / 101 |
| Protoceratops | 60.2 (14-147) | 82.8 (13-171) | 82 / 132 |
| Struthiomimus | 341.5 (246-437) | 258.7 (38-449) | 0 / 20 |
| Deinosuchus | 10.9 (9-14) | 10.3 (8-14) | 456 / 413 |
| Stegosaurus | 21.7 (8-29) | 17.8 (9-48) | 284 / 232 |
| Pachycephalosaurus | 16.2 (8-32) | 30.8 (8-111) | 338 / 216 |
| Carnotaurus | 17.4 (9-27) | 15.2 (11-20) | 213 / 306 |

- Utahraptor from day 200 on: a mean of 14 before, 26 now. It still ends low on most islands: T. rex is now its
  main killer (444 of 1,211 violent deaths).
- Tried and left out: having any badly outmatched but faster animal run rather than fight to the death. Over
  4 islands (two of them cut short) it did not help Utahraptor further.

### Temperament: curiosity, sociability and nerve (Jon, 22 Dec 2026; all estimated)
Three traits beside the six stats (`src/temper.rs`), 1-10 and rolled and inherited the same way (founders and arrivals
normal(5.5, 1.7); hatchlings 65% from their parents, with a nudge). They don't fade with age, and neither end is
better: each bends choices an animal already makes, and 5.5 changes nothing. Below, "lean" runs from -1 (at 1) through
0 (at 5.5) to +1 (at 10). Nothing looks at which temperaments are common, so which ones last is up to the island.

| Trait | What a high one does | What it gains | What it risks |
|---|---|---|---|
| Curiosity | at 6+, fed and at ease, sometimes goes to look at a carcass, new pond, small-game colony or harmless animal up to 520 away (chance 4% per point over 5 each time it would shift about; at most every 60 s). Loners roam up to 35% further; hungry with nothing in sight, casts about for food up to 35% further | learns the best feeding (a hunter: prey ground) within 300 of it as well as 4 visits would teach it | away from the herd, and minds hunters from only 0.6 of the usual distance on the way |
| Sociability | keeps nearer the middle of the herd (up to 35%), feeds closer in, runs with the others more, makes companions up to 50% faster, needs up to 20% less room, breaks away less (up to 60%) | numbers around it, fewer squabbles | eats what the others have left |
| Nerve | lets hunters come up to 30% nearer before moving off (berth 25%), panics up to 40% slower, eats where it was frightened below hunger 25 + 15 x lean, looks less long before drinking; a hunter takes on up to 12% worse odds | loses less time to alarm; bigger prey | is nearer when the hunter strikes; hunters get hurt |

A low trait does the reverse. The panels show the three numbers and which stand out ("By nature: curious, a loner");
the reason line says when curiosity or nerve is behind what it does. The old "Nerve:" line (fight or flight, which goes
by Aggression) is now "Stance:". Each animal's temperament is drawn from a stream of its own, so it doesn't shift the
island's other dice. Saved after the ties: old saves load, their animals getting a temperament on loading, and older
builds load new saves. Soak reports gain TEMPER lines (per trait and low/middling/high: animal-days, hunger, killed,
starved, clutches).

**Test** (small, at Jon's request): 4 islands x 100 days (seeds 31-34) against the previous version. Mean over the run
(island range), and newcomers from the sea:

| Species | Before | Now | Arrivals before / now |
|---|---|---|---|
| Dryosaurus | 108.8 (102-114) | 87.8 (79-97) | 0 / 0 |
| Parasaurolophus | 85.7 (64-111) | 114.0 (76-143) | 0 / 0 |
| Ankylosaurus | 32.7 (28-37) | 34.0 (22-44) | 0 / 0 |
| Brachiosaurus | 42.4 (28-49) | 36.9 (24-46) | 0 / 0 |
| Oviraptor | 40.1 (22-54) | 34.5 (22-41) | 0 / 0 |
| Deinonychus | 44.7 (26-69) | 34.6 (19-45) | 0 / 0 |
| Baryonyx | 39.8 (32-43) | 28.1 (23-37) | 0 / 0 |
| Tyrannosaurus rex | 19.6 (10-30) | 13.6 (9-25) | 11 / 10 |
| Utahraptor | 23.2 (18-26) | 10.2 (8-15) | 10 / 37 |
| Troodon | 37.7 (34-44) | 34.7 (26-47) | 0 / 0 |
| Velociraptor | 34.1 (13-73) | 63.5 (54-80) | 0 / 0 |
| Psittacosaurus | 99.7 (71-126) | 98.5 (76-160) | 0 / 0 |
| Triceratops | 32.8 (26-43) | 36.4 (27-44) | 0 / 0 |
| Protoceratops | 73.5 (51-88) | 64.9 (50-87) | 0 / 0 |
| Struthiomimus | 59.2 (27-82) | 46.1 (40-53) | 0 / 0 |
| Deinosuchus | 7.4 (6-9) | 8.4 (8-9) | 20 / 40 |
| Stegosaurus | 14.9 (11-19) | 17.5 (13-26) | 10 / 10 |
| Pachycephalosaurus | 30.4 (14-42) | 32.6 (14-45) | 0 / 10 |
| Carnotaurus | 8.8 (4-12) | 10.4 (7-17) | 18 / 21 |

- All animals together: 835 to 807. Too few islands to say much about single species, but Utahraptor is lower with no
  overlap between the ranges, and was lower (16.9) in a first run of this version too: the one to check in a longer test.
- **Does each trait cut both ways?** Only partly shown. Over both runs of this version, steady hunters (7+) were killed
  more than nervous ones (1-4), 1.06 against 0.89 per 100 animal-days, and laid slightly more clutches, 2.35 against
  2.16. Steady plant- and egg-eaters were killed a little more too, 1.67 against 1.58, near the edge of chance.
  Curiosity and sociability made no difference that held up. (Curiosity first widened every food search, which only
  cost clutches, 2.54 against 2.75; it now widens only the search in lean times, and that cost is gone.)
- **Selection**: island-born animals still average close to 5.5 in every trait. 100 days is about one long life, too
  short to see any temperament win out.
- Speed: about 3% slower (12.2 s against 11.8 s for 4 islands x 10 days, three times each).

### Appetite follows body size (Jon, 22 Dec 2026; estimated)
Appetite (`Creature::calorie_mult`) used to stop falling at body radius 14, so a 20 kg Psittacosaurus needed as much as
a 2,600 kg Parasaurolophus. Now it goes on falling below that: (radius / 14)^0.3 (`APPETITE_SMALL`), with ^1.5 above 14 as
before. Average adults: Velociraptor 0.78, Psittacosaurus 0.79, Dryosaurus 0.85, Struthiomimus and Protoceratops 0.88,
Deinonychus 0.90, Parasaurolophus 0.99; the young of every kind need less too. Everything weighted by appetite follows: hunger, rough
forage, and the food-per-mouth and prey-per-hunter breeding checks.
- Food still brings the same share of an animal's water (`Creature::food_quench`), so eating less doesn't mean drinking more.
- Small game is worth the same to a small hunter as before.

**Test**: 3 islands x 100 days (seeds 1-3), against the same seeds before. Mean of days 51-100 (island range):

| Species | Before | Now |
|---|---|---|
| Dryosaurus | 123 (109-140) | 128 (98-182) |
| Parasaurolophus | 105 (68-151) | 120 (76-169) |
| Ankylosaurus | 26 (20-32) | 40 (35-48) |
| Brachiosaurus | 56 (30-89) | 37 (28-45) |
| Oviraptor | 48 (33-57) | 40 (19-58) |
| Deinonychus | 52 (38-69) | 74 (47-105) |
| Baryonyx | 30 (29-31) | 38 (27-48) |
| Tyrannosaurus rex | 12 (6-23) | 22 (16-25) |
| Utahraptor | 35 (29-43) | 36 (16-69) |
| Troodon | 50 (38-58) | 26 (21-35) |
| Velociraptor | 55 (12-90) | 68 (62-77) |
| Psittacosaurus | 126 (91-154) | 152 (139-159) |
| Triceratops | 38 (35-42) | 39 (32-43) |
| Protoceratops | 74 (52-92) | 96 (84-111) |
| Struthiomimus | 65 (43-90) | 52 (46-58) |
| Deinosuchus | 11 (9-15) | 7 (5-9) |
| Stegosaurus | 21 (6-37) | 23 (16-32) |
| Pachycephalosaurus | 29 (18-44) | 26 (9-43) |
| Carnotaurus | 17 (13-19) | 20 (15-23) |

- All animals together on day 100: 974, 946, 1036 before, 1045, 1037, 1009 now. No species fell to none.
- Tried first: ^1.5 at every size, which grew the island to about 2,000 animals (raptors about four times as many), and
  ^0.6, which gave about 1,320.
- 100 days on 3 islands shows there is no early collapse or explosion; it says little about single species or the long run.

### Living together without newcomers (Jon, 22 Dec 2026; values estimated)
Jon's aim: with recolonisation off, every species lasts 500 days on at least 9 islands in 10, by its own behaviour. The
changes, none of them a cap or a rescue:
- **Its own kind crowds an animal most.** The home-range breeding checks (food per mouth, prey per hunter) now weigh each
  rival's appetite x2 when it is of the animal's own kind (`OWN_KIND_RIVAL`) and x0.5 when it isn't (`OTHER_KIND_RIVAL`);
  the animal itself counts once. Before, every mouth counted the same, so the commonest species shut the rare ones out.
  Brachiosaurus foliage and Baryonyx fish are as before.
- **T. rex** is given way to by every other hunter, so only another rex is a serious rival to one: x5 for a rex, x0.25 for
  others (`REX_OWN_RIVAL`, `REX_OTHER_RIVAL`). It counts the armoured giants as prey in that check, as it hunts them.
- **Loners find each other.** A solitary suitor on his way keeps going until hunger 38 or thirst 35 (was 50 and 45), and
  she may be as hungry as 36 (was 45). A solitary female fit to breed that he is calling walks to meet him. Before, he
  gave up on the way and both died of old age. Loners that have only come to mate no longer count as crowding.
- **Hunters walk round giants** (Jon): a hunter that sees a grown Ankylosaurus, Brachiosaurus, Triceratops or Stegosaurus
  mightier than 0.6 of its side keeps out of its personal space (at least 4 body radii) unless it is hunting, stalking or
  committed to a quarry. Packs choosing where to go count giants within 600 as a drawback; they used to count as prey.
- **Hunters pick their fights with giants.** A sound, grown giant is attacked only at odds of 1.6 or better (`GIANT_ODDS`),
  unless the hunter is below 25 hunger, and a hunter breaks off from one at 60% health + 2.5% per Intelligence (was 45%).
- **Fears no longer mix.** The list of feared species had room for 16, so fear of Stegosaurus, Pachycephalosaurus or
  Carnotaurus was also fear of Dryosaurus, Parasaurolophus or Ankylosaurus. This changes the save layout
  (`SAVE_VERSION` 11): older saves don't load.
- Deinosuchus and Carnotaurus start with 12 animals (was 6).

**Test**: 500 days, recolonisation off; 20 islands before (seeds 1-20), 30 new islands now (seeds 301-330). Species lost
per island: 6.6 before, 1.9 now. Numbers are the mean of days 200-500 (mean of each island's peak):

| Species | Died out before | Died out now | Number before | Number now |
|---|---|---|---|---|
| Dryosaurus | 8 of 20 | 3 of 30 | 49 (171) | 65 (166) |
| Parasaurolophus | 3 of 20 | 3 of 30 | 135 (211) | 60 (143) |
| Ankylosaurus | 8 of 20 | 0 of 30 | 16 (43) | 62 (87) |
| Brachiosaurus | 0 of 20 | 0 of 30 | 56 (82) | 53 (76) |
| Oviraptor | 5 of 20 | 4 of 30 | 29 (68) | 77 (124) |
| Deinonychus | 0 of 20 | 0 of 30 | 113 (160) | 84 (116) |
| Baryonyx | 2 of 20 | 0 of 30 | 33 (52) | 61 (81) |
| Tyrannosaurus rex | 6 of 20 | 9 of 30 | 30 (50) | 12 (24) |
| Utahraptor | 12 of 20 | 3 of 30 | 16 (40) | 55 (79) |
| Troodon | 6 of 20 | 1 of 30 | 19 (46) | 64 (94) |
| Velociraptor | 5 of 20 | 0 of 30 | 57 (124) | 89 (131) |
| Psittacosaurus | 5 of 20 | 0 of 30 | 76 (205) | 95 (193) |
| Triceratops | 3 of 20 | 0 of 30 | 63 (101) | 47 (76) |
| Protoceratops | 7 of 20 | 3 of 30 | 79 (173) | 69 (138) |
| Struthiomimus | 0 of 20 | 1 of 30 | 183 (258) | 173 (239) |
| Deinosuchus | 19 of 20 | 5 of 30 | 0 (8) | 18 (35) |
| Stegosaurus | 11 of 20 | 6 of 30 | 23 (44) | 30 (53) |
| Pachycephalosaurus | 14 of 20 | 10 of 30 | 19 (56) | 51 (93) |
| Carnotaurus | 18 of 20 | 8 of 30 | 2 (14) | 23 (55) |

- T. rex's highest number on any island was 35.
- Still short of 9 in 10: Oviraptor, Deinosuchus, Stegosaurus, Carnotaurus, T. rex and Pachycephalosaurus.
- With recolonisation on (4 islands x 300 days, seeds 401-404) no species was missing at the end; T. rex averaged 8, 9, 13
  and 36 over days 100-300, with peaks of 15, 15, 19 and 50. Not tested beyond 500 days.
- T. rex trade-off: counting other hunters x0.5 and its own kind x2, as other species do, it averaged 60 and lasted on
  12 islands of 12; at about 12 it is rare, and small numbers die out by chance.
- Tried and dropped: hunters eating sooner, switching to common prey, stronger habitat preference, crowded loners moving
  away, judging a home by prey size or by plant kinds, and ending fights to the death among a species' own kind (no
  difference, so those stay as they were). Removing the fixed neighbour limits outright let Troodon reach about 800.

### Day, night and sleep (Jon, 22 Dec 2026; values estimated)
Jon's plan: a day long enough to live through, a night that is dangerous because it is hard to see and some hunters are fast
in it, animals that need their sleep and take shelter for it, on high ground if they can. In `src/sleep.rs` unless noted.

**The clock.** A day is 30 minutes: 20 of daylight from sunrise at 06:00, 10 of night from sunset at 22:00 (`DAY_SECONDS`
1800). Dusk and dawn each take about 1 h 25 min of the clock. An hour of the clock is 75 s. A season is 10 minutes
(`SEASON_SECS`), so a year is a day and a third. Things that ran by the old 45 s day keep their real-time pace on a
"beat" of 45 s (`BEAT`): memories fading, carcasses (3 beats), rain ponds, small game, breakaways, arrivals from the sea.
Plants grow at 40% of their pace at night.

**Lives** are twice as long: 1.5 to 4.2 real hours by kind (3 to 8 days), with 3.5 times the childhood, so most young spend at
least a night beside their parents, and twice the rest between clutches. Compared over the same real time, without newcomers:

| Season | Lives | Islands | Species lost per island (one animal or none left) |
|---|---|---|---|
| 30 min | as before | 2 | 11.0 |
| 10 min | as before | 2 | 5.5 |
| 15 min | doubled | 1 | 2.0 |
| 10 min | doubled | 8 | 1.6 |

Long seasons with short lives made every kind breed and stop breeding together, so numbers boomed and crashed.

**Who is up when.** By night: Velociraptor, Troodon, Oviraptor, Deinosuchus. At dawn and dusk: Deinonychus, Utahraptor,
Protoceratops, Baryonyx. Round the clock in naps: Brachiosaurus, Triceratops, Parasaurolophus, Stegosaurus, Ankylosaurus,
T. rex. By day: Dryosaurus, Psittacosaurus, Pachycephalosaurus, Struthiomimus, Carnotaurus. Fossil eye sockets point to small
hunters such as Velociraptor being nocturnal and big plant-eaters being active round the clock (Schmitz & Motani 2011);
the rest are estimates.

**Sleep need** (0-100, a second bar beside fatigue) climbs while awake and falls while asleep, at rates set by the hours of
sleep each kind needs: Brachiosaurus 4, Triceratops, Parasaurolophus and Stegosaurus 5, Ankylosaurus 7, night hunters 9.5,
dawn and dusk kinds 9, the rest 8. An animal beds down at a need of 75, less up to 45 when its body clock says sleep. Above
80 sleep is overdue: it tires up to 1.6x as fast and sees up to 15% less far. **Fatigue** is now stamina alone: up
0.3 + 0.5 x speed + 1.6 x speed squared a second (speed as a share of its top speed), down 2.4 a second at rest and 1.2 asleep;
above 85 it has to rest.

**Shelter.** At bedtime a herd moves to a roost, and each animal picks its own bed: in undergrowth, under trees, beside
boulders or below a slope, on higher ground, near the others and not where it remembers danger (a youngster beside its mother).
Good places are better hidden, not safe by rule. One herd member in five keeps watch in turns of two minutes, from the highest
spot near by. High ground lets any animal see up to 25% further.

**Waking.** A sleeper only hears and smells. Danger wakes it at once, with +12 fatigue and a stumble that is longer the more
sleep it needed. Noise near by may wake it (+12), and it may stir on its own (+4); then it looks round for a few seconds and settles
again. The deeper its need, the less wakes it, so a bad night doesn't spiral. Hunger or thirst below 16 gets it up. A hunter below
58 hunger hunts before it goes to sleep. Sleepers burn food and water at 20%.

**Packs sleep as one.** A Deinonychus, Utahraptor or Velociraptor lies down sooner when most of its pack is asleep and stays up
longer when most are awake (up to 24 or 16 points of sleep need), and gets up with the others once its need is under 45. Before, packs
were half asleep at any hour and hunted short-handed.

**Night** cuts sight to 95% of daylight for night kinds, 75% for dawn and dusk kinds, 55% for round-the-clock kinds and 40% for
day kinds; ears and noses work as well as by day. Nobody is faster at night.

**Packs prowl at night** (Jon). In the dark a Deinonychus, Utahraptor or Velociraptor pack goes hunting at a hunger of 90, 82 and 78 (78, 70
and 60 by day), turns towards a herd it scents even when it was on its way elsewhere, and prefers sleeping herds (one fully asleep counts as
half as far). Deinonychus and Utahraptor no longer lie down again in the depth of night; they sleep it off over midday.

**Other changes.** An egg thief waits for its moment and goes through with a dash once close (it used to swing between creeping and
dashing). Deinonychus and Utahraptor breed when fed above 60 (were 64 and 68), since hunters that sleep are seldom so full.
Hunters that lie in wait by water (Utahraptor, T. rex, a lone Deinonychus) now go looking for prey for about half a minute or more
between waits, and seldom wait at night, when little comes to drink: hundreds of waits had brought a handful of bites, and
Utahraptor spent a sixth of its time at it. Oviraptor lays 3 eggs (was 2; its fossil nests hold many more).

**Skipping time.** The +1 day and +5 days buttons are gone. To daytime, +1 day, +6 hours and +1 hour replace them, with a Stop button;
pause and speed are unchanged. By day (06:00 to 22:00) the first button reads To nighttime instead, and goes to 22:43, when dusk is over. Steps cost about 40% less than at first (mates looked up by kind, hunters kept in their own
search grid, plants growing in turns, one step in four).

**Saves** from before (`SAVE_VERSION` 11 and below) don't load. The history graph is kept by the hour.

**Test**: 12.5 days (22,500 s, the same time as the 500 old days of the test above), recolonisation off, 24 new islands (seeds
701-724), against the 30 islands of the test above. Species lost per island: 1.9 before, 0.9 now. Numbers are the mean from day 5 on (mean of
each island's peak):

| Species | Died out before | Died out now | Number before | Number now |
|---|---|---|---|---|
| Dryosaurus | 3 of 30 | 1 of 24 | 65 | 64 (108) |
| Parasaurolophus | 3 of 30 | 1 of 24 | 60 | 62 (93) |
| Ankylosaurus | 0 of 30 | 0 of 24 | 62 | 66 (82) |
| Brachiosaurus | 0 of 30 | 0 of 24 | 53 | 61 (78) |
| Oviraptor | 4 of 30 | 0 of 24 | 77 | 71 (109) |
| Deinonychus | 0 of 30 | 3 of 24 | 84 | 26 (43) |
| Baryonyx | 0 of 30 | 0 of 24 | 61 | 58 (71) |
| Tyrannosaurus rex | 9 of 30 | 6 of 24 | 12 | 10 (15) |
| Utahraptor | 3 of 30 | 3 of 24 | 55 | 21 (30) |
| Troodon | 1 of 30 | 0 of 24 | 64 | 43 (62) |
| Velociraptor | 0 of 30 | 0 of 24 | 89 | 70 (103) |
| Psittacosaurus | 0 of 30 | 0 of 24 | 95 | 92 (143) |
| Triceratops | 0 of 30 | 0 of 24 | 47 | 58 (76) |
| Protoceratops | 3 of 30 | 1 of 24 | 69 | 72 (105) |
| Struthiomimus | 1 of 30 | 0 of 24 | 173 | 142 (191) |
| Deinosuchus | 5 of 30 | 0 of 24 | 18 | 30 (37) |
| Stegosaurus | 6 of 30 | 1 of 24 | 30 | 31 (44) |
| Pachycephalosaurus | 10 of 30 | 6 of 24 | 51 | 22 (40) |
| Carnotaurus | 8 of 30 | 0 of 24 | 23 | 46 (60) |

- 15 of 19 species last on at least 9 islands in 10 (13 before). Short of it: Deinonychus and Utahraptor (21 of 24 each), T. rex and
  Pachycephalosaurus (18 of 24 each). Islands differ widely, so a difference of one or two is chance.
- Deinonychus and Utahraptor are less than half as common as before. T. rex averages 10, with a highest of 30 on any island.
- Kills peak at dawn (06:00) and around 20:00. The middle of the night is a little quieter than the day (about 10% fewer kills an hour), with
  far fewer animals up and about.
- Lives are doubled, so the same time covers about half as many generations as the earlier test.
- Not tested: longer than 12.5 days, with recolonisation on, or by hand on a real phone.

The test above was made before packs prowled at night. With it, on 8 of the same islands (seeds 701-708, 12.5 days), kills an hour between
23:00 and 05:00 went from 6% below daytime (08:00 to 18:00) to 27% above it. Species lost per island went from 1.0 to 1.25 on
those islands, within chance. Psittacosaurus, Dryosaurus and Protoceratops lasted on all 8. Deinonychus
did not recover (16 at the end on average, 23 before), Carnotaurus averaged 31 (50 before) and Pachycephalosaurus lasted on 5 of 8 (7 before);
8 islands are too few to tell such changes from chance.

### T. rex picks its fights (23 Dec 2026; values estimated)
With recolonisation off, T. rex died out on 9 of 24 islands. About 30% of its deaths were in fights to the death, many with animals it
could have walked away from. It now weighs up a fight before and during it, from what it can see: size, build, weapons and wounds. It
gets no extra health and there is no cap on its numbers.
- **Cost of a fight** = how long the foe would last against its bites x how hard the foe hits back, as a share of the health it has
  now (above 1 it would be dead first). A quarry no heavier than itself costs 0.4 of that, and one asleep or in trouble 0.6 of that again.
- **Stake**, the share of its health it will risk = (0.34 + 0.04 x Aggression) x (2 - hunger/60, from 1 to 2). At Aggression 5.5: 0.56
  when fed, 1.1 when starving. An average healthy rex still takes on a grown Ankylosaurus (0.46); a wounded one does not.
- **Choosing prey:** it skips quarry that costs more than its stake and prefers cheaper quarry.
- **When struck,** it doesn't turn on a foe that costs more than its stake if it can outrun it (1.1x its speed). It backs off instead of
  shoving such an animal.
- **Breaking off:** it leaves a fight to the death once the cost passes 1, and springs clear (3 s of flight, no hunting for 3.5 s) of an
  animal fighting it to the death when the cost passes 0.35, if it can outrun it. If it can't, it fights on: turning its back on a
  Deinosuchus at the water's edge got it killed.
- **Mending:** below 60% health, or with a serious wound, it rests instead of hunting until 80%, unless its hunger falls to 35 or less.
- **Duels:** a rival quits below 70% - 3.5% per Aggression point of its health (was 35% - 4%).
- **Courting:** a male that has set out for a female no longer gives up when he gets a little hungry or crosses poor ground, and he sets
  out only for a female whose own home range could feed young.
- **Judging a home to breed:** only prey it would dare to take counts.

Test: 24 islands (seeds 701-724), 12.5 days, recolonisation off, the same islands before and after. "Lost" means one or none left.

| | Lost before | Lost now | Mean at the end before | now |
|---|---|---|---|---|
| T. rex | 9 | 3 | 10 | 15 |
| Deinonychus | 5 | 7 | 23 | 21 |
| Utahraptor | 5 | 4 | 21 | 23 |
| Pachycephalosaurus | 6 | 5 | 27 | 32 |
| Dryosaurus | 1 | 1 | 67 | 58 |
| Carnotaurus | 3 | 0 | | |
| Stegosaurus | 1 | 4 | | |
| Species lost per island | 1.50 | 1.17 | | |

- T. rex lasts on 21 of 24 islands (15 before), just short of 9 in 10. Its highest number averages 25 an island (19 before), with 36 the
  most on any. Fights to the death are about 7% of its deaths (30% before) and old age 49% (33% before).
- For the other species a difference of a few islands is within chance. Stegosaurus (4 lost, 1 before) is the one to watch.
- **Tried and left out: the same for Deinonychus and Utahraptor.** On the same 24 islands Deinonychus was lost on 4 and Utahraptor on 4,
  little different from before, while Dryosaurus was lost on 3 (1 before) and 5 in an earlier version. `weighs_fights` in `src/sim.rs`
  is the switch.
- **Tried and left out: Pachycephalosaurus** seeing further, fleeing uphill, sleeping high, and keeping in closer bands. None clearly helped.
- Results from 8 islands misled more than once here; 24 were needed.
- Not tested: longer than 12.5 days, with recolonisation on, or by hand in a browser or on a phone.

### Raptor packs bite harder together (23 Dec 2026; values estimated)
A Deinonychus or Utahraptor bites 50% harder for each pack-mate at the same quarry with it, up to 150% (three or more): while they hold
on, the quarry can't swing round, so each can bite deep. It counts in hunts and in fights to the death.
- Only pack-mates after the same animal and within 40 of their own reach of it count.
- Only on quarry heavier than the raptor. Lighter prey is pinned already ("raptor prey restraint").
- A lone raptor bites as before.

Test: 24 islands (seeds 701-724), 12.5 days, recolonisation off, the same islands before and after. "Lost" means one or none left.

| | Lost before | Lost now | Mean at the end before | now |
|---|---|---|---|---|
| Deinonychus | 7 | 4 | 13 | 19 |
| Utahraptor | 4 | 4 | 23 | 18 |
| Dryosaurus | 1 | 0 | 48 | 56 |
| T. rex | 3 | 0 | 12 | 18 |
| Pachycephalosaurus | 5 | 6 | 38 | 24 |
| Stegosaurus | 4 | 4 | 28 | 24 |
| Psittacosaurus | 1 | 2 | 95 | 93 |
| Species lost per island | 1.17 | 1.04 | | |

- All of these differences are within chance, the Deinonychus gain included. The raptors did not boom: their highest numbers were as before
  (Deinonychus 52 an island on average, 49 before; Utahraptor 36 both times).
- 44% of Deinonychus bites on heavier quarry had a pack-mate at it too, and 19% of Utahraptor bites (their bands are looser).
- **Tried and left out**, on the same 24 islands: blows of Ankylosaurus, Triceratops and Stegosaurus growing in step with their bodies
  (Deinonychus lost on 9, Utahraptor on 7), and shrunken raptor packs following each other's calls and joining up (7 and 5).
- Not tested: longer than 12.5 days, with recolonisation on, or by hand in a browser or on a phone.

### Buildings animals can use (23 Dec 2026; values estimated)
Every new island has abandoned settlements (`src/ruins.rs` lays them out from the seed: 2 towns, an airport town, 3 to 6 villages, outposts, lone shacks,
broken roads, about half the doors open). Buildings are solid. Animals walk round them, go in, shelter, sleep, hide and hunt in them
(`src/indoors.rs`). Nothing here looks at a species or at how many of it are left: it all follows from an animal's breadth, wits, needs and memory.
Islands saved before this load as they were, without buildings.

**Walls and doors.** An animal is 0.75 of its body circle across the shoulders. It fits through an opening if half the gap, less 2, is
at least that. A T. rex gets into a factory or a dry dock, not a house. Closed doors stay closed. Walls stop movement, sight and blows, and hold in
small game on the run.
- **Ways** are planned on a grid of 4-unit cells that knows how much clear ground is round each one: out by the best door of the
  building it is in, in by the best door of the one it is going to. An animal keeps to the way it chose for up to 40 s, unless its goal moves. If wedged
  for a second it backs off to where there is more room. Where no wall lies across the line it steers as it does in open country.
- **Hungry hunters keep to one thing** (28 Dec 2026; values estimated). T. rex, Carnotaurus, Baryonyx and Utahraptor
  used to waver in the open; most of this holds for every hunter:
  - *Rest:* one worn out (fatigue over 88) rests until it is down to 60 or its rest is over. One mark both ways had it get up
    and lie down again many times a second.
  - *Charge:* a charge once begun is carried through, whether or not the prey has noticed. It used to drop back to
    a creep at every other step. One that is running at prey that hasn't noticed it runs on within 1.3 times its charging distance. Within 15% past sneaking range it goes on sneaking, and it no longer turns back downwind.
  - *Search:* it goes to where it last saw its quarry, then from spot to spot round it (5 s at most for each, taking the one of three
    that needs least turning), instead of picking a new spot at every step.
  - *Neighbours:* other hunters can push one with somewhere to go back by at most 0.7 of its own way, so it bends round them
    instead of treading the same spot; one just wandering picks somewhere else within 2 s.
  - *Small prey:* snapping it up, it works the ground in a loop, always turning the same way, instead of turning at random.
  - *Backing off:* it keeps to the retreat it has picked for 1.5 s while that still leads away.
  - *Blood:* at the end of a cold trail (its last drop over 12 s old), it leaves blood alone for 25 s.
  - *Baryonyx:* it goes on fishing when what came near is no prey for it, and keeps to its shoal unless another is 30% nearer.
  - Measure it with `--indoor-test waver`.
- **No dithering at corners** (27 Dec 2026; values estimated). Every one of these is about not thinking again at every step:
  - A hunter that a wall has just come to hide is borne in mind for 3 s, where it was last seen. (Before, an animal at a corner saw it, turned away,
    lost sight of it, turned back, and so on several times a second.)
  - An animal that turns aside for a hunter in its way, near buildings, keeps to that for up to 6 s or until it is there.
  - One running from a hunter, or keeping its distance, holds to its way round a building for 1.5 s, unless that leads towards the hunter.
  - One bound for somewhere beyond a settlement leaves it only where no building stands between it and its goal. (Before, it could stop at the edge and
    stand there for good.)
  - Something close up against a wall is come at from its own side of the wall. One that can get no nearer, with nothing pressing it, stands still.
  - One still wedged after backing off, within 90 of where it is going, waits its turn for 4 s.
- An animal of any kind that gets nowhere for a while between boulders, at a wall or at an inlet steps aside in a free direction for 0.8 to 4 s. This
  also helps away from buildings.
- Food, prey, carcasses, nests and small game in a room it can't get into are left alone. What a hunter does when its
  quarry gets into such a room is below.
- **Paving**: x1.1 speed for every animal.
- **Town water**: ponds and basins laid out with a settlement can be drunk from. Water that the broadest animals can't reach, or that is inside a room, is not used.

**Windows and seeing past walls** (Jon, 24 Dec 2026; values estimated). A wall or a shut door hides what is behind it, however near. An open door doesn't.
- *Windows*: 16 to 28 wide, in about 7 outside walls in 10 (4 in 10 for shacks and barns, 1 in 4 for storerooms and warehouses), and in some walls
  indoors, mostly onto corridors. Long walls have several. Where they are follows from the building, so islands with buildings saved before this have them too.
  Nothing gets through a window: no animal, no bite.
- *Limited view*: through a window an animal sees 0.7 as far looking out, 0.4 looking in from outdoors, and 0.5 from room to room. Through two windows the
  shares multiply; through three it sees nothing. It has to be lined up with the window, more so the more it looks along the wall. An animal of
  radius under 14 that is asleep, resting, frozen or lying in wait is below the sill and can't be seen.
- *Temper*: an animal behind a wall, a shut door or a window is not an intruder in another's space. Before, only distance counted: an
  Ankylosaurus grew irate at neighbours on the far side of a wall and its blows landed through it.
- *Hunters behind a wall* are still heard and smelled (see Senses). One that would run, runs. One that would stand and fight has nothing to face, and goes about its business.
- `World::view_share(from, to)` gives the share between any two points, for a player as well.

**Young** hatch side by side, but never through the wall of the room their nest is in.

**Shelter.** A roof adds to a place's score as a bed (thick undergrowth is worth 1.4 to a small animal): +0.6, up to +0.8 more the fewer kinds
of hunter could follow it in, and +0.8 in rain. In rain, animals with a roof in reach go and wait under it. A small animal out in the
rain burns up to 12% more food.

**Rooms the hunter can't enter.** An animal in flight may think of a room its hunter is too broad for: chance 0.25 + 0.075 x Intelligence,
asked every 5 s at most, among rooms within 180 + 45 x Intelligence (never further than it can see), or one it has slept in within 700. It runs there only if
it would be at every point of the way before the hunter. Inside, it moves away from the door and waits 10 + 2 x Intelligence s after the hunter has
gone, or until hunger or thirst drives it out. Caught in a room the hunter can enter, it makes for a way out.

**Shut out** (Jon, 23 Dec 2026). A hunter within 300 of a quarry that is in a room too narrow for it does one of three things. (Deinosuchus just searches, as before.)
- *Too hungry* (hunger under 30): leaves it and looks for other prey.
- *Hides and waits*: chance 0.16 x (Intelligence - 3), at most 0.95. It creeps to undergrowth within 220 of the door and in view of it, or else to the
  wall beside the door, where it can't be seen from inside, and lies in wait for 8 + 6.5 x Intelligence s. **Lying in wait for the spy***, one of Intelligence 8 or more waits the longer the better fed it is: up to 5 times that at a hunger of 60 and over, about 5 minutes; at 30 no longer than before (`PATIENT`). It is as hard to notice as any
  hunter lying in wait. If the quarry comes out in sight, the hunt goes on.
- *Roars and circles*: otherwise. A roar every 4.5 to 8 s, and round the building (inside a big building: to and fro before the door) for
  12 + 1.5 x Aggression s, then it gives up. Other animals don't react to the roar itself.
- A pack does what the first of it does. It leaves early if its hunger falls below 27.
- *Stands over a broken door* (The Spy's Tale): a hunter whose door gives way, but which is too big to follow him in, paces before the doorway and roars for
  25 + 2 x Aggression s, however hungry it is (`VIGIL`). If he comes out in its sight, the hunt goes on.

**Favourite places.**
- *Beds*: each good sleep in the same place adds 0.6 to its pull, up to 6 of them, from up to 1,500 away. Being frightened awake halves it. A
  herd member goes to its own favourite only if the herd is near it.
- *Small game*: a hunter of small game remembers where it caught it (spots of 120, so two buildings are told apart). Each catch there, up to 8, is worth
  40 when it chooses where to hunt; an animal at home counts 25. It goes back from up to 2,000 away (700 with a pack). A place with nothing left in it loses half its hold.
- About 35% of the buildings that can be entered start with a den of small mammals, lizards or roaches.

**Checks** (`--indoor-test <name>`, lone animals on real islands, one kind at a time):

| Check | Result |
|---|---|
| `move`: in to the innermost room and out again, every kind, seeds 8, 12 and 21 | 1,747 of 1,750 in, all of those out |
| `herd`: 8 together, 60 s, six kinds | 525 of 528 in, all out |
| `chase`: caught by a building, against in the open (7 pairings, seeds 3 and 8) | 250 of 420, against 321 of 420 |
| `siege`: hunter 90 from a building with its quarry in a room it can't enter, 24 each, seeds 3 and 8 | Intelligence 2: roars, about once round in 20 s. Intelligence 9: nearly all hide, about 60 s. Hunger 20: nearly all leave at once |
| `night`: asleep indoors, put out near a town at dusk | dry 9 of 69, wet 55 of 68 |
| `rain`: indoors after a minute | dry 14 of 102, wet 85 of 102 |
| `den`: put 700 away, asleep in the same building that night | 17 of 48 after 4 good nights, 1 of 48 after none |
| `vermin`: hungry Velociraptor put 600 away, back at the den in 90 s (seeds 3, 8 and 12) | 28 of 60 after 5 catches, 3 of 60 after none |

- Prey caught by a building had mostly not thought of a room, or had the hunter too close already. Struthiomimus gains most.
- Deinonychus after Dryosaurus could not be tried: both fit the same doors.
- With windows and walls that hide (24 Dec 2026), seeds 3 and 8 again: `night`, `rain`, `herd` and `den` exactly as without; `siege` alike; `chase` by a
  building 265 -> 289 caught of 420, held out indoors 59 -> 46 (p about 0.08 for the catches, so it may be chance), in the open 336 -> 338.
- `temper`: an Ankylosaurus with a neighbour just inside the wall, 40 s, five neighbours, 240 tries, seeds 3 and 8. Before: irate 99 times, stood its ground
  against a hunter 15 times, 204 shoves through the wall. Now: none of any. Through a window (240 tries) it is never irate, and faces a hungry Carnotaurus 18 times of 48.
- `windows`: about 630 to 700 an island; 84% of rooms have one. Every one lets the right share through from either side, and the wall beside it nothing.
- 2 days on 8 islands (seeds 705-712): kills, deaths and speed unchanged, shoves 12% fewer, blind bolts in panic 16% more (paired t 1.9; may be chance).
  On the 4 islands before those the bolts had looked nearly twice as many. The 12.5-day balance has not been run with windows.
  With `ISLA_BUILDINGS=off` an island plays out exactly as before.
- Kinds active at night were not tried in `night`.
- Speed: a run of 0.3 days takes 1.3 to 1.6 times as long as before, the island's making included (one core).

**Balance** (seeds 701-724, 12.5 days, no newcomers, against the game before buildings; the hunters' waiting included):
- Species lost per island 1.04 -> 1.46 (within chance: p 0.34). Lost on: Deinonychus 4 -> 9 islands of 24 (p 0.26), T. rex 0 -> 2, Utahraptor 4 -> 6,
  Stegosaurus 4 -> 6, Pachycephalosaurus 6 -> 7, Psittacosaurus 2 -> 1, Protoceratops 2 -> 1, the rest unchanged.
- Average numbers: T. rex 21 -> 18 (p 0.005), Deinonychus 33 -> 27 (p 0.015), Struthiomimus 94 -> 77 (p 0.04). Many kinds were compared, so one of these could be luck.
  Deinonychus kills 11% less a head; T. rex lays 15% fewer clutches a head. The cause is not proved.
- Hunters shut out of a room, all islands: roared 1,236 times (quarry came out in sight 115), hid 756 (247), too hungry to stay 1,609. That is about 150 an
  island, too few to move the balance.
- An earlier run on the same islands, before animals were stopped from getting trapped in buildings, lost 1.38 an island.

### Twice the raptors at the start (Jon, 23 Dec 2026)
A new island starts with 48 Deinonychus (twelve packs of four, was 24) and 24 Utahraptor (eight bands of three, was 12). The balance has
not been tested with these numbers; every balance result above was measured with the old ones.

### The animals' life stories (Jon, 24 Dec 2026)
`src/stories.rs` keeps them and `src/stories_ui.rs` shows them. **They only watch**: nothing in them changes an animal, uses the island's
dice or is read by any animal's choices, so an island runs exactly the same with them as without. Forecasts keep none.

**A life** starts when an animal hatches, washes ashore or is there as the island wakes. It holds the animal's parents, its young and up to 40 moments
(when full, the least telling goes first): hatching, growing up, companions (closeness 18+, the first two), clutches and young, eggs and young lost, a mother,
mate or companion lost and to whom, hunts it outran or was bitten in and lived through, sitting a hunter out indoors, hunters driven off, rescues, first kills,
kills of prey 1.5+ times its weight, the 10th, 25th, 50th, 100th and 200th kill, fights with rivals, ground lost, broken legs, lost eyes and limbs, new fears,
near starvation or thirst (below 8, then fed above 50 or watered above 60), old age, and its death.
- A hunt counts from the hunter coming within 260 to 15 s after it last pressed. Unbitten, it is told only if the hunter came within 40 and
  chased for 3 s.
- The lives of the living are all kept. Of the dead, 300: always those named or bookmarked, the last 80 to die, and then the most remarkable.

**Life story page** (Z, or the button on the creature panel or stats card): who it is, what stands out, family and companions (tap one to read its life), and its
moments. When an animal being followed dies, its whole story opens, with up to six living relatives or companions to carry on with (its young first).

**Nudges:** a quiet notice when something that matters happens elsewhere; one tap goes there. Each event has a score for its kind and circumstances
(x1.6 for a named or bookmarked animal) and nudges from 52: the last of a kind, the last pair, the last group of a kind, a clutch when 6 or fewer are left, T. rex
killed or killing a rival, a rex losing its ground, a very narrow escape, prey that kills a big hunter. At most one in 90 s; none while skipping. On four test islands
about 2 to 13 events a day reached the mark. Turned off from the notice itself or the stories page.

**While you were watching** (C): at 06:00 up to four stories of the night (22:00 to 06:00), different animals and different kinds of story where possible. If the night
gave fewer than three, the day before fills in. The last seven dawns are kept. The dawn notice comes even with nudges off.

**Crossing paths:** while following an animal, a notice when one within 230 and in view shares a past with it (the hunter that caught it or killed its
mother, mate, companion or young; a rival; its rescuer; grown family it no longer lives with) or has a remarkable past of its own (score 60+). At most one in 40 s, the same
animal once in 15 minutes. Turned off with the nudges.

Each has its own sound from Jon's set: `story_nudge` (`story_danger` for deaths, kills and escapes, `story_birth` for new young of a scarce kind), `story_dawn`,
`story_crossing`, and `story_life_end` when a followed animal's story closes.

Saved after the buildings, where older versions ignore them. An island saved before there were stories starts them when it is loaded.

### Distress cries (Jon, 24 Dec 2026; values estimated)
Since 2 Jan 2027 ordinary calls of plant- and egg-eaters draw hunters too, less often: see "Wary of each other, and grudges".

`src/cries.rs`. An animal in trouble cries out, and whoever hears it makes what it will of it. Nobody knows more than it could hear.

**Who cries**
- **Wounded:** bitten or bleeding with its hunter within 260, and below 70% health (a youngster, at any wound). Also one left bleeding below 40% health.
- **Trapped:** its hunter close by and held down, lamed, bogged in deep water, or in the same building with it.
- **Lost:** under 72% grown, over 400 from its living mother, with no grown one of its kind within 300. It keeps quiet with a hunter in sight.
- Every 3.5-6 s under attack, every 14-24 s when lost or left bleeding. One hiding, or fighting back above 35% health, keeps quiet.

**How far it carries:** 250 + 45 x body radius (a hatchling about 430, Parasaurolophus 860, Brachiosaurus 1330), x0.7 + 0.06 x the listener's
Alertness; x0.4 for a sleeper, x1.6 for its own mother. A wall in between leaves half of it, a window three quarters.

**What it does to those that hear**
- **Plant- and egg-eaters grow nervous,** by degrees (0-1): the nearer the more, other kinds' cries x0.6, a lost youngster's x0.5, and nerve counts. Each herd
  passes on 60% of its most nervous member's fright. It wears off in up to 40 s. A nervous animal notices hunters up to 25% further off and panics up to
  30% faster; past 0.25 herd members take turns looking up and close in, past 0.5 a loner moves off and a sleeper may wake. Unlike an alarm, it doesn't
  send the herd running.
- **A mother** goes to her young: always when it is lost, with a chance of 0.25 + 0.06 x Aggression a cry when it is under attack. She is as brave as beside her
  nest, and if she would stand her ground she attacks the hunter that is after it. She may still judge the hunter too mighty and run.
- **A hungry hunter** (below 75) that isn't chasing, eating or asleep may go and look: chance (0.2 + 0.04 x Intelligence) x (1.4 - hunger / 75), more when near.
  It leaves a mightier hunter to its catch unless it is starving (below 20). A mightier newcomer takes the carcass by the usual rule for giving way.
  Raptors go as a pack. Deinosuchus goes only to cries from the water. A lost youngster draws only hunters that could take it.

`World::cry_out` gives a cry from anywhere, with no animal needed, so a later player could use one as bait.

**Test** (8 islands x 2 days, seeds 1-8, cries on against `ISLA_CRIES=off`): kills 5587 against 5728, births 9884 against 10249, no species clearly
up or down. On each island in two days about 850 cries from hunted or wounded animals and 3300 from lost young; about 80% of the mothers that set out reached
their young, 0-5 drove a hunter off; 9-23 lone hunters and 10-21 packs came to look, and 0-2 lone hunters took a kill from another (packs aren't
counted). Too short to show extinctions: that needs the 24-island run.

### Raptors pick giants with care, light animals dodge (Jon, 24 Dec 2026; values estimated)
About 60% of Deinonychus died fighting prey, and an island lost about 5 of them for every giant they brought down.
- **Choosier about giants.** Unless its hunger is 25 or less, a Deinonychus or Utahraptor leaves alone a sound, grown Ankylosaurus (one
  swing of the club can kill a Deinonychus) and a young giant with a sound, grown one of its kind awake within 250. One in trouble (hurt,
  lamed or bogged down) is still fair game, as is a quarry it has already bitten. Packs following scent no longer make for herds
  of Triceratops or Stegosaurus.
- **Dodging.** An animal of up to 500 kg can spring clear of a blow from something much heavier: chance = 6% x Agility x bulk. Bulk is 0
  up to 3 times its own weight and rises to 1 at 10 times. At Agility 5.5 that is 33% for a Deinonychus against an
  Ankylosaurus, 14% against a Pachycephalosaurus and nothing against a Protoceratops; a Dryosaurus dodges a T. rex 33% of the time.
  - It goes for hunters and hunted alike: bites, blows in defence and fights to the death (not mobbing).
  - No dodging asleep, resting, stumbling, badly lamed or more than 0.3 deep in water, nor by prey that hasn't noticed the hunter. Half
    the chance above 80 fatigue.
  - Only animals' blows can be dodged, never bullets. The Spy's Tale's spy has his own roll and doesn't dodge by chance.
  - The word "dodged" and two pale arcs show it. `ISLA_DODGE=off` turns dodging off; the soak report counts dodges by species.
- **Stats.**

| | top speed | health | hunger burn |
|---|---|---|---|
| Protoceratops | 50 -> 53 | 96 -> 112 | |
| Psittacosaurus | 60 -> 63 | | |
| Pachycephalosaurus | 58 -> 64 | 115 -> 150 | |
| Oviraptor | | 88 -> 112 | 0.39 -> 0.34 |
| Troodon | | 62 -> 68 | |
| Utahraptor | | 230 -> 250 | |
| Carnotaurus | | 290 -> 320 | |
| Stegosaurus | | 470 -> 510 | |

Test: 12.5 days, recolonisation off. "Before" is the game up to PR 44 on islands 701-748. "After" is a second mix on 701-724 and, with the last
boosts to the four weakest (Oviraptor, Stegosaurus, Protoceratops, Pachycephalosaurus), these final values on 725-748.

| | Survived before (of 48) | after (of 48) | Final values only (of 24; before) | Late mean before | after |
|---|---|---|---|---|---|
| Deinonychus | 34 | 43 | 21 (18) | 17 | 27 |
| Pachycephalosaurus | 37 | 42 | 22 (19) | 29 | 39 |
| Protoceratops | 48 | 43 | 22 (24) | 68 | 61 |
| Oviraptor | 40 | 40 | 21 (20) | 42 | 57 |
| Troodon | 43 | 42 | 19 (19) | 33 | 35 |
| Stegosaurus | 43 | 44 | 24 (22) | 22 | 29 |
| Utahraptor | 44 | 44 | 21 (21) | 24 | 29 |
| Carnotaurus | 44 | 46 | 22 (23) | 27 | 24 |
| T. rex | 46 | 44 | 20 (22) | 16 | 14 |
| Dryosaurus | 47 | 46 | 23 (24) | 77 | 63 |
| Species lost per island | 1.19 | 1.04 | 1.17 (1.25) | | |

- The Deinonychus gain is unlikely to be chance (survival p 0.04, late mean 4 standard errors). Species lost per island is within chance.
- The price: fewer Dryosaurus, and probably Protoceratops lost more often (p 0.06). Watch both, and T. rex.
- Alone, on 701-724 (Deinonychus survived 16 before): choosing giants with care 22; a raptors-only dodge 19, with Protoceratops down from 24 to
  19 and Pachycephalosaurus from 18 to 14.
- A first mix with a stronger dodge (from twice the weight) and smaller boosts: Deinonychus 24, but Protoceratops 18 and 1.62 species lost per
  island (1.12 before).
- Not tested: longer than 12.5 days, with recolonisation on, or by hand in a browser or on a phone.

### Jon's own sounds (24 Dec 2026; volumes estimated)
All sound is now Jon's generated recordings (`assets/sounds`, 488 clips built in). They replace the 16 re-pitched recordings and the
footfalls, eating and ambience the program used to make, so the older sound notes above describe what came before. None of it
affects the animals.
- **Voices**: each of the 19 species has its own call (3 takes), alarm, threat, cry when hurt, death cry, courtship call and hatchling
  call. Deinonychus, Utahraptor and Velociraptor also call the pack in; six hunters roar at a building they can't get into. Each
  voice (distress cries and lost young included since the cries were added) waits for itself to finish (0.6 s for alarms and hurts, 1-3 s by size for the rest); at most 3 voices and 3 blows a frame, deaths first.
- **Every few seconds** (1.8-4.3) an animal in view speaks: hatchling calls under 60% grown, threats from meat-eaters, calls from the
  rest. Hunters that are sneaking, stalking, lying in wait or following blood keep quiet.
- **Blows** by weapon: tail club, tail spikes, horns, domed head, stomp, claws, small and large bites, a lunge from the water for Deinosuchus.
  Also shoving, falls by size, eggs hatching, drinking, and an egg cracking in a raided nest.
- **Footfalls**: four body classes, walking, running (above 62% of top speed), in water, on paving or floors, and on a pier's planks. Loudness
  0.25 / 0.32 / 0.42 / 0.6 by class.
- **Ambience**: fourteen 19-20 s loops. New ones: hard wind on peaks, a hush in the middle of the night, the inside of a small or a large
  building (view zoomed in past 0.6 with its middle in a room; outdoor sound drops to 35%), and rain on its roof.
- **Island and controls**: newcomers arriving, a species lost (no animals and no nests left), selecting, pausing, resuming, saving, and skipping to day or night.
- `tools/prepare_sounds.py` trims the recordings, evens out their volume, joins up the loops and cuts the deep bass from small animals'
  footfalls. `build.rs` builds in every MP3 directly in `assets/sounds`; the ones without a use yet wait in
  `assets/sounds/unused`. The radio voices, the Protoceratops, the T. rex's charging roar and what used to be stand-ins (25 Dec 2026)
  come from ElevenLabs by `tools/elevenlabs_sounds.py`, which keeps every prompt.
- **New rifle, Velociraptor and feeding sounds (27 Dec 2026, Jon's picks).** The rifle is a sharp supersonic crack over a heavy thump, louder and with
  more bass than before (put together by `tools/mix_rifle.py`). The Velociraptor screeches and snarls instead of gobbling like a turkey, and its
  courtship call is a high thin mewl. Meat is wet flesh tearing, and fish is new. As a rip lasts longer than a bite, an animal at a kill is heard every
  1.1 s (small) or 1.7 s (large)*, was 0.7 s, and one eating fish every 1 s*, was 0.9 s.
  Small plant-eaters rustle and pluck leaves or shake a shrub (six takes, at random) every 1 s*, was 0.6 s; large ones break big branches every 1.6 s*, was 0.9 s. Only sound: nothing about the animals or the rifle's effect changed.

### Judging distance by ear (24 Dec 2026; values estimated)
Every sound in the world has a place, and all follow the same rules (`src/spatial.rs`), so an animal's distance and side can be told by ear.
It is only what the player hears: the animals' own hearing is untouched.
- **The ears** hang above the middle of the view, 220 / zoom up (160 at least, 800 at most): zooming out moves everything further off. In The Spy's
  Tale they are the spy's. They always face the top of the screen, wherever he looks.
- **Loudness** falls 9 dB with every doubling of the distance, from 1 at 300 (1.15 at most, close by), and fades out over the last quarter of a sound's reach. Distances are
  on the island, not the screen, so a phone and a large screen sound alike.
- **Left and right**: up to 95% to one ear (about 25 dB between them, 11 at the corners), and up to 0.6 ms later in the other. Only the way across the
  ground counts, so near animals are as clearly to one side as far ones (closer than 40 to the spy it blurs).
- **Up and down the screen** by tone: from the top thin and bright (high pitches 14 dB up against low ones), from the bottom dark and heavy (16 dB down),
  from the sides as recorded. High and low part at each recording's own middle pitch (half its power above, half below), so a growl and a chirp
  change alike; loudness is evened out, so tone doesn't pass for distance.
- **Muffling**: high pitches go first, 18 kHz up to 300, 6.8 kHz at 600, 2.6 kHz at 1200, 500 Hz at the least.
- **Echo** (0.9 s) fades half as fast as the sound, so near sounds are dry and far ones mostly echo. It comes from the sound's own side (in the browser it used to come from both alike,
  which hid the side of far sounds).
- **Walls**, in views closer than zoom 0.6: a wall in between leaves 55% of the loudness and little above 1.1 kHz.
- **Reach**: voices 1600 + 2400 x loudness (about 2560-4000), giants 5000; footfalls 900 / 1200 / 2000 / 3200 by body class; eating 900; blows 1500 or 2600.
  Animals out of view are now heard. The nearest of a kind is heard first, a near voice (twice as loud) no longer waits for a far one of its species, and
  voices below 0.1 start at most every 0.6 s.
- The first version (6 dB a doubling, 4.5 kHz at 1200) didn't have enough contrast between near and far for Jon; these are the stronger values.
- Volume and side follow the view while a sound plays (in the browser tone does too; on the desktop it stays as it was at the start).
- Surf and running water come from the side of the view they are on. Controls, news and the other ambience have no place.
- **Surf on foot** (26 Dec 2026): in The Spy's Tale it carries 1500 inland (`SURF_REACH` in `src/audio.rs`; it used to stop where the shore left the view),
  so the coast can be found by ear: 0.7 x (1 - distance / 1500)^1.5, from the side the nearest sea is on, duller with distance like other
  sounds. It is heard on about a third of the land (was 15%). Animals take no notice.
- **Wading in the sea** splashes under the spy's feet as rivers and lakes do (it used to sound like grass).
- **The spy's footsteps** (26 Dec 2026): sand, water, stone, leaves, concrete (indoors) and paving (outdoors, new: it shared concrete's) are cut from
  recorded walks (`tools/cut_steps.py`), 4 to 6 takes each. Grass, mud and planks are as before.
- **The end screen's themes**, all Jon's picks: two for a victory, 3 minutes each (27 Dec 2026), and one for a defeat, 32 s. The first victory has either of the two
  at random, and it goes round and round until the screen is left. The next victory has the other, also after the game was closed in between
  (which played last is kept beside the save: `isla_victory_theme.txt`, in the browser `victory-theme`). The defeat plays once.
- **The menu's theme** (Jon, 27 Dec 2026), 3 minutes, plays once each time the menu is come to without a loading screen before it (that one's music goes on instead: below) and isn't repeated. It goes on under the last run's end screen, opened from there.
- **The loading screen's music** (Jon, 2 Jan 2027): 1:03 to 2:25 of a track of his, then it fades out in 3 s* and begins again, for as long as it takes to raise the island
  (`music_loading.mp3`, 85 s, the fade is in the file). It begins as the island starts to rise, at the start and for every new island, and goes on without
  a break, round and round, in the menu (Jon, later that day: instead of the menu's theme). It fades out in 1.5 s* when a mode is picked, or once the island is there if the menu doesn't follow.
  Whatever else was playing falls silent for it; with the sound off (X) it stays silent too. The browser's page begins it (`Ears.raise` in `web/index.html`), decoded before Start can
  be pressed, as the game is busy while it makes an island; on the desktop it goes with the line of text (`Raising` in `src/audio.rs`).
- The themes play at 0.8 with the island at 35% under them, and fade out in 1.5 s when their screen is left. In the browser they are fetched from `web/music` and decoded only when
  they play. Two earlier victory themes wait in `assets/sounds/unused` for a use: `music_extracted.mp3` and `music_triumph_voices.mp3` (its voices nearly alone from 0:40 to 0:50).
- `--spatial-demo out.wav` writes a T. rex calling from 0 to 4000 away, left, middle, right, and behind a wall, and prints the levels;
  `--spatial-demo out.wav round` a T. rex and a Deinonychus from eight ways round the spy, clockwise from the top.

### Pier and harbour (24 Dec 2026; values estimated)
The port town of every new island has a pier and a harbour (`Maker::harbour` in `src/ruins.rs`). Islands saved before this load without them.
- **Pier**: 84-100 wide, about 740 long with its head, which reaches 190-260 to one side. It stands where the shore is near the town, has dry ground
  behind it and open sea for 220 beyond the head (room for a boat). `Terrain::decks` makes it ground to walk on; `is_land` counts it. It is level,
  gives no paving boost, and nothing grows on it.
- **Ways**: broad animals keep to the middle. An animal on the pier bound for the land, or the other way, has its way planned round the water, as it has round walls.
- **Harbour front**: paving along the shore, and where a way can be found a road to the nearest street (broken like the others). Behind it, facing the sea: harbour office, fish market,
  boat shed, up to three net stores, a warehouse, each only where it fits. Boats, nets, pots, the derrick and gaps in the planks are decoration.
- **Sound**: harbour and pier ambience near them, a buoy bell about every 22 s at the pier, wooden footfalls on the deck (small and large).

**Two faults put right**, both in the game since there were buildings:
- An animal on its way to water keeps to the place it chose unless another is over 25% nearer. Between two at much the same distance, by
  different doors, it could turn to and fro until it died of thirst (seen in a dry dock).
- An animal with no way to get any nearer to its goal no longer stands still: it goes on as in open country, or backs out of a gap too narrow for it. Fish and carcasses
  by the water that it can't get to are left alone by Baryonyx and Deinosuchus.

**Checks**
- `--ruins-stats 60`: a pier on all 60 islands, walkable to the end, with sea for a boat. Harbour office on all 60, fish market on 51, boat shed on 40.
- `--indoor-test pier`, seeds 3, 5, 8 and 11: all 19 kinds walk from the land to the end and back, 6 of 6 each. Left at the end thirsty, all came ashore; of those left
  hungry, some small ones rested or slept there first.
- 3 days on seeds 701-704, no newcomers, against the game before: deaths by thirst 67 -> 41, by starvation 132 -> 127, ways planned 27% fewer. Too short
  and too few islands to say anything about balance.

### The Spy's Tale: the first player mode (Jon, 24 Dec 2026; numbers marked * are Jon's, the rest estimated)
The game opens on a choice: **The Living Island** (the island as before, untouched: with the same seed a test run gives the same figures) or
**The Spy's Tale**, on foot, on a computer only. The rules are in `src/spy.rs`, the screens in `src/spy_ui.rs`, the opening dialogue (Jon's own words, never
to be reworded) in `assets/spys_tale_dialogue.json`. What he carries, makes and eats is in `src/spy_kit.rs` (every number is a constant at the top), doors in
`src/spy_doors.rs`. A run is five data shards* and a way out. Nothing in it says who or what "no one is
home" means: that is left open on purpose.
- **The spy** stands in the simulation as an animal the size of a man, so hunters see, stalk, chase and lose him by the rules they use on their prey.
  He isn't counted, leaves no carcass and enters no history. 100 health*. Death ends the run*, and the same island, as he left it, goes on in The Living Island*
  when he chooses so on the death screen. That doesn't touch an island saved earlier; only F6 does.
- **Saving**: one run is kept, written down on landing, every 20 s, on leaving (P, Save and leave) and as the window or tab closes or is hidden. Carry on, on the start screen, takes it up; it is gone when he dies
  or gives up, and starting another mission asks first. In the browser the run can also be saved to a file (P) and loaded from the start screen* (a stopgap until there is an app; a file can bring back
  a run lost to death). A run doesn't survive a change to what is saved: bump `SPY_MAGIC` in `src/spy_ui.rs` when `Spy` or `Kit` changes. The game then says so and leaves the old run alone until a new one starts.
- **A pack's call** to hunt him reaches its members within 1000 of him (`PACK_CALL`). One further off goes on as if it were alone, and doesn't count as hunting him.
  (Until 26 Dec 2026 it searched for him from anywhere on the island, which also made "Hunted" on the end screen too long.) Packs hunting animals are unchanged.
- **Moving** (WASD*): walk 45, with speed / how far seen / how far heard at sprint 175 / 120 / 200%, crouch 50 / 60 / 40%, prone 20 / 30 / 15%. A sprint lasts 10 s; getting up
  takes 1 s. **Keeping still*** (Jon, 27 Dec 2026): once he hasn't moved for 1.5 s, dinosaurs see him from less far, 15% standing, 25% crouched and 40% lying down (`KEPT_STILL`, `SETTLES`; it comes on over that time). A step, a shot, a stroke of the machete, another
  tool in hand, another stance or work with his hands ends it at once. It does nothing against an animal already after him, nor for his smell or noise; closer than about 2 m they find him anyway. Hunter killers keep their own rule, 20% when crouched or lying. Hungry hunters may come to see about footsteps within about 190 at a walk.
- **Sight**: 214 degrees* wide and 620 long by day, narrowing to 71 degrees and 250 in the depth of night, 170 in a room*, stopped by walls, rocks and hills, with soft edges; the rest is only very
  slightly darker by day* (`UNSEEN_DAY`). An animal he has seen stays in the picture, lit, for 5 s after it leaves his sight* (`RECALLS`). Other animals outside it aren't drawn,
  but are heard, from where he stands. Something moving within about 170 out of sight shows as ripples on that side; a stalker much fainter and from a third of the distance*.
- **Slopes**: uphill his speed is divided by 1 + 0.7 x the grade (`CLIMBS`; animals 1 + 3 x). The ground is shaded by its slope and carries faint contour lines*, 24 of height apart, where it is steep*; climbing,
  he leans forward with shorter steps.
- **His pictures**: `tools/walk_frames.py` builds 16 frames of walking, running and crouch-walking, each for three facings, out of Jon's own stills (`assets/sprites/spy_walk.png`). They run with the ground he covers. The body is a second picture on the legs: with the rifle, the revolver (it kicks), the scanner
  or the machete (6 frames of a swing), the last three from Jon's action sheet* by `tools/arm_frames.py` (`assets/sprites/spy_arms.png`), which also puts together the views the sheet lacks. The bow is from Jon's bow sheet* by `tools/bow_frames.py` (`assets/sprites/spy_bow.png`, with the toolbar's bow and the River Reeds): lowered, crouched shot, standing aim, strafing shot when he aims on the move, and full draw at READY and as the arrow goes. Seen from behind, the bow's tips are put in from the crouched pose. The binoculars still show the rifle. Pictures: `ISLA_SPY=bow` with `ISLA_FACE=0-3`, `ISLA_SPY=reeds`, `both`, `prone-revolver`, `prone-bow` (`ISLA_AIMS=1` drawn), `prone-scanner`, `prone-both`.
  Lying down he has in hand what he uses* (Jon, 28 Dec 2026): the revolver (it kicks), the bow at rest or drawn, the scanner, or revolver and scanner, put together by `tools/prone_frames.py` (`assets/sprites/spy_prone.png`) from Jon's drawings; with the rifle it is Jon's own still. The same tool gives him, on his feet and facing sideways with revolver and scanner, one arm for each.
- **His landing and his death, in pictures*** (Jon, 30 Dec 2026), cut from Jon's sheet by `tools/fall_frames.py` (`assets/sprites/spy_fall.png`). A run begins with him coming down by parachute for 3 s* (`FALLS`): hanging, steering, touching down, with the canopy's
  snap, the wind and the thud. He takes no orders until he is down. Then he gets out of the harness (0.9 s, cut short by any move), and the parachute stays where he left it until the game is closed. It is only drawn: to the island he is on the ground from the start, as before. Dead, he lies in one of three ways* at random (face down, on his side, face up),
  either way round, and is seen so for 1.2 s before the screen darkens (`LIES`; it used to darken at once). The commandos have ways of their own. The sheet's fourth, tangled in the parachute, isn't used*. Pictures: `ISLA_SPY=fall` with `ISLA_SECS`, `ISLA_SPY=dead` with `ISLA_FRAME=12`.
- **The commandos' pictures*** (31 Dec 2026), all from Jon's sheet of them by `tools/commando_frames.py` (`assets/sprites/commando*.png`), in the testing room and the battle room: walking, running and crouch-walking in 16 frames each for three facings, with the rifle, the revolver (it kicks) or the machete (6 frames of a swing); lying and crawling
  with rifle or revolver, reloading, swimming, climbing, asleep in the bag. Dead, each lies in one of 15 ways (face down, crumpled on his side, face up), either way round. The sheet has no revolver or machete: the arm that draws the bow there holds them, and they are Jon's own drawings of the spy's. A commando has no bow* (Jon: "he will not be firing a bow"): he used
  to take one out in the testing room when he had no rounds left, and now has only the machete. The parachute on the sheet is that of new patrols (`tools/cut_chute.py`, `assets/sprites/commando_chute.png`). Pictures: `ISLA_BATTLE=60 ISLA_MEN=24 ISLA_POSES=1 ISLA_ZOOM=2.6`.
- **The Poacher*** (31 Dec 2026; Jon: "he should also have the same range of movement and animations as the spy ... he should start with the bow", "do his kata to be fearsome and flashy"). The first part of his tale is under "The Poacher's Tale"; he is also the player's stand-in in the battle room, and in the testing room one can choose to be him.
  Pictures from Jon's sheet and painting by `tools/poacher_moves.py` (walking, running, crouched, lying, crawling) and `tools/poacher_frames.py` (`assets/sprites/poacher*.png`): all the spy has (walking, running and crouching in 16 frames for three facings; rifle, revolver, scanner, bow; lying, reloading, swimming, climbing), asleep under hides with the machete beside him, and 6 ways to lie dead. The rifle and revolver are the spy's own drawings (Jon). He has the spy's speed and pack for now, but no smoke (his plan).
  - *Machete* (`src/poacher.rs`, `src/poacher_ui.rs`; testing room only): V strikes down, up, then a heavy blow, if each follows within 1 s*: 35, 35 and 60 (the plan's figures), 0.34 s* after a stroke and 0.75 s* after the blow. The blow hits all in front of him and throws back what is no bigger than a Utahraptor by up to 16 units*. Only for show, the blow lights up more than the others (31 Dec 2026): a shock wave, cracks and dust before him, a flash on whoever it strikes, streaks behind whoever is thrown, and the view shakes for a quarter of a second*. Three strokes kill an average Deinonychus.
  - *The kata*: V held 0.35 s. 1.25 s*, 95 units forward*, 15% of his breath (the plan), four strokes*: across in front (35), twice all round (35 each), and a leap that comes down for 60 all round and throws back. A dodge breaks it off. He can be hurt in it. Every stroke breaks off bites as the spy's does.
- **Blows** at him take 0.6 s to land, shown by a red arc (0.42 until 26 Dec 2026: none of the 11 blows that hit Jon in his recordings was dodged. A dodge pressed 0.45 s after a T. rex began its blow now gets him clear
  36 times in 36, before 0 in 36; pressed at once, a Deinonychus can still catch him as he comes out of the roll, 7 in 36). Space rolls him clear (0.38 s, at most every 1.4 s, 1.5 s of sprint). Clear of its reach he is
  unhurt; caught in the roll, a bite that would have killed costs 35 and bleeds*, a lesser one nothing. Every wound bleeds 0.5 a second for up to 60 s until bandaged (3 s; gives
  back 25). He starts with 2 bandages* (`LANDS_BANDAGED`; 3 until 27 Dec 2026) and carries 5.
- **Shots miss a man who is low** (Jon, 31 Dec 2026; `MISSES` in `src/spy.rs`): a shot that would have hit him misses 15% of the time if he crouches and 30% if he lies down. That goes for the hunters' rifle and green pulses (the strike and the burst each), bullets and arrows, and for the Spy, the commandos and the Poacher alike. Teeth, blades, grenades and the thunderblast don't miss for it.
- **Guns**: revolver 5 shots, 120 damage, range 260, 35 rounds at most*; rifle 30, 45 damage, range 620, 60 at most*. He lands with 10 and 30. Steadier crouched and prone,
  worse on the move. Nothing dodges a bullet*. 80% of hits bleed. A shot that leaves a hunter below 45% of its health turns it, unless its Aggression is 8 or more*;
  otherwise it comes for him. Great plant-eaters may come for him too, the rest run.
- **Ankylosaurus armour***: it turns one bullet in five (`ANKY_BLOCKS`), aimed shots too: no harm, but it knows it was shot at. The rest do 20% less (`ANKY_BULLETS`; until 25 Dec every bullet did 40% less).
  Arrows and the machete still do 40% less. Fights between animals are not affected.
- **Critical hits**: 5% of hits* (`CRIT`), 3 times the damage* and always an injury*: 75% minor with bleeding, 15% serious, 6% a broken leg, 4% a lost eye*.
- **Second ways of firing** (right mouse button, held*). *Rifle*: he takes aim; the world goes quiet, his cone narrows to about a third and the sights close up. After 2 s the
  shot goes off when the button is let go (or on a left click), and is critical if it hits*. Each needs a fresh 2 s; sprinting, rolling or being hurt spoils it*.
  A gold ring round the sights fills over the 2 s, then turns green with a sound and the words AIMED SHOT* (READY until 26 Dec 2026). While it fills, "Aiming..." stands faintly under the sights, for the bow too, and "AHHH, DIE!!" while the revolver winds up and until it is empty (Jon's words, 28 Dec 2026). Changing weapon cancels it without a shot*, as do bandaging and opening the map, the
  things to make or the pause menu; the right button then has to be pressed again, for the new weapon too. Aiming, he moves no
  faster than a crouch. *Revolver*: after 0.8 s of winding up with the right button held* (a gold ring fills; the left button fires one shot meanwhile), shaking harder and harder*, he empties it at 0.11 s a shot*: about 9 in 20 go where he points and the rest 15 to 46 degrees to either side (`FAN_TRUE`, `FAN_WIDE`; 2 in 5* and 17 to 52 degrees until 27 Dec 2026, when Jon asked for very slightly less spread*), 30% of hits are critical*. After a burst of
  3 shots or more, every animal within 260 with no wall in between, giants included, stands dazed for 0.8 s*.
- **The noise** of a shot scares plant- and egg-eaters up to Parasaurolophus and hunters up to Velociraptor (950 for the revolver, 1150 for the rifle), draws bigger hunters
  from 2300 / 2800, and may enrage a big plant-eater within 420 that can see him*. Walls muffle it.
- **Other touchy animals** warn him too since 2 Jan 2027: see "Wary of each other, and grudges".
- **Triceratops and Stegosaurus** (that they are more standoffish and go hostile if he comes too close is Jon's*, 1 Jan 2027; the numbers are not; `warns_him_off` in `src/spy.rs`): a grown one doesn't draw off from him. Within 150 (5 m)
  of its skin it turns to him, stands and threatens every 4 s, and the screen says that it warns him off. Its patience lasts 9 - 0.7 x Aggression s (at least 2; up to twice that once its herd knows him), goes 4 times as fast within 60 (2 m), and comes back at half the pace
  when he has gone. Then it charges: for 3 s at 1.6 times its top speed (67 and 54; he walks at 45 and sprints at 79), and it lets him be once he is 380 away. Within 250 of a young one of its kind the distances are 1.35 times as far. Keeping still and low shortens them. Asleep, or with a wall between, it does nothing.
- **In a fury at him** (shot, or crowded), any animal keeps after him 1.6 times as long and as far as it does after another animal, as long as it has him in sight* (`FURY`, 1 Jan 2027).
- **Herds** of small plant-eaters keep about 130 away and get used to him in under a minute of peace (a third of the distance); a shot undoes it. Predators never get used to him*.
- **Rounds and bandages** lie on the floor of rooms, anywhere in them* (1 room in 6 has rounds, 1 in 20 a bandage; 1 in 12 until 26 Dec 2026, but in Jon's long recordings he had all 5 for 36 to 100% of the time), and rounds also lie in and around
  settlements* (5 round a town, 1-2 in a village, 1 in 3 outposts and lone shacks). A find is 1 revolver round or 2 rifle rounds: `FOUND_ROUNDS`.
- **Tools**: 1 revolver*, 2 bow*, 3 rifle*, 4 scanner, 5 binoculars, 6 bandage, 7 food, 8 water; places on the toolbar are swapped by clicking two of them in the pause menu, and kept*. The middle
  mouse button (or V) swings the machete*. E uses, holding E makes a door stronger, F takes apart, Space dodges and lets off smoke if it is ready*, Tab makes things, L headlamp (held: winds it), B sleeping bag, T stars.
- **Revolver and scanner together*** (`Tool::Both`, `Tool::press`): with one in hand, the other's button adds it; pressing either one's button again puts that one away*. The left button fires and Q scans
  or radios (Q also works with the scanner alone, as does the left button). Any other tool puts both away. The pose is put together from Jon's action sheet.
- **The scanner** pings faster and louder the nearer the shard, within half the island and only in his hand; further off it shows a wavering arc*. Each room must be scanned (1.5 s) before
  the shard shows*. He lands about 4500 to 12000 from the first.
- **Five shards** come one after another*: taking one brings up the next, in a building he has had none from, 3000 to 11000 away where there is one. It is mostly onward*: places back the way he came, or near a settlement he has been in, seldom get the next one, though they can (about 1 in 10 lies closer to an earlier one than to the last). The buildings get harder*: 2 rooms, 3, 3 to 5, 5 to 8, then 6
  or more (`HOUSES`; clinics, schools, the factory, the hotel); shacks, barns and net stores never hold one. Rooms scanned and the stars' bearings count for one shard only. Those he carries are silent* (until 26 Dec 2026 they chirped every 9 s and
  hunters heard them). Five marks beside the clock count them. Each has a recording* whose words show for 10 s: **placeholders** until Jon writes them
  (`assets/shard_recordings.json`; `shard_recording_1` to `_5` play by themselves once they are in `assets/sounds`). Radioing before he has all five gets "Not yet".
- **Getting out**: with all five*, the scanner radios for a lift, once he has said yes to "Are you sure you want to extract? Make sure you know where you are."* (nothing moves while he is asked): it is, by an even chance* a boat to the port town's pier or a helicopter to a flare on one of the island's heights*, named by its map
  square. It comes 6 hours (7.5 minutes) after the call, but not before he has been on the island two full days* (an hour), wakes him if he is asleep, and stays 3 hours*; missed, another can be called
  for 12 hours later. The scanner counts down to it coming, then going*. The map (M) has a grid and never shows where he is*; clicks mark places. The island doesn't
  wait while the map is open.
- **The voices on the radio***: two pilots, a man and a woman, annoyed and tense; either may answer, picked at random for every line.
- **The T. rex's roar***: a grown T. rex that charges at him gives a roar of its own, heard up to 3000 away. Not while it creeps up on him, but at once as it charges and then
  every 6.5 s* for as long as it does (`ROARS_AGAIN`; that it roars more is Jon's, 27 Dec 2026, the number is not; before, once a hunt). Only a sound: no animal hears it.
- **Panic from gunfire** (not yet confirmed by Jon): a hit adds twice the share of health lost (in %), times the animal's nerve, plus 10; a miss passing within 45 adds 10. A hunter breaks off at 70. The 45%
  rule stays. About 2 to 3 revolver hits or 3 to 4 rifle hits turn a T. rex. Fights between dinosaurs don't use it.
- **Bow** (6 sticks and 2 River Reeds*, an arrow 1 stick and 1 flint*): silent, range 300, 30 damage, 1.1 s a shot, but under a third of that on anything bigger than a small dinosaur*. An arrow that lands
  draws attention where it falls*; 60% can be picked up again. **Machete***: 40 damage at arm's length, every 0.7 s; also cuts raw meat from a carcass (3 s). A stroke that lands while the animal winds up to bite or strike him breaks that off* (Jon, 30 Dec 2026; `jolts`), and it can't bite again for 0.92 s, its usual gap (that is not Jon's); nothing bigger than a grown Utahraptor* (radius 13), nor a hunter killer, takes any notice. INTERRUPTED shows over it. Only the one animal he strikes is stopped, so a pack still gets its bites in. It is the one weapon he can use swimming*, every 1 s.
  *The bow drawn*: held on the right button it works as the rifle does*: 2 s, AIMED SHOT, and the arrow let go is critical if it hits. A critical arrow (also 5% of plain ones) does twice the damage* and an injury.
- **Flints can't be thrown any more** (Jon, 27 Dec 2026; until then G threw one to draw hunters away). They are for fires and arrows. An arrow that lands is still heard, less far than a flint was.
- **Smoke** goes off with a dodge, where he stood*, and is ready again 4 hours later* (`SMOKE_AGAIN`; 9 until 30 Dec 2026, when Jon wanted the Spy and the coming Poacher to play more differently); until then he dodges as usual without it*. It is a cloud 80 across each way for 14 s that nothing sees
  through, giants included, stunning all in it for 2 s*. It can't be thrown or carried any more, and he can't dodge swimming, lying down or up a tree. It doesn't hide his smell: a hunter downwind still follows him*.
- **Wading in the sea** (Jon: "allow wading in beach water a little bit"): he can walk out from a beach until the bottom lies 0.012 of elevation under the surface*, at most 120 from land*: often 70 to 190 off a
  gentle beach, a step or two off a steep shore. Deeper sea stays closed. The water counts as up to 0.4 deep*, so he slows by up to 30%*, can shoot, dodge and crouch, but not sleep; it can't be drunk and doesn't wash
  off his smell. An animal hunting him or furious with him comes in after him*, slowed the same way (big ones less), and turns ashore when it gives up. Without him on the island nothing goes into the sea, as before.
- **Smell**: raw meat, blood and cooking leave a trail hunters follow for 150 s. Blood and cooking carry 210 across the wind, raw meat 147, seven tenths further downwind and as much less upwind (`REEK_REACH`; halved on 30 Dec 2026*, Jon). Swimming for 10 s washes it off*.
- **Making things**: sticks, flints and River Reeds* lie about where they would be. He picks them up as he passes within 34, with no key*, if he has room; the same goes for his arrows, rounds, bandages and batteries (until 26 Dec 2026: E). Sticks come back*: they go on falling under trees while old ones rot, out of his sight, so a wood picked clean has about half back in 12 hours and most in a day (2,600 on the island at most, `TWIGS_LAST`; flints and River Reeds don't). He carries 12 sticks, 8 flints, 10 arrows, 9 River Reeds. About one ruin in eight has a flint or two in the rubble beside it*. Flint nodules are Jon's drawings (31 Dec 2026): any of 21, small, large, in clusters or broken open, by where it lies; each is still one flint, however it looks. River Reeds (river herbs until 26 Dec 2026*) are Jon's drawing, with a glow and sparks round those he can see, over the dark of night too*, so that they catch the eye. Tab lists fire (3 sticks, 3 flints*), bow, arrow and
  bandage (3 River Reeds). A **fire** burns 6 hours, a stick adds 2, rain puts one in the open out, F puts it out and leaves the flints. It keeps small animals off within 190 and draws hunters bigger than Deinonychus
  from 350 by day and 900 at night*. It is lit in the room he is in and at least 16 from any wall, and F is offered beside a door or window too; a fire he faces more squarely than the door or window comes first, and in smoke F is always for the fire. Cooking and boiling happen only beside a burning fire*: E, 10 s.
- **Well rested***: 3 hours* at rest (asleep or standing still) within 120 of a burning fire make him well rested: 10% faster on foot, and 25% more stamina that comes back 25% sooner (that it helps both is Jon's*, the amounts are not). It lasts 3 hours* from when he leaves the building (or, outdoors, the fire). Moving about by the fire pauses the count; away from it the count runs back down.
- **Food, water, sleep**: he lands with 2 meals (`LANDS_WITH`; 3 until 26 Dec 2026, and in Jon's recordings he was never down to his last) and a full flask. Always on the move he needs two meals and four drinks a day (doubled at Jon's word*, `LASTS`). Standing still all three run down at 0.6 of the pace, crouched or crawling at 0.8* (that it eases is Jon's, the shares are not). A quarter left, he says so.
  An empty gauge tells at once*: food or water, he is up to 12% slower each, sprints less, his aim shakes, no sleep heals him, and it costs 3 (food) or 5 (water) health an hour, 9 an hour in the end. Water from a river may make him ill
  (1 in 2) unless boiled*. He needs 7 hours' sleep a day*, and that long fills an empty gauge*. With none left he is slower, sprints less, sees less far, shakes, and his eyes fall shut for 1 to 3 s every 45 s (not with a hunter in sight). Asleep in the bag, time runs at 12x until something comes near* or he is rested.
- **Noises in the night** (Jon's*, 27 Dec 2026; `src/spy_stir.rs`; the numbers are not his): asleep in a room with a window to the outside, he half wakes when an animal goes by out there making a lot of noise. Time drops to 1x, so that it can be heard, under the words
  "As you sleep, you are blearily aware of a noise nearby..." He stays asleep. [B] sleeps on (12x again); moving gets him up as before. By itself it goes back to 12x after 5 s without a noise, or 25 s in all.
  - *Near*: within 300 (10 m) of a window of his room, outdoors, with no wall between it and the window. *Noisy*: a voice, a blow, a hunter killer's roar, or the tread of all that go by there taken together, 0.35 or louder where he lies by the rules of the
    sound itself (before the wall muffles it): a grown T. rex walking by, a Triceratops running, a herd passing; not a Dryosaurus. One that steals along (sneaking, stalking, lying in wait) makes no such noise, so silence proves nothing.
  - The same kind doesn't stir him again until it has been quiet for 150 s of the island's clock (2 hours). No window, or out in the open: nothing changes. It only sets the pace: the island goes on exactly as it would have.
  - **Smoke in his sleep*** (Jon, 29 Dec 2026; the numbers are not his): asleep anywhere, indoors or out, he half wakes when flames are within 450, or up to 1,050 with the wind blowing from them to him, or when the building he is in burns. Time drops to 1x under the words
    "While half asleep, you start to smell smoke..."* and waits for him: [E] (or moving) wakes him fully, [B] sleeps on*. If he sleeps on he is asked again each time the flames are half as far off as when he last chose. Flames that reach him wake him, burnt. While he smells smoke, the noise of animals outside doesn't stir him.
  - Measured (`--spy-test stir`; 18 nights in houses on 3 islands): 28 times, 0 to 3 a night, about 11 s each.
- **Dark without a light**: at night with the lamp off and no fire within 130, nothing about him is lit: the ground at his feet is as dark as the rest of the night, and where he looks is only 12% less so* (`UNLIT` in `src/spy_ui.rs`). Only the picture: what he can see is as above.
- **Headlamp**: lights the cone at night, 3 hours when full, and he lands with it full and nothing spare; animals see it from about twice as far*. **Hand crank** (Jon's yes, 26 Dec 2026, instead of the solar charger; the numbers are not his): L held, standing still with both hands busy, 10 s give an hour of light, and he can stop at any moment. It whirrs: every 1.5 s hungry hunters within 400 may come to see (`hunters_hear`), half as far through any wall, and half of that again from a room with every door and window shut. In its last half hour the lamp fades to about a third, dips now and then, and says so (`beam`); animals then see it from less far too. A fresh **battery** lies in one room in 25, up to 2 carried: L with the lamp dead puts it in. **Binoculars**: 2.2 times the sight in a narrow cone, 1.5 times up a tree (`GLASSES_ALOFT`).
- **Trees**: E climbs one of radius 24 or more* (`CLIMBABLE`: every jungle tree, two in three on the plains, no palms) that he is looking at, from just outside its crown inwards (of several, the one most in front of him), by the grappling hook* in 4 s, which costs 0.15 of his food and 0.25 of his water, half a drink (coming down is free; that it costs more is Jon's*, the amounts are not); he strains audibly on the way up*; sight 1.6 times as far.
- **Who reaches him in a treetop** (Jon's*, 29 Dec 2026, after a Carnotaurus killed him in one; the numbers are not; `reaches_up`, `fumes`, `shakes_out` in `src/spy_tree.rs`). Once he is 0.4 of the way up, no dinosaur does but a Brachiosaurus*, at least half grown (`TALL`). (Until then every kind as big as a Carnotaurus did, whatever its age: a hatchling T. rex too.)
  *A Brachiosaurus that is after him* hits him up there*. *One that comes to feed on the tree he is in* starts, knocks him out of it (15 health, never the last of it) and goes for him to the death*.
  Any other plant-eater after him to the death fumes under the tree for 6 s + 1 x Aggression and walks off; a hunter lays siege (below), T. rex and Carnotaurus too; a Deinosuchus leaves him.
  *Hunter killers* make him out in a tree only from as far as if he lay flat*, their stillness rule and fight-sharpened senses included, and don't get at him with their teeth*, nor do their shock traps on the ground; pulses, green pulses, grenades and thunderblasts reach him*. They don't rush him or make their last charge while he is up there.
- **A siege under the tree** (that a hunter waits, roars, and leaves or pretends to is Jon's*, 25 Dec 2026, as is that one shot from above runs away*; the numbers are not; `src/spy_tree.rs`). For hunters that were after him when he went up, within 330 (since 29 Dec 2026 the biggest as well):
  1. *Rage*, 9 s + 1.3 x Aggression: it circles the trunk, stops to stare up, roars and claws at the bark.
  2. *Watch*, 12 s + 3.5 x Intelligence: silence. One on its own lies down and stares, now and then sniffing, growling low or changing sides. A pack takes turns, 12 s each (it adds up to three turns to the watch), the others lying round about, with a call at every change.
  3. *Leaving*: it walks off, up to 640. From the treetop he loses it at 0.58 of his sight, whether it means it or not. It has given up, or makes as if to: chance (Intelligence - 2) x 0.11, at most 0.65, by the cleverest of a pack; one on its own x 0.625 of that, about 1 in 4 for average wits* (`ALONE`; until 25 Dec as often as a pack, about 0.4); never when hungry (under 30), thirsty (under 22) or worn out (over 86).
  4. *Hiding*: out of his sight it goes round to another side and creeps back into undergrowth 90 to 250 from the tree (up to 3 of a pack; the rest wait further off) and lies there 20 s + 7 x Intelligence. He doesn't see it, except with binoculars or from within 70. By ear he can tell: soft steps that come back, a rustle as it settles and
     another every 8 to 12 s + 1.2 x Intelligence (`brush_small`, `brush_large`). On open ground without undergrowth it waits out of sight.
  5. *The jump*: when he is down it lets him get 75 from the trunk, or come within 80 of it, or dawdle 12 s, and then runs at him from up to 340 off. Still under the tree when he comes down, it goes for him at once; still walking off, it turns round if it sees him.
  When the wait is over it walks off for good. One that has given up leaves him alone for 240 s as long as he is up a tree. The clatter of an arrow can draw a hidden one out, as it does any hunter that can't see him.
  *Shot from the tree* (arrow, bullet): before, arrows turned a hunter bigger than a Velociraptor only below a quarter of its health, and each hit sent it back under the tree to be shot again. Now the first hit sends it and its pack running, out of the bow's range. One above 0.7 of its health may come back to hide, by the same chance; hit again it is gone, and keeps
  620 from that tree for 240 s. Tests: `--spy-test tree` (`ISLA_TRIES`, `ISLA_SHOW=1`); picture `ISLA_SPY=siege` (`ISLA_SECS` into it).
- **A giant's tread**: a hunter as big as a T. rex creeping up on him is heard at its full weight from 450 off (`LOOMS` in `src/audio.rs`), over all other footsteps*. Smaller stalkers stay as quiet as they were.
- **Finding himself**: the map never shows where he is*. On a clear night T lines up two stars, and the better the aim the smaller the ring drawn on the map; high ground sharpens it.
- **Seeing through windows** (Jon, 26 Dec 2026: slightly more, with and without binoculars; the numbers are not his): only he sees this well, animals keep to the shares under Windows. Out from a room 1.3 of his sight there (220 by eye, 486 through
  binoculars; before, the picture ended at 170 and 374 and animals showed only to 119 and 262), in from outdoors 0.5 (was 0.4), room to room 0.65 (was 0.5), and the wall's thickness narrows his view less, as he leans to look (`LOOKS` in `src/spy.rs`).
- **At windows** (Jon's*; the numbers are not): awake in a room, he may be noticed through its windows by a hungry hunter of Deinonychus' size or more* within 340 outside, the sooner the nearer, the more alert and the more he shows (a lit lamp). Lying down he is below the sill and never
  seen, crouched at 0.3 of the chance, and out of line with the window not at all. It then comes for him, door or no door, and he is told. Standing 130 from one he was noticed in 16 of 20 tries of 20 s, crouched in 7 (`seen_through_windows`).
- **Smoke and windows** (Jon's*; the numbers are not; `src/spy_smoke.rs`): E cracks open the window he faces, or shuts it*, from either side; all are shut when he lands. Nothing gets through an open one but air. A fire indoors fills its
  room with smoke*, the smaller the room the sooner*: with every way out shut, one of 2,000 floor chokes after 3 s and kills him after 11, a middling one (5,200) after 7 and 17, one of 8,000 after 10 and 22; the great halls never fill. It passes through open
  doorways and windows, so it spreads through a house and clears by any way to the street. Rooms joined by an open doorway soon share their air* (five times the flow of a window, `SHARES`): one window is enough to keep the smoke of a fire at about a quarter in its own room, and at a third or less with the window one or two rooms away. A shut door between stops it, and a shut room clears by itself only in minutes. Smoke thicker than half costs everything in the room 4 to 14% of
  its full health a second, dinosaurs included*. Animals drop what they are doing and make for the way out. It dims his sight, hides what is in it beyond 45, and wakes him. `World::choking` tells whether an animal is being harmed.
  *Smells*: from a room, blood, raw meat and cooking reach hunters outside only by an open doorway or window (0.7 left for each further room), and an open window lets out his own smell too*, at 0.4 of their reach (about 85, 145 downwind). They come to that window or door. Walls and shut windows
  hold it all in, but not the light of the fire, which still draws big hunters at half its reach.
  *Smoke coming out*: hunter killers* and hungry meat-eaters of Intelligence 8 or more* that see it come out of a window or door (900 by day, 450 at night, nothing before it) come to see. Intelligence differs from animal to animal, so that is the cleverest of every kind and no kind as a whole.
- **What E will do** is marked with gold corners and a name* (`spy_focus`); what he can't carry more of is passed over. The keys are listed down the left side, those of use at the moment lit gold* (`keys_now`); K shows them all.
- **Doors**: 50% open, 25% shut, 25% missing*, besides the gaps the ruins already have. **One street door in ten of those that can be shut is made fast before he lands***. One he didn't make fast himself he can bash in from outside*: E or F, 2 s*, heard within 400*; it is then broken for good. No animal can undo a door, only break it*. He opens and shuts them (E), fills an ordinary doorway with a barricade (3 sticks, 5 s, noisy*; a pale one shows where it would go*, red if something is in the way) and makes a door or barricade
  stronger (2 sticks, 5 s*). F takes them down (10 s, 15 s if stronger*) and gives 1 stick back*, from either side. A hunter that knows he is inside hits the door: 4 blows break it, 8 a strengthened one*, one every 1.6 s. How many it gives a strengthened one before it lets be goes by its Aggression*, whatever the animal*: 4 up to Aggression 4, 5 at 5, 6 at 6 and 7, 7 at 8, and 8, which break it, only at the highest*, 9 and 10; damage stays until mended*.
  Openings wider than 32 can't be blocked. One too big for the doorway it has broken stands over it, roaring, for 25 + 2 x Aggression s. Cunning hunters may lie in wait outside instead.
- **Shut-in animals***: an awake animal in a room with no way out that it fits through breaks down the nearest shut door it would fit through, one to the street if it can, when it wants to be somewhere else: running from something, choking on smoke, thirsty (under 50), hungry (under 45), after an animal outside or on its way to a place outside. One asleep, resting, sheltering or feeding stays. The blows are those above; after 4 it rests 20 s and tries again, and in a panic it doesn't stop. In a small room full of smoke about half don't make it. (Only with the spy on the island.)
- **Nests and lairs**: F takes one apart in 5 s. A dinosaur's nest with its eggs gives 3 sticks* and 1 food*; the lair or nest of small game gives only the 3 sticks*, and they stop coming from it. A mother within 400 who sees it, and grown hunters or armoured animals of her kind within 200, go for him.
- **Keeping clear of him***: small plant-eaters back off from 165 away, big ones with Aggression under 6 from 105 and their own size, less when he crouches or lies down and less the longer the herd has known him. Fed hunters up to Deinonychus' size slip away within 95 of him. A bold animal (Aggression over 6; hunters, and plant-eaters from Pachycephalosaurus' size up) that he stands within 50 of now and then turns on him: 3% a second for each point over 6.
- **Sound marks** (top and bottom only, and subtle*; values estimated): when he hears an animal he can't see (out of the view, behind him, in the dark, behind a wall) that lies more
  than 24 degrees above or below him on the screen, two faint curves show for 1.7 s at the top or bottom edge, because those two couldn't be told apart by ear. The sides are left to
  the ears. The marks are kept vague: all alike whatever made the sound and however far, up to 9 degrees out, one at a time on each edge, and the same edge not again for 3 s. Nothing
  within 120 (the ripples tell of that), nor while he sleeps. The pause menu switches them off (F2), which is remembered. They also show with the sound off (X). They only watch.
- **Tips** (`src/spy_tips.rs`): 23 short lessons (and three about hunter killers), top right, each when it is needed: first steps on landing, a hunter in sight, a wound, an empty gun, a room filling with smoke, a smoke bomb with a hunter within 170,
  ripples, thirst (below 30%), hunger (at nothing left), nightfall, sleep (after 22:00 owing 2 hours, or owing 5 at any time), the stars, rooms, the radio, fire and cooking, an empty flask, no food, no
  bandages, the noise of a shot, aimed fire, winding the headlamp, things to pick up, trees. A lesson asks for one thing at a time, marks what it is about on the screen, sees it done and goes on or goes away.
  Urgent ones (hunter, wound, empty gun, smoke bomb, smoke in a room) push in; the others wait for a quiet moment, one at a time, and a lesson broken off takes up where it was. What he has already done unprompted isn't taught.
  One nobody takes up goes after 90 s, or when he walks away from what it is about, and comes back after 150 s or more, at most twice in a run. Enter skips a step. What is learned is kept from run to run (not in the run's own save); the pause menu turns tips off (F4), and on again from the beginning.
  They only watch, and change nothing on the island. New landings show the list of keys (K) only once the first lesson is learned or tips are off.
- **Transmissions** (Jon's*, `src/spy_mail.rs`; the numbers are estimated): words that come in over the radio, to read. **None are written yet, so players see nothing of this.** A card, top right, says one has come and that the game is paused* while it is read;
  I opens it (or leave it: the card goes after 25 s, and the key list keeps "Read the transmission" lit). The page says GAME PAUSED across the top, and the island, the clock and its sounds stand still until it is closed. All that have come can be read again at any time* with I or from the pause menu, and are kept in his save.
  One comes only in a quiet moment (no hunter seen, not bleeding, asleep, or busy with the map, crafting or stars, and no shard recording on the screen), at least 5 s after the last, and once in a run. The words go in `assets/transmissions.json` (Jon's to write; `assets/transmissions_example.json` shows the form).
  Each says when it comes: so long after landing, at so many shards, at the moment a lesson of the tips is wanted (for explaining how something works; it comes with tips off or learned too), or when the code sends it. They only watch.
- **The end screen** (Jon's*, `src/spy_end.rs`; won or lost): his path on the map, drawn as he went, red where he was hunted and blue where he swam, with the shards, wounds, sleeps, kills and the call marked (point at a mark to read it);
  the run in numbers (30 units count as a metre; a hunt is over when the hunter has left him alone for 20 s; "passed close by" is meat-eaters within 300 that never hunted him); and a page with the life story of every
  animal he killed*, taken down as it falls: who it was, what stood out, whom it leaves and what happened to it when. Only kills by bullet, arrow, blade or a room full of smoke count. A third page* has every animal he hurt that lived through it, with each harm
  (when, with what, from how far, how much of its health), how it is now, and its life, including what it died of if it did, bleeding too; it is looked at again every 2 s. The record is kept in his save, so a run carried on has all of it. It only watches.
  The hunter killers have a page too, with Jon's painting of one* beside what each did.
  It stays until something is chosen* (until 25 Dec 2026 the island went on by itself after 45 s). The last run's end is kept, and "Your last run" opens it again from the choice of modes and from The Living Island,
  where the fates of the animals he hurt go on being told while it is the same island (not after loading one). Only the last run is kept.
- **Signs** (Jon's*, 26 Dec 2026; the numbers are not): a panel over his health, always there. *Stance*: standing, crouched, lying down or asleep, the one he is in lit. *Noise*: nine bars and how far off middling ears hear him now (30 units a metre):
  crawling 1 m, crouched 3, a door 4, a walk 6, taking things apart 7, building 10, running or the crank 13, a shot 77 to 93; half of it in a room, as walls halve it. It shows the very reaches the hunters are tested with (`Kit::sounds`), not his arrows, which are
  heard where they land. *Visibility* (Jon's): an eye, the wider open the plainer he is to see, and how far off a middling hunter (the mean of all kinds but Deinosuchus, Alertness 5, on level ground) could make him out now, or a hunter killer, while there is one on the island and it sees further (since 27 Dec 2026). It goes
  by the hunters' own rules (`meter_sight`): stance, running, dark, rain, his lamp, undergrowth (half), a treetop, sleep, and in a room or smoke the walls, windows and doors, from the side he shows most: "Hidden" if no side has him in
  view. Standing by day 14 m (19 with hunter killers about), crouched 8 (11), lying down 4 (6), and less once he keeps still (12, 6 and 2.5), at night 9 and with the lamp 20; in the open never under 2, where a hunter finds him anyway. Green to 200 units*, yellow to 420*, then red. It never tells whether anything is looking. *Smoke*: a ring that fills over the 4 hours, the time left under it, green when it is ready.
- **Smoke, called out** (Jon's*; the numbers are not): each time a giant that he has seen is after him within 320, with no wall or smoke between and his smoke ready, a ring marks it and "Let it come close, then Space: SMOKE stuns it" shows beside him, turning to "Space now" once the cloud would reach it. Not in water, up a tree or with tips off.
- **Play tracker** (Jon's*; on unless switched off with F8): writes down where he goes twice a second, the keys pressed, hunters, blows, dodges, wounds, shots, tips, what the game said and how smoothly it ran.
  It only watches and changes nothing. F8 during play marks a moment, and the end screen saves the recording to a file (F9). In the testing room it also notes the keys held, the mouse and where he and the hunter are, 20 times a second. `src/track.rs`; read with `tools/read_track.py`; "The play tracker" in docs/HANDOVER.md.
- **Dr Yang's info pad*** (Jon, 2 Jan 2027; `src/spy_pad.rs`, words in `assets/spy_pad.json`): a guide on a futuristic pad that comes after the opening dialogue (also when that is skipped); closing it sends him to the island. [H] opens it again at any time in a mission, as does the pause menu, and the game stands still meanwhile*. Three questions fold out (click, or 1 to 3). What Dr Yang says and the questions are Jon's;
  the 19 cards on the controls, with pictures of the game, are not. The keys on them follow his toolbar. Not in the testing room or the Poacher's Tale; "Try again" goes straight to the island. It only shows things: nothing on the island changes. `cargo test --release pad::` checks its numbers against the game's. The pictures are taken from the game by `tools/pad_shots.py` (scenes in `src/spy_shots.rs`): run it again when the look of something on them changes. Pictures of the pad: `ISLA_SPY=pad`, `pad-pause`, `pad-message` or `pad-card`, `ISLA_ASK=1|2|3`, `ISLA_DOWN=<pixels>`.
  *Dr Yang's message about the hunter killers**, all in Jon's words (`assets/spy_pad_hunters.json`), comes with the first shard as they do, and is a second entry on the pad (tabs, or the left and right arrow keys) for the rest of the run*. A card tells of it for 25 s in a quiet moment; [H] opens it. It doesn't come if the start screen is set to no hunter killers.
- **To come**: the words and voices of the five recordings, and the transmissions, which are Jon's to write.

Tests: `--spy-test rules|kit|arrow|smoke|stir|tree|walk|run|guns` (`ISLA_SEED`; guns takes `ISLA_PART=0-3`), `ISLA_SPY=<scene>` with `--screenshot` (scenes in `Front::stage`). With no animals about, a scripted walk
to all five shards and out worked on 9 of 10 islands (seeds 3 to 12): the five took 14 to 23 minutes of plain walking, and it was off the island at 60, when the two days were up. On the tenth it had all five and
found no way onto the pier. With animals about, 3 of 6 got out (seeds 3 to 8); one was killed
waiting for the lift, and two were caught on a corner or between Ankylosauruses with all or four of them. Before the other four shards were added, a simple-minded stand-in with a perfect aim, which stops to fire at whatever comes, got out on 12 of 12 (seeds 3 to 14)
in 10 to 24 minutes, 7 by boat and 5 by helicopter; before panic from gunfire it was 9 of 12. It eats, sleeps and makes nothing, so those are checked one by one in `kit` only. How dangerous it is for a person hasn't been judged. Standing still by a hunting T. rex he was killed 11 times in 12; dodging its first blow, 5. Fanned at a Brachiosaurus
from 90, 48% of 300 shots hit and 33% of the hits were critical.

### Hunter killers (Jon, 25 Dec 2026; numbers marked * are Jon's, the rest estimated)
Two* cybernetic Deinonychus* that hunt the spy in The Spy's Tale by clues alone, except that a shard taken tells both where he is*. 400 health*; in a fight they leap aside and duck behind things*, and close in with their teeth when they suspect that he is low on rounds and he isn't shooting back*; a pulse rifle with a
1.5 s* charge, 60 damage to him*, 50* to animals and a 2 s* stun for animals; 3 grenades*; flares*; shock traps*; up to 5 trail cams* each, which he can switch off in 2 s* or shoot* (any bullet, or two arrows*); a yell heard over a ninth of the map*; 4 hours of sleep* in short naps*, and worse at everything without it*.
Out of doors only* they also fire three* slow* green pulses that home slightly* until two thirds* of the way to him and then fly straight on*: 18 damage each, stopped by walls, rocks and animals.
**Fights***: out of doors one fights by one of five patterns (skirmish, rush, corner fight, flush out, stalk), keeps to it for 6 s at least, and roars and takes up another when it is losing*. After two of his revolver bursts it waits out the next round a corner*. Once his smoke has caught one it answers a burst from cover, not with a charge, and keeps 130 off until the smoke is spent or he is busy, badly hurt, looking away or out of rounds. Its last charge comes from out of his sight if he has a loaded gun on it. A bullet or arrow that hits it sharpens its sight (50% further) and hearing (110% further) for two minutes, full for 40 s and then fading*, and it goes up to 25% faster after him outside the fight itself; only 30% of that counts against a man who creeps*. Meanwhile it also follows his steps of the last minute over paving, roads and floors*. If it saw him go into a house it finds the steps of his first 6 s inside even without a hit*. Really seeing him sharpens it too, half as much, counted from its last sight of him*. When it loses him in a fight it goes after him for 35 s at 72, to where he must be by now, along fresh prints or on the way he was heading, and searches no house but the one he was last in. Prints that have given out it doesn't follow a second time. Hurt, it gives ground to near cover with its face to him, and stalks him*; hurt from inside a house it waits by a door and comes in*; at 30% health it makes one last charge*. Hurt by him, it eats only 900 away and out of sight.
They see nearly as far as he does* (570 by day, 237 at night), only the way they look, warn him before they are sure, and can be got past*. On grass he leaves only odd prints that point the way, on mud and sand one at every step*.
They keep 3,500 apart while they look for him*; when one meets him the other closes in*, and when it loses him so does the other*.
They look as Jon drew them, with green lamps that glow*, stand slightly bigger than a Utahraptor* (radius 13.5) and get into every building* by making themselves narrow (6 to each side).
They exist only in a mission, in the Tracking Test or in the testing room (`src/test_room.rs`): The Living Island plays out as before. A T. rex or Carnotaurus that sees one fighting may

In the testing room he can fight a commando too, or instead (`src/commando.rs`): a second man with the same body, pack and rules, whose habits are measured from Jon's recorded fights. A man loses 24 health by a revolver round, 12 by a rifle round, 30 by an arrow, 34 by the machete, and 1.6 times that by a critical hit. The hunter is after the player only. The hunter's stronger weapons were tried there first and are in the missions since 31 Dec 2026, with the choice of how to fight that goes with them (Jon: "the hunter AI has now achieved perfection in my eyes ... Put the damaging 3 pulse into the main game"); U in the room, or before it opens, gives it the older ones again, and `ISLA_STRONGER=off` does so everywhere. *The three green homing pulses* are its main gun: it fires them to any side, whatever else it is doing, at a target from 75 to 760 away that it sees or saw within the last second, with nothing in the way of the middle one; every 3.2 to 4.6 s at most. Each bursts where it strikes, or a third of the way beyond where he was: 18 harm to what it strikes and 10 to everything within 60 units (2 m) with no wall between. *The rifle* fires only forward and doesn't burst: it turns to face him and stands while it charges, 1.4 times as fast as in missions, and is ready again after 2 to 3 s. (For a day the rifle was the one that burst and fired to any side; Jon: "the green 3 projectile homing bursts, that should be the one that is omnidirectional and does aoe. The straight laser should only be forward firing".) A commando has an even chance to see that a green pulse will strike him, and then rolls out of its way 70 before it does. *Which way it fights him* (Jon, 30 Dec 2026: "have them be unpredictable when fighting the spy, using intelligent reasoning to decide which of the two attack patterns to use"; `src/killer_choice.rs`, `ISLA_CHOICE=off` to compare). With these weapons, against one man, it either skirmishes, circling him 130 to 330 away (and 160 beyond that) with the rifle whenever it has a clear line and green pulses when it hasn't, or hunts him close, by its patterns and with its teeth. It thinks again every 4 to 9 s, and at once when his hands are full, he seems out of rounds or he is upon it. For hunting speak: busy hands, a bad wound, few rounds left, being near, walls about him, and hunting having worked on him so far; for skirmishing: distance, open ground, a gun on it, his smoke, its own wounds, him up a tree, and skirmishing having worked. The reasons make one way likelier, at most 86% (90% for an opening), and it tires of doing the same. Measured with stand-in players (160 fights, up to 2 minutes): about 40% of its choices are to skirmish, and it turns from one way to the other 0.7 times a fight; 2.9 green salvos a fight against 0.35 in missions, 0.4 rifle pulses against 0.55 (it seldom has him in sight for long); the player dies in 101 against 41, the hunter in 41 against 95.

In the battle room (`src/squad.rs`, `src/killer_pack.rs`, `src/battle_ui.rs`; test battles for the Poacher's Tale) 12 or 24 such men stand about the broken portal of an island cleared of its animals. Two hunter killers come upon them from 430 to 560 away, on two sides, and one roars; three more can come from the far sides of the island, and 1,100 dinosaurs live on the island (Jon, 31 Dec 2026), of the kinds and in the shares a game begins with, none within 1,300 of the portal at the start; and a T. rex and a Carnotaurus start 750 to 1,150 away, with no other meat near them, and come to the sound of the guns as they do for the player. The men shoot at either of those two within 380 of them, at any other big hunter (radius over 12) within 260, and at any animal that has gone for a man. As teams, the men call out what they see to those within 1,100, hold their fire when a friend is in the line of it, stand 185 from what they shoot at and 85 from each other, give ground when it comes for them, bandage while it is busy with somebody else, and search in groups (below); the hunters choose among the men they know of, turn to another after a bite, hide from all who can see them, vanish when three or more guns are on them, and throw grenades at men who stand together. Their weapons are those of the missions. Two or more that are fit meet 1,100 from where the men were last known to be, wait for each other for up to 100 s and go in together for 75 s; after a bite one lies low for 20 s at most. A man who is the last of his team joins the nearest. Each for himself, both sides fight as they do alone. A mission, the testing room and The Living Island are not changed by any of this.

*The men in groups* (`src/patrol.rs`, `src/killer_tracks.rs`; Jon, 30 Dec 2026). Those at the portal stay together until both hunters there are dead, or nothing has been seen of them for 45 s once the first minute is over, and then each group looks for the player by itself. No group has more than six men (Jon, 31 Dec 2026): twelve at the portal are two groups, each on its own side of it with ground of its own. Eight more groups of six (three until 31 Dec 2026) start far from the portal and from each other. The player is a stand-in who starts 1,300 to 1,700 off, walks about the island and runs from whatever he sees. Each group tracks him with a hunter killer's own mind (guesses, footprints, noises, houses), at a walk. What one of them sees his group knows at once, and groups within 5,000 hear of it over the radio, to within 150 or so.
- *Patrols* (Jon, 31 Dec 2026: "they don't appear to patrol to look for the Poacher ... we need more groups and hunters to make the island feel totally different"): a group with no word of him in the last 90 s goes from place to place: every settlement, and dry places about 1,700 apart in the country between. It picks the one nobody has been to for longest that isn't far and where no other group is going, the country round where he was last seen or heard first (for half an island day, wider as time goes by), stays 40 s in a settlement (each man through its houses) and 9 s elsewhere (out to all sides, 130 off), and gives up one it can't reach in 300 s. With fresh word of him they track him as before. (Until then they mostly stood: a group whose first two men had gone ahead never followed them, by mistake, and any dinosaur made it hold its ground.)
- *Dinosaurs in their way* (Jon: "commandoes try to avoid dinos that could go hostile, but won't hesitate to mow them down in a hail of fire if its faster than going around"): a hunter bigger than a Velociraptor, or a big plant-eater of Aggression 6 or more, within 700 that they would pass within 260 of. They compare the way round it, at a walk, with the seconds it takes to shoot it (its health over 45 a second for each man) and 14 s for the noise, less 0.6 for each second they have already gone out of their way; and go round or shoot. They also shoot whatever has gone for one of them within 560, or is within 130. They don't hold their ground for a dinosaur, nor go after it.
- *Healing* (Jon: "commandoes should heal very slowly over time"): 0.055 a second, a full 100 in an island day, once nothing has been seen for 20 s and nothing bleeds. In such quiet they also fill their pouches from what the patrol carries: a rifle round every 2 s, a revolver round every 8 s.
- *Holding their ground* (Jon: "less chasey, i.e. they consolidate and hold their ground before moving forward"): when one of them sees a hunter killer, or a call comes from within 600, the group closes up where it is. Each man has his own place within 56 times the root of their number from the middle (about 195 for twelve), 80 from the next if there is room, every other one behind something, and shoots from there; he gives way to what is upon him but doesn't go after it. When nothing has been seen for 12 s and all are there, loaded and bandaged (or after 30 s), they go forward, 170 at a time and at most three times, towards where it was, stopping 5 s each time. Then they look for the player again.
- *By twos* (Jon, 31 Dec 2026: "2 members go forward and crouch/prone, covering the others as they move up", and "scale how they operate as a team to different group sizes"): of four to six men two go ahead to the next place, of two or three one; there they cover for 6.5 s, one lying and one crouching, while the others come up (they wait 8 s for them at most). The next time it is others' turn. Under fire they go forward too, 120 at a time and twice at most, when they have held for 8 s, the foe is 360 to 800 off, and at least three of them are left, two in three in fair health.
- *Lying down in a shootout*, only as a group: two of six, one of three to five, none of fewer, for 7 to 13 s in turns, with the foe over 260 off and no friend in the line of fire. They get up when it comes nearer. Once down they don't roll.
- *Settlements*: each man but the leader takes a house within 450 of the leader, goes to its door and in, for 22 s at most; the group doesn't go back to that house for 300 s.
- *Sleep*: 5 hours a day. A group lies down once its men owe 4 hours on average (1.5 at night), with nothing seen for 45 s and no word of the player for 90 s, never more than half of them at a time. Anything seen, a call or a blow wakes them.
- *Camps* (Jon: "the commando teams camp and eat at night taking shifts to stand watch"): when it gets dark and nothing is about, a group lights a fire on dry ground out of doors near by. One man in three stands watch 135 from it, looking outwards, changing every 2 hours; the others sit or lie in a ring 46 from it, eat first (20 s), then sleep what they owe. A hunter that knows of nothing better sees the fire from up to 900 away, if nothing hides it. An alarm gets them all up; when it is over they go back, unless they are over 1,200 away. They break camp at dawn. The battle can begin at nightfall ("From nightfall").
- *Grenades*: two a man, from 135 to 330 away, at one that stands still or has just gone out of sight, and never with a friend within 125 of the place. At most 75 to a hunter or a dinosaur and 52 to a man. They run from any grenade that lies near them.
- *Panic*, 0 to 1: a death within 700 adds 0.12 (0.16 until 31 Dec 2026), and 0.6 (0.75) shared out among those left near it, times 0.8 to 1.25 for each man's nerve; he gets over 0.12 an hour while nothing is about. At 1 he runs to a meeting place 1,500 to 2,800 away, far from what he knows of, and shoots only at what comes within 95. He is no part of his group then (Jon). When he has seen nothing for 25 s he pulls himself together, with 0.35 of his panic left, and goes back to his group, or to the nearest one with room if his is gone or full; within 200 of it he is one of them again. Those with no group to go back to form a new one at the meeting place.

*The hunt for the Poacher* (Jon, 31 Dec 2026: "I want to see how the bands of commandoes and individual hunters roam the island looking for the poacher"). When the hunters at the portal are dead, or gone quiet, both sides look for him. A hunter that has had no word of any man for 60 s goes after the Poacher, not after the man it lost: if it has never had word of him he may be anywhere on the island for it, and it looks where a hunter of a mission would. The groups do the same with a hunter's mind. "Bring Poacher back" puts a new one down 3,500 or more from everybody if there is such a place, and nobody knows where; pressed while he lives it moves him. "He always comes back" does it 8 s after each death. He walks from place to place over the island by chance, runs from men and hunters, and goes round dinosaurs that could turn on him, low, when they are within 520 (straight off within 260), so that it is patrols and hunters he has to get away from (Jon). None of those dinosaurs stands within 700 of where he starts, nor of the first of his way from the portal, and the T. rex and the Carnotaurus come from other sides. Gunfire is heard, by whoever looks on or plays, from 10,000 away (3,000 before) and the hunters' rifle from 8,000 (4,000), fainter with distance; how far animals, men and hunters react to it is unchanged. "Whole island" shows all of it, with each hunter's, group's and the Poacher's way (a place every 70 units, the last 260 kept).

*Measured* on 31 Dec 2026, with eight patrols, eight hunters and hunters that heal: 48 portal fights of 12 men against 2 hunters, up to 4 minutes, without the 1,100 dinosaurs: 5.5 men lost on average, 4 to 5 in the middle one, all 12 in 8; both hunters dead in 8, one in 20 (more of them get away to heal). Four hunts of 15 minutes over the island: 16 to 38 of 60 men and 5 or 6 of 8 hunters left, about as many dinosaurs as at the start; three of seven Poachers killed, one by gunfire and two by hunters, none by a dinosaur; men or hunters within 2,500 of him about half the time. Before that, the same day: 64 portal fights of 12 men against 2 hunters, up to 4 minutes, without the 1,100 dinosaurs: 5.2 men lost on average, 4 in the middle one, all 12 in 8; both hunters dead in 25 (4.0 and 3 in 32 before the groups of six and the lying down). Two hunts of 7.5 minutes with 30 men, 5 hunters and the 1,100 dinosaurs: 17 and 20 men, 2 and 4 hunters left; 1,099 and 1,011 dinosaurs. 16 simulated missions with 2 hunters: nobody got away with the old pulses or the new; hunters killed 11 of 16 with the old and 10 with the new.

*The hunters against many* (`src/killer_pack.rs`; Jon: "the hunter needs to engage from range to fight that many people"). With two or more others within 380 of the man it is after, a hunter keeps 520 to 780 away; the two at the portal come to 230 to 420, and stay to fight until they have 12% of their health left. Its rifle carries 900 (else 640), it makes men out half as far again, and is ready again after 2 to 3 s, but it has to see him, stop and face him to fire it. The green pulses come every 2.1 to 3 s, to any side as it runs. Which of the two comes first is chance, thrown afresh after every shot (Jon: "they should launch their triple projectile and snipe more often in skirmish mode"). It goes by what any of the hunters last knew of a man for 25 s, and sends green pulses after one it knew of up to 3 s ago without seeing him. It circles them (Jon, 30 Dec 2026: "try to make the hunters circle the group of commandos more, when faced with multiple enemies"): at a run of 150 round the middle of the men it knows of, 160 further out than the distance it keeps, the same way round as long as the ground lets it, firing as it goes; behind another hunter on the same ring it goes slower, so that they come from different sides. It stays on the man it has begun on unless another is some 400 nearer. Only when it has lost 40 health in the last seconds does it go behind something instead until the rifle is ready (`ISLA_CIRCLE=off` to compare). It runs when a man comes within the distance it keeps, and uses its teeth only within 80. It leaps from every gun it sees on it, every 0.35 to 0.95 s, as the hunter of 27 Dec 2026 did from one. *One or two men by themselves* (Jon, 30 Dec 2026: "it should default to the aggressive hunting mode from the spy mission, where it is hard to shake them off"), with fewer than two others within 380 of the one it is after as far as it knows, it hunts as the one man of a mission, for 60 s after the last sign of him: it stays on him, searches where he must have gone, doesn't leave to meet the others or to heal sooner than in a mission, and makes its last charge. It goes for him with its teeth from up to 430 when it has over half its health or he is badly hurt, and he can't shoot at it: he is reloading or bandaging, has no gun in his hands, or it isn't within 0.6 radians of the hunter, and nobody else's gun is on it (`has_the_upper_hand`; `ISLA_ALONE=off` to compare). Against one it doesn't know to be alone it strikes in sorties: a blow, or 4.5 s in their sight, or 55 of its health, and it is gone and comes at another man from another side. Under 42% of its health it leaves, and it eats to heal under 62%. Food lies in 14 places about the island besides the portal. Going in together, each takes its own side, 620 away.

*The island stays dangerous* (`src/relief.rs`; Jon, 31 Dec 2026: "always a dangerous population of hunters and patrols on the island for those 2 days if one gets depleted, but not overwhelming for the poacher"). Once the portal fight is over, a new patrol of six comes down by parachute when fewer than 36 men are left, and a new hunter comes from far off when fewer than 5 are: 75 s and 100 s apart at the soonest, one at a time. That is fewer than the battle begins with, so the island never gets fuller than it was. They come down 4,500 or more from the Poacher, 2,000 from those they would fight, 420 from dangerous dinosaurs, and as far from their own side as can be. A man hangs under his parachute for 5 to 7.5 s, and takes no part until he is down. Without patrols or without the hunters from far off in the battle, that side gets no newcomers. Picture: `ISLA_BATTLE=5 ISLA_JUMP=1`. *Measured* over four hunts of two island days each: after the first ten minutes never under 34 men and 3 hunters, mostly 36 to 41 and 5; 5 to 9 patrols and 3 or 4 hunters came; 1,062 to 1,265 dinosaurs at the end. 23 stand-ins for the Poacher died, 11 by gunfire, 7 by hunters, 4 by dinosaurs, 1 bled to death; one lived about ten minutes on average. Raptors bit men 16 to 29 times a hunt.

*Raptors and patrols* (`src/ambush.rs`; Jon, the same day: "have raptors a lot more wiling to ambush patrols, and make their sneak more undetectable to patrols specifically"). Velociraptor, Deinonychus and Utahraptor go for a man of a patrol within 1,000, seen or smelt, unless they are over 94 full, badly hurt, or under 30 with meat about. They creep up at 0.6 of their speed and break out 60 from being able to bite. A patrol makes out one that sneaks or lies in wait only from 80, one that stalks from 170, and 0.65 of that in cover, unless it was seen within 260 in the last 2.5 s; men who hadn't seen it take 0.6 s longer to aim. Gunfire doesn't turn it back until it is down to 40% of its health. All of this is for the commandos alone: the Spy, the Poacher and the hunters notice raptors, and are hunted by them, as before.

*Healing* (Jon, 31 Dec 2026: "the hunters return to combat too soon without healing"). One that has left with less than 60% of its health stays away until it has 90% again. It eats, and out of their sight for 8 s it gets back 0.6 a second besides. Until then the two from the portal came back with whatever they had left. Eight hunters in all: two at the portal and six from the far sides (three before).

*Footprints* (Jon: "how to stop them getting distracted by so many trails?"). Every man leaves them, hunted or not. A squad's are one trail. With nobody seen or heard of in the last 25 s, a hunter chooses among the trails within 160 by how fresh and how near they are and how many made them (15 s for each man; under 60% of its health it would rather have a lone one, 60 s for each), and keeps to it until it sees or hears somebody or has had no print of it for 25 s. It doesn't take one that another hunter is on, unless they go in together, nor prints it has already followed to their end. The commandos take no notice of each other's. A print the player sets down within 26 of somebody else's is lost.

*Measured*. The fight at the portal, 12 men against the two hunters there (32 battles on four islands, up to 240 s): 4.0 men lost on average, 3 in the middle case; both hunters dead in 17, all the men in 3; 69 green pulses and 8 rifle pulses a fight, against 49 and 5 before they fired more often. The hunt over the island, 30 men against five (4 battles of 15 minutes each, so only a rough guide): begun by day 17 men and 2.5 hunters left on average, begun at nightfall 10.5 men and 3.5 hunters. Two men against one hunter (32, up to 180 s, before the last changes): it bites 2.6 to 3.2 times a battle, against 2.3 without the hunting of men by themselves.
take it for a rival and attack it*. They keep out of other animals' way and fight one only when they need the meal, are cornered, or are in the middle of a fight with him*; they hunt only when hungry or hurt.
Word of him less than 2 minutes old comes before a meal*, unless one is starving or badly hurt. **Their own skin comes first***: driven off by a man with a gun on it, one keeps running for up to 14 s, for the nearest wall or rock, and doesn't turn back on him, unless it can't get away or sees that his hands are busy.
Getting away it goes by what it hears as well as sees: when he comes within 450 it is off again, whatever it was about; it lies low only 1,200 from him, and takes no meal within 380 of him or beyond him.
**They come with his first shard***: until then there are none; then both appear at the far side of the island from him* and close in, and Mission Control warns him in a message across the top of the screen, spoken by one of two voices*. It also says when one has died*.
Until he has one, the first shard says that touching it will have consequences*.
**Heard*** (Jon's recordings): a roar carries a ninth of the island*, as one joins a fight with him*, then every 11 to 19 s in it and as it comes at him with its teeth, every 22 to 45 s for 2 minutes after it, and otherwise every 60 to 130 s*; small animals within 320 freeze for 1.2 s, then run; it breaks off when the hunter draws off or dies*. The sound marks show whether it came from above or below, tinted red*.
Music: the whole hunter killer theme once, after his first shard*; a piece while one is in sight, until 30 s after*; and other music while it is in a fight with him*, from its first blow on his door until 4 to 7 s after it has died or lost him (`src/killer_music.rs`). 3.5 dB louder since 27 Dec 2026*.
**Each shard he picks up after the first*** sets off a hunter killer's scream through heavy static on his radio, as long as one is alive, with a message that it came from there*. Only he hears it.
At every shard each of them really roars where it is*, one that sleeps wakes for it*, and one near enough shows by the sound marks. Only one that is stunned or fleeing doesn't.
It leaves for good only under 30% health after its last charge, out of his sight and in silence*.
**Thunderblast***: one that is driven to flee and still seen by him first stuns everything within 270 (about 9 m) for 1 s*, him too (it cuts short a fan of the revolver), with a ring of lightning and a clap of thunder. It does no harm, walls stop it, and for the next 10 s that hunter attacks nothing at all*.
**Doors***: one that is only shut they open; at one made fast they weigh up the clues that he is about, whether he is in there or not*: with next to nothing they break in 5% of the time, on a hunch*, and in 90% where all the evidence leads up to that house*. The door itself tells them nothing*. The recording says what they did at each. Smoke from a window does*. Seldom one looks along the pier*.
**Wounds***: a meal has an even chance of healing one of them*, and one that has a wound and thinks him far off stops to eat for that*. What they kill glows green*. The end screen says what they killed, how often they were forced to retreat and how often they were hurt*, with a page for each (`src/killer_file.rs`).
**Temper***: the longer one goes without a sight of him (calm to 4 minutes, furious after 20) the more often it does something rash*: tries a house at random*, now and then one whose door is made fast, doubles back, goes off to another settlement* or lies in wait*. Every 45 s without news, 4% likely when calm to 34% when furious (`src/killer_mood.rs`).
**Spiteful dinosaurs***: of the aggressive meat-eaters (Aggression 7 or more; Deinosuchus too*, which keeps near the water and lies in wait there) one in two, about 2 in 11 of all*, is Spiteful. Its life story tells of its rage and how that ended*. When it loses the spy it follows his footprints as the hunter killers do, until it is hungry, hurt, faced with something
mightier, far from its pack or has come far enough*. Since 1 Jan 2027 it keeps at it longer and looks further round the last print (Jon). It calls out now and again as it goes*. The trail begins where it last saw him, and where the prints stop it searches round the last one before it gives up (28 Dec 2026) (`src/spite.rs`; `ISLA_SPITE=off`; only in The Spy's Tale). **All the rules, numbers, tests and results are in `docs/HUNTER_KILLERS.md`.** Code: `src/killer.rs`, `src/killer_sense.rs`, `src/killer_guess.rs`, `src/killer_mood.rs`, `src/killer_fight.rs`, `src/killer_ui.rs`, `src/decoy.rs`, `src/killer_test.rs`.

### The Poacher's Tale: the egg hunt (Jon, 31 Dec 2026; numbers marked * are guesses to be tuned in play)
The first half of the Poacher's Tale (`src/poach.rs`, `src/poach_ui.rs`, `src/keep.rs`), a mode of its own on the first screen. The second half is in the next section.
There are no hunter killers in this half. Without the Poacher nothing here changes the island.
- **Contract**: 6, 12 or 18 glowing eggs, chosen before he goes, with a warning of about how long it takes*, that death is final and that the run saves itself.
- **Glowing eggs**: one clutch in 6 of Velociraptor, Deinonychus, Utahraptor, Baryonyx, Carnotaurus, T. rex and Deinosuchus leaves an egg that never hatches. It is an extra one: the clutch loses nothing. It lies there for a day. Those laid in the last day before he comes count too.
  Its mother guards it with her nest as usual, and once the others have hatched she is back at it for 40%* of the time, in turns of 5 minutes*, fed and watered. Taking one takes 3.5 s and angers her as robbing a nest does. A T. rex's or a Carnotaurus's counts as two. The glow is seen in the dark from up to 1,000 away* if nothing is in between.
- **Blood samples** (Jon, 31 Dec 2026; `WANTS` in `src/poach.rs`): every contract also asks for blood from two of each carnivore (Velociraptor, Deinonychus, Utahraptor, Baryonyx, Carnotaurus, T. rex, Deinosuchus) and from one Brachiosaurus, Ankylosaurus, Triceratops and Stegosaurus: 18 samples, each from a different animal. Any body counts, whoever or whatever killed it; one is known from another by its kind, place and time of death. F over a body takes 2 s*, before anything else F would do there, and leaves the meat; the samples take no room in his pack. A body on the list that he can see has a drop of blood over it, and the F key itself when he is in reach. The count is beside the eggs, the list on the map (M). The handover opens only when he has the eggs and the blood. In his tale what is left of a body lies there for a day (30 minutes*; Jon: longer than elsewhere, where it is gone with its meat or after 135 s), turning to bones. He can take blood from it but no meat, and the animals don't notice it (`leave_remains`), so the island lives as it would without. Runs begun before this ask for eggs only.
  *Measured* on islands 3, 5 and 7 over 9 days, three stand-in walkers each, who look for eggs too, only come upon bodies and never kill: if bodies went with their meat they had 10 to 15 of the 18. With remains for 7.5 minutes, 16 to 18; for 15 minutes all 18 after 3.8 to 8.9 days; for 30 minutes all 18 after 3.3 to 5.7 days, 4.7 on average (about 2 hours at 25 minutes a day). How long that takes a person isn't known.
- **His body**: walks 11% faster than the Spy and sprints at 1.72 times that, for 13 s; a dodge covers about 100; he is seen from 85% as far standing, 40% crouched and 20% lying. No guns at first, no scanner or smoke; he has a flashlight. He makes things in 60% of the time, and two arrows at once.
- **His pack**: 18 sticks, 12 flint, 14 River Reeds, 16 arrows (6 to begin with*), 2 snares, 5 rations and, apart from those, 4 pieces of raw meat, which never spoils (Jon). The more raw meat, the further it smells: four pieces twice as strongly as one.
- **Meat** (Q): thrown up to 340 to the mouse, raw first. A predator that sees it and has room for it breaks off, goes to it and eats for 3 s; one in a rage at him that has him in sight doesn't. A cooked ration is noticed from half as far*.
- **Snares** (G, 3 River Reeds; F takes one up): whatever meat-eater steps in is held for 2 s and hurt a little; commandos and hunter killers too (Jon). Well-grown animals of 5 tonnes and more break it. A dodge drops one if something is after him or a hunter is within 170. At most 6 lie about*.
- **Marking an animal** (Jon, 31 Dec 2026; `src/quarry.rs`, `src/quarry_ui.rs`): E, with nothing at hand to use, marks the animal the mouse points at, at any distance he can see it from (binoculars reach furthest). Any animal but hunter killers*, and men aren't animals. One at a time: another takes its place.
  From then on he sees the tracks it leaves, wherever he can see the ground, by night too: round feet or three toes, in the size of the animal, red where it bled. None in water. They fade over half a day*, three times as fast in a monsoon*. A yellow arrow stands over the animal while he sees it. E held for 0.35 s lets it go. If it dies, its tracks lead to where it fell, and end there once he is within 80*. The animal notices nothing. The mark and the tracks are saved with the run.
- **The portal** (Jon, 31 Dec 2026) comes to life when he has the last egg and blood sample he needs: over 5 s* it changes into the repaired one of Jon's picture, its vortex turning and its middle glowing. He is told its map square, and it is marked on his map from then on. At night its light is seen from up to 1,600 away*. It leads nowhere yet: he walks through it as through the broken arch. Everywhere else it stays broken.
- **His save** (`src/keep.rs`) has its own place beside the Spy's, and stays readable when the game is updated: everything is written with its name, and a test opens a run from 31 Dec 2026. A change to the map's size or the number of species would still end old runs.
- *Measured* on islands 3, 7, 11 and 21 over 11 days: 2 to 19 glowing eggs lie about at once, about 7 on average, and 6 or 7 are laid a day; the mother is beside hers 15 to 17% of the time. Three stand-in walkers on each, who wander about, sleep at night, take what they come in sight of and are never attacked, had 6 eggs after 1.2 to 5.3 days (2 on average), 12 after 2.8 to 10.9 (11 of 12 walkers) and 18 after 4.8 to 10.8 (7 of 12). The predators' numbers with and without the eggs differ no more than those of one island and another. How long a person takes isn't known yet.

### The Poacher's Tale: the betrayal and the escape (Jon, 30 and 31 Dec 2026; numbers marked * are guesses to be tuned in play)
The rest of the tale (`src/betrayal.rs`, `src/betray_ui.rs`; what is said is in `assets/poacher_dialogue.json`). The handover's words and what happens there are Jon's.
- **The camp**: from the start 12 commandos work at the broken portal behind a repulsor fence, 215* across from its middle. Nothing gets through it, neither animals, him, nor arrows and bullets, and nests near it lie outside.
  The men in it do nothing to dinosaurs and can't be harmed. One stands by the fence: E within 75* speaks to him. Before the contract is filled he says to come back with the eggs.
- **The wrecks**: three helicopters and two boats of the Company's lie about the island, at least 2,200 apart*. Only to be seen.
- **The handover**: with the last egg the portal comes to life and is on his map. He shows the eggs and keeps them. The game stands still for every talk, so nothing can interrupt.
- **The betrayal**: the fence falls, eight patrols of six land all over the island, and the 12 come at him with their guns drawn for 3.5 s*, stopping 105 off*. Then two hunter killers come upon them from behind the portal, six more start from the far sides,
  and RUN is across the screen. For 10 s (Jon) neither side looks for him or can hurt him; they fight each other, and dinosaurs may join in (they can hurt him). After that both hunt him. Unless a commando has him in sight within 450* at that moment, they know only where he stood and which way he ran.
- **The manhunt** is the battle room's, with everything the men, the hunters and the raptors do there, and new patrols and hunters when there are few. He is one of those they can sense, by the same rules as his stand-in there.
- **Dropped guns** (Jon): a commando who dies drops his revolver with 1 to 3 rounds and his rifle with 3 to 10. The Poacher takes them up by walking over them: the gun itself if he has none (keys 9 and 0), else its rounds as far as he can carry them.
  They look as on the toolbar. In the battle room they lie there too, and his stand-in picks up the rounds; in the testing room the player does.
- **Sarah's calls**: the first once nobody has been after him for 6 s* and he is 800 from the portal*: lie low. The second on the first afternoon (from 15:00*) that is at least 20 hours* after the betrayal, when nobody is after him, or 3 hours later in any case*:
  the port, tonight. It is marked on his map, and one patrol comes down near it and keeps to it; if it dies the nearest group takes its place.
- **The boat**: after dark, E at the end of the pier flashes his light out to sea. Whoever is hunting him within 1,500* sees it. The boat takes 90 s* and waits 60 s*. If he misses it, or doesn't call it that night, two more patrols come to the port and it comes once more the next night. Missing that ends the run ("Left behind on the island").
- **Saved runs** keep the men, the hunters, their wounds, the dropped guns and how far the tale has come, not what each of them was thinking. A run from before this whose boat was on its way goes on at the handover instead.
- *Checked* with `--spy-test betrayal` on islands 3, 5 and 11: every step above in turn. With `--spy-test manhunt` a stand-in who only runs from the nearest of them and lies down, without snares, bow or bandages, lived for 0 to 24 minutes on 12 islands (2 in the middle), after getting 360 to 1,330 from the portal in his ten seconds. One who
  couldn't be hurt had 5 hunters and 41 to 54 men on the island with him all through the two days (one island), and was never hit: lying still far from everybody, he wasn't found. Not played by a person yet.

### One more egg for the smaller prey (Jon, 24 Dec 2026)
Seven kinds of prey smaller than Triceratops lay one more egg in every clutch. Triceratops, Brachiosaurus, the hunters and,
by Jon's choice, Ankylosaurus and Struthiomimus are unchanged.

| Species | Eggs before | Eggs now |
|---|---|---|
| Dryosaurus | 2, up to 5 when food is plentiful | 3, up to 6 |
| Parasaurolophus | 2, up to 4 when food is plentiful | 3, up to 5 |
| Psittacosaurus | 4 | 5 |
| Protoceratops | 3 | 4 |
| Pachycephalosaurus | 2 | 3 |
| Stegosaurus | 2 | 3 |
| Oviraptor | 3 | 4 |

Nothing else was changed to make up for it, and at Jon's wish no balance test was run. To watch: an earlier trial of fixed bigger
clutches let Parasaurolophus overgraze the island and starve Psittacosaurus (see "Clutches" above), before breeding was
judged on food in the home range.

### One to three lakes on an island (Jon, 25 Dec 2026)
Jon: more than one lake adds to the feel of the island "as a scary barrier to cross", three at most.
- **Before:** every island shared out one fixed amount of lake water (833 cells) over whatever hollows it had. More
  than one lake did happen, but it made each smaller: on 40 islands only 5 had a second lake of 300 cells or more.
- **Now** (`lay_lakes` in `terrain.rs`, natural generator): an island has 1, 2 or 3 lakes (30%, 40%, 30%) and no
  other pools. The first is given 500-900 cells, the others 400-750. The land's own hollows of 300 cells or more are
  flooded first, each to its own size; the rest are sunk into the levellest of 1500 places tried inland, with a ragged
  outline, water at the lowest point of the ground round it and gently rising banks. A sunk lake keeps 45 cells
  (2250 units) from the others and at least 10 from the sea. Every lake is at least about 12 cells (600 units) across.
- A lake gets deeper by 0.2 a cell from its shore (or as deep as its hollow, if that is more), so anyone crossing the
  middle has to swim (depth over 0.5) from the third cell.
- The amounts and sizes are estimates; Jon asked only for a chance of more than one and a maximum of three.
- Rivers, seasonal ponds and the share of jungle are still matched to the reference. Lake water is no longer: more
  lakes mean more water, and a little more fish and drinking places.
- 120 islands (`--lake-stats 120`): 36 with one lake, 50 with two, 34 with three; 301-896 cells each (middle 619),
  11-30 cells across at the widest (middle 18), 301-2290 cells in all (mean 1222, 1.4% of the land). Fresh water
  6.9-7.9% of land on 6 islands. 40 islands: settlements as before (173 buildings an island both ways, 6.1 villages
  against 6.3, every pier reachable). The Spy's Tale stand-in got all the way out on 12 of 12 (an island without
  animals; `--spy-test walk`).
- `--lake-stats <n>` lists the lakes of islands 1 to n (`ISLA_SEED=<n>`: one island). `ISLA_LAKES=off` (desktop) makes
  the islands as they were before, cell for cell: use it for maps of play recordings made before this change
  (`tools/read_track.py --map`). Saves and missions keep their own island. The classic generator is unchanged.
- **Balance, 8 islands (801-808), 12.5 days, no newcomers, without -> with the new lakes** (before "Deinosuchus hidden in the
  water" went in): species lost per island 0.75 -> 0.75. Survived: Protoceratops 6 -> 8, T. rex and Troodon 7 -> 8;
  Oviraptor, Struthiomimus, Deinosuchus and Pachycephalosaurus 8 -> 7; the other twelve the same. Late averages: Protoceratops
  65 -> 99, Troodon 22 -> 38, Deinosuchus 26 -> 33, Oviraptor 114 -> 82, Deinonychus 43 -> 35. With 8 islands all of
  these are within chance; watch Oviraptor and Deinonychus.
- **Together with the hidden Deinosuchus**, 4 of those islands (801-804), new lakes alone -> both: species lost per island
  0.25 -> 0.5, Parasaurolophus' late average 53 -> 28 (lost on one), Struthiomimus 59 -> 119, Deinosuchus 37 -> 36. Too
  few islands to be sure, but watch Parasaurolophus.

### The airport town, and 3 to 6 villages (Jon, 25 Dec 2026; sizes estimated)
Every new island has a third, smaller town round an airfield (`Maker::airport` in `ruins.rs`), and 3, 4, 5 or 6 villages, each as likely
(5 to 8 before).
- **Laid out differently each time**: one runway, two that cross or two that meet; the town behind the terminal, beside it or over the runway;
  its streets a grid, one long street with lanes, or a ring. (With the town over the runway there is only one runway.) It takes the levellest dry
  ground of 9000 places tried, at least 3600 from the other towns, and always has a road to the rest.
- **Buildings**: 17 to 25 (20 on average; the inland town has 39). A terminal (a hall a T. rex fits in, 4 to 6 rooms behind) and a control tower
  always, 0 to 3 hangars (one great open door), houses, a few shops and sheds, sometimes a clinic, market, hotel or school.
- **The runway** is 1100 to 1950 long: open ground with no cover, and paving (x1.1 speed).
- **Aeroplanes** (1 to 5): the body is solid and hides what is behind it, like a boulder. Animals go round it by the nose or the tail
  (`Plane::round`), and walk under the wings. They are saved with the island, after the piers; older islands load without them.
- 60 islands (`--ruins-stats 60`): an airport on every one, 17/18/9/16 of them with 3/4/5/6 villages, no overlaps, nothing in water, every building enterable. `--indoor-test airport` on
  4 islands: every kind got round every aeroplane, 940 of 940 tries. The Spy's Tale stand-in got out on 8 of 8 (an island without animals).
- `ISLA_AIRPORT=off` (desktop) lays the settlements out as before, exactly.
- **Balance**, 24 islands (1001-1024), 12.5 days, no newcomers, as before -> with the airport and fewer villages: species lost per island
  0.88 -> 0.79 (chance). Averages over the last 100 hours: Deinosuchus 34 -> 24 (the one clear change; lost on none), Deinonychus 32 -> 24 (p 0.12; lost on 1 -> 2),
  Oviraptor 136 -> 106 (p 0.05), Protoceratops 80 -> 56 (p 0.14; lost on 3 -> 5), Dryosaurus 58 -> 76 (p 0.06), T. rex 17 -> 18; the rest within
  chance. Why Deinosuchus falls has not been looked into. Run before that day's later changes to The Spy's Tale were merged in.

### The broken portal (Jon, 26 Dec 2026; sizes estimated unless marked Jon)
Every new island has one ruined stone arch, with rubble, steps and a dead console (`Portal` in `src/ruins.rs`). It is only a landmark, except in the Poacher's Tale, where the last egg brings it to life.
- **Where** (Jon: somewhere in the middle, with a lot of leeway, in flat jungle): anywhere in an oval round the middle of the land, 25% of the map's width and height
  each way (6600 x 4650). The ground there is jungle (over 90% of the places looked at within 400), level (a slope under 0.05), and at least 500 from any settlement. An
  island with no such place gets the nearest thing to it.
- **Size**: three times the spy's height (Jon), 102 units from the top of the arch to the foot of the steps.
- **Solid**: the two pillars, the blocks before them and the console. They stop shots and hide what is behind them, like boulders. Bodies up to 13 in radius walk through
  the arch; bigger ones go round the whole of it. The arch is drawn over what stands behind it. Nothing grows on it, and no tree's crown covers it.
- It is saved with the island, after the aeroplanes; older islands load without one.
- 40 islands (`--ruins-stats 40`): one on every island, always on jungle, 92-100% jungle round it, slope 0.015-0.049. `--indoor-test portal` on 8 islands: every kind got past
  it from every side, 3648 of 3648 tries.
- The balance of the species was not tested again: it adds five small stones to an island and clears a few trees.

### Deinosuchus hidden in the water (Jon, 25 Dec 2026)
While a Deinosuchus is in a river, a lake or a filled pond:
- **To the player** it is drawn very faint: 12% solid, 7% where the water is deep enough to swim (Jon picked it from pictures, 27 Dec 2026; 25% and 15% before), fading over the first bit of depth at the bank. This holds
  while it attacks too, and in The Spy's Tale. The ring round a selected animal stays solid. (`SUNK_OPACITY` in `src/render.rs`.)
- **No marks on it** (Jon, 27 Dec 2026): under the water it shows no coloured dot for what it is doing, no z's, panic or lookout marks, injury drops, wounds,
  spots of a young one, ripple ring or shadow, even when picked out. Clicking it still gives its page.
- **To every other kind of animal** all the distances at which it is noticed are 10% of what they were (`SUNK_NOTICE` in `src/sim.rs`): sight, scent and hearing,
  by day and by night, for prey looking out for danger, hunters sizing it up or hunting it, animals with a phobia of it, neighbours whose space it is in, and sleepers it would have woken.
  It multiplies what lying in wait already did (x0.4). An animal it touches, or has just bitten, knows it is there*, and one that sees it strike still remembers the place.
- Its own kind notices it as before, so grown ones still keep apart and find mates. The spy's own senses and the sounds it makes are unchanged.
- On land nothing has changed.
- **The lunge** (Jon, 27 Dec 2026; values estimated): from the water it breaks into its charge up to 60 beyond its bite (`WATER_LUNGE`; it had to creep to within about 10), at
  full speed at once and at x1.9 of the pursuit burst (`WATER_LUNGE_BURST`, about 125 a second; other hunters x1.2-1.35, building up speed). It lunges once at whatever comes that near, noticed or not,
  then chases as before. Leaving the water it slows to an ordinary charge. Bites are no stronger. With a drinking Parasaurolophus 45 beyond its bite in 41 places, it was bitten within 3 s
  in 41 (36 before), on average after 0.4 s (2.1 s before).
  4 islands (seeds 1-4) for 5 days, before -> with the lunge: Deinosuchus at the end 23, 51, 45, 34 -> 31, 38, 47, 39; no species died out in any of the eight runs. Stegosaurus ended lower
  on three of the four (48, 41, 27, 58 -> 7, 18, 50, 32), which four islands can't tell from chance.

Before the lunge, only a quick look was taken at the balance: 4 islands for 5 days without newcomers, with and without the change (seeds 1-4). At the end there were 37, 46, 32 and 50
Deinosuchus against 46, 26, 35 and 32, which is within chance. Animals killed by Deinosuchus rose on every island, from 210 to 369 in all. Troodon died out on one of the four with the change and none without. A proper test takes about 24 islands.

### Protoceratops, Troodon and Deinonychus hold on (Jon, 25 Dec 2026; values estimated)
Small stat changes only; no animal behaves differently.

| | top speed | health | eggs |
|---|---|---|---|
| Protoceratops | 53 -> 55 | 112 -> 120 | |
| Troodon | 84 -> 88 | 68 -> 75 | 2 -> 2, or 3 when food is plentiful |
| Deinonychus | | 112 -> 120 | |
| Dryosaurus | 66 -> 69 | 54 -> 58 | |

- **Troodon's third egg** comes as Dryosaurus' and Parasaurolophus' extra eggs do: chance 0 at 480 food per mouth in the mother's home range, 1 at 960.
- **Dryosaurus** was boosted because it paid for the other three: without its boost it survived on only 27 of 33 islands (48 of 48 before).
- **How they die.** On 8 islands of the game before this, most Protoceratops caught by a hunter died running, not standing their ground, and so
  did most Troodon. The soak report now counts this for every species ("brought down while standing / running / ...").

Test: seeds 1001-1048, 12.5 days, recolonisation off. "Average" is the mean number alive over the last 100 hours.

| | Survived before (of 48) | after (of 48) | Average before | after |
|---|---|---|---|---|
| Protoceratops | 40 | 46 | 58 | 88 |
| Troodon | 39 | 47 | 24 | 44 |
| Deinonychus | 44 | 46 | 24 | 34 |
| Dryosaurus | 48 | 48 | 72 | 82 |
| Species lost per island | 0.71 | 0.35 | | |

- Every other species survived on 45 or more of the 48. Chance alone: the three averages and species lost, p 0.01 or less; survival, Troodon p 0.02,
  Protoceratops p 0.09, Deinonychus within chance.
- **Fresh islands** (2001-2024, old game against new, not used while tuning). Only Troodon's gain showed again, and it is unlikely to be chance.
  Protoceratops and Deinonychus were already doing well there and did not change.

| | Survived before (of 24) | after (of 24) | Average before | after |
|---|---|---|---|---|
| Troodon | 17 | 23 | 21 | 49 |
| Protoceratops | 23 | 23 | 78 | 79 |
| Deinonychus | 23 | 23 | 30 | 32 |
| Dryosaurus | 23 | 24 | 70 | 96 |
| Oviraptor | 23 | 20 | 120 | 105 |
| Species lost per island | 0.96 | 0.75 | | |

- To watch: Oviraptor (its drop is within chance, p 0.35; on 1001-1048 it survived on 47 of 48) and Troodon booms (up to 173 on one island).
- Not tested: longer than 12.5 days, with recolonisation on, or by hand in a browser or on a phone.
- **Tried and left out** (each on for half of 32 islands, late average with it minus without it, +- standard error):
  - Protoceratops closing ranks and helping a bitten herd-mate: -43 +- 15 Protoceratops.
  - Protoceratops moving off sooner (wary from 1.5x as far, at 70% speed): -27 +- 16, and lost on 2 islands of 16 against none.
  - Troodon remembering places of danger and hiding in undergrowth: -16 +- 5 Troodon. The two were tried together only.
  - Deinonychus packs of under 4 grown members leaving costly prey alone: +15 +- 6 Deinonychus in one round, -2 +- 4 in the next.
  - Protoceratops speed and health up by 8-10%: about 110 alive, twice as many as before.
  - A third egg in every Troodon clutch: +49 +- 10 Troodon, up to 146 on an island, with 0.81 species lost per island against 0.50 (within chance).
  - Not tried: Protoceratops standing only when the herd can hold. It would make them run more, which is how most already die.

## Controls (estimated)
WASD/arrows or drag: pan. Wheel or +/-: zoom. Click: select. F: follow. Esc: release. Space: pause.
1-4: speed x1/x2/x4/x8. N: skip to nighttime (22:43) by day, to daytime (06:43) from sunset (22:00) to sunrise (06:00). M: skip 1 day. Comma: 6 hours. Full stop: 1 hour. T: scent trails. Tab: next of the species.
Click a census row to jump to that species. Click the minimap (hidden at the start; O turns it on) to jump there. F5: new island (after a warning; F5 again or Enter confirms, Esc cancels; Reset island in the phone view).
E: name the selected creature. B: bookmark it. K: save its stats to saved_creatures.txt (which also
bookmarks it). H: Hall of Honoured Elders (75%+ of lifespan). L: bookmarks. G: forecast. J: island history. Z: the selected animal's life story. C: stories of the island.
0 (zero): a dry spell and a fire at the pointer.
V/T/Y/U: resource, scent, herd and territory overlays. X: sound on/off. F6: save the island. F9: load it.
Q: Night light panel (how dark the night is drawn).
I: hide or show the whole interface. O: choose which parts of the interface to show.
F7: recolonisation from the sea on or off (wave 1; off makes extinctions final).

### Wary of each other, and grudges (Jon, 2 Jan 2027; the rules marked * are Jon's, every number is estimated)
Code: `src/wary.rs`, `src/grudge.rs`, and parts of `src/cries.rs`, `src/spite.rs` and `src/spy.rs`. In every mode*. No dice of the island are thrown for it, except for whether a hunter goes to a call.

**Neighbours.** An animal looks about every half second or so. One that comes upon a neighbour (not of its herd, its mate or its young) *eyes* it for 1 to 2.5 s. If the neighbour is too near it then:
- **warns it***: turns to it and threatens every 3.5 s, for 3 to 9 s (touchier animals lose patience sooner). Only animals of touchiness 0.45 or more do, and no more than two of a herd at once.
- **makes a mock charge*** if the other still won't go and it is touchy enough (0.55): a rush that pulls up short. After that the old shoves and fights apply (`personal_space`).
- or puts up with it. Having made up its mind about a neighbour or its whole herd, it leaves the matter alone for 40 to 110 s, so that it gets on with its feeding.

**Touchiness** (0 to 1) is half the kind's temperament* and half the individual's Aggression*, up to a fifth less for a sociable animal. At Aggression 5.5: T. rex 0.74, Baryonyx 0.69, Ankylosaurus 0.64, Triceratops 0.61; Parasaurolophus 0.38, Dryosaurus 0.35, Psittacosaurus 0.32. A touchier animal also minds from further off, by its territory and up to 260 from skin to skin, and one at its nest 1.4 times as far.

**Weight***: between 12 and 45 times the other's weight the interest fades to none, so a Brachiosaurus and a Velociraptor take no notice of each other. Only animals over 300 times the player's weight (Brachiosaurus) take no notice of him.

**The one that is warned** moves off for 2 to 4 s if the other's side x (0.6 + 0.6 x touchiness) is more than its own side x (0.65 + 0.06 x Aggression), x1.35 for a mock charge; a bold one answers back. What makes it come near or stay all the same*:
- **hunger or thirst***: up to 2.6 times as stubborn when starving. An animal that is eating, drinking or in need never stops for a neighbour; it only looks and calls.
- **a muddled head***: in a panic (over 35) or with Intelligence under 4.5 it may take no notice of a warning, or walk right up to the other. In a panic it also minds idle hunters up to 40% less.
- **being sure of winning***: twice as mighty and with little to lose (`fight_cost` under 0.25), it may walk up and make the other move.

**Voices and hunters.** Every ordinary call, threat and alarm of a plant- or egg-eater can draw a hungry hunter*, as a distress cry does but over 0.6 of the distance and 0.35 as often. One of Intelligence 7 or more makes no sound while it can see a hunter it fears, other than the one it is calling at*; it then warns neighbours by its bearing alone.

**The player.** Besides Triceratops and Stegosaurus (unchanged), any grown animal the size of a Pachycephalosaurus or more with touchiness 0.55 or more warns him off, then makes a mock charge, then a real one. It has half as much patience again as those two. Hunters do so only when they aren't hungry (60 or more); a hungry one hunts him without warning. Before, such an animal now and then turned on him without one.

**Grudges***. Any animal minds an old enemy from up to half as far again and loses patience with it sooner. About one in three of those born with Aggression 6 or more, plant-eaters too, is *vindictive*: it forgets an enemy four times as slowly. When an enemy has hurt it, got the better of it or got away from it, it goes into a rage and follows the trail, if it thinks it can win.
- A trail has a mark every 40 units and lasts 300 s; none in water. The animal goes to the freshest mark it can smell (within 170, and up to 130 further with the wind from there), casts about in two rings where it gives out, and fights when it sees its enemy.
- It gives up after 7 minutes, under 25 food or water or 45% health, when the other is too mighty, when 2,200 from its herd, or when the trail is lost; and then starts no other for 400 s.
- **The Living Island tells of it***: a notice says who has a grudge against whom and why, at most one in 30 s; a tap goes there. Its card, sign and life story show it too.

**Tracking the player** (`src/spite.rs`; "improve the tracking"*). A spiteful animal goes straight to the freshest print, smells where he trod in the last 60 s within 55 (100 with the wind from there; not in water), has wind of him within 110 (240), walks a quarter faster, and casts about in three rings instead of two. A Deinosuchus tracks as before.
`--spy-test hunters`, `ISLA_PART=28` (he has 15 s on it and walks on over grass): it caught up with him in 65 of 68 pursuits, before in 22 of 68. With 30 s on it, 2 of 12 (1 of 12 before).

**Checks**: `cargo test wary::`; `--spy-test standoff` (who warns the player, makes mock charges and charges). `--soak` prints a `WARY` line. `ISLA_WARY=off` and `ISLA_GRUDGE=off` leave the two out; `ISLA_WARY=warn` or `grudge` with `--screenshot` shows one.
**Tried** on 8 islands for 3 days each, against the same seeds without it. No species was lost in either. Mean numbers of most stayed within a tenth; the larger shifts were Parasaurolophus 86 to 71 (paired t -2.1), Troodon 24 to 21 (-1.8) and Protoceratops 51 to 61 (+2.0). Among 19 species one or two such shifts are expected by chance, so 8 islands can't say if they are real; the Parasaurolophus is worth watching. Causes of death stayed alike (predation 8,811 against 8,632, starvation 289 against 310, wounds 1,052 against 942). An island sees about 9,500 looks, 4,300 warnings, 220 mock charges, 1,800 that give way, 200 that come on out of hunger or thirst and 8 grudges a day; some 42,000 ordinary calls in 3 days drew a hunter about 170 times. Not played by a person.

### Meat for the taking (Jon, 28 Dec 2026; numbers estimated)
Code: `src/carrion.rs`. `ISLA_CARRION=off` is how they fed before, exactly. Jon saw hunters ignoring bodies, such as a T. rex leaving a Deinonychus it had killed in anger. Three things caused it: a hunter looked at a body only when hungry enough
to hunt (below 60 for most), the first gulp of a kill (+30) often put the killer over that mark, and one worn out or starving never looked.
- **Any meat- or egg-eater below 92 hunger eats from a body near by**, however it died, and goes on until 98. The hungrier it is the further it goes for it: 0.35 of its sight at 92, rising to 1.5 (as before) at 60.
- **A killer stays to eat its kill**, whether it was hunted or killed in a fight to the death. The first gulp now fills it no further than 75: the rest it must eat from the body.
- It eats before it runs in out of the rain. Thirst, sleep, a nest to guard, a mate, a cry or a trail it is following, and a quarry it has bled still come first.
- As before: it gives way to a mightier animal at a body, and eats its own kind only below 40. A Deinosuchus that isn't hungry takes only bodies within 160 of water.
- One that has finished a body and isn't hungry goes back to wandering; before, it could go straight on to hunt.

`--soak` prints two `CARRION` lines: meat eaten, kills their killer ate from, and what those near a body with room for it were doing.

**Test** (7 islands x 12.5 days, seeds 1-7, against `ISLA_CARRION=off`; recolonisation on): killers ate from 97% of their kills (was 60%; T. rex 99%, was 56%), 50% of all meat was eaten (was 38%), and those awake near a body with room for it were
eating 69% of the time (was 37%). No species fell to none in either. Mean alive: Carnotaurus 26 to 36 (+9.5 +- 3.2), Oviraptor 55 to 75 (+21 +- 8), Deinonychus 49 to 41 (-8 +- 3), T. rex 20 to 21; the rest within chance. Seven islands are too few to be sure of these.

### Wildfires (Jon, 27 and 28 Dec 2026; numbers marked * are Jon's, the rest estimated)
Code: `src/wildfire.rs` (rules), `src/wildfire_art.rs` (placeholder flames), `src/killer_fire.rs` (hunter killers). Fire has dice of its own: `ISLA_FIRES=off` leaves fires and storms out, and the island then runs as it did before them.
- **How one starts.** In The Spy's Tale, hold F at a burning campfire for 2 s* (a tap still puts it out); not in rain, indoors, or where nothing within 130 will burn. By lightning: each rain has a 15% chance to be a storm*. A storm gathers for
  an hour (75 s) before its rain, the sky darkening. In that hour and in the hour after the rain* lightning strikes land at random, 0.53 times an hour, and lights what is dry enough; strikes during the rain light nothing. About 0.9 storms a day, and a lightning fire about once in 10 days, or 5 hours of play* (`--fire-test storms`: 5.4 hours over 40 days on each of islands 7 to 14, from 3.9 to 6.7).
  In The Living Island, 0 (zero) brings a dry spell and a fire at the pointer, for trying it out. Campfires never spread by themselves.
- **Word of it** (Jon, 2 Jan 2027). In The Living Island a notice, "Wildfire!", comes up as soon as anything burns, even with nudges off: where on the
  island, whether lightning lit it, and what has burnt and died so far. It stays until the fire is out (then a last one sums it up for 14 s) or is closed; a tap goes to the
  flames. Nudges and the dawn notice wait for it. While skipping ahead nothing is shown; a fire still burning afterwards is.
- **How big it gets is never rolled for.** It spreads over 50-unit cells: grass 17 units a second, highlands 9, coast 7, jungle 5, times dryness, wind (to e^1.25 downwind, e^-1.75 upwind at full strength), slope, and how much is left to eat there (grazed land burns at a quarter). Ground wetness goes to 1 in rain (60 s), 0.35 in mild
  weather (200 s) and 0 in dry (130 s). Greener patches, fixed for each island, burn only when it is drier still. Rivers, lakes, roads, floors and ground burnt within 0.6 days stop it; embers cross 120 to 340 units in a hard dry wind.
- **What it burns.** Plants and leaves (they come back 1.6x as fast for 2 days), nests, small game in the open (80%; burrows are safe), a fifth of the meat of bodies. Footprints and blood on the ground* where the flames reach.
- **Bodies the flames reach are charred*** and their meat is cooked already*. Living animals darken with their burns.
- **Animals** leave when flames come within 200, or up to 620 downwind, run half as far again as they need, and panic near flames ("a bit more afraid"*). They call out all the way as they run*, each every 1.2 to 2.8 s; one safe in water or indoors is quiet. Clever ones go across the wind, to water or burnt ground. In flames an animal of radius 10 loses 17% of its health a second, bigger ones less.
  **Burns**: up to 45% slower and twice as thirsty; over 35% nothing heals and the animal wastes. The worst heals in 1.5 days, twice as fast at rest.
- **The spy** loses 17 health a second in flames. His burn costs up to 35% of his speed and doubles his thirst; a bandage of River Reeds sees to it at once*, or it heals in a day. It doesn't bleed. Up a tree the flames don't reach him.
- **Hunter killers fear fire and burn***: they keep 170 from flames, break off a fight for them, go round, or wait where there is no way round. Their armour lets 60% of the harm through (about 30 of 300 health a second), and their burns heal three times as fast.
  **They see a wildfire break out from anywhere on the island***, and think he may have lit it: half their guesses go there. One that is sure he is elsewhere ignores it*: half its guesses lie within 1,500 of some other place, or it knew where he was and he can't have walked to the fire since. Asleep it sees it when it wakes. Campfires are seen only from near by.
- **Buildings.** Stone and concrete keep fire out, and animals inside stay there. Shacks, barns, boat sheds and net stores burn for 150 s, cost 9% of health a second inside, and are left blackened but standing.
- **Saves** keep the fire, burnt ground, wetness, storm, burns and charred bodies (after the portal; older saves open without any).
- **Sound**: Jon's three recordings of thunder, later and quieter the further off the flash, and a storm mutters between. The flames' crackle is the campfire's.

`--fire-test real` (72 fires: 8 places on each of islands 3, 4 and 5, in damp, dry and drought): median share of the island burnt 0, 2.1% and 3.5%, worst 0.6%, 9.4% and 15.1%; 0, 6 and 13 animals killed of about 470. Before they were made more afraid 0, 10 and 21.
Not tested: many days with fires for the balance of species, or by hand on a phone.
