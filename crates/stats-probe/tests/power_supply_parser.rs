use stats_probe::{BatteryInfo, BatteryState, PowerSupplyParser};

#[test]
fn reads_the_capacity_and_status() {
    let info = PowerSupplyParser::parse("87\n", "Discharging\n").expect("the values should parse");
    assert_eq!(
        info,
        BatteryInfo::new(0.87, BatteryState::Discharging, None)
    );
}

#[test]
fn keeps_the_fraction_between_zero_and_one() {
    let info = PowerSupplyParser::parse("140", "Full").expect("the values should parse");
    assert!((info.fraction() - 1.0).abs() < f64::EPSILON);
}

#[test]
fn reports_a_capacity_that_is_not_a_number() {
    let error = PowerSupplyParser::parse("high", "Full").expect_err("high is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /sys/class/power_supply capacity is not valid: \"high\" is not a number"
    );
}
