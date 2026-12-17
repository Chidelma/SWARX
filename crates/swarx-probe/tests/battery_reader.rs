use swarx_probe::BatteryReader;

#[test]
fn reads_the_battery_or_reports_that_there_is_none() {
    let info = BatteryReader
        .read()
        .expect("the battery state should be readable");
    assert!(info.is_none_or(|battery| (0.0..=1.0).contains(&battery.fraction())));
}
