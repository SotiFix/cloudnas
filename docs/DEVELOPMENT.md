# Developer and multi-agent workflow

## Setup
Use dedicated Debian 13 amd64 VM or Linux development host; Windows users may use WSL for Rust builds, but real boot/KMS/USB tests require QEMU or physical test host. Clone private repo via authorized credentials, never store tokens in Git. Commands:
    git clone https://github.com/SotiFix/cloudnas.git
    cd cloudnas
    git switch development
    git status --short
    git log -5 --oneline
Install Rust via official rustup or approved pinned toolchain; cargo/rustfmt/clippy, build-essential/pkg-config, QEMU x86, OVMF, xorriso, GRUB utilities, squashfs-tools, Debian rootfs builder (mmdebstrap candidate), mdadm/lvm2/e2fsprogs/btrfs-progs/cryptsetup/smartmontools as needed. Exact package list and versions will be maintained in build manifests when implemented; do not assume existing scripts. Use isolated VM for privileged operations. Never grant container access to host block devices. Check disk space and artifact size before builds.

## Git
Only development -> testing -> build -> releases. No extra branches (including agent-created remote branches). Local unpushed working state allowed; avoid concurrent edits to shared development; coordinate task ownership and paths. Inspect git status, preserve unrelated changes; no reset --hard, force push, delete branches, or rewrite history. Before pushing check remote head; reconcile conflict without dropping work. Conventional commits docs:, feat:, fix:, test:, build:, refactor:. One coherent change with tests/docs. Promotion requires authorized PR/merge or fast-forward, with traceable tested source SHA; no fixes only in build/testing/release, return fixes to development. Keep release code and artifacts provenance aligned. Default branch releases. Protect promotion branches via owner-managed rulesets; not configured by this document.

## Code conventions
Rust workspace with shared dependency versions, lockfile committed, pinned stable toolchain/MSRV recorded, edition chosen after toolchain proof. Library-first typed domain models, explicit error enums, serde versioning, dependency injection for commands/clock/devices, unit test pure logic. Async with bounded concurrency and cancellation, no blocking disk I/O on executor. Use absolute trusted executable paths and argument arrays, check exit status, bounded stdout/stderr, timeouts, locale-independent structured output, never concatenate user input into shell. Minimize unsafe; document invariants and tests. No plaintext credentials. Use structured tracing (severity, timestamp, subsystem, request ID) with human-readable and JSON output where useful. No hard-coded demo IP/hardware in production. Comment why, not just what. Handle overflow, zero capacity, Unicode, missing devices, permissions, partial errors.

## Commands (once workspace exists)
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    cargo build --workspace --locked --release
Run relevant integration/VM tests from documented scripts as they are implemented. Do not invoke destructive tools on local disks. CI failures must be fixed, not hidden with allow-failure or disabled tests. Use mocks only in test/demo, label simulation clearly.

## Handoff for humans, Codex, ChatGPT
Start with AGENTS.md, docs/STATUS.md and relevant spec. For each work package use PLANS.md. At finish update STATUS with exact task ID, base/commit SHA, touched paths, actual test commands/results (PASS/FAIL/NOT RUN), limitations, decisions, blockers and next task. A second agent must reproduce without chat history. If plan conflicts with repo code, inspect and update docs or propose ADR; never overwrite working implementation based on old chat. Keep issue/PR links if available. Report what is implemented versus planned. No claims about tests/commits absent evidence. If unable to push, leave changes intact and report local state. Maintainer approves product changes, stable release, destructive physical-device tests and licensing changes.

## Suggested initial Codex task
Read all handbook files and current status; implement only FND-01 from ROADMAP in development. Inspect repository first, create minimal Rust workspace with real shared types and tests; pin toolchain after verifying environment. Configure CI only if permitted, run available checks, update status. Do not create new branches, publish release, change license/banner or write disk images to physical hardware. Stop after acceptance or document precise blocker. Next session reads updated status and continues the next unblocked task.
