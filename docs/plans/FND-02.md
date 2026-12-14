# FND-02 — read-only Linux hardware inventory
2026-12-14. CN-001/007/009. Base 2104e625229cb7295f48f2175dede93733a09ad7.
Owner authorized continued development. FND-01 code checks passed; intermediate uploads are disabled by owner decision after the provider quota failure.

Deliver a dependency-free cloudnas-hardware crate with typed per-field probe errors, injectable read-only source, Linux procfs/sysfs adapter, CPU logical count/model, memory bytes, kernel/hostname, DMI vendor/model, interfaces (name/state/MTU/MAC) and block inventory (size in 512-byte sectors, logical block size, partition hint, model, removable and read-only flags). No device nodes opened, no privileged operations, no pool authorization. Kernel names are display only, all roles Unknown. Missing data remains explicit. No serial or MAC emitted by CLI smoke; hostname and general hardware model may appear in CI log. Inventory reflects visible Linux namespace, not guaranteed physical host or CPU affinity. Bounds on file bytes and directory entries; no shell execution. External command adapter postponed until a subsystem requires actual external tools; FND-02 remains partial relative to roadmap until typed command adapter and broader inventory (IP, stable identity, SMART) are implemented. SAFE-01 requires device graph and revalidation independent of these hints. No change to DCUI or boot yet.
Acceptance: fixture tests for parsing, missing data, bounds, 4Kn sector conversion, unsafe name, controls, unknown role; fmt, Clippy, locked tests and real Linux --hardware smoke in Actions. Record observed SHA/run, never claim physical testing. Next UI-01 can use foundation; finish FND-02 before SAFE-01. Only development changes.

## 2026-12-14 continuation — Linux probes (CN-001/007/008/009, ADR-001)
Base development 0c79e2df6dc3414888c12c9d481c45b2edad103e. The first slice reads procfs/sysfs only.
On Debian 13 x86-64 with Rust 1.98.1, fmt, 16 tests, release build and CLI version/help/hardware
passed locally. Clippy with warnings denied rejected the nested model-name condition. No CI rerun assumed.

### Scope and milestones
1. Fix the CPU match guard. Extend cloudnas-hardware with bounded sysfs WWID/serial hints.
   Preserve missing/invalid fields and Unknown roles even for identical IDs. No guessing disk eligibility.
2. Keep the base crate free of external dependencies. Put command execution and JSON decoding in
   cloudnas-probes. Use serde and serde_json (MIT OR Apache-2.0) for typed input, avoiding fragile
   parsing of human output. Use fixed paths/arguments, C locale, no shell, bounded time and output,
   no stderr logging and an injectable runner. Check failures, truncation, timeout and invalid input.
3. Expose Linux address inventory through a separate CLI option so CI hardware output stays private.
   Test real IPv4/IPv6 against iproute2 in the current namespace. No network configuration changes.
4. Provide an opt-in library SMART health query only. Reject arbitrary paths, partitions and options.
   Test status bits, malformed JSON and standby failures with doubles only. No physical device access
   in development, no privileged operations, no automatic SMART queries and no authorization API.

### Acceptance and rollback
Run the four locked workspace checks in README, the CLI smoke commands and address comparison.
No persistent system state changes. Remove the new adapter integration to roll back. SAFE-01 still
needs topology, identity reconciliation, revalidation and separate authorization. CI, real hardware,
ISO and QEMU results require separate evidence.

### Local outcome and handoff, 2026-12-14
- [x] Fixed the Clippy failure and covered invalid/duplicate model names. Read optional sysfs
  serial and WWID fields (namespace first, then device if absent). Missing, invalid or duplicate
  identifiers never imply storage eligibility. The CLI omits these identifiers.
- [x] Added a typed runner with a 5 s capture deadline and 4 MiB stdout cap. It discards stderr,
  clears the inherited environment, requests C locale, and kills and reaps a failed child.
  Tests cover timeout, oversized output, exit status and exact arguments.
- [x] Added `cloudnas --addresses` using `/usr/sbin/ip -j address show`. Check family, CIDR prefix,
  unique names/indices and a nonempty snapshot. The current parser supports printable ASCII
  interface names. A link with no addresses is valid. The CI smoke step discards the output.
- [x] Added library-only `smart_health` for explicit sd disk or NVMe namespace names via
  `/usr/sbin/smartctl` (target smartmontools 7.4). Check process status, JSON exit status and
  overall health together. Treat low error bits as unavailable, never as a pass. ATA standby
  checks are best effort. Autodetection can wake media. No device access from either CLI path.
  Only the command shape and fixture responses were tested. Physical SMART remains unverified.
- [x] Reviewed declared Rust versions and licenses via `cargo metadata --locked`. Locked JSON
  dependencies declare Rust 1.71 or earlier. Include third-party notices before distribution.
- [x] [Development CI](https://github.com/SotiFix/cloudnas/actions/runs/49258725946) passed at 8dcd518.
  See [STATUS](../STATUS.md) for commands, counts, pending validation and next task.
