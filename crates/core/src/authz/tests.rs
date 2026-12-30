use super::{Membership, Permission, Refusal, Role, TenantState, authorize, authorize_operator};
use crate::id::{PrincipalId, TenantId};
use crate::time::Timestamp;

fn tenant(n: u128) -> TenantId {
    TenantId::from_parts(Timestamp::EPOCH, n)
}

fn principal(n: u128) -> PrincipalId {
    PrincipalId::from_parts(Timestamp::EPOCH, n)
}

/// The table of decision record 0010, written out a second time. A change
/// to the roles has to be made here as well, on purpose.
fn expected(role: Role, permission: Permission) -> bool {
    use Permission as P;
    match role {
        Role::Owner => true,
        Role::Editor => {
            matches!(
                permission,
                P::TenantRead | P::ContentRead | P::ContentWrite | P::PublicationRead
            )
        }
        Role::Publisher => matches!(
            permission,
            P::TenantRead
                | P::ContentRead
                | P::ContentMarkReady
                | P::PublicationRead
                | P::PublicationRequest
        ),
        Role::Viewer => {
            matches!(
                permission,
                P::TenantRead | P::ContentRead | P::PublicationRead
            )
        }
    }
}

#[test]
fn every_role_has_exactly_the_permissions_of_the_table() {
    for role in Role::ALL {
        for permission in Permission::ALL {
            assert_eq!(
                role.allows(permission),
                expected(role, permission),
                "{role} {permission}"
            );
        }
    }
}

#[test]
fn only_the_owner_manages_members_and_nobody_but_owner_and_publisher_publishes() {
    for role in Role::ALL {
        assert_eq!(role.allows(Permission::MembersManage), role == Role::Owner);
        assert_eq!(
            role.allows(Permission::PublicationRequest),
            matches!(role, Role::Owner | Role::Publisher)
        );
    }
    // Writing and deciding what is published are separate duties.
    assert!(!Role::Editor.allows(Permission::ContentMarkReady));
    assert!(!Role::Publisher.allows(Permission::ContentWrite));
}

#[test]
fn names_are_unique_and_read_back() {
    for role in Role::ALL {
        assert_eq!(Role::parse(role.name()), Some(role));
    }
    assert_eq!(Role::parse("Owner"), None);
    assert_eq!(Role::parse("admin"), None);
    assert_eq!(Role::parse(""), None);
    let mut names: Vec<_> = Permission::ALL
        .iter()
        .map(|permission| permission.name())
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), Permission::ALL.len());
    assert_eq!(TenantState::parse("active"), Some(TenantState::Active));
    assert_eq!(
        TenantState::parse("suspended"),
        Some(TenantState::Suspended)
    );
    assert_eq!(TenantState::parse("deleted"), None);
}

#[test]
fn without_a_membership_there_is_no_access() {
    assert_eq!(
        authorize(tenant(1), TenantState::Active, principal(1), None),
        Err(Refusal::NotFound)
    );
}

#[test]
fn a_membership_of_another_tenant_or_principal_is_no_membership() {
    let of_other_tenant = Membership {
        tenant: tenant(2),
        principal: principal(1),
        role: Role::Owner,
    };
    assert_eq!(
        authorize(
            tenant(1),
            TenantState::Active,
            principal(1),
            Some(of_other_tenant)
        ),
        Err(Refusal::NotFound)
    );
    let of_other_principal = Membership {
        tenant: tenant(1),
        principal: principal(2),
        role: Role::Owner,
    };
    assert_eq!(
        authorize(
            tenant(1),
            TenantState::Active,
            principal(1),
            Some(of_other_principal)
        ),
        Err(Refusal::NotFound)
    );
}

#[test]
fn a_member_gets_what_the_role_has_and_is_told_what_it_lacks() {
    let membership = Membership {
        tenant: tenant(1),
        principal: principal(1),
        role: Role::Editor,
    };
    let access = authorize(
        tenant(1),
        TenantState::Active,
        principal(1),
        Some(membership),
    )
    .expect("a member");
    assert_eq!(access.tenant(), tenant(1));
    assert_eq!(access.principal(), principal(1));
    assert_eq!(access.role(), Role::Editor);
    assert_eq!(access.require(Permission::ContentWrite), Ok(()));
    assert_eq!(
        access.require(Permission::PublicationRequest),
        Err(Refusal::Forbidden(Permission::PublicationRequest))
    );
}

#[test]
fn a_suspended_tenant_can_be_read_and_cannot_be_changed() {
    let membership = Membership {
        tenant: tenant(1),
        principal: principal(1),
        role: Role::Owner,
    };
    let access = authorize(
        tenant(1),
        TenantState::Suspended,
        principal(1),
        Some(membership),
    )
    .expect("a member");
    for permission in Permission::ALL {
        let expected = if permission.changes_state() {
            Err(Refusal::Suspended)
        } else {
            Ok(())
        };
        assert_eq!(access.require(permission), expected, "{permission}");
    }
    // A missing permission is reported before the suspension: a viewer
    // learns nothing new from the state of the tenant.
    let viewer = Membership {
        tenant: tenant(1),
        principal: principal(1),
        role: Role::Viewer,
    };
    let access = authorize(
        tenant(1),
        TenantState::Suspended,
        principal(1),
        Some(viewer),
    )
    .expect("a member");
    assert_eq!(
        access.require(Permission::ContentWrite),
        Err(Refusal::Forbidden(Permission::ContentWrite))
    );
}

#[test]
fn the_permissions_that_can_be_used_are_those_that_are_not_refused() {
    for role in Role::ALL {
        for state in [TenantState::Active, TenantState::Suspended] {
            let member = Membership {
                tenant: tenant(1),
                principal: principal(1),
                role,
            };
            let access = authorize(tenant(1), state, principal(1), Some(member)).expect("a member");
            let usable: Vec<_> = access.permissions().collect();
            for permission in Permission::ALL {
                assert_eq!(
                    usable.contains(&permission),
                    access.require(permission).is_ok(),
                    "{role} {state:?} {permission}"
                );
            }
            if state == TenantState::Suspended {
                assert!(usable.iter().all(|permission| !permission.changes_state()));
            } else {
                assert_eq!(usable, role.permissions());
            }
        }
    }
}

#[test]
fn only_the_configured_principal_is_the_operator() {
    assert_eq!(
        authorize_operator(principal(1), Some(principal(1))).map(|access| access.principal()),
        Ok(principal(1))
    );
    assert_eq!(
        authorize_operator(principal(2), Some(principal(1))),
        Err(Refusal::NotFound)
    );
    assert_eq!(
        authorize_operator(principal(1), None),
        Err(Refusal::NotFound)
    );
}
