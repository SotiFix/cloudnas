# Boot and recovery sequence

The sequence below describes an installed system. For Phase 03 live media, firmware loads GRUB from the ISO and initramfs mounts the live root with a volatile overlay. Live boot does not select an installed slot or mount persistent host disks.

1. UEFI selects the CloudNAS EFI entry on the system disk. Legacy BIOS uses the GPT BIOS boot partition on that disk. The VM test matrix exercises both paths separately.
2. GRUB selects the active slot or recovery entry and loads that slot's kernel and initramfs. Keep the last known-good entry reachable through the console.
3. The Linux kernel initializes CPU, memory and essential controllers and starts initramfs userspace.
4. Initramfs resolves the chosen system root by partition identity, checks it is mountable and switches root. An absent or invalid root leads to recovery.
5. The selected root supplies the runtime. Mount persistent state and configuration before normal CloudNAS startup. Missing user pools never block the rescue console.
6. systemd starts local filesystems, udev, logging and service supervision.
7. The future management agent reconciles interrupted jobs after its state is available and opens local IPC.
8. Base networking initializes independently. The network worker can later apply persistent management configuration after the agent is reachable.
9. The API starts serving only when its configured listener, credentials and agent are ready.
10. DCUI presents local diagnostics. Its startup can proceed alongside network initialization and remains available during network or agent failure.

For Phase 03 the boot milestone ends at a real systemd console and captured serial diagnostics. Steps involving future services activate only when those services exist. A later graphical splash may display the [original CloudNAS logo](../.images/Logo.png), preserve its proportions, allow verbose boot and yield immediately to recovery messages.

For future A/B updates, count trial boots before handing off to the trial kernel. Mark a slot healthy only after required local services and state checks succeed. A bounded trial count and previous-slot fallback must work offline. See the [storage contract](STORAGE_LAYOUT.md).
