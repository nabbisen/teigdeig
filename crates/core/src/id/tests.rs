use super::{IdError, SiteId, TenantId};
use crate::time::Timestamp;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis).expect("in range")
}

#[test]
fn an_identifier_is_written_with_its_prefix_and_26_characters() {
    let id = TenantId::from_parts(at(0), 0);
    assert_eq!(id.to_string(), "ten_00000000000000000000000000");
    let id = TenantId::from_parts(at(1), 1);
    assert_eq!(id.to_string(), "ten_00000000010000000000000001");
    // The largest value of 128 bits is the largest identifier.
    let largest = "ten_7zzzzzzzzzzzzzzzzzzzzzzzzz";
    assert_eq!(
        TenantId::parse(largest).expect("an identifier").to_string(),
        largest
    );
    // Only 80 bits of the random number are used.
    assert_eq!(
        TenantId::from_parts(at(0), u128::MAX).to_string(),
        "ten_0000000000zzzzzzzzzzzzzzzz"
    );
}

#[test]
fn what_is_written_is_read_back_as_the_same_identifier() {
    for (millis, random) in [(0, 0), (1_798_704_930_250, 0xdead_beef), (5, u128::MAX)] {
        let id = SiteId::from_parts(at(millis), random);
        assert_eq!(SiteId::parse(&id.to_string()), Ok(id));
    }
}

#[test]
fn identifiers_made_later_sort_later() {
    let earlier = TenantId::from_parts(at(1_000), u128::MAX);
    let later = TenantId::from_parts(at(1_001), 0);
    assert!(earlier < later);
    assert!(earlier.to_string() < later.to_string());
}

#[test]
fn only_the_canonical_spelling_is_an_identifier() {
    let good = "ten_01jz3k8m5qx7r2v9w4c6n0p1ad";
    assert!(TenantId::parse(good).is_ok());
    assert_eq!(
        TenantId::parse("sit_01jz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Prefix)
    );
    assert_eq!(
        TenantId::parse("01jz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Prefix)
    );
    assert_eq!(
        TenantId::parse("ten01jz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Prefix)
    );
    assert_eq!(
        TenantId::parse("TEN_01jz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Prefix)
    );
    assert_eq!(
        TenantId::parse("ten_01JZ3K8M5QX7R2V9W4C6N0P1AD"),
        Err(IdError::Character)
    );
    assert_eq!(
        TenantId::parse("ten_01jz3k8m5qx7r2v9w4c6n0p1a"),
        Err(IdError::Length)
    );
    assert_eq!(
        TenantId::parse("ten_01jz3k8m5qx7r2v9w4c6n0p1add"),
        Err(IdError::Length)
    );
    assert_eq!(TenantId::parse("ten_"), Err(IdError::Length));
    assert_eq!(TenantId::parse(""), Err(IdError::Prefix));
    // The letters that Crockford's alphabet leaves out are not accepted as
    // other spellings of digits.
    assert_eq!(
        TenantId::parse("ten_0ijz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Character)
    );
    assert_eq!(
        TenantId::parse("ten_0ljz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Character)
    );
    assert_eq!(
        TenantId::parse("ten_0ojz3k8m5qx7r2v9w4c6n0p1ad"),
        Err(IdError::Character)
    );
    // 26 characters hold 130 bits; a value above 128 bits is refused.
    assert_eq!(
        TenantId::parse("ten_80000000000000000000000000"),
        Err(IdError::Range)
    );
    // Characters that would be several bytes long are not accepted either.
    assert_eq!(
        TenantId::parse("ten_01jz3k8m5qx7r2v9w4c6n0péa"),
        Err(IdError::Character)
    );
}

#[test]
fn an_identifier_is_stored_as_its_spelling_and_checked_when_it_is_read() {
    let id = TenantId::from_parts(at(1_798_704_930_250), 42);
    let json = serde_json::to_string(&id).expect("serializes");
    assert_eq!(json, format!("\"{id}\""));
    assert_eq!(serde_json::from_str::<TenantId>(&json).expect("parses"), id);
    assert!(serde_json::from_str::<SiteId>(&json).is_err());
    assert!(serde_json::from_str::<TenantId>("17").is_err());
}
