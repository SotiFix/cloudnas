# Web desktop and NAS services

DSM/Xpenology is the functional and desktop interaction reference. The binding Web UI visual direction is Material 3 Expressive (CN-016). All screens use [CloudNAS Design System](WEB-DESIGN-SYSTEM.md), [component contracts](WEB-COMPONENTS.md) and [UX flows](WEB-UX-FLOWS.md). Own brand, assets and code. Floating-window desktop is mandatory (CN-017). [WEB-DESKTOP](WEB-DESKTOP.md) specifies shell and window manager; routes are app deep links, not replacements for desktop. Proposed frontend Leptos/Rust WASM, with HTML/CSS and minimal JS interop; validate size/performance and accessibility before pinning. Axum/Tokio backend candidate. English and Ukrainian locales with stable translation keys, keyboard navigation, responsive desktop, contrast, loading/error/empty states, no fake metrics. Browser does not require root; all operations through authenticated API.

## First-use flow
DCUI displays actual management address -> HTTPS setup -> authenticate with installed administrator -> verify hostname/timezone/time/cert -> show storage status -> explicitly create or import pool -> create users/groups/shares -> enable selected services (or skip) -> desktop. No default shares, auto formatting or internet requirement. No data disks: still manage network, updates, users, diagnostics, but apps/storage creation unavailable with clear guidance.

## Applications and dependencies
| Module | Features | Gate |
|---|---|---|
| Control Panel | Network, users, time, certificates, power, update | core/auth |
| Storage Manager | Inventory, RAID/pools/volumes, health, jobs | disk guard |
| File Manager | Browse/upload/download, ACLs, rename/delete, quotas | mounted volume |
| Resource Monitor | Real CPU/RAM/disk/network metrics, bounded history | hardware |
| Log Center | Filter/search/export redacted logs | audit |
| Security Center | Auth, firewall, TLS, audit, alerts | security |
| Backup Center | Scheduled snapshots, backup, restore, retention | storage |
| Package Center | Signed manifests, dependencies, lifecycle | package policy |
| Container Manager | Docker, resources, networks, volumes | data pool |
| Virtual Machines | QEMU/KVM, virtio, images, snapshots | hardware/data |
| CloudNAS Drive/Photos | Sync, indexing, previews | later apps |
| Surveillance | Cameras/recordings, privacy and retention | later app |

File services Samba SMB2/3, NFSv3/v4, SFTP, rsync first as relevant; WebDAV, iSCSI, AD/LDAP, SNMPv3, UPS NUT, syslog later. Disable services until configured; SMB1 excluded by default, NFS export restrictions/root squash, ACL consistency. Use validated config generator, atomic changes and testparm/equivalent validation before reload; no shell strings. File access constrained to authorized share root (directory FD/openat2 strategy or equivalent), reject traversal, symlink escape and unsafe archives. Stream files with limits, checksum as needed, resumable upload later.

## Workload model
Signed package manifest: ID/version/ABI, dependencies, permissions, publisher, digest, installation path, persistent data path, migrations and rollback compatibility. Install to verified data pool, never boot disk. Package services isolated by systemd sandbox or container; no arbitrary root install scripts; review capability grants. Stop/restart order and failed dependency recovery; package removal preserves data unless explicit delete. Containers default nonprivileged, no unrestricted Docker socket/host device mapping; Docker daemon security boundary acknowledged. KVM optional, CPU virtualization detection; quotas and storage mount guard. No default cloud relay. Application release compatibility matrix, API version and SDK docs required before third-party packages.
