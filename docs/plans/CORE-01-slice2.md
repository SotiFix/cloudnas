# CORE-01 slice 2 — transactional config and IPC envelope

## 1. Goal and non-goals
- Goal: pure logic for two pieces of the management agent boundary:
  (a) a transactional configuration store with optimistic revisions and idempotent retries;
  (b) the request envelope for the privileged Unix-socket agent: bounded frames, strict
  layout, operation allowlist, peer-credential allowlist, and replay refusal.
- Requirements: ARCHITECTURE.md (typed Unix IPC, peer credentials, bounded message size,
  request IDs, structured errors, no arbitrary exec, optimistic config revision,
  idempotency key); NETWORK-SECURITY.md (operation allowlist, peer creds plus delegated
  actor, replay protection, bounded inputs).
- Test IDs: T-038 (privilege/API abuse), T-037 (reset config preserves data — modeled
  only as atomic revisioned changes), T-016/T-020 are not in this slice.
- Non-goals: socket server, SO_PEERCRED syscall, SQLite/fsync, backup and migration of
  config, REST/SSE handlers, authenticated delegated-actor tokens, and any privileged action.

## 2. Current facts
- Base: development dca1cd1 (CORE-01 slice 1 pushed).
- Added crates: `cloudnas-config` and `cloudnas-ipc`. Neither has external dependencies.

## 3. Design
- `cloudnas-config::ConfigStore`
  - `apply(expected_revision, idempotency_key, changes)` validates the whole change set,
    then applies it or changes nothing.
  - Stale expected revision returns `STATE_CHANGED`.
  - A repeated idempotency key with the same changes returns the first revision; with
    different changes it returns `IdempotencyConflict`. A replay ignores the revision check,
    so a client that lost a response can retry safely.
  - Bounds: 256 keys, 512-byte values without control characters, 64-byte keys from
    `[a-z0-9._-]`, 1024 retained idempotency records.
  - Removing a key twice in one change set is a no-op (checked by a test).
- `cloudnas-ipc`
  - `parse_frame` checks size first, then UTF-8, then the fixed four-line layout, then
    version, request ID and operation allowlist.
  - `check_peer(cred, allowed_uids)`: pid 0 is unknown; root is not implicitly trusted.
  - `ReplayLedger` refuses a reused request ID within a bounded window.
- Alternatives rejected for this slice: JSON via serde (adds a dependency before the schema
  is settled; the line format is strict and easy to fuzz later); a generic key-value
  config API without revisions (cannot give STATE_CHANGED).

## 4. Milestones and evidence
| Step | Command | Result |
|---|---|---|
| M1 config tests | `cargo test -p cloudnas-config --locked` | tests/core01_config.rs, run in WSL |
| M2 IPC tests | `cargo test -p cloudnas-ipc --locked` | tests/core01_ipc.rs, run in WSL |
| M3 formatting | `cargo fmt --all -- --check` | exit 0 |
| M4 strict lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| M5 workspace | `cargo test --workspace --locked` | exit 0, 121 passed in total |

Run in Ubuntu 24.04 WSL with Rust 1.98.1.

## 5. Safety
- Deny by default: unknown operations, unknown peers, pid 0, replayed IDs, and oversize
  frames are refused before any work.
- No generic exec: the operation enum has no string passthrough.
- Config changes are all-or-nothing; a bad key in a batch never leaks earlier writes.

## 6. Progress
- 2026-12-18: both crates and tests written; first run was green in WSL.

## 7. Handoff
- Changed paths: `Cargo.toml` (members), `Cargo.lock`, `crates/cloudnas-config/**`,
  `crates/cloudnas-ipc/**`, `docs/plans/CORE-01-slice2.md`, `docs/STATUS.md`.
- Commit state: committed locally on development, not pushed (needs owner approval).
- Next action: the socket server adapter with real peer credentials and a fuzz/property
  test on `parse_frame`, then durable config storage under CORE-01 or CONFIG-01.
- Reproduce: `cargo test -p cloudnas-config -p cloudnas-ipc --locked` on Linux.
