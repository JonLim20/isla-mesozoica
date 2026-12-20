#!/usr/bin/env sh
# For machines that can reach GitHub but not static.rust-lang.org (so neither the wasm32 target nor
# the rust-src component can be installed): fetch the standard library source for the installed rustc
# from GitHub, put it where cargo's -Zbuild-std looks for it, and build with ISLA_BUILD_STD=1:
#   tools/fetch_std_src.sh && ISLA_BUILD_STD=1 ./build_web.sh
set -e
hash=$(rustc -vV | awk '/commit-hash/{print $2}')
dir="${ISLA_STD_SRC:-$HOME/rustsrc-$hash}"
if [ ! -d "$dir/library/core" ]; then
  mkdir -p "$dir" && cd "$dir"
  git init -q && git remote add origin https://github.com/rust-lang/rust
  git config core.sparseCheckout true && echo "library/" > .git/info/sparse-checkout
  git fetch -q --depth 1 --filter=blob:none origin "$hash" && git checkout -q FETCH_HEAD
  # backtrace-rs is a submodule
  bt=$(git ls-tree HEAD library/backtrace | awk '{print $3}')
  rm -rf library/backtrace && mkdir library/backtrace && cd library/backtrace
  git init -q && git remote add origin https://github.com/rust-lang/backtrace-rs
  git fetch -q --depth 1 origin "$bt" && git checkout -q FETCH_HEAD
fi
sysroot=$(rustc --print sysroot)
mkdir -p "$sysroot/lib/rustlib/src/rust"
ln -sfn "$dir/library" "$sysroot/lib/rustlib/src/rust/library"
echo "Standard library source for rustc $hash is in place. Now: ISLA_BUILD_STD=1 ./build_web.sh"
