use swarx_core::{FractionHistory, GraphPoint};

#[test]
fn keeps_the_latest_sixty_values() {
    let mut history = FractionHistory::new();
    for index in 0..70 {
        history.push(f64::from(index) / 100.0);
    }
    let values = history.values();
    assert_eq!(values.len(), FractionHistory::CAPACITY);
    assert!((values[0] - 0.1).abs() < 1e-9);
    assert!((values[59] - 0.69).abs() < 1e-9);
}

#[test]
fn keeps_values_between_zero_and_one() {
    let mut history = FractionHistory::new();
    history.push(1.5);
    history.push(-1.0);
    assert_eq!(history.values(), vec![1.0, 0.0]);
}

#[test]
fn draws_nothing_before_the_first_value() {
    assert!(FractionHistory::new().area_points(59.0, 10.0).is_empty());
}

#[test]
fn draws_the_newest_value_at_the_right_edge() {
    let mut history = FractionHistory::new();
    history.push(0.5);
    history.push(1.0);
    assert_eq!(
        history.area_points(59.0, 10.0),
        vec![
            GraphPoint::new(58.0, 10.0),
            GraphPoint::new(58.0, 5.0),
            GraphPoint::new(59.0, 0.0),
            GraphPoint::new(59.0, 10.0),
        ]
    );
}
