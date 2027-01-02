# The hunter killers (The Spy's Tale)

Asked for by Jon on 25 Dec 2026, built on a branch, and on `main` since the evening of 26 Dec 2026, when he said it was ready. Everything needed to carry on from another account is here.

**The testing features stay in for now***: the Tracking Test, the choice of none, one or two hunters, the recording of each hunter, and the simulated players.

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
| `src/killer.rs` | The mind: clues, footprints, plans, finding the way, trail cams, talking to Deinonychus, when it sleeps |
| `src/killer_sense.rs` | Which way it looks, how it notices him, its ears, what it wonders at, doubt, what it learns of his ways, tiredness |
| `src/killer_guess.rs` | Where he may be: guesses that go somewhere, picking where to go, waiting for him, where a trail gives out |
| `src/killer_fight.rs` | Rifle, teeth, grenades, flares, shock traps, yell, armour, eating, hunting, rivals, breaking off, keeping out of other animals' way |
| `src/killer_mood.rs` | Its temper: how frustrated it is, and the rash things it does then |
| `src/spite.rs` | Ordinary dinosaurs that are Spiteful and follow his footprints too |
| `src/killer_file.rs` | The file kept on each: what clues it has come upon and what they are worth (when it breaks a door down), its diary for the recording, its part in the run for the end screen |
| `src/killer_green.rs` | The green pulses (a child of `killer_fight.rs`); art from `tools/green_pulse_art.py` |
| `src/killer_nerve.rs` | Leaping aside, ducking behind things and coming round (a child of `killer_fight.rs`) |
| `src/killer_stalk.rs` | Answering his burst, vanishing, stalking him, its last charge (a child of `killer_fight.rs`) |
| `src/killer_plays.rs` | The patterns it fights by, and changing them (a child of `killer_fight.rs`) |
| `src/killer_choice.rs` | Whether it skirmishes with him or hunts him close (a child of `killer_fight.rs`) |
| `src/test_room.rs` | The testing room |
| `src/commando.rs` | The commando of the testing room, who fights like Jon, and his checks |
| `src/killer_ui.rs` | How it all looks (Jon's sprites and their green light; what they carry is placeholders), and the Tracking Test's screen |
| `tools/cut_hunter_parts.py` | Cuts Jon's sheet of them into `assets/sprites/hunter_killer.png` and works out the light of the green lamps |
| `src/killer_music.rs` | Which piece of their music plays when (`src/audio.rs`, `hunt_sounds`, plays it, and the roars) |
| `tools/cut_hunter_music.py` | Cuts the music and the voices from Jon's recordings |
| `tools/radio_scream.py` | Makes the scream over his radio from Jon's two roars |
| `tools/thunderblast.py` | Cuts the sound of the thunderblast from Jon's recordings of thunder |
| `assets/hunter_warning.json` | What Mission Control says of them, and what is said of the first shard |
| `src/decoy.rs` | The Tracking Test: the decoy who walks the island |
| `src/killer_test.rs` | The checks and the stand-in players |
| `src/killer_sneak.rs` | Can he get past one, does it catch up with him along his tracks, and does it look after itself in a fight? |
| `tools/hunt_sims.py` | Plays many missions at once and sums them up |

`src/killer.rs` and `src/decoy.rs` are child modules of `src/spy.rs`; `killer_fight.rs`, `killer_sense.rs`, `killer_guess.rs` and `spite.rs` are children of `killer.rs`. Every number is a named constant
at the top of its file, with a comment. The rest of the game touches them in few places: search for `hunt_`, `killer` and `decoy`.

`World::hunt` (a `Hunt`) is all of it: the two `Killer`s, footprints, cams, what is in the air (`Show`) and the count of what happened (`Tally`).
The hunters' bodies are ordinary `Creature`s of kind Deinonychus whose ids are in `World::killer_ids`. They are not counted among the
animals, and `update_creature` leaves them alone. Without a mission `hunt` is empty and no random number is drawn, so The Living Island
plays out exactly as before.

Each step runs in this order (`World::hunt_step`): the spy leaves prints; the hunters sense; they think, with him taken out; they act.

## When they come (Jon, 26 Dec 2026)

- **There are none on the island until he picks up his first shard***. With it both come at the far side of the island from him* and close in: 11,400 to 19,600 away on 8 islands tried, further than 94% or more of the land. They are put down apart as far as that allows (2,400 to 16,000),
  and the nearer one makes for him at once, because the shard told them where he was. (`World::begin_hunt` at landing, `hunt_shard` and `killers_come` at the shard.)
- **Before that**, the first shard has a line of its own once it is found and he is next to it or points at it*: "The first shard. It looks fairly harmless, but somehow you know touching it will have consequences." Not in a mission without hunters.
- **Mission Control** then has word of them*: the message runs across the top of the screen while one of Jon's two voices says it, picked at random*, over the start of the song. It begins as he picks the shard up. The words pass at the pace of the voice (`Wire` in `killer_ui.rs`), but by its length only: they were not matched word by word.
  With one hunter chosen the words are changed as little as possible to fit one, and there is no voice. With none there is no message.
- **When one dies** Mission Control says so in the same way*. Those words are placeholders for Jon to write (`one_dead` and `last_dead` in the JSON file).
- His footprints are kept from the start, for spiteful animals and for hunters that come on them later.
- A mission saved by a test build from before that is taken up with its hunters put down afresh, or without them until the first shard.

## What one sounds like, and the music (Jon, 26 Dec 2026)

All of it is Jon's own. `tools/cut_hunter_music.py <folder of his .opus files> assets/sounds` makes the files again.

- **Roar***: `killer_yell_1` and `_2`, picked by chance. It roars to clear its way (see "The yell"), when it comes upon him, every 11 to 19 s in a fight with him*, as it comes at him with its teeth (if its last began over 7 s ago), every 22 to 45 s while it looks for him within 2 minutes of a fight, and every 60 to 130 s otherwise, unless it is hungry or half notices something*. (Jon, 27 Dec 2026: "it should also be roaring more, in combat and in general, as an intimidation tactic"; it was every 20 to 34 s and 2.5 to 5 minutes. The numbers aren't Jon's.) Measured: one every 1.7 minutes while it searches, 6 to 8 in 4 minutes of the testing room.
  It is heard over a ninth of the island* (4,171), still clear at the edge of that (`roar_heard`), and 3 dB louder at every distance since 27 Dec 2026* (`ROAR_LOUDER`). It breaks off at once when it draws off or dies*.
- **What a roar does***: every animal of Utahraptor size or smaller within 320 stands rooted for 1.2 s, then runs. The clearing yell sends them running all over its reach, the others within 500 (in a fight) or 900. A roar never stuns the player (the thunderblast does: see "How one fights him").
- **It yells as it joins a fight with him*** (Jon, 27 Dec 2026: "it should also yell when it engages in combat with you"), whoever began it and whether or not it has made him out (`roars_at_him`). Before, it did so only if its last roar was some minutes ago, so in his run of that day it came at him without a sound. Not again if it was in one less than 15 s ago (`JOINS_AGAIN`).
- **Which way a roar came from***: left and right are in the speakers. Because those can't tell north from south, the same two faint curves as for any other animal ("Sound marks" in MECHANICS.md) show at the top or bottom edge, tinted red*, for as long as the roar lasts. (Until later on 26 Dec 2026 it was a red sign with words.)
- **Retreat*** as it draws off, and one of two **deaths***.
- **A scream over his radio*** at every shard he picks up but the first, as long as one of them is alive (Jon, 27 Dec 2026: "Play a hunter scream with heavy radio static on shard pickup"): `radio_scream_1` to `_4`, 2.6 s, made of his two roars by `tools/radio_scream.py`: squeezed into a radio's narrow band, overdriven, with drop-outs, under
  static some 8 dB below it. Only he hears it: nothing on the island does, and it doesn't say where they are. With no hunters in the mission, or none left, there is none.
  With it a band across the top of the screen, headed YOUR RADIO, says for 6 s in Jon's words: "*A garbled, primal scream of rage blares from your radio*" (`scream` in the JSON file). He asked for a message that makes clear the scream is from the radio and not necessarily near. It takes the place of the shard's
  own recording as long as that is only a placeholder (`recording_rows` in `src/spy_ui.rs`); a recording he has written shows as well. The first shard has neither scream nor band*, because it has Mission Control's message and the theme already.
- **And they really roar***, each where it stands, as he picks up any shard: "all available hunters do actually roar when its picked up, causing an indicator if nearby". One that sleeps wakes up for it*. Only one that is stunned or fleeing at that moment doesn't. It is an ordinary roar: heard within 4,171, with the sound marks, and it scares
  the small animals round it. At the first shard they have only just come and are too far off to be heard. (`answers` in `Arms`.)
- **Music***. First shard: the whole song, once, 2 minutes 27 (`music_hunter_theme`; Jon, 27 Dec 2026; only its first 29 s before). Seeing one meanwhile doesn't change it. A fight in its first 28 s, or after 2:10, brings the fight music at once; in between it is at that stretch of itself anyway and goes on, and the fight music takes over
  from it at 2:10 if the fight isn't over. He has seen a hunter: `music_hunter_seen_loop`, round and round until none has been in sight for 30 s*, then it fades over 5 s. One is in a fight with him: the song from 0:29 to 2:10*, round and round, instead of the other.
  A fight begins with the first blow on the door of the building he is in, or a grenade at him, though it hasn't seen him; and one that draws off to come again is still in it for up to 20 s (`DRAWS_OFF`). It used to be over when the hunter was back to looking for him, and so left off and began again about twice in 4 minutes, each time it slipped off to come again. Since 27 Dec 2026* ("keep it constant while the player is actively evading and fighting it") it goes on until the hunter is dead, is 3,500 away, or neither has had sight of the other for 110 s (`HOLDS`); that is about once in 20 minutes of fighting (`hunt-room` prints it). 4 s after the end (`CALM`), on the next bar, comes the rest
  of the song, from 2:10*, so it runs on for 4 to 7 s in all, and after that the music for having seen one again if it was in the last 30 s. (Before, only the seconds of actual attack counted, with 2 s after them. In Jon's run of 26 Dec that was about 8 s of music for a fight of 40.) The recording logs which piece plays (`music`). With the game paused the closing piece used to begin again each time it ended; since 27 Dec 2026 a piece that has played out stays silent until another one is wanted (`played` in `src/audio.rs`).
- **The cuts are on the beat**: a bar is 2.82 s, and his 0:29 and 2:10 were moved to the nearest bar lines, 0:28.4 and 2:10.1, exactly 36 bars apart. So the loop runs into itself without a seam.
- **Loudness**: the music is held well under the island (`HUNT_MUSIC`; the fight music is 1.25 times as loud as the one for having seen one, `FIGHT_GAIN`), sinks a little (3 dB, 6 until 27 Dec 2026) while a rifle charges near him or a grenade lies there, and by 1 dB under a roar near him. `--sound-music` prints how far other sounds stand above it. **All of it is 3.5 dB louder since later on 27 Dec 2026*** (Jon: "make the first shard music a little bit louder", then "make it louder"; `HUNT_MUSIC` 0.75, it was 0.5).
  Over the fight music now: a raptor running 100 away 3 dB, one 300 away about even, a T. rex at 1,000 1 to 2 dB, a giant's tread at 300 11 dB, his own steps 11 dB, a roar at the edge of its reach 5 dB. A Deinonychus 1,000 away is about lost in it. This was measured, not listened to. If he misses what is round him in a fight, turn down `FIGHT_GAIN`.
- **The start, as they come to the island***: Jon asked on 27 Dec 2026 for it to be louder. It is much quieter than the rest of the song (-26 LUFS against -22), so it plays 2.5 times as loud as before (8 dB), about 1 dB over the fight music. Since it is part of the whole song that is done in the file (`INTRO` in `tools/cut_hunter_music.py`): it comes back to its own level in the bar before 0:28.4. In the pitches of speech
  Mission Control stays some 10 dB above it (13 before all of the music was made louder). The two together touch the top for about a thousandth of a second in all (peaks of 1.13 and 1.25 before clipping). Also measured, not listened to.
- **In the browser** the music isn't in the game file: `web/music/*.mp3` (made by `build_web.sh`) is fetched when a mission begins. Whoever serves the game has to serve that folder too. Without it the game runs, but without this music.
- **The Tracking Test** has all of this too, heard from where the camera is.

## How one looks, and its size

- **Jon's sprites*** (25 Dec 2026): four heads, four bodies and four tails, in `assets/sprites/source/hunter_killer_parts.png`. `tools/cut_hunter_parts.py` cuts them at half
  size into `assets/sprites/hunter_killer.png` (row 19 of the parts sheets), and `draw_parts_body` in `src/render.rs` puts them together like any other dinosaur. Each hunter has its own
  mix of head, body and tail for the mission (`killer_ui::new_frame`); two on one island never share a part. The tail isn't stretched to the hips like other tails (`TAIL_WIDE`).
- **The green lamps glow***: row 20 of the same sheet is the light alone, made from the green pixels of the sprites, and is laid over head and body where they were drawn
  (`killer_ui::glow`). It pulses slowly, is dim in their sleep, and flares up while the rifle charges. By night it is drawn again above the dark, so a hunter in his sight is easier to see
  then. It never shows one that is out of his sight. **Animals they kill glow green*** for as long as the body lies there (`body_light`). The aiming line and the pulse are still red, so that they stand out on the grass.
- **Slightly bigger than a Utahraptor***: `SIZE` 1.35, a radius of 13.5 (the biggest Utahraptor has 13), drawn a little over that (`DRAWN`, `TAIL_LONG`). It was 11.6 before.
- **Able to get into every building***: a Utahraptor fits only about two thirds of them, so a hunter makes itself narrow between walls (`SQUEEZES`: 6 to each side). On islands 1 to 7 and 11 it can get into
  1,374 of the 1,375 buildings that stand open; before the last one a neighbouring house leaves a gap of 10. Its guns may brush through the wall beside a narrow door.

## How one finds him

**Guesses.** Each hunter keeps 240 guesses of where he may be. Since 26 Dec 2026 each is going somewhere, as a man would: along a road, to a settlement he hasn't been to, into a building
to lie low, or on across country (`Aim` in `killer_guess.rs`). A clue moves a share of them to where it points; looking at a place and not seeing him removes those there.
It goes where most of them will be by the time it can be there, and to the spot there from which it sees the most of them. Where he ought to come by within half a minute it stands and waits, 9 to 17 s
and never twice running. Settlements where he has taken a shard interest it less.
**It learns his ways** in a mission: how often he keeps to roads or buildings, and whether he rolls out of its pulses.
**It learns what misleads it**: when it goes to a noise, a fire, a wildfire, smoke, a switched-off cam or a Deinonychus' report and finds nothing, it believes such clues 30% less, up to 75%, for 5 minutes, or until one proves right.

| Clue | What it says |
|---|---|
| Sees him | Nearly as far as he does*: 570 by day against his 620, 237 at night against his 250 (`EYES`; by day 430 until 27 Dec 2026, which Jon found short-sighted). That is for a man standing in the open, and only the way its head points. Walls, rocks, plants, hills and smoke hide him; so do crouching and lying down. See "Getting past one" |
| Half sees him | It stops, turns and looks; then goes to see |
| A shard is taken* | His exact place, to both |
| Gunshot* | Heard up to 7,000 away, the further off the vaguer |
| Other noise | Footsteps, arrows that land, doors, smashing: 1.5 times as well as an animal hears, a little better standing still, worse when it runs and in the rain. It turns its head to it |
| Footprints* | Every step on mud and sand, one here and there on grass and leaves*. See below |
| Blood | Where he bleeds he leaves a mark at every step on any ground that takes prints |
| Wounded* and dead animals | Bullet wounds say he was somewhere near. It has to see them, and each counts once |
| Deinonychus* | One that has seen him in the last 6 hours tells where and when. The blue laser* that keeps the peace shows for 2.6 s and can give the hunter away |
| Trail cam | It saw or heard him, or somebody switched it off* or shot it* |
| Fire | A campfire of his, out in the open, or through an open door |
| Wildfire* | **Seen from anywhere on the island, however far off*.** It thinks he may have lit it (lightning lights them too), and stakes half its guesses on the place. **If it is sure that he is elsewhere it ignores it***. See "Wildfires" below |
| Smoke* | Coming out of a window or door of the house he has a fire in: seen from 900 by day, 450 at night, if nothing stands before it (`SMOKE_SEEN`). It is drawn, so he can see it too |
| A door made fast | **Nothing***. It was a clue until 26 Dec 2026, which he couldn't know, and it led one to Jon asleep: with a hunter near, he was found behind reinforced doors in 61% of tries and behind shut ones in 2%. Now one street door in ten* is made fast before he lands, so that his own is nothing special |
| The other's call* | When one meets him it calls every few seconds, and the other knows where he is for as long as the first can see him |

**The two of them*.** While they look for him they keep 3,500 apart (`APART`), six times as far as either can see. Each knows where the other is. When both
want the same ground, the one on his heels, or else the one nearer to the last sign of him, goes there; the other leaves it, and waits where he may come out. So a
shard taken brings one, while the other covers the country round it. When one meets him the other closes in*, however far off it is. When the one loses him, so has
the other*: both then have only the place where he was last seen, and a minute later (`JOINS`) they part again.

**Footprints.** Jon, 26 Dec 2026: "only sporadic and points the hunter in the correct direction, but is more likely to be continuous on soft ground". So on **mud and sand** every step shows (one every 45) and
lasts 600 s. On **grass and leaves** one step in seven shows (`ODD_PRINT`, one every 300 or so; twice as often at a run, half as often creeping) and lasts 240 s. Rain wears them out three times as fast.
**Roads*, paving, floors, rock, the Highlands and water take none.** A print shows the right way to go; a tired hunter reads one in four wrong. On an unbroken trail it goes at 55 against his walk of 45.
From a lone print it goes on the way that points for about 500, looking for another, and then goes by its guesses. Where a trail ends at a road it thinks he went along it, most likely the way he was heading; at water,
that he crossed it.

*Compared with before* (`--spy-test hunt-trail`, 64 walks over 8 islands; a hunter comes on his tracks 40 s behind him, he walks on without taking care): it had him in sight within 5 minutes in **49 of 64 with a print at every
step, and in 19 of 64 now**. With one step in four it was 24. The Tracking Test has a button to switch between few and many prints, and `ISLA_PRINTS=many` does it for any run.

**Wildfires*.** Jon, 28 Dec 2026: "the hunter will see it from anywhere on the map, and entertain the possibility it was caused by you. however, if it feels strongly you are elsewhere, it ignores it". Each hunter makes up its mind once about each fire that is lit (`sees_blazes` and `sure_elsewhere` in `src/killer_fire.rs`), by its own clues alone. It is sure he is elsewhere if
half its guesses lie within 1,500 of one place and the fire doesn't, or if it saw him, or was told where he was, and he can't have got to the fire since (at 55, a little over a walk, with 600 to spare). One that sleeps sees a fire when it wakes, if it still burns. If it goes there and finds nothing it believes the next one 30% less.
The two still keep apart, so the nearer one goes and the other covers the country round. The end screen tells of a fire it went by, and of one it ignored. Campfires are seen only from near by, as before.
*Measured* (`hunt-fires`; 12 fires each way on each of islands 1 to 4, one hunter, he keeps still far from the fire): with nothing to go on it heeded 48 of 48, from up to 20,000 away, and came within 700 of the place in 27 within 7 minutes (most of the rest were still on their way). After a shard far from the fire: 0 of 48 heeded 5 s later, 1 after a minute, 16 after 2 minutes, 24 after 4 and 17 after 8.

**Buildings*.** If its guesses are thick in a building it goes to the door, listens, and searches it room by room.
A door that is only shut it opens. **At one that is made fast, by him or from before he came, it weighs up the clues that he is about, whether he is in there or not***. Breaking in takes time, and it knows it: on next to nothing it does so seldom, on a hunch*; where all the evidence leads up to the house it very likely does*
(Jon, 27 Dec 2026). It makes up its mind once each time it comes to a house (`is_worth_it`): 5% likely where the clues come to 0.6 or less, 90% from 1.5 on (`ENOUGH`), and in between the likelier the more there is (`breaks_in_on`). Each clue within 900 of the house counts for what it is worth (0.1 for a noise to 0.5 for having seen him; `Sign::worth`), fades over 10 minutes, and counts 2.5 times if it points at the house itself and is under 2 minutes old. Prints, blood and noise together
come to 0.75 at most, the same thing twice counts once, and a house it has been through takes 0.7 off for those round it. So no clue is enough by itself: it takes four or five about the place (a shot and four or five bodies with bullets or arrows in them*), or two or three that point at the house (his trail to its door, and smoke from it). A house it only tried the door of takes nothing off: it knows no more than before.
If it has seen him go in, or he is in its sight, it comes in whatever the door is. Or it throws a grenade through a window.

*What it does at such a door* (`hunt-doors`; 47 houses with nobody in them on islands 1, 3, 5 and 8, all their doors fast; the hunter begins 300 to 500 away and has 3 minutes). Before 27 Dec it broke in where the clues came to 1.5 and never otherwise, and as they fade on the way, a trail to the door with a shot and a body near by was never quite enough:

| What it had come upon | Clues come to | Came to the door | Broke in, before | now |
|---|---|---|---|---|
| A rumour that he was in the settlement | 0.1 | 0 | 0 | 0 |
| A noise there | 0.4 | 47 | 0 | 0 |
| His trail to its door | 0.9 | 47 | 0 | 15 |
| His trail to its door, and a body near by | 1.2 | 47 | 0 | 29 |
| His trail to its door, a shot and a body | 1.5 | 46 | 0 | 42 |
| His trail to its door, and smoke from it | 1.8 | 47 | 47 | 42 |
| A shot and five bodies about it | 2.4 | 35 | 24 | 30 |

*In the recording* (`door` lines): "shut fast, left alone" or "shut fast, means to break in", with what the clues came to and how likely that made it, or "on a hunch"; then "begins to break it down", "breaks it down" or "gives up on it after n blows". `tools/read_track.py` counts them.

*Found asleep* (`hunt-nights`; 4 islands, 110 nights each way; a hunter that believes he is somewhere in the settlement starts 300 to 500 from his house; found within 2 minutes):

| His house | While a fast door was a clue | Now |
|---|---|---|
| Doors shut | 2% | 6% |
| Doors made fast | 61% | 5% |
| Doors open | 14% | 19% |
| Doors shut, a fire lit | not tried | 10% |

**The pier*.** Now and then, seldom, one that searches a port walks out along the pier, to the end if it doesn't meet him, and looks round there for 4 to 6 s (`PIER_LOOK`), not knowing whether he is there. Before 26 Dec 2026 none ever did, in 360 searches; now one search of 7 minutes in seven does
(33 of 240; `hunt-pier`, 4 islands). When he lay on it, it found him in 21 of the 23 it went up. A noise from the pier brings it nearly every time (79 of 80), though it then found him in only 13.

**Trail cams*.** At most five each*, seldom put out, by settlements and where it lost him. One turns once in 20 s, sees 200 and
hears 80. He can switch one off from behind in 2 seconds* (E). Its owner comes to look*.

He can also shoot one to pieces* (28 Dec 2026): any hit from the revolver or the rifle does it, and with the bow the second arrow*
(`cam_shot`). After the first arrow it still turns, watches and listens, and its owner knows nothing yet; the arrow stands in it. The owner
of a broken one learns what it learns from one switched off, no more: that it went dark, and where. A gunshot every hunter hears by itself
(up to 7,000 off), so the bow is the quiet way from afar. A shot stops in a cam that stands in its way (11 to each side, `CAM_R`); a
wreck stops nothing. Aimed right at one, standing, unaimed: the revolver hits it 9 times in 10 from 180 (6 m) and 3 in 4 from 250, the
rifle always from 250 and 19 in 20 from 400, the bow always from 250 (it reaches 300). The machete and the hunters' own pulses don't
break one. An arrow stuck in one is forgotten when the run is saved and loaded; a wreck isn't.

## Getting past one

Jon, 26 Dec 2026: "make them utterly fair, it is still possible to sneak by them if you have your wits about you". The rules, each checked by `ISLA_PART=11`:

1. **It knows only what its senses and clues tell it.** The part that thinks runs with him taken off the island.
2. **It sees only where it looks.** Well for 35 degrees to each side of where its head points, to 77 degrees only half as far (0.55) and half as fast, and nothing behind that. Its head turns from side to side as it
   goes, and further when it stands; it is drawn turned that way.
3. **It takes a while to be sure, and he is warned first.** How sure it is grows by 0.4 a second at the edge of its sight to 1.9 close by. At about a third it stops, turns, and makes a questioning sound. He had at least 0.7 s between
   the sign and being found in 16 tries at 110 and 260 away. If it doesn't make him out it comes to look where it saw something.
4. **What hides him:** crouching (0.6 of the distance), lying flat (0.3), undergrowth (0.5), keeping still while low (0.8, and slower; other dinosaurs have a rule of their own since 27 Dec 2026, 15 to 40% less far, see MECHANICS.md), the dark, walls, hills, smoke, and its being tired.
5. **It can be led astray**: a noise to one side, such as an arrow landing, turns its head. But it learns (see doubt, above).
6. **It never strikes in the moment it finds him**: 1.5 s before its teeth, 2.5 s before the rifle.
7. **Every pulse has its full 1.5 s.** Its feints always break off before the line sets.
8. **It gives up**, and doesn't wait in one place for more than 17 s. It isn't told of the boat or the helicopter.

**What he is shown** (`draw_signs`, `draw_views` in `killer_ui.rs`): over a hunter in his sight a lozenge that fills with amber as it makes him out and turns red when it is sure; an arc beside him, on that side, for one he can't see or that is past the edge of his screen, amber and then red (at the usual zoom a screen shows some 330 up and down, and they see 570);
while he crouches or lies flat, the lit area in which it would make him out just as he is; a line of text and a sound when it has lost him; and a tip ("sneak") the first time.

**Measured** (`--spy-test hunt-sneak`; 8 islands, 12 places each; a hunter searches an area and he has to cross 1,300 through the middle of it). Got across unseen:

| | Day before | Day now | Night before | Night now |
|---|---|---|---|---|
| Upright, straight on | 19% | 24% | 30% | 39% |
| Creeping, straight on | 38% | 48% | 47% | 65% |
| With his wits about him | 55% | 80% | 43% | 76% |

"With his wits" goes only by what the game shows a player, 0.4 s late: goes round behind it, crouches near it, lies still when it looks his way (and, until 27 Dec 2026, threw a stone when it stood in his way). Each figure comes from 288 tries over 8 islands and is out by up to 6 points either way.
Since they see further by day (27 Dec 2026; 288 tries each way again): by day upright 18% (29% just before), creeping 39% (51%), with his wits about him 77% (81%); at night as it was (36%, 59%, 77%). So walking by day without looking out costs him more, and care pays as well as before.
Without stones to throw (27 Dec 2026, the same 288 tries each way): with his wits about him 75% by day and 76% at night, against 77% and 77% with them; the other two ways are as they were.

## How one fights him

- **Pulse rifle***: it stands still for 1.5 s*, with a rising sound and a red line. The line follows him for 1.1 s and then stays where it
  is: a turn or a roll then takes him out of it. 60 damage to him* (50* to animals, and to him until 27 Dec 2026). The burn doesn't bleed.
- After a miss it moves for 5 to 8 s before the next, and gets behind something meanwhile if there is anything near, the more so the more his shots have hurt it.
- **Feints**: against one who keeps rolling out of its pulses it sometimes makes as if to fire and breaks off after 0.95 s, never twice running. Waiting for the line to turn bright is the answer to that.
- It doesn't fire at him while an animal stands in the way.
- **It strikes and slips off.** Once one has hurt him, both hold back for 2 to 3 minutes: they get out of his sight, eat or lie low, and then have to find
  him again (unless he comes within 90). For a scratch it stays, if he has more than 60 health left and it more than half of its own. (Since later on 27 Dec 2026 it stays after a harder hit too, if it has half its health, and gives him 7 s.) One that took 240 damage in a few seconds, or got nowhere in 150 s, goes for 75 to 130 s. That is what makes a
  meeting survivable. So he can drive one off with a few good shots, but killing it costs most of what he carries.
- It doesn't run at a gun*: it goes round to where he isn't pointing. It comes in with its teeth (32) only if he is very near, reloading, bandaging,
  asleep or badly hurt.
- **Green pulses*** (Jon, 27 Dec 2026; `src/killer_green.rs`, `ISLA_GREEN=off`): three* slow* ones in a fan, 18 damage each. They home slightly* (0.75 radians a second, 115 a second) until they are two thirds* of the way to him, then turn
  white-hot and fly straight on*. Only at a man out of doors*, from 140 to 460 away; walls, rocks and animals stop them. It gathers them for 0.7 s, on the move, and again after 9 to 13 s. The rifle waits while they are in the air.
  - *Checked* (`ISLA_PART=17`; 72 pulses each way): standing still 72 hit, walking straight on 56, running straight on 1, stepping aside at a walk as they turn bright 22 (all from close by), at a run 5, rolling 0. None fired at him in 24 rooms.
  - *In fights*: against a man who opens fire first it made no difference while 42 damage sent the hunter off (40 fights each way at 90 and at 240); under fire they now come before the rifle, as it needn't stand still for them. Over 16 missions 18 were fired and 3 hit, and the harm done was about the same.
- **Shock trap***: dropped when it skirmishes with him. It blinks, arms in 1.2 s, holds him 1.4 s and does 13. An arrow sets it off (a thrown stone did too, until Jon did away with throwing them on 27 Dec 2026). Two, each back after 3 hours.
- **Flare***: by night, over where it thinks he is. 350 across each way, 15 s. It shows him, but shows him the hunter too.
- **Grenades***: three*, one back every 6 hours*, for rooms. They beep for 2.5 s first. 52 at the middle, less further out (42 to animals).
- It is very vocal*: a loud call when it finds him, and more every few seconds of the fight.
- **Nerve and quick feet*** (Jon, 27 Dec 2026: "450 hp but give them more nerve and mobility in a fight"; `src/killer_nerve.rs`, `ISLA_NERVE=off` for the leaps and the ducking). In the testing room four rounds of the rifle had sent it running after 3 to 5 s, its back to him.
  - It **leaps aside** (75 in 0.28 s, every 0.9 to 1.9 s) once his gun has been on it for 0.18 s, its plated front to him. 40 damage in a few seconds sends it **behind something**, not away: it lies low for 0.7 to 1.5 s and comes out on another side of him.
  - It doesn't stop to charge the rifle at a man who is hitting it. Running for its life it leaps from side to side, and folds its plates over its back.
  - *Measured* (`hunt-room`: the testing room, 40 fights on each of 3 islands, stand-ins who hardly miss and ordinary ones; before and now): it first makes off after 3 to 5 s, now 13 to 25 s; it is gone without having used a weapon in about 75%, now 8 to 45%.
  - *Whole missions* (seeds 1 to 9, an ordinary stand-in, two hunters; before and now): harm by the hunters 28 and 41 a mission, got away by boat 2 and 0, killed by a hunter 0 and 1. In 4 of the 9 he never met one, so it is a small sample.
- **It closes in when he seems out of rounds*** (Jon, 27 Dec 2026: "it should close for melee when it suspects I am low on ammo, and am not shooting back"). It counts his shots, as many as the gun in his hands holds; it hears the click of an empty one; and it wonders when he stands in its sight for 10 s without firing. When it is sure
  and he hasn't fired for 2.5 s, it rushes him from up to 430 off, and again 3 to 4.5 s after a bite. If he fires after all while it is over 140 off, it breaks that off and counts afresh. (`suspects` in `fights`; `ISLA_PART=19`.)
- **Bolder still*** (Jon, 27 Dec 2026: "it still decides to run too readily"). In the testing room, 160 fights of up to 4 minutes, before and after: it first makes off with about 220 health left of 400, now about 125, and in 28 of them never; the player loses 48 health a fight, now 83, and dies in 3, now 40; the hunter dies in 21. Nine whole missions (ordinary, two hunters, islands 1 to 9), the 450-health version, this one, and this one with more roars: 41, 88 and 62 harm by hunters a mission; killed by one 1, 4 and 3 times; none got away in any. Few missions, so only a rough guide.
- **Dread, not difficulty*** (Jon, 27 Dec 2026: "I am still lacking a sense of fear when fighting it", "I always open with a revolver burst, which is enough to send it running"; `src/killer_stalk.rs`, `ISLA_STALK=off`).
  - *It answers his burst*: it is over the bang after 0.3 s (`SHAKES_OFF`; smoke still holds it for 2 s) and either comes at him or dives out of his sight. Its charge is 165 fast and was 94 or so.
  - *It vanishes instead of fleeing*: 90 damage in a few seconds and it is out of his sight, behind a house if there is one, roars once, and goes round him quietly.
  - *It stalks him*: it strikes from behind, when his hands are full, when he stands in a doorway, or from round a corner. If it loses him for 24 s, or he goes indoors, it looks for him as it always did: that part frightened Jon already and is left alone.
  - *Its last charge**: at 30% health one all-out charge of up to 10 s at 185. From more than 280 off it hides first and makes it from there. Once only, until it is over 60% health again.
  - *It eats out of his reach*: hurt by him it gets 900 away and out of sight before it feeds (it was shot at its meals in Jon's fights), and never goes for food with him in sight in the last 5 s.
  - *Measured*, against a stand-in who opens as Jon does (`ISLA_PLAYER=opener`): 5 s after his first shot it had about 115 health left, now about 185. Nine whole missions: 62 harm by hunters a mission before and 107 after, killed by one 3 and 5 times.
- **It doesn't flee for all to see*** (Jon, 28 Dec 2026: "It still lacks a sense of danger, owing to it choosing to flee very obviously"; in `src/killer_stalk.rs`; this replaces what is said above of drawing off from him, and the thunderblast is only for the case below).
  - Hurt, it *gives ground*: to the nearest cover (35 to 260 off), backwards, with its face and its front plates to him, a trap where it stood, green pulses as it goes or a grenade into his room. In a fight it never turns its back on him while it sees him, except to dive.
  - *From inside a house* he can't send it running either: it waits 2.5 to 7 s beside a door, out of his sight, sometimes goes to another, and comes in (`haunts`). Unhurt and with no word of him for 8 s it looks through the rooms as it always did.
  - *Away for good* only when it is under 30% health and has had its last charge: out of his sight first, and then without a sound. If he still sees it by then it flees as it used to, with its thunderblast. It goes to eat under 40% health, not 62%.
  - *Its wounds slow it as before**: a well-timed fan or volley is to pay off (Jon).
  - *Measured* (`hunt-room`, 160 fights of 4 minutes, before and now): he sees it run with its back to him 3.0 to 5.9 s a fight, now 0.8 to 1.2; it is off for good 0.9 to 1.4 times a fight, now 0.2 to 0.3; he dies in 32, now 46; it dies in 77, now 99. (Taken before the last small change: it now breaks a shut door too when it sees him through a window.) Hurt from inside a house (`ISLA_PART=22`, 36 tries) it never ran, and was within 60 of him again after 6 to 10 s.
- **It changes its tactics*** (Jon, 27 Dec 2026: "a fight that is not going well forces it to change its patterns", "I am feeling very comfortable fighting it, but would be discombobulated if it changed up its tactics"; `src/killer_plays.rs`, `ISLA_PLAYS=off`; numbers mine). Out of doors it fights by one of five patterns:
  - *Skirmish* (round him with rifle and pulses, as before), *rush* (teeth, again every 1.8 s), *corner fight* (out from a corner, a shot, behind another), *flush out* (a grenade or green pulses, and in after them 1.4 s later) and *stalk* (above). At a corner it picks the nearest place with a clear line to where he is, within 170, steps out, fires its rifle or pulses, and goes behind the next. (Until 28 Dec 2026 it hardly ever fired there: it slipped back before it had him in sight, and each new sight of him sent it behind another corner.)
  - It picks by what it senses: how near he is, whether there are houses, whether he seems low on rounds, has his hands full or has kept to one spot for 5 s, and its own health; by what has worked on him so far; and by some chance.
  - It keeps to one for 6 s at least. When it has lost over 60 health more than twice the harm it did, or did none for 16 s, it takes up another and roars as it does. The one that failed counts for less from then on.
  - *It learns his opening*: once two of his bursts have caught a hunter, and he holds the revolver, it begins round a corner and comes when he has emptied it, or after 7 s steps out and fires from there. Within 120 of him it goes straight for him.
  - Both hunters share what is learned (`Book`), for the whole mission; in the testing room the next one H brings knows it too, and so does the one of the next fight there, until the game is closed (`LEARNED`). It isn't saved: a run closed and opened again starts it afresh.
  - *Measured* (`hunt-room`, 160 fights of 4 minutes): 2 to 3 patterns a fight, 0.5 to 1.1 of them dropped because they were losing. It is no deadlier there: he dies in 33, and 46 before. Knowing his opening doesn't make it win more against a stand-in who hardly misses. Nine whole missions: killed by a hunter 7 times, 5 before; few missions, so a rough guide.
- **It learns his smoke roll*** (Jon, 28 Dec 2026: "I just killed the hunter the exact same way a few times in a row"; `src/killer_learns.rs`, `ISLA_LEARNS=off`; the answer and the numbers are Claude's). His way: let it come, fan the revolver, roll with smoke as it charges him for that, and shoot it with the rifle while the smoke holds it with its plates open; its last charge then came straight at the muzzle.
  - Once his smoke has caught one (`Book.smokes`, shared and kept like his opening), it takes him to have more until it sees a cloud go up. So long it answers a burst from cover and never with a charge, gives ground when he is within 130 of it, and doesn't come at him with its teeth, unless his hands are full, he is badly hurt, he looks the other way, he stands in a doorway or he seems out of rounds. Indoors it comes in as before. The first time, and once the smoke is spent, it does as it always did.
  - Its last charge doesn't start in front of a gun it takes for loaded: it gets out of his sight and comes from there, within 190. If it can't within 2.5 s, or is under 10% health, it charges from where it is.
  - Its health, its damage and how long things stun it are as they were, so a well-timed volley still pays off.
  - *Measured* (`hunt-room`, `ISLA_PLAYER=combo`, 160 fights that begin 90 apart): it died in 132 and he in 6 without this; once it has learned, it dies in 90, after about 32 s instead of 9 to 17, and he in 54. Knowing only his burst made no difference (137). Ordinary fights end as before: it dies in 102 (106), he in 51 (50). `ISLA_PART=27` checks it.
- **Adrenaline*** (Jon, 28 Dec 2026: "it was too easy for me to disengage. Maybe the adrenaline of being in a fight gives the hunter temporary hearing and sight boost", "the adrenaline should fade after a minute", then "maybe adrenaline should kick in when it has actually seen you", "allowing for better tracking and spatial awareness for a minute", then "that last evasion was still too easy! Maybe adrenaline mode can be extended 2 mins", "also try improving the hearing and sight granted by adrenaline mode further", "I'm open to making its speed faster on addrenaline mode"; `src/killer_sense.rs`, `ISLA_KEEN=off`; numbers mine). Really seeing him sharpens it for 120 s from its last sight of him, and a bullet or arrow of his that hits it does so twice as much, for 120 s from the last hit: in full for 40 s, then less and less. After a hit it sees 50% further and further round to its sides, finds him again at once for up to 18 s after losing him instead of 6, hears 110% further, goes up to 25% faster while it looks for him or follows his steps (not in the fight itself, which Jon wants as it is), and goes after him by ear. Against a crouched or lying man only 30% of that counts, so creeping off still works best. A noise, a print, a miss, a blade, fire or its own bite does nothing.
- **Him up a tree*** (Jon, 29 Dec 2026: "hunters have decreased sight of you as if you were prone while you are up a tree but can shoot you with ranged weapons"; `seen_by_killers` in `src/spy.rs`). Made out as if he lay flat (`KEEN_SNEAK` and `STILL` count too). No teeth, no rush, no last charge, no shock trap; pulses, green pulses, grenades and thunderblasts as ever. Test: `ISLA_PART=30`.
- **Steps on hard ground*** (Jon, 28 Dec 2026: "maybe adrenaline gives ability to track on pavement and concrete so its not as easy to lose in a big building"; `src/killer.rs`, `on_steps`, `makes_out_step`; numbers mine). With its blood up it finds his every step of the last 60 s, on paving, roads, rock and floors too, within 120 of it, or takes them up where it last saw him, and follows them at 68. It doesn't go back to where it last saw him when it has had later word of him. Water and trees still break the trail, and a house he has shut himself into is left to its search. One that saw him go into a house (in sight out of doors less than a second before) finds the steps of his first 6 s inside for 25 s, without a hit*. After that it has only its search to go by. After a mere sight of him it finds his steps of the 8 s after it, for 40 s; those he crept last only 5 s.
- **It presses on** (Jon, 28 Dec 2026: "Whenever I want to disengage, I just walk away", "it seems to make dumb decisions to reacquire me"; `src/killer_press.rs`, `ISLA_PRESS=off`; numbers mine). It used to stand and listen before a house its guesses pointed to, or lie by a door he had left, while he walked off. Now, for 35 s after the last word of him, it goes after him at 72 (he walks at 45). With its adrenaline up it reckons where he must be by now: out of view of where it stood, on the way he was going, on a road if there is one. Otherwise it makes for where it last had word of him. It takes up fresh prints on the way, or goes on in legs the way he was heading. The only house it searches meanwhile is the one he was last in, and about one time in three it first goes round to another way out of it. It goes by nothing but what it saw, heard or found. Its health, blows and patterns are as they were. Prints that have given out it doesn't go over again, only on to fresher ones: in one of Jon's fights it went over the same few five times in 70 s (part 26). Jon's own escape of 28 Dec, walked again 24 times against it: caught 3 times with a minute of adrenaline, 24 times with two. Rid of it a minute after rolling off with smoke, in 80 tries (part 25): walking 54 before and 4 now; creeping straight on 56 and 15; into a house 37 and 5; from cover to cover 20 now (22 of 40 before).
- **It has 400 health*** (300*, then 450*, then "slightly reduce health"*, all on 27 Dec 2026) and plates: a shot from in front does 25%, from elsewhere 40%, 20% as it runs for its life, 55% while it charges the rifle, and in full while it eats, sleeps or
  is stunned, or on a critical. No shot does more than 60. So it takes 14 shots of the revolver in front or 9 from behind, 36 or 23 of the rifle, and
  at least 7 or 9 in the moments it is open. Smoke stuns it for 2 s, as it does the big hunters, and so does a fanned burst of three shots or more, for 0.8 s.
  (Until 27 Dec 2026 a stun by the spy himself held it still but left its plates shut: he is lifted out of the world while he shoots, and `killer_shot`
  looked for his stuns in the world. Now a rifle shot at a stunned one does 45, not 18, and `hunters` part 2 checks it.)
- At 30% health (45%* until later on 27 Dec 2026) it breaks off*, runs, finds or kills something to eat, heals, and comes back.
- **Its own skin comes first*** (Jon, 27 Dec 2026: "it should also choose self preservation especially in a bad situation like that, knowing that I was still at full health and locked into him with a fully loaded weapon"). It goes by what it sees of him: that he doesn't look
  hurt, isn't busy with his hands, and has a gun pointing its way (`outgunned`), not by his health or his rounds.
  - *It leaves sooner*: 240 damage in a few seconds makes it draw off; under 80% health and outgunned, 180 does (`ODDS`). (42 and 25 for a few hours, which was too timid*.)
  - *It keeps going*: driven off, it runs for up to 14 s (`GRIM`) and no longer turns on him because he is near. It used to, within 90, which got the one in Jon's second run killed. It still turns if it can't get away, or if it sees that his hands are busy and has half its health.
  - *It runs for cover*: of 36 places 110 to 800 off, never back past him, it takes the one that gets it out of his sight soonest (`to_cover`): a wall or a rock rather than leaves, which hide it but stop no bullet, and then on from one to the next.
  - *Measured* (`hunt-duel`; 120 fights each way by the houses of 3 islands against a man who hardly misses, with both guns loaded; how many it died in, before and now): coming upon him 2 m off unhurt 73% and 43%; at 3 m 61% and 47%, and with 210 health, as in that run, **94% and 62%**; at 8 m 90% and 68%, hurt 94% and 73%.
    It turned back within 6 s 0.9 times a fight at 3 m, and now hardly ever. With the thunderblast (next) it is 43% at 2 m, 39% at 3 m, 48% hurt at 3 m, 68% at 8 m and 76% hurt. So a good shot still kills it about half the time.
- **It gets away with its ears open** (27 Dec 2026, after Jon's run of that day: "He seems to have frozen up in combat"). He had shot one up from 19 m; it ran to cover, stood there for 9 s while he came up to it, then set off for a meal by a way that led right past him, saw him from 6 m, walked on, and died. Fleeing, it went only by where it
  had last *seen* him or been shot from, which was 23 m off and so far enough; and with its mind made up to leave him be for a while it took no notice of him at all, unless it had nothing better to do. Now:
  - *It goes by its last word of him*, seen, shot from, heard or told (`word_of`): cover is chosen against that, and when he comes within 450 of it, by sight or by ear (`comes_near`), it is off again, whatever it was about, eating too. Creeping he is not heard, so one can still be stalked.
  - *It lies low only well away*, 1,200 from where it last knew him (`WELL_AWAY`), not in the first hiding place.
  - *No meal past him*: neither the body or the prey nor the straight way there may be within 380 of where it knew him to be in the last minute (`past_him`).
  - *At arm's length* it still turns on him if it can't get away or he can't shoot, or if it is over 45% health.
  - *Cover no further from him* than it is already counts for less (`NEARER`).
  - *Measured* (`hunt-after`; 24 chases by night on islands 3 and 7, the hunter at 95 health in its cover, he runs to where it is from 650 off for 40 s, with a body to eat beyond him): he got right up to it (140) **24 times before and 2 now**; it stood still with him within 500 for 7 s at a time and now 2.4; it went for the food past him 23 times and now once.
    Creeping he takes longer than that to reach it: it waits for him 4 to 5 s at a time, moves on, and lies low again.
- **Fire*** (Jon, 28 Dec 2026: they fear it and burn; `src/killer_fire.rs`). They keep 170 from flames, break off a fight for them, go round them or wait; their armour lets 60% of the harm through. Checked by `--spy-test fire`. What a wildfire tells them of him is under "How one finds him".
- **Thunderblast*** (Jon, 27 Dec 2026: "Give it a 1 second area stun if it decides flee with the thunderblast effect radiating out from it. Decide the area for me. It will not attack anything 10 seconds after that stun for sure"). Whenever it is driven to flee, by him or by an animal, a ring of lightning runs out from it with a clap of thunder
  (`thunders`). It hurts nothing. Everything within **270, about 9 metres** (`THUNDER`; my choice: as far as his own fanned burst stuns, so whoever shoots from further off is safe from it) with no wall between is stunned for 1 s*: animals of any size, Deinonychus and the other hunter too, and him. He can't move, shoot, roll or do anything. (Until later on 27 Dec 2026 a fan of the revolver he had begun ran on, and killed the one in his run.) One that is shot at from further off than 270 lets it go all the same, and it does nothing: it is told to* whenever it is driven off.
  - *For the next 10 s it attacks nothing at all** (`TRUCE`): no teeth, rifle, grenades, traps or blows on doors, even if it is cornered or he is helpless. It lays no trap as it goes either; it still does when it draws off without having been forced to.
  - *Nothing else gets him while he is stunned*: animals near enough to strike are stunned as well, a blow already on its way to him misses, grenades near him go out, and the other hunter's shot at him is called off and can't begin again until he can move.
  - It is as loud as a grenade: it scares animals, and may draw curious ones.
  - It doesn't flee from an animal that it has its teeth in and is about to beat (`sees_it_through`), or it would lose to a Carnotaurus after all.
  - *The look and the sound*: the game had no effect called a thunderblast. The ring is drawn in code (`thunderblast` in `killer_ui.rs`), and the clap is cut from Jon's own `thunder_1` to `_3`, which had no use yet (`killer_thunder_1` to `_3`, by `tools/thunderblast.py`).

## The rest of its life

- **Hunger**: that of any Deinonychus*. It eats and hunts when it has no fresh news of him, never in the middle of a fight with him*. News is fresh for 5 minutes* (`OVER_FOOD`; 2 minutes until 1 Jan 2027, when Jon asked for more persistent hunters in every mode; 25 s until 27 Dec 2026, when one opened Jon's door while he was cooking behind it, grew hungry and left). Starving (under 12 of 100) or badly hurt it goes at once.
- **Healing***: from a body, 13 health a second until it is whole. **Each meal, which is one body, has an even chance of healing one wound***, the worst first (`MENDS`, `heals_one`): broken leg, deep wound, bad limb, eye, cut. (Until 26 Dec 2026 all its wounds closed as it ate.)
- **It stops to eat on purpose to be rid of a wound*** when it isn't in a hurry: no news of him for 180 s (60 until 1 Jan 2027), and by its own guesses he is hardly likely to be within 1,300 (`eats_to_mend`). It goes to a body, or hunts one, though its belly is full.
- **Sleep**: 4 hours a day*, in fits*: naps of 25 to 75 s (0.4 to 1 hour of the island's time) whenever it owes half an hour or more and has had no news of him for 330 s (150 until 1 Jan 2027), and up again for a while between them. It never lies down in a fight.
- **How much longer it looks for him** (1 Jan 2027, `ISLA_NEEDS=on ISLA_COLD=on`, 24 tries on 3 islands): hungry and short of sleep, with his trail gone after 20 s, it first eats, hunts or sleeps after 313 s, as a rule (134 before). Over whole missions played by stand-ins (16 each way, and Jon's escape replayed 8 times) it is at those as much of the time as before, about 30%, and no more of them were found: too few to tell a small difference.
  Asleep it hears less than half as far; it wakes to a man walking up to within 55, or creeping up to within 24.
- **Want of sleep*** (numbers mine): kept awake it owes a fifth of an hour for each hour. From 2.5 hours owed (some 12 hours on its feet) it gets worse at everything, and is at its worst at 6 (30 hours): sees 30% less far, is 45% slower to be sure,
  hears 35% less far, walks 18% slower, its aim strays 3.5 times as much, its next pulse comes 40% later, it misreads one print in four, nods off as it stands (its lamps go dim), and lies down sooner after the last news. So noise and shards keep it up, and that tells on it.
- **Hunting**: anything* but Deinonychus and the hidden Deinosuchus. With its teeth it beats a Carnotaurus* and loses to a T. rex* and a Brachiosaurus*.
- **It keeps out of other animals' way***, unless it has no choice or needs to eat*. See "Keeping clear of other animals" below.
- **Big animals that want its life**: one alone it holds with the rifle, or fights with its teeth if that will do. From two at once it runs before the second is upon it, and so it does from one it can't bite down once it is under 65% health. It works out for 20 directions how the
  chase would go for 4 seconds and takes the best. If it can live to finish a shot at the one upon it, it finishes it first. The pursuer gives up as with any animal that runs. (Before, it ran from where the *spy* was, sometimes straight at the T. rex.)
- **The rifle on animals**: 50* and a stun of 2 s*, and it fires every 1.5 s, so a T. rex on its own is held for good*. Each shot is heard 2,600 away and
  draws curious dinosaurs*.
- **The yell***: reaches 4,171 (a ninth of the map*). Parasaurolophus and Utahraptor size and smaller run*. Used to clear a body it wants, at most every 170 s. Its other roars: see "What one sounds like".
- **Rivals***: a T. rex or Carnotaurus that sees one fighting within 900 may take it for a rival and attack it: 55% likely at middling
  Aggression, 9 points more or less for each point of Aggression.
- **Deinonychus***: neither ever attacks the other.

## Keeping clear of other animals (Jon, evening of 26 Dec 2026)

It fights another animal only if it must or if it needs the meal*. In code: `stands_to`, `runs_from_beasts`, `minds_animals`, `meat_for` and `quarry_for` in `killer_fight.rs`.

- **One that gets away keeps going** (Jon, 31 Dec 2026: "sometimes when fleeing, hunters just stand there very close to whatever injured them"). A hunter drawing off, or under 60% of its health outside a fight, no longer stops to fire the straight laser at the animal chasing it; the laser is fired standing, so it stood there. It still does when it is stuck, and at an animal about as fast as itself (a Carnotaurus), which would run it down. When water is in the way it looks for another way off instead of staying where it is. In missions too (`gets_away` and `way_off` in `killer_fight.rs`).
- **It walks round them**: up to 290 clear of big hunters that are awake, 150 of others that could hurt it, and it steps aside for one about to walk into it.
- **One that warns it, or comes for it, it gets away from** before it is close (`TOO_NEAR`, 230), waking from a nap or leaving its meal to do so. That is not a "forced retreat" on the end screen: those are only fights it had to leave.
- **It stands and fights** only when it needs the meal it is at (hunger under `NEEDS_IT`, 28 of 100), is in the middle of a fight with him, is stuck, has been chased for more than 14 s (`RUNS`), or the animal is as fast as it is.
- **It hunts to eat**, not to top up: only when it is hungry, hurt or has a wound to be rid of. It picks prey that is not armoured, not a big meat-eater and has no big hunter near it, unless it is starving; and it runs its prey down and bites, so that no shot is heard. The rifle is for giants and
  for what it can't catch.
- **It leaves a body to a big hunter that is awake by it**, unless it needs that meal.
- **It never fires with another animal in the line**, and yells to clear its way only when it can't get by.

*Measured* (`--spy-test hunt-beasts`; 12 islands, 30 minutes each, two hunters and nobody to hunt; for each hunter an hour):

| | Before | Now |
|---|---|---|
| Animals killed (of those, for food) | 15.2 (11.7) | 12.3 (12.2) |
| Shots at prey | 33.5 | 4.7 |
| Shots at other animals | 71.9 | 4.4 |
| Rivals that came for it | 3.5 | 2.3 |
| Animals it had to stand up to | 10.9 | 1.3 |
| Health lost to animals | 221 | 101 |
| Seconds with an animal after it | 106 | 34 |
| Seconds near a big hunter that is awake | 255 | 118 |
| Hunters killed by animals | 0.1 | 0.2 |

One run of the 12 islands to the next differs a good deal in the smaller figures (the health lost was 45 and 53 in two earlier runs with the same rules). The last row is one or two deaths in 12 hunter-hours either way.

## Its temper (Jon, evening of 26 Dec 2026)

Jon asked for a chance that they don't do the good or rational thing*, above all when they are frustrated because they haven't spotted him*, such as a change of strategy* or a look behind a door at random, with scant evidence that anybody is there*.

- **How frustrated it is** (`vexed`, 0 to 1) grows with the time since it last saw him, or since it came: calm for the first 4 minutes, quite furious after 20. The one of them has less patience than the other. Seeing him calms it.
- **Whims.** Every 45 s in which it has had no news of him for a minute, it may do something that isn't the best it could do: 4% likely when calm, 34% when furious.

| Whim | What it does |
|---|---|
| A house at random* | Goes to any house within 900 and looks inside, with next to nothing to say he is there. For one in four of these it picks a house with a street door that is made fast, if there is one so near, and tries that door first (`SHUT_FAST`): nearly every house has another way in, so before 27 Dec 2026 none ever came to such a door on a whim in 4 hours of searching. It batters it down 10% of the time when calm, 40% when furious (`BATTERS`): seldom*, about once in 6 hours of a furious one's searching |
| Doubles back | Goes back to where it has been |
| Another settlement* | Leaves that part of the island and tries another settlement, 1,200 to 6,000 off |
| Lies in wait* | Stops searching and waits by a road, or where it is, for 40 to 90 s |

- **It is luck if that finds him.** A whim is thrown with the hunters' own dice and goes by nothing but what the hunter knows; part 16 checks that a furious one still walks the same way wherever he is. Any fresh news ends it.
- **How he can tell**: a frustrated one roars half the time it changes its mind. The Tracking Test shows its temper and its whim, the recording has a `whim` line for each, and the end screen tells of them in the hunter's story.
- **Hurts and stuns in the recording** (27 Dec 2026): his own hits are `hit` ("by you, from N away"; they read "bitten by a Dryosaurus" before) and each stun is `stunned`, with what did it.

## What is kept about each, and the end screen (Jon, 26 Dec 2026)

- **The recording** (`src/track.rs`, read with `tools/read_track.py`) has a line for each thing a hunter senses, decides and does*, with where it was and how far from him (`hk`), besides where each is once a second and what it goes by (`killers`, `knows`). At the end comes the file on each (`hk_file`). It is kept for good* as it doesn't slow the game (see "Measured", below).
- **The end screen***: beside the map, how often they found him and what led them, **how many animals they killed and what kinds***, **how often they were forced to retreat***, **how many injuries they took***, each with how many of those were his doing; and a page for each hunter with its hunt, line by line.
  `ISLA_SPY=won ISLA_PAGE=hunters --screenshot` (or `ISLA_SPY=dead`, with `ISLA_FRAME=260`) shows that page with made-up numbers.
  Their page has Jon's painting of one* (28 Dec 2026), won or lost, under the list and as large as the window lets it be; what is written keeps
  its own dark panel beside it. The original is `assets/sprites/source/hunter_killer_art.jpg`; the game carries `assets/sprites/hunter_art.jpg`, the
  same size saved again at quality 85 (336 KB, a third), read only when the page is first opened (`painting` in `src/spy_end.rs`).

## Spiteful dinosaurs (Jon, 26 Dec 2026)

Ordinary dinosaurs that hunt him can have the rare trait **Spiteful***: aggressive* ones (Aggression 7 or more), one in two of those. That is about two hunting dinosaurs in eleven*: 132 of 864 on six islands (15%). (Until later on 26 Dec 2026 it was one in eleven.) Only meat-eaters
have it, Deinosuchus too since 29 Dec 2026 (Jon; 8 of those 132), not Troodon or anything that eats plants.

- **What it does**: when one loses sight of him it follows his footprints by the same rules as the hunter killers*: every print on mud and sand, odd ones on grass that point the way, none on roads, rock, floors or in water. It walks at 55 at most,
  as they do on a trail. When it sees him again it goes for him. The trail begins where it last had him in sight, and it sets out the way he was going then (until 28 Dec 2026 it took up only prints of the last 20 s, though it first looks about for him for 20 s and more: he and those prints were
  long gone, and it gave up after 10 s or so). Where the prints stop it goes on the way the last one pointed, as a hunter killer does, and then once round that print, 240 out, and once more 480 out, before it gives up; a road or water ends the going on, not the ring.
- **Better at it*** (2 Jan 2027): it goes straight to his freshest print, smells his steps of the last 60 s where there is no print, walks at 69 at most and casts about in three rings. Over grass, 15 s behind him, it now catches up 65 times of 68 (before 22). A Deinosuchus tracks as before. Dinosaurs have grudges against each other too, in every mode: "Wary of each other, and grudges" in MECHANICS.md.
- **It calls out*** (29 Dec 2026) as it sets out on his track and then every 12 to 22 s, in its own kind's voice (its call, and one time in three its threat), so he can hear that it is after him, and from where. Other animals take no notice of it.
- **A Deinosuchus*** tracks him in its own way (how is Claude's): it goes no more than 450 from fresh water after him (200 after any other prey), and water doesn't stop it. Where his trail goes further inland, or gives out, it goes back to the water nearest there and lies in wait for him, silent and
  without the sign over its head, for the rest of its 7 minutes; if he comes back within its reach and it sees him, it goes for him.
- **It doesn't sleep on it** (29 Dec 2026): until then a well-fed one, or a Deinosuchus by day, could lie down in the middle of the chase or the moment it lost him. Now only one that can hardly keep its eyes open (sleep need over 96) does.
- **When it gives up**: when hungry* (under 20 of 100) or thirsty (18); in a bad position*, which is under 45% health, a serious wound, a broken leg, something mightier awake within 300 (a hunter killer counts), or 2,200 from its pack; after some distance* walked on his track (9,000, and 1,500 more for
  each point of Aggression over 7; 1,500 and 300 until 28 Dec 2026, half a minute's walk) or 7 minutes; or when the prints give out.
  (More persistent* since 1 Jan 2027: until then 30, 25, 55%, 1,400, 5,000 and 1,000, and 4 minutes, with one ring round the last print. Over grass the six kinds now keep at it for 115 to 135 s, before 56 to 69.)
- **How he can tell**: a line on the screen when it sets out and when it gives up, if he can see it or it is within 260, and an amber sign with two footprints over its head. Its card says "spiteful" under *By nature*.
- **Its life story tells of it***: that it flew into a burning rage when the spy got away, that it caught up with him, and how it ended: it gave up (from hunger, wounds, distance, for its pack, before something mightier, or because the trail ran out), caught and killed him, was killed by him or by something
  else with its rage still burning, or never had its revenge because he got off the island or something else killed him. The end screen has a page for the animals that were in a rage at him and that he didn't kill; those he killed tell it on their own page.
- It works with or without hunter killers in the mission. In The Living Island and the Tracking Test nobody tracks anybody this way, and no random number is drawn for it. `ISLA_SPITE=off` leaves it out. The trait comes from the animal's number and is not inherited.
- **Tested** (`ISLA_PART=12`, a Carnotaurus 30 s behind him): on mud and sand all 12 came up with him again, on grass 1 of 12. All gave up when made hungry, hurt or faced with a T. rex, and one without the trait never set out.
- **Tested as it happens in play** (`ISLA_PART=28`, `ISLA_KIND=<species id>` for one kind; 28 Dec 2026): he is 15 s ahead and it looks for him by its own hunting first. Over grass the six kinds held on for 10 to 12 s before (Baryonyx 45) and caught up with him in none of 64; now for 56 to 59 s (Baryonyx 117) and
  21 of 64. On sand and mud Deinonychus came up with him 0 of 6 times before and 6 of 6 now, Utahraptor 3 of 6 and 6 of 6. The rest lost him where he left no print for a long way.
- **Deinosuchus** (`ISLA_PART=29`): along the bank 4 of 4 came up with him; where he went inland 8 of 8 stopped (at most 415 from water) and lay in wait in or by the water; when he came back 8 of 8 went for him.

## Trying it

- The first screen has **Hunter killers: none / one / two** for the next mission, and **Tracking Test** (or key 4).
- **Testing room*** (Jon, 27 Dec 2026; `src/test_room.rs`; key 5, not on phones): the spy with a full pack among the houses of a settlement, and one hunter in full health coming for him from round a corner. The other animals are gone, but for 16 small ones and 4 bodies 900 to 1,900 away,
- **Stronger pulses, in missions since 31 Dec 2026*** (Jon, 30 Dec 2026: "not utilising its pulse weapons enough. Have it do 2m area of effect damage and fires more frequently", "let me test it with the spy in the testing room"). `Hunt::stronger`, on everywhere (`strong()` in `killer.rs`, `ISLA_STRONGER=off` to compare); the testing room can take them away (U, or before it opens; kept for the next time). Since later that day ("the green 3 projectile homing bursts, that should be the one that is omnidirectional and does aoe. The straight laser should only be forward firing") it is the green pulses that burst and go to any side, and come before the rifle: `BURST_HURTS`, `BURST_FROM`, `FLIES_ON`, `knows_well` in `killer_green.rs`, `BURST`, `SOON_GREEN` in `killer_fight.rs`. The rifle is as in missions but for `SOON` and `QUICK`. The commandos' roll out of their way is `rolls_clear` in `commando.rs`. The figures are in MECHANICS.md. `hunt-room` tests them. With them it also chooses between two ways to fight (Jon, 30 Dec 2026; `killer_choice.rs`, `ISLA_CHOICE=off`): `weighs` has the reasons, `chooses_style` turns them into a chance, `skirmish_on` is the skirmish; the other way is its patterns as before. The PLAYS line of `hunt-room` counts the choices.
- **The commando*** (Jon, 28 Dec 2026: "make an AI clone of me based on my fighting style, give the option in the test to spawn a hunter, or the commando, or both"; `src/commando.rs`). Only in the testing room, chosen before it opens (H, C or B; `Foes`); H in the room brings back whoever was chosen. He is a second `Spy` with the player's body, chosen pack, guns, wounds and bandages, moved by the same `move_spy`; while he acts he takes the player's place in `World::spy` (`swap_men`). With both, the hunter has the player for its only target* and neither hears the commando nor minds who shot it; its blasts and pulses hurt him if he is in their way. He goes for either (`HUNTS_HUNTERS`). A man loses 24 by a revolver round, 12 by a rifle round, 30 by an arrow and 34 by the machete*, 1.6 times that by a critical hit*; bursts and smoke don't stun men*. He goes by sight, sound and memory, and after 35 s without a trace he takes up the search somewhere near the player*. On him, while the player sees him: a red circle that fills as he takes aim, a gold one as he winds up the revolver (Jon).
  - *Measured against Jon's fights* (`--spy-test commando`, 24 fights on island 3 in which he plays Jon's part; Jon's first 18 in brackets): walks 66% of the time (69), crouches 15 (11), sprints 12 (7), stands 7 (9); rifle hits 59% (59), revolver 48 (38), first shot by revolver 54 (71); 2.7 rolls a fight (3.8). He beats the hunter in 3 of 24. Jon beat it in 14 of 21, but mostly earlier and weaker versions of it, and lost the last two of them.
  so that it can run off, eat and come back. H brings it back unhurt, O heals him and refills his pack. Before it opens he chooses his rounds, arrows and bandages*: Depleted, Usual (5 rounds in the revolver and 5 to spare*, 30 in the rifle and none to spare*), Fully stocked, or each by itself; the choice is kept, and O refills to it, N changes day and night, a line says when it has given up the fight and searches for him again (`room_tells`)*, J plays each hunter music in turn. Nothing is saved. `ISLA_SPY=test-room` with `--screenshot` shows it.
  *Checked* (`ISLA_PART=18`, 2 islands, 6 tries each): hurt to a third it ran off every time, some 2,600 away, and was at 94 to 100% health within 4 minutes, but hadn't come back by then. Standing still, he is down to half health in 4.5 to 11 s.
- **Tracking Test***: The Living Island with a decoy who walks long ways from settlement to settlement. He can't be hurt and other
  animals ignore him; the hunters hunt him, and Deinonychus can still tell on him. There are no hunters until the first press of *He finds a shard*, which also brings Mission Control's message. Buttons: *He finds a shard*, *Make him sleep* (1, 3, 5 or 7
  hours) and *Wake*, *Move him far away*, *1 hunter / 2 hunters*, *Few prints / Many prints*, and *Their minds*, which draws each one's guesses (dots), last clue (ring), goal (line), field of view and sign. Its lines of text say what it is about, how tired it is and what temper it is in.
  "Would have killed him" counts how often he would have died; he is then moved far away and it begins again. The usual speeds and time skips work. An
  island with a decoy on it can't be saved.
- `ISLA_KILLERS=off|1|2` sets how many for any run. `ISLA_SPY=hunter|hunter-night|hunter-peace|hunter-gear|hunter-door|hunter-sneak|hunter-found|hunter-far|hunter-thunder|spiteful|tip-sneak|first-shard|scream|warning|hunter-dead|roar|hunter-kills` with `--screenshot` shows them
  (`ISLA_SECS` seconds into a message, `ISLA_WAY=<degrees from east>` for the roar, `ISLA_FRAME=15` catches the rifle charging, `ISLA_HOUR=1` makes it night);
  `ISLA_TRACK=<minutes>` with `--screenshot` shows the Tracking Test. `ISLA_LINEUP=<zoom>` shows all four hunters in a row beside the raptors (`ISLA_HOUR`, `ISLA_SPOT=<n>` for another place).

## Checking it

```
ISLA_SEED=3 ISLA_GUN=rifle ./target/release/isla_mesozoica --spy-test hunt-room         # many fights in the testing room (ISLA_TRIES, ISLA_PLAYER=ordinary or opener, ISLA_SECS, ISLA_BURSTS=2: it knows his opening, ISLA_SHOW=1, ISLA_JOTS=1: the diary)
ISLA_SEED=5 ISLA_FROM=0 ISLA_TO=40 ./target/release/isla_mesozoica --spy-test hunt-film    # looks for a fight with every weapon; ISLA_FILM=<file> with --screenshot and ISLA_TRY=<n> films it (raw rgb24, 15 a second, upside down)
ISLA_SEED=3 ./target/release/isla_mesozoica --spy-test hunters          # the rules; ISLA_PART=0-8 or 10-26 runs one part (20: his burst, vanishing, the last charge; 21: the patterns; 22: hurt from inside a house; 23: corners and adrenaline; 24: his steps on a floor; 25: walking off, and going from cover to cover; 26: prints that give out)
ISLA_SEED=3 ISLA_PLAYER=careful ./target/release/isla_mesozoica --spy-test hunt-sim     # one mission by a stand-in
ISLA_SEED=3 ISLA_MINUTES=30 ./target/release/isla_mesozoica --spy-test hunt-decoy       # the Tracking Test without a window
ISLA_SEED=3 ISLA_HOUR=13 ./target/release/isla_mesozoica --spy-test hunt-sneak          # can he get past one? (ISLA_TRIES, ISLA_SHOW=on)
ISLA_SEED=3 ISLA_PRINTS=many ./target/release/isla_mesozoica --spy-test hunt-trail      # does it catch up along his tracks? (without ISLA_PRINTS: few)
ISLA_NEEDS=on ISLA_COLD=on ./target/release/isla_mesozoica --spy-test hunt-trail           # hungry and tired, its trail gone after 20 s: how long before it eats or sleeps?
ISLA_SEED=3 ISLA_TRIES=110 ./target/release/isla_mesozoica --spy-test hunt-nights       # is he found asleep? doors shut, made fast, open, with a fire (ISLA_FURIOUS=1: by a furious one)
ISLA_SEED=3 ISLA_TRIES=12 ./target/release/isla_mesozoica --spy-test hunt-doors         # what makes them break down a door that is made fast? (ISLA_HUNCH=1: only on a hunch; ISLA_SHOW=1: the diary)
ISLA_SEED=3 ISLA_TRIES=20 ./target/release/isla_mesozoica --spy-test hunt-pier          # do they go up the pier, and find him there?
ISLA_SEED=3 ISLA_TRIES=12 ./target/release/isla_mesozoica --spy-test hunt-after         # he goes after a hurt one that got away: does it stand and wait, or walk into him? (ISLA_SHOW=1: twice a second)
ISLA_SEED=3 ISLA_NEAR=90 ISLA_FROM=210 ./target/release/isla_mesozoica --spy-test hunt-duel  # does it look after itself against a good shot? (how far off and how healthy it begins)
ISLA_SEED=3 ./target/release/isla_mesozoica --spy-test hunt-still                       # no hunters: how often do other animals find him keeping still? (10 minutes)
ISLA_SEED=3 ISLA_MINUTES=30 ./target/release/isla_mesozoica --spy-test hunt-beasts      # how much have they to do with other animals? (ISLA_SHOW=1: their diaries)
python3 tools/hunt_sims.py runs --seeds 1-24 --styles careful,ordinary --hunters off,1,2 --out runs.jsonl
python3 tools/hunt_sims.py paths recording.json --tries 3 --hunters 1,2  # a player's own recorded routes
python3 tools/hunt_sims.py runs --spared --seeds 1-8 --hunters 1,2       # other animals leave him alone (ISLA_SPARED=on)
python3 tools/hunt_sims.py sum runs.jsonl
./target/release/isla_mesozoica --sound-music                            # what can be heard over their music
python3 tools/read_track.py recording.json                               # a real run: what the hunters did, minute by minute
```

The stand-in players (`Style` in `killer_test.rs`) react only to what a player could see or hear. *Careful* keeps to roads, hides and shoots only
when cornered; *ordinary* shoots back and dodges some pulses; *fighter* goes for them; *oblivious* does nothing about them.
A recording made with the play tracker is private to whoever played it: keep it out of the repository.

## Missions with hunters that get away for good (evening of 27 Dec 2026)

The same 16 missions as in the next section, before and with: going by what it hears as it gets away, no way to food past him, a yell each time one joins a fight, and a thunderblast that cuts his fan short:

| | One hunter, before | now | Two hunters, before | now |
|---|---|---|---|---|
| Got away | 7 of 8 | 7 of 8 | 6 of 8 | 8 of 8 |
| Died | 0 | 0 | 1 (a Deinonychus) | 0 |
| Ran out of time or got stuck | 1 | 1 | 1 | 0 |
| First met after | 19 to 34 min; twice never | 18 to 47 min | 15 to 36 min; once never | 15 to 34 min |
| Meetings a mission | 1.3 | 1.8 | 3.4 | 4.1 |
| Health they took off him a mission | 31 | 3 | 43 | 58 |
| Yells, all missions | 15 | 26 | 35 | 43 |
| Hunters that died | 1 of 8 (shot) | 0 | 2 of 16 (one shot, one by a Carnotaurus) | 1 of 16 (a Carnotaurus) |

- **As hard as before, as far as 16 missions can tell** (15 got away, 13 before). No hunter killed him.
- They were played before the T. rex got faster (pull request 119); with other animals leaving him alone that should matter little, but it was not measured.
- **Not tested**: played by a person, listened to, or on a phone.

## Missions with hunters that look after themselves (later on 27 Dec 2026)

The same 16 missions as in the next section (islands 1 to 4, careful and ordinary, other animals leaving him alone), before and with: fresh word of him before a meal, breaking off for good, the thunderblast and its ten seconds, and real roars at every shard:

| | One hunter, before | now | Two hunters, before | now |
|---|---|---|---|---|
| Got away | 7 of 8 | 7 of 8 | 7 of 8 | 6 of 8 |
| Died | 0 | 0 | 1 | 1 (a Deinonychus) |
| Ran out of time or got stuck | 1 | 1 | 0 | 1 |
| First met after | 20 to 48 min; twice never | 19 to 34 min; twice never | 14 to 30 min | 15 to 36 min; once never |
| Meetings a mission | 2.3 | 1.3 | 3.0 | 3.4 |
| Health they took off him a mission | 23 | 31 | 72 | 43 |
| Hunters he shot dead | | 1 of 8 | | 1 of 16 |

- **About as hard as before**, as far as 16 missions can tell. No hunter killed him.
- They were played before the new rule for doors that are made fast. What that does to a man asleep was measured by itself (`hunt-nights`, 440 nights each): behind fast doors he is found in 6% of nights with a hunter that already searches the settlement (6% before), and by a furious one in 6% (7% before).
- **Not tested**: played by a person, listened to, or on a phone.

## Missions with hunters that see nearly as far as he does (27 Dec 2026)

Jon: "Make his vision comparable but slightly less than the players, feels like hunters are a bit short sighted", and where it was equal already, to leave it: so by day 570 (it was 430; he sees 620), at night 237 as it was (he sees 250). Walls, plants, hills, cover and stance take off as much as before.
A flare gives them the sight they have by day, which is about what it gave them before (537). The eye over his health counts them in while there is one, and the warning shows for one past the edge of the screen.
The same 16 missions as in the next section, before and now:

| | One hunter, before | now | Two hunters, before | now |
|---|---|---|---|---|
| Got away | 8 of 8 | 7 of 8 | 5 of 8 | 7 of 8 |
| Died | 0 | 0 | 2 | 1 (bled to death) |
| Ran out of time or got stuck | 0 | 1 | 1 | 0 |
| First met after | 18 to 49 min; twice never | 20 to 48 min; twice never | 16 to 41 min; once never | 14 to 30 min |
| Meetings a mission | 2.1 | 2.3 | 2.5 | 3.0 |
| Health they took off him a mission | 41 | 23 | 56 | 72 |
| Hunters killed by dinosaurs | 0 of 8 | 1 of 8 | 1 of 16 | 1 of 16 (both Carnotaurus) |

- **No harder, as far as 16 missions can tell** (14 got away, 13 before). With two he met them somewhat sooner and more often.
- **Found asleep** (`hunt-nights`, 440 nights each way): behind shut doors 9% (8% before), fast ones 6% (5%), open ones 17% (17%), with a fire 14% (12%). **The pier**: 22 of 240 searches (25 before).
- **Checked too**: all rule checks (two were set up for the old sight or for one moment that hangs on chance, and now allow for that), the unit tests, a mission and the Tracking Test in a desktop browser, and The Living Island, which came out the same as before on two islands over a day.
- **Not tested**: played by a person, listened to, or on a phone.

## Missions with hunters that avoid other animals and have a temper (evening of 26 Dec 2026)

The same 16 missions (islands 1 to 4, careful and ordinary, other animals leaving him alone) as in the next section, before and now:

| | One hunter, before | now | Two hunters, before | now |
|---|---|---|---|---|
| Got away | 8 of 8 | 8 of 8 | 4 of 8 | 5 of 8 |
| Died | 0 | 0 | 3 | 2 (a hunter; a shock trap) |
| Ran out of time or got stuck | 0 | 0 | 1 | 1 |
| First met after | 19 to 39 min; once never | 18 to 49 min; twice never | 16 to 30 min; once never | 16 to 41 min; once never |
| Meetings a mission | 2.0 | 2.1 | 4.3 | 2.5 |
| Animals killed by each hunter (for food) | 9.8 (7.1) | 8.9 (8.9) | 9.1 (6.8) | 8.8 (8.8) |
| Rivals that came for each | 3.6 | 1.0 | 1.9 | 1.8 |
| Doors broken down a mission | 0.5 | 0.1 | 1.1 | 0.4 |
| Hunters killed by dinosaurs | 0 of 8 | 0 of 8 | 0 of 16 | 1 of 16 (a Carnotaurus) |
| Hunters he shot dead | 0 | 1 of 8 | 2 of 16 | 1 of 16 |

- **As hard as before, as far as 16 missions can tell** (13 got away, 12 before). They kill only to eat now. With two he met them less often, which may be chance. Not looked into.
- **Found asleep** (`hunt-nights`, 440 nights each way; "furious": after 25 minutes without a sight of him, `ISLA_FURIOUS=1`): behind shut doors 8% (furious 9%, before 6%), behind fast ones 5% (7%, before 5%), with doors open 17% (17%, before 19%), with a fire 12% (13%, before 10%). So a random look into a house stays rare luck.
- **The pier** (`hunt-pier`): 25 of 240 searches (33 before). **Getting past one** (`hunt-sneak`, 8 islands, 96 tries each): with his wits about him 81% by day and 78% at night (80% and 76% before).
- **Checked too**: all rule checks (`hunters` parts 0 to 8 and 10 to 16, `rules`, `kit`, `smoke`, `tree`), the unit tests, and The Living Island, which came out the same as on `main` on two islands over a day and a half.
- **Not tested**: played by a person, listened to, or on a phone.

## Missions with the changes after Jon's own run (26 Dec 2026)

The same 16 missions (islands 1 to 4, careful and ordinary, other animals leaving him alone), with the high bar for breaking doors, fast doors about, smoke, wounds that a meal heals only half the time, and silent shards:

| | One hunter | Two hunters |
|---|---|---|
| Got away | 8 of 8 | 4 of 8 |
| Died | 0 | 3 (a hunter; a shock trap; a Deinonychus) |
| Ran out of time at the dock | 0 | 1 |
| First met after | 19 to 39 minutes; once never | 16 to 30 minutes; once never |
| Harm the hunters did him a mission | 0 to 138 | 0 to 175 |
| Doors broken down a mission | 0.5 (in 2 of 8 missions) | 1.1 (in 6 of 8) |
| Hunters killed by dinosaurs | 0 of 8 | 0 of 16 |
| Hunters he shot dead | 0 | 2 of 16 |

- 12 of 16 got away, against 13 before: no real difference in all. With two it was 4 of 8 against 6, too few to tell from chance.
- No dinosaur killed a hunter, against 6 of 24 before. That may be chance, or that they now stop to eat when hurt. Not looked into.
- **Speed**: writing down what the hunters do takes 0.002 ms a frame, and the Tracking Test without a window runs as fast as without it (6 minutes in 12 to 13 s either way).
- **Checked too**: all rule checks (`hunters` parts 0 to 8 and 10 to 15, `rules`, `kit`, `smoke`, `tree`), the unit tests, and The Living Island, which came out the same as before with the same seed. After these missions one more thing was put right: a door broken in a house far away woke him and told him it was down.
- **Not tested**: played by a person, listened to, or on a phone.

## Missions now that they come with the first shard (later on 26 Dec 2026)

The same 16 missions as in the next section (islands 1 to 4, careful and ordinary, other animals leaving him alone), with none before the first shard, their roars, and twice as many Spiteful animals:

| | One hunter | Two hunters |
|---|---|---|
| Got away | 7 of 8 | 6 of 8 |
| Died | 0 | 2 (a hunter; bled to death after a fight with them) |
| Stand-in got stuck | 1 | 0 |
| First shard taken after | 7 to 9 minutes | 7 to 9 minutes |
| First met after | 13 to 37 minutes | 16 to 29 minutes |
| Harm the hunters did him a mission | 0 to 50 | 0 to 130 |
| Hunters killed by dinosaurs | 3 of 8 | 3 of 16 |
| Hunters he shot dead | 0 | 2 of 16 |

- 13 of 16 got away, 12 of 16 before: no real difference, and still on the gentle side for a player nobody else hunts. What to change first if a person finds so too is in the next section.
- Dinosaurs killed 6 of the 24 hunters (Carnotaurus 3, T. rex 2, one not recorded), against 2 of 24 before. It may be chance; roaring more often may also draw rivals. Not looked into.
- **Checked too**: all rule checks (`hunters` parts 0 to 8 and 10 to 13, `rules`, `kit`, `smoke`, `tree`), the unit tests, and a run of The Living Island, which came out the same as on main. In Chromium on a computer the voice and all four pieces of music played in the right order.
- **Not tested**: played by a person, listened to, or on a phone.

## Missions after the changes of 26 Dec 2026

16 missions by the stand-in on islands 1 to 4 (careful and ordinary), other animals leaving him alone (`--spared`), with everything above, scattered prints, and the Spy's Tale balance of 26 Dec (0.6 s to dodge a blow):

| | One hunter | Two hunters |
|---|---|---|
| Got away | 5 of 8 | 7 of 8 |
| Died | 2 (a hunter; an ordinary Deinonychus) | 1 (bled to death) |
| Stand-in got stuck | 1 | 0 |
| First met after | 16 to 22 minutes | 7 to 23 minutes |
| Meetings in all | 19 | 25 |
| Harm the hunters did him a mission | 10 to 145 | 32 to 121 |
| Hunters killed by dinosaurs | 0 of 8 | 2 of 16 |

- **They find him in every mission but let him live more often than on 25 Dec** (one hunter 4 to 6 of 8, two 2 of 8, on older islands and with a shorter time to dodge, so it isn't like for like). That two look gentler than one is chance: eight missions each can't tell them
  apart. If they turn out too gentle for a person, the first numbers to try are `LULL_HIT` and `SMARTS` in `killer_fight.rs` (how long they hold back) and `ODD_PRINT` in `killer.rs`.
- **Dinosaurs still foil them**: a T. rex or Carnotaurus came for a hunter because it saw it fight 57 times, 4 of those in the middle of its fight with him; twice a Carnotaurus bit one there. Both hunters that dinosaurs killed fell to a Carnotaurus, one of them in just such a fight. The
  stand-in shot a third dead at 7 minutes. Before they learned to leave animals alone and to run the right way, 6 of 20 were killed by dinosaurs, two pairs within 5 minutes.
- **Spiteful dinosaurs**, 8 missions without hunters in which every animal was free to hunt him: one set out on his track 3 times, in 2 of the missions, and none caught him. If that is too rare to notice, `RARE` and `FIERCE` in `spite.rs` set it.
- **Not tested**: played by a person, on a phone, or with sound. Jon's recorded routes were not run again.

## What the simulations showed (25 Dec 2026, before those changes)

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
kill), `EYES` and `HEARS_GUNS`; for sneaking `SURE`, `SURER`, `FOCUS` and `EDGE` in `killer_sense.rs`; for tracks `ODD_PRINT`. A recording of a real run, read with `tools/read_track.py`, is worth more than any of the tables above.

## Art and sounds still to be made (for Jon)

The hunter itself is Jon's own art since 25 Dec 2026. Everything it carries or leaves is still a placeholder, simple shapes drawn in code.

### Pictures
Seen from above like the rest of the island, transparent background (PNG), light from the top left, in the style of `new_species_parts.png`.

| # | Picture | What it should show |
|---|---|---|
| 1 | ~~Hunter killer, parts sheet~~ | **Done** (25 Dec 2026) |
| 2 | ~~Pulse rifle for its back~~ | **Done**: it is part of the bodies |
| 3 | Damaged hunter killer (if you like) | The same row with plates torn off and sparks, for when it is under half health |
| 4 | Trail cam | A small camera on three legs, seen from above, lens to the right. Five versions: working (green light), alarmed (red light), switched off (dark), with an arrow in it, and shot to pieces |
| 5 | Shock trap | A flat round trap with four prongs. Two versions: dark, and lit blue |
| 6 | Grenade | Small and round with a red light. Two versions: light off, light on |
| 7 | Flare | A burning flare on a small parachute, and a soft round orange glow |
| 8 | Pulse | A short red-white bolt pointing right, and a flash for where it hits |
| 9 | Explosion | 6 to 8 frames in a row, about 190 units across in the game |
| 10 | Electric sparks | 4 frames, for the shock trap and for stunned animals |
| 11 | Boot print | One left and one right, and the same two in blood |
| 12 | Portrait (if you like) | Its head from the side, for tips. (The end screen has Jon's painting since 28 Dec 2026) |

### Sounds
MP3, one file for each take, named as below with `_1`, `_2` and so on. Put them in `assets/sounds`; each then replaces its stand-in by itself (`STAND_INS` in `src/audio.rs`).

| Name | Takes | What it should be | Stand-in now |
|---|---|---|---|
| `killer_contact` | 3 | It has found you: a raptor scream with a metallic, distorted edge. Loud, 1.5 to 2 s | Utahraptor threat |
| `killer_wonder` | 3 | It has half noticed you: a short questioning click and growl, as if to say "what was that?", under 1 s. **Matters most of the new ones: it is the player's warning** | Deinonychus alarm |
| `killer_lost` | 2 | It has lost you: an annoyed snort and a servo whirr, 1 s | Deinonychus shut out |
| `killer_chatter` | 5 | Short clicks, barks and radio-like growls during a fight, under 1 s | Deinonychus pack call |
| ~~`killer_yell`~~ | 2 | **Done** (26 Dec 2026) | |
| `killer_rush` | 2 | A snarl as it charges with its teeth, 1 s | Utahraptor pack call |
| `killer_hurt` | 3 | A yelp mixed with sparks or grinding metal, under 1 s | Utahraptor hurt |
| ~~`killer_retreat`~~ | 1 | **Done** (26 Dec 2026) | |
| ~~`killer_death`~~ | 2 | **Done** (26 Dec 2026) | |
| `killer_charge` | 1 | The rifle charging: a whine that rises for **exactly 1.5 s**, and holds its note for the last 0.3 s, when the aim is set | Room scan |
| `killer_pulse` | 3 | The shot: a hard electric crack with a long echo | Gun echo |
| `killer_hit` | 2 | The pulse hitting a body: a sizzle and a thump | Breaking bone |
| `killer_green_charge` | 1 | The green pulses gathering, 0.7 s | Room scan |
| `killer_green` | 1 | Three slow pulses let go | Locator ping |
| `killer_green_hit` | 1 | One bursting on a wall or a body | Bullet hitting a wall |
| `killer_laser` | 1 | The peaceful blue laser: a soft hum with a warble, 2.5 s | Radio call |
| `killer_flare` | 1 | A flare fired and catching light, 1.5 s | Smoke burst |
| `killer_trap` | 1 | A shock trap set down and arming: a click and a rising beep, 1.2 s | Battery swap |
| `trap_zap` | 2 | An electric shock, 0.5 s | Battery |
| `grenade_throw` | 1 | A pin and a throw, 0.5 s | The old sound of a stone thrown |
| `grenade_beep` | 1 | One short high beep (the game repeats it, faster and faster) | Button click |
| `grenade_blast` | 2 | An explosion, 2 s | Rifle shot |
| `cam_alert` | 1 | A trail cam that has seen you: two quick electronic chirps | Shard chirp |
| ~~`radio_hunters_two`~~ | 2 | **Done** (26 Dec 2026): Mission Control as two of them come, in two voices | |
| `radio_hunters_one` | 2 | The same for a mission with one hunter, if that choice stays | none (text only) |
| `radio_hunter_dead` | 2 | Mission Control: one is dead, the other isn't. Words still to be written | none (text only) |
| `radio_hunters_dead` | 2 | Mission Control: the last one is dead. Words still to be written | none (text only) |
| `cam_off` | 1 | A small machine powering down, 0.7 s | Battery |

