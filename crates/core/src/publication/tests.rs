use super::{FailureCode, IdempotencyKey, PublicationKind, PublicationState};

fn path(kind: PublicationKind) -> Vec<PublicationState> {
    let mut states = vec![PublicationState::Requested];
    while let Some(next) = states.last().expect("not empty").next(kind) {
        assert!(states.len() < 20, "the states of {kind:?} do not end");
        states.push(next);
    }
    states
}

#[test]
fn a_publish_passes_every_step_in_order_and_ends_published() {
    use PublicationState as S;
    assert_eq!(
        path(PublicationKind::Publish),
        [
            S::Requested,
            S::Validating,
            S::Building,
            S::Uploading,
            S::Verifying,
            S::Activating,
            S::Published
        ]
    );
}

#[test]
fn a_reactivation_builds_nothing_and_still_verifies_before_it_activates() {
    use PublicationState as S;
    assert_eq!(
        path(PublicationKind::Reactivate),
        [S::Requested, S::Verifying, S::Activating, S::Published]
    );
}

#[test]
fn a_publication_only_moves_forward_and_final_states_have_no_successor() {
    for kind in [PublicationKind::Publish, PublicationKind::Reactivate] {
        for state in PublicationState::ALL {
            match state.next(kind) {
                Some(next) => {
                    assert!(next > state, "{state} → {next}");
                    assert!(!state.is_final());
                    assert_ne!(next, PublicationState::Failed);
                }
                None => assert!(state.is_final(), "{state}"),
            }
        }
    }
}

#[test]
fn activation_is_never_reached_without_verification() {
    for kind in [PublicationKind::Publish, PublicationKind::Reactivate] {
        for state in PublicationState::ALL {
            if state.next(kind) == Some(PublicationState::Activating) {
                assert_eq!(state, PublicationState::Verifying);
            }
        }
    }
}

#[test]
fn a_publication_can_fail_only_before_it_is_activated() {
    for state in PublicationState::ALL {
        let before_activation = state < PublicationState::Activating;
        assert_eq!(state.can_fail(), before_activation, "{state}");
        assert!(!(state.can_fail() && state.is_final()), "{state}");
    }
    assert!(!PublicationState::Activating.can_fail());
    assert!(!PublicationState::Activating.is_final());
}

#[test]
fn every_failure_says_who_can_do_something_about_it() {
    use super::FailureCause as C;
    let expected = [
        (FailureCode::InvalidContent, C::Content),
        (FailureCode::TooManyDocuments, C::Content),
        (FailureCode::ReleaseTooLarge, C::Content),
        (FailureCode::Abandoned, C::GivenUp),
        (FailureCode::ReleaseNotFound, C::Platform),
        (FailureCode::IntegrityMismatch, C::Platform),
        (FailureCode::NotDeterministic, C::Platform),
    ];
    assert_eq!(expected.len(), FailureCode::ALL.len());
    for (code, cause) in expected {
        assert_eq!(code.cause(), cause, "{}", code.name());
    }
}

#[test]
fn names_are_unique_and_read_back() {
    for state in PublicationState::ALL {
        assert_eq!(PublicationState::parse(state.name()), Some(state));
    }
    for code in FailureCode::ALL {
        assert_eq!(FailureCode::parse(code.name()), Some(code));
    }
    for kind in [PublicationKind::Publish, PublicationKind::Reactivate] {
        assert_eq!(PublicationKind::parse(kind.name()), Some(kind));
    }
    assert_eq!(PublicationState::parse("Published"), None);
    assert_eq!(PublicationState::parse(""), None);
    assert_eq!(PublicationKind::parse("rollback"), None);
    assert_eq!(FailureCode::parse("unknown"), None);
}

#[test]
fn an_idempotency_key_is_short_and_plain() {
    for good in ["a", "publish-2027-01-05_1", &"k".repeat(64), "A1b2"] {
        assert_eq!(IdempotencyKey::parse(good).expect("a key").as_str(), good);
    }
    for bad in [
        "",
        &"k".repeat(65),
        "with space",
        "semi;colon",
        "nøkkel",
        "a/b",
        "a\n",
    ] {
        assert!(IdempotencyKey::parse(bad).is_err(), "{bad:?}");
    }
}
