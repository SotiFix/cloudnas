# Test strategy and acceptance gates

Evidence statuses: NOT RUN, PASS, FAIL, BLOCKED. Record source SHA, image digest, date, environment, command, exit code, relevant logs, expected/actual. Never infer pass from code review. All destructive tests use disposable QEMU disks; real hardware only with owner-authorized spare devices and backups.

## Test matrix
| ID | Scenario | Pass criteria |
|---|---|---|
| T-001 | Rust fmt/clippy/unit | clean locked workspace |
| T-002 | BIOS SeaBIOS installer | reaches actual welcome, keyboard works |
| T-003 | UEFI OVMF installer | boots without external deps |
| T-004 | same USB BIOS | boot USB mass-storage ISO, install onto same device, reboot installed system |
| T-005 | same USB UEFI | same device with ESP/removable fallback |
| T-006 | separate USB/SATA/NVMe | selected device only changed |
| T-007 | low RAM | refuses same USB before write; no canary modifications |
| T-008 | low capacity / 4Kn / 512e | proper capacity/geometry validation |
| T-009 | corrupt image/signature | rejects before destructive step |
| T-010 | media unplug/replug | invalidates stale confirmation; no wrong disk write |
| T-011 | interrupted install | reports incomplete; canaries unchanged |
| T-012 | no network / no data disks | DCUI boots; no false URL |
| T-013 | real metrics | CPU/RAM/IP/build match OS |
| T-014 | console visuals | all screen baselines approved; exact palette |
| T-015 | key navigation | F2/F12/auth, arrows, Esc, installer and VT keys |
| T-016 | API unavailable | DCUI local functionality stays available |
| T-017 | bad password / auth timeout | denial, no secret leakage |
| T-018 | DHCP/static IPv4/IPv6 | correct applied config |
| T-019 | bad VLAN / disconnect | independent rollback restores reachability |
| T-020 | rollback watchdog crash/reboot | recovers pending transaction |
| T-021 | system device aliases/partition | all storage mutation routes denied |
| T-022 | oversized system disk | zero capacity offered for data |
| T-023 | duplicate IDs / reorder | no wrong disk action; ambiguity denied |
| T-024 | no data mount | app writes blocked, no root fallback |
| T-025 | standard RAID creation | correct capacity and topology |
| T-026 | disk failure/rebuild | degraded status and expected data integrity |
| T-027 | power-cut storage | consistent recoverable metadata; document risks |
| T-028 | FS full/metadata full | safe error, no uncontrolled writes |
| T-029 | foreign DSM import | read-only on fixture; source hashes unchanged |
| T-030 | file permissions | SMB/NFS/ACL and unauthorized paths denied |
| T-031 | snapshot/backup restore | hash and metadata verification |
| T-032 | signed update | inactive slot only; health confirms |
| T-033 | bad update/downgrade | rejects without changing active slot |
| T-034 | power cut at update stages | valid slot remains bootable or documented recovery |
| T-035 | failed health check | previous bank and config restored |
| T-036 | boot device replacement | config recovery, data not reformatted |
| T-037 | reset config | preserves data; warns about keys/ACL |
| T-038 | privilege/API abuse | no arbitrary exec, unauthorized mutation denied |
| T-039 | shutdown active workload | stop/sync/unmount or explicit failure |
| T-040 | USB write budget | measure writes over idle/load; limit logs |
| T-041 | physical hardware | owner signoff for target firmware/media/NIC/display |
| T-042 | release provenance | hashes, SBOM, licenses, signed artifact, exact tested source |

## Web UI gate (CN-016, CN-017)
The W-001..W-018 matrix in [WEB-UX-FLOWS.md](WEB-UX-FLOWS.md) supplements T-series tests; applies before stable publication of each supported web feature. Material 3 Expressive visual baselines, accessibility, local/offline resources, keyboard, responsive behavior, actual backend safety, stale/error/reconnect states and owner review required. No fixture-only evidence for mutations. All W-series initially NOT RUN.

## Harness
QEMU with disposable qcow2/raw disks, explicit device topology and serials, virtio/USB/SATA/NVMe variants. No host device passthrough. Use snapshots for failure injection, QMP for keyboard/screenshots/power cut, serial logs or test-only machine-readable events, guest agent only in test image if necessary. Test-only controls unavailable in production image. Hash full canary images (including partition boundaries and contents) before/after, not just first sector. For same USB, verify initial ISO stored on writable USB disk, not attached CD. Reboot with exact target and no external installer. Check DCUI and read actual kernel/mount state. Test fail closed with malicious paths, malformed metadata, timeout and stale generations. Set bounded timeouts and capture evidence on failure.

## Gate mapping
Foundation ISO requires T-001..T-024 as applicable to implemented features (no claiming unavailable security/updates complete). Before enabling writable storage require T-021..T-031 relevant to supported modes. Before update release require T-032..T-037. Stable requires all relevant matrix plus T-038..T-042, no unresolved critical/high data-loss or security blockers. Mark deferred functionality explicitly, not passed. CHR requires exhaustive physical failure combinations on planner plus crash/rebuild tests. Test restore, not just backup creation. Visual comparisons against independently recreated owner-approved screenshots; never assert pixel-perfect from SVG mockup.

D-001..D-016 in [WEB-DESKTOP.md](WEB-DESKTOP.md) gate WEB-DESKTOP-01 and supported web releases. All initially NOT RUN. Test focus, multi-window state, independent backend jobs and compact adaptation; real mutations require backend tests.

## BOOT-01 and BOOT-02 local and CI checks

Run `python3 -m unittest discover -s build -v` for the offline package checks.
The development workflow also validates boot script syntax. Run the
[hybrid ISO tests](../build/README.md#boot-and-verify) locally against the
same SHA-256 on SeaBIOS and OVMF for T-002 and T-003. Keep the logs for each
firmware and transport. The UI-02 direct-kernel test checks renderer fallback
independently. It cannot verify the loader, optical catalog or USB boot path.

For BOOT-02, capture the splash, F11 log and welcome on all four graphical
paths. Require the original welcome after closing the log. The serial case
compares displayed logical processors and memory in MiB to the guest's procfs
and the build ID to the host manifest for that ISO. Check all seven increments
and the final log entry. Run `python3 tests/qemu/boot_fault.py` with the same package cache
to verify a mismatch and a FIFO build record both block Enter and keep the
log and shutdown accessible. Keep the two test digests separate from the normal
image. This is partial evidence for T-013 and T-014. Verifying a live management IP and obtaining
approval for all visual baselines remain open.
