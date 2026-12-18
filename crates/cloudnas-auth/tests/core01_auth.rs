//! CORE-01 policy tests: deny by default, read-only auditor cannot mutate, and
//! mutations need fresh authentication (T-038 slice).

use cloudnas_auth::{authorize, Action, Denial, Role, Session};

fn session(role: Role, fresh_auth: bool) -> Session {
    Session {
        principal: "fixture-user".to_owned(),
        role,
        fresh_auth,
    }
}

const ALL_ACTIONS: [Action; 9] = [
    Action::ReadInventory,
    Action::ReadJobs,
    Action::ReadAudit,
    Action::PlanStorage,
    Action::ApplyStorage,
    Action::ManageBackup,
    Action::ManageNetwork,
    Action::ManageUsers,
    Action::RequestPower,
];

#[test]
fn unknown_role_names_are_refused() {
    assert_eq!(Role::parse("root"), None);
    assert_eq!(Role::parse(""), None);
    assert_eq!(Role::parse("Administrator"), None);
    assert_eq!(Role::parse("administrator"), Some(Role::Administrator));
}

#[test]
fn normal_user_is_denied_every_management_action() {
    for action in ALL_ACTIONS {
        assert_eq!(
            authorize(&session(Role::NormalUser, true), action),
            Err(Denial::NotAuthorized),
            "{action:?}"
        );
    }
}

#[test]
fn read_only_auditor_cannot_mutate_even_with_fresh_auth() {
    for action in ALL_ACTIONS {
        let result = authorize(&session(Role::ReadOnlyAuditor, true), action);
        let expected_read = matches!(
            action,
            Action::ReadInventory | Action::ReadJobs | Action::ReadAudit
        );
        assert_eq!(result.is_ok(), expected_read, "{action:?}");
    }
}

#[test]
fn storage_operator_cannot_manage_users_or_network() {
    let operator = session(Role::StorageOperator, true);
    assert!(authorize(&operator, Action::ApplyStorage).is_ok());
    assert_eq!(
        authorize(&operator, Action::ManageUsers),
        Err(Denial::NotAuthorized)
    );
    assert_eq!(
        authorize(&operator, Action::ManageNetwork),
        Err(Denial::NotAuthorized)
    );
    assert_eq!(
        authorize(&operator, Action::ManageBackup),
        Err(Denial::NotAuthorized)
    );
}

#[test]
fn mutation_without_fresh_authentication_requires_reauth() {
    let admin = session(Role::Administrator, false);
    assert_eq!(
        authorize(&admin, Action::ApplyStorage),
        Err(Denial::ReauthenticationRequired)
    );
    assert_eq!(Denial::ReauthenticationRequired.code(), "REAUTH_REQUIRED");
    assert_eq!(Denial::NotAuthorized.code(), "NOT_AUTHORIZED");
    // Reads do not need fresh authentication.
    assert!(authorize(&admin, Action::ReadInventory).is_ok());
}

#[test]
fn administrator_with_fresh_auth_may_do_everything() {
    let admin = session(Role::Administrator, true);
    for action in ALL_ACTIONS {
        assert!(authorize(&admin, action).is_ok(), "{action:?}");
    }
}
