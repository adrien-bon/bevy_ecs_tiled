#!/usr/bin/env bash
# Record a showcase scene and encode it as a GIF.
#
# Usage: tools/showcase/record.sh <scene>   (e.g. world_streaming)
#
# A scene is a timeline file `tools/showcase/<scene>.txt` (format documented in
# `examples/helper/showcase.rs`) with a few metadata comments:
#   # example: <example name>        (required)
#   # args: <example arguments>      (optional)
#   # gif: <fps> <width> <quality>   (optional, default: 20 720 70)
# Frames are written to target/showcase/<scene>/ and the GIF to media/showcase_<scene>.gif.
# Set SHOWCASE_NO_GIF=1 to only capture frames (e.g. for a scene that is part of a composite GIF).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SCENE="${1:?usage: $0 <scene>}"
SCRIPT="$ROOT/tools/showcase/$SCENE.txt"
FEATURES="debug user_properties avian_debug"

meta() { sed -n "s/^# $1: *//p" "$SCRIPT" | head -n1; }
EXAMPLE="$(meta example)"
ARGS="$(meta args)"
read -r FPS WIDTH QUALITY <<<"$(meta gif)"
FPS="${FPS:-20}"; WIDTH="${WIDTH:-720}"; QUALITY="${QUALITY:-70}"
OUT="$ROOT/target/showcase/$SCENE"

cd "$ROOT"
cargo build -j 2 --example "$EXAMPLE" --features "$FEATURES"
BIN="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug/examples/$EXAMPLE"

# shellcheck disable=SC2086
BEVY_ASSET_ROOT="$ROOT" SHOWCASE="$SCRIPT" SHOWCASE_OUT="$OUT" "$BIN" $ARGS

[[ "${SHOWCASE_NO_GIF:-0}" == "1" ]] && exit 0
"$ROOT/tools/showcase/make_gif.sh" "$OUT" "$ROOT/media/showcase_$SCENE.gif" "$FPS" "$WIDTH" "$QUALITY"
