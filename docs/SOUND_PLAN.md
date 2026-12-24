# Isla Mesozoica sound plan

Dec 21, 2026 · @Dr Jonathan Lim

> Written before Jon's own sounds went in on 24 Dec 2026. The four code fixes below are done; what plays now is in MECHANICS.md, "Jon's own sounds".

## Principles

Every one of the 19 species should sound different, and every sound should come from something the animal is doing in the simulation. Predators stay silent while they hunt. That makes silence itself a warning in the survivor game.

- **Calls are mostly closed-mouth.** Birds and crocodiles are the living groups on either side of dinosaurs, and both make booms, coos, hoots and hisses rather than open-mouthed roars. That makes closed-mouth calls the best-supported guess (Riede et al. 2016).
- **Some species have direct evidence.** Parasaurolophus’s hollow crest worked as a resonator for low, horn-like calls (Weishampel 1981). A fossil ankylosaur voice box (Pinacosaurus, Yoshida et al. 2023) looks bird-like.
- **Non-vocal sounds do most of the work.** Footfalls, eating, splashes, weapons hitting and feathers rustling tell the player what an animal is doing more clearly than calls.
- **Three loudness tiers.** Giants (Brachiosaurus, T. rex, Deinosuchus) carry far and include rumbles you feel as much as hear. Mid-sized animals carry a normal distance. Small ones are quiet and high-pitched.

**What plays now:** 16 placeholder recordings, re-pitched per species: deeper for giants, higher for small animals. Each species has three voice kinds: call, alarm and growl. Footfalls, eating and the ambient sound are generated in code.

## Actions every species shares

This table covers 24 behaviours from the simulation. Twelve have no sound or the wrong one today. The per-species table below says what each species’ version should sound like.

| Action | When it happens in the game | Sound it should make | What plays now |
| --- | --- | --- | --- |
| Walking, running | Any movement | Footfalls scaled by weight and speed; splashes when wading | Generated footfalls, with a wet version |
| Grazing, browsing | Grazing, foraging | Chewing that differs by plant: ferns tear, horsetails snap, cycads crunch, conifers crack | One generic chewing sound |
| Feeding at a kill | Feeding on a carcass | Tearing, bone crunching, squabbling hisses when several share it | Meat tearing |
| Raiding a nest | Oviraptor and Troodon at eggs | Eggshell cracking, quick gulps | Meat tearing |
| Fishing | Baryonyx in rivers | Splash, jaw snap, fish thrashing, gulp | Gulps |
| Drinking | At rivers and ponds | Lapping and gulping, stopping short when the animal startles | Nothing |
| Resting, sleeping | Rest and sleep | Slow breathing, for giants only and only up close | Nothing (fine) |
| Mating call | Seeking a mate; every 9 s, carries 260 units | The species’ signature call | Call voice |
| Courtship | Courting display | Booms, feather rustling, head clacks, depending on species | Call voice |
| Guarding a nest | A parent at its clutch | Hiss and threat call when anything comes near | Nothing |
| Hatching | Eggs hatch | Peeps from inside the egg, then chirps | Nothing |
| Contact call | Dryosaurus or Psittacosaurus cut off from its group | Short repeated contact call | Call voice |
| Standing sentry | One herd member keeps watch | Quiet until it gives the alarm | Nothing (fine) |
| Alarm, fleeing | A threat is seen and the animal runs; every 4 s at most | Short, sharp alarm call, different for each species | The same grunt for all 19 species |
| Standing its ground | A threat is seen and the animal stays; or an intruder lingers too close | Plant-eaters hiss, huff and snap beaks; predators growl or boom | Roar for meat-eaters, growl for others |
| Fighting off a predator | A plant-eater charges and strikes a hunter | Weapon sounds: club thud, tail swish, horn clash, stomp | Nothing |
| Shove, headbutt | Personal-space scuffle | Body thump and grunt | Growl |
| Sneaking, stalking, lying in wait, following blood | Hunting before the charge | Silence; at most a twig snap if the prey spots it | Silent, but the random chatter can pick these animals |
| Pack charge | The whole pack breaks cover at once | A burst of footfalls and one sharp call | Silent |
| Bite | Each bite in a hunt or fight | Jaw snap and growl; a squeal from the victim | Growl (meat-eaters only) |
| Kill | Prey brought down | The victim’s death cry and a thud scaled to its size; then a low boom from T. rex or Baryonyx | Uses the victim’s species, so plant-eaters die silently |
| Injured | Wounded | Distress call | Nothing |
| Death from other causes | Starving, thirst, old age | Collapse thud scaled to size | Nothing |
| Washed ashore | Recolonisation from the sea | Surf, then the newcomer’s contact call | Nothing |

## Sounds by species

Each of the 19 species gets its own call, alarm and set of other sounds. All 19 are in the game and use placeholder recordings. The last column lists them for the first 12; the 7 added in waves 2 and 3 have theirs in `audio.rs`.

### The first 12 species

| Species | What it does | Calls | Alarm and threat | Other sounds | Placeholder now |
| --- | --- | --- | --- | --- | --- |
| Dryosaurus | Small groups on the open plains; flees early, the group wheels away as one; sentries keep watch | High trills and chirps | Sharp barking chirp, then the whole group runs | Light, fast patter; a rush of feet when the group wheels | High-pitched soft growls |
| Parasaurolophus | Big migrating herds along rivers and coasts; browses 2–5 m up | Low honks resonating through the crest; long hoots on migration | Loud rising honk that carries to other herds | Splashing at river edges; horsetails snapping | Soft growls pitched as honks |
| Ankylosaurus | Solitary and armoured; highlands and dry inland; strikes back with its tail club | Low nasal grunts and honks | Huff and hiss, then the club | Club thud; armour scraping; heavy scuffing walk; tough plants crunching | Grunts |
| Brachiosaurus | Herds in the conifer canopy; moves to the highlands in the dry season; strikes back at attackers | Deep rumbles, felt as much as heard (screen shake or bass) | Deep bellow | Ground-shaking footfalls; branches cracking as it strips them | Deep moans |
| Psittacosaurus | Jungle-floor groups; freezes in cover, dashes from thicket to thicket; breeds fast | Chirruping squeaks; contact peeps from strays | One squeal, then silence while frozen | Beak snipping; scurrying through leaf litter | Chirruping squeaks |
| Oviraptor | Solitary; eggs, shellfish and seeds on the dry plains; raids other species’ nests | Bird-like cackles; soft coos when brooding | Hiss and feather rustle | Eggshells and shells cracking; feather display | High squawks |
| Troodon | Wary, clever jungle omnivore; small prey, eggs and insects | Soft high trills | Sharp chip | Quick snaps at insects; leaf-litter rustle | Soft high chirps |
| Velociraptor | Tight packs in dry country; sneaks up on small prey and charges | Quick high chitters between pack members, never while hunting | Hissing rasp | Sand patter; feather rustle; scuffle with prey | Quick high rasps and chitters |
| Deinonychus | Packs that ambush mid-sized prey at woodland edges | Rasping hiss-growls between pack members | Rasping hiss | Claws on bark; squabbling at the carcass | Rasping growls |
| Utahraptor | Loose packs that ambush large prey in deep jungle | Deep rasping growls | Low hiss | Undergrowth crashing as it charges; heavy claw strike | Deep rasping growls |
| Baryonyx | Solitary and territorial; fishes and lies in wait in rivers | Low, crocodile-like booms with the mouth shut | Hiss with jaws open | Splash, jaw snap, wading | Growls |
| T. rex | Solitary top predator; tracks herds by scent; scavenges; fights rivals for territory | Deep closed-mouth booms and rumbles, not film roars | Low rumble before a charge; bellowing in fights with rivals | Heavy footfalls; bone crunching | Bellows and roars |

### Added in wave 2

| Species | What it does | Calls | Alarm and threat | Other sounds |
| --- | --- | --- | --- | --- |
| Triceratops | Fern prairie and cycads on the plains; T. rex’s main prey | Low grunts and bellows | Snort and huff with a head toss, horns lowered | Horn clashes with rivals and predators; beak shearing cycads; stamping charge |
| Protoceratops | Coastal dunes and dry scrub; stands its ground | Honks and grunts | Hiss and beak clack | Sand scuffing; beak snap |
| Struthiomimus | Omnivore of the plains; the fastest runner | Ostrich- or emu-like booms | Short honk, then it runs | Rapid, light footfalls; pecking |
| Deinosuchus | Ambushes animals drinking at rivers and lakes | Crocodile bellows; low rumbles that make the water’s surface dance | Long hiss | Explosive splash; jaws slamming; thrashing roll; hatchlings calling from the egg |

### Added in wave 3

| Species | What it does | Calls | Alarm and threat | Other sounds |
| --- | --- | --- | --- | --- |
| Stegosaurus | Cycads and shrubs at jungle edges; spiked tail | Low grunts | Huff and a swing of the tail | Tail spikes whooshing and striking; low browsing crunch |
| Carnotaurus | Sprints after mid-sized prey on the open plains | Rasping bellows | Hissing growl | Long pounding strides at full sprint; bite snap |
| Pachycephalosaurus | Highland plants, seeds and insects | Grunts and honks | Huff, dome lowered | Dome knocks in contests between rivals; pecking at seeds and insects |

## Small game

Small game is in the game but makes no sound yet. Small-game colonies should make background noise while they’re busy and go quiet once they’ve been hunted out. Hunters, and the player, can then find food by ear.

| Kind | Home | Busy colony | Flushed and dashing for cover |
| --- | --- | --- | --- |
| Lizards | Plains burrows | Dry rustling, occasional hiss | Quick skitter over sand and stones |
| Small mammals | Jungle logs | Squeaks and scratching | Squeal and scurry |
| Frogs | Pond reeds | Croaking chorus, louder in the wet season | Plop into water |
| Large insects | Leaf-litter mounds | Buzzing, clicking, chirring | Whirr of wings |

## Fixes to the current code

Four fixes in the current code would bring sound in line with behaviour before any new recordings arrive. Nothing has been changed yet.

1. **Hunting predators growl at random.** The random sounds in `audio.rs` pick any awake animal on screen, so a sneaking or waiting hunter can give itself away. Animals that are sneaking, stalking, lying in wait or following blood should be skipped.
2. **Kill sounds use the victim’s voice.** In `sim.rs`, the kill effect is tagged with the prey’s species, and a voice plays only if that species eats meat. Plant-eaters die silently, and a raptor killed by a rex plays a raptor roar. Each kill should play the victim’s death cry, then the hunter’s voice.
3. **All 19 species share one alarm.** In the sound table in `audio.rs`, every species’ alarm is the same grunt. Each species needs its own alarm call.
4. **Plant-eaters fighting back make no sound.** A bite only plays a voice when a meat-eater makes it, so Ankylosaurus and Brachiosaurus strikes are silent. These need weapon sounds.

Still missing entirely: drinking, nest guarding, hatching, injury and death from causes other than predators.

**Sources:** Riede et al. 2016, *Evolution* (closed-mouth calls in birds and crocodiles); Weishampel 1981, *Paleobiology* (Parasaurolophus crest); Yoshida et al. 2023, *Communications Biology* (Pinacosaurus voice box).
