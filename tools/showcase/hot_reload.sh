#!/usr/bin/env bash
# Generate media/showcase_hot_reload.gif: a screen recording of Tiled (left) next to the
# `properties_basic` example (right), which hot-reloads the map each time it is saved.
#
# Inputs, in tools/showcase/hot_reload/:
#   - tiled_capture.gif: the screen recording of Tiled
#   - save_NN.tmx: the map after each save, recorded with watch_saves.py while recording
# The `copy` actions of tools/showcase/hot_reload.txt replay these saves at the moments
# they happen in the (sped up) recording.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TOOLS="$ROOT/tools/showcase"
INPUT="$TOOLS/hot_reload"
MAP="$ROOT/assets/maps/hexagonal/finite_pointy_top_odd.tmx"
WORK="$ROOT/target/showcase"

# The capture modifies the map: keep the current one and put it back whatever happens.
BACKUP="$(mktemp)"
cp "$MAP" "$BACKUP"
trap 'cp "$BACKUP" "$MAP"; rm -f "$BACKUP"' EXIT

# Bevy side, starting from the map as it was before the first save.
cp "$INPUT/save_00.tmx" "$MAP"
SHOWCASE_NO_GIF=1 "$TOOLS/record.sh" hot_reload

# Tiled side: decode the recording.
rm -rf "$WORK/hot_reload_tiled"
mkdir -p "$WORK/hot_reload_tiled"
MAGICK_CONFIGURE_PATH="$TOOLS/imagemagick" \
    convert "$INPUT/tiled_capture.gif" -coalesce "$WORK/hot_reload_tiled/f_%03d.png"

# Side by side: keep the properties panel and map view of Tiled, the center of the game.
python3 -I "$TOOLS/side_by_side.py" \
    "$INPUT/tiled_capture.gif" "$WORK/hot_reload_tiled" "$WORK/hot_reload" "$WORK/hot_reload_composite" \
    --speed 3 --hold 2 --fps 20 --height 275 --left-crop 1056x578+0+86 --right-width 0.8

gifski --quiet --fps 20 --quality 60 --lossy-quality 50 \
    -o "$ROOT/media/showcase_hot_reload.gif" "$WORK"/hot_reload_composite/frame_*.png
echo "$ROOT/media/showcase_hot_reload.gif: $(du -h "$ROOT/media/showcase_hot_reload.gif" | cut -f1)"
