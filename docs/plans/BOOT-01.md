# BOOT-01 — Debian live boot and installer welcome
2026-12-15, development 5debbdc7bd4599ef8bd23680466dc310f1d55fc0.
CN-001/002/003/004/007/008/009/012/013/015. ADR-001/002/004/005/006/007/012.
See BOOT-INSTALLER, BUILD-CI-RELEASE and TESTING. UI-02 proved a demo
with a directly supplied Linux kernel. The repository has no bootable image.

## Goal and design
Build an unsigned development ISO from pinned Debian amd64 inputs. Include a
small Debian userspace in the initramfs so the kernel can start the welcome
screen offline without mounting any disk. Use BIOS and EFI GRUB images and a
shared independent theme. Run the Rust UI as an unprivileged user. Enter opens
the marked console demo. Exit ends the live session. Installation, disk selection,
recovery slots, writable storage, authentication and signing are out of scope.

## Steps and evidence
1. Verify Debian release metadata and lock package URLs and SHA-256. Build entirely
   in regular files. Assemble rootfs and boot images without loop devices or chroot.
2. Exercise the welcome keyboard path and existing UI-02 using Rust tests.
3. Build twice with fixed inputs and compare hashes. Check that a corrupt input
   fails. Inspect the hybrid layout and record toolchain and image metadata.
4. Test T-002/T-003 from ISO bytes in QEMU TCG with SeaBIOS and OVMF, on optical
   and USB media. Require the firmware marker, GRUB, installer welcome, working
   keyboard, demo and clean exit. No host devices or network.
5. Run locked workspace checks, document commands, results and remaining gates
   in STATUS. Push development only. The next milestone is BOOT-02.

## Safety and rollback
Use fresh, private temporary trees. No guest disk mounts, arbitrary shell,
RAID assembly, writes to boot media or installer commands. Never ship the VM
test harness in the image. Reject unverified inputs. No signing keys, uploads or
release. Removing the opt-in builder and welcome mode preserves UI-02.

## Progress and handoff — 2026-12-15
- [x] Verified the Debian 13.8 InRelease with sqv and Debian archive keys.
  SHA-256 of InRelease was `bfacad4ca61899ce20d4a0d439f29339f66541561b67506364efb88e27dee870`.
  Verified Packages.xz against the signed SHA-256 and pinned 19 packages in
  build/debian.lock. Used distribution GRUB 2.12 and GNU Unifont, Linux
  6.12.117, BusyBox static and the minimal runtime libraries. Packaged notices.
- [x] Added boot/grub, boot/initramfs/init and the unprivileged build tooling.
  The first ISO reached a GRUB prompt because early configuration cannot use
  the normal script parser's conditional syntax. Replaced it with boot-drive
  selection using regexp. The next theme had an invalid empty terminal box.
  Removed it and moved the lower color band to the background so keyboard
  hints remain visible. Tests now check the warning, footer and palette.
- [x] Added a dedicated welcome in the Rust console and engine. The live root
  uses a UID check and no-new-privileges. No production login or disk code.
- [x] Two separate offline ISO builds with the same epoch and Cargo cache
  compared equal. All five tests in tests/qemu/boot.py passed, including
  read-only USB boot and serial diagnostics. T-002/003 are covered for the VM.
- [x] Workspace and package verification tests passed. See [STATUS](../STATUS.md)
  for evidence and [build instructions](../../build/README.md) for commands.
  Local changes are based on the SHA above. Check development Actions after push.
  BOOT-02 follows with real boot stages and logs. Secure Boot, installation,
  recovery and owner hardware and graphics signoff remain open.
