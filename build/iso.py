"""Unprivileged BOOT-02 hybrid ISO builder for Debian 13 amd64 (CN-004/007/008/013)."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import struct
import subprocess
import sys
import tempfile
import tomllib
import zlib

REPO = Path(__file__).resolve().parents[1]
LOCK = REPO / "build/debian.lock"
TRIPLET = "x86_64-linux-gnu"


def run(*args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def output(*args):
    return run(*args, stdout=subprocess.PIPE, text=True).stdout.strip()


def sha(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"Expected a regular file: {path}")
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def packages(cache, offline):
    """Trust the reviewed lock only. Never run package maintainer scripts."""
    cache.mkdir(parents=True, exist_ok=True)
    for line in LOCK.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        stage, name, version, digest, archive = line.split()
        if stage not in ("system", "tools") or not archive.startswith("pool/main/"):
            raise ValueError(f"Unexpected package source for {name}")
        deb = cache / Path(archive).name
        if not deb.exists():
            if offline:
                raise FileNotFoundError(f"Missing offline package: {deb.name}")
            with tempfile.TemporaryDirectory(dir=cache) as tmp:
                part = Path(tmp) / "download"
                run("curl", "-q", "--proto", "=https", "--proto-redir", "=https",
                    "--max-time", "240", "--retry", "2", "-fsSL", "-o", part,
                    f"https://deb.debian.org/debian/{archive}")
                if sha(part) != digest:
                    raise ValueError(f"Download checksum failed: {name}")
                part.replace(deb)
        if sha(deb) != digest:
            raise ValueError(f"Package checksum failed: {name}")
        yield stage, name, version, digest, deb


def console(offline):
    # The notices cover every Linux crate in Cargo.lock, including other workspace members.
    if not offline:
        run("cargo", "fetch", "--locked", "--target", "x86_64-unknown-linux-gnu")
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
    flags = [f"--remap-path-prefix={REPO}=/src/cloudnas",
             f"--remap-path-prefix={home}=/src/cargo"]
    target = REPO / "target/boot-build"
    run("cargo", "build", "--release", "--frozen", "-p", "cloudnas-console",
        "--target-dir", target, env=dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags)))
    return target / "release/cloudnas-console"


# Keep in the same order as cloudnas-console/src/integrity.rs. This unsigned
# inventory only detects damaged files in the live system after startup.
LIVE_FILES = (
    "etc/cloudnas-build", "init", "bin/busybox", "bin/cloudnas-console",
    f"lib/{TRIPLET}/ld-linux-x86-64.so.2", f"lib/{TRIPLET}/libc.so.6",
    f"lib/{TRIPLET}/libgcc_s.so.1",
)


def live_checksums(root, build_id):
    (root / "etc/cloudnas-build").write_text(build_id + "\n")
    sums = "".join(f"{sha(root / name)}  {name}\n" for name in LIVE_FILES)
    (root / "etc/cloudnas.sha256").write_text(sums)


def rootfs(work, iso, binary, kernel, epoch, build_id):
    system = work / "system"
    root = work / "root"
    libs = system / "usr/lib" / TRIPLET
    for directory in ["bin", "dev", "sys", "proc", "run", "etc", "modules", "lib64", f"lib/{TRIPLET}"]:
        (root / directory).mkdir(parents=True)
    shutil.copyfile(system / "boot" / f"vmlinuz-{kernel}", iso / "boot/vmlinuz")
    shutil.copyfile("boot/initramfs/init", root / "init")
    shutil.copyfile(system / "usr/bin/busybox", root / "bin/busybox")
    shutil.copyfile(binary, root / "bin/cloudnas-console")
    (root / "bin/sh").symlink_to("busybox")
    loader = "ld-linux-x86-64.so.2"
    for name in [loader, "libc.so.6", "libgcc_s.so.1"]:
        shutil.copyfile(libs / name, root / "lib" / TRIPLET / name)
    (root / "lib64" / loader).symlink_to(f"../lib/{TRIPLET}/{loader}")
    for item in ("init", "bin/busybox", "bin/cloudnas-console", f"lib/{TRIPLET}/{loader}"):
        (root / item).chmod(0o755)
    (root / "etc/passwd").write_text(
        "root:!:0:0:root:/:/bin/false\ncloudnas:!:1000:1000:CloudNAS:/:/bin/false\n")
    (root / "etc/group").write_text("root:x:0:\ncloudnas:x:1000:\n")

    # Resolve dependencies only against the staged Debian kernel.
    run("depmod", "-b", system / "usr", kernel)
    lines = output("modprobe", "-C", "/dev/null", "-d", system / "usr",
                   "-S", kernel, "--show-depends", "bochs")
    with (root / "modules/load").open("w") as load:
        for line in lines.splitlines():
            method, path = line.split()
            module = Path(path)
            if method != "insmod" or not module.is_relative_to(system) or not path.endswith(".ko.xz"):
                raise ValueError(f"Unexpected module: {line}")
            with (root / "modules" / module.stem).open("xb") as f:
                run("xz", "-dc", module, stdout=f)
            print("/modules/" + module.stem, file=load)

    live_checksums(root, build_id)

    # Stable modes, inode numbering, uid/gid and timestamps, including symlinks.
    files = [Path(".")] + sorted(p.relative_to(root) for p in root.rglob("*"))
    for item in files:
        os.utime(root / item, (epoch, epoch), follow_symlinks=False)
    with (work / "root.cpio").open("wb") as archive:
        run("cpio", "--quiet", "--reproducible", "-0o", "-H", "newc", "-R", "0:0",
            cwd=root, input=b"".join(os.fsencode(p) + b"\0" for p in files), stdout=archive)
    with (iso / "boot/rootfs.cpio.gz").open("wb") as f:
        run("gzip", "-n", "-9", "-c", work / "root.cpio", stdout=f)


def palette_png(path, width, bands):
    # Generate horizontal bands in truecolor so GRUB never needs a host font or image tool.
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    height = sum(count for count, _ in bands)
    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    rows = b"".join((b"\0" + bytes.fromhex(rgb) * width) * count for count, rgb in bands)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                     + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def bootloaders(work, iso, tools, version, epoch):
    grub = iso / "boot/grub"
    for name in ("grub.cfg", "theme.txt"):
        template = (REPO / "boot/grub" / name).read_text()
        (grub / name).write_text(template.replace("@VERSION@", version))
    palette_png(grub / "selected_c.png", 4, [(4, "0093d1")])
    palette_png(grub / "background.png", 800, [(330, "003b7e"), (228, "0093d1"), (42, "000000")])
    shutil.copyfile(tools / "usr/share/grub/unicode.pf2", grub / "unicode.pf2")
    run("grub-script-check", grub / "grub.cfg")
    run("grub-script-check", "boot/grub/early.cfg")
    common = ["part_gpt", "part_msdos", "iso9660", "fat", "normal", "linux", "echo",
              "test", "regexp", "serial", "terminal", "gfxterm", "gfxmenu", "png", "font"]
    efi = work / "BOOTX64.EFI"
    for arch, fmt, target, extra in [
        ("i386-pc", "i386-pc-eltorito", grub / "bios.img", ["biosdisk", "vbe"]),
        ("x86_64-efi", "x86_64-efi", efi, ["efi_gop", "efi_uga"]),
    ]:
        run("grub-mkimage", "-O", fmt, "-d", tools / "usr/lib/grub" / arch,
            "-p", "/boot/grub", "-c", "boot/grub/early.cfg", "-o", target, *common, *extra)
    run("grub-file", "--is-x86_64-efi", efi)
    esp = work / "esp.img"
    with esp.open("xb") as f:
        f.truncate(8 * 1024 * 1024)
    run("mformat", "-i", esp, "-N", "0x434e4153", "-v", "CLOUDNAS", "::")
    run("mmd", "-i", esp, "::/EFI", "::/EFI/BOOT")
    os.utime(efi, (epoch, epoch))
    run("mcopy", "-i", esp, "-m", efi, "::/EFI/BOOT/BOOTX64.EFI")


def hybrid(work, iso, tools, dest, epoch):
    timestamp = datetime.fromtimestamp(epoch, timezone.utc).strftime("%Y%m%d%H%M%S00")
    run("xorriso", "-as", "mkisofs", "-quiet", "-V", "CLOUDNAS_DEV", "-r", "-J",
        f"--modification-date={timestamp}", "--set_all_file_dates", timestamp,
        "--grub2-mbr", tools / "usr/lib/grub/i386-pc/boot_hybrid.img", "-partition_offset", "16",
        "--mbr-force-bootable", "-append_partition", "2", "0xef", work / "esp.img",
        "-appended_part_as_gpt", "-c", "boot/grub/boot.cat", "-b", "boot/grub/bios.img",
        "-no-emul-boot", "-boot-load-size", "4", "-boot-info-table", "--grub2-boot-info",
        "-eltorito-alt-boot", "-e", "--interval:appended_partition_2:all::", "-no-emul-boot",
        "-o", dest, iso)


def main():
    os.chdir(REPO)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="use cached packages and crates")
    parser.add_argument("--cache", type=Path, default=Path("target/boot-debs"))
    parser.add_argument("--output", type=Path, default=Path("dist/boot-02"), help="new directory")
    args = parser.parse_args()
    if os.geteuid() == 0 or platform.machine() != "x86_64" or sys.platform != "linux":
        parser.error("Use an unprivileged account on Linux x86-64")
    if args.output.exists() or args.output.is_symlink():
        parser.error("Use a new output directory")
    os.umask(0o022)
    epoch = int(os.environ.get("SOURCE_DATE_EPOCH") or output("git", "log", "-1", "--format=%ct"))
    os.environ.update(TZ="UTC", LC_ALL="C", SOURCE_DATE_EPOCH=str(epoch))
    rustc = output("rustc", "--version")
    version = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]
    inputs = list(packages(args.cache, args.offline))
    kernel, = [n.removeprefix("linux-image-") for _, n, *_ in inputs if n.startswith("linux-image-")]
    commit = output("git", "rev-parse", "HEAD")
    dirty = bool(output("git", "status", "--porcelain"))
    binary = console(args.offline)
    with tempfile.TemporaryDirectory(dir=REPO / "target", prefix="boot-") as temp:
        work = Path(temp)
        tools = work / "tools"
        iso = work / "iso"
        (iso / "boot/grub").mkdir(parents=True)
        for stage, _, _, _, deb in inputs:
            run("dpkg-deb", "-x", deb, work / stage)
        run(sys.executable, "build/notices.py", iso / "NOTICES", tools, work / "system")
        os.environ.update(PATH=f"{tools}/usr/bin:{tools}/usr/sbin:/usr/bin:/bin",
                          LD_LIBRARY_PATH=str(tools / "usr/lib" / TRIPLET), HOME=str(work))
        build_id = commit[:12] + ("-dirty" if dirty else "")
        rootfs(work, iso, binary, kernel, epoch, build_id)
        bootloaders(work, iso, tools, version, epoch)
        shutil.copyfile(LOCK, iso / "debian.lock")
        shutil.copyfile("Cargo.lock", iso / "Cargo.lock")
        dest = work / f"CloudNAS-{version}-dev-amd64.iso"
        hybrid(work, iso, tools, dest, epoch)
        manifest = {
            "kind": "BOOT-02 read-only development preview", "arch": "amd64",
            "build_id": build_id, "live_file_count": len(LIVE_FILES),
            "layout": "hybrid-gpt-eltorito-v1", "firmware": ["bios", "uefi-x64"],
            "version": version, "source_sha": commit, "dirty": dirty,
            "source_date_epoch": epoch, "kernel": kernel, "debian": "13.8",
            "rustc": rustc, "packages": {n: {"version": v, "sha256": d} for _, n, v, d, _ in inputs},
            "sha256": {p.name: sha(p) for p in [dest, binary, iso / "boot/vmlinuz",
                       iso / "boot/rootfs.cpio.gz", iso / "Cargo.lock", LOCK]},
        }
        args.output.mkdir(parents=True)
        shutil.copyfile(dest, args.output / dest.name)
        meta = args.output / "manifest.json"
        meta.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
        sums = args.output / "SHA256SUMS"
        sums.write_text(f"{sha(dest)}  {dest.name}\n{sha(meta)}  {meta.name}\n")
        run("sha256sum", "-c", "SHA256SUMS", cwd=args.output)
        print(f"Saved {args.output / dest.name} ({sha(dest)})")


if __name__ == "__main__":
    main()
