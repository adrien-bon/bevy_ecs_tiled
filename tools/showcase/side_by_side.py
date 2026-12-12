#!/usr/bin/env python3
"""Put a screen recording (e.g. of Tiled) and a showcase capture side by side.

Usage:
    tools/showcase/side_by_side.py <left.gif> <left frames dir> <right frames dir> <out dir>
        [--speed 3] [--hold 2] [--fps 20] [--height 270]
        [--left-crop WxH+X+Y] [--right-width 0.7]

- <left.gif>: the recording, only used to read each frame duration.
- <left frames dir>: its coalesced frames (`f_000.png`, `f_001.png`...), e.g. made with
  `convert left.gif -coalesce dir/f_%03d.png`.
- <right frames dir>: frames of a showcase capture (`frame_00000.png`...), taken at 30 fps.

`--left-crop` crops the recording (ImageMagick geometry, e.g. to keep only some panels
of the editor) and `--right-width` keeps only the center part of the capture, as a
fraction of its width.

The recording is played `--speed` times faster, then its last frame is held `--hold`
seconds. Both sides are resized to `--height` and appended horizontally; output frames
are written to <out dir> at `--fps`, ready for `make_gif.sh` with the same fps... or
for gifski directly.
"""

import argparse
import bisect
import subprocess
from pathlib import Path

CAPTURE_FPS = 30


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("left_gif", type=Path)
    parser.add_argument("left_frames", type=Path)
    parser.add_argument("right_frames", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--speed", type=float, default=3.0)
    parser.add_argument("--hold", type=float, default=2.0)
    parser.add_argument("--fps", type=float, default=20.0)
    parser.add_argument("--height", type=int, default=270)
    parser.add_argument("--left-crop", help="ImageMagick geometry, e.g. 1056x578+0+86")
    parser.add_argument("--right-width", type=float, default=1.0)
    args = parser.parse_args()

    # Start time of each frame of the recording (GIF delays are in 1/100 s).
    delays = subprocess.run(
        ["identify", "-format", "%T\n", str(args.left_gif)],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.split()
    starts, t = [], 0.0
    for delay in delays:
        starts.append(t)
        t += int(delay) / 100
    clip_duration = t

    left = sorted(args.left_frames.glob("f_*.png"))
    right = sorted(args.right_frames.glob("frame_*.png"))
    assert len(left) == len(starts), "left frames do not match the GIF"

    args.out.mkdir(parents=True, exist_ok=True)
    for old in args.out.glob("frame_*.png"):
        old.unlink()

    duration = clip_duration / args.speed + args.hold
    count = int(duration * args.fps)
    for i in range(count):
        t = i / args.fps
        clip_time = min(t * args.speed, clip_duration - 1e-6)
        li = bisect.bisect_right(starts, clip_time) - 1
        ri = min(round(t * CAPTURE_FPS), len(right) - 1)
        left_crop = ["-crop", args.left_crop, "+repage"] if args.left_crop else []
        right_crop = [
            "-gravity", "center",
            "-crop", f"{args.right_width * 100:g}%x100%+0+0", "+repage",
            "-gravity", "northwest",
        ]
        subprocess.run(
            [
                "convert",
                "(", str(left[li]), *left_crop, "-resize", f"x{args.height}", ")",
                "(", str(right[ri]), *right_crop, "-resize", f"x{args.height}", ")",
                "+append",
                str(args.out / f"frame_{i:05d}.png"),
            ],
            check=True,
        )
    print(f"{count} frames ({duration:.2f} s) written to {args.out}")


if __name__ == "__main__":
    main()
