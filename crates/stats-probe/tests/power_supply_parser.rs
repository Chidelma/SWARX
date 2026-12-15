use stats_probe::{BatteryInfo, BatteryState, PowerSupplyParser, SupplyLevels};

#[test]
fn reads_the_capacity_and_status() {
    let info =
        PowerSupplyParser::parse("87\n", "Discharging\n", None).expect("the values should parse");
    assert_eq!(
        info,
        BatteryInfo::new(0.87, BatteryState::Discharging, None)
    );
}

#[test]
fn keeps_the_fraction_between_zero_and_one() {
    let info = PowerSupplyParser::parse("140", "Full", None).expect("the values should parse");
    assert!((info.fraction() - 1.0).abs() < f64::EPSILON);
}

#[test]
fn reports_a_capacity_that_is_not_a_number() {
    let error = PowerSupplyParser::parse("high", "Full", None).expect_err("high is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /sys/class/power_supply capacity is not valid: \"high\" is not a number"
    );
}

#[test]
fn estimates_the_time_left_while_discharging() {
    let levels = SupplyLevels::parse("30000000\n", "50000000\n", "15000000\n");
    let info =
        PowerSupplyParser::parse("60", "Discharging", levels).expect("the values should parse");
    assert_eq!(info.minutes_remaining(), Some(120));
}
