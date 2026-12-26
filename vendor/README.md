# vendor

`macroquad` is version 0.4.16 of the graphics library of that name (https://github.com/not-fl3/macroquad, MIT or Apache-2.0, both
licences beside it), as published on crates.io without its examples and tests, and with **one line changed**, in
`src/text/atlas.rs` (`cache_sprite`).

That is where the letters drawn so far are kept in one picture. A letter that missed fitting at the end of a row by a pixel or two
counted as "the picture is full", and the picture was doubled in width and height. That could happen again while the letters were
put into the bigger one, in an order that is thrown anew for every build. One build of 26 Dec 2026 began with a picture of 16384 x
16384 (1 GB); where the graphics hardware takes no more than 8192, all text came out as black blocks. With the change it stays at
1024 x 1024 with every letter the game makes ready at the start.

`[patch.crates-io]` in `Cargo.toml` puts it in the place of the published one. If a later macroquad has this put right, take the
patch and this folder out.
