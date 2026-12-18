//! CORE-01 slice 2: transactional configuration store, in memory.
//!
//! A change set is validated in full before anything is applied, so a failed
//! transaction leaves the store unchanged. Writers pass the revision they read
//! (optimistic concurrency), and an idempotency key makes retries safe.
//! Durable storage (SQLite, fsync ordering) is a later adapter.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

pub const MAX_KEYS: usize = 256;
pub const MAX_VALUE_LEN: usize = 512;
pub const MAX_KEY_LEN: usize = 64;
pub const MAX_IDEMPOTENCY_RECORDS: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Set { key: String, value: String },
    Remove { key: String },
}

impl Change {
    fn key(&self) -> &str {
        match self {
            Self::Set { key, .. } | Self::Remove { key } => key,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// Writer's revision is stale (maps to STATE_CHANGED).
    StateChanged {
        expected: u64,
        actual: u64,
    },
    InvalidKey(String),
    InvalidValue(String),
    TooManyKeys {
        limit: usize,
    },
    /// Same idempotency key reused with a different change set.
    IdempotencyConflict,
    InvalidIdempotencyKey,
}

impl ConfigError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::StateChanged { .. } => "STATE_CHANGED",
            _ => "INVALID_CONFIG",
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StateChanged { expected, actual } => {
                write!(f, "revision {expected} is stale; current is {actual}")
            }
            Self::InvalidKey(key) => write!(f, "invalid configuration key {key:?}"),
            Self::InvalidValue(key) => write!(f, "invalid value for {key:?}"),
            Self::TooManyKeys { limit } => write!(f, "more than {limit} keys"),
            Self::IdempotencyConflict => {
                f.write_str("idempotency key reused with different changes")
            }
            Self::InvalidIdempotencyKey => f.write_str("idempotency key is invalid"),
        }
    }
}

impl std::error::Error for ConfigError {}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY_LEN
        && key.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
        })
}

fn valid_value(value: &str) -> bool {
    value.len() <= MAX_VALUE_LEN && value.chars().all(|c| !c.is_control())
}

/// Canonical text of a change set, used to detect idempotency-key reuse.
fn fingerprint(changes: &[Change]) -> String {
    changes
        .iter()
        .map(|change| match change {
            Change::Set { key, value } => format!("S{key}\u{1f}{value}"),
            Change::Remove { key } => format!("R{key}"),
        })
        .collect::<Vec<_>>()
        .join("\u{1e}")
}

#[derive(Debug)]
pub struct ConfigStore {
    revision: u64,
    values: BTreeMap<String, String>,
    idempotency: VecDeque<(String, String, u64)>,
}

impl Default for ConfigStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigStore {
    pub fn new() -> Self {
        Self {
            revision: 0,
            values: BTreeMap::new(),
            idempotency: VecDeque::new(),
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Applies the whole change set or nothing. Returns the resulting revision.
    /// A repeated idempotency key with the same changes returns the first result
    /// without applying again.
    pub fn apply(
        &mut self,
        expected_revision: u64,
        idempotency_key: &str,
        changes: &[Change],
    ) -> Result<u64, ConfigError> {
        if !valid_key(idempotency_key) {
            return Err(ConfigError::InvalidIdempotencyKey);
        }
        let print = fingerprint(changes);
        if let Some((_, recorded_print, revision)) = self
            .idempotency
            .iter()
            .find(|(key, _, _)| key == idempotency_key)
        {
            return if *recorded_print == print {
                Ok(*revision)
            } else {
                Err(ConfigError::IdempotencyConflict)
            };
        }

        if expected_revision != self.revision {
            return Err(ConfigError::StateChanged {
                expected: expected_revision,
                actual: self.revision,
            });
        }
        self.validate(changes)?;

        for change in changes {
            match change {
                Change::Set { key, value } => {
                    self.values.insert(key.clone(), value.clone());
                }
                Change::Remove { key } => {
                    self.values.remove(key);
                }
            }
        }
        self.revision += 1;
        self.idempotency
            .push_back((idempotency_key.to_owned(), print, self.revision));
        if self.idempotency.len() > MAX_IDEMPOTENCY_RECORDS {
            self.idempotency.pop_front();
        }
        Ok(self.revision)
    }

    fn validate(&self, changes: &[Change]) -> Result<(), ConfigError> {
        // Final presence of each touched key after the whole change set.
        let mut present: BTreeMap<&str, bool> = BTreeMap::new();
        for change in changes {
            let key = change.key();
            if !valid_key(key) {
                return Err(ConfigError::InvalidKey(key.to_owned()));
            }
            match change {
                Change::Set { key, value } => {
                    if !valid_value(value) {
                        return Err(ConfigError::InvalidValue(key.clone()));
                    }
                    present.insert(key.as_str(), true);
                }
                Change::Remove { key } => {
                    present.insert(key.as_str(), false);
                }
            }
        }
        let mut projected = self.values.len();
        for (key, now_present) in &present {
            match (self.values.contains_key(*key), now_present) {
                (false, true) => projected += 1,
                (true, false) => projected -= 1,
                _ => {}
            }
        }
        if projected > MAX_KEYS {
            return Err(ConfigError::TooManyKeys { limit: MAX_KEYS });
        }
        Ok(())
    }
}
