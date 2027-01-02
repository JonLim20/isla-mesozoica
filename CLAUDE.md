# Working on Isla Mesozoica (notes for Claude)

Rust + macroquad dinosaur ecosystem simulation by Jon (Dr. Jonathan Lim, JTech) and team. It is the base for
a later "dino survivor game". Targets: desktop, browser (wasm), later phone (PWA / Android). Start with
`docs/HANDOVER.md` (status, open items). `docs/NEXT_UPDATE_PLAN.md` is the plan for the big ecosystem update;
all three of its waves are built, so don't build them again.

## Design rules (Jon's, keep to them)
- Species survive **on their own merits**: adaptations, habitat, diet, water needs, defences, behaviour.
  No artificial rules that keep a species alive, and **no species minimum or maximum populations**.
- Extinctions, booms and busts are acceptable results; this is a scientific enquiry. Tune adaptations, not
  outcomes. The only outside help is recolonisation from the sea, with an off switch (F7).
- Herbivores should be super efficient at browsing and should not starve unless critically wounded and
  unable to see or reach food in time.
- Breeding and behaviour should use what an animal can sense (its condition, its home range), not
  island-wide totals.
- When Jon asks to discuss or plan, don't implement until he says so.

## Workflow Jon wants after a change
1. Branch from main, make the change, keep `MECHANICS.md`, `mechanics.json` and `README.md` in step with it.
2. Test (below), push the branch, open a PR, and **merge it without asking** (his standing instruction).
   If a permission system blocks the merge, ask him once in a plain question naming the PR.
3. Merging to main publishes the browser build to GitHub Pages via `.github/workflows/pages.yml`. If the game itself
   changed, also update the shared Claude artifact "Isla Mesozoica" (`isla.wasm`, plus any changed `web/` files, and `web/music/*.mp3` as `music/...`).
4. Say plainly what was and wasn't tested (e.g. "not playtested in a live browser").

## Build and test
- Desktop: `cargo build --release` (Linux needs `libasound2-dev libgl1-mesa-dev libx11-dev libxi-dev`;
  `xvfb` for headless screenshots).
- Balance soak: `ISLA_SEED=<n> ./target/release/isla_mesozoica --soak <days>` (per-species SUMMARY at the
  end). Use several seeds; a day is now 30 minutes, so
  `--soak 12.5` covers the same time as the 500 old days of earlier tests (about 5 minutes a core).
- The Spy's Tale: `--spy-test rules|kit|arrow|smoke|stir|tree|walk|run|guns`; pictures with `ISLA_SPY=<scene>`. The dialogue is Jon's: never reword it.
- The commando of the testing room: `--spy-test commando` (`ISLA_PART=hunter|man|both`, `ISLA_TRIES`, `ISLA_SHOW=1`); pictures with `ISLA_SPY=test-room ISLA_FOES=commando ISLA_SECS=4`.
- The Poacher (testing room, "Be the Poacher"): `--spy-test poacher`; pictures with `ISLA_SPY=test-room ISLA_WHO=poacher ISLA_ZOOM=2.2 ISLA_AT=<seconds>` and `ISLA_KATA=1` or `ISLA_STROKE=0|1|2`, `ISLA_FACE=0-3`, `ISLA_PREY=1` three Deinonychus to be thrown back (`ISLA_FRAME=2`, or time goes on); the heavy blow with `ISLA_POSES=b0` to `b3`; all his poses on one picture with `ISLA_POSES=1 ISLA_ZOOM=1.55`, the kata with `ISLA_POSES=k0`, `k1`, `k2` and `ISLA_ZOOM=3`.
- The Poacher's Tale: `--spy-test eggs` (rules), `--spy-test egg-days` (eggs over `ISLA_DAYS` days, `ISLA_EGGS=off` without), `--spy-test betrayal` (from the handover to the boat), `--spy-test manhunt` (a stand-in who hides; `ISLA_LUCKY=1` nothing hurts him); pictures with `ISLA_SPY=contracts|egg|egg-play|egg-blood|quarry`, `ISLA_SPY=tale-<camp|eggs|drawn|run|hunt|guns|first|port|missed|signal|boat|map|wreck|wreck-boat>` (`ISLA_LINE=<n>`, `ISLA_SECS`), and other scenes with `ISLA_WHO=poacher`.
- **The Poacher's runs must stay readable after updates** (Jon): anything added to a saved struct gets `#[serde(default)]`, nothing saved is renamed or changes type. `cargo test --release keep::` opens an old run; never write `assets/test/poacher_run_2026_12_31.gz` anew.
- The battle room (many commandos against hunter killers): `--spy-test battle` (`ISLA_MEN`, `ISLA_HUNTERS` with those from afar, `ISLA_NEAR` of them at the portal, `ISLA_BEASTS=1`, `ISLA_PATROLS=1`, `ISLA_POACHER=1`, `ISLA_DUSK=1` from nightfall, `ISLA_WILD=0` without the 1,100 dinosaurs, `ISLA_RETURNS=1` a new Poacher after each, `ISLA_TRIES`, `ISLA_SMART=none|men|hunters|both`, `ISLA_SHOW=1`, `ISLA_GROUP=1` what four patrols do every 10 s; one `BATTLE {json}` line each); pictures with `ISLA_BATTLE=<seconds>` (`ISLA_CAMP=1` at a camp, `ISLA_HIM=1` at the Poacher, `2` at a new one, `ISLA_ISLAND=1 ISLA_ZOOM=0.054` all of the island).
- Hunter killers: `--spy-test hunters` (`ISLA_PART=0-8|10-30`), `hunt-sneak`, `hunt-trail`, `hunt-nights`, `hunt-pier`, `hunt-beasts`, `hunt-sim`, `hunt-decoy`, `hunt-film`, `hunt-room`, `hunt-fires`; many missions at once with `tools/hunt_sims.py`; `ISLA_KILLERS=off|1|2`. On main since 26 Dec 2026; the Tracking Test, the choice of none/one/two, the recording and the simulated players stay in for now (Jon).
- Wariness, warnings and grudges: `cargo test --release wary::`, `--spy-test standoff` (who warns the player); `ISLA_WARY=off|warn|grudge` (the last two with `--screenshot`), `ISLA_GRUDGE=off`.
- Wildfires: `--spy-test fire`, `--fire-test held|real|when|storms`; `ISLA_FIRES=off` leaves fires and storms out.
- Buildings: `--indoor-test move|herd|chase|siege|night|rain|den|vermin|temper|windows|pier|airport|portal|dither|waver`; `ISLA_AIRPORT=off` is the settlements before 25 Dec 2026; `ISLA_BUILDINGS=off` leaves them out, `ISLA_WINDOWS=off` only the windows.
- Screenshot: `ISLA_SEED=3 ISLA_UI=<mode> xvfb-run -a ./target/release/isla_mesozoica --screenshot out.png`
  (modes include menu, phone, phone-closed, phone-stats, confirm-new). Other env options are in README.md.
- Natural selection: `ISLA_LIVES=<file>` with `--soak` records every birth, clutch and death (`src/lives.rs`, only watches); `tools/selection_study.py <out dir> <files>` reads them.
- Terrain: `--terrain-stats <n>`, `--lake-stats <n>`, `--terrain-png <seed> file.png`, `ISLA_TERRAIN=classic`, `ISLA_LAKES=off` (islands before 25 Dec 2026).
- Browser: `./build_web.sh` (needs `rustup target add wasm32-unknown-unknown`), then
  `python3 -m http.server -d web 8000`. In Claude's cloud workspace the wasm target can't be downloaded, so
  run `sh tools/fetch_std_src.sh` then `ISLA_BUILD_STD=1 ./build_web.sh`. CI builds it normally.
- `mechanics.json` isn't JSON-lines: validate with `json.load` on the whole file.
- Bump `SAVE_VERSION` in `src/main.rs` when the save layout or map size changes.

## Code map
`src/sim.rs` (simulation, ~8.6k lines; `DAY_SECONDS` = 1800, slow upkeep every `BEAT` = 45 s), `src/sleep.rs` (body clocks, sleep need, beds, waking), `src/bonds.rs` (memory of individuals, attention and thought lines), `src/cries.rs` (distress cries and who answers them), `src/carrion.rs` (eating bodies they come upon, and their own kills; `ISLA_CARRION=off`), `src/temper.rs` (curiosity, sociability, nerve), `src/wary.rs` (eyeing, warning and bluffing neighbours, and why one comes near all the same), `src/grudge.rs` (animals that follow an enemy's trail in a rage; `spite.rs` is the same for the player), `src/spy.rs` (The Spy's Tale: the player in the simulation; without him it must change nothing), `src/spy_kit.rs` (his pack, crafting, fires, needs), `src/killer.rs` (hunter killers: the mind; `killer_sense.rs` what they notice, `killer_guess.rs` where they think he is, `spite.rs` ordinary dinosaurs that track him too, `killer_mood.rs` their temper and whims, `killer_fight.rs` what they do, `killer_nerve.rs` how it leaps and ducks (`ISLA_NERVE=off`), `killer_stalk.rs` vanishing, stalking and the last charge (`ISLA_STALK=off`), `killer_plays.rs` the patterns it switches between (`ISLA_PLAYS=off`), `killer_learns.rs` how it learns his smoke roll and where its last charge comes from (`ISLA_LEARNS=off`), `killer_choice.rs` whether it skirmishes or hunts him close (`ISLA_CHOICE=off`; `ISLA_STRONGER=off` is without it and with the older pulses), `killer_press.rs` how it goes after him when it loses him in a fight (`ISLA_PRESS=off`), `killer_green.rs` the green pulses (`ISLA_GREEN=off`), `killer_file.rs` the file on each: when it breaks a door, its diary for the recording, the end screen, `killer_ui.rs` how they look and Mission Control's messages about them (words in `assets/hunter_warning.json`), `killer_music.rs` which music plays, `killer_test.rs` checks and stand-in players; see `docs/HUNTER_KILLERS.md`), `src/killer_fire.rs` (what fire is to them), `src/wildfire.rs` (fires, storms, lightning, burns) and `src/wildfire_art.rs` (placeholder flames), `src/decoy.rs` (the Tracking Test), `src/test_room.rs` (the testing room), `src/poacher.rs` (the Poacher's machete: strokes, heavy blow, kata) and `src/poacher_ui.rs` (his pictures and the light of the blade: only draws), `src/poach.rs` (the Poacher's Tale: his body, pack, snares, meat, glowing eggs; all hangs on `Kit::bag`), `src/poach_ui.rs` (how it looks, the contract page), `src/quarry.rs` (the animal he marks with E, and its tracks: only watches) and `src/quarry_ui.rs`, `src/betrayal.rs` (the rest of the tale: the camp, the handover, the manhunt with him as one of the squad, dropped guns, Sarah's calls, the boat) and `src/betray_ui.rs` (how that looks; words in `assets/poacher_dialogue.json`, of which the handover is Jon's: never reword it), `src/keep.rs` (his save), `src/commando.rs` (the commando in it, who fights like Jon), `src/squad.rs` (many commandos at once: the battle room), `src/patrol.rs` (their groups: tracking the player, sleep, grenades, panic), `src/relief.rs` (new patrols and hunters when there are few), `src/ambush.rs` (raptors after patrols), `src/killer_tracks.rs` (a hunter's mind for tracking, lent to them), `src/killer_pack.rs` (hunters against many men), `src/battle_ui.rs` (its screen), `src/spy_doors.rs` (doors and barricades), `src/spy_smoke.rs` (windows, smoke in rooms, smells getting out), `src/spy_stir.rs` (noises outside that half wake him: only sets the pace), `src/spy_tree.rs` (the siege under a tree he is up), `src/spy_ui.rs` (choice of modes, dialogue, screens, saving a run), `src/spy_tips.rs` (tips that come up when needed: only watch), `src/spy_mail.rs` (transmissions to read, the game paused; Jon writes them in `assets/transmissions.json`, empty so far) and `src/spy_test.rs`, `src/spy_pad.rs` (Dr Yang's info pad: the guide before he lands, and with H; `assets/spy_pad.json`, and `assets/spy_pad_hunters.json`, his message that comes with the first shard, of which what Dr Yang says and the questions are Jon's: never reword them; its pictures come from `tools/pad_shots.py` and `src/spy_shots.rs`; keep its cards true when a control or rule changes), `src/spy_end.rs` (end screen: his path, the run in numbers, the lives of the animals he killed or hurt; the last run can be opened again: only watches), `src/track.rs` (the play tracker, on by default: records runs, to be saved to a file; read with `tools/read_track.py`, see HANDOVER), `src/indoors.rs` (buildings: walls, ways through doors, shelter, safe rooms, favourite places; `src/indoors_test.rs` checks them), `src/ruins.rs` (settlement generator), `src/ruins_art.rs` (placeholder building art), `src/stories.rs` (life stories: only watch, must never change the simulation; `ISLA_STORIES=1` with `--soak` prints them) and `src/stories_ui.rs` (their pages and notices), `src/species.rs` (species table),
`src/render.rs` (drawing, UI, phone view, `draw_tail`), `src/hurt.rs` (how injuries look: only draws), `src/harm.rs` (what gave an animal each injury, for its card: only watches), `src/terrain.rs` (island generator),
`src/main.rs` (app, saves, CLI options), `src/audio.rs` (what plays when), `src/spatial.rs` (how distance, side and walls change a sound, and the desktop mixer; the browser's is `Ears` in `web/index.html`), `src/parts.rs` + `assets/sprites/dino_parts*.png/.txt`
(dinosaur parts sheets: rows are species, 20 parts per row; Utahraptor has its own sheet),
`src/history.rs` (J window), `web/index.html` (page, IndexedDB save hooks).

## Art rules
- New dinosaurs use **Jon's own sprite sheet** (`assets/sprites/source/new_species_parts.png`). Never use
  Claude-drawn dinosaur parts. Keep to the tail fix described in docs/NEXT_UPDATE_PLAN.md section 8.
- The hunter killers are Jon's sprites too: `tools/cut_hunter_parts.py` cuts `assets/sprites/source/hunter_killer_parts.png` and makes the light of their green lamps. The painting of one on the end screen is Jon's as well (`source/hunter_killer_art.jpg`, saved again smaller as `assets/sprites/hunter_art.jpg`).
- The spy's walking frames are built from Jon's stills by `tools/walk_frames.py`; run it again if `assets/sprites/spy.png` changes. His upper bodies with the revolver, scanner and machete come from Jon's action sheet by `tools/arm_frames.py`, those with the bow and the River Reeds from his bow and reeds sheets by `tools/bow_frames.py`. `tools/prone_frames.py` puts the lying poses together from those finished sheets, and mends the revolver with the scanner seen from the side: run it after any of the others.
- His parachute landing and the three ways he lies dead are cut from Jon's sheet (`source/spy_fall_parts.png`) by `tools/fall_frames.py`. The sheet's fourth death, tangled in the parachute, is not to be used (Jon).
- The commandos are Jon's sprites (`source/commando.png`): `tools/commando_frames.py` builds all their pictures (walking, revolver, machete, lying, 15 ways to lie dead); `ISLA_BATTLE=60 ISLA_MEN=24 ISLA_POSES=1 ISLA_ZOOM=2.6` shows them. They have no bow (Jon); the parachute on the sheet is cut by `tools/cut_chute.py`.
- The Poacher is Jon's too (`source/poacher.png`, `source/poacher_concept.png`): `tools/poacher_moves.py` builds his walking, running, crouching, lying and crawling (a jointed figure, `poacher_rig.py`; parts in `poacher_cut.py`), then `tools/poacher_frames.py` the rest. His machete strokes and kata are as Jon wants them: leave them (the light and dust of the third, the knockback, were made bigger for Jon on 31 Dec 2026: `draw_blow`). His rifle and revolver must be the spy's (`spy_ui.png`), not the ones on his sheet (Jon).
- The broken portal is cut from Jon's picture (`assets/sprites/source/portal.jpg`, which also has the repaired one, for when the Poacher has his last egg) by `tools/cut_portal.py`; the game turns the vortex (`src/ruins_art.rs`). `ISLA_SPY=portal|portal-behind|portal-map ISLA_WHO=poacher ISLA_ZOOM=4` shows it at work (`ISLA_SECS` after it came to life).
- The flint nodules lying about are Jon's: `tools/cut_flint.py` cuts the first four rows of `source/flint.jpg` (Jon: only those four); `ISLA_SPY=flint` shows them.
- Small game (lizards, mammals, frogs, insects and their homes) uses Claude-drawn art to the spec in the plan.
- Sounds are Jon's own generated recordings, named as in his sound list. Ones without a use yet are in `assets/sounds/unused`: move a file
  up a folder and play it with `Audio::cue` (or `cue_at` for a place in the world) when its feature is built, and add it to `wanted()` in `src/audio.rs`.

## Cloud-workspace quirks seen so far
- `gh pr create` has failed; use `gh api repos/JonLim20/isla-mesozoica/pulls -f title=... -f head=<branch>
  -f base=main -F body=@body.md`, and merge with
  `gh api -X PUT repos/JonLim20/isla-mesozoica/pulls/<n>/merge -f merge_method=squash`.
- From a shallow clone push with `git -c push.negotiate=true push -u origin <branch>`.
