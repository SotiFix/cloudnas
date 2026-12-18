# SAFE-01 — device graph, system-device guard, pure layout planning

## 1. Goal and non-goals
- Goal: a pure, testable domain layer that decides which devices may ever be offered
  for data use or destroyed, and plans Basic and RAID1 layouts from eligible disks only.
- Requirements: reserve the entire system device regardless of free capacity; deny at
  the privileged backend; ambiguity is a block, not a guess; fail closed (AGENTS.md).
- Test IDs: T-021 (system aliases and partitions), T-022 (oversized system disk),
  T-023 (duplicate IDs and reorder). Roadmap dependency: FND-02.
- Non-goals: probing real hardware (sysfs, lsblk, blkid, SMART); any command execution;
  any write; CHR; LVM; encryption; confirmation tokens or plan digests (later stages).

## 2. Current facts
- Base: development 398ef18 (BOOT-02 partial). No storage crate existed before this change.
- Added: `crates/cloudnas-storage` (no external dependencies), added to the workspace.
- Test fixtures are virtual; no host device is read or written.

## 3. Design
- `graph`: `StableId` (printable ASCII, 1..=128 bytes), `Device` (kind Disk / Partition /
  Virtual, size, parents, mounted, signature, explicit eligibility, probe completeness),
  `Inventory` (validated names, parent links, aliases, cycle check). Stable IDs shared by
  two devices are ambiguous and resolve to an error.
- `guard`: `GuardReport::evaluate(inventory, system_roots)` resolves each root through
  aliases, then protects the root (`SystemRoot`), every physical disk carrying a system
  device (`SystemDisk`), and every device on or under such a disk (`SystemDependent`).
  `check_eligible` checks protection first, then probe state, ambiguity, stable ID, kind,
  mount state, dependents, signatures, size and explicit eligibility.
  `authorize_destructive` is the single gate for destructive routes.
- `plan`: `plan_layout(inventory, report, layout, selection)` accepts only stable IDs,
  requires exact member count (Basic 1, RAID1 2), refuses duplicates, sorts by stable ID,
  and computes usable = smallest member and unused = total - usable * members.
- Alternatives rejected: resolving disks by kernel name (unstable across reboots and USB
  re-enumeration); letting the UI decide protection (must be backend-enforced).

## 4. Milestones and evidence
| Step | Command | Result |
|---|---|---|
| M1 fixture-level acceptance tests | `cargo test -p cloudnas-storage --locked` | 17 passed (WSL, Rust 1.98.1) |
| M2 formatting | `cargo fmt --all -- --check` | exit 0 |
| M3 strict lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| M4 workspace | `cargo test --workspace --locked` | exit 0 |

Windows host: the MSVC linker is not installed, so tests cannot link there. Run the
suite in Linux (CI or WSL).

## 5. Safety
- No `unsafe`; workspace lint `unsafe_code = forbid` applies.
- Unknown or missing system roots return errors; an empty root list is refused.
- Protection overrides explicit eligibility (tested with an explicitly eligible system disk).
- Duplicate stable IDs block every route that uses them, including selection on the
  system disk's duplicate.
- Failure injection covered: unknown alias, alias conflict, alias shadowing a device,
  duplicate name, unknown parent, cycle, invalid ID, mounted disk, disk with dependents,
  disk with signature, zero capacity, incomplete probe, duplicate selection, wrong count.

## 6. Progress
- 2026-12-18: crate, guard, plan and tests written. Two fixture gaps fixed (missing
  `/dev/sda` alias; test used a non-alias path). Final run: 17/17 storage tests, workspace
  green in WSL.

## 7. Handoff
- Changed paths: `Cargo.toml` (workspace member), `crates/cloudnas-storage/**`,
  `docs/plans/SAFE-01.md`, `docs/STATUS.md`.
- Commit state: uncommitted on local `development` in the working copy. Not pushed.
- Next action: owner decides on commit and push; then CI on the exact SHA. Then BOOT-02
  completion and INST-01 planning.
- Reproduce: in Linux with Rust 1.98.1, `cargo test -p cloudnas-storage --locked`.
