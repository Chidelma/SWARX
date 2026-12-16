use swarx_ffi::DiskMonitor;

#[test]
fn reads_the_disk_load_of_this_computer() {
    let load = DiskMonitor::new()
        .read_load()
        .expect("the disk load should be readable");
    assert!((0.0..=1.0).contains(&load.fraction));
    assert!(load.percent_text.ends_with('%'));
    assert!(load.free_text.ends_with("GB"));
    assert!(load.activity_text.contains(" / "));
}
