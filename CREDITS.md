# Credits

Original files used (numbers and rules only, no code or art copied from the original game):
- `W:\ArtCraft\isla_miedo\isla_mesozoica_ecological_simulator (1).html`: the complete original, added by the
  person. Seasons, weather, prey rules, attack values, bleeding, fractures, stalking, pack flanking,
  breeding timings, group splitting and names, overlays.
- `W:\ArtCraft\isla_miedo\isla_mesozoica_ecological_simulator.html` and `missingcode.html` (earlier
  excerpts, identical to each other): species table, world size, camera, spawn rules, herd rules.

Map art: sprite sheets from the person's "Jurassic World Pixel Art Megapack", copied into `assets/sprites/`
and built into the program (ground tiles, trees, ferns, plants, mushrooms and rocks; each sprite is cut out
of the sheet by its outline):
- `assets/sprites/ground.png` from `W:\ArtCraft\isla_miedo\Jurassic World Pixel Art Megapack\Jurassic World Pixel Art Megapack\1. Prehistoric ground tiles.png`
- `assets/sprites/grass.png` from `...\2. Jungle grass tiles.png`
- `assets/sprites/water.png` from `...\5. Water and swamp tiles.png` (loaded; open water keeps its painted look)
- `assets/sprites/trees.png` from `...\7. Tropical trees and ferns.png`
- `assets/sprites/plants.png` from `...\8. Jurassic plants and mushrooms.png`
- `assets/sprites/rocks.png` from `...\17. Cliffs and rock formations.png`

Dinosaur art: the person's parts sheet `W:\ArtCraft\isla_miedo\newmodelparts.png` (heads, torsos, forelimbs,
hindlimbs and tails, four versions each, for 11 species), cut out by `tools/cut_parts.ps1` into
`assets/sprites/dino_parts.png` (shrunk to a quarter size, background removed) with its index
`assets/sprites/dino_parts.txt`, and built into the program. Utahraptor's parts come from the person's
`W:\ArtCraft\isla_miedo\utahraptor.png` (same layout, transparent background), cut the same way at full size
into `assets/sprites/dino_parts_utah.png` and `dino_parts_utah.txt`. Only the heads, torsos and tails of
both sheets are used: legs, arms and long necks are painted by the program in each animal's colours. R in
the game switches every species back to the drawn shapes.

T. rex torsos 2-4 (row 8, columns 5-7 of `dino_parts.png`) were repainted from the person's green T. rex torso
(column 4) at their request, so all four match it: soft dark cross-bands like the T. rex tails, lighter
jade with soft mottles, and deep forest green with a darker band down the back. Re-running
`tools/cut_parts.ps1` on `newmodelparts.png` would bring back the original striped, scarred and red-black
torsos, so redo or keep these cells if the sheet is ever re-cut.

Dinosaur voices: the person's "Dinosaurs" sound folder by Riria (Ririsaurus), copied into `assets/sounds/`
and built into the program, pitched per species when the game starts. Terms from
`W:\ArtCraft\isla_miedo\Dinosaurs\Ririsaurus_Asset_USAGE.txt`: may be used for commercial, non-commercial and
personal uses; do not redistribute.
- `Dinosaur_Bellow.wav`, `Dinosaur_Bellow2.wav`, `Dinosaur_Growl.wav`, `Dinosaur_Growl2.wav`,
  `Dinosaur_Growl3.wav`, `Dinosaur_Growl4.wav`, `Dinosaur_Grunt.wav`, `Dinosaur_MultipleGrowl.wav`,
  `Dinosaur_PantingGrowl.wav`, `Dinosaur_SoftGrowl.wav` ... `Dinosaur_SoftGrowl7.wav`, all from
  `W:\ArtCraft\isla_miedo\Dinosaurs\Dinosaurs\`.

Footsteps, stomps and the island ambience (wind, insects, crickets, birds, surf, rain, running water) are
synthesised by the program (no recordings).

Libraries: serde and bincode (MIT/Apache-2.0) for saved games.

Library: macroquad (MIT/Apache-2.0).
