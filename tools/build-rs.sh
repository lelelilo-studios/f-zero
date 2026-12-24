#!/bin/sh
# Shaders and game into pkg/. tools/build-rs.sh [fast]: fast skips the last optimisations.
set -e; cd "$(dirname "$0")/.."; P=${1:-release}
cargo build -q --release -p shaderc; ./target/release/shaderc pack shaders pkg crates/game/src/frame.rs
[ "$P" = fast ] && F="--features tools" || F=
cargo build -q --profile $P -p overtide $F --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/$P/overtide.wasm
[ "$P" = fast ] || wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue pkg/overtide_bg.wasm -o pkg/overtide_bg.wasm
node tools/preload.mjs > /dev/null # the page names the build
ls -l pkg | awk '{print $5, $9}'
