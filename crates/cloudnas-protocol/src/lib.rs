//! Shared, transport-independent types for CloudNAS management.

use std::fmt;

pub const PROTOCOL_VERSION: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidConfig,
    DeviceProtected,
    StateChanged,
    NotAuthorized,
    ResourceBusy,
    InsufficientMemory,
    VerifyFailed,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidConfig => "INVALID_CONFIG",
            Self::DeviceProtected => "DEVICE_PROTECTED",
            Self::StateChanged => "STATE_CHANGED",
            Self::NotAuthorized => "NOT_AUTHORIZED",
            Self::ResourceBusy => "RESOURCE_BUSY",
            Self::InsufficientMemory => "INSUFFICIENT_MEMORY",
            Self::VerifyFailed => "VERIFY_FAILED",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceId(String);

impl DeviceId {
    /// A logical inventory identifier, never a filesystem path or authorization.
    pub fn new(value: &str) -> Result<Self, ErrorCode> {
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':'))
        {
            return Err(ErrorCode::InvalidConfig);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceRole {
    System,
    Foreign,
    Unknown,
    Available,
    InUse,
    Spare,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_logical_id() {
        assert_eq!(
            DeviceId::new("wwn:123").map(|id| id.as_str().to_owned()),
            Ok("wwn:123".to_owned())
        );
    }

    #[test]
    fn rejects_unsafe_or_invalid_ids() {
        for value in ["", "/dev/sda", "../disk", "a b", "a\n", "диск"] {
            assert_eq!(DeviceId::new(value), Err(ErrorCode::InvalidConfig));
        }
        assert_eq!(
            DeviceId::new(&"a".repeat(129)),
            Err(ErrorCode::InvalidConfig)
        );
    }

    #[test]
    fn error_codes_are_stable() {
        assert_eq!(ErrorCode::DeviceProtected.to_string(), "DEVICE_PROTECTED");
        assert_eq!(ErrorCode::StateChanged.as_str(), "STATE_CHANGED");
    }
}
