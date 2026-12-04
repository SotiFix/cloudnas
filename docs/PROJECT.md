# Project scope

CloudNAS aims to provide a self-contained Linux-based NAS operating system for x86_64 servers, PCs and VMs. Routine administration should be possible remotely, with a local path to diagnose connectivity or recover service. The intended experience takes inspiration from Synology DSM while retaining independent code, branding and hardware support.

The long-term scope includes installation, storage and network configuration, a management agent, a REST API, a web desktop, a local console, packages and recoverable updates. Designs must account for preserving user data across restarts, upgrades and failed operations. Privileged mutations require explicit authorization and auditable outcomes.

Phase 01 delivers the Rust foundation, documentation and repository workflow. Subsequent [milestones](ROADMAP.md) require their own implementation and acceptance checks.
