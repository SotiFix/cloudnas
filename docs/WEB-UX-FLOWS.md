# Web UX, safety and acceptance flows

## Desktop entry and app lifecycle
After authentication/setup open desktop, not a persistent-sidebar dashboard. Shortcuts/launcher/deep links open windows through registry; closing window does not terminate backend jobs. See [WEB-DESKTOP](WEB-DESKTOP.md). Overview app and widgets may show dashboard content. D-series tests supplement W-series.

## Auth and setup
Login: brand, hostname, language/theme switch, username/password, visible accessible errors, optional TOTP only once supported. No default credentials, no cloud account required, no telemetry. Session expiry retains safe route but clears secrets; fresh auth for sensitive actions. HTTPS fingerprint/help via DCUI; never train users to ignore certificate warnings. Initial setup steps: locale/timezone, hostname, management network review, certificate/security, storage overview, explicit create or skip, finish. Installation root/admin credentials already exist; do not create conflicting identity. Setup can resume after reload without replaying mutation. No pool required to finish.

## Storage Manager
Overview: pool cards with actual usable/raw/redundancy, health, sync/scrub/rebuild jobs, volume usage and alerts. Disks page: list/detail with model, serial, WWN where available, transport, capacity, temperature, SMART trends, role, last update. System Device visible as locked read-only inventory with explanatory label, never selectable for pools/cache/spare. Unknown/foreign disks explicitly marked, no automatic writes. Detail pane shows partitions and supported diagnostics, not arbitrary commands.
Create pool wizard: (1) RAID mode and fault tolerance, (2) eligible physical disks only with model/serial/capacity, (3) capacity plan and limitations, (4) optional compatible encryption/key backup, (5) review exact backend-generated plan, (6) explicit destructive confirmation/re-auth if required, (7) durable job progress. User choices remain draft until valid plan; backend revalidates target, state and permission; stale plan invalidates confirmation. Never claim success before verification. Similar review for delete, replacement, reshape, repair, format, snapshot restore. No undo promise for erase. Use danger-specific button text (e.g. Erase selected disks) and distinct cancel; require typed target confirmation for high-impact erase as proposed, never prefill. Do not offer system device even in bulk selection; server denial independently tested.

## File Manager
List/detail desktop and single-pane mobile. Breadcrumbs, search, sorting, pagination/virtualization for large directories, hidden files toggle when authorized, file type/size/modified/owner/permissions, share context. New folder, upload, download, rename, copy/move, delete with appropriate confirmation, ACL editing for permitted users. Multi-select scopes explicit (page vs all results); keyboard range selection and non-drag alternative. Transfers persist as jobs where supported, retry safely, never assume client closing cancels server job. Collision resolution replace/skip/rename with actual conflict details; no silent overwrite. Trash only when implemented; permanent deletion distinct. File previews local and permission-checked; unsafe HTML/SVG never rendered unsandboxed. No filesystem paths escaping share root.

## Control Panel and network
Grouped settings pages with clear labels, current vs staged values, field and server validation, unsaved changes prompt, explicit Apply for multi-field config. Network changes display old/new IP, VLAN, adapter, disconnect warning, backend-issued confirmation deadline and reconnect links; network rollback happens independently of browser. Show remaining time from authoritative deadline, not browser-only timer. Confirm only through valid new session or physical console per backend policy. If lost connection, show uncertain status and recovery instructions; no automatic repeated apply. Password/cert changes re-authenticate, never expose secrets in URL or notifications. Updates show current/target slot, signed image status, compatibility, free space, reboot warning and post-reconnect state; failed rollback visible.

## Monitoring, jobs, alerts
Dashboard and charts use actual timestamped samples, explicit units (GB vs GiB, bytes/s vs bits/s), time zone, sampling interval, current vs stale/unknown. Proposed summary refresh 5s when visible, high-frequency chart updates bounded, pause polling when hidden except necessary notifications; backoff and reconnection jitter, server-side aggregation and bounded history. No imaginary datapoints or smoothing that obscures gaps. Chart keyboard-accessible range controls, data table/export when authorized.
Global jobs center: queued, running, waiting for confirmation, cancel requested, verifying, succeeded, failed, needs recovery; status from persisted backend job, phase, completed/total when measurable, start/end, error code, next safe action. Closing tab does not cancel job. Cancel available only when backend guarantees safe cancellation; irreversible phase disabled with reason. Notifications distinguish unread from unresolved; critical conditions persistent, dismiss does not clear fault. Group repetitive events, rate-limit live announcements, support acknowledge vs resolve, link to relevant resource and audit. No secret in alerts.
WebSocket/SSE reconnect: authenticate, event sequence/generation and snapshot resync; reject stale out-of-order state; read-only until current state known for risky actions. API timeout after mutation -> query job/idempotency state, not blind retry. Permission changes invalidate cached sensitive data. Offline UI shows last known timestamp and disables unsafe actions; no service worker caching secrets or enabling offline mutations. LAN without WAN remains fully usable.

## Other modules
Protection: snapshot timeline, backup target health, retention review, restore wizard with destination/conflicts and verification. Security: firewall rules, sessions, certificates, MFA, audit, severity with next action; never imply scan guarantees safety. Package Center: signed publisher/version, permissions/dependencies, size and pool, update and uninstall preserving data unless explicitly delete. Containers: image provenance, resource limits, port/volume mappings with approved data paths, logs and state; privileged options restricted. VMs: CPU/RAM/storage/network requirements, console session authorization, lifecycle and safe stop. All use same tokens, routes, dialogs, status and jobs; unsupported feature not actionable.

## Acceptance test plan (W-series, future)
| ID | Pass criteria |
|---|---|
| W-001 | Light/dark/system and semantic contrast, exact brand constants; visual baselines in both |
| W-002 | 320/390/600/768/1024/1440/1920 CSS px responsive, zoom/reflow, orientation |
| W-003 | Keyboard-only all core routes, dialog focus, labels, screen reader manual checks |
| W-004 | WCAG 2.2 AA automated checks plus manual review, reduced motion/forced colors |
| W-005 | Ukrainian/English no missing keys, long text clipping, Cyrillic fonts, units |
| W-006 | WAN blocked: fonts/icons/UI/login/routes served locally, no external request |
| W-007 | Initial setup no data pool, real health/IP, unavailable state |
| W-008 | Storage wizard protected disk never selectable; API denial, stale plan, cancel and confirm |
| W-009 | Reconnect during job, idempotent submit, timeout, real progress and errors |
| W-010 | Network rollback despite browser close; countdown from backend |
| W-011 | File permissions, traversal, transfer/collision and large listing |
| W-012 | Auth/CSRF/RBAC/session expiry, no secrets in logs/cache, safe deep links |
| W-013 | Charts accessible, stale/missing/gap data distinct; notification grouping |
| W-014 | No simulated production controls; actual end-to-end backend mutations on fixtures |
| W-015 | Browser compatibility Chromium/Firefox/Safari current supported versions (document matrix); low-power mobile |
| W-016 | Performance budgets measured on representative LAN and reference hardware; no blocking huge lists |
| W-017 | Update/recovery state survives reconnect, no false success, critical errors persistent |
| W-018 | Owner approves dashboard, storage, login, file manager and mobile screenshot baselines |

Proposed performance targets subject to benchmark: core shell usable within 2.5s on reference LAN/desktop, interaction p95 <=200ms for local UI operations (exclude server jobs, show immediate acknowledgment), initial compressed JS/WASM/CSS/assets <=2 MiB excluding optional feature chunks/fonts if measured separately and reported, no unnecessary polling in background. Use lazy feature loading, bounded cache, paginated large listings, no constant animation. Document browser/hardware/network in tests; never assert targets passed without measurement.

Testing strategy: Rust component/unit tests, browser automation with isolated API fixtures for deterministic visual states, separate real backend integration/QEMU tests for safety; accessibility automated and manual (NVDA/VoiceOver or available equivalent). Capture screenshots with fixed viewport/font/theme/locale and disabled motion. Owner review required for visual baseline; fixture screenshot not proof of live function.
