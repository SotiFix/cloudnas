# ADR 0005 · Image build inputs

**Accepted.** Assemble a Debian minimal root from authenticated, snapshot-pinned binary packages. Install locked Rust artifacts and tracked CloudNAS overlays, then assemble a hybrid bootable ISO on an isolated Linux runner. Record a manifest for each candidate.

Remastering an interactive installation obscures provenance. Rebuilding the entire Debian archive from source adds an unnecessary maintenance burden for this target. Binary snapshots require deliberate refreshes for security fixes and archival of the authenticated inputs.

An image qualifies only after two clean builds agree byte for byte and firmware smoke tests pass. Investigate differences before promotion. Signing and release publication are distinct owner-controlled steps. See the [build design](../architecture/BUILD_SYSTEM.md).
