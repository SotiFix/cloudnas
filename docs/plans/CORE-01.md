# CORE-01 — policy and job core (first slice)

## 1. Goal and non-goals
- Goal: pure, testable building blocks for the management API agent: a deny-by-default
  role policy with fresh authentication for mutations, and a job state machine with
  bounded retention and a bounded, resumable event log.
- Requirements: RBAC roles from NETWORK-SECURITY.md; "every mutating request requires
  scoped capability/session and fresh authorization"; bounded job queues and logs
  (ARCHITECTURE.md); reconnect/resync for events; stable error codes NOT_AUTHORIZED.
- Test ID: T-038 (privilege/API abuse) for the parts modeled here.
- Roadmap dependencies: FND-02 and SAFE-01 (both done on development).
- Non-goals in this slice: PAM, sessions, peer credentials, Unix socket server, REST/SSE
  handlers, config store (SQLite), durable job persistence, OS cancellation of running
  work, and any storage or network mutation. These are later CORE-01 slices.

## 2. Current facts
- Base: development 344a04c (SAFE-01 pushed by the owner's session).
- Added crates: `cloudnas-auth` (role policy) and `cloudnas-jobs` (jobs and events).
  Neither depends on other workspace crates or on external crates.

## 3. Design
- `cloudnas-auth`: `Role` (administrator, storage-operator, backup-operator,
  read-only-auditor, normal-user; unknown names return None and must be denied), `Action`,
  `Session { principal, role, fresh_auth }`, and `authorize()`. Order of checks: role
  grant first (NOT_AUTHORIZED), then fresh authentication for mutating actions
  (REAUTH_REQUIRED). Normal users get no management actions.
- `cloudnas-jobs`: `State` (Queued, Running{progress}, Succeeded, Failed, Cancelled),
  `JobStore` with transitions start, progress, succeed, fail, cancel. Terminal states
  never change. Progress is 0..=100 and monotonic. Limits: active jobs (refused when full),
  retained jobs (oldest terminal evicted; active jobs are never dropped). `EventLog` is a
  ring with monotonic sequence numbers; `since(cursor)` returns `Resync{oldest_seq}` when
  the cursor is older than the retained window.
- Alternatives rejected: putting RBAC inside the storage crate (wrong boundary; the policy
  must sit in front of all subsystems); unbounded job history (violates bounded-resource rule).

## 4. Milestones and evidence
| Step | Command | Result |
|---|---|---|
| M1 policy tests | `cargo test -p cloudnas-auth --locked` | 6 passed (tests/core01_auth.rs) |
| M2 job tests | `cargo test -p cloudnas-jobs --locked` | 11 passed (tests/core01_jobs.rs) |
| M3 formatting | `cargo fmt --all -- --check` | exit 0 |
| M4 strict lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| M5 workspace | `cargo test --workspace --locked` | exit 0, 102 passed in total |

Run in Ubuntu 24.04 WSL with Rust 1.98.1. The Windows host has no MSVC linker.

## 5. Safety
- Deny by default: unknown roles, unknown actions for a role, and mutations without fresh
  authentication are all refused.
- No secrets are stored or logged. Principal names are plain strings supplied by the caller.
- Job queue and event log have explicit bounds; zero limits are raised to one.
- Invalid transitions and out-of-range progress are typed errors, not silent changes.

## 6. Progress
- 2026-12-18: crates and tests written; first run had a stale Cargo.lock (regenerated with
  `cargo metadata`); final run green in WSL.

## 7. Handoff
- Changed paths: `Cargo.toml` (members), `Cargo.lock`, `crates/cloudnas-auth/**`,
  `crates/cloudnas-jobs/**`, `docs/plans/CORE-01.md`, `docs/STATUS.md`.
- Commit state: committed locally on development; not pushed (needs owner approval).
- Next action: CORE-01 second slice — config store transactions and the Unix-socket
  request envelope with peer credentials, as a pure parser and dispatcher with tests.
- Reproduce: `cargo test -p cloudnas-auth -p cloudnas-jobs --locked` on Linux.
