# System architecture

## Layering
Firmware -> GRUB -> Linux/initramfs -> immutable root -> systemd -> core services -> DCUI and management API -> Web UI/CLI. NAS workloads mount independent data pools. The local console must not depend on HTTP, DNS, storage pool or application services. Boot/installer share UI primitives with DCUI but have distinct service lifecycles.

Target platform Debian 13 amd64; use distribution kernel and signed upstream packages. Build minimal root from pinned package manifests; firmware redistribution reviewed individually. All own management code in Rust, with declarative unit/config files and minimal reviewed build scripts. No general package manager exposed to users of production immutable OS.

## Target workspace map (create only when implementing)
| Path under crates/ | Responsibility / dependencies |
|---|---|
| cloudnas-protocol | Versioned DTOs, errors, capability types; no privileged IO |
| cloudnas-core | Domain models, state machines, service orchestration |
| cloudnas-config | Schema, durable transactions, migrations, backup |
| cloudnas-events / jobs | Bounded events, persistent jobs, progress and cancellation |
| cloudnas-hardware | proc/sysfs/udev, DMI, SMART inventory |
| cloudnas-disk-guard | Device graph, identity, authorization for mutation |
| cloudnas-storage / raid / filesystem | MD/LVM/filesystem adapters; no bypass of guard |
| cloudnas-chr / migration | Mixed-capacity planning, read-only discovery |
| cloudnas-network | netlink, networkd, validation and rollback |
| cloudnas-auth / security | PAM, session/RBAC, audit, policy |
| cloudnas-console-engine | Pure scene/layout, rendering backends, keyboard, widgets |
| cloudnas-boot / splash | Early boot state and real progress |
| cloudnas-installer | RAM transfer, discovery, install transaction |
| cloudnas-dcui | Local UI, auth and management requests |
| cloudnas-diagnostics / recovery / shutdown | Safe local operations |
| cloudnas-update | Signed bundles, slot state, configuration rollback |
| cloudnas-share / snapshot / backup | File services and protection |
| cloudnas-packages / containers / virt | Workload isolation and lifecycle |
| cloudnas-monitor / notify / discovery | Health, alerts, mDNS |
| cloudnas-cli | Typed client, JSON output and human-readable output |
| services/cloudnasd | Core daemon; policy and orchestration |
| services/cloudnas-agent | Root service with narrow allowlisted operations |
| services/cloudnas-api | Unprivileged HTTP/WS service |
| services/cloudnas-watchdog | Independent rollback/health deadlines |

Additional folders boot/{grub,initramfs,themes}, rootfs/, systemd/, build/, assets/{fonts,logos,themes}, web/, packages/, sdk/, tests/{unit,integration,qemu,visual,storage,security}, docs/. No empty placeholder crates just to match tree. Rust dependency arrows from adapters to domain contracts, never core importing UI. Avoid circular dependencies.

## Web presentation boundary
The Web UI uses Material 3 Expressive independently of the console engine. A shared design-system layer (tokens, accessible components, local fonts/icons) feeds DSM-style desktop shell/window manager and feature views; typed API client feeds state/jobs. See WEB-DESIGN-SYSTEM, WEB-COMPONENTS, WEB-DESKTOP and WEB-UX-FLOWS. No web component can access privileged operations directly. Leptos remains a candidate, browser dependency selection subject to proof.

## Runtime contract
Proposed paths: /run/cloudnas/ for sockets/locks/runtime; /var/lib/cloudnas/ on OSDATA for config SQLite and journal; /etc/cloudnas/ generated config from authoritative store; /storage/<pool-uuid>/<volume-uuid> for mounted data. Never write workload data into fallback root directories: verify actual mount ID and filesystem identity before starting services. Missing data pool -> dependent services blocked, UI explains reason. Use stable logical IDs and UUIDs, never trust mutable kernel paths. Limits on job queues, log size, temp data, file descriptors and concurrent requests. Detect low RAM and OSDATA free space.

## IPC and API
Versioned Unix socket, restrictive owner/mode, peer credentials, request IDs, bounded message size, explicit timeout and structured error codes. Authentication at trusted agent boundary; peer UID alone is not proof of end-user authorization. Narrow commands such as Inventory, GetNetwork, StageNetwork, ConfirmNetwork, RequestPower, PlanStorage, ApplyStorage. Every mutating request requires scoped capability/session and fresh authorization. Never expose arbitrary shell. Separate read-only health endpoint. Proposed REST /api/v1/{system,network,storage,users,shares,jobs,updates}; JSON DTOs, pagination, optimistic config revision, idempotency key for retries, WebSocket/SSE events with authorization and reconnect/resync. Stable error codes DEVICE_PROTECTED, STATE_CHANGED, NOT_AUTHORIZED, RESOURCE_BUSY, INSUFFICIENT_MEMORY, INVALID_CONFIG, VERIFY_FAILED.

## Transactions
Persistent state: Planned -> Authorized -> Applying -> Verifying -> Committed or Failed/NeedsRecovery. Network changes can roll back; destructive storage operations often cannot. Persist intent before mutation, record completed steps with fsync/atomic rename or DB transaction, make recovery deterministic, never claim rollback restored erased data. Use per-resource locks and reconciliation after reboot. Read-only inventory continues on subsystem failure. Config backup/export excludes secrets by default; encrypted export with key recovery for credentials. Schema migration must support rollback or block update.

## Service startup
Early boot validates image, mounts OSDATA safely, initializes local display and device guard; core inventory -> network -> API. DCUI launches as soon as local requirements ready and shows degraded states. Pool import only for explicitly registered/verified metadata; mount readiness gates shares/apps. Shutdown stops workloads, flushes/unmounts storage, then power off; show real step/error. systemd Restart=on-failure, bounded retries and watchdog; preserve emergency console. Time sync when available; monotonic deadlines not wall clock.
