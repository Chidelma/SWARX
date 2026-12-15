use stats_probe::HostReader;

#[test]
fn reads_at_least_one_processor() {
    let info = HostReader.read().expect("host info should be readable");
    assert!(info.processor_count() >= 1);
}

#[test]
fn reads_the_physical_memory_size() {
    let info = HostReader.read().expect("host info should be readable");
    assert!(info.memory_bytes() > 0);
}

#[test]
fn reads_a_model_name() {
    let info = HostReader.read().expect("host info should be readable");
    assert!(!info.model().is_empty());
}
