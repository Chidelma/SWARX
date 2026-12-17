use swarx_ffi::NetworkMonitor;

#[test]
fn reads_the_network_load_of_this_computer() {
    let load = NetworkMonitor::new()
        .read_load()
        .expect("the network load should be readable");
    assert!((0.0..=1.0).contains(&load.fraction));
    assert!(load.download_text.ends_with("B/s"));
    assert!(load.upload_text.ends_with("B/s"));
    assert!(load.headline_text.starts_with('\u{2193}'));
    assert!(load.headline_text.ends_with("B/s"));
}
