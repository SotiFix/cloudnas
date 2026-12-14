# Dependency-ordered roadmap

Every task needs code, tests, docs and evidence. All tasks initially NOT STARTED. Do not generate placeholder crates or claim completion of future phases. IDs stable for agents.

| Task | Deliverable | Depends | Acceptance |
|---|---|---|---|
| FND-01 | Minimal Rust workspace, protocol/core types, toolchain, gitignore, CI | handbook | T-001; actual compile |
| FND-02 | Hardware inventory + typed command adapter + error model | FND-01 | real Linux inventory and fixtures |
| UI-01 | Console engine scene/layout, theme, input, test renderer | FND-01 | palette and navigation tests |
| UI-02 | TTY/DRM/framebuffer backends, VT/serial fallback | UI-01 | real VM rendering |
| BOOT-01 | Reproducible Debian rootfs, branded GRUB BIOS/UEFI ISO | FND-01 | T-002/003 |
| BOOT-02 | Initramfs and splash real stages, logs | BOOT-01, UI-02 | T-013/014 |
| SAFE-01 | Disk graph and guard, pure layout planning | FND-02 | T-021..023 |
| INST-01 | RAM loader, source release, integrity and budget | BOOT-02, SAFE-01 | T-007/009/010 |
| INST-02 | Installer screens and safe transaction on disposable target | INST-01, UI-02 | T-006/008/011 |
| INST-03 | Same-source USB BIOS/UEFI installation | INST-02 | T-004/005 |
| SYS-01 | OSDATA, immutable root, bank-aware boot | INST-02 | boot without data disks |
| DCUI-01 | Welcome real inventory, menu, auth, power/logs | SYS-01, UI-02 | T-012..017/039 |
| NET-01 | Network configuration and independent rollback | DCUI-01 | T-018..020 |
| ISO-01 | 0.1.0-alpha end-to-end ISO; owner visual review | INST-03, NET-01, SAFE-01 | foundation acceptance |
| CORE-01 | Config/jobs/events/RBAC and API agent | FND-02, SAFE-01 | T-038 |
| STOR-01 | Basic/RAID1, LVM, EXT4/Btrfs with guard | CORE-01 | T-024..028 |
| STOR-02 | Remaining standard RAID, monitoring, replacement | STOR-01 | degradation/rebuild matrix |
| WEB-DS-01 | Material 3 Expressive tokens, component gallery, light/dark, desktop component foundations, accessibility primitives | FND-01 | W-001..006, W-015/016, owner baseline review |
| WEB-DESKTOP-01 | Desktop shell, registry, taskbar, launcher, shortcuts, window manager, widgets, personalization and compact mode | WEB-DS-01 | D-001..D-016; owner review |
| WEB-01 | HTTPS setup, desktop integration, Control Panel and Storage Manager windows | CORE-01, STOR-01, WEB-DESKTOP-01 | authorized end-to-end; W-007..010/012/014/018 |
| WEB-UX-01 | Complete feature states, monitoring/jobs/alerts, locale and performance/accessibility validation | WEB-01 | remaining applicable W-series tests |
| FILE-01 | Users/shares SMB/NFS, File Manager | WEB-01 | T-030 |
| PROTECT-01 | Snapshots, backup, restore, UPS | FILE-01 | T-031 |
| UPD-01 | Signed A/B update, config migration, recovery | SYS-01, CORE-01 | T-032..037 |
| APP-01 | Package platform, SDK, Docker, optional KVM | WEB-01, UPD-01 | data pool and privilege gates |
| MIG-01 | DSM read-only discovery/copy | STOR-02 | T-029 |
| CHR-01 | Pure CHR planner then controlled implementation | STOR-02 | failure combinations |
| REL-01 | Full hardening, docs, hardware validation and release | all in-scope | T-038..042 |

Version targets: 0.0.x foundation milestones; 0.1.0-alpha boot-to-DCUI; 0.2 core; 0.3 storage; 0.4 web; 0.5 file services; 0.6 protection; 0.7 update/recovery; 0.8 apps; 0.9 migration/CHR; 1.0 only after stable gate. These are scope labels, not deadlines. Basic A/B layout designed early, production updater later; do not expose unverified updater. Prioritize vertical working slice over dozens of disconnected modules. No automatic release publication.
