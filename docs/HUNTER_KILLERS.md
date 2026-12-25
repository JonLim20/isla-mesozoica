# The hunter killers (The Spy's Tale)

Asked for by Jon on 25 Dec 2026. **On the branch `claude/project-thread-8snunl` only: Jon said not to put it on `main` yet.** Don't
merge it, and don't publish it over the shared build, until he says so. Everything needed to carry on from another account is here.

The branch started from `788e01a`. `main` has since had six more pull requests (#81, #83 to #87, the last of them the airport town). Bringing them together needs a merge with
conflicts in `mechanics.json`, `src/spy.rs`, `src/spy_kit.rs`, `src/spy_tips.rs` and `src/spy_ui.rs`, and then all the checks below again.

Numbers marked * are Jon's. All others are first values, tuned with the simulations below, for him to change after playing.

## What they are

Two* evolved Deinonychus* with cybernetics and a pulse rifle on their backs*. They exist only in a mission or in the Tracking Test. Their one
purpose is to find the spy and kill him*, but each puts its own survival first*. They are loners, not a pack*.

They are never told where he is, except at the moment he takes a shard*. Everything else they work out from clues. In the code only one
function, `hunt_senses`, may look at the spy; the part that decides (`hunt_thinks`) runs with him taken out of the world, and a test
checks that they walk exactly the same way wherever he is, as long as he leaves no clue.

## Where the code is

| File | What it holds |
|---|---|
| `src/killer.rs` | The mind: clues, footprints, guesses, plans, finding the way, trail cams, talking to Deinonychus, sleep |
| `src/killer_fight.rs` | Rifle, teeth, grenades, flares, shock traps, yell, armour, eating, hunting, rivals, breaking off |
| `src/killer_ui.rs` | How it all looks (Jon's sprites and their green light; what they carry is placeholders), and the Tracking Test's screen |
| `tools/cut_hunter_parts.py` | Cuts Jon's sheet of them into `assets/sprites/hunter_killer.png` and works out the light of the green lamps |
| `src/decoy.rs` | The Tracking Test: the decoy who walks the island |
| `src/killer_test.rs` | The checks and the stand-in players |
| `tools/hunt_sims.py` | Plays many missions at once and sums them up |

`src/killer.rs` and `src/decoy.rs` are child modules of `src/spy.rs`; `killer_fight.rs` is a child of `killer.rs`. Every number is a named constant
at the top of its file, with a comment. The rest of the game touches them in few places: search for `hunt_`, `killer` and `decoy`.

`World::hunt` (a `Hunt`) is all of it: the two `Killer`s, footprints, cams, what is in the air (`Show`) and the count of what happened (`Tally`).
The hunters' bodies are ordinary `Creature`s of kind Deinonychus whose ids are in `World::killer_ids`. They are not counted among the
animals, and `update_creature` leaves them alone. Without a mission `hunt` is empty and no random number is drawn, so The Living Island
plays out exactly as before.

Each step runs in this order (`World::hunt_step`): the spy leaves prints; the hunters sense; they think, with him taken out; they act.

## How one looks, and its size

- **Jon's sprites*** (25 Dec 2026): four heads, four bodies and four tails, in `assets/sprites/source/hunter_killer_parts.png`. `tools/cut_hunter_parts.py` cuts them at half
  size into `assets/sprites/hunter_killer.png` (row 19 of the parts sheets), and `draw_parts_body` in `src/render.rs` puts them together like any other dinosaur. Each hunter has its own
  mix of head, body and tail for the mission (`killer_ui::new_frame`); two on one island never share a part. The tail isn't stretched to the hips like other tails (`TAIL_WIDE`).
- **The green lamps glow***: row 20 of the same sheet is the light alone, made from the green pixels of the sprites, and is laid over head and body where they were drawn
  (`killer_ui::glow`). It pulses slowly, is dim in their sleep, and flares up while the rifle charges. By night it is drawn again above the dark, so a hunter in his sight is easier to see
  then. It never shows one that is out of his sight. The aiming line and the pulse are still red, so that they stand out on the grass.
- **Slightly bigger than a Utahraptor***: `SIZE` 1.35, a radius of 13.5 (the biggest Utahraptor has 13), drawn a little over that (`DRAWN`, `TAIL_LONG`). It was 11.6 before.
- **Able to get into every building***: a Utahraptor fits only about two thirds of them, so a hunter makes itself narrow between walls (`SQUEEZES`: 6 to each side). On islands 1 to 7 and 11 it can get into
  1,374 of the 1,375 buildings that stand open; before the last one a neighbouring house leaves a gap of 10. Its guns may brush through the wall beside a narrow door.

## How one finds him

**Guesses.** Each hunter keeps 240 guesses of where he may be, which walk about as he might. A clue moves a share of them to where it
points; looking at a place and not seeing him removes those there. It goes where they are thickest, weighed against how far that is and where the other
hunter is. So the longer it goes without news, the wider it searches.

| Clue | What it says |
|---|---|
| Sees him | 430 far by day, about half in the dark. Walls, rocks, plants, hills and smoke hide him; so do crouching and lying down. It takes a moment to be sure |
| A shard is taken* | His exact place, to both |
| Gunshot* | Heard up to 7,000 away, the further off the vaguer |
| Other noise | Footsteps, doors, smashing: 1.5 times as well as an animal hears |
| Footprints* | One every 45 on ground that takes them; read within 60. The direction is read right 4 times in 5 |
| Blood | Where he bleeds, on any ground |
| Wounded* and dead animals | Bullet wounds say he was somewhere near |
| Deinonychus* | One that has seen him in the last 6 hours tells where and when. The blue laser* that keeps the peace shows for 2.6 s and can give the hunter away |
| Trail cam | It saw or heard him, or somebody switched it off* |
| Fire, barricade | Smoke from a fire; a door blocked from inside |
| The other's call* | When one meets him it calls every few seconds, and the other knows where he is for as long as the first can see him |

**The two of them*.** While they look for him they keep 3,500 apart (`APART`), eight times as far as either can see. Each knows where the other is. When both
want the same ground, the one on his heels, or else the one nearer to the last sign of him, goes there; the other leaves it, and waits where he may come out. So a
shard taken brings one, while the other covers the country round it. When one meets him the other closes in*, however far off it is. When the one loses him, so has
the other*: both then have only the place where he was last seen, and a minute later (`JOINS`) they part again.

**Footprints.** Mud and sand hold them 600 s, grass 240 s; rain wears them out three times as fast. Crouching halves that and
sprinting doubles it. **Roads*, paving, floors, rock, the Highlands and water take none.** A hunter follows a trail at 55 against his walk of 45, so
it gains slowly, and it loses the trail at a road or a stream and has to cast about.

**Buildings*.** If its guesses are thick in a building it goes to the door, listens, and searches it room by room.
A barricaded door it breaks, or it throws a grenade through a window.

**Trail cams*.** At most five each*, seldom put out, by settlements and where it lost him. One turns once in 20 s, sees 200 and
hears 80. He can switch one off from behind in 2 seconds* (E). Its owner comes to look*.

## How one fights him

- **Pulse rifle***: it stands still for 1.5 s*, with a rising sound and a red line. The line follows him for 1.2 s and then stays where it
  is: a turn or a roll then takes him out of it. 50 damage*. The burn doesn't bleed.
- After a miss it moves for 5 to 8 s before the next.
- **It strikes and slips off.** Once one has hurt him, both hold back for 2 to 3 minutes: they get out of his sight, eat or lie low, and then have to find
  him again (unless he comes within 90). One that took 42 damage in a fight, or got nowhere in 30 s, goes for 75 to 130 s. That is what makes a
  meeting survivable. So he can drive one off with a few good shots, but killing it costs most of what he carries.
- It doesn't run at a gun*: it goes round to where he isn't pointing. It comes in with its teeth (25) only if he is very near, reloading, bandaging,
  asleep or badly hurt.
- **Shock trap***: dropped when it skirmishes with him. It blinks, arms in 1.2 s, holds him 1.4 s and does 10. A thrown stone or an arrow sets it off. Two, each back after 3 hours.
- **Flare***: by night, over where it thinks he is. 350 across each way, 15 s. It shows him, but shows him the hunter too.
- **Grenades***: three*, one back every 6 hours*, for rooms. They beep for 2.5 s first. 42 at the middle, less further out.
- It is very vocal*: a loud call when it finds him, and more every few seconds of the fight.
- **It has 300 health*** and plates: a shot from in front does 25%, from elsewhere 40%, and in full while it charges the rifle, eats, sleeps or
  is stunned, or on a critical. No shot does more than 60. So it takes 10 shots of the revolver in front or 7 from behind, 27 or 17 of the rifle, and
  at least 5 or 7 in the moments it is open. Smoke stuns it as it does the big hunters.
- At 45% health it breaks off*, runs, finds or kills something to eat, heals, and comes back.

## The rest of its life

- **Hunger**: that of any Deinonychus*. It eats and hunts when it has no fresh news of him, never in the middle of a fight with him*.
- **Healing***: from a body, 13 health a second and its wounds with it, until it is whole.
- **Sleep**: 3 hours a day*.
- **Hunting**: anything* but Deinonychus and the hidden Deinosuchus. With its teeth it beats a Carnotaurus* and loses to a T. rex* and a Brachiosaurus*.
- **The rifle on animals**: 50* and a stun of 2 s*, and it fires every 1.5 s, so a T. rex on its own is held for good*. Each shot is heard 2,600 away and
  draws curious dinosaurs*.
- **The yell***: reaches 4,171 (a ninth of the map*). Parasaurolophus and Utahraptor size and smaller run*. Used to clear a body it wants, at most every 170 s.
- **Rivals***: a T. rex or Carnotaurus that sees one fighting within 900 may take it for a rival and attack it: 55% likely at middling
  Aggression, 9 points more or less for each point of Aggression.
- **Deinonychus***: neither ever attacks the other.

## Trying it

- The first screen has **Hunter killers: none / one / two** for the next mission, and **Tracking Test** (or key 4).
- **Tracking Test***: The Living Island with a decoy who walks long ways from settlement to settlement. He can't be hurt and other
  animals ignore him; the hunters hunt him, and Deinonychus can still tell on him. Buttons: *He finds a shard*, *Make him sleep* (1, 3, 5 or 7
  hours) and *Wake*, *Move him far away*, *1 hunter / 2 hunters*, and *Their minds*, which draws each one's guesses (dots), last clue (ring) and goal (line).
  "Would have killed him" counts how often he would have died; he is then moved far away and it begins again. The usual speeds and time skips work. An
  island with a decoy on it can't be saved.
- `ISLA_KILLERS=off|1|2` sets how many for any run. `ISLA_SPY=hunter|hunter-night|hunter-peace|hunter-gear|hunter-door` with `--screenshot` shows them
  (`ISLA_FRAME=15` catches the rifle charging, `ISLA_HOUR=1` makes it night);
  `ISLA_TRACK=<minutes>` with `--screenshot` shows the Tracking Test. `ISLA_LINEUP=<zoom>` shows all four hunters in a row beside the raptors (`ISLA_HOUR`, `ISLA_SPOT=<n>` for another place).

## Checking it

```
ISLA_SEED=3 ./target/release/isla_mesozoica --spy-test hunters          # the rules; ISLA_PART=0-8 or 10 runs one part
ISLA_SEED=3 ISLA_PLAYER=careful ./target/release/isla_mesozoica --spy-test hunt-sim     # one mission by a stand-in
ISLA_SEED=3 ISLA_MINUTES=30 ./target/release/isla_mesozoica --spy-test hunt-decoy       # the Tracking Test without a window
python3 tools/hunt_sims.py runs --seeds 1-24 --styles careful,ordinary --hunters off,1,2 --out runs.jsonl
python3 tools/hunt_sims.py paths recording.json --tries 3 --hunters 1,2  # a player's own recorded routes
python3 tools/hunt_sims.py runs --spared --seeds 1-8 --hunters 1,2       # other animals leave him alone (ISLA_SPARED=on)
python3 tools/hunt_sims.py sum runs.jsonl
python3 tools/read_track.py recording.json                               # a real run: what the hunters did, minute by minute
```

The stand-in players (`Style` in `killer_test.rs`) react only to what a player could see or hear. *Careful* keeps to roads, hides and shoots only
when cornered; *ordinary* shoots back and dodges some pulses; *fighter* goes for them; *oblivious* does nothing about them.
A recording made with the play tracker is private to whoever played it: keep it out of the repository.

## What the simulations showed (25 Dec 2026)

A stand-in player walks to the five shards and waits for the lift. He reacts only to what he could see or hear, but he never crafts, eats or picks up ammunition,
sometimes gets stuck, and is a poorer player than a person. **So compare the rows with each other and don't read them as how hard the game is.** Few missions
stand behind each row, so small differences mean nothing.

**The whole game, 8 islands, a careful and an ordinary player on each (16 missions a row)**

| | No hunters | One hunter | Two hunters |
|---|---|---|---|
| Got away | 5 | 1 | 0 |
| Died | 5 | 15 | 14 |
| of these by a hunter's own weapons | - | 1 | 1 |
| Stand-in got stuck | 6 | 0 | 2 |
| Middle length of a mission | 44 min | 32 min | 24 min |
| First met one after (middle) | - | 14.5 min | 11.6 min |
| Never met one | - | 4 | 1 |
| Meetings an hour | - | 5.8 | 6.6 |
| Health lost to them an hour | - | 111 | 144 |

**Only the hunters dangerous (`--spared`), 4 islands, both players (8 missions a row)**

| | One hunter | Two hunters |
|---|---|---|
| Got away | 6 | 2 |
| Died | 0 | 4 |
| Stand-in got stuck | 2 | 2 |
| Health lost to them an hour | 60 | 138 |

**At their new size** (later on 25 Dec 2026: bigger than a Utahraptor and able to get into every building). The same 4 islands and players, other animals leaving him alone. The other
tables on this page are from before it; the whole game has not been run again.

| | One hunter | Two hunters |
|---|---|---|
| Got away | 4 of 8 (was 6) | 2 of 8 (was 2) |
| Died | 3 (was 0) | 4 (was 4) |
| Health lost to them an hour | 108 (was 60) | 155 (was 138) |
| Bites | 14 (was 4) | 14 (was 10) |

So one hunter looks deadlier than before, two about the same. Two of the three deaths to one hunter were by grenade. Likely reasons, not tested one by one: small houses no longer keep it out, and its
bite reaches 2 further. If that is too much, `SQUEEZES` and the 14 in `killer_fight.rs` (how near it must be to bite) are the first to try.

- **One or two?** One hunter by itself is survivable. Two are about twice as dangerous, and with the ordinary dinosaurs on top the stand-in never got away. The hunters seldom
  kill him themselves: they wound him, use up his ammunition and draw others, and an ordinary dinosaur finishes him. Whether one or two is more *fun* no
  simulation can say: Jon has to play both.
- **Along Jon's own recorded routes** (5 missions, once with one and once with two; the stand-in walks his steps and shoots back): one hunter never found him in 3 of 5 and
  killed him once; two missed him in 1 of 5 and killed him twice.
- **Other animals.** Each hunter kills about 8 in a mission, a little under half of them to eat; the rest are in its way or come for it. That takes a sixth of its time. In the last
  29 missions with two hunters, 3 of the 58 were killed by a T. rex or a Carnotaurus.
- **Scenes that came about by themselves:** a T. rex and a Carnotaurus coming for a hunter in the middle of its fight with him, and biting it; pulses meant for him hitting an
  Ankylosaurus, a T. rex, a Utahraptor and a Carnotaurus; Utahraptors and Velociraptors drawn by the noise finishing him; hunters killed by a Triceratops, a Deinosuchus and a Brachiosaurus they had taken on.
- **Keeping apart:** while both looked for him they were nearly 3,000 or more apart 93% of the time.
- **Tuning that came of this:** at first nobody got away. Hence the strike and the slipping off, the pause both take after hurting him, and no two charging at once. Along Jon's
  routes one was often shot dead at the first meeting, with as few as 7 bullets, so the plates were made much stronger (none has been shot dead since).
- **Its new size stopped it sleeping** at first: it won't sleep with a big meat-eater within 500, and it had become one itself. Part 6 of the checks caught it.
- **Two mistakes found and put right:** a hungry hunter could pick him as prey from 1,100 away without having seen him (part 0 now checks this hungry as well); and
  letters flickered for a frame in the browser.

The one-hunter rows were run just before the rule about keeping apart, which does nothing with one hunter (a mission run again came out the same).

**Not tested:** nobody has played it yet. The browser version was only started (a mission and the Tracking Test, in Chromium; with Jon's sprites only the Tracking Test); it hasn't been run on a phone, with sound, or for long.
How much the hunters slow the game was not measured by itself; the simulated missions with them ran no slower than those without.

**If it is too hard or too easy**, change these first: `LULL_HIT` and `LULL` (how long they keep off), `APART` and `JOINS` (when the second one comes), `PLATES`, `BACK` and `WORST` (how hard to
kill), `EYES` and `HEARS_GUNS`. A recording of a real run, read with `tools/read_track.py`, is worth more than any of the tables above.

## Art and sounds still to be made (for Jon)

The hunter itself is Jon's own art since 25 Dec 2026. Everything it carries or leaves is still a placeholder, simple shapes drawn in code.

### Pictures
Seen from above like the rest of the island, transparent background (PNG), light from the top left, in the style of `new_species_parts.png`.

| # | Picture | What it should show |
|---|---|---|
| 1 | ~~Hunter killer, parts sheet~~ | **Done** (25 Dec 2026) |
| 2 | ~~Pulse rifle for its back~~ | **Done**: it is part of the bodies |
| 3 | Damaged hunter killer (if you like) | The same row with plates torn off and sparks, for when it is under half health |
| 4 | Trail cam | A small camera on three legs, seen from above, lens to the right. Three versions: working (green light), alarmed (red light), switched off (dark) |
| 5 | Shock trap | A flat round trap with four prongs. Two versions: dark, and lit blue |
| 6 | Grenade | Small and round with a red light. Two versions: light off, light on |
| 7 | Flare | A burning flare on a small parachute, and a soft round orange glow |
| 8 | Pulse | A short red-white bolt pointing right, and a flash for where it hits |
| 9 | Explosion | 6 to 8 frames in a row, about 190 units across in the game |
| 10 | Electric sparks | 4 frames, for the shock trap and for stunned animals |
| 11 | Boot print | One left and one right, and the same two in blood |
| 12 | Portrait (if you like) | Its head from the side, for tips and the end screen |

### Sounds
MP3, one file for each take, named as below with `_1`, `_2` and so on. Put them in `assets/sounds`; each then replaces its stand-in by itself (`STAND_INS` in `src/audio.rs`).

| Name | Takes | What it should be | Stand-in now |
|---|---|---|---|
| `killer_contact` | 3 | It has found you: a raptor scream with a metallic, distorted edge. Loud, 1.5 to 2 s | Utahraptor threat |
| `killer_chatter` | 5 | Short clicks, barks and radio-like growls during a fight, under 1 s | Deinonychus pack call |
| `killer_yell` | 2 | The fearsome yell that clears the land: deep, long, carrying, 3 s | T. rex roar |
| `killer_rush` | 2 | A snarl as it charges with its teeth, 1 s | Utahraptor pack call |
| `killer_hurt` | 3 | A yelp mixed with sparks or grinding metal, under 1 s | Utahraptor hurt |
| `killer_retreat` | 2 | A hissing, falling call as it slips away, 1 s | Utahraptor alarm |
| `killer_death` | 1 | A last cry and machinery winding down, 2 to 3 s | Utahraptor death |
| `killer_charge` | 1 | The rifle charging: a whine that rises for **exactly 1.5 s**, and holds its note for the last 0.3 s, when the aim is set | Room scan |
| `killer_pulse` | 3 | The shot: a hard electric crack with a long echo | Gun echo |
| `killer_hit` | 2 | The pulse hitting a body: a sizzle and a thump | Breaking bone |
| `killer_laser` | 1 | The peaceful blue laser: a soft hum with a warble, 2.5 s | Radio call |
| `killer_flare` | 1 | A flare fired and catching light, 1.5 s | Smoke burst |
| `killer_trap` | 1 | A shock trap set down and arming: a click and a rising beep, 1.2 s | Charger |
| `trap_zap` | 2 | An electric shock, 0.5 s | Battery |
| `grenade_throw` | 1 | A pin and a throw, 0.5 s | Smoke throw |
| `grenade_beep` | 1 | One short high beep (the game repeats it, faster and faster) | Button click |
| `grenade_blast` | 2 | An explosion, 2 s | Rifle shot |
| `cam_alert` | 1 | A trail cam that has seen you: two quick electronic chirps | Shard chirp |
| `cam_off` | 1 | A small machine powering down, 0.7 s | Battery |

