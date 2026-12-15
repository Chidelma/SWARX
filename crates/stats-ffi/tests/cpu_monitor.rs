use stats_ffi::CpuMonitor;

#[test]
fn reads_the_cpu_load_of_this_computer() {
    let monitor = CpuMonitor::new().expect("the cpu monitor should start");
    let load = monitor
        .read_load()
        .expect("the cpu load should be readable");
    assert!((0.0..=1.0).contains(&load.total_fraction));
    assert!(load.total_text.ends_with('%'));
    assert!(load.user_text.ends_with('%'));
    assert!(load.system_text.ends_with('%'));
}
