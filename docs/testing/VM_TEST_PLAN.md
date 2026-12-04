# VM qualification plan

The [ISO qualification guide](ISO_BUILD.md) describes the Phase 03 implementation and evidence. The existing Rust CI exercises the metadata crate. Boot, disk and service tests require future artifacts and must report their own results.

Use an isolated x86_64 VM with 4 vCPU, 8 GB RAM, one 32 GB system disk, four additional disposable virtual disks with distinct serials and one virtual NIC on a private network. Use e.g. four 8 GB data disks. Disable raw devices, physical passthrough, shared host folders and production storage access. Generate fixtures, save their IDs and hash their offline contents before each run. Discard VM copies after collecting evidence.

| Platform | Firmware scenarios | Devices and evidence |
| --- | --- | --- |
| QEMU/KVM | OVMF UEFI and SeaBIOS Legacy BIOS, separate clean VMs | Virtio storage and NIC, serial log and boot timestamps. Repeat on software emulation if CI lacks KVM |
| VMware ESXi 7.0.3 | EFI and BIOS in separate VM configurations | Virtual SCSI controller (PVSCSI) and VMXNET3. Record ESXi build, controller visibility and console output |
| Physical x86_64 server | Later read-only qualification under each supported firmware mode | Verify NIC/HBA enumeration and console on approved hardware. Use only disposable VMs for destructive tests |

| Gate | Scenario and observable pass condition |
| --- | --- |
| Phase 03 provenance | Two clean builders yield identical ISO SHA-256. An altered package or manifest is rejected before assembly |
| Phase 03 boot | Boot the exact recorded ISO in each firmware mode. Capture kernel version, expected live root, systemd console, NIC and five devices within a recorded timeout (initial budget 180 seconds). Cold boot with link down still reaches console |
| Phase 03 media safety | Boot with reordered disks and pre-existing signatures. Shut down and compare four offline data disk hashes with fixtures. All match. No auto-install prompt may time out into a write |
| Future install and recovery | Select only the system disk, install twice, verify boot from that disk. Resolve changed device order by ID. Reject ambiguous IDs. Compare all four data disks byte for byte before and after reinstall |
| Future storage | Exercise healthy, missing and replaced members in an explicitly approved disposable array. Verify known file hashes, degraded reporting and refusal of stale destructive confirmations |
| Future IPC and services | Deny an unauthorized UID, insufficient role, oversized frame and expired confirmation. Verify audit outcome and zero disk changes. Kill a worker mid-job and require reconciliation without a second destructive action |
| Future update and network | Cut power during staging and trial activation. Require a bootable old slot with compatible state. Lose the management link during a network change and verify local console access and timed rollback |

Record source SHA, ISO digest, firmware and hypervisor versions, accelerator, disk identity map, elapsed time, per-scenario status, logs and hash comparisons. A skipped ESXi run stays pending until lab evidence is attached. A physical hardware support claim requires its own inventory report.
