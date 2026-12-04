# Development guide

Install stable Rust with rustup from <https://rustup.rs/>. Linux needs a C linker (for example the distribution's build-essential package), macOS needs Xcode Command Line Tools, and Windows MSVC needs Visual Studio C++ Build Tools and the Windows SDK. Clone the repository, then run the commands below from its root. Rustup reads `rust-toolchain.toml` to select stable Rust, rustfmt and Clippy.

## Local verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo build --workspace --release --locked
```

Use `cargo fmt --all` to apply formatting. Declare shared dependencies in the root workspace manifest and inherit them in member manifests. Explain the need and check license compatibility before adding one. Commit intentional lockfile updates with the corresponding change. For version changes, synchronize the workspace manifest, VERSION, changelog and current-status documentation.

## Branches and review

| Branch | Role |
| --- | --- |
| main | Stable code and public documentation ready for promotion |
| develop | Active integration, tests, experiments and internal engineering notes |
| feature/* | New functionality based on develop |
| fix/* | Development fixes based on develop |
| hotfix/* | Critical fixes based on main, reviewed for main and reconciled with develop |
| release/* | Release preparation from develop |

Use focused commits such as `fix: correct version parsing`. Open feature and fix pull requests against develop. Describe scope, risks and verification. For stable promotion, review the specific files needed on main, require passing CI and review the pull request. Never push directly to main or rewrite shared history.

## Promote selected changes to main

Release preparation can collect candidates on develop. Build the actual promotion branch from the current origin/main in a clean checkout. Pin the reviewed source commit so later pushes to develop cannot expand the selection.

    git fetch origin
    git switch -c release/0.0.1-stable origin/main
    git log -1 --oneline origin/develop

For each approved, self-contained stable commit, use `git cherry-pick -x <reviewed-sha>`. If a commit mixes stable and experimental work, select individual files with `git restore --source=<reviewed-sha> --staged --worktree -- <approved-file> ...`. Inspect the staged patch and commit it with the source SHA in the message. Review mixed files hunk by hunk. Copying a whole file can discard newer fixes on main. Treat deletions as separate review decisions.

Limit the promotion diff to stable code, build inputs, project assets, public documentation, CI configuration and licensing. Include the transitive inputs: for example, the current crate's tests read VERSION and CHANGELOG.md, and a promoted README needs every linked document or a corresponding edit. Keep experiments, engineering notes, plans, prototypes and internal tools on develop unless a specific file independently qualifies for stable promotion.

Run all four local checks above on the assembled branch. Inspect `git diff --name-status origin/main...HEAD` and `git diff origin/main...HEAD`, verify documentation links, and list approved paths, source SHAs and test results in the PR. Push only the candidate branch and open a PR from that branch to main. Require passing Rust checks on the candidate, resolve conflicts and review threads, and have the final diff reviewed before merging. Revalidate after any change to the candidate or conflict resolution. While server-side protection is unavailable, maintainers must enforce these steps manually.

## Configure protection for main

A repository administrator can enable classic protection in GitHub under **Settings → Branches → Add classic branch protection rule**. Enter the branch pattern `main`. Enable **Require a pull request before merging** and **Require status checks to pass before merging**. Enable **Require conversation resolution before merging**. Resolve any merge conflicts on the candidate branch and rerun CI. Select **Rust checks** from the CloudNAS CI workflow after it has run on a pull request or a monitored branch. Leave **Allow force pushes** and **Allow deletions** unchecked, enable **Do not allow bypassing the above settings**, then save. Reopen the rule and verify its pattern and required check. If the check is absent, first run CI on develop and refresh the selector.

GitHub reads some repository-wide community configuration from the default branch. Promote reviewed public configuration through a pull request when ready.
