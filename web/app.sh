#!/bin/bash
# The files inside the phone apps: ./web/app.sh <out folder>. The flute is not part of the open source files, it comes from the website.
set -e
cd "$(dirname "$0")/.."
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown
rm -rf "$1"; mkdir -p "$1/flute"
SITE_VERSION=app python3 web/make.py target/wasm32-unknown-unknown/release/grand_bird_learning.wasm "$1" flute app
sed -i.bak "s/\.bin?v=app/.bin/" "$1/grand-bird-learning.html" && rm -f "$1/grand-bird-learning.html.bak"
for n in 1 2 3 4; do
  if [ -n "$FLUTE_DIR" ]; then cp "$FLUTE_DIR/$n.${EXT:-ogg}" "$1/flute/"; else curl -fsSL --retry 3 -A "Mozilla/5.0 grand-bird-learning build" -o "$1/flute/$n.${EXT:-ogg}" "https://pureeye.art/learn/flute/$n.${EXT:-ogg}"; fi
done
# VOICES=folder with voice/en and voice/vi (mp3): the spoken words go into the app, so it speaks without internet. Else it takes them from the website.
if [ -n "$VOICES" ]; then
  mkdir -p "$1/voice" && cp -r "$VOICES/en" "$VOICES/vi" "$1/voice/"
  sed -i.bak "s#'https://pureeye.art/learn/voice/'#'voice/'#" "$1/grand-bird-learning.html" && rm -f "$1/grand-bird-learning.html.bak"
fi
ls -la "$1"
