# Product requirements and acceptance contract

CloudNAS is an independently implemented NAS OS, not a DSM loader or VMware derivative. SotiFix owns product direction. Baseline: only README banner, CSAL 1.0 and empty gitignore existed before this documentation.

## Binding requirements
| ID | Requirement | Acceptance evidence |
|---|---|---|
| CN-001 | Own management code written in Rust; Linux platform | Workspace, source review, booted image |
| CN-002 | ESXi 8.0 visual/interaction reference for all console stages after firmware | Approved screen baselines and transition tests |
| CN-003 | Exact replacement colors #003B7E (gray), #0093D1 (yellow); own branding; other colors unchanged where applicable | Pixel palette test |
| CN-004 | Offline ISO installer on BIOS and UEFI x86-64 | QEMU SeaBIOS/OVMF tests |
| CN-005 | Install on USB, HDD, SSD, NVMe including source USB itself | USB-controller-backed virtual same-device test, real hardware signoff |
| CN-006 | Entire selected physical system device permanently excluded from user storage | Backend denial across all aliases and partitions; oversized disk test |
| CN-007 | Boot and DCUI without data drives, network or HTTP service | Fault injection, local UI |
| CN-008 | No automatic destructive changes to other disks | Pre/post sector hashes on canary disks |
| CN-009 | Authentic hardware, IP, progress, errors; no fake production data | Compare OS state with UI |
| CN-010 | Safe updates and previous version recovery with A/B banks | Power-cut and failed-health tests |
| CN-011 | DSM-inspired NAS functionality and safe migration | File services tests; read-only import first |
| CN-012 | Only development, testing, build, releases branches | Ref audit |
| CN-013 | Preserve CSAL license and existing banner; independent assets/code | License review and SBOM |
| CN-014 | Complete usable installation without shell commands or package installation by owner | End-to-end acceptance |
| CN-015 | Console keyboard and menu behavior closely follows ESXi | Key-path tests and owner visual review |
| CN-016 | Entire Web UI uses Material 3 Expressive, with independent CloudNAS branding; console stays ESXi-inspired | Owner-approved web screenshots and W-series acceptance tests |
| CN-017 | DSM/Xpenology browser desktop: wallpaper, shortcuts, launcher, top taskbar, multiple movable/resizable application windows, minimize/maximize/restore/close, widgets and personalization | D-series acceptance tests and owner visual review |

## Proposed technical defaults (validate, not promises)
Debian 13 amd64, distro-supported Linux 6.12 series; GRUB 2; systemd; Rust stable pinned in rust-toolchain.toml; Tokio/Axum; SQLite; DRM/KMS + framebuffer + TTY + serial; Leptos/WASM candidate; MD RAID + LVM + Btrfs/EXT4; RAUC candidate; USB mode read-only root and RAM scratch; initial 32 GB nominal boot device target, 64 GB recommended, 4 GiB RAM operating target and 8 GiB RAM installer recommendation. Installer minimum must be computed from measured image and runtime budgets. No mandatory activation planned, consistent with CSAL. Web UI Ukrainian/English proposed. These are not tested system requirements.

## Scope gates
First deliverable is a real bootable development ISO, RAM install to same USB, boot into real DCUI with IP/hardware, basic network/auth/power, and system disk guard. No RAID writes or full web desktop until boot and device isolation validated. First usable NAS adds standard RAID, volume, SMB/NFS, users, snapshots/backup, security and update gates. CHR, apps, VM, iSCSI, migration and advanced features follow based on roadmap. Never market alpha as production ready.

## Non-goals
No VMkernel or DSM binary redistribution, serial spoofing, license bypass, copying proprietary assets, custom kernel from scratch, automatic foreign-disk conversion, unattended internet exposure, or requirement to run inside ESXi. Firmware screens cannot be controlled by CloudNAS. Exact visual matching must be verified against lawful reference screenshots, not asserted in advance.
