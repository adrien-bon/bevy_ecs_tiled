#!/usr/bin/env bash
# Encode frames captured at 30 fps into a GIF using gifski (`cargo install gifski`).
#
# Usage: tools/showcase/make_gif.sh <frames dir> <output.gif> [fps] [width] [quality]
# Frames can be the output of several captures: pass several directories separated by ':'.
set -euo pipefail

DIRS="${1:?frames directory}"; OUT="${2:?output gif}"
FPS="${3:-20}"; WIDTH="${4:-720}"; QUALITY="${5:-70}"
CAPTURE_FPS=30

# Keep one frame every CAPTURE_FPS/FPS (FPS should divide 30: 10, 15 or 30; 20 drops one frame out of 3).
FRAMES=()
IFS=':' read -ra DIR_LIST <<<"$DIRS"
for dir in "${DIR_LIST[@]}"; do
    i=0
    for f in "$dir"/frame_*.png; do
        # Keep frame i if it starts a new output frame: floor(i*FPS/30) changes.
        if (( i == 0 || (i * FPS / CAPTURE_FPS) != ((i - 1) * FPS / CAPTURE_FPS) )); then
            FRAMES+=("$f")
        fi
        i=$((i + 1))
    done
done

gifski --quiet --fps "$FPS" --width "$WIDTH" --quality "$QUALITY" --lossy-quality 50 -o "$OUT" "${FRAMES[@]}"
echo "$OUT: ${#FRAMES[@]} frames, $(du -h "$OUT" | cut -f1)"
