//! CORE-01 slice 2: request envelope for the privileged agent socket.
//!
//! Pure parsing and checks. No socket, no SO_PEERCRED call here: the caller reads
//! peer credentials and passes them in. The wire format is a strict line format,
//! chosen to avoid a JSON dependency in this slice.
//!
//! Frame layout (LF-separated, exactly these four keys, in this order):
//! `version=1`, `request_id=<id>`, `operation=<name>`, `end=1`

use std::collections::VecDeque;
use std::fmt;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 4096;
pub const MAX_REQUEST_ID_LEN: usize = 64;
pub const MAX_REPLAY_RECORDS: usize = 4096;

/// Operation allowlist. Anything else is refused; there is no generic exec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Health,
    Inventory,
    GetNetwork,
    StageNetwork,
    ConfirmNetwork,
    RequestPower,
    PlanStorage,
    ApplyStorage,
}

impl Operation {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Health" => Some(Self::Health),
            "Inventory" => Some(Self::Inventory),
            "GetNetwork" => Some(Self::GetNetwork),
            "StageNetwork" => Some(Self::StageNetwork),
            "ConfirmNetwork" => Some(Self::ConfirmNetwork),
            "RequestPower" => Some(Self::RequestPower),
            "PlanStorage" => Some(Self::PlanStorage),
            "ApplyStorage" => Some(Self::ApplyStorage),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub request_id: String,
    pub operation: Operation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameError {
    TooLarge { limit: usize },
    NotUtf8,
    Malformed,
    UnsupportedVersion(u32),
    InvalidRequestId,
    UnknownOperation,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(f, "frame exceeds {limit} bytes"),
            Self::NotUtf8 => f.write_str("frame is not UTF-8"),
            Self::Malformed => f.write_str("frame does not match the expected layout"),
            Self::UnsupportedVersion(v) => write!(f, "protocol version {v} is not supported"),
            Self::InvalidRequestId => f.write_str("request id is invalid"),
            Self::UnknownOperation => f.write_str("operation is not on the allowlist"),
        }
    }
}

impl std::error::Error for FrameError {}

fn valid_request_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_REQUEST_ID_LEN
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Parses one frame. Size is checked before any other work.
pub fn parse_frame(bytes: &[u8]) -> Result<Request, FrameError> {
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(FrameError::TooLarge {
            limit: MAX_FRAME_BYTES,
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| FrameError::NotUtf8)?;
    let lines: Vec<&str> = text
        .strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .collect();
    let [version_line, id_line, op_line, end_line] = lines.as_slice() else {
        return Err(FrameError::Malformed);
    };

    let version = version_line
        .strip_prefix("version=")
        .ok_or(FrameError::Malformed)?
        .parse::<u32>()
        .map_err(|_| FrameError::Malformed)?;
    if version != PROTOCOL_VERSION {
        return Err(FrameError::UnsupportedVersion(version));
    }

    let request_id = id_line
        .strip_prefix("request_id=")
        .ok_or(FrameError::Malformed)?;
    if !valid_request_id(request_id) {
        return Err(FrameError::InvalidRequestId);
    }

    let operation_name = op_line
        .strip_prefix("operation=")
        .ok_or(FrameError::Malformed)?;
    let operation = Operation::parse(operation_name).ok_or(FrameError::UnknownOperation)?;

    if *end_line != "end=1" {
        return Err(FrameError::Malformed);
    }

    Ok(Request {
        request_id: request_id.to_owned(),
        operation,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerCred {
    pub uid: u32,
    pub gid: u32,
    pub pid: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerDenial {
    /// Missing or impossible credentials (for example pid 0).
    Unknown,
    /// UID is not on the configured agent allowlist. Root is not implicitly trusted.
    NotAllowed,
}

/// Checks the peer against an explicit allowlist. Root has no special standing.
pub fn check_peer(cred: PeerCred, allowed_uids: &[u32]) -> Result<(), PeerDenial> {
    if cred.pid == 0 {
        return Err(PeerDenial::Unknown);
    }
    if allowed_uids.contains(&cred.uid) {
        Ok(())
    } else {
        Err(PeerDenial::NotAllowed)
    }
}

/// Bounded replay ledger: a request id may be used once within the retained window.
#[derive(Debug)]
pub struct ReplayLedger {
    seen: VecDeque<String>,
}

impl Default for ReplayLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl ReplayLedger {
    pub fn new() -> Self {
        Self {
            seen: VecDeque::new(),
        }
    }

    /// Returns false when the id was already accepted within the window.
    pub fn accept(&mut self, request_id: &str) -> bool {
        if self.seen.iter().any(|id| id == request_id) {
            return false;
        }
        self.seen.push_back(request_id.to_owned());
        if self.seen.len() > MAX_REPLAY_RECORDS {
            self.seen.pop_front();
        }
        true
    }
}
