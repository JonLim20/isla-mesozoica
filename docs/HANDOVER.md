# Isla Mesozoica handover (21 Dec 2026)

For carrying on development from a different Claude account. Everything a new Claude session needs is in
this repo: this file, `CLAUDE.md` (rules and commands, loaded automatically by Claude Code),
`docs/NEXT_UPDATE_PLAN.md` (the agreed next phase) and `docs/SOUND_PLAN.md` (sound design).

## Where things are

| Thing | Where | Notes |
|---|---|---|
| Code | github.com/JonLim20/isla-mesozoica (public), branch `main` | Last merged: wave 3 of the next update (after wave 1, PR #18, and wave 2, PR #20) |
| Rules of the simulation | `MECHANICS.md`, `mechanics.json` | Kept in step with every code change |
| Next phase plan | `docs/NEXT_UPDATE_PLAN.md` | Agreed 20 Dec 2026; wave 1 built 21 Dec 2026 (PR #18) |
| Sound plan | `docs/SOUND_PLAN.md` | Export of the "Isla Mesozoica sound plan" doc |
| Browser build | `web/` + `./build_web.sh`; published by `.github/workflows/pages.yml` | See "Publishing on GitHub Pages" |
| Old shared build | Claude artifact "Isla Mesozoica" on the old account (org-visible) | The new account can't update it; GitHub Pages replaces it |

## State of the game today
- 19 species: Brachiosaurus, Parasaurolophus, Ankylosaurus, Dryosaurus, Psittacosaurus, Oviraptor, Troodon,
  Velociraptor, Deinonychus, Utahraptor, T. rex, Baryonyx, wave 2's Triceratops, Protoceratops,
  Struthiomimus and Deinosuchus, and wave 3's Stegosaurus, Pachycephalosaurus and Carnotaurus. 442 at the start. Aggressive herd plant-eaters break away from their herds
  (Jon's rule, 21 Dec 2026).
- Who hunts, fears and gives way to whom follows from each kind's natural fearsomeness and body mass (`Creature::might`,
  Jon's rule, 22 Dec 2026), never from rules naming a species. Set them in `src/species.rs`.
- Animals remember individuals and show what they are thinking (22 Dec 2026): `src/bonds.rs`, "Remembering each
  other, and visible thought" in MECHANICS.md. 
- Heritable temperament (22 Dec 2026): `src/temper.rs`, "Temperament" in MECHANICS.md. Tested only on 4 islands x 100
  days: whether curiosity and sociability pay their way, and why Utahraptor fell, need a longer run. Suggested next,
  for Jon to decide: play and other calm-time behaviour, and young learning from their mothers.
- Island 26450 x 18600 (50% more area than the original), a new shape per seed (natural generator), rain ponds.
- No species minimums anywhere (PR #13). Fights to the death, herbivore browsing balance, 3-day carcass decay,
  danger memory, sneaking and ambush, phone view (species list, day skips, stats card, Reset island).
- Balance after the bigger island + no minimums: Psittacosaurus died out on 2 of 8 test islands, Oviraptor on
  1 (PR #14 notes). That is expected to change with the next phase (local breeding checks, recolonisation).

## The next phase (summary; full detail in docs/NEXT_UPDATE_PLAN.md)
Three waves, with a population test after each:
1. **Wave 1, today's 12 species:** new plant kinds, more plains ponds, species-specific water needs and
   habitat use, risky drinking spots, the small-game layer, recolonisation from the sea (5 newcomer pairs,
   one beach, logged, off switch), and replacing the four island-wide breeding checks with local ones.
2. **Wave 2:** Triceratops, Protoceratops, Struthiomimus, Deinosuchus.
3. **Wave 3:** Stegosaurus, Carnotaurus, Pachycephalosaurus (built 21 Dec 2026; results in MECHANICS.md).

## Open items to sort out first
1. Done (21 Dec 2026): Jon's new dinosaur sprite sheet is in the repo at
   `assets/sprites/source/new_species_parts.png`; wave 2 uses it (cut by `tools/cut_new_parts.py` into
   `assets/sprites/dino_parts_new.png`, which already holds the wave 3 rows too).
2. Done (21 Dec 2026): the original small-game art (Jon had a copy) is in `assets/sprites/` and used in wave 1.
3. **PR #14** (MECHANICS.md soak notes for the bigger island) is still open. Merge or close it.
4. **README's first line** says the build "must not be shared or published". You said earlier to ignore it,
   but it is still there; decide before the game goes public (see the licence note below).
5. **Sound plan follow-ups:** T. rex closed-mouth booms vs a dramatic roar is unanswered. Two fixes were
   offered and not done: predators growl every 2-4 s even while stalking, and kills play the prey's voice.
6. Many merged branches are still on GitHub; they can be deleted.
7. Before release: phone performance check with 650-950 animals.
8. **Wave 1 balance follow-up** (1,000-day results in MECHANICS.md): Parasaurolophus and Psittacosaurus boom
   past their plan ranges, hunters follow, and Dryosaurus is squeezed to 10-20 on most islands (recolonised on
   11 of 16). Brachiosaurus rarely reach the highlands in the dry season. Tune before or with wave 2.
9. **GitHub Pages**: the repo is private on a free plan, so Pages has to be switched on by hand (route A or B
   in the publishing notes); Jon asked for it on 21 Dec 2026.

## Setting up the other Claude account
1. **GitHub access.** In the new account, connect GitHub when Claude asks (or in its connector settings),
   signed in as a GitHub user that can push to JonLim20/isla-mesozoica. If that account uses a different
   GitHub user, add that user as a collaborator first (repo Settings > Collaborators).
2. **Make a Project** (e.g. "dino game") and add `docs/HANDOVER.md`, `docs/NEXT_UPDATE_PLAN.md` and
   `docs/SOUND_PLAN.md` as project files, plus your new dinosaur sprite sheet.
3. **Paste these as the project's instructions** (they replace what the old account remembered):
   > Isla Mesozoica is my Rust/macroquad dinosaur ecosystem game in the private repo JonLim20/isla-mesozoica.
   > Read CLAUDE.md and docs/HANDOVER.md in the repo before working. After a change: update MECHANICS.md,
   > mechanics.json and README.md, push a branch, open a PR and merge it without asking; merging to main
   > publishes to GitHub Pages. Species must survive on their own merits: no minimum/maximum populations or
   > rescue rules. When I ask to discuss or plan, don't implement until I say so. Never use Claude-drawn
   > dinosaur art; use my sprite sheets. The Ririsaurus sounds are placeholders.
4. **First message** (a starter prompt is in the handover pack): ask Claude to clone the repo, read the docs,
   confirm it can build and run a short soak, then start wave 1.

## Publishing on GitHub Pages
`.github/workflows/pages.yml` builds the browser version on every PR (as a check) and publishes it on every
merge to main (or by hand: Actions > "Browser build and GitHub Pages" > Run workflow). The game is about
28 MB, well within Pages limits. The site is static; saves stay in each player's browser.

GitHub only offers Pages for a **private** repo on a paid plan (Pro, Team or Enterprise). Pick one route:

**Route A: GitHub Pro (or make the repo public).** One step:
1. Repo Settings > Pages > Build and deployment > Source: **GitHub Actions**.
2. Run the workflow (or merge any PR). The game appears at `https://jonlim20.github.io/isla-mesozoica/`.

**Route B: stay on GitHub Free, keep the code private.** Only the compiled game goes to a small public repo:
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

**Before it goes public, check:**
- A Pages site is public to anyone with the link (no password option on Free/Pro). You said earlier the game
  isn't going live yet.
- The dinosaur voices (Riria / Ririsaurus) allow commercial and personal use but say **"do not
  redistribute"**. They are built into `isla.wasm`, so a public page arguably redistributes them. Check the
  terms in `Ririsaurus_Asset_USAGE.txt`, or swap them first (they are placeholders anyway).
- Check the licence of the "Jurassic World Pixel Art Megapack" map sprites the same way.
- GitHub doesn't allow Pages as free hosting for a mainly commercial site; a free demo is fine, a store
  page (e.g. itch.io) suits selling.

Phone note: the phone view starts automatically on screens under 700 px. An installable offline version (PWA:
a manifest + service worker in `web/`) would be a small next step on top of Pages.
