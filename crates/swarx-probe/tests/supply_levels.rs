use swarx_probe::{BatteryState, SupplyLevels};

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

#[test]
fn counts_the_minutes_to_full_from_numbers() {
    let levels = SupplyLevels::from_numbers(30_000.0, 50_000.0, 10_000.0);
    assert_eq!(levels.minutes_remaining(BatteryState::Charging), Some(120));
}

#[test]
fn reads_a_negative_rate_as_its_size() {
    let levels = SupplyLevels::from_numbers(20_000.0, 50_000.0, -10_000.0);
    assert_eq!(
        levels.minutes_remaining(BatteryState::Discharging),
        Some(120)
    );
}

#[test]
fn counts_the_minutes_to_empty_from_a_draining_rate() {
    let levels = SupplyLevels::from_numbers(30_056.0, 37_570.0, -8_612.0);
    assert_eq!(
        levels.minutes_remaining(BatteryState::Discharging),
        Some(209)
    );
}
