use stats_ffi::MemoryMonitor;

#[test]
fn reads_the_memory_load_of_this_computer() {
    let load = MemoryMonitor::new()
        .read_load()
        .expect("the memory load should be readable");
    assert!((0.0..=1.0).contains(&load.fraction));
    assert!(load.percent_text.ends_with('%'));
    assert!(load.used_text.ends_with(" GB"));
    assert!(load.available_text.ends_with(" GB"));
    assert!(load.total_text.ends_with(" GB"));
}
