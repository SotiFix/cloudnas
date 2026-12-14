# CloudNAS — instructions for all engineering agents

Applies to the entire repository, including Codex, other coding assistants and human contributors. This is a source-available NAS operating system maintained by SotiFix. Read [docs/README.md](docs/README.md), [requirements](docs/REQUIREMENTS.md) and [status](docs/STATUS.md) before making changes. Read the relevant subsystem specification in full. For multi-step work maintain an execution plan using [PLANS.md](PLANS.md).

## Non-negotiable owner requirements
- Own product code in Rust. Linux/Debian is the base, not a custom kernel; use existing system utilities where appropriate.
- ESXi 8.0 is the independent visual and interaction reference for bootloader, startup, installer, DCUI, diagnostic consoles, recovery and shutdown. Replace gray with #003B7E and yellow with #0093D1; retain black/white and existing interaction patterns. English console. CloudNAS branding only. No proprietary VMware/Synology code, fonts, graphics or firmware.
- DSM/Xpenology is the NAS functionality and browser desktop interaction reference, not a dependency.
- Web UI must follow Material 3 Expressive (CN-016), with DSM/Xpenology desktop behavior (CN-017), not DSM visual assets or ESXi web styling. Read docs/WEB-DESIGN-SYSTEM.md, WEB-COMPONENTS.md, WEB-DESKTOP.md and WEB-UX-FLOWS.md before frontend work. Use shared semantic tokens, adaptive layouts, local assets, accessible light/dark themes and real backend states. Keep DCUI styling unchanged.
- Install to USB, SATA, SAS or NVMe, including the very same USB from which the installer started. Fully detach the source after verified RAM copy before allowing overwrite. Offline installation.
- Reserve the entire physical system device, irrespective of free capacity. Never offer it for user storage, RAID, cache, spare, swap, apps, containers or VMs. Deny at the privileged backend, not just UI.
- Boot and local management work without data disks, network or Web UI.
- Unknown disks are never automatically initialized, assembled writable, repaired or formatted. Never run destructive commands against host disks during development. Test with disposable virtual disks only.
- A/B system update and recovery; updates never modify data pool formats automatically.
- Only existing branches: development, testing, build, releases. Write development work only to development; no branch creation, force push, history rewriting, release publishing, or promotion without explicit owner authorization. Never modify LICENSE or brand assets without permission.

## Start every task
1. Inspect current branch, git status, HEAD, last commits and relevant source/tests. Do not discard unrelated work. If not on development, switch only when safe; otherwise report the conflict.
2. Read status, requirements and applicable specs; compare documented status with code. Pick the next unblocked milestone or the owner's specific task.
3. For substantial work, create/update a scoped plan under docs/plans/ with acceptance tests and risk boundaries. Use test doubles for external commands and keep the implementation incremental.
4. Check dependencies, upstream docs and licensing before adding crates or tools. Keep Cargo.lock and a pinned toolchain; do not invent versions or claim commands exist before implementing them.

## Engineering rules
- Rust: typed errors, explicit Result, no unwrap/expect on user or device input, bounded IO, checked arithmetic, no shell interpolation, audited unsafe with documented invariants. Separate pure domain logic from OS adapters. No fake success or sample data in real screens.
- UI/HTTP processes unprivileged; privileged agent uses allowlisted typed requests, peer credentials, authenticated sessions, authorization and device revalidation. No arbitrary command execution API. Do not expose secrets in logs, screenshots, tests or commits.
- For mutation: discover -> validate -> plan -> authorize/confirm -> lock -> revalidate -> execute -> verify -> audit. If identity or state is uncertain, fail closed. Do not bypass safety checks to make tests pass.
- Run relevant tests and record actual commands/results. When workspace exists: cargo fmt --all -- --check; cargo clippy --workspace --all-targets --locked -- -D warnings; cargo test --workspace --locked. Additional QEMU/security/visual tests for affected components. If unavailable, record NOT RUN and why. Never claim a pass without evidence.
- Preserve public interfaces or document migrations; update docs and acceptance tests with implementation. No mass stub crates, mock production behavior, unfinished TODOs masquerading as completed functionality.
- Do not change LICENSE, requirements, colors, branch model, product name or safety invariants on your own. Record proposed architectural changes in an ADR and surface unresolved conflicts.

## Finish and handoff
Update docs/STATUS.md: task ID, actual changes, commit or base SHA, tests with outcomes, blockers, remaining work, next safe action. Keep a dated handoff entry for significant tasks. Review git diff, commit only intended changes if requested/allowed by environment, never report a commit/push that did not occur. Do not label an ISO stable unless release gates in docs/BUILD-CI-RELEASE.md and docs/TESTING.md are satisfied. A mockup is not a booted system; a successful compile is not a successful installation.

## Sources and precedence
Owner requirements and safety invariants > accepted architectural decisions > subsystem specifications > examples and plans. Proposed values are not measured facts. If uncertain, keep safe behavior and document the decision for SotiFix. See docs/REFERENCES.md for upstream sources. Repository instructions do not supersede platform safety or user authorization.
