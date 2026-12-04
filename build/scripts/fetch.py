"""Stage a partial archive authenticated by the Debian keyring in the builder."""
import concurrent.futures
import hashlib
import lzma
import os
from pathlib import Path, PurePosixPath
import shlex
import subprocess
import tempfile
import urllib.parse

ROOT = Path("/inputs")
STAMP = Path("/snapshot").read_text().strip()
KEYRING = "/usr/share/keyrings/debian-archive-keyring.gpg"
ARCHIVES = {"debian": "trixie", "debian-security": "trixie-security"}


def fetch(url, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["curl", "-fsSL", "--retry", "4", "--max-time", "240",
                    "--proto", "=https", "--proto-redir", "=https", "-o", dest, url], check=True)


def verify(path, expected):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if digest != expected:
        raise ValueError(f"SHA-256 mismatch: {path}")
    return digest


def metadata(archive, suite):
    prefix = f"https://snapshot.debian.org/archive/{archive}/{STAMP}/"
    directory = ROOT / archive / "dists" / suite
    release = directory / "InRelease"
    fetch(prefix + f"dists/{suite}/InRelease", release)
    with tempfile.TemporaryDirectory() as tmp:
        signed = Path(tmp) / "Release"
        subprocess.run(["gpgv", "--keyring", KEYRING, "--output", signed, release], check=True)
        text = signed.read_text()
    if f"Codename: {suite}" not in text.splitlines() or "Origin: Debian" not in text.splitlines():
        raise ValueError(f"Unexpected archive identity for {suite}")
    index = "main/binary-amd64/Packages.xz"
    rows = text.split("\nSHA256:\n", 1)[1].split("\n")
    checksum = next(row.split()[0] for row in rows if row.startswith(" ") and row.split()[-1] == index and len(row.split()[0]) == 64)
    path = directory / index
    fetch(prefix + f"dists/{suite}/{index}", path)
    verify(path, checksum)
    entries = {}
    with lzma.open(path, "rt") as stream:
        for block in stream.read().split("\n\n"):
            fields = dict(line.split(": ", 1) for line in block.splitlines() if not line.startswith(" ") and ": " in line)
            if "Filename" in fields:
                entries[fields["Filename"]] = fields["SHA256"]
    return entries


def main():
    indexes = {archive: metadata(archive, suite) for archive, suite in ARCHIVES.items()}
    with tempfile.NamedTemporaryFile() as status:
        packages = Path("/src/system/config/packages").read_text().split()
        result = subprocess.check_output(["apt-get", "--print-uris", "--yes", "--no-install-recommends",
            "-o", f"Dir::State::status={status.name}", "install", "?essential", "?priority(required)",
            "?priority(important)", *packages], text=True)
    tasks = {}
    for line in result.splitlines():
        if not line.startswith("'"):
            continue
        uri = urllib.parse.urlsplit(shlex.split(line)[0])
        archive, stamp, filename = uri.path.removeprefix("/archive/").split("/", 2)
        filename = urllib.parse.unquote(filename)
        if (uri.hostname != "snapshot.debian.org" or stamp != STAMP or archive not in indexes
                or ".." in PurePosixPath(filename).parts or not filename.startswith("pool/")):
            raise ValueError(f"Unexpected package source: {uri.path}")
        tasks[(archive, filename)] = indexes[archive][filename]

    def download(item):
        (archive, filename), checksum = item
        dest = ROOT / archive / filename
        if not dest.exists():
            try:
                fetch(f"https://deb.debian.org/{archive}/{filename}", dest)
            except subprocess.CalledProcessError:
                fetch(f"https://snapshot.debian.org/archive/{archive}/{STAMP}/{filename}", dest)
        verify(dest, checksum)

    if not tasks:
        raise ValueError("Empty package selection")
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(download, tasks.items()))
    first = next(iter(tasks))
    with tempfile.NamedTemporaryFile() as corrupted:
        corrupted.write(b"altered package")
        corrupted.flush()
        try:
            verify(Path(corrupted.name), tasks[first])
        except ValueError:
            print("Modified package rejected before assembly", flush=True)
        else:
            raise RuntimeError("Corrupt input accepted")
    print(f"Authenticated {len(tasks)} package inputs")


if __name__ == "__main__":
    main()
