<p align="center">
  <img src="https://raw.githubusercontent.com/SotiFix/.github/refs/heads/main/profile/.images/cloudnas/full-baner.png" alt="CloudNAS" width="80%">
</p>

<h1 align="center">CloudNAS</h1>

<p align="center"><strong>Your storage. Your infrastructure.</strong></p>
<p align="center">An independent, self-hosted network-attached storage operating system.<br>
Built with Rust on Linux by SotiFix.</p>

<p align="center">
  <a href="https://github.com/SotiFix/cloudnas/actions/workflows/testing.yml"><img alt="Development CI" src="https://github.com/SotiFix/cloudnas/actions/workflows/testing.yml/badge.svg?branch=development"></a>
  <a href="https://github.com/SotiFix/cloudnas/actions/workflows/build.yml"><img alt="Build" src="https://github.com/SotiFix/cloudnas/actions/workflows/build.yml/badge.svg?branch=build"></a>
  <a href="LICENSE"><img alt="License: CSAL 1.0" src="https://img.shields.io/badge/License-CSAL%201.0-003B7E"></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white">
  <img alt="Linux amd64" src="https://img.shields.io/badge/Linux-amd64-0093D1?logo=linux&logoColor=white">
  <img alt="Pre-alpha" src="https://img.shields.io/badge/Status-Pre--alpha-003B7E">
</p>

<p align="center">
  <a href="docs/README.md">Documentation</a> ·
  <a href="docs/STATUS.md">Development status</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/SotiFix/cloudnas/releases">Releases</a>
</p>

---

> [!IMPORTANT]
> **Pre-alpha — not an installable NAS yet.** This branch contains the Rust foundation and an interactive Linux console preview. No production DCUI, installable ISO, web desktop or writable storage manager has been released. Do not use development builds to manage valuable data.

## About CloudNAS

CloudNAS is being designed as an appliance-style NAS operating system, with independent system and data storage, local management even without a network, and a full multi-window desktop in the browser. Its management stack is written in Rust and targets Debian/Linux on x86-64.

| System experience | Storage experience |
| --- | --- |
| ESXi-inspired boot, installer and direct console (DCUI) | DSM/Xpenology-inspired NAS functionality and browser desktop |
| CloudNAS blue palette: `#003B7E` and `#0093D1` | Material 3 Expressive design system |
| Keyboard-first local management | Web applications, taskbar, floating windows and widgets |
| Offline installation, including same-source USB (planned) | RAID, pools, file sharing, snapshots and backup (planned) |

CloudNAS is independently developed. VMware ESXi and Synology DSM are design and interaction references, not dependencies. No proprietary VMware or Synology code or assets are incorporated.

## Architecture

```mermaid
flowchart TD
    A["CloudNAS management"] --> B["DCUI / local console"]
    A --> C["Web desktop / REST API"]
    A --> D["CLI"]
    B --> E["Rust core and typed protocol"]
    C --> E
    D --> E
    E --> F["Privileged system agent"]
    F --> G["Hardware / Network / Storage / Update"]
    G --> H["Debian / Linux / systemd"]
    H --> I["Reserved system device"]
    H --> J["Independent data devices"]
    classDef brand fill:#003B7E,color:#fff,stroke:#0093D1
    class A,E,H brand
```

Target architecture; the Web UI, privileged agent, storage engine and installer are not yet implemented. See [Architecture](docs/ARCHITECTURE.md).

## Development progress

The authoritative, continuously maintained record is [STATUS.md](docs/STATUS.md). The following is the verified engineering baseline as of 14 December 2026, source [d534fb2](https://github.com/SotiFix/cloudnas/commit/d534fb2e906bc4ee6a5d5903eba63e2fe8e262a4).

| Work package | State at baseline |
| --- | --- |
| FND-01 · Rust workspace and CI | Passed |
| FND-02 · Read-only hardware and network probes | Passed; physical SMART not tested |
| UI-01 · Console engine | Passed |
| UI-02 · Linux console backends | Passed; demo only, local QEMU fixture |
| BOOT-01 · Bootloader, rootfs and ISO | Next |
| BOOT-02 · Boot screen | Planned |
| SAFE-01 · Disk guard | Planned |
| INST-01–03 · RAM installer and same-source USB | Planned |
| SYS-01 / DCUI-01 / NET-01 | Planned |
| Storage, file services, update and recovery | Planned |
| Material 3 Expressive / multi-window Web Desktop | Specification ready; implementation pending |

Baseline evidence: [56 passing Rust tests in CI](https://github.com/SotiFix/cloudnas/actions/runs/49316449327) and eight successful local diskless QEMU console cases recorded in [UI-02](docs/plans/UI-02.md). These are not ISO, installer, PAM or physical-hardware acceptance tests. CI badges refer to their respective branches, which can be on different commits.

## Quick start — developers

Use a Linux x86-64 development environment (Debian 13 recommended). Install Rust via rustup and iproute2 for the address probe. Use the pinned toolchain in [rust-toolchain.toml](rust-toolchain.toml).

```bash
git clone https://github.com/SotiFix/cloudnas.git
cd cloudnas
git switch development

cargo build --workspace --release --locked
cargo run --locked -p cloudnas-cli -- --version
cargo run --locked -p cloudnas-cli -- --hardware
cargo run --locked -p cloudnas-cli -- --addresses
```

The address report contains local IPs and prefixes; keep it private. The hardware report omits MAC addresses, IPs, WWIDs and serials. These commands do not issue SMART requests, open disk nodes or change system configuration.

### Interactive console preview

```bash
cargo run --locked -p cloudnas-console -- --demo
```

Use a terminal of at least 64 columns × 16 rows. F2/F12 open demo authentication, Enter previews the menu, arrows navigate, Esc goes back, Ctrl+C exits. **Do not enter credentials.** Login is simulated and system actions are disabled. The default backend is ANSI text; serial, DRM, framebuffer and automatic selection are described in the [DCUI specification](docs/DCUI.md#linux-preview-ui-02).

Generate a static SVG preview (welcome, auth, menu or power):

```bash
cargo run --quiet --locked -p cloudnas-console-engine --example preview -- welcome > /tmp/cloudnas-welcome.svg
```

For isolated VM tests, see [QEMU console harness](tests/qemu/README.md). Never use host disks as installer test targets.

### Quality checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

## Repository layout

```text
cloudnas/
├── crates/
│   ├── cloudnas-core/            # Domain foundation
│   ├── cloudnas-protocol/        # Typed contracts and errors
│   ├── cloudnas-cli/             # Read-only CLI
│   ├── cloudnas-hardware/        # Linux inventory
│   ├── cloudnas-probes/          # Bounded system probes
│   ├── cloudnas-console-engine/ # Scene, keyboard and raster
│   └── cloudnas-console/        # Linux preview backends
├── tests/qemu/                   # Diskless console fixtures
├── docs/                        # Engineering handbook and plans
└── .github/                     # CI and contribution templates
```

## Engineering handbook

| Area | Specification |
| --- | --- |
| Product direction | [Requirements](docs/REQUIREMENTS.md) · [Architecture](docs/ARCHITECTURE.md) · [Decisions](docs/DECISIONS.md) |
| System console | [Boot and installer](docs/BOOT-INSTALLER.md) · [DCUI](docs/DCUI.md) |
| System reliability | [System device and updates](docs/SYSTEM-DEVICE-UPDATE.md) · [Storage](docs/STORAGE.md) · [Network and security](docs/NETWORK-SECURITY.md) |
| Web experience | [Design system](docs/WEB-DESIGN-SYSTEM.md) · [Desktop](docs/WEB-DESKTOP.md) · [Components](docs/WEB-COMPONENTS.md) · [UX flows](docs/WEB-UX-FLOWS.md) |
| Development | [Development guide](docs/DEVELOPMENT.md) · [Testing](docs/TESTING.md) · [Build and release](docs/BUILD-CI-RELEASE.md) |
| Continuity | [AGENTS.md](AGENTS.md) · [PLANS.md](PLANS.md) · [Status](docs/STATUS.md) · [Roadmap](docs/ROADMAP.md) |

## Branch and release policy

| Branch | Purpose |
| --- | --- |
| [development](https://github.com/SotiFix/cloudnas/tree/development) | Active engineering |
| [testing](https://github.com/SotiFix/cloudnas/tree/testing) | Candidate validation |
| [build](https://github.com/SotiFix/cloudnas/tree/build) | Exact-SHA verified builds |
| [releases](https://github.com/SotiFix/cloudnas/tree/releases) | Owner-approved stable distribution |

Promote only approved, tested source revisions. Intermediate CI packages are verified on the runner without artifact uploads. No additional branches or automatic stable release publishing. See [GitHub Actions](https://github.com/SotiFix/cloudnas/actions).

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md) and [STATUS.md](docs/STATUS.md) before starting. Human and AI-assisted contributions use the same engineering rules, real test evidence and handoff process. Report reproducible bugs or proposals through [Issues](https://github.com/SotiFix/cloudnas/issues) if you have access. For vulnerabilities, contact the maintainer privately; see [SECURITY.md](SECURITY.md).

## License

CloudNAS-owned code is distributed under the [CloudNAS Source Available License (CSAL) 1.0](LICENSE). Third-party components retain their respective licenses. Source availability does not imply an OSI-approved open-source license.

---

<p align="center"><strong>CloudNAS · SotiFix</strong><br>Independent storage infrastructure, built with care.</p>
