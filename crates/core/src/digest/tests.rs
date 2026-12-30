use super::{DigestError, Sha256};

const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn the_digests_of_the_standard_test_vectors_are_right() {
    assert_eq!(Sha256::of(b"").to_string(), EMPTY);
    assert_eq!(Sha256::of(b"abc").to_string(), ABC);
}

#[test]
fn what_is_written_is_read_back_as_the_same_digest() {
    let digest = Sha256::of(b"kanelbolle");
    assert_eq!(Sha256::parse(&digest.to_string()), Ok(digest));
    assert_eq!(Sha256::from_bytes(*digest.as_bytes()), digest);
}

#[test]
fn only_64_hexadecimal_digits_in_lower_case_are_a_digest() {
    assert_eq!(Sha256::parse(""), Err(DigestError::Length));
    assert_eq!(
        Sha256::parse(ABC.strip_suffix('d').expect("ends with d")),
        Err(DigestError::Length)
    );
    assert_eq!(Sha256::parse(&format!("{ABC}0")), Err(DigestError::Length));
    assert_eq!(
        Sha256::parse(&ABC.to_uppercase()),
        Err(DigestError::Character)
    );
    assert_eq!(
        Sha256::parse(&ABC.replace('b', "g")),
        Err(DigestError::Character)
    );
    assert_eq!(
        Sha256::parse(&ABC.replace('b', "/")),
        Err(DigestError::Character)
    );
}
