use swarx_ffi::DriveMonitor;

#[test]
fn lists_the_drives_of_this_computer() {
    let list = DriveMonitor::new()
        .read_list()
        .expect("the drives should be readable");
    for item in &list.items {
        assert!(item.percent_text.ends_with('%'), "{item:?}");
    }
}
