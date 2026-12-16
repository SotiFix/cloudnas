# BOOT-02 development media

This unsigned x86-64 image boots a Debian kernel and a minimal Debian live root
in memory. GRUB starts the live system. After its file checks, Enter at the
read-only installer welcome opens the UI-02 console demo. Esc at the welcome
or failure screen and Ctrl+C in the demo power off the guest.
No installation, disk selection, login, configuration changes or network are
available. Use a disposable VM with Secure Boot disabled. Keep real disks and
device passthrough disconnected. Do not deploy this preview on a NAS.

## Build on Debian 13 amd64

Run from the repository root as a regular user. Install the toolchain in
`rust-toolchain.toml` with rustup and keep its library copyright files.
The host needs Git, build-essential, Python 3.11+, curl, ca-certificates,
coreutils, dpkg, gzip, xz-utils and standard Debian runtime libraries including
libacl1, libbz2-1.0, libcap2, liblzma5, libpcre2-8-0, libreadline8t64,
libselinux1, libssl3t64, libtinfo6, libudev1, libzstd1 and zlib1g.
Budget at least 2 GiB free workspace in addition to the Rust toolchain and
allow 4 GiB of host memory for development. These are planning allowances.
The measured QEMU sessions use 1 GiB guest RAM each.

```sh
python3 build/iso.py
(cd dist/boot-02 && sha256sum -c SHA256SUMS)
python3 build/iso.py --offline --output dist/repeat
cmp dist/boot-02/*.iso dist/repeat/*.iso
cmp dist/boot-02/manifest.json dist/repeat/manifest.json
```

The first build retrieves the locked Cargo dependencies and the 19 Debian
packages listed in [debian.lock](debian.lock) (about 116 MiB). Only the build
host needs network access. Use `--cache PATH` to change the Debian cache from
`target/boot-debs`. Each output directory must be new. Use the same cache,
Cargo home and toolchain for an offline rebuild. Missing packages and checksum
errors stop the build before extraction. Recover a bad cache by selecting a
fresh cache directory and fetching again. Never substitute unpinned packages.

`SOURCE_DATE_EPOCH` defaults to the Git commit timestamp. The builder normalizes
archive ordering, ownership, file dates and FAT serial number, and remaps Rust
source paths. Confirm equality on your host with the commands above. The
separate manifest records the revision, dirty state, epoch, kernel, Rust version,
package versions, inputs and output hashes. The version comes from Cargo.toml.
An ISO built with local edits is for development only. No installer signing keys
or GitHub uploads are involved.

## Startup and diagnostics

The splash shows the first 12 characters of the Git revision with a `-dirty`
suffix for local edits. Check it against `build_id` in `manifest.json`.
CPU and memory come from Linux. The counter advances once per successful
SHA-256 comparison in RAM. It covers the build ID, init, BusyBox, console,
dynamic loader, libc and libgcc. A malformed boot record or checksum list,
missing file or digest mismatch blocks the preview. The list shares the
unsigned initramfs with the files. It can detect accidental corruption after
the kernel starts. It cannot authenticate the media.

Press F11 at the welcome or error screen to view the temporary log. Up and
Down scroll, F11 or Esc returns. Early records show kernel uptime in seconds
when available. Later entries show milliseconds since console startup.
The log disappears at poweroff. For errors before the screen is available,
capture the virtual serial port at 115200 baud. On verification failure,
check the ISO against SHA256SUMS and rebuild from verified inputs.

## Boot and verify

Install Debian qemu-system-x86, qemu-system-data, seabios and ovmf. Run

```sh
python3 tests/qemu/boot.py dist/boot-02/*.iso
python3 tests/qemu/boot_fault.py
```

The test uses TCG, two CPUs, standard VGA, a fresh OVMF variables file per
UEFI guest, and only the read-only ISO as guest storage. No direct kernel
argument, data disk, network or KVM is used. The four graphical cases are
`bios-cd`, `uefi-cd`, `bios-usb` and `uefi-usb`. USB cases use a virtual xHCI
controller and USB mass storage. The fifth case, `bios-serial`, selects serial
diagnostics from the boot menu, compares the displayed CPU count and memory
with the guest's procfs, checks all seven steps and opens the log. Keep
`manifest.json` beside the ISO for this case. The test checks the ISO digest
and compares the displayed build to the source revision and dirty flag.
Pass individual case names after the ISO to run a subset of normal cases.

The separate fault test uses the offline cache from the build. Supply
`--cache PATH` if the cache is elsewhere. It builds two disposable images.
An incorrect BusyBox digest must stop progress at two files. A named pipe
in place of the build ID must stop startup at zero without hanging. Each
case checks Enter lockout, F11, return to the error and Esc shutdown.
The normal image remains unchanged.

Set `OVMF_CODE` and `OVMF_VARS` to matching 4 MiB firmware template paths for a
custom installation. Set `BOOT01_RESULTS` to a new directory to choose where
to save logs, PPM frames and the image digest. By default the script reports
a private temporary directory. Look there for failure screenshots and QEMU
errors. Success requires the firmware marker, a working boot menu, the
unprivileged console, expected screen transitions and a guest shutdown event.

## Inputs and scope

The lock records package hashes from Debian 13.8 main for amd64. To refresh
it, verify the full Debian InRelease with the Debian archive keyring and sqv,
check the SHA-256 of main/binary-amd64/Packages.xz in the authenticated release,
then review each Package, Version, SHA256 and Filename field in the index.
If a package has left the mirror, populate the cache with the identical file
from the Debian archive and retain its pinned digest. Review licenses and run
all checks again before updating the lock.

The builder extracts .deb files in a fresh staging tree. No maintainer scripts,
privileged mounts, disk writers or loop devices run on the host. The ISO carries
the workspace lock, Debian lock and NOTICES, including CSAL, Debian, font, Rust
and crate notices. The development image is for internal evaluation. Complete
source provision, license review, security review, SBOM, signing and the
remaining release gates before redistribution. See [the build and release
policy](../docs/BUILD-CI-RELEASE.md).
