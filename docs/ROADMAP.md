# Roadmap

Milestones are proposed engineering targets. Version numbers describe scope, with no committed delivery dates.

| Milestone | Phase | Exit criterion |
| --- | --- | --- |
| 0.0.1 | 01 · Repository foundation | Workspace builds, version tests pass and CI and contribution policies exist |
| 0.0.1 | 02 · OS foundation | [Design decisions](ARCHITECTURE.md) recorded for the base, boot, storage, services, build and VM qualification |
| 0.0.1 prototype | 03 · Boot prototype | Build the first minimal ISO and pass the Phase 03 gates in the [VM test plan](testing/VM_TEST_PLAN.md) |
| 0.2.0 | Agent and API | Authorize and audit a read-only inventory request |
| 0.3.0 | Storage | Validate volume lifecycle and failure recovery on disposable disks |
| 0.4.0 | Networking | Apply and recover network configuration in VM tests |
| 0.5.0 | Management interfaces | Complete a documented administrative workflow through web and local clients |
| 0.6.0 | Packages | Verify, install and remove a test package safely |
| 0.7.0 | System updates | Demonstrate verified updates and rollback after interrupted activation |
| 0.8.0 | Installation and recovery | Install and recover on a documented test hardware matrix |
| 0.9.0 | Release candidate | Complete upgrade, security and data-integrity qualification |
| 1.0.0 | Stable OS | Publish a supported hardware matrix, operational documentation and tested recovery procedures |
