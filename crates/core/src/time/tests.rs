use super::Timestamp;

fn written(millis: i64) -> String {
    Timestamp::from_millis(millis)
        .expect("in range")
        .to_string()
}

#[test]
fn the_epoch_is_written_as_the_first_instant_of_1970() {
    assert_eq!(written(0), "1970-01-01T00:00:00.000Z");
}

#[test]
fn known_instants_are_written_as_rfc_3339() {
    assert_eq!(written(951_782_400_000), "2000-02-29T00:00:00.000Z");
    assert_eq!(written(1_798_704_930_250), "2026-12-31T08:15:30.250Z");
    assert_eq!(written(1_709_251_199_999), "2024-02-29T23:59:59.999Z");
    assert_eq!(written(4_102_444_800_000), "2100-01-01T00:00:00.000Z");
}

#[test]
fn the_range_ends_with_the_last_instant_of_the_year_9999() {
    assert_eq!(written(Timestamp::MAX_MILLIS), "9999-12-31T23:59:59.999Z");
    assert!(Timestamp::from_millis(Timestamp::MAX_MILLIS + 1).is_none());
    assert!(Timestamp::from_millis(-1).is_none());
}

#[test]
fn a_time_is_stored_as_a_number_and_checked_when_it_is_read() {
    let time = Timestamp::from_millis(1_798_704_930_250).expect("in range");
    assert_eq!(
        serde_json::to_string(&time).expect("serializes"),
        "1798704930250"
    );
    assert_eq!(
        serde_json::from_str::<Timestamp>("1798704930250").expect("parses"),
        time
    );
    assert!(serde_json::from_str::<Timestamp>("-5").is_err());
    assert!(serde_json::from_str::<Timestamp>("\"2026-12-31\"").is_err());
}

fn month_length(year: i64, month: i64) -> i64 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[test]
fn every_day_of_four_centuries_follows_the_day_before() {
    // 146,097 days are one full cycle of the calendar. Counting the calendar
    // forward by hand must give the date that is written for each day.
    let (mut year, mut month, mut day) = (1970_i64, 1_i64, 1_i64);
    for number in 0..=146_097_i64 {
        let expected = format!("{year:04}-{month:02}-{day:02}T00:00:00.000Z");
        assert_eq!(written(number * 86_400_000), expected);
        day += 1;
        if day > month_length(year, month) {
            day = 1;
            month += 1;
        }
        if month > 12 {
            month = 1;
            year += 1;
        }
    }
    assert_eq!((year, month, day), (2370, 1, 2));
}
