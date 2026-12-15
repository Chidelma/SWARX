use stats_probe::DeviceBatteryReader;

#[test]
fn lists_the_device_batteries_of_this_computer() {
    let devices = DeviceBatteryReader
        .read()
        .expect("the device list should be readable");
    assert!(
        devices
            .iter()
            .all(|device| (0.0..=1.0).contains(&device.fraction()))
    );
}
