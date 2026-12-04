# Image build design

See the [implemented build entry point](../testing/ISO_BUILD.md). RootFS, kernel and boot staging live inside each disposable container, with final outputs exported to build/iso. Recovery inputs are reserved for a later milestone. Keep generated trees outside version control. The existing scripts/ directory covers developer utilities.

| Planned path | Role |
| --- | --- |
| build/scripts/ | Tracked entry points for verified fetch, root assembly, image packing and checks |
| build/rootfs/ | Generated minimal Debian root and normalized filesystem image |
| build/kernel/ | Verified kernel and matched initramfs per build |
| build/boot/ | Generated EFI and BIOS boot records, GRUB menus and boot catalogs |
| build/iso/ | Final hybrid ISO, SHA-256 manifest, package inventory, license notices and build provenance |
| system/config/ | Reviewed defaults, package manifest, pinned sources and toolchain definitions |
| system/systemd/ | Unit definitions as their implementations become available |
| system/rootfs/ | Tracked distribution overlay, including OS identity and branding |
| system/recovery/ | Reviewed rescue configuration and recovery image inputs |
| docs/architecture/, docs/adr/, docs/testing/ | Design contracts, decision history and acceptance evidence requirements |

1. Resolve an approved CloudNAS commit on a clean Linux amd64 runner. Record an immutable builder image digest, build tool versions, Rust toolchain version and Cargo.lock hash. Development CI may follow stable Rust. Image construction requires an exact version.
2. Pin timestamps for Debian trixie and its security archive, package versions, architecture and signing keyring fingerprint. Verify signed InRelease or Release metadata and the hash chain through package indexes to each .deb. Check every downloaded input against the reviewed manifest and abort on a missing signature, digest mismatch or unexpected origin. Track freshness separately and refresh pins through review. Archive the authenticated inputs for offline assembly.
3. Bootstrap a minimal root (proposed tool: mmdebstrap), add locked CloudNAS binaries and the reviewed overlay. Generate the matching initramfs. Remove build-host credentials, host-specific identifiers and package caches. Generate machine identity on first boot.
4. Pack the read-only live root as SquashFS. Assemble the ISO with xorriso, GRUB BIOS and EFI boot entries, kernel, initramfs and live root. Initramfs locates the live medium and uses a volatile writable overlay. Installed systems use the GPT slot layout. First boot media exposes an explicit console without automatic disk writes.
5. Normalize file ordering, ownership, permissions, timestamps, compression parameters, filesystem IDs and boot image metadata. Set SOURCE_DATE_EPOCH from the source commit. Keep reproducible image IDs distinct from per-install host and disk IDs. Produce SHA-256, package/license inventory and provenance. Compare images from two isolated clean builds and diagnose any differences.
6. Future GitHub Actions jobs use immutable action revisions, read-only repository permissions, isolated build workers and artifact uploads. Run QEMU smoke tests and retain hashes, logs and test reports. Use software emulation where KVM is unavailable and record which accelerator ran. Untrusted PR builds receive no signing credentials or privileged access to persistent runners. Publish/sign only in a separate authorized workflow.

Upstream mechanisms: [Debian snapshot archive](https://snapshot.debian.org/) and [APT archive authentication](https://manpages.debian.org/trixie/apt/apt-secure.8.en.html).
