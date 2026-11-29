#!/bin/sh
# Builds Kova's compiler as a WebAssembly module for the course (needs `rustup target add wasm32-unknown-unknown`).
set -e
cd "$(dirname "$0")/../../playground"
cargo build --release
mkdir -p ../docs/site/public/learn
cp target/wasm32-unknown-unknown/release/kova_playground.wasm ../docs/site/public/learn/kova.wasm
