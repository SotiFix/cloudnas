# Installed filesystem layout

This layout follows the [Debian filesystem policy and FHS](https://www.debian.org/doc/debian-policy/ch-opersys.html). The active root slot supplies operating system files. A system-disk state partition supplies selected persistent paths using early mounts or bind mounts. Stop services on a missing state mount to prevent a second empty database in the root slot.

| Path | Contents and lifetime |
| --- | --- |
| /boot | Slot-matched kernel, initramfs and boot configuration. Mount the EFI System Partition at /boot/efi on UEFI systems |
| /usr/bin | User-invoked utilities and the local management console |
| /usr/lib/cloudnas | Packaged service executables and internal helpers, writable only during image composition |
| /usr/share/cloudnas | Static web desktop, schemas, defaults and original branding |
| /etc/cloudnas | Persistent operator configuration and policy. Root-owned. Grant read access only to the consuming service. Keep secrets in individually restricted files |
| /var/lib/cloudnas | Persistent job database, migrations, application installation catalog and metadata. Agent alone writes its database directory |
| /var/log | Persistent, bounded journal under /var/log/journal and administrative audit records with restricted read access |
| /var/cache/cloudnas | Evictable, verified package downloads and update staging. Revalidate before activation |
| /run/cloudnas | Per-boot sockets and runtime locks. PID 1 creates service-owned subdirectories and grants peer-specific access |
| /srv/cloudnas/volumes/<volume-id> | Explicitly mounted user volumes and share contents on independent data disks. Refuse exports and writes unless the expected filesystem is mounted |
| /mnt | Temporary operator or recovery mounts, read-only by default for inspection |
| /tmp and /var/tmp | Private per-service scratch space and bounded longer-lived temporary files respectively. No canonical configurations, databases or user shares |

For future applications, immutable built-in payloads belong under /usr. Store verified add-on versions under /var/lib/cloudnas/packages with separate activation metadata. Mount user datasets from /srv only after an explicit grant. Reserve persistent space for logs and the database independently of caches and package staging.
