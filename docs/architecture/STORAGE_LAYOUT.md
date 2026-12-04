# System disk and independent data disks

Proposed GPT layout for the 32 GB VM system disk. Sizes are initial budgets and include room for alignment within a decimal 32 GB device. Record actual geometry and populated sizes during Phase 03. Use stable partition identifiers and verify their parent system disk before every write.

| Partition | Budget | Purpose |
| --- | --- | --- |
| BIOS boot | 2 MiB, unformatted | GRUB embedding for Legacy BIOS on GPT |
| EFI System Partition | 512 MiB, FAT32 | UEFI loader and fallback entry |
| System A and System B | 8 GiB each, ext4 | Independent roots with matching kernels and initramfs. Begin with one active slot |
| Recovery | 2 GiB, read-only at runtime | Independent rescue kernel, initramfs and repair environment |
| State | Remaining capacity, ext4 | Config, database and logs mounted at the [persistent paths](FILESYSTEM_LAYOUT.md). Reserve free space before migrations |

Maintain slot selection and attempt counters on the system disk where both firmware modes can read them. Update the inactive root, verify its signed manifest and content digest, then request a limited trial boot. Persist boot state with interruption-safe writes and test interruption before and after activation. Keep state schemas readable by the previous root through the trial or supply a tested transactional restore. External recovery media is required if the whole system disk fails.

## Pool and volume lifecycle

Inventory disks read-only using serial/WWN or a durable virtual serial plus size and observed partition signatures. Refuse changes when IDs are missing, duplicate or changed since confirmation. Reinstall requires positive selection and confirmation of the system target. Exclude pool members and unselected or unknown devices from every write, including bootloader installation. A disk containing data requires a separate explicitly approved repurposing workflow.

The initial proposed data stack is Linux MD RAID1 or RAID10 with ext4 or single-device Btrfs on the MD device. Record member IDs, array UUID, filesystem UUID and volume ID separately. Redundancy and snapshots require independent backups. A later design can add other pool types after qualification. Start existing arrays in read-only inspection mode during recovery. Show detected membership, degraded state and target mounts before explicit import or repair.

Bind every destructive approval to the actor, exact targets, intended operation, current inventory generation and expiry. Recheck immediately before committing, lock the affected devices and audit the outcome. Reject system/data overlap and never infer ownership from device order, filesystem label or which disk is first in firmware. Reinstall acceptance requires byte-identical offline images of every unselected data disk.
