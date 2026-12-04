#!/bin/bash
set -euo pipefail
export LC_ALL=C TZ=UTC HOME=/root
: "${SOURCE_DATE_EPOCH:?missing source commit timestamp}" "${SOURCE_SHA:?missing source revision}"
cd /src
export CARGO_TARGET_DIR=/work/target
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
cargo build --workspace --release --locked --offline
mkdir -p /work/tree/live /work/tree/boot/grub /out
python3 -m http.server 8123 --bind 127.0.0.1 --directory /inputs >/work/archive.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
for i in {1..20}; do curl -fsS http://127.0.0.1:8123/debian/dists/trixie/InRelease -o /dev/null && break; sleep 1; done
sources='[signed-by=/usr/share/keyrings/debian-archive-keyring.gpg check-valid-until=no by-hash=no]'
packages=$(xargs </src/system/config/packages | tr ' ' ,)
mmdebstrap --mode=root --variant=minbase --architectures=amd64 --include="$packages" \
    --aptopt='Acquire::Languages "none"' --customize-hook='bash /src/build/scripts/customize.sh "$1"' \
    trixie /work/root "deb $sources http://127.0.0.1:8123/debian trixie main" \
    "deb $sources http://127.0.0.1:8123/debian-security trixie-security main"
root=/work/root
tree=/work/tree
kernels=("$root"/boot/vmlinuz-*)
[[ ${#kernels[@]} == 1 && -s ${kernels[0]} ]]
version=${kernels[0]##*/vmlinuz-}
install -m644 "${kernels[0]}" "$tree/live/vmlinuz"
install -m644 "$root/boot/initrd.img-$version" "$tree/live/initrd.img"
for module in vmw_pvscsi vmxnet3 virtio_blk virtio_net; do
    chroot "$root" modinfo -k "$version" "$module" >/dev/null
done
chroot "$root" dpkg-query -W > /out/package-manifest.txt
while read -r package ver; do
    name=${package%:amd64}
    path="/usr/share/doc/$name/copyright"
    chroot "$root" test -r "$path"
    printf '%s\t%s\t%s\n' "$package" "$ver" "$path"
done < /out/package-manifest.txt > /out/license-manifest.txt
# mmdebstrap removes its temporary mounts before packing the tree.
rm -f "$root"/boot/{vmlinuz-*,initrd.img-*} "$root/etc/resolv.conf" "$root/etc/apt/sources.list"
touch "$root/etc/resolv.conf"
find "$root/var/log" -type f -delete
find "$root/var/cache/apt" "$root/var/lib/apt/lists" -type f -delete
rm -f "$root/var/lib/systemd/random-seed" "$root/var/cache/ldconfig/aux-cache"
find "$root" -exec touch -h --date="@$SOURCE_DATE_EPOCH" {} +
mksquashfs "$root" "$tree/live/filesystem.squashfs" -noappend -comp zstd -processors 2 -no-progress
install -m644 system/config/grub.cfg "$tree/boot/grub/grub.cfg"
(cd "$tree" && sha256sum live/*) > /out/components.sha256
bash build/scripts/pack.sh "$tree" /out
cd /out
sha256sum CloudNAS-*.iso > "CloudNAS-$(cat /src/VERSION)-x86_64.iso.sha256"
sha256sum -c *.iso.sha256
cp /builder-packages build-tools.txt
python3 /src/build/scripts/provenance.py
