import hashlib
import json
import os
from pathlib import Path
import subprocess

out = Path("/out")
iso, = out.glob("*.iso")
def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

record = {
    "source_commit": os.environ["SOURCE_SHA"], "source_date_epoch": int(os.environ["SOURCE_DATE_EPOCH"]),
    "archives": {name: Path("/snapshot").read_text().strip() for name in ["debian", "debian-security"]},
    "builder_base": Path("/src/system/config/Dockerfile").read_text().splitlines()[0].split()[1],
    "builder_image_id": os.environ["BUILDER_ID"],
    "tool_versions": Path("/builder-packages").read_text().splitlines(),
    "rustc": subprocess.check_output(["rustc", "-Vv"], text=True),
    "packages": (out / "package-manifest.txt").read_text().splitlines(),
    "cargo_lock_sha256": sha(Path("/src/Cargo.lock")),
    "configuration": {p.name: sha(p) for p in Path("/src/system/config").iterdir() if p.is_file()},
    "iso": iso.name, "size_bytes": iso.stat().st_size, "sha256": sha(iso)
}
(out / "build-provenance.json").write_text(json.dumps(record, indent=2) + "\n")
