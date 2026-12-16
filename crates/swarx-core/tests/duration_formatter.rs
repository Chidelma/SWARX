use swarx_core::DurationFormatter;

#[test]
fn shows_minutes_below_one_hour() {
    assert_eq!(DurationFormatter::minutes(Some(25)), "25 min");
}

#[test]
fn shows_hours_and_minutes() {
    assert_eq!(DurationFormatter::minutes(Some(85)), "1 h 25 min");
}

#[test]
fn shows_dashes_when_unknown() {
    assert_eq!(DurationFormatter::minutes(None), "--");
}
