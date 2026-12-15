use stats_probe::MemoryInfo;

#[test]
fn used_memory_is_the_part_that_is_not_available() {
    assert_eq!(MemoryInfo::new(100, 30).used_bytes(), 70);
}

#[test]
fn used_memory_is_never_below_zero() {
    assert_eq!(MemoryInfo::new(30, 100).used_bytes(), 0);
}
