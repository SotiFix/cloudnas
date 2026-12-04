FROM debian@sha256:ab3b3c8c5159eebfca4376430132d53c4d425f869c765ecbe47177a030da575d
COPY system/config/snapshot /snapshot
# HTTP transport is authenticated by APT's pinned Debian archive keyring.
RUN set -eu; stamp=$(cat /snapshot); rm -f /etc/apt/sources.list.d/debian.sources; \
    for pair in 'debian trixie' 'debian-security trixie-security'; do set -- $pair; \
    echo "deb [check-valid-until=no signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] http://snapshot.debian.org/archive/$1/$stamp $2 main"; done >/etc/apt/sources.list; \
    apt-get -o Acquire::Retries=4 update; \
    DEBIAN_FRONTEND=noninteractive apt-get -y --no-install-recommends install \
    ca-certificates curl python3 gpgv mmdebstrap xorriso squashfs-tools grub-common grub-pc-bin grub-efi-amd64-bin mtools dosfstools faketime \
    qemu-system-x86 seabios ovmf e2fsprogs fdisk rustc cargo rustfmt rust-clippy gcc libc6-dev xz-utils zstd; \
    rustc --version | grep '^rustc 1.85.1 '; dpkg-query -W >/builder-packages
