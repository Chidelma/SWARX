use stats_core::DeviceBatterySummary;
use stats_probe::DeviceBattery;

fn device(name: &str, fraction: f64) -> DeviceBattery {
    DeviceBattery::new(name.to_owned(), fraction)
}

#[test]
fn lists_devices_by_name_with_their_percent() {
    let summary =
        DeviceBatterySummary::from_devices(&[device("Trackpad", 0.5), device("Keyboard", 0.81)]);
    assert_eq!(summary.headline_text(), "2 devices");
    assert_eq!(summary.rows()[0].name(), "Keyboard");
    assert_eq!(summary.rows()[0].percent_text(), "81%");
    assert_eq!(summary.rows()[1].name(), "Trackpad");
    assert_eq!(summary.message_text(), "");
}

#[test]
fn names_a_single_device() {
    assert_eq!(
        DeviceBatterySummary::from_devices(&[device("Mouse", 1.0)]).headline_text(),
        "1 device"
    );
}

#[test]
fn says_when_no_device_reports_a_battery() {
    let summary = DeviceBatterySummary::from_devices(&[]);
    assert_eq!(summary.headline_text(), "None");
    assert_eq!(
        summary.message_text(),
        "No connected device reports a battery"
    );
}
