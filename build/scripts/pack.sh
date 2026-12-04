#!/bin/bash
set -euo pipefail
tree=$1 out=$2
export TZ=UTC
dateiso=$(date -u -d "@$SOURCE_DATE_EPOCH" +%Y%m%d%H%M%S00)
fake=$(date -u -d "@$SOURCE_DATE_EPOCH" '+%F %T')
echo 'search --no-floppy --label CLOUDNAS --set=root
set prefix=($root)/boot/grub
configfile /boot/grub/grub.cfg' >/work/early.cfg
mods=(iso9660 part_gpt part_msdos search search_label normal configfile linux serial terminal echo test boot)
for platform in i386-pc x86_64-efi; do
    grub-mkimage -O "$platform" -o "/work/$platform.img" -p /boot/grub -c /work/early.cfg "${mods[@]}" \
        $(if [[ $platform == i386-pc ]]; then echo 'biosdisk'; else echo 'fat'; fi)
done
cat /usr/lib/grub/i386-pc/cdboot.img /work/i386-pc.img > "$tree/boot/grub/bios.img"
truncate -s 4M "$tree/boot/efi.img"
faketime "$fake" mformat -i "$tree/boot/efi.img" -N 0x434e4153 ::
faketime "$fake" mmd -i "$tree/boot/efi.img" ::EFI ::EFI/BOOT
faketime "$fake" mcopy -i "$tree/boot/efi.img" /work/x86_64-efi.img ::EFI/BOOT/BOOTX64.EFI
find "$tree" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
xorriso -as mkisofs -o "$out/CloudNAS-$(cat /src/VERSION)-x86_64.iso" -V CLOUDNAS \
    --modification-date="$dateiso" --set_all_file_dates "$dateiso" \
    --grub2-mbr /usr/lib/grub/i386-pc/boot_hybrid.img \
    -partition_offset 16 -b boot/grub/bios.img -c boot/grub/boot.cat -no-emul-boot \
    -boot-load-size 4 -boot-info-table --grub2-boot-info -eltorito-alt-boot \
    -e boot/efi.img -no-emul-boot -isohybrid-gpt-basdat "$tree"
