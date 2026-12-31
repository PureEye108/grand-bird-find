#!/bin/bash
# browser version for a test on this computer: ./webmake.sh <out folder>
cd "$(dirname "$0")"; RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown 2>&1 | grep -E "^error" -A12
python3 web/make.py target/wasm32-unknown-unknown/release/grand_bird_learning.wasm "$1" flute
