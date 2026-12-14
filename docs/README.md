# CloudNAS — engineering handbook
Revision 3 | 2026-12-14 | DSM-style browser desktop with Material 3 Expressive; implementation not started.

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
| [WEB-APPLICATIONS](WEB-APPLICATIONS.md) | NAS workspace, services, packages |
| [WEB-DESIGN-SYSTEM](WEB-DESIGN-SYSTEM.md) | Material 3 Expressive tokens, themes, shape, motion, adaptive layout and accessibility |
| [WEB-DESKTOP](WEB-DESKTOP.md) | Desktop shell, taskbar, launcher, window manager, widgets, personalization and D-series tests |
| [WEB-COMPONENTS](WEB-COMPONENTS.md) | Shared component contract, navigation, dashboard and frontend structure |
| [WEB-UX-FLOWS](WEB-UX-FLOWS.md) | Screen flows, safe jobs, offline behavior, browser and accessibility acceptance |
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
