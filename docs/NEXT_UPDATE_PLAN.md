# Isla Mesozoica: the next big update (plan; built in three waves, 21 Dec 2026)

Agreed with Jon on 20 Dec 2026. **Wave 1 was built on 21 Dec 2026 (PR #18; details and test results in MECHANICS.md, "Wave 1 of the next update"). Wave 2 was built on 21 Dec 2026 (MECHANICS.md, "Wave 2 of the next update"), with Jon's breakaway rule for aggressive herd plant-eaters. Wave 3 was built on 21 Dec 2026 (MECHANICS.md, "Wave 3 of the next update"): all three waves are done.** Copied into the repo on 21 Dec 2026
from the Claude project docs `next-update-plan.md` and `big-update-plan.md` (which said the same thing).
The sections below are the plan as agreed, kept for reference; current status and open items are in `docs/HANDOVER.md`.

## Aim
A scientific enquiry: see which species make it **on their own merits**: their adaptations to habitat, diet,
water needs, defences and behaviour. No rules that keep species alive. Booms, busts and extinctions are
acceptable results. Tune adaptations, not outcomes.

## 1. Recolonisation from the sea (decided)
- When a species has **no breeding pair**, more of it starts washing ashore, landing along **one stretch of
  beach**, until **5 breeding pairs** are present.
- Arrivals alternate sexes so pairs can form.
- **Only the newcomers count** toward the 5 pairs; survivors already on the island don't.
- **Log every recolonisation event** (it is a result of the experiment).
- **A switch turns immigration off entirely**, for true extinction runs.

## 2. Remove hidden island-wide limits (decided)
Four breeding checks used island-wide totals no animal could know (replaced in wave 1):
- plant food per grazing mouth (540, or 600 for Psittacosaurus)
- prey per hunter (2.2)
- tree foliage per Brachiosaurus (1,200)
- fish per Baryonyx (300)

Replace them with conditions an animal can sense: its own condition, and food and rivals in its home range.
(This is what cost Psittacosaurus their troops on the bigger island.)

## 3. Environment (approved)
- **New plant kinds**, each easier for some species to digest:
  - fern prairie (plains)
  - horsetails and soft herbs (river and pond margins)
  - cycads (jungle edges, highlands)
  - conifers (high browse)
  - fruiting shrubs (omnivores)
- **More rain ponds**, especially out on the plains.
- **Habitat use, from the literature:**
  - Velociraptor and Oviraptor: dry country and rain ponds (both from the Djadokhta dune fields)
  - Ankylosaurus: highlands and dry inland
  - Brachiosaurus: to the highlands in the Dry Migration season (sauropod isotope evidence)
  - Parasaurolophus and Baryonyx: rivers and coasts
  - Psittacosaurus: forest floor / jungle floor
  - Dryosaurus: open plains
- **How species get there by their own merits:** species-specific water needs (dry-country animals get more
  water from plants), danger at drinking spots (ambush), and open ground rewarding fast, sharp-eyed animals.

## 4. Small game
- Fixed colonies: plains burrows, jungle logs, leaf-litter mounds, pond reeds. Each holds a hidden head count
  that regrows, faster in wet seasons.
- When a hunter or large animal comes close, a few animals burst out and dash for cover. They exist only for
  those seconds, so they're cheap to run.
- Catching one takes a well-timed pounce, so Agility and stealth matter.
- Colonies run down when hunted and go quiet; busy colonies spread into empty neighbouring spots.
- Kinds by habitat: lizards, small mammals, frogs, large insects.
- Food for Troodon, Velociraptor, Struthiomimus, Oviraptor and Pachycephalosaurus when their main prey is scarce.
- **Art: use Claude's draft small-game art as it is** (Jon approved it):
  - `small_game_animals.png`: 64x64 cells: lizard, mammal, frog, beetle and roach, 2 colours each, with an
    alert pose and 3 running frames
  - `small_game_homes.png`: 128x128 cells: burrow, log, leaf litter, reeds, each busy and quiet
  - Jon had a copy: both sheets are in `assets/sprites/` since wave 1.

## 5. Species list (19)

| Species | Niche | Start | Long-run range |
|---|---|---|---|
| Brachiosaurus | conifer canopy, dry-season highlands | 14 | 15-40 |
| Parasaurolophus | riverside herbs, browses up to 2-5 m | 45 | 60-150 |
| Triceratops (new) | fern prairie and cycads on the plains | 24 | 30-70 |
| Stegosaurus (new) | cycads and shrubs at jungle edges, spiked tail | 14 | 12-35 |
| Ankylosaurus | tough ground plants, highlands and dry inland | 16 | 15-35 |
| Pachycephalosaurus (new) | highland plants, seeds and insects | 16 | 10-30 |
| Dryosaurus | best shoots on the open plains, flees early | 50 | 60-140 |
| Protoceratops (new) | coastal dunes and dry scrub, stands its ground | 40 | 40-110 |
| Psittacosaurus | jungle floor, hides, breeds fast | 50 | 60-150 |
| Struthiomimus (new) | plains omnivore, fastest runner | 24 | 20-60 |
| Oviraptor | eggs, shellfish, seeds | 20 | 15-40 |
| Troodon | small prey and eggs in the jungle | 16 | 12-30 |
| Velociraptor | small prey in dry country, tight packs | 16 | 15-45 |
| Deinonychus | mid-sized prey, ambush at woodland edges | 16 | 12-30 |
| Utahraptor | large prey, ambush in deep jungle | 8 | 6-18 |
| Carnotaurus (new; not Allosaurus) | open-plains sprints after mid-sized prey | 6 | 4-14 |
| T. rex | Triceratops, Parasaurolophus, carrion | 10 | 6-20 |
| Baryonyx | fish and riverbank prey | 10 | 8-20 |
| Deinosuchus (new) | ambushes animals drinking at rivers and lakes | 6 | 4-12 |

About 400 animals at the start, settling around 650-950. Every hunter has at least two kinds of prey.
Watch list (weakest niches, kept on purpose): Pachycephalosaurus, Stegosaurus, Carnotaurus.

## 6. Order of work (decided): three waves, population test after each
1. **Wave 1:** environment changes, small game and recolonisation, with the original 12 species.
2. **Wave 2:** add Triceratops, Protoceratops, Struthiomimus and Deinosuchus.
3. **Wave 3:** add Stegosaurus, Carnotaurus and Pachycephalosaurus.

## 7. Balance testing
- 1,000-day runs on 16 islands after each wave (`ISLA_SEED=<n> ./target/release/isla_mesozoica --soak 1000`).
- Per species: how long it lasts, how often it needs recolonising, maps of where it spends its time, and what
  kills it.
- Tune adaptations, not outcomes.

## 8. Art for the new dinosaurs
- **Jon supplied the art on 20 Dec 2026**: one sheet, 1344x756, transparent background: 4 heads, 4 torsos and
  4 tails each for Triceratops, Stegosaurus, Pachycephalosaurus, Struthiomimus, Carnotaurus, Deinosuchus and
  Protoceratops. No limbs (the game hides them anyway). The sheet is in the repo at
  `assets/sprites/source/new_species_parts.png`. Claude's draft dinosaur parts are **not** to be used.
- Tail fix to apply to the new tails (the earlier "too triangular" fix):
  - Plain cone tails go through the existing curved taper (`draw_tail`: starts at the torso's width, then
    narrows with `TAIL_TAPER` 1.45).
  - Stegosaurus's spiked tails must never be slimmed (like Ankylosaurus's club), or the spikes get squeezed.
    The same goes for the spiky or feathered fourth tails of the other species.
  - Deinosuchus's torsos include its sprawled legs, so the tail-root width must be measured from the body,
    not the legs; otherwise the tail comes out as wide as the leg span. Check Stegosaurus's plates the same way.

## Later, not in this update
- Pterosaurs (flight is a separate system).
- The survivor game.
- Phone performance check for 650-950 animals before release.
