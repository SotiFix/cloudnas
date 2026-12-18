# Implementation status / agent handoff

Last initialized: 2026-12-14.
Baseline inspected: development c4746780b3988ce12fa9c220f56a9d6c82cf08a4.
At baseline the repository held README banner, CSAL 1.0 LICENSE and empty .gitignore. No Rust workspace, executable OS code, CI workflow, ISO or tests existed. Branches development, testing, build, releases; default releases.

The Linux development ISO checks seven files in RAM and offers a boot log,
read-only installer welcome and console demo. Installation remains future work.

| Work package | State | Evidence |
|---|---|---|
| DOC-01 | Handbook prepared | AGENTS.md, PLANS.md, docs index and subsystem specs |
| DOC-02 | Material 3 Expressive Web UI specification prepared | CN-016; WEB-DESIGN-SYSTEM, WEB-COMPONENTS, WEB-UX-FLOWS; no implementation |
| DOC-03 | DSM-style desktop interaction contract added | CN-017; WEB-DESKTOP; documentation only |
| WEB-DESKTOP-01 | NOT STARTED | D-001..D-016 NOT RUN |
| WEB-DS-01 / WEB-UX-01 | NOT STARTED | W-001..W-018 NOT RUN |
| FND-01 | CODE PASS | Intermediate uploads disabled by owner decision. Verify SHA256SUMS on the runner. |
| FND-02 | LOCAL AND CI PASS | Linux inventory, optional identifiers, typed command runner, address CLI, fixture-tested SMART health |
| UI-01 | LOCAL AND CI PASS | Pure console input, scene layout and test renderer |
| UI-02 | LOCAL, CI AND VM PASS | Opt-in Linux console demo. Eight diskless QEMU cases. Production DCUI pending. |
| BOOT-01 | LOCAL, CI AND VM PASS | Reproducible Debian live root, GRUB hybrid ISO, T-002/003 and serial diagnostics |
| BOOT-02 | PARTIAL T-013/014 | Measured startup, SHA-256 checks, F11 log and blocking failure screen. Live IP and visual approval pending. |
| SAFE-01 | LOCAL PASS (WSL Linux), CI NOT RUN | Pure device graph, system-device guard, layout planning; T-021/022/023 fixture tests, no OS calls or writes. See docs/plans/SAFE-01.md |
| CORE-01 (slices 1–2) | LOCAL PASS (WSL Linux), CI NOT RUN | Slice 1: deny-by-default RBAC with fresh auth; job state machine with bounded retention; resumable events. Slice 2: atomic revisioned config with idempotent retries; IPC frame, operation allowlist, peer allowlist, replay ledger. No socket server or durable storage yet. See docs/plans/CORE-01.md and CORE-01-slice2.md |
| Other subsequent roadmap tasks | NOT STARTED | dependencies pending |
| Cargo checks | LOCAL PASS | Rust 1.98.1, fmt, Clippy, 68 tests, release build and CLI smoke checks |
| QEMU / physical tests | PARTIAL | UI-02 and live ISO tested in QEMU. Physical hardware NOT RUN. |
| Releases | None | Unsigned development media only |

## Next safe action
Verify CI for the pushed SAFE-01 and CORE-01 commits on development (after owner
authorization to push CORE-01). Then CORE-01 second slice: config transactions and
the Unix-socket request envelope with peer credentials, as pure logic. Finish BOOT-02
(live management IP, visual approval) separately. INST-01 depends on BOOT-02 and SAFE-01.
Keep all storage writes disabled until INST-01 and its tests exist.

## Handoff 2026-12-18 — CORE-01 slice 2, T-038/T-037 (partial)
Base development dca1cd1. Added `crates/cloudnas-config` (in-memory transactional store:
all-or-nothing change sets, STATE_CHANGED on stale revision, idempotent retries, bounds)
and `crates/cloudnas-ipc` (bounded strict frame parser, operation allowlist, peer allowlist
with no implicit root, replay ledger). Pure logic; no socket, SO_PEERCRED or persistence.
Plan: [docs/plans/CORE-01-slice2.md](plans/CORE-01-slice2.md).

Local verification in Ubuntu 24.04 WSL, Rust 1.98.1 pinned, exit 0:
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`: 121 passed in total, 0 failed.

NOT RUN: GitHub Actions for this change, real peer-credential tests on a socket, durable
storage, fuzzing of the frame parser. Committed locally, not pushed.

## Handoff 2026-12-18 — CORE-01 slice 1, T-038 (partial)
Base development 344a04c. Added `crates/cloudnas-auth` (roles, actions, deny-by-default
`authorize`, REAUTH_REQUIRED for mutations) and `crates/cloudnas-jobs` (job state machine,
progress bounds, active and retained limits, bounded event log with Resync). Pure logic; no
socket, PAM, config store or OS work. Plan: [docs/plans/CORE-01.md](plans/CORE-01.md).

Local verification in Ubuntu 24.04 WSL, Rust 1.98.1 pinned, exit 0:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`; auth 6 passed, jobs 11 passed, workspace 102 passed in total.

NOT RUN: GitHub Actions for this change, API/socket peer-credential tests, durable
persistence, and any live privileged path. Committed locally, not pushed.

## Handoff 2026-12-18 — SAFE-01, CN-001/002/003/007/008/009/015
Base development 398ef18d (BOOT-02 partial). Added `crates/cloudnas-storage`:
device graph with validated aliases, stable IDs and parent links; a system-device
guard that protects the root, its ancestors and descendants, and every physical disk
that carries a system device, with all its partitions (whole-disk reservation,
T-022); a single `authorize_destructive` point that denies protected, ambiguous,
unprobed and mounted targets (T-021); layout planning for Basic and RAID1 that
resolves only by stable ID, refuses duplicate or ambiguous IDs, and sorts members so
selection order does not change the plan (T-023). No OS calls and no device writes.
Plan: [docs/plans/SAFE-01.md](plans/SAFE-01.md).

Local verification in Ubuntu 24.04 WSL, Rust 1.98.1 pinned, exit 0 for each:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`; `cloudnas-storage` 17 passed (safe01 integration tests).

NOT RUN: GitHub Actions for this change, the Windows host (no MSVC linker installed),
live probe adapters (sysfs/lsblk/blkid), and any disk test. Changes are not committed
or pushed; the owner must decide on commit and push. No branch promotion or release.

## 2026-12-14 — FND-01 intermediate build policy (CN-012/013)
Base development 04d25b7. The owner chose verification without storing intermediate binaries.
The earlier instructions to retry artifact uploads are superseded. The build workflow still
requires the exact tested SHA, compiles the CLI, runs checks and verifies the package locally.
The job summary includes build metadata and checksums. Release distribution is unchanged.

Local validation on Debian 13, Rust 1.98.1, clean staged source: workflow shell steps passed
(fmt, strict Clippy, 17 tests, release build, CLI version, SHA256SUMS and summary check).
Next verify the same new commit in development, testing and build, with zero uploaded artifacts.

## Handoff log template
Date / agent or human:
Task ID and requirement IDs:
Branch / base SHA / commit SHA (or uncommitted):
Changed files:
What actually works:
Tests (command, environment, outcome, log link):
What was NOT RUN and why:
Blockers / assumptions / ADR references:
Next safe task:
Owner decisions required:

Append real handoff entries; do not fill with invented results. Update this file whenever implementation or validation state changes.

## Handoff 2026-12-14 — DOC-02
Base development bfe298cc0980ef57943cacba5f326aa491e71dbc. Owner requested Material 3 Expressive for Web UI. Updated requirement, agent rules, architecture, decision log, index, roadmap, testing and web specs. Design decisions: proposed responsive route-based workspace, semantic palettes, local fonts/icons and Rust component implementation; final palette/visual baselines and framework require validation. DCUI, branch policy and LICENSE unchanged. No UI code, Cargo build, browser tests or ISO executed. Next task remains FND-01; later WEB-DS-01 implements shared components.

## Handoff 2026-12-14 — DOC-03
Base 17198f8e4d637516fa275d1f98eefd855e0e30ec. Owner clarified web desktop like Xpenology, styled Material 3 Expressive. Supersedes route-based shell proposal; retains colors, DCUI and safety. Window state, taskbar/launcher/widgets, personalization and adaptive contract documented. No code or browser tests. Next remains FND-01. WEB-DESKTOP-01 precedes WEB-01.

## Handoff 2026-12-14 — FND-01
Base c092be18229fbbbdbda31ee91c9ffca96b209972. Minimal dependency-free Rust workspace, pure protocol/core types, CLI version/help, tests and two workflow definitions prepared. Rust pinned to 1.98.1; local compilation NOT RUN (Rust unavailable). Workflow results must be verified separately. No ISO, no disk writes, no actual DCUI or storage guard. See docs/plans/FND-01.md.

## FND-01 validation evidence — 2026-12-14
Tested source SHA: 32ec2a1731e3e8ee08f86d2f374d4ef56aef1e5b. Linux x86-64 Ubuntu 24.04, Rust 1.98.1. Development [run 49250752289](https://github.com/SotiFix/cloudnas/actions/runs/49250752289) PASS; testing [run 49250807566](https://github.com/SotiFix/cloudnas/actions/runs/49250807566) PASS: fmt, Clippy -D warnings, 9 tests (6 unit, 3 integration), release compilation and CLI smoke. Build [run 49250812630](https://github.com/SotiFix/cloudnas/actions/runs/49250812630): exact-SHA testing gate PASS; repeated checks PASS; release compilation PASS; package and SHA256 verification PASS; artifact upload FAIL (GitHub Actions artifact storage quota exhausted). No downloadable artifact. FND-01 code gate passed; artifact-delivery gate BLOCKED until quota restored and build job retried. Do not mark full pipeline green. No ISO or hardware tests. Existing testing/build refs point at tested SHA; releases unchanged. This evidence-only documentation commit is on development. Next: restore storage quota, rerun failed build job for tested SHA; then FND-02. Node20 deprecation warning from pinned actions observed; evaluate newer verified pins separately.

## Handoff 2026-12-14 — FND-02 inventory slice
Read-only hardware crate, fixtures and CLI --hardware implemented; GitHub Actions validation pending. No disk mutation, no actual disk guard, no IP discovery/SMART or external command adapter yet. See docs/plans/FND-02.md. No branch promotion.

First FND-02 CI [49251874817](https://github.com/SotiFix/cloudnas/actions/runs/49251874817) failed at rustfmt (four formatting differences); other steps skipped. Formatting corrected in subsequent commit; awaiting revalidation.

## 2026-12-14 — FND-02 Actions repair (CN-001/009/012)
Base development 0c79e2df6dc3414888c12c9d481c45b2edad103e. [Testing run 49252014785](https://github.com/SotiFix/cloudnas/actions/runs/49252014785)
failed at Clippy after formatting passed. Reproduced clippy::collapsible_match locally.
Moved CPU model validation into the match guard and added a regression test for empty,
invalid and duplicate models. Pinned checkout v6.1.0 and upload-artifact v7.0.2 to their
upstream commits for Node 24. The testing SHA gate and mandatory artifact upload remain in place.

On a clean export of the fix (Debian 13 x86-64, Rust 1.98.1), cargo fmt --all -- --check,
cargo clippy --workspace --all-targets --locked -- -D warnings, cargo test --workspace --locked
(17 passed), cargo build --workspace --release --locked and CLI --version/--help/--hardware
all exited 0. No ISO, QEMU or physical hardware tests. Verify the new SHA in Actions.

[Build attempt 2](https://github.com/SotiFix/cloudnas/actions/runs/49250812630/attempts/2)
for 32ec2a1 passed packaging and checksum verification but GitHub refused the upload again
due to artifact storage quota. This repository reported zero artifacts and caches. After
storage becomes available, retry the failed job on the current approved build candidate.

## Handoff 2026-12-14 — FND-02 local validation and advanced probes
CN-001/007/008/009. Started on development 0c79e2df, revalidated on base 1da29468b05ff0158c72117fbe3beb60128ccdd2.
Debian 13 x86-64, Rust/Cargo 1.98.1, iproute2 6.15.0. Base ran 16 tests successfully but
Clippy rejected the CPU model match. Corrected it and added sysfs identity hints in
`crates/cloudnas-hardware`, typed JSON probes in `crates/cloudnas-probes`, and address reporting
in `crates/cloudnas-cli`. Updated workspace manifests/lock, testing.yml, README and
[plan](plans/FND-02.md). No writes to disks under test, no SMART calls to host devices.

Local checks after changes (each exited 0):
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked` — 30 passed, 0 failed, 0 ignored (10 unit, 20 integration).
- `cargo build --workspace --release --locked`
- `./target/release/cloudnas` with each of `--version`, `--help`, `--hardware` and `--addresses`.
  Compared names and CIDRs with `/usr/sbin/ip -j address show` in the same namespace.
  All 3 interfaces and 6 prefixes matched. No IP or MAC values appeared in the hardware report.

NOT RUN: remote CI for these local changes, physical SMART (fixtures only), QEMU or ISO tests
(no OS image). No storage authorization implemented. No branch promotion or release.

## 2026-12-14 — verified Actions results for 04d25b7
The owner authorized promotion through testing and build. Confirmed development, testing
and build at 04d25b7d85f0a89167474051f4bfa04c59da9827. Releases remains 2af5a39.
The CI repair includes the model match fix and regression test. The additional FND-02
probes are still local (30 tests) and are excluded from this candidate (17 tests).

- [development](https://github.com/SotiFix/cloudnas/actions/runs/49255542754) PASS.
- [testing](https://github.com/SotiFix/cloudnas/actions/runs/49255642598) PASS.
- [build](https://github.com/SotiFix/cloudnas/actions/runs/49255738279) FAIL on
  upload only. Exact SHA check, Rust checks, release compilation and package verification
  passed. GitHub reported Artifact storage quota has been hit. No Node 20 annotations.
  Repository artifacts and cache usage both zero. Once quota is available, use
  `gh run rerun 49255738279 --failed -R SotiFix/cloudnas` and verify artifact delivery.
  The locally built ZIP from the same Git archive passed extraction, SHA256SUMS, version
  and hardware smoke checks. This is separate from GitHub artifact delivery.

## 2026-12-14 — FND-01 verification and FND-02 submission
[Development](https://github.com/SotiFix/cloudnas/actions/runs/49257953242),
[testing](https://github.com/SotiFix/cloudnas/actions/runs/49258025031) and
[build](https://github.com/SotiFix/cloudnas/actions/runs/49258128605) all passed at
1da2946. The build verified checksums on the runner and uploaded zero artifacts as requested.
This supersedes the old quota retry instructions. The FND-02 changes above passed the same
local workspace checks again (30 tests) and will be checked separately on development.


## Handoff 2026-12-14 — UI-01, CN-001/002/003/007/009/015
Base development 8dcd5182ff615fe7b34449fd22ec7bf249ffde72. [FND-02 CI](https://github.com/SotiFix/cloudnas/actions/runs/49258725946)
passed including the real Linux address smoke. SMART remains fixture-only.
Added crates/cloudnas-console-engine, workspace dependency pins, a development SVG
example, tests and [plan](plans/UI-01.md). README documents reproduction.
The scene engine handles English layout, navigation, display bounds, unavailable
services and authentication request correlation. It has no OS command execution.

Debian 13 x86-64, Rust 1.98.1 local PASS: `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked` (41 passed, 0 failed or ignored),
`cargo build --workspace --release --locked` and CLI --version/--help/--hardware/--addresses.
Inspected preview modes welcome/auth/menu/power. NOT RUN: real PAM, kernel console,
QEMU boot, physical displays, owner visual signoff and end-to-end T-014/015.
These require additional implementation or review. Next task UI-02. No release.

## Handoff 2026-12-14 — UI-02, CN-001/002/003/007/009/015
Base development e7b87ebef1033f43c7e0a1633952e3409252125a.
[UI-01 CI](https://github.com/SotiFix/cloudnas/actions/runs/49259665982) passed.
Added the opt-in Linux frontend in crates/cloudnas-console, bitmap rendering and
demo labels in crates/cloudnas-console-engine, dependency pins, PTY tests and a
[QEMU harness](../tests/qemu/README.md). See [plan](plans/UI-02.md) and
[backend limits](DCUI.md#linux-preview-ui-02). CLI behavior and build artifact policy are unchanged.

Debian 13 amd64 and Rust 1.98.1, local PASS, exit 0 for each command.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- `cargo test --workspace --locked` (56 passed, 0 failed or ignored, including six PTY tests).
- `cargo build --workspace --release --locked`, CLI `--version`, `--help`, `--hardware`,
  `--addresses` and console `--help`.
- `UI02_KERNEL=6.12.117+deb13-amd64 tests/qemu/console.sh` with the extracted Debian
  tree in UI02_SYSROOT and QEMU 10.0.13 on PATH. Eight fresh TCG guests with 512 MiB
  each, two virtual CPUs, no drives or network. Explicit DRM, fbdev, tty and serial
  plus automatic selection of each passed the welcome, F2, Enter, Esc and Ctrl+C
  path. The guest checked the original stty state after each exit. The four graphics
  cases had byte-identical corresponding 800×600 PPMs with the exact four colors.
  Inspected the welcome, demo login and customization captures.

SHA-256 for the measured local run. The disposable initramfs includes file timestamps.

| Input | SHA-256 |
|---|---|
| Release cloudnas-console | `32b859ca300dcc72fa6ceae860911427cda57d39a56e410f8e2d58d3385f8f00` |
| Debian kernel | `14159c607ad9762133db41e479dafecde1d6a5fe715a8d65d292a3262e4b6bed` |
| Temporary initramfs | `cbea9d22a7591729b23d931ab976d8b7f5e912e42a37f71f519974352a288511` |

Partial evidence for T-012/014/015 only. NOT RUN for ISO/GRUB boot, integrated VT
services, PAM, physical displays, IPMI or owner approval of visual baselines.
These require separate implementation, hardware or review. Next task BOOT-01.
No release or branch promotion.

## Handoff 2026-12-15 — BOOT-01, CN-001/002/003/004/007/008/009/012/013/015
Base development 5debbdc7bd4599ef8bd23680466dc310f1d55fc0.
[UI-02 CI](https://github.com/SotiFix/cloudnas/actions/runs/49316449327) passed.
Added boot/grub, the minimal Debian live root and init, [image tooling](../build/README.md),
package locks and notices, the Rust installer preview, [QEMU tests](../tests/qemu/boot.py)
and workflow input checks. See the [plan](plans/BOOT-01.md) for issues and fixes.
The CLI and zero-upload policy are unchanged.

Local PASS on Debian 13 amd64 with Rust 1.98.1. Each command exited 0.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked` (59 passed, 0 failed or ignored),
  `cargo build --workspace --release --locked` and CLI version/help/hardware/address checks.
- `sh -n boot/initramfs/init`, Python compilation and `python3 -m unittest discover -s build -v`
  (5 passed, including corrupt cache, bad download, absent package and symlink refusal).
- `SOURCE_DATE_EPOCH=1797327351 python3 build/iso.py --offline` with two fresh output
  paths and the same verified cache. ISO and manifest compared byte for byte before commit.
  Linux 6.12.117+deb13-amd64. ISO 29,194,240 bytes.
  ISO SHA-256 `5988691552bd26f1dbe057b47be906edcb6267a22463959ba53390dde1853d8d`.
  Rootfs SHA-256 `6fc8b9431c8f9d27568c16fbde3f38fded84bc5118380072e4832322eeffd9a1`.
- `python3 tests/qemu/boot.py <iso>` on that digest. QEMU 10.0.13 TCG, 1 GiB,
  2 CPUs, no NIC or data disks, SeaBIOS 1.16.3 and OVMF 2025.02. T-002/003
  passed from both optical and read-only USB media. The GRUB selection,
  UID 1000 welcome, Enter, F2, Enter, Esc, Ctrl+C and guest poweroff were
  verified. Corresponding installer captures matched at 800×600. The fifth case
  selected BIOS serial diagnostics and verified the welcome and Esc exit.

NOT RUN for OS installation, same-source overwrite, signed payloads, physical
hardware and owner visual signoff. These require future stages or review. Next
BOOT-02. No branch promotion or release.

## Handoff 2026-12-16 — BOOT-02, CN-001/002/003/004/007/008/009/013/015
Base development df6decbaf22910876790e9ae8315753342ad0f43.
[BOOT-01 CI](https://github.com/SotiFix/cloudnas/actions/runs/49510082437) passed.
PID 1 records six events in RAM. The unprivileged Rust console reads bounded
records, shows actual inventory and checks seven files before opening the
welcome. F11 opens the log on success or failure. Changes cover
`boot/initramfs/init`, `build/`, both console crates, `tests/qemu/`,
the development workflow's syntax checks and [documentation](plans/BOOT-02.md).
The zero-upload policy remains in effect.

Local PASS on Debian 13 amd64, Rust 1.98.1. The following commands exited 0.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked` (68 passed, 0 failed or ignored),
  `cargo build --workspace --release --locked` and CLI version/help/hardware/address checks.
- `sh -n boot/initramfs/init`, `python3 -m py_compile build/iso.py build/notices.py tests/qemu/boot.py tests/qemu/boot_fault.py`
  and `python3 -m unittest discover -s build -v` (6 passed).
- `UI02_KERNEL=6.12.117+deb13-amd64 tests/qemu/console.sh` with an extracted
  Debian tree in UI02_SYSROOT. All eight UI-02 backend and fallback cases passed.
- `python3 build/iso.py --offline --cache <verified-cache> --output <new-directory>`
  twice on the pre-commit tree. ISO and manifest matched byte for byte.
  Linux 6.12.117+deb13-amd64, epoch 1797327592, image size 29,321,216 bytes.
  This development image carries the dirty suffix and differs from a clean build.
  ISO SHA-256 `d5d6a9b5102da4afaa3f6ac07e359604c1ee2be5e2e4d55bb30b06e7c7f22530`.
- `python3 tests/qemu/boot_fault.py --cache <verified-cache>` generated and
  booted two separate disposable images. A bad BusyBox digest stopped the
  counter at 2/7, a FIFO build record at 0/7. Both blocked Enter, opened
  the log, returned to the same error and powered off on Esc.
  Fault ISO SHA-256 `e28517053c73b513662a7d4bd5b7028499169e993fb1c2c0e068e50e130aba58`.
  FIFO ISO SHA-256 `380144ab6a222b49766cd08eb365badb8f9ca5ae43ce32ace2c283275d99623a`.
- `python3 tests/qemu/boot.py <iso> uefi-cd bios-serial bios-usb uefi-usb bios-cd`
  on the normal digest above. QEMU 10.0.13 TCG with 2 CPUs, 1 GiB, no NIC or
  data disks. T-002/003 passed with SeaBIOS 1.16.3 and OVMF 2025.02. All
  graphical cases checked the splash, boot log, welcome, demo navigation and
  guest shutdown. The serial case matched processor count and memory against
  procfs, build against the host manifest, and all seven steps in order.

Partial T-013/014. Live management IP, visual approval, physical hardware,
signed installation, media detachment and disk writes remain unverified.
See the [build instructions](../build/README.md) to reproduce the checks.
Next SAFE-01. No promotion or release.
