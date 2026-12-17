use swarx_probe::{DiskCounters, DiskReader, DiskSpace};

#[test]
fn reads_the_space_of_the_main_disk() {
    let space = DiskReader
        .read_space()
        .expect("the disk space should be readable");
    assert!(space.total_bytes() > 0);
    assert!(space.available_bytes() <= space.total_bytes());
}

#[test]
fn reads_the_disk_activity_counters() {
    let first = DiskReader
        .read_counters()
        .expect("the disk counters should be readable");
    let second = DiskReader
        .read_counters()
        .expect("the disk counters should be readable");
    assert!(second.read_bytes() >= first.read_bytes());
    assert!(second.written_bytes() >= first.written_bytes());
}

#[test]
fn used_space_never_goes_below_zero() {
    assert_eq!(DiskSpace::new(10, 30).used_bytes(), 0);
    assert_eq!(DiskSpace::new(30, 10).used_bytes(), 20);
}

#[test]
fn adds_two_sets_of_counters() {
    assert_eq!(
        DiskCounters::new(1, 2).plus(DiskCounters::new(10, 20)),
        DiskCounters::new(11, 22)
    );
}
