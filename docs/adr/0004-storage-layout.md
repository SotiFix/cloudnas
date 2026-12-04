# ADR 0004 · Storage ownership

**Accepted.** Install to one explicitly identified GPT system disk. Reserve separate roots for A/B, persistent administrative state and recovery. Keep every user pool on independently inventoried devices. A fresh install never creates or imports a pool by default.

A shared system/data pool complicates reinstall, and an in-place single-root upgrade makes recovery depend on the damaged root. Dedicated slots cost disk capacity and require version-compatible state migrations. Accept that cost to permit recovery without writing user disks. Loss of the system disk still requires a verified configuration backup and independent data backup.

Gate installation, slot activation and future pool mutations on the identity and failure tests in the [storage design](../architecture/STORAGE_LAYOUT.md).
