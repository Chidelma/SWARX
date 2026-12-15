use stats_probe::{BatteryState, SupplyLevels};

fn levels(now: &str, full: &str, rate: &str) -> SupplyLevels {
    SupplyLevels::parse(now, full, rate).expect("the levels should parse")
}

#[test]
fn estimates_minutes_until_empty() {
    let levels = levels("30000000", "50000000", "15000000");
    assert_eq!(
        levels.minutes_remaining(BatteryState::Discharging),
        Some(120)
    );
}

#[test]
fn estimates_minutes_until_full() {
    let levels = levels("40000000", "50000000", "20000000");
    assert_eq!(levels.minutes_remaining(BatteryState::Charging), Some(30));
}

#[test]
fn accepts_a_negative_current() {
    let levels = levels("2000000", "4000000", "-1000000");
    assert_eq!(
        levels.minutes_remaining(BatteryState::Discharging),
        Some(120)
    );
}

#[test]
fn gives_no_time_without_a_current() {
    let levels = levels("30000000", "50000000", "0");
    assert_eq!(levels.minutes_remaining(BatteryState::Discharging), None);
}

#[test]
fn gives_no_time_when_full() {
    let levels = levels("50000000", "50000000", "1000");
    assert_eq!(levels.minutes_remaining(BatteryState::Full), None);
}

#[test]
fn refuses_text_that_is_not_a_number() {
    assert_eq!(SupplyLevels::parse("many", "50", "1"), None);
}
