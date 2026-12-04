# ADR 0002 · System runtime

**Accepted.** Boot Debian's generic kernel and initramfs with GRUB in firmware-specific modes. Use systemd as PID 1, udev for device discovery and journald for service logs. Select systemd-networkd as the base link configuration backend. A future Rust network worker owns CloudNAS policy and applies reviewed changes through a restricted interface.

OpenRC would require a second implementation of service supervision, readiness and the requested sandbox policy. A custom init would also make the project responsible for early boot and shutdown ordering. Using Debian's integrated runtime reduces that work and ties runtime behavior to the pinned distribution version.

Require mount readiness before opening persistent state. Local diagnostics must remain reachable after link failure. Validate both conditions in separate firmware scenarios. See the [service model](../architecture/SERVICE_MODEL.md).
