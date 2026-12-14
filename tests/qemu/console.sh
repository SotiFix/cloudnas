#!/bin/bash
# Build an ephemeral UI-02 test initramfs from trusted, local Debian amd64 packages.
# No mounts, KVM, guest storage or host devices. See tests/qemu/README.md.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=${UI02_SYSROOT:-/}
root=${root%/}
kernel=${UI02_KERNEL:-$(uname -r)}
binary=target/release/cloudnas-console
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
guest="$work/guest"
mkdir -p "$guest"/{bin,dev,sys,proc,modules}
install -m755 tests/qemu/console-init "$guest/init"
install -m755 "$root/usr/bin/busybox" "$guest/bin/busybox"
ln -s busybox "$guest/bin/sh"
install -m755 "$binary" "$guest/bin/cloudnas-console"
# Copy dependencies of the locally built trusted binary, including its ELF interpreter.
ldd "$binary" | awk '$2=="=>" && $3 ~ /^\//{print $3} $1 ~ /^\//{print $1}' |
    while read -r lib; do install -D -m755 "$lib" "$guest$lib"; done
"$root/usr/sbin/modprobe" -d "$root/usr" -S "$kernel" --show-depends bochs |
    awk '$1=="insmod"{print $2}' |
    while read -r module; do
        name=/modules/$(basename "$module" .xz)
        case "$module" in
            *.xz) xz -dc "$module" > "$guest$name" ;;
            *.ko) cp "$module" "$guest$name" ;;
            *) echo "Unsupported module compression: $module" >&2; exit 1 ;;
        esac
        echo "$name" >> "$guest/modules/load"
    done
(cd "$guest" && find . -print0 | "$root/usr/bin/cpio" -0o --quiet -H newc -R 0:0 | gzip -1) > "$work/initramfs.gz"
if [[ -n "${UI02_RESULTS:-}" ]]; then mkdir -m700 "$UI02_RESULTS"; fi
sha256sum "$binary" "$root/boot/vmlinuz-$kernel" "$work/initramfs.gz" | tee "${UI02_RESULTS:-$work}/SHA256SUMS"
python3 tests/qemu/console.py "$root/boot/vmlinuz-$kernel" "$work/initramfs.gz" "$@"
