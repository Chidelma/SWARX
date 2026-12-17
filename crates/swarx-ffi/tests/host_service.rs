use swarx_ffi::HostService;

#[test]
fn reads_an_overview_of_this_computer() {
    let overview = HostService::new()
        .read_overview()
        .expect("overview should be readable");
    assert!(!overview.model.is_empty());
    assert!(!overview.processor_count_text.is_empty());
    assert!(overview.memory_text.ends_with(" GB"));
}
