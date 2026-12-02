#!/usr/bin/env sh
# Gera web/pkg (WASM + JS) a partir do harness. Pré-requisitos: rustup target add wasm32-unknown-unknown e
# `cargo install wasm-bindgen-cli --version 0.2.130 --locked`. Defina CARGO_TARGET_DIR fora do OneDrive.
set -e
cd "$(dirname "$0")/../harness"
cargo build --lib --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir ../web/pkg "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/spike_a_harness.wasm"
