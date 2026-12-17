use swarx_core::PercentFormatter;

#[test]
fn shows_a_whole_percent() {
    assert_eq!(PercentFormatter::percent(0.374), "37%");
}

#[test]
fn rounds_half_up() {
    assert_eq!(PercentFormatter::percent(0.375), "38%");
}

#[test]
fn never_shows_more_than_one_hundred() {
    assert_eq!(PercentFormatter::percent(1.2), "100%");
}

#[test]
fn never_shows_less_than_zero() {
    assert_eq!(PercentFormatter::percent(-0.1), "0%");
}

#[test]
fn shows_zero_for_a_value_that_is_not_a_number() {
    assert_eq!(PercentFormatter::percent(f64::NAN), "0%");
}

#[test]
fn keeps_a_fraction_between_zero_and_one() {
    assert!((PercentFormatter::clamp(1.5) - 1.0).abs() < f64::EPSILON);
}
