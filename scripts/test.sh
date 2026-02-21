#!/usr/bin/env bash
set -euo pipefail

echo "[test] cargo check"
cargo check --manifest-path engine/arb_engine/Cargo.toml
cargo check --manifest-path engine/risk_guard/Cargo.toml

echo "[test] smoke run"
cargo run --manifest-path engine/arb_engine/Cargo.toml -- --mode paper --once
