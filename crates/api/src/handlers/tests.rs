use serde_json::Value;
use teigdeig_app::publishing::RequestedPublication;
use teigdeig_app::tenant_data::PublicationRecord;
use teigdeig_core::digest::Sha256;
use teigdeig_core::id::{PrincipalId, PublicationId, ReleaseId, SiteId, TenantId};
use teigdeig_core::publication::{
    FailureCause, FailureCode, IdempotencyKey, PublicationKind, PublicationState,
};
use teigdeig_core::time::Timestamp;

use super::requested;
use crate::http::ApiResponse;

const TENANT: &str = "ten_00000000000000000000000001";
const PUBLICATION: &str = "pub_00000000000000000000000007";

fn publication(state: PublicationState, failure: Option<(FailureCode, &str)>) -> PublicationRecord {
    let at = Timestamp::EPOCH;
    PublicationRecord {
        id: PublicationId::from_parts(at, 7),
        site: SiteId::from_parts(at, 2),
        kind: PublicationKind::Publish,
        state,
        key: IdempotencyKey::parse("first").unwrap(),
        release: ReleaseId::from_parts(at, 3),
        manifest: Some((Sha256::of(b"manifest"), 8)),
        failure: failure.map(|(code, detail)| (code, detail.to_owned())),
        requested_by: PrincipalId::from_parts(at, 4),
        requested_at: at,
        updated_at: at,
    }
}

fn answer(publication: PublicationRecord, made: bool) -> (ApiResponse, Value) {
    let tenant = TenantId::from_parts(Timestamp::EPOCH, 1);
    let response = match requested(tenant, &RequestedPublication { publication, made }) {
        Ok(response) => response,
        Err(problem) => problem.into_response(),
    };
    let json = serde_json::from_slice(&response.body).unwrap();
    (response, json)
}

#[test]
fn only_a_publication_that_is_published_is_a_success() {
    // The request made the publication: it is new, and has an address.
    let (response, json) = answer(publication(PublicationState::Published, None), true);
    assert_eq!(response.status, 201);
    assert_eq!(
        response.header("location"),
        Some(format!("/v0/tenants/{TENANT}/publications/{PUBLICATION}").as_str())
    );
    assert_eq!(json["state"], "published");
    assert_eq!(json["id"], PUBLICATION);

    // The request found the publication: nothing is new.
    let (response, json) = answer(publication(PublicationState::Published, None), false);
    assert_eq!(response.status, 200);
    assert_eq!(response.header("location"), None);
    assert_eq!(json["state"], "published");
}

#[test]
fn a_publication_that_failed_is_a_refusal_whose_status_says_who_can_mend_it() {
    for code in FailureCode::ALL {
        for made in [true, false] {
            let (response, json) = answer(
                publication(PublicationState::Failed, Some((code, "what was found"))),
                made,
            );
            let expected = match code.cause() {
                FailureCause::Content => 422,
                FailureCause::GivenUp => 409,
                FailureCause::Platform => 500,
            };
            assert_eq!(response.status, expected, "{code:?}");
            assert_eq!(json["type"], "urn:teigdeig:problem:publication-failed");
            assert_eq!(json["status"], expected);
            // The publication is in the answer, with its failure in the
            // one place where a publication has it.
            assert_eq!(json["publication"]["id"], PUBLICATION);
            assert_eq!(json["publication"]["state"], "failed");
            assert_eq!(json["publication"]["finished"], true);
            assert_eq!(json["publication"]["failure"]["code"], code.name());
            assert_eq!(json["publication"]["failure"]["detail"], "what was found");
            assert_eq!(json.get("failure"), None);
            // Nobody is asked to try the same request again: it would find
            // the same publication.
            assert_eq!(response.header("retry-after"), None);
            // What the operator has to look at is in the operator's log.
            let logged = response.log.as_deref().unwrap_or_default();
            if code.cause() == FailureCause::Platform {
                assert!(logged.contains(PUBLICATION), "{logged}");
                assert!(logged.contains(code.name()), "{logged}");
                assert!(logged.contains("what was found"), "{logged}");
            } else {
                assert_eq!(response.log, None, "{code:?}");
            }
        }
    }
}

#[test]
fn a_publication_that_is_not_finished_asks_for_the_same_request_again() {
    for state in PublicationState::ALL {
        if state.is_final() {
            continue;
        }
        for made in [true, false] {
            let (response, json) = answer(publication(state, None), made);
            assert_eq!(response.status, 503, "{state:?}");
            assert_eq!(
                json["type"],
                "urn:teigdeig:problem:publication-not-finished"
            );
            assert_eq!(response.header("retry-after"), Some("1"));
            assert_eq!(json["publication"]["id"], PUBLICATION);
            assert_eq!(json["publication"]["state"], state.name());
            assert_eq!(json["publication"]["finished"], false);
            assert!(
                json["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("same Idempotency-Key"))
            );
        }
    }
}

#[test]
fn a_failure_without_a_reason_is_a_defect_and_not_a_success() {
    let (response, json) = answer(publication(PublicationState::Failed, None), true);
    assert_eq!(response.status, 500);
    assert_eq!(json["type"], "urn:teigdeig:problem:internal");
    assert!(response.log.is_some());
}
