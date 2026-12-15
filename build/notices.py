"""BOOT-01, CN-013. Assemble development media notices offline from locked inputs."""

import json
from pathlib import Path
import subprocess
import sys


SUPPLEMENTS = Path(__file__).with_name("licenses")

README = """CloudNAS development image

LICENSE covers the CloudNAS code. Third-party components retain their own
licenses. Before redistribution, review all applicable terms, provide the
required corresponding sources and build instructions, and verify the complete
component inventory. This collection of notices is not a source offer.

debian/ contains the Debian package copyright files. The GRUB font uses
GNU Unifont (see fonts-unifont). common/ contains Debian license texts.
rust/ contains the Rust standard library notices and the license texts from
the pinned toolchain. crates.txt also lists build dependencies and other
Linux dependencies of this workspace.

Two crates omit a license text from their published archives.
The drm-fourcc 2.2.0 MIT notice is from Debian librust-drm-fourcc-dev 2.2.0-3.
NotoSansMono-OFL.txt covers the glyphs in noto-sans-mono-bitmap, separate
from the MIT license of the Rust crate. Source for the font notice
https://github.com/google/fonts/blob/main/ofl/notosansmono/OFL.txt
"""


def copy(source, destination):
    data = source.read_bytes()
    if not data:
        raise SystemExit(f"Empty notice in {source}")
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(data)


def crate_notices(output):
    # Include the workspace superset, so a second shipped binary needs no special case.
    cargo = subprocess.check_output([
        "cargo", "metadata", "--frozen", "--format-version=1",
        "--filter-platform=x86_64-unknown-linux-gnu",
    ])
    metadata = json.loads(cargo)
    packages = metadata["packages"]
    prefixes = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")
    with output.open("wb") as notices:
        for p in sorted(packages, key=lambda p: (p["name"], p["version"])):
            if p["id"] in metadata["workspace_members"]:
                continue
            name = f"{p['name']}-{p['version']}"
            root = Path(p["manifest_path"]).parent
            files = sorted(f for f in root.iterdir() if f.name.startswith(prefixes) and f.is_file())
            if name == "drm-fourcc-2.2.0":
                files.append(SUPPLEMENTS / "drm-fourcc-2.2.0.txt")
            if not files or not p["license"]:
                raise SystemExit(f"Review license for {name}")
            notices.write(f"=== {name} ({p['license']}) ===\n".encode())
            for path in files:
                data = path.read_bytes()
                if not data:
                    raise SystemExit(f"Empty notice for {name}")
                notices.write(f"--- {path.name} ---\n".encode() + data + b"\n\n")


def main(output, tools, system):
    if output.is_symlink() or (output.exists() and any(output.iterdir())):
        raise SystemExit("Provide a fresh notices directory")
    copy(Path("LICENSE"), output / "LICENSE")
    (output / "README.txt").write_text(README, encoding="utf-8")
    copy(SUPPLEMENTS / "NotoSansMono-OFL.txt", output / "NotoSansMono-OFL.txt")
    for line in Path("build/debian.lock").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        stage, package, *_ = line.split()
        if stage == "system" or package.startswith("grub-") or package == "fonts-unifont":
            root = system if stage == "system" else tools
            copy(root / "usr/share/doc" / package / "copyright", output / "debian" / f"{package}.txt")
    common = ("GPL-2", "GPL-3", "LGPL-2", "LGPL-2.1", "LGPL-3", "GFDL-1.2", "GFDL-1.3", "Artistic")
    for name in common:
        copy(tools / "usr/share/common-licenses" / name, output / "common" / f"{name}.txt")

    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    docs = Path(sysroot) / "share/doc/rust"
    copy(docs / "COPYRIGHT-library.html", output / "rust/COPYRIGHT-library.html")
    for path in sorted((docs / "licenses").iterdir()):
        copy(path, output / "rust/licenses" / path.name)
    crate_notices(output / "crates.txt")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: notices.py NOTICES TOOLS_ROOT SYSTEM_ROOT")
    main(*map(Path, sys.argv[1:]))
