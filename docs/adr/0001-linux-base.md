# ADR 0001 · Linux base

**Accepted for the first x86_64 image.** Use Debian 13 (trixie), amd64, a minimal main-only package selection and Debian's generic kernel. CloudNAS owns image composition, the Rust management plane and recovery behavior. Confirm individual controllers, firmware and hypervisor devices against the VM and hardware matrix before declaring support.

The comparison below is an engineering assessment for a small team maintaining an installable NAS across commodity servers and two hypervisors. Footprint estimates are relative. Measure the compressed ISO and populated root separately on the first build.

| Candidate | Stability, hardware and servers | Rust and image construction | Footprint |
| --- | --- | --- | --- |
| Debian minimal | Stable suite, generic kernel and broad server driver coverage. Some NICs or HBAs require separately licensed firmware | GNU target and glibc, prebuilt packages and a small explicit rootfs selection | Moderate, dominated by kernel modules and selected tools |
| Alpine | Stable branches, generic Linux drivers. Qualify server controllers and management tools against musl | Rust musl target, apk and OpenRC. Native dependencies and the requested systemd units need extra integration | Small base using musl and BusyBox |
| Buildroot | A fixed board configuration can be stable. Broad controller and virtual device coverage requires maintaining kernel configs | Rust cross toolchain and applications built as part of each target image | Small, configurable per target |
| Yocto | Repeatable release and BSP branches. Server and hypervisor coverage depends on layers and kernel configuration | BitBake recipes integrate Rust and native libraries. Toolchains, layers and build hosts require ongoing integration | Tunable target, substantial host build storage |
| Linux From Scratch | Builder owns the entire release and hardware qualification matrix | Bootstrap the toolchain, then integrate Rust, dependencies and image assembly | Tunable, with the highest source integration cost |

| Candidate | RAID, Btrfs, ext4 | Samba, NFS and containers | Security, upgrades, maintenance and redistribution |
| --- | --- | --- | --- |
| Debian | Select mdadm, btrfs-progs and e2fsprogs with matching kernel support | Packaged Samba, NFS tools and container runtimes | Signed APT metadata and security updates feed reviewed image rebuilds. Track suite support, advisories and each package's copyrights and source obligations |
| Alpine | Package tools and qualify the kernel flavor | Packaged services and runtimes, test musl compatibility | Signed apk repositories, branch upgrades and frequent requalification. Audit packages and firmware individually |
| Buildroot | Select tools, kernel filesystems and MD drivers at build time | Enable packages, kernel namespaces and cgroups explicitly | Rebuild and replace complete images for fixes. Team owns rollout and rollback. Use legal-info output and verify omissions |
| Yocto | Compose kernel features and recipes in a pinned layer set | Integrate networking and virtualization recipes with compatible layer branches | Maintain distro policy, security backports and package feeds or images. Review recipe licenses, manifests and source availability |
| Linux From Scratch | Build and maintain kernel features and user tools individually | Integrate service stacks and all container prerequisites from source | Team owns advisories, updates, dependency tracking and license inventory for every shipped component |

Debian best matches the required systemd services, GNU Rust target and mixed server hardware with the least custom packaging. Alpine's size advantage matters less on a dedicated system disk. Buildroot and Yocto become stronger candidates for a fixed appliance SKU. Reopen the decision if the boot matrix fails for required controllers, or measured size exceeds the slot budget. Verify redistributed binaries and firmware per component. The repository's MIT license covers CloudNAS code only to the extent of the project's rights.

Upstream references: [Debian amd64 installation guide](https://www.debian.org/releases/trixie/amd64/), [Alpine design](https://www.alpinelinux.org/about/), [Buildroot manual](https://buildroot.org/downloads/manual/manual.html), [Yocto overview](https://docs.yoctoproject.org/overview-manual/yp-intro.html), [Linux From Scratch](https://www.linuxfromscratch.org/lfs/).
