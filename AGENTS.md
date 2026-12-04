# Working on CloudNAS

- Inspect the working tree, branches, remotes, relevant implementation and tests before editing. Preserve user changes and original branding.
- Work in develop or a scoped feature/* or fix/* branch based on develop. Use hotfix/* from main for critical stable fixes and release/* from develop for release preparation. Bring hotfixes back to develop. Main accepts reviewed stable changes and necessary public documentation only. Never automatically push directly to main, force-push or rewrite shared history.
- Keep the OS independent of proprietary NAS components and hardware identification. Keep clients separate from privileged system actions. Validate inputs and permissions at trust boundaries. Never commit credentials.
- Use stable Rust, workspace metadata and shared dependencies. Prefer small, purposeful crates, explicit errors and minimal dependencies. Apply rustfmt and resolve Clippy warnings. Preserve dependency licenses and commit Cargo.lock.
- Implement only approved phase scope. Document proposals as planned. Avoid dummy success paths, simulated system actions presented as real, and empty modules.
- Add tests for observable behavior and regressions. Run the four commands in [the development guide](docs/DEVELOPMENT.md) before reporting completion.
- Update relevant docs and changelog with behavior changes. Synchronize VERSION, package metadata and documentation for version changes.
- Obtain explicit authorization before destructive disk, storage, Git or filesystem operations. Prefer disposable fixtures for integration testing.
- Report failed or skipped checks, local environment limitations and unresolved blockers accurately.
