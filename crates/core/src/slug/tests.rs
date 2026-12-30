use super::{Slug, SlugError};

#[test]
fn letters_digits_and_single_hyphens_make_a_slug() {
    for good in [
        "a",
        "kanelbolle",
        "spring-2027",
        "a-b-c",
        "0",
        &"x".repeat(63),
    ] {
        assert_eq!(Slug::parse(good).expect("a slug").as_str(), good);
    }
}

#[test]
fn nothing_is_repaired() {
    assert_eq!(Slug::parse(""), Err(SlugError::Empty));
    assert_eq!(Slug::parse(&"x".repeat(64)), Err(SlugError::TooLong));
    assert_eq!(Slug::parse("Kanelbolle"), Err(SlugError::Character));
    assert_eq!(Slug::parse("kanel bolle"), Err(SlugError::Character));
    assert_eq!(Slug::parse("kanel_bolle"), Err(SlugError::Character));
    assert_eq!(Slug::parse("kanel.bolle"), Err(SlugError::Character));
    assert_eq!(Slug::parse("kanel/bolle"), Err(SlugError::Character));
    assert_eq!(Slug::parse("smørbrød"), Err(SlugError::Character));
    assert_eq!(Slug::parse("-kanelbolle"), Err(SlugError::Hyphen));
    assert_eq!(Slug::parse("kanelbolle-"), Err(SlugError::Hyphen));
    assert_eq!(Slug::parse("kanel--bolle"), Err(SlugError::Hyphen));
    assert_eq!(Slug::parse("-"), Err(SlugError::Hyphen));
}

#[test]
fn a_slug_is_checked_when_it_is_read_from_json() {
    assert_eq!(
        serde_json::from_str::<Slug>("\"kanelbolle\"")
            .expect("parses")
            .as_str(),
        "kanelbolle"
    );
    assert!(serde_json::from_str::<Slug>("\"../etc\"").is_err());
    assert!(serde_json::from_str::<Slug>("7").is_err());
}
