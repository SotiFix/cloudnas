# Boot and installer specification
CN-002/003/004/005/006/007/008/009/014/015

## Boot paths
Hybrid ISO for BIOS and UEFI, installable to physical media and attachable in VM. GRUB branded theme with installer, local boot (if safely discoverable), recovery and editable boot options. Use distribution GRUB binaries and independent theme. Shift+O/Shift+R interactions should approximate reference where bootloader supports them; document actual limitations, test keyboard input. Firmware POST not controllable. Avoid stock Debian banners in healthy path, retain verbose serial/emergency path. No artificial progress: loader shows verified stages; indeterminate indicator if total unknown.

Installed boot: choose valid bank -> verify signature and integrity -> load paired kernel/initramfs -> identify boot device -> mount root read-only and state -> start services -> display DCUI. Failed slot tries alternate within bounded attempts. No data drive is required to boot. Headless support.

## RAM installer (same USB mandatory)
Use Debian live-boot toram as candidate, or custom initramfs/copy. Merely setting toram is not proof of detachment. Discover boot source before pivot via mountinfo, backing device graph, loop backing paths; record physical disk identity, size and transport. Include all required packages, firmware, tools, image payload and signatures locally. Validate trust anchor and signed manifest before exposing destructive actions. Compute RAM budget: compressed payload + live root/overlay + tool peak + safety reserve; enforce actual MemAvailable and tmpfs limits. Copy and hash payload, pivot to self-contained RAM environment, unmount original media and detach loops, disable any related swap, close files. Recursively inspect holders/slaves, mounts across namespaces, loop backing files, open descriptors and process root/cwd/exe references; restrict installer environment to controlled namespace/processes. No lazy-unmount workaround. If unresolved or unsupported, block same-source install; permit other safe targets. Before write, verify physical target still same, present, no holders/mounts and guard authorization. On hotplug refresh, invalidate selection and confirmation. Never unplug USB during copy/write. After success leave same USB plugged in and reboot from installed loader. Failure/power cut can destroy the only installer; explain reflash from another computer.

## Screen and state contract
| State | Required content / transition |
|---|---|
| BootMenu | Select installer or recovery; timeout selects non-destructive boot |
| LoadInstaller | Loading actual kernel/initrd/image; error to recovery |
| CopyToRAM | Bytes copied/total, verify, detach; failure reason |
| HardwareCheck | CPU arch, RAM, controller, media, firmware mode |
| Welcome | Enter continue, Esc exit |
| EULA | Actual CSAL and notices, scroll, F11 accept, Esc cancel |
| ScanDevices | Live discovery, bounded timeout |
| SelectDisk | Local/USB groups, model, serial, capacity, transport, boot-source mark; F1 details, F5 rescan |
| ExistingInstall | Upgrade/reinstall/clean only if validated layout; default safe choice; foreign data warning |
| Keyboard | Choose supported layouts; test input |
| Password | Set root/local administrator password, confirm, masked, policy validation |
| Confirm | Model, serial, full device, bytes erased, same-source warning; F11 explicit install |
| Partition | GPT and fixed system layout; selected disk only |
| Deploy | Write image, bank metadata, state, kernel and loader; true progress |
| Verify | Re-read hashes, partition UUIDs, bootloader files, config and flush |
| Complete | Reboot action; remove external media only if different target |
| Failed | Error code, completed phase, recovery instructions; no success screen |

Esc/F9 back before destructive commit; during write, no unsafe cancel; if interrupted, record failure and recover/reinstall, not claim atomic disk erasure. Installer must never use other disks for EFI, swap, LVM, temporary payload or logs. No automatic RAID assembly/resync, LVM activation, journal replay on unknown media. Do not auto-pick sole visible disk; user confirmation required.

## Install transaction
Pure planning first: sector geometry (512/4Kn), GPT alignment, available capacity, layout version, selected identity and old signatures. Reject mounted/active/system/foreign pool members unless explicit separately authorized reinstall policy; first release rejects data-bearing array members. Exclusive install session, confirmation bound to immutable plan hash + current inventory generation. Write through narrowly scoped agent, verify actual device after every reopen. Install BIOS GRUB to target only; UEFI ESP and removable fallback EFI/BOOT/BOOTX64.EFI on target, NVRAM optional; don't modify other ESPs. Root image and matching kernel/initrd in per-bank layout. Persist password hash and settings atomically, avoid plaintext in args/env/logs. Sync filesystem/device; re-read verification. If failed, mark incomplete; no unattended reboot. Existing installation upgrade uses update mechanism, not generic repartitioning.

## Acceptance
Same USB test must use a virtual USB mass-storage disk containing ISO bytes as source AND destination, not CD-ROM plus separate disk. Boot installed USB without ISO and assert DCUI, network and system-device lock. Hash complete canary data disks before/after success/failure. Test offline, low RAM, low capacity, boot modes, unplug/replug, bad signature, write error, reboot, missing GPU. Real hardware USB tests needed before stable.

## BOOT-01 and BOOT-02 implementation boundary

The [development image](../build/README.md) has an independent CloudNAS GRUB
theme with a five-second safe default, serial diagnostics and GRUB's native
`e` editor. Only the boot drive is used to locate GRUB files. Shift+O,
Shift+R, local boot discovery and recovery banks remain pending.
On the normal path GRUB loads the Debian kernel and cpio root from the same
medium. The live session runs entirely from RAM. PID 1 mounts devtmpfs,
procfs and sysfs and loads the staged Bochs graphics modules. A dedicated
UID 1000 launches the Rust console with no new privileges. The default path
uses UI-02 automatic output selection. The diagnostic entry uses ttyS0 at
115200 baud. Exiting the preview powers off this temporary system.

PID 1 records mount, firmware, display and permission events in RAM. The
console accepts only the six expected events in order, with monotonic uptime
where available. The live entry point displays hardware inventory and advances
the counter after each of seven verified files. F11 opens the boot log from
the welcome or failure screen. A bad record, build ID or file check blocks
the welcome. This check runs after the kernel and live programs have started.
It cannot authenticate the boot chain. See [startup and diagnostics](../build/README.md#startup-and-diagnostics).

T-002 and T-003 cover reaching the welcome and using the keyboard. This image
does not perform the future installer transaction. It has no signed payload,
media identity or detachment proof. Booting ISO bytes via USB alone does not
satisfy T-004 or T-005. Do not enable installation from this code path.
