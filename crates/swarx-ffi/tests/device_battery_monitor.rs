use swarx_ffi::DeviceBatteryMonitor;

#[test]
fn lists_the_device_batteries_of_this_computer() {
    let list = DeviceBatteryMonitor::new()
        .read_list()
        .expect("the device list should be readable");
    assert_eq!(list.message_text.is_empty(), !list.items.is_empty());
}
