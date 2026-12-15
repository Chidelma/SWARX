use stats_core::MemorySummary;
use stats_probe::MemoryInfo;

const GIGABYTE: u64 = 1_073_741_824;

#[test]
fn shows_used_available_and_total_memory() {
    let summary = MemorySummary::from_info(&MemoryInfo::new(16 * GIGABYTE, 4 * GIGABYTE));
    assert_eq!(summary.percent_text(), "75%");
    assert_eq!(summary.used_text(), "12 GB");
    assert_eq!(summary.available_text(), "4 GB");
    assert_eq!(summary.total_text(), "16 GB");
    assert!((summary.fraction() - 0.75).abs() < f64::EPSILON);
}

#[test]
fn shows_no_use_when_the_total_is_unknown() {
    let summary = MemorySummary::from_info(&MemoryInfo::new(0, 0));
    assert_eq!(summary.percent_text(), "0%");
    assert!(summary.fraction().abs() < f64::EPSILON);
}

#[test]
fn never_shows_more_used_than_installed() {
    let summary = MemorySummary::from_info(&MemoryInfo::new(GIGABYTE, 2 * GIGABYTE));
    assert_eq!(summary.used_text(), "0 GB");
    assert_eq!(summary.percent_text(), "0%");
}
