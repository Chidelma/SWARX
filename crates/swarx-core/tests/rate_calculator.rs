use swarx_core::RateCalculator;

#[test]
fn divides_the_change_by_the_seconds() {
    assert!((RateCalculator::per_second(300, 100, 2.0) - 100.0).abs() < f64::EPSILON);
}

#[test]
fn shows_zero_without_time() {
    assert!(RateCalculator::per_second(300, 100, 0.0).abs() < f64::EPSILON);
}

#[test]
fn shows_zero_when_a_counter_restarts() {
    assert!(RateCalculator::per_second(1, 100, 1.0).abs() < f64::EPSILON);
}
