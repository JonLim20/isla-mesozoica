# Isla Mesozoica handover (updated 23 Dec 2026)

For carrying on development in a new Claude project or from another account. Everything a new Claude session needs is
in this repo: this file, `CLAUDE.md` (rules and commands, loaded automatically by Claude Code), `MECHANICS.md` (how
everything works, with test results) and `docs/SOUND_PLAN.md` (sound design from before the recordings).

## Where things are

| Thing | Where | Notes |
|---|---|---|
| Code | github.com/JonLim20/isla-mesozoica (public), branch `main` | All three waves of the big update, plus PRs #23-#27 |
| Rules of the simulation | `MECHANICS.md`, `mechanics.json` | Kept in step with every code change |
| Big update plan | `docs/NEXT_UPDATE_PLAN.md` | **Finished:** waves 1 (PR #18), 2 (PR #20) and 3 (PR #22), built 21 Dec 2026. Kept for reference |
| Sound plan | `docs/SOUND_PLAN.md` | Copy of the "Isla Mesozoica sound plan" doc |
| Public game | https://jonlim20.github.io/isla-mesozoica/ | Published by `.github/workflows/pages.yml` on every merge to main |
| Shared build | Claude artifact "Isla Mesozoica" (visible to Jon's organization) | Updated by hand after merges that change the game; only the account that owns it can do this |

## State of the game today
- 19 species: Brachiosaurus, Parasaurolophus, Ankylosaurus, Dryosaurus, Psittacosaurus, Oviraptor, Troodon,
  Velociraptor, Deinonychus, Utahraptor, T. rex, Baryonyx, wave 2's Triceratops, Protoceratops,
  Struthiomimus and Deinosuchus, and wave 3's Stegosaurus, Pachycephalosaurus and Carnotaurus. 442 at the start.
- Aggressive herd plant-eaters break away from their herds (Jon's rule, 21 Dec 2026).
- Who hunts, fears and gives way to whom follows from each kind's natural fearsomeness and body mass (`Creature::might`,
  Jon's rule, 22 Dec 2026), never from rules naming a species. Set them in `src/species.rs`.
- Animals remember individuals and show what they are thinking (22 Dec 2026): `src/bonds.rs`, "Remembering each
  other, and visible thought" in MECHANICS.md.
- Heritable temperament (22 Dec 2026): `src/temper.rs`, "Temperament" in MECHANICS.md. Tested only on 4 islands x 100
  days; see open item 2.
- Utahraptor lies in ambush by drinking places and attacks grown giants only when they are in trouble (PR #26,
  22 Dec 2026).
- Wave 1 systems: nine ground plants and conifers, species water needs and habitat, small game, breeding judged on the
  home range, and recolonisation from the sea (F7 switches it off).
- Island 26450 x 18600 (50% more area than the original), a new shape per seed (natural generator), rain ponds.
- A 30-minute day with night, sleep need, shelter and body clocks (22 Dec 2026): `src/sleep.rs`, "Day, night and sleep" in
  MECHANICS.md. Skips are to nighttime (to daytime at night), 1 day, 6 hours, 1 hour. Nights are the base for the later player modes.
- A broken portal in the jungle near the middle of every island (26 Dec 2026): a landmark that does nothing yet; Jon's picture also has it repaired. "The broken portal" in MECHANICS.md.
- An airport town on every island and 3 to 6 villages (25 Dec 2026): "The airport town" in MECHANICS.md. Aeroplanes are solid.
- Abandoned settlements animals can use (23 Dec 2026): `src/ruins.rs` lays them out, `src/indoors.rs` is how animals use them; "Buildings
  animals can use" in MECHANICS.md. Windows give a limited view (24 Dec 2026); `World::view_share` is the rule for animals and a later player. Ideas for later, not built and without a go-ahead: a larger island, barricades, doors broken down when a person is inside. The building art is a placeholder.
- Hungry big hunters no longer waver in the open (28 Dec 2026): "Hungry hunters keep to one thing" in MECHANICS.md. Measure it with `--indoor-test waver`.
- Animals in settlements no longer dither at corners or freeze at the edge of town (27 Dec 2026): "No dithering at corners" in MECHANICS.md. Measure it with `--indoor-test dither`
  (8 islands, 5 minutes each: to and fro with one goal all along 0.57% of 6-second spells in town before, 0.14% after; held up 1.47% before, 0.04% after; open country 0.04% to 0.08% and 0.03%).
- Life stories, nudges, dawn stories and crossing paths (24 Dec 2026): `src/stories.rs` (observe only) and `src/stories_ui.rs`; "The animals' life
  stories" in MECHANICS.md. Read them from a test run with `ISLA_STORIES=1 --soak 2`.
- The Spy's Tale (24 Dec 2026): `src/spy.rs` (rules), `src/spy_kit.rs` (pack, crafting, fires, needs, trees, stars), `src/spy_doors.rs` (doors, barricades), `src/spy_ui.rs` (choice of modes, dialogue,
  screens, saving a run), `src/spy_tips.rs` (timely tips), `src/spy_test.rs`; "The Spy's Tale" in MECHANICS.md, with what is still to come (the words and voices of the five recordings). Many numbers are first guesses for Jon to try. Only Jon writes the dialogue
  (`assets/spys_tale_dialogue.json`). Not yet played through by a person.
<<<<<<< HEAD
- The battle room (30 Dec 2026, key 6 on the first screen): 12 or 24 commandos against two hunter killers or five, with a T. rex and a Carnotaurus, looked on from above. Test battles for the planned Poacher's Tale; both sides are still being tuned. Since 30 Dec also three patrols of six, groups that track a stand-in for the Poacher, sleep, grenades, panic (`src/patrol.rs`), camps at night with a watch, and hunters that fight a group from range (`src/killer_pack.rs`). Since 31 Dec missions have the hunters' stronger weapons and their choice between skirmishing and hunting (`src/killer_choice.rs`), the battle room is a rehearsal of the end game: 1,100 dinosaurs, both sides roaming after the Poacher, who can be brought back (`poacher_again` in `src/squad.rs`). The same day eight patrols that sweep the island (`beats` and `skirts` in `src/patrol.rs`), eight hunters that stay away to heal, and gunfire heard from afar. Later that day new patrols by parachute and new hunters when there are few (`src/relief.rs`), and raptors that ambush patrols (`src/ambush.rs`). The Poacher's Tale itself is only planned.
- The Poacher (31 Dec 2026): Jon's sprites with all the Spy's movements, his machete strokes, heavy blow and kata, asleep under hides. Playable in the testing room ("Be the Poacher") and the stand-in in the battle room; he begins with the bow and has no smoke. The first two steps of the Poacher's Tale are built (31 Dec 2026: his body and pack, the egg hunt, his own save; `src/poach.rs`, `src/keep.rs`), with a boat as a temporary ending; the portal camp, patrols, betrayal and escape, Jon's opening scene, and his drawings of the egg, snare and meat are still to come. The strokes' harm (35, 35, 60) and the kata's cost (15% of his breath) are from its plan; timings, reach and the rest are first guesses for Jon to try. Not played by a person yet.
=======
- The battle room (30 Dec 2026, key 6 on the first screen): 12 or 24 commandos against two hunter killers or five, with a T. rex and a Carnotaurus, looked on from above. Test battles for the planned Poacher's Tale; both sides are still being tuned. Since 30 Dec also three patrols of six, groups that track a stand-in for the Poacher, sleep, grenades, panic (`src/patrol.rs`), camps at night with a watch, and hunters that fight a group from range (`src/killer_pack.rs`). Since 31 Dec missions have the hunters' stronger weapons and their choice between skirmishing and hunting (`src/killer_choice.rs`), the battle room is a rehearsal of the end game: 1,100 dinosaurs, both sides roaming after the Poacher, who can be brought back (`poacher_again` in `src/squad.rs`). The same day eight patrols that sweep the island (`beats` and `skirts` in `src/patrol.rs`), eight hunters that stay away to heal, and gunfire heard from afar. The Poacher's Tale itself is only planned.
- The Poacher (31 Dec 2026): Jon's sprites with all the Spy's movements, his machete strokes, heavy blow and kata, asleep under hides. Playable in the testing room ("Be the Poacher") and the stand-in in the battle room; he begins with the bow and has no smoke. The first two steps of the Poacher's Tale are built (31 Dec 2026: his body and pack, the egg hunt, his own save; `src/poach.rs`, `src/keep.rs`), with a boat as a temporary ending; the portal camp, patrols, betrayal and escape, Jon's opening scene, and his drawings of the egg, snare and meat are still to come. His walk, run, crouch and prone were redone the same day (Jon: they looked weird, the machete is fine); he crawls arm by arm now. The strokes' harm (35, 35, 60) and the kata's cost (15% of his breath) are from its plan; timings, reach and the rest are first guesses for Jon to try. Not played by a person yet.
>>>>>>> origin/main
- Green pulses and the testing room (27 Dec 2026): the hunters' second gun and a place to fight one, see `docs/HUNTER_KILLERS.md`. The three sounds of the pulses are stand-ins. Not yet played by a person. 450 health, nerve and leaps (`src/killer_nerve.rs`) came the same day, then 400 health, stalking and the last charge (`src/killer_stalk.rs`) and patterns it switches between (`src/killer_plays.rs`). Whole missions have become much deadlier with these: to be settled with Jon. `--spy-test hunters` parts 4 (a panic late in it), 8, 11, 12 and 16 fail on seed 1, as they do on `main` at #120.
- Hunter killers and the Tracking Test (built 25 and 26 Dec 2026 on a branch, on `main` since the evening of 26 Dec 2026, when Jon said they were ready): `docs/HUNTER_KILLERS.md` has everything. Jon wants the testing features (Tracking Test, choice of none, one or two, recording, simulated players) kept in for now. On 26 Dec 2026 they got
  sharper wits and fairer senses (`src/killer_sense.rs`, `src/killer_guess.rs`), signs on screen of what they have noticed, 4 hours of sleep a day in naps with a price for
  going without, and scattered footprints off soft ground (`ISLA_PRINTS=many` or the button *Few prints* in the Tracking Test brings back a print at every step; Jon is to choose).
  Later the same day: there are none until his first shard, then they come at the far side of the island with a message and a voice from Mission Control; Jon's roars, deaths, retreat and music
  (`src/killer_music.rs`, `tools/cut_hunter_music.py`; in the browser the music is fetched from `web/music`). **Waiting for Jon**: the words and voices for a hunter killer's death (`assets/hunter_warning.json` has
  placeholders).
  Spiteful dinosaurs, about 2 in 11 of the meat-eaters, follow his footprints too (`src/spite.rs`, in the same document), and their life stories tell of it. The Spy's Tale balance changes of 26 Dec (more time to dodge, 2 meals on landing, fewer bandages) came to `main` with them. On 27 Dec 2026, after Jon's second run against them: 2 bandages on landing (3 before), a very slightly tighter fan of the revolver, and a stun by the spy opens a hunter killer's plates, as it was always meant to. Later that day, as he asked: keeping still hides him from other dinosaurs in every stance; fresh word of him holds off a hunter killer's hunger for 2 minutes; one that is driven off runs for cover and no longer turns back into his gun; the whole theme plays after the first shard; at every shard each hunter really roars where it is, waking for it, and at all but the first a scream through static comes over his radio with a message in Jon's words; and one driven to flee lets go a thunderblast that stuns everything within 9 m for 1 s, him too, and then attacks nothing for 10 s.
  After his run of 27 Dec, 16:00 his time, made just to fight one, which "seems to have frozen up in combat": one that gets away goes by what it hears too, doesn't lie low near him or go to eat past him; the thunderblast cuts short a fan he has begun; it yells as it joins a fight*; and all of the hunters' music is 3.5 dB louder*. (`hunt-after` measures the first.)
  Trail cams can be shot* (28 Dec): one bullet, or two arrows; the owner learns only that it went dark (`cam_shot` in `src/killer.rs`).
  After Jon's own run against two of them (26 Dec 2026): a door made fast no longer gives him away, and one in ten is so before he lands; they weigh up the clues at such a door (27 Dec: seldom in on a hunch, very likely where everything points there, all in the recording); smoke from windows is a clue; they now and then look along the pier; meals heal one wound
  at even odds; carried shards are silent; fight music lasts the whole fight; a file on each hunter is kept for the recording and the end screen (`src/killer_file.rs`). His rule for being found asleep: it must come from carelessness or, rarely, bad luck, never from something the player couldn't know.
- Wildfires, storms and lightning (28 Dec 2026): `src/wildfire.rs`, `src/killer_fire.rs`; "Wildfires" in MECHANICS.md. The flames are placeholders until Jon makes art; burnt wooden buildings stay standing; smoke is only drawn. Hunter killers see one from anywhere and may come to look (`--spy-test hunt-fires`). Watch the balance of species over many days.
- Bodies are eaten when come upon, not only when hungry (28 Dec 2026): `src/carrion.rs`; "Meat for the taking" in MECHANICS.md. Compared on 7 islands only: check Deinonychus (fewer) and Carnotaurus and Oviraptor (more) in the next long run.
- Distress cries (24 Dec 2026): `src/cries.rs`; "Distress cries" in MECHANICS.md. Tested on 8 islands x 2 days only.
- No species minimums anywhere (PR #13). Fights to the death, herbivore browsing balance, carcasses that last 135 s,
  danger memory, sneaking and ambush, phone view (species list, day skips, stats card, Reset island).

## Open items
1. **Licences (most urgent: the repo and the game are public).** Jon to decide:
   - The Riria / Ririsaurus voices ("do not redistribute") were replaced by Jon's own sounds on 24 Dec 2026 and are no longer in
     the game. The same day the history of every branch was rewritten without them, so commit ids from before then no longer match.
     Use only clones made after that: pushing or merging from an older one would bring the recordings back. GitHub's own copies of
     pull requests 1 to 52 still hold them until GitHub Support clears those.
   - The "Jurassic World Pixel Art Megapack" map sprites: no licence check is recorded.
   - README's first line still says the build "must not be shared or published".
2. **Balance.** PRs #24 to #27 have not been run together for long (only two 40-day runs). To watch, from the last 1,000-day
   test (7 islands, PR #26 without #25 and #27) against the plan's ranges: Dryosaurus low (mean 15, plan 60-140),
   Struthiomimus high (259, plan 20-60), T. rex high (60, plan 6-20). Utahraptor fell from 23 to 10 in PR #27's small
   test, which did not include PR #26. Whether curiosity and sociability pay their way is also open. In the wave 1 test
   Brachiosaurus rarely reached the highlands in the dry season.
   Appetite now falls with body size below radius 14 too (22 Dec 2026; "Appetite follows body size" in MECHANICS.md), tested only
   on 3 islands x 100 days: check it in the next long run.
   Behaviour fixes for coexistence (22 Dec 2026; "Living together without newcomers" in MECHANICS.md): with recolonisation off,
   1.9 species are lost per island in 500 days (was 6.6). With the 30-minute day it is 0.9 in the same
   time; short of Jon's 9 islands in 10: Deinonychus, Utahraptor, T. rex, Pachycephalosaurus. He wants T. rex to be a
   steady handful. T. rex now picks its fights (23 Dec 2026; "T. rex picks its fights" in MECHANICS.md) and lasts on 21 of
   24 islands (was 15). The same for the two raptors, and four versions of a warier Pachycephalosaurus, didn't clearly help
   and were left out. Raptor packs now bite big prey harder together
   (23 Dec 2026; "Raptor packs bite harder together"): no harm seen, Deinonychus lost on 4 of 24 (was 7, within chance). Watch Stegosaurus (lost on 4 of 24, was 1). Use about 24 islands to judge such changes; 8 mislead. Agreed follow-up: replace the fixed neighbour limits in `breeding_room` (`crowd_limit`) with things an
   animal can sense; simply removing them lets Troodon explode. Species that can't last may be switched off, keeping
   their art and code.
3. **Sounds.** Jon's generated sounds are in (24 Dec 2026; "Jon's own sounds" in MECHANICS.md). Clips without a use yet wait in `assets/sounds/unused` for
   life stories, small game and music. The stand-ins are gone: new sounds can be made with `tools/elevenlabs_sounds.py` (needs an ElevenLabs key).
   Transmissions to read (I; the game pauses) are built but none are written: the words go in `assets/transmissions.json`, in the form of `assets/transmissions_example.json`; how, in `src/spy_mail.rs`.
   The five shard recordings need his script first: the words go in `assets/shard_recordings.json`, the sounds in `assets/sounds` as `shard_recording_1.mp3` to `_5`.
4. **Phone performance check** before release, with 650-950 animals.
5. **Suggested next, for Jon to decide:** play and other calm-time behaviour, and young learning from their mothers.
6. **Tidying:** the branches of merged PRs, and `population-history` and `smoother-tails` (both already in main), can be
   deleted.

PR #14 (old soak notes) was closed on 22 Dec 2026: its results predate all three waves.

## Setting up a new Claude project
1. **GitHub access.** Connect GitHub to the Claude account, signed in as a user that can push to
   JonLim20/isla-mesozoica, and install the Claude GitHub App on the repo. A different GitHub user must be added as a
   collaborator first (repo Settings > Collaborators).
2. **Add this repo to the project.** The docs are in it, so they don't need uploading separately.
3. **Paste these as the project's instructions:**
   > Isla Mesozoica is my Rust/macroquad dinosaur ecosystem game in the repo JonLim20/isla-mesozoica.
   > Read CLAUDE.md and docs/HANDOVER.md in the repo before working. All three waves of the big update are already
   > built; don't rebuild them. After a change: update MECHANICS.md, mechanics.json and README.md, push a branch, open a
   > PR and merge it without asking; merging to main publishes to GitHub Pages. If the game changed, also update the
   > shared Isla Mesozoica artifact. Species must survive on their own merits: no minimum/maximum populations or rescue
   > rules. When I ask to discuss or plan, don't implement until I say so. Never use Claude-drawn dinosaur art; use my
   > sprite sheets. The sounds are my own too.
4. **First message:** ask Claude to read the docs, confirm it can build and run a short soak, and list the open items.
   Don't have two threads change the simulation at the same time: PRs #26 and #27 clashed that way.

## The play tracker
Asked for by Jon on 24 Dec 2026 as a temporary aid for studying how he plays The Spy's Tale; since 25 Dec 2026 a lasting part of the game, and
on by default. F8, or the button in the top right corner of the start and pause screens, switches it off and on; it stays as the player left it.
F8 during play marks a moment to look at. It records only in The Spy's Tale, and only watches (a test checks that the island comes out the same).
What the end screen shows (path, numbers, lives of the killed) doesn't come from it but from the `Journey` in `src/spy_end.rs`, which is always kept. `Report` in the same file is how the last run is kept (slot 7), so that its end screen can be opened again once the island is gone.
- **GitHub Pages, and anybody but the owner on claude.ai:** it stays in the browser until "Save the recording" (F9 on the start, pause and end screens) writes a file.
- **Claude's copy (claude.ai), for its owner:** the recording also goes by itself, every 15 seconds, to the page's own store, collection `plays`,
  which only the page's owner can read or write. Save what `db_query` gives to a file for the reader. Keep `db` and `downloads` in the page's declaration.
- **Desktop:** `isla_spy_track.jsonl` beside the save (it is only ever added to: delete it when it gets large).
- **How much is kept:** in a browser the last 8 million letters, about 3 hours of play with hunter killers (5 without); the oldest pieces go first. Each piece is stored under its own key.
- **Reading it:** `python3 tools/read_track.py <files> [--timeline] [--map out.png]`. To try the reader: `ISLA_TRACK=<file>` with `--spy-test run`.

**In the testing room it notes his hands too** (28 Dec 2026, to train a computer-controlled commando on Jon's fights): 20 times a second, a line
`hands` with, in `all`, `[r in ms, held, his x, his y, mouse x, mouse y, aim, hunter x, hunter y, hunter's heading]`, and with the commando in the room four more: his x, y, aim and health (the hunter's three are 0 if there is none). `foes` in the line `start` says whom he chose to fight. `held` is a sum: 1 up, 2 down, 4 left, 8 right,
16 sprint, 32 left button, 64 right button. Places are in tenths of a unit, the mouse is in units from him, angles in degrees; the last three are missing when no
hunter is alive. A note like the last one is left out, so the last one still holds. The `start` line has `"room": true`. Missions are recorded as before.

From The Living Island (where a lost run ends up) the "Save the play recording" button beside the time skips hands over the same file, if this browser holds one.

## Publishing on GitHub Pages
`.github/workflows/pages.yml` builds the browser version on every PR (as a check) and publishes it on every
merge to main (or by hand: Actions > "Browser build and GitHub Pages" > Run workflow). It is switched on and working. The
game is about 30 MB, well within Pages limits. The site is static; saves stay in each player's browser. Anyone with the
link can open it.

**If the repo is made private again:** GitHub only offers Pages for a private repo on a paid plan (Pro, Team or
Enterprise). On GitHub Free the site would go down, unless only the compiled game goes to a small public repo:
1. Create an empty **public** repo, e.g. `JonLim20/isla-mesozoica-play`.
2. Make a deploy key on your computer: `ssh-keygen -t ed25519 -C isla-pages -f isla_pages_key -N ""`
3. In the **public** repo: Settings > Deploy keys > Add: paste `isla_pages_key.pub`, tick "Allow write access".
4. In the **private** repo: Settings > Secrets and variables > Actions:
   - Secrets tab: new secret `PAGES_DEPLOY_KEY` = the contents of `isla_pages_key` (the private half).
   - Variables tab: new variable `PAGES_REPO` = `JonLim20/isla-mesozoica-play`.
   Then delete both key files from your computer.
5. Run the workflow once. It pushes the game to the public repo's `gh-pages` branch.
6. In the **public** repo: Settings > Pages > Source: Deploy from a branch > `gh-pages`, `/ (root)`.
   The game appears at `https://jonlim20.github.io/isla-mesozoica-play/`.

That route still publishes the voices inside `isla.wasm`, so it doesn't settle the licence question. GitHub doesn't allow
Pages as free hosting for a mainly commercial site; a free demo is fine, a store page (e.g. itch.io) suits selling.

Phone note: the phone view starts automatically on screens under 700 px. An installable offline version (PWA:
a manifest + service worker in `web/`) would be a small next step on top of Pages.
