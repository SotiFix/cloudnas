//! Project metadata shared by future CloudNAS components.

#![forbid(unsafe_code)]

/// CloudNAS version inherited from the workspace manifest at build time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn public_version_matches_repository_version() {
        assert_eq!(VERSION, include_str!("../../../VERSION").trim());
    }

    #[test]
    fn current_version_has_a_changelog_entry() {
        let heading = format!("## [{VERSION}]");
        assert!(
            include_str!("../../../CHANGELOG.md")
                .lines()
                .any(|line| line == heading)
        );
    }
}
