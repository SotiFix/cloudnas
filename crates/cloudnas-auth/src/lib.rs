//! CORE-01 slice: deny-by-default role policy for management operations.
//!
//! Pure logic. PAM, sessions, peer credentials and sockets are later adapters.
//! Every mutating action needs a role that grants it and a fresh authentication.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Administrator,
    StorageOperator,
    BackupOperator,
    ReadOnlyAuditor,
    NormalUser,
}

impl Role {
    /// Parses a role name. Unknown names return `None`, and callers must deny.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "administrator" => Some(Self::Administrator),
            "storage-operator" => Some(Self::StorageOperator),
            "backup-operator" => Some(Self::BackupOperator),
            "read-only-auditor" => Some(Self::ReadOnlyAuditor),
            "normal-user" => Some(Self::NormalUser),
            _ => None,
        }
    }

    pub fn allows(self, action: Action) -> bool {
        use Action::*;
        match self {
            Self::Administrator => true,
            Self::StorageOperator => matches!(
                action,
                ReadInventory | ReadJobs | PlanStorage | ApplyStorage
            ),
            Self::BackupOperator => matches!(action, ReadInventory | ReadJobs | ManageBackup),
            Self::ReadOnlyAuditor => matches!(action, ReadInventory | ReadJobs | ReadAudit),
            Self::NormalUser => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ReadInventory,
    ReadJobs,
    ReadAudit,
    PlanStorage,
    ApplyStorage,
    ManageBackup,
    ManageNetwork,
    ManageUsers,
    RequestPower,
}

impl Action {
    pub fn is_mutating(self) -> bool {
        !matches!(self, Self::ReadInventory | Self::ReadJobs | Self::ReadAudit)
    }
}

/// Authenticated session as seen by the management agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub principal: String,
    pub role: Role,
    /// True only when the user re-authenticated for this request.
    pub fresh_auth: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    /// Role does not grant the action (maps to NOT_AUTHORIZED).
    NotAuthorized,
    /// Mutation attempted without fresh authentication (maps to REAUTH_REQUIRED).
    ReauthenticationRequired,
}

impl Denial {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotAuthorized => "NOT_AUTHORIZED",
            Self::ReauthenticationRequired => "REAUTH_REQUIRED",
        }
    }
}

pub fn authorize(session: &Session, action: Action) -> Result<(), Denial> {
    if !session.role.allows(action) {
        return Err(Denial::NotAuthorized);
    }
    if action.is_mutating() && !session.fresh_auth {
        return Err(Denial::ReauthenticationRequired);
    }
    Ok(())
}
