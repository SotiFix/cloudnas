# Proposed architecture

The intended target is an x86_64 Linux system. The only implemented crate is `cloudnas-core`, which currently supplies version metadata. The following boundaries describe planned components.

| Component | Proposed responsibility |
| --- | --- |
| Linux base | Boot, drivers, process isolation and filesystem primitives |
| Rust management agent | Validate requests, coordinate jobs and report durable outcomes |
| Privileged helpers | Perform narrowly authorized OS operations through restricted local interfaces |
| REST API | Authenticate clients, authorize actions and expose job status |
| Web desktop | Present system state and submit administrative requests through the API |
| Local console | Support diagnostics and recovery when remote access is unavailable |
| Storage subsystem | Inventory devices and manage pools and volumes with explicit destructive-action safeguards |
| Network subsystem | Apply interface changes with a recovery path for lost connectivity |
| Package subsystem | Verify package provenance and isolate installed services |
| System updates | Verify updates and support rollback after failed activation |
| Installer and recovery | Identify installation targets, protect existing data and restore a bootable system |

A typical proposed operation flows from the web desktop through the API to the management agent. The agent checks authorization before delegating a bounded operation to a helper with the necessary OS privileges. Clients should receive a job result they can query after reconnecting.

Open decisions include the Linux base, boot layout, init system, storage backends, agent transport, identity provider, package format and rollback mechanism. Record rationale and recovery behavior before adopting any of them.
