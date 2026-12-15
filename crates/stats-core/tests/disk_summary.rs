use stats_core::{DiskRates, DiskSummary};
use stats_probe::DiskSpace;

#[test]
fn shows_used_percent_free_space_and_activity() {
    let space = DiskSpace::new(4_294_967_296, 1_073_741_824);
    let summary = DiskSummary::from_reading(&space, DiskRates::new(1536.0, 0.0));
    assert_eq!(summary.percent_text(), "75%");
    assert_eq!(summary.free_text(), "1 GB");
    assert_eq!(summary.activity_text(), "1.5 KB/s / 0 B/s");
    assert!((summary.fraction() - 0.75).abs() < f64::EPSILON);
}

#[test]
fn an_empty_disk_report_shows_zero() {
    let summary = DiskSummary::from_reading(&DiskSpace::new(0, 0), DiskRates::default());
    assert_eq!(summary.percent_text(), "0%");
}
