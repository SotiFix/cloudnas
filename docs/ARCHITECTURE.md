# CloudNAS architecture

Phase 02 defines an installable x86_64 distribution based on Debian 13 minimal, with systemd and Rust management components. Phase 03 adds a [live ISO builder and inventory console](testing/ISO_BUILD.md) alongside the version metadata library in [cloudnas-core](../crates/cloudnas-core/src/lib.rs). Installed-system services and storage operations are designs for subsequent milestones.

| Design | Decision and operating contract |
| --- | --- |
| Distribution and component boundaries | [Linux base comparison](adr/0001-linux-base.md) and [eight OS layers](architecture/OS_FOUNDATION.md) |
| Runtime and startup | [Runtime decision](adr/0002-system-runtime.md), [boot sequence](architecture/BOOT_PROCESS.md) and [service dependencies](architecture/SERVICE_MODEL.md) |
| Administration | [Privilege decision](adr/0003-privilege-separation.md) and [initial threat model](architecture/SECURITY_MODEL.md) |
| Persistence and recovery | [Storage decision](adr/0004-storage-layout.md), [system and data disks](architecture/STORAGE_LAYOUT.md) and [filesystem paths](architecture/FILESYSTEM_LAYOUT.md) |
| Image delivery | [Build decision](adr/0005-build-strategy.md), [image inputs and outputs](architecture/BUILD_SYSTEM.md) and [VM acceptance plan](testing/VM_TEST_PLAN.md) |

The next deliverable is a bootable VM image with evidence of its provenance. Storage mutations, network administration, signed application packages, user interfaces and system updates have separate [milestones](ROADMAP.md).
