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
Provide build commands only after scripts exist, with exact host dependencies and disk/RAM budget. Document clean build, incremental build, VM boot, offline USB install, verification checksums, troubleshooting and recovery. No need for Rust/toolchains on installed NAS. Physical-hardware release signoff (BIOS, UEFI, USB, SATA/NVMe, NIC, IPMI/console) separate from CI. CI alone is insufficient for stable.
