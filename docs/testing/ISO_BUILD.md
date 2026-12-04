# Build and qualify the live ISO

Use a clean checkout on native x86_64 Linux or Windows 11 with WSL2. On Windows, enable a Linux Docker engine and integration for the WSL distribution, clone into its Linux filesystem, then run the same commands in the WSL shell. Allow 16 GB free Docker storage, 8 GB guest RAM plus host overhead, and network access to the official Debian snapshot, Debian mirror and Docker registry.

    git switch develop
    bash scripts/iso.sh

The script builds the pinned amd64 builder, verifies Debian archive signatures, indexes and individual package digests, then assembles twice in separate network-isolated containers. The historical snapshot permits expired Valid-Until timestamps while retaining signature and hash checks. The two assembly runs use the same authenticated read-only inputs in fresh filesystems. The ISO packs an optical live root with a RAM overlay. The signed Debian package files and copyright files are retained in the archive inputs and system documentation respectively. The temporary input volume expires at the end of the command.

Successful output is in build/iso. Check the image with `sha256sum -c CloudNAS-0.0.1-x86_64.iso.sha256` from that directory. The package and license manifests, build provenance, second digest, firmware reports and serial logs accompany the image. Move previous output aside before rebuilding.

A relevant develop push or pull request runs **CloudNAS ISO Build**. Manual dispatch in the Actions UI becomes available once the workflow exists on the default branch. Open the successful run for the desired commit and download **CloudNAS-0.0.1-x86_64** from Artifacts. With GitHub CLI, run `gh run download RUN_ID -n CloudNAS-0.0.1-x86_64`. Failed runs may carry diagnostic evidence. Only a successful run with the matching SHA qualifies an artifact.

## Local console and hardware tests

Use the default GRUB live entry. The physical or VM console displays read-only hardware diagnostics as nobody. Enter refreshes the display. The console grants no interactive administrative shell. Root is locked, SSH is absent, and access to the hypervisor console can reveal inventory. Boot the ISO as CD/DVD with Secure Boot disabled. The unsigned prototype targets optical boot. Do not install it to a data disk.

The build command runs the [VM scenarios](VM_TEST_PLAN.md) against the final ISO, captures serial output and checks the four fixture digests after poweroff. BIOS uses SeaBIOS. EFI uses private OVMF variables, reordered disks and an isolated virtual network. The tests select KVM when usable and otherwise record TCG.

## VMware ESXi 7.0.3

Create two disposable Linux amd64 VMs, each with 4 vCPU, 8 GB RAM, PVSCSI, one 32 GB system disk and four private 8 GB data disks on a test datastore. Add VMXNET3 on an isolated port group and attach the verified ISO as a connected virtual CD/DVD. Select BIOS for the first VM and EFI with Secure Boot off for the second. Set CD/DVD first in both boot orders.

With each VM off, record the virtual disk backing chain and hash the logical contents of the four data disks using the lab's offline export tool. Boot, capture the GRUB menu and the local console, press Enter and record the updated uptime, kernel, five disks, NIC and live root status. Repeat with the NIC disconnected. Request guest ACPI shutdown, confirm poweroff and repeat the same offline export and hash comparison. Attach the ISO digest, build of ESXi, VM configuration, console log and disk comparisons to the qualification record. Kernel module checks cover PVSCSI and VMXNET3 at build time. Real hypervisor qualification requires lab evidence.

## Recorded qualification

The [first successful ISO run](https://github.com/SotiFix/cloudnas/actions/runs/47435952542) built commit f382929 twice from the 20261201T000000Z snapshots. All 158 package inputs authenticated, the tampered-input check rejected its fixture, and both clean ISO digests agreed. SeaBIOS and OVMF reached the local console and shut down with all four data disk hashes unchanged in both scenarios. The linked run retains the exact checksum, manifests and serial logs. ESXi qualification is pending. For later commits use their own run and artifact evidence.
