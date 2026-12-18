//! CORE-01 config tests: atomic change sets, stale-revision refusal, idempotent
//! retries, key and value validation, and key-count bound.

use cloudnas_config::{Change, ConfigError, ConfigStore, MAX_KEYS, MAX_VALUE_LEN};

fn set(key: &str, value: &str) -> Change {
    Change::Set {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

fn remove(key: &str) -> Change {
    Change::Remove {
        key: key.to_owned(),
    }
}

#[test]
fn change_set_applies_and_bumps_revision_once() {
    let mut store = ConfigStore::new();
    let rev = store
        .apply(
            0,
            "req-1",
            &[set("net.hostname", "nas"), set("net.dns", "1.1.1.1")],
        )
        .expect("valid change set");
    assert_eq!(rev, 1);
    assert_eq!(store.revision(), 1);
    assert_eq!(store.get("net.hostname"), Some("nas"));
}

#[test]
fn failed_change_set_is_atomic() {
    let mut store = ConfigStore::new();
    store.apply(0, "seed", &[set("a", "1")]).expect("seed");

    let result = store.apply(1, "bad", &[set("b", "2"), set("Bad Key", "3")]);
    assert_eq!(result, Err(ConfigError::InvalidKey("Bad Key".to_owned())));
    assert_eq!(store.get("b"), None, "earlier valid change must not leak");
    assert_eq!(store.revision(), 1);
}

#[test]
fn stale_revision_is_refused_as_state_changed() {
    let mut store = ConfigStore::new();
    store
        .apply(0, "one", &[set("a", "1")])
        .expect("first write");

    let err = store
        .apply(0, "two", &[set("a", "2")])
        .expect_err("writer read revision 0");
    assert_eq!(
        err,
        ConfigError::StateChanged {
            expected: 0,
            actual: 1
        }
    );
    assert_eq!(err.code(), "STATE_CHANGED");
    assert_eq!(store.get("a"), Some("1"));
}

#[test]
fn idempotent_retry_returns_first_result_without_reapplying() {
    let mut store = ConfigStore::new();
    let first = store.apply(0, "retry-1", &[set("a", "1")]).expect("apply");
    // Client retries with the same key after not seeing the response.
    let again = store.apply(0, "retry-1", &[set("a", "1")]).expect("replay");
    assert_eq!(first, again);
    assert_eq!(store.revision(), 1, "replay must not advance the revision");
}

#[test]
fn reusing_idempotency_key_with_different_changes_is_a_conflict() {
    let mut store = ConfigStore::new();
    store.apply(0, "k", &[set("a", "1")]).expect("apply");
    assert_eq!(
        store.apply(1, "k", &[set("a", "2")]),
        Err(ConfigError::IdempotencyConflict)
    );
    assert_eq!(store.get("a"), Some("1"));
}

#[test]
fn invalid_idempotency_key_is_refused() {
    let mut store = ConfigStore::new();
    assert_eq!(
        store.apply(0, "has space", &[set("a", "1")]),
        Err(ConfigError::InvalidIdempotencyKey)
    );
    assert_eq!(
        store.apply(0, "", &[set("a", "1")]),
        Err(ConfigError::InvalidIdempotencyKey)
    );
}

#[test]
fn control_characters_and_oversized_values_are_refused() {
    let mut store = ConfigStore::new();
    assert!(matches!(
        store.apply(0, "c1", &[set("a", "line\nbreak")]),
        Err(ConfigError::InvalidValue(_))
    ));
    let long = "x".repeat(MAX_VALUE_LEN + 1);
    assert!(matches!(
        store.apply(0, "c2", &[set("a", &long)]),
        Err(ConfigError::InvalidValue(_))
    ));
    assert_eq!(store.revision(), 0);
}

#[test]
fn key_count_is_bounded_and_removals_free_space() {
    let mut store = ConfigStore::new();
    let fill: Vec<Change> = (0..MAX_KEYS).map(|i| set(&format!("k{i}"), "v")).collect();
    store.apply(0, "fill", &fill).expect("exactly at the limit");

    assert_eq!(
        store.apply(1, "overflow", &[set("extra", "v")]),
        Err(ConfigError::TooManyKeys { limit: MAX_KEYS })
    );
    // Removing one key in the same set frees room for one new key.
    store
        .apply(1, "swap", &[remove("k0"), set("extra", "v")])
        .expect("net count unchanged");
    assert_eq!(store.get("extra"), Some("v"));
}

#[test]
fn removing_the_same_key_twice_does_not_underflow() {
    let mut store = ConfigStore::new();
    store.apply(0, "seed", &[set("a", "1")]).expect("seed");
    store
        .apply(1, "double", &[remove("a"), remove("a")])
        .expect("second removal is a no-op");
    assert_eq!(store.get("a"), None);
    assert_eq!(store.revision(), 2);
}
