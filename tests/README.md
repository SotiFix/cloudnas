# Test organization

Run `cargo test --workspace --all-features --locked` from the repository root. Unit tests live alongside crate code. Cargo discovers crate integration tests under each crate's own `tests/` directory. Reserve this top-level directory for future cross-component fixtures and explicitly invoked system tests.
