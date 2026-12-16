use swarx_probe::{DeviceBattery, DeviceBatteryParser};

#[test]
fn reads_the_name_and_capacity() {
    let device =
        DeviceBatteryParser::parse("Travel Mouse\n", "64\n").expect("the values should parse");
    assert_eq!(device, DeviceBattery::new("Travel Mouse".to_owned(), 0.64));
}

#[test]
fn reports_a_capacity_that_is_not_a_number() {
    let error = DeviceBatteryParser::parse("Mouse", "low").expect_err("low is not a number");
    assert_eq!(
        error.to_string(),
        "the system value device battery capacity is not valid: \"low\" is not a number"
    );
}
