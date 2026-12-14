# Implementation status / agent handoff

Last initialized: 2026-12-14.
Baseline inspected: development c4746780b3988ce12fa9c220f56a9d6c82cf08a4.
At baseline the repository held README banner, CSAL 1.0 LICENSE and empty .gitignore. No Rust workspace, executable OS code, CI workflow, ISO or tests existed. Branches development, testing, build, releases; default releases.

This documentation commit establishes the engineering contract only. It does not implement, compile, boot or test CloudNAS. All product requirements and roadmap implementation tasks remain unverified.

| Work package | State | Evidence |
|---|---|---|
| DOC-01 | Handbook prepared | AGENTS.md, PLANS.md, docs index and subsystem specs |
| DOC-02 | Material 3 Expressive Web UI specification prepared | CN-016; WEB-DESIGN-SYSTEM, WEB-COMPONENTS, WEB-UX-FLOWS; no implementation |
| DOC-03 | DSM-style desktop interaction contract added | CN-017; WEB-DESKTOP; documentation only |
| WEB-DESKTOP-01 | NOT STARTED | D-001..D-016 NOT RUN |
| WEB-DS-01 / WEB-UX-01 | NOT STARTED | W-001..W-018 NOT RUN |
| FND-01 | CODE PASS | Intermediate uploads disabled by owner decision. Verify SHA256SUMS on the runner. |
| FND-02 | PARTIAL / VALIDATION PENDING | Read-only procfs/sysfs inventory and CLI; external command adapter and advanced probes deferred |
| Other subsequent roadmap tasks | NOT STARTED | dependencies pending |
| Cargo checks | NOT RUN at commit preparation | local Rust/Cargo unavailable; GitHub Actions required |
| QEMU/physical tests | NOT RUN | image absent |
| Releases | none at baseline | no ISO |

## Next safe action
Verify FND-02 inventory checks on development and record results. Complete FND-02 advanced probes and typed command adapter before SAFE-01; UI-01 can proceed independently. Preserve license and banner, no other branches. No physical disk operations. Use docs/ROADMAP.md and PLANS.md.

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
