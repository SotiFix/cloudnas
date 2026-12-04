#!/bin/bash
set -euo pipefail
r=$1
cp -a /src/system/rootfs/. "$r/"
install -Dm644 /src/docs/.images/Logo.png "$r/usr/share/cloudnas/Logo.png"
install -Dm644 /src/LICENSE "$r/usr/share/doc/cloudnas/copyright"
install -m755 /work/target/release/cloudnas-info "$r/usr/bin/cloudnas-info"
ln -sfn ../usr/lib/os-release "$r/etc/os-release"
: > "$r/etc/machine-id"
: > "$r/etc/fstab"
echo RESUME=none > "$r/etc/initramfs-tools/conf.d/resume"
printf '%s\n' vmw_pvscsi vmxnet3 virtio_blk virtio_net sr_mod iso9660 squashfs overlay >> "$r/etc/initramfs-tools/modules"
# iso9660 filesystem driver module is named isofs.
sed -i 's/^iso9660$/isofs/' "$r/etc/initramfs-tools/modules"
install -m644 /src/system/systemd/cloudnas-console@.service "$r/etc/systemd/system/"
for tty in tty1 ttyS0; do
    chroot "$r" systemctl enable "cloudnas-console@$tty.service"
done
chroot "$r" systemctl mask getty@tty1.service serial-getty@ttyS0.service swap.target
chroot "$r" update-initramfs -u -k all
