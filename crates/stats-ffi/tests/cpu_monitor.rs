use stats_ffi::CpuMonitor;

#[test]
fn reads_the_cpu_load_of_this_computer() {
    let load = CpuMonitor::new()
        .read_load()
        .expect("the cpu load should be readable");
    assert!((0.0..=1.0).contains(&load.fraction));
    assert!(load.percent_text.ends_with('%'));
    assert!(load.user_text.ends_with('%'));
    assert!(load.system_text.ends_with('%'));
}
