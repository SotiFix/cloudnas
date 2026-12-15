# BOOT-01 development media

This unsigned x86-64 image boots a Debian kernel and a minimal Debian live root
in memory. GRUB starts the read-only installer welcome. Enter opens the UI-02
console demo. Esc at the welcome or Ctrl+C in the demo powers off the guest.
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
(cd dist/boot-01 && sha256sum -c SHA256SUMS)
python3 build/iso.py --offline --output dist/repeat
cmp dist/boot-01/*.iso dist/repeat/*.iso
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

## Boot and verify

Install Debian qemu-system-x86, qemu-system-data, seabios and ovmf. Run

```sh
python3 tests/qemu/boot.py dist/boot-01/*.iso
```

The test uses TCG, two CPUs, standard VGA, a fresh OVMF variables file per
UEFI guest, and only the read-only ISO as guest storage. No direct kernel
argument, data disk, network or KVM is used. The four graphical cases are
`bios-cd`, `uefi-cd`, `bios-usb` and `uefi-usb`. USB cases use a virtual xHCI
controller and USB mass storage. The fifth case, `bios-serial`, selects serial
diagnostics from the boot menu, checks the welcome and sends Esc over the UART.
Pass individual case names after the ISO to run a subset.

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
