# CloudNAS — engineering handbook
Revision 1 | 2026-12-14 | Initial specification, implementation not started at baseline.

This handbook is the persistent shared context for SotiFix, Codex, ChatGPT and any engineer. No prior chat is required. Requirements are binding project direction; proposed implementation details require validation. Read in order:

| Document | Purpose |
|---|---|
| [REQUIREMENTS](REQUIREMENTS.md) | Owner requirements, scope, measurable acceptance |
| [ARCHITECTURE](ARCHITECTURE.md) | OS layers, crates, IPC, configuration, runtime |
| [BOOT-INSTALLER](BOOT-INSTALLER.md) | BIOS/UEFI, same USB, installation state machine |
| [DCUI](DCUI.md) | Console screens, colors, keys, diagnostics |
| [SYSTEM-DEVICE-UPDATE](SYSTEM-DEVICE-UPDATE.md) | Partitioning, USB wear, A/B and recovery |
| [STORAGE](STORAGE.md) | Disk guard, RAID, filesystems, migration |
| [NETWORK-SECURITY](NETWORK-SECURITY.md) | Network, identity, privilege, security |
| [WEB-APPLICATIONS](WEB-APPLICATIONS.md) | NAS desktop, services, packages |
| [DEVELOPMENT](DEVELOPMENT.md) | Developer setup, standards, Git, handoff |
| [BUILD-CI-RELEASE](BUILD-CI-RELEASE.md) | Image pipeline, CI and releases |
| [TESTING](TESTING.md) | Acceptance matrix, failure tests |
| [ROADMAP](ROADMAP.md) | Dependency-ordered work packages |
| [STATUS](STATUS.md) | Actual project state and next task |
| [DECISIONS](DECISIONS.md) | Requirements vs proposed ADRs |
| [REFERENCES](REFERENCES.md) | Official upstream documentation |
| [Root AGENTS.md](../AGENTS.md) | Mandatory agent operating instructions |
| [Root PLANS.md](../PLANS.md) | Execution plan format |

All future implementations must cite relevant requirement IDs in plans and tests. Keep this index, roadmap and status synchronized. Documentation is deliberately in English for cross-agent/team interoperability; maintainer reports may be Ukrainian. UI locale for DCUI is English by design.
