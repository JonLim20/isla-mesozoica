#!/usr/bin/env sh
# Builds the browser version into web/ (index.html + mq_js_bundle.js + isla.wasm).
# Needs the wasm target once:  rustup target add wasm32-unknown-unknown
# If that target can't be installed but the rust-src component can, set ISLA_BUILD_STD=1 to build
# Rust's standard library from source instead. If neither can (static.rust-lang.org blocked, as in
# Claude's cloud workspace), run tools/fetch_std_src.sh first: it fetches the source from GitHub.
set -e
cd "$(dirname "$0")"
# (the names of its functions left out: that keeps the file under the 32 MB that a Claude artifact takes)
export CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-symbols}"
if [ -n "$ISLA_BUILD_STD" ]; then
  RUSTC_BOOTSTRAP=1 cargo build --release --target wasm32-unknown-unknown -Zbuild-std=std,panic_abort
else
  cargo build --release --target wasm32-unknown-unknown
fi
cp target/wasm32-unknown-unknown/release/isla_mesozoica.wasm web/isla.wasm
# (the music goes beside it: the page fetches it once a mission begins)
rm -rf web/music
mkdir -p web/music
cp assets/sounds/music_*.mp3 web/music/
echo "Built web/isla.wasm and web/music. Test it with: python3 -m http.server -d web 8000  (then open http://localhost:8000)"
