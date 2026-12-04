# Initial CloudNAS threat model

## Executive summary

The highest-consequence boundaries are the privileged agent's decision to mutate a disk and the builder's decision to trust image inputs. The repository currently implements version metadata alone. Every runtime control below is a design requirement for future code.

## Scope and assumptions

The deployment owner has not selected an API exposure model. For initial design, assume a management LAN or VPN with one administrative domain, authenticated operators, and untrusted applications and network clients. Treat user volumes as confidential. Direct internet exposure or independent tenants requires renewed threat review, particularly of session theft, request quotas and tenant isolation. Hardware owners and the hypervisor can read guest disks. Disk encryption, physical tamper resistance, identity provider and recovery-key custody remain open.

## System model and boundaries

```mermaid
flowchart LR
  Browser["Admin browser"] -->|HTTPS| API["Unprivileged API"]
  API -->|Typed local IPC| Agent["Management agent"]
  Console["Local DCUI"] -->|Typed local IPC| Agent
  Agent -->|Authorized job| Worker["Domain worker"]
  Worker --> Disk["System or data disk"]
  Archive["Signed archive"] --> Builder["Isolated builder"]
  Builder --> Image["Boot and update media"]
```

Browser to API requires TLS, verified login, bounded requests, short-lived sessions and CSRF protection for cookie-based writes. Serve desktop assets under an unprivileged UID. Applications receive explicit data mounts and have no management socket grant by default. Authenticate console users locally and bind each request to their session.

API and DCUI connect to /run/cloudnas/agent.sock with restricted directory and socket permissions. Check kernel-supplied SO_PEERCRED against allowed service UIDs. Peer credentials identify the service, not the human operator. Require independently verifiable short-lived actor grants bound to audience, role, action and resource. A compromised API must not be able to mint broader grants. Fail closed until identity and grant issuance are defined.

Use versioned, length-limited command frames with a closed operation enum. Reject unknown commands, extra fields, unbounded collections and invalid resource IDs before dispatch. No arbitrary shell, command string or caller-selected executable. The agent reauthorizes each operation, checks target identity, locks the resource and requires target-bound confirmation for destructive jobs.

## Assets, attackers and controls

Protect volume contents and credentials for confidentiality, boot artifacts and policy for integrity, and the console, storage and job database for availability. A network client may submit requests, a stolen session may carry a limited role, and a local package may read files accessible to its UID. Administrative access to the hypervisor or the upstream signing keys is outside the baseline threat ranking.

| ID | Entry point and consequence | Likelihood / impact / priority | Required prevention and detection |
| --- | --- | --- | --- |
| TM-001 | Stolen browser session submits a storage mutation under a valid login | Medium on a shared LAN / high data loss / high | Per-operation authorization, fresh independent confirmation and audit of actor, target and denial |
| TM-002 | Compromised API or package asks the agent to act for another user | Medium for exposed parsers / high privilege misuse / high | Peer UID and scoped actor grants, strict command schemas and denied-IPC counters. Test cross-role and wrong-peer requests |
| TM-003 | Device replacement between confirmation and dispatch redirects a write | Medium during repair / high irreversible damage / high | Bind approval to stable ID, inventory generation and expiry. Recheck under lock, reject ambiguity and record the resolved device |
| TM-004 | Modified archive or build input enters install media and gains persistence across installations | Low with independent trust roots / high fleet impact / high | Verify signed indexes, digests and provenance. Isolate builds and signing. Alert on unexpected origins and reject altered input |
| TM-005 | Untrusted client floods jobs or logs until persistent state fills | Medium with reachable API / medium service outage / medium | Bound payloads, concurrency, queue and journal sizes per identity. Reserve state space and alert before exhaustion |
| TM-006 | Failed upgrade corrupts shared state and disables both roots | Medium during migrations / high loss of management / high | Test compatible schemas, authenticated recovery and interrupted trials. Record slot transitions and surface local recovery reasons |

Apply NoNewPrivileges, ProtectSystem=strict, ProtectHome, PrivateTmp, capability bounds and address-family limits per service. Give API and desktop no host capabilities or raw device access. Enable PrivateDevices for services that do not need disks. Grant workers only necessary resources and writable directories. Validate the actual unit sandbox and denied-operation tests on Debian before accepting it. Protect root-owned configuration with narrow read grants, atomically replace validated updates, and avoid recording secrets in logs. Audit rejected and completed operations with actor, peer UID, operation ID, target, timestamp and result. Root compromise can still tamper with local logs. Assess remote audit forwarding before production.

## Review and evidence

Review the [service contracts](SERVICE_MODEL.md) for UID boundaries, [storage layout](STORAGE_LAYOUT.md) for confirmation and rollback, and [build design](BUILD_SYSTEM.md) for archive trust. The [VM plan](../testing/VM_TEST_PLAN.md) defines negative tests. The current [crate](../../crates/cloudnas-core/src/lib.rs) exposes VERSION and the [CI workflow](../../.github/workflows/ci.yml) has read-only repository permissions. Neither supplies runtime enforcement. Reassess likelihood when deployment exposure, authentication and application privileges are decided.
