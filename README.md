<img src="./docs/.images/Logo.png" alt="CloudNAS logo" width="180">

# CloudNAS

CloudNAS is an independent NAS operating system in development for x86_64 physical servers, PCs and virtual machines. Its goal is to let administrators manage storage and system services through a web desktop and a local console. Synology DSM is a conceptual reference. CloudNAS is designed to operate independently of proprietary Synology components and hardware identifiers.

**Status · 0.0.1** — Phase 03 adds a Debian live ISO builder and a read-only Linux inventory console. See the [build and qualification guide](docs/testing/ISO_BUILD.md) for Linux, WSL2 and GitHub artifacts. CloudNAS is under active development and is not production-ready. The core library currently exposes project version metadata.

## Planned capabilities

- Configure disks, storage pools, volumes and network services.
- Administer the system through a web desktop, REST API and local console.
- Install packages, apply system updates and recover an installation.

See the [roadmap](docs/ROADMAP.md) for milestones and the [architecture proposal](docs/ARCHITECTURE.md) for component boundaries.

## Development

Linux is the CI platform. The foundation also supports native development on Windows and macOS with stable Rust and a platform linker. The planned operating system targets x86_64 Linux. From the repository root:

```sh
cargo build --workspace --locked
cargo test --workspace --all-features --locked
```

See [development setup](docs/DEVELOPMENT.md) for installation and the full CI checks.

## Repository guide

| Path | Contents |
| --- | --- |
| [crates](crates/cloudnas-core) | Shared Rust project metadata |
| [docs](docs/PROJECT.md) | Vision, architecture, milestones and engineering guidance |
| [assets/branding](assets/branding) | Original branding asset references |
| [scripts](scripts) | Development script conventions |
| [tests](tests) | Workspace test organization |
| [.github](.github) | CI, dependency updates and contribution templates |

Developed by SotiFix Studio. See the [MIT license](LICENSE), [changelog](CHANGELOG.md) and [contribution guide](CONTRIBUTING.md).
