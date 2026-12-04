# ADR 0003 · Privilege separation

**Accepted.** Give the network-facing API a dedicated unprivileged identity. Route typed management requests over a local Unix stream socket to the privileged agent. The agent owns policy decisions and job state. Dedicated workers hold only domain-specific access. The local console uses the same permission checks.

A single root web service would expose device access to every request parser. Spawning a shell per operation would make authorization depend on string interpretation. An explicit command schema instead allows permission, resource and confirmation checks for each operation. Its cost is a versioned local protocol and coordinated upgrades of clients and workers.

Require denial tests for wrong peer identity, invalid scope, stale confirmations and malformed messages before enabling mutations. See the [security model](../architecture/SECURITY_MODEL.md).
