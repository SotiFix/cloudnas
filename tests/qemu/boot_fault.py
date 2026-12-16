"""BOOT-02. Boot disposable media with a bad BusyBox digest or a FIFO build record."""
import argparse
from contextlib import chdir
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "build"))
import iso


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=REPO / "target/boot-debs")
    cache = parser.parse_args().cache.resolve()
    results = os.environ.get("BOOT01_RESULTS")
    if results:
        Path(results).mkdir(mode=0o700)
    for case in ("bios-fault", "bios-fifo"):
        run(case, cache, results)


def run(case, cache, results):
    generate = iso.live_checksums

    def damage(root, build_id):
        generate(root, build_id)
        if case == "bios-fifo":
            record = root / "etc/cloudnas-build"
            record.unlink()
            os.mkfifo(record)
            return
        sums = root / "etc/cloudnas.sha256"
        rows = sums.read_text().splitlines(keepends=True)
        index, = [i for i, row in enumerate(rows) if row.endswith("  bin/busybox\n")]
        row = rows[index]
        rows[index] = ("0" if row[0] != "0" else "1") + row[1:]
        sums.write_text("".join(rows))

    # Fault injection stays on the host. The guest gets the normal Rust executable.
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "invalid"
        args = ["iso.py", "--offline", "--cache", str(cache), "--output", str(out)]
        with (patch.object(iso, "live_checksums", damage), patch.object(sys, "argv", args),
              patch.dict(os.environ), chdir(REPO)):
            iso.main()
        image, = out.glob("*.iso")
        env = os.environ.copy()
        if results:
            env["BOOT01_RESULTS"] = str(Path(results) / case)
        subprocess.run([sys.executable, REPO / "tests/qemu/boot.py", image, case], env=env, check=True)


if __name__ == "__main__":
    main()
