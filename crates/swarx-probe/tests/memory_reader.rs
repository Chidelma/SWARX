use swarx_probe::MemoryReader;

#[test]
fn reads_the_installed_memory() {
    let info = MemoryReader.read().expect("memory should be readable");
    assert!(info.total_bytes() > 0);
}

#[test]
fn available_memory_is_at_most_the_installed_memory() {
    let info = MemoryReader.read().expect("memory should be readable");
    assert!(info.available_bytes() <= info.total_bytes());
}

#[test]
fn some_memory_is_in_use() {
    let info = MemoryReader.read().expect("memory should be readable");
    assert!(info.used_bytes() > 0);
}

#[test]
fn reads_the_memory_pressure_when_the_system_reports_it() {
    assert!(MemoryReader.read_pressure().is_ok());
}
