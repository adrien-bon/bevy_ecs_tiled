#!/usr/bin/env python3
"""Snapshot a file each time it is saved, to replay the edits in a showcase capture.

Usage: tools/showcase/watch_saves.py <file to watch> <output directory>

The initial content is stored as `save_00.<ext>`, then every new content as
`save_01.<ext>`, `save_02.<ext>`... Each snapshot is logged in `saves.log` with its
time (seconds since the first snapshot, and wall clock). Stop with Ctrl+C.
"""

import hashlib
import shutil
import sys
import time
from datetime import datetime
from pathlib import Path

POLL_INTERVAL = 0.05  # seconds


def digest(path: Path) -> str | None:
    try:
        return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError:
        # The editor may be replacing the file right now: try again on next poll.
        return None


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    watched = Path(sys.argv[1])
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    log = (out / "saves.log").open("a", buffering=1)

    start = time.monotonic()
    last = None
    count = 0
    print(f"Watching {watched}, snapshots in {out}", flush=True)
    while True:
        current = digest(watched)
        if current is not None and current != last:
            target = out / f"save_{count:02d}{watched.suffix}"
            shutil.copyfile(watched, target)
            elapsed = time.monotonic() - start
            line = f"{target.name} t={elapsed:.2f}s wall={datetime.now().isoformat(timespec='milliseconds')}"
            log.write(line + "\n")
            print(line, flush=True)
            last = current
            count += 1
        time.sleep(POLL_INTERVAL)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
