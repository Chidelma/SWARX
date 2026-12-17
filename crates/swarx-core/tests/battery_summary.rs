use swarx_core::BatterySummary;
use swarx_probe::{BatteryInfo, BatteryState};

#[test]
fn shows_percent_state_and_time() {
    let summary = BatterySummary::from_info(&BatteryInfo::new(
        0.87,
        BatteryState::Discharging,
        Some(150),
    ));
    assert_eq!(summary.percent_text(), "87%");
    assert_eq!(summary.state_text(), "On battery");
    assert_eq!(summary.time_text(), "2 h 30 min");
    assert!((summary.fraction() - 0.87).abs() < f64::EPSILON);
    assert_eq!(
        summary.forecast().map(|forecast| forecast.minutes_left()),
        Some(150)
    );
}

#[test]
fn names_every_state() {
    let text = |state| {
        BatterySummary::from_info(&BatteryInfo::new(1.0, state, None))
            .state_text()
            .to_owned()
    };
    assert_eq!(text(BatteryState::Charging), "Charging");
    assert_eq!(text(BatteryState::Full), "Fully charged");
    assert_eq!(text(BatteryState::NotCharging), "Plugged in, not charging");
}
