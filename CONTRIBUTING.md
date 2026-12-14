# Contributing to CloudNAS

CloudNAS is a source-available project maintained by SotiFix. Contributions by authorized human developers and AI-assisted tools (including Codex) follow the same requirements.

1. Read [AGENTS.md](AGENTS.md), [STATUS.md](docs/STATUS.md), [ROADMAP.md](docs/ROADMAP.md), and the relevant subsystem specification.
2. Coordinate the work with the maintainer. Use the existing `development` branch; do not create remote branches or promote a candidate without authorization.
3. For substantial changes use [PLANS.md](PLANS.md). Record requirement IDs, base SHA, risks, scope and acceptance criteria.
4. Implement narrowly scoped changes; preserve unrelated work and license/branding. Never run destructive tests against host disks.
5. Run the locked workspace checks and subsystem tests from [DEVELOPMENT.md](docs/DEVELOPMENT.md). Record exact outcomes, including NOT RUN and blockers. Keep credentials, private IPs and device identifiers out of reports.
6. Update [STATUS.md](docs/STATUS.md) and relevant docs; provide a handoff another contributor can reproduce.

Use concise Conventional Commits (feat:, fix:, docs:, test:, ci:, build:, refactor:). Code must not pretend demo data, mock authentication or compilation is a successful OS install.

## Review and promotion

Maintainer approval is required for promotion through testing, build and releases. Check the exact source SHA and CI outcome; never force-push or bypass safety gates. Stable distribution requires the [release criteria](docs/BUILD-CI-RELEASE.md).

## License and security

Read [LICENSE](LICENSE) before contributing; do not submit code or assets you cannot lawfully contribute. Preserve third-party licensing. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
