# Isla Mesozoica handover (21 Dec 2026)

For carrying on development from a different Claude account. Everything a new Claude session needs is in
this repo: this file, `CLAUDE.md` (rules and commands, loaded automatically by Claude Code),
`docs/NEXT_UPDATE_PLAN.md` (the agreed next phase) and `docs/SOUND_PLAN.md` (sound design).

## Where things are

| Thing | Where | Notes |
|---|---|---|
| Code | github.com/JonLim20/isla-mesozoica (private), branch `main` | Last merged: PR #16 (F5 warning, Reset island) |
| Rules of the simulation | `MECHANICS.md`, `mechanics.json` | Kept in step with every code change |
| Next phase plan | `docs/NEXT_UPDATE_PLAN.md` | Agreed 20 Dec 2026, nothing built yet |
| Sound plan | `docs/SOUND_PLAN.md` | Export of the "Isla Mesozoica sound plan" doc |
| Browser build | `web/` + `./build_web.sh`; published by `.github/workflows/pages.yml` | See "Publishing on GitHub Pages" |
| Old shared build | Claude artifact "Isla Mesozoica" on the old account (org-visible) | The new account can't update it; GitHub Pages replaces it |

## State of the game today
- 12 species: Brachiosaurus, Parasaurolophus, Ankylosaurus, Dryosaurus, Psittacosaurus, Oviraptor, Troodon,
  Velociraptor, Deinonychus, Utahraptor, T. rex, Baryonyx. 312 at the start.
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
3. **Wave 3:** Stegosaurus, Carnotaurus, Pachycephalosaurus.

## Open items to sort out first
1. **Jon's new dinosaur sprite sheet** (1344x756, 7 species, heads/torsos/tails) is **not in the repo**.
   Upload it to the new chat or commit it (e.g. `assets/sprites/source/new_species_parts.png`) before wave 2.
2. **Claude's small-game art** (`small_game_animals.png`, `small_game_homes.png`) was never committed and
   the workspace it lived in has expired. If you downloaded it, add it to the repo; otherwise ask Claude to
   redraw it to the spec in the plan (section 4) during wave 1.
3. **PR #14** (MECHANICS.md soak notes for the bigger island) is still open. Merge or close it.
4. **README's first line** says the build "must not be shared or published". You said earlier to ignore it,
   but it is still there; decide before the game goes public (see the licence note below).
5. **Sound plan follow-ups:** T. rex closed-mouth booms vs a dramatic roar is unanswered. Two fixes were
   offered and not done: predators growl every 2-4 s even while stalking, and kills play the prey's voice.
6. Many merged branches are still on GitHub; they can be deleted.
7. Before release: phone performance check with 650-950 animals.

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
