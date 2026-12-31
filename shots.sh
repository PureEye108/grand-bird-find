#!/bin/bash
# ./shots.sh "name,place=0,hour=7;..."   pictures go to out/
cd "$(dirname "$0")"; mkdir -p out /tmp/gbfs
cargo build --release 2>&1 | grep -E "^error" -A12 | head -60
GBF_DIR=/tmp/gbfs WIN=${WIN:-1920x1080} SHOTS="$1" OUT=out timeout 580 xvfb-run -a -s "-screen 0 1920x1200x24" ./target/release/grand_bird_learning 2>&1 | grep -v -i "alsa\|audio thread" | tail -30
