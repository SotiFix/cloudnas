<p align="center">
  <img src="https://raw.githubusercontent.com/SotiFix/.github/refs/heads/main/profile/.images/cloudnas/full-baner.png" alt="CloudNAS" width="80%">
</p>

# CloudNAS — development

Independent NAS operating system by SotiFix. Rust management stack on Linux, ESXi-inspired boot/installer/DCUI and DSM-inspired storage functionality. Source available under [CSAL 1.0](LICENSE).

**Status: Rust foundation / validation pending. No installable release yet.**

## Developer documentation
- [Engineering handbook](docs/README.md)
- [Agent instructions (Codex and others)](AGENTS.md)
- [Execution plans](PLANS.md)
- [Requirements](docs/REQUIREMENTS.md)
- [Roadmap](docs/ROADMAP.md)
- [Current implementation status and next task](docs/STATUS.md)

Branch flow: development → testing → build → releases. Read AGENTS.md before modifying code. No proprietary VMware/Synology code or assets.

## Foundation checks
Run with the pinned rust-toolchain.toml: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo build --workspace --release --locked`. `cargo run -p cloudnas-cli -- --version` prints the actual development version. This is not a NAS OS yet.

GitHub Actions: [testing](https://github.com/SotiFix/cloudnas/actions/workflows/testing.yml), [build](https://github.com/SotiFix/cloudnas/actions/workflows/build.yml).

## Read-only hardware inventory
On Linux: `cargo run -p cloudnas-cli -- --hardware`. Reports real procfs/sysfs CPU, RAM, kernel, DMI, network interfaces and block device attributes. Unknown values are explicit. This does not authorize disks or perform any changes. See [FND-02 plan](docs/plans/FND-02.md).

Run `cargo run --locked -p cloudnas-cli -- --addresses` to list local IPv4/IPv6 addresses
and prefix lengths by interface. This requires iproute2 at `/usr/sbin/ip` and reports the
current Linux network namespace, including loopback. It does not check reachability.
Keep this output private. The regular `--hardware` report omits IPs, MACs, WWIDs and serials.

Both commands work without smartmontools. Neither issues SMART requests or opens disk nodes.

## Console engine preview (UI-01)
Generate a static 800×600 SVG on Linux from the workspace root:

```sh
cargo run --quiet --locked -p cloudnas-console-engine --example preview -- welcome > /tmp/cloudnas-welcome.svg
```

Choose `welcome`, `auth`, `menu` or `power`. The example reads the visible CPU and
memory inventory. Only the example simulates an authentication response for the two
protected layouts. No credentials, terminal control, network changes or power operations.
See the [UI-01 plan](docs/plans/UI-01.md) and [console specification](docs/DCUI.md).
