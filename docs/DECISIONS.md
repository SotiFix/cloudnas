# Architecture decisions and open questions

Owner-fixed requirements are in REQUIREMENTS and are not negotiable without explicit approval. Technical selections below are proposed defaults, not implemented or benchmarked. Each accepted ADR should record date, approver, alternatives, evidence, consequences and rollback.

| ADR | Decision | State |
|---|---|---|
| ADR-001 | Rust management on Linux; independent ESXi/DSM-inspired product | owner direction |
| ADR-002 | Exact #003B7E / #0093D1 replacements, ESXi console interaction | owner direction |
| ADR-003 | Whole system disk reserved; same-source USB mandatory | owner direction |
| ADR-004 | Four existing branches, default releases | observed/owner direction |
| ADR-005 | Debian 13 amd64 and supported distro kernel | proposed |
| ADR-006 | GRUB + initramfs, independent theme, toram candidate | proposed; test |
| ADR-007 | DRM/KMS primary, framebuffer/TTY/serial fallback | proposed; hardware proof |
| ADR-008 | GPT fixed A/B banks, immutable SquashFS, OSDATA, RAUC candidate | proposed; layout and boot atomicity proof |
| ADR-009 | MD RAID + LVM + Btrfs/EXT4; CHR later | proposed |
| ADR-010 | systemd-networkd and transactional rollback | proposed |
| ADR-011 | Tokio/Axum/SQLite, Leptos candidate, typed Unix IPC | proposed |
| ADR-012 | CSAL for own code, third-party license separation | existing LICENSE; compliance review |
| ADR-013 | English DCUI; Ukrainian/English web | console direction; web proposed |
| ADR-014 | Signed bundles, boot trust and optional Secure Boot | proposed; signing policy pending |

Open validation items: exact reference ESXi build/screens and keyboard behavior; licensed font and screenshot baselines; measured RAM/USB capacity and endurance; concrete per-slot kernel/image layout and GRUB state durability; target physical hardware compatibility; secure boot/signing key ownership; backup encryption/recovery key policy; CI quota and release artifact retention; migration support matrix; precise application/API scope. No invented benchmark or guarantee. Default to conservative behavior pending validation. Document any revised decisions and reason before implementation.
