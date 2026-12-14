# Storage architecture and data safety
CN-006/008/011

## Discovery and guard
Inventory from sysfs/udev, lsblk structured output, blkid probing without writes, SMART/NVMe logs; model, serial, WWN, transport, logical/physical sectors, size, partitions, signatures, holders/slaves, mounts, pool and health. Identity composite includes stable path/WWN/serial/GUID plus major:minor and generation for current instance. Handle USB bridges with duplicate/no serial; ambiguity is a block, not a guess. Device states System, Foreign, Uninitialized, Available (explicit eligibility), InUse, Spare, Degraded, Failed, Missing, Unknown. Never assume empty because probe timed out.

Guard resolves canonical block graph, partitions, device-mapper, MD and aliases; protects root/boot/ESP/OSDATA and installer source until verified RAM release, all system ancestors/descendants, mounted and active disks, foreign metadata. Every destructive path (format, wipe, RAID, LVM, cache, spare, encryption, partition, resize, package storage) uses same guard. Installer has separate narrow one-target authorization. Plan shows model/serial/bytes and data-loss impact; confirmation bound to plan digest, actor, expiry, generation; exclusive locks and re-probe just before write. Never permit arbitrary path or shell commands. Test race with device replacement; fail closed. Root shell remains inherently privileged; do not claim protection from deliberately malicious root.

## Storage layering
Disk -> partitions -> MD RAID -> optional LUKS2 at documented layer -> LVM PV/VG/LV -> Btrfs or EXT4 -> mounts -> shares/workloads. Initial Basic/RAID1 first, then JBOD/0/5/6/10 after test gates. Avoid overlapping redundancy layers by default; no native Btrfs RAID5/6 in initial release. Do not assume Btrfs on single MD/LVM logical device can self-heal all corruption using MD parity. Scrub filesystem and MD separately. Store stable pool/volume IDs and topology in metadata and config; reconcile from disks only under approved policy. No automatic writable import of unregistered pools. Quotas, reserved capacity, inode/metadata exhaustion, thin provisioning overcommit (disabled initially), TRIM/discard policy, alignment and HDD/SSD distinction. No automatic repair. Expand only with proven layout-specific procedure; no shrink initially. RAID is not backup.

| Type | Minimum | Usable equal-size raw capacity | Fault tolerance |
|---|---:|---|---|
| Basic | 1 | S | none |
| JBOD | 2 | sum | none |
| RAID0 | 2 | n*S | none |
| RAID1 | 2 | S | up to n-1 with full n-way mirror |
| RAID5 | 3 | (n-1)*S | 1 |
| RAID6 | 4 | (n-2)*S | 2 |
| RAID10 | 4 even | n*S/2 | depends on mirror pairs |

S is smallest disk for conventional equal-member layout; metadata and FS overhead excluded. RAID parity consistency, write-hole policy, bitmap/journal support, degraded boot, rebuild throttling, replacement disk size and health must be tested. No unsupported reshape. Show exact failure tolerance, not just green badge. SMART thresholds vendor-specific; surface raw metrics/trends and errors. Notifications on degradation, thermal issues, scrub and capacity. UPS NUT integration for graceful shutdown.

## CHR candidate
Cloud Hybrid RAID (CHR-1/2) independently plans aligned equal-size tiers across heterogeneous drives, creates redundant MD groups and aggregates via LVM. Only allocate tiers that preserve stated failure tolerance across physical disks, not partitions. Example 4/4/8/8 TB: 4-drive 4TB RAID5 gives 12TB plus 2-drive 4TB RAID1 gives 4TB, total 16TB before overhead. Use pure planner with property tests enumerating all single/two physical-drive failures, expansion/replacement invariants, capacity arithmetic and crash recovery. Do not implement writable CHR until standard RAID tested and layout documented. CHR is not guaranteed DSM SHR compatibility.

## Migration
Foreign DSM/Xpenology inventory read-only. Disable auto assembly/LVM activation/repair; use disposable copies for development. Read-only block layer enforced before assembly, mdadm read-only, restrictive LVM activation/device filter, filesystem-specific no journal/log replay options (e.g. ext4 noload, Btrfs nologreplay where supported). Verify no writes by hashes on fixture disks. Unsupported/encrypted/unclean layouts require explicit recovery path; never force assembly or repair originals. First support copying files to new CloudNAS pool with hashes, ACL/xattr/ownership mapping, report unsupported items. Preserve original disks and backup; writable in-place import deferred until validated on copies and authorized. Synology-specific packages/configs not automatically portable.

## Jobs and lifecycle
Plan/confirm/create -> initialize -> monitor sync -> ready; report actual progress from MD/LVM/FS, errors and partial state. Replace/rebuild, scrub, snapshot, export, delete all have explicit permissions and preconditions. Never remove pool holding running workload or backup target without stop/confirm. Snapshot retention and replication; separate backups with integrity verification and restore tests. Audit before/after identity and operation, never secrets. Fault injection: disk disappearance, IO error, full FS, unclean shutdown, metadata mismatch, duplicate UUID, corrupt RAID, degraded rebuild and concurrent operations.
