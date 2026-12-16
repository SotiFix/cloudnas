# Build, CI and release engineering

## Pipeline design
Pinned Debian package snapshot/manifest + pinned toolchain/Cargo.lock + source commit -> isolated rootfs build -> install own Rust binaries, units, firmware and legal notices -> immutable bank image -> signed manifest -> BIOS/UEFI bootable hybrid installer ISO -> QEMU acceptance -> candidate artifact -> owner-approved GitHub release. Build offline-installable payload with all dependencies. Network allowed at build for verified sources, not runtime installer. No proprietary firmware/assets unless redistribution permitted. Build images only as regular files in dedicated output directory; privileged loop operations inside isolated VM; explicit cleanup. Separate unprivileged compile and privileged image stages.

Proposed outputs: dist/CloudNAS-<version>-amd64.iso, update.bundle, SHA256SUMS, signature, SBOM (SPDX or CycloneDX), manifest.json, release notes, test summary. Manifest includes source SHA, toolchain, kernel, package versions/checksums, layout version, build env, supported arch and hashes. Version SemVer; alpha/beta prerelease until gates. Reproducibility target: deterministic timestamps (SOURCE_DATE_EPOCH), sorted inputs and pinned packages; if not byte-identical document differences. ISO and update artifacts not committed to Git. GitHub Actions temporary artifacts retention controlled, avoid duplicate massive uploads; use Releases for final assets (check provider size limits). Release signing keys restricted to protected environment, never in repo or PR workflow. Key rotation/revocation documented before stable.

## Branch gates
development: fmt/clippy/unit/targeted integration.
testing: same source candidate, full QEMU/fault/security/visual matrix.
build: produce image from verified source SHA and manifests; rerun installed-image smoke/acceptance on exact final digest.
releases: owner-approved promotion; source SHA and artifact digest pinned, no untested rebuild substitution. If source changes, repeat gates. Do not assume GitHub branch rules exist. No automatic branch creation or automatic stable promotion. Draft releases only when authorized.

## Planned workflows
ci.yml (push/PR), integration.yml, security.yml, build-rootfs.yml, build-iso.yml, test-qemu.yml, test-storage.yml, test-update.yml, test-visual.yml, release.yml. Workflow files not yet implemented. Use least privilege permissions contents:read normally, explicit release writes only in protected job; pin third-party actions to immutable SHAs; concurrency controls; no pull_request_target execution of untrusted code. Separate untrusted PR jobs from signing/secrets. Capture serial logs, screenshots, test reports, canary hashes; bounded retention and quota. QEMU TCG fallback if KVM unavailable; report which ran. Fail on timeout or missing evidence; never mark success merely because QEMU exited. Check actual test marker and expected final state. Validate artifact integrity after transfer. Secret scanning, dependency audit, license inventory, SBOM and critical vulnerability policy before stable.

## Manual reproduction
[Build and verify BOOT-02](../build/README.md) locally. The development workflow
checks the package verifier and boot script syntax. Full ISO generation and
firmware tests run separately. The signed installer, installed-system recovery
and physical hardware validation remain future gates.

## Foundation workflows (FND-01)
.github/workflows/testing.yml runs on pushes to development/testing and PRs targeting either; format, clippy, locked tests, release compilation and CLI smoke. .github/workflows/build.yml runs on build pushes, checks successful testing push for exact SHA via read-only Actions API (bounded wait), repeats checks, packages the foundation CLI with LICENSE and BUILD-INFO.txt on the runner, and verifies SHA256SUMS. Only provenance and checksums go into the job summary. Intermediate packages expire with the runner and are never uploaded to Actions storage. This policy applies only to foundation checks. Release provenance and distribution requirements still apply. No ISO/release. Initial bootstrap may fast-forward testing/build to same candidate to install workflows; build job remains gated. Subsequent promotions are explicit, after successful testing; no auto-push or PAT. If default-branch-only manual dispatch is unavailable, use authorized pushes to relevant branch. Do not modify releases. No GitHub Actions results claimed before observation.
