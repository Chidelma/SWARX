use stats_probe::BatteryState;

#[test]
fn a_full_battery_is_full_even_when_plugged_in() {
    assert_eq!(
        BatteryState::from_flags(true, false, true),
        BatteryState::Full
    );
}

#[test]
fn charging_comes_before_plugged_in() {
    assert_eq!(
        BatteryState::from_flags(false, true, true),
        BatteryState::Charging
    );
}

#[test]
fn plugged_in_without_charging_is_not_charging() {
    assert_eq!(
        BatteryState::from_flags(false, false, true),
        BatteryState::NotCharging
    );
}

#[test]
fn unplugged_is_discharging() {
    assert_eq!(
        BatteryState::from_flags(false, false, false),
        BatteryState::Discharging
    );
}

#[test]
fn reads_the_linux_status_words() {
    assert_eq!(
        BatteryState::from_status_text("Charging\n"),
        BatteryState::Charging
    );
    assert_eq!(
        BatteryState::from_status_text("Discharging"),
        BatteryState::Discharging
    );
    assert_eq!(BatteryState::from_status_text("Full"), BatteryState::Full);
    assert_eq!(
        BatteryState::from_status_text("Not charging"),
        BatteryState::NotCharging
    );
    assert_eq!(
        BatteryState::from_status_text("Unknown"),
        BatteryState::NotCharging
    );
}
