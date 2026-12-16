# BOOT-02 — live boot stages, splash and diagnostics

2026-12-16, development df6decbaf22910876790e9ae8315753342ad0f43.
CN-001/002/003/004/007/008/009/013/015, ADR-001/002/005/006/007.
Read BOOT-INSTALLER, DCUI and TESTING. BOOT-01 boots a minimal Debian root
from GRUB into the installer preview. Its console has no startup progress,
diagnostic history or file corruption gate. Installation remains disabled.

## Design and safety
PID 1 records its real mount, firmware, module and permission results in RAM
and on the serial console. The UID 1000 console reads a bounded list of known
events and shows measured CPU and memory, firmware, display and build ID.
Count files only after a successful SHA-256 comparison against a fixed list.
Use RustCrypto sha2 0.10.9 (MIT or Apache-2.0) with streaming reads, so
progress needs no arbitrary commands or synthetic delays. The unsigned list
detects accidental corruption of selected live files after boot. It provides
no boot trust, installation authorization, signed payload or source detachment.

Keep the early failure path independent of graphics. Once the screen is
available, block the welcome on invalid metadata or failed verification and
show the reason. F11 opens the in-memory log. Retain the BOOT-01 welcome,
demo navigation, controlled shutdown, tty and serial fallback. No raw command
lines, network identifiers or arbitrary kernel logs in the interactive log.
Use only disposable VMs. The fault tests change a checksum or replace the
build record with a FIFO on separate media. No runtime fault switches.
Rolling back the live entry point and image
changes preserves the standalone demo and preview.

## Acceptance and handoff
1. Test parsing, file bounds, integrity failures, screen clipping, keyboard
   navigation and exact colors. Run the workspace quality gates.
2. Build reproducible live media with the BOOT-01 locked inputs. Boot SeaBIOS
   and OVMF from read-only CD and USB. Validate live splash, F11, welcome,
   F2 and clean shutdown. Check real procfs values against the UART display.
3. Confirm a bad digest or FIFO blocks entry and the failure log remains usable.
   Record evidence, limits, paths and the next safe milestone in STATUS.
   Submit development only. No promotion or release.

## Progress 2026-12-16
- [x] Added the PID 1 event record, Rust checks and scenes, image metadata
  and tests. The console and engine suites passed including bounded read,
  special file refusal, ordering, clipping and counter overflow tests.
- [x] Rechecked the standalone demo after splitting the live entry point.
  All eight UI-02 QEMU cases restored their terminals.
- [x] Addressed two findings during validation. The GRUB capture could race
  the theme renderer and caught the pre-menu text during a repeat run.
  Wait for the actual menu entries and a complete frame within a deadline.
  A privileged reference read of the build ID could block on a FIFO.
  The serial test now compares the displayed ID against the host manifest.
- [x] A parallel UEFI run timed out after GRUB had loaded the initramfs.
  Increased the kernel startup allowance from 35 to 75 seconds under TCG
  and retained a finite 135-second case limit. The GRUB keyboard deadline
  and the live console checks are unchanged. The UEFI CD rerun passed.
- [x] Both damaged images stopped on the expected file count and retained
  log access. The normal pre-commit build and repeat matched byte for byte.
- [x] All five normal firmware and serial cases passed together after the
  timing fixes. CPU, memory, build and ordered progress matched in the guest.

## Handoff
The [dated status](../STATUS.md) records the development base, changed paths,
commands, pre-commit digests and limits. Follow [the build guide](../../build/README.md)
to repeat on a clean checkout. T-013/014 still require a configured management
IP and visual approval. Next implement the SAFE-01 guard on virtual fixtures.
