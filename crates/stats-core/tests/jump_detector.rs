use stats_core::JumpDetector;

#[test]
fn does_not_flash_on_the_first_value() {
    assert!(!JumpDetector::new().next(0.9));
}

#[test]
fn flashes_when_the_value_rises_by_a_quarter_or_more() {
    let mut detector = JumpDetector::new();
    detector.next(0.1);
    assert!(detector.next(0.4));
    assert!(!detector.next(0.5));
}

#[test]
fn does_not_flash_when_the_value_falls() {
    let mut detector = JumpDetector::new();
    detector.next(0.9);
    assert!(!detector.next(0.1));
}
