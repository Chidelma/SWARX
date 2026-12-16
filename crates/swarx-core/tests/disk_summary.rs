use swarx_core::{DiskRates, DiskSummary};
use swarx_probe::DiskSpace;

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

#[test]
fn graphs_read_and_write_against_the_busiest_moment() {
    let space = DiskSpace::new(100, 40);
    let rates = DiskRates::new(3072.0, 1024.0).with_peak(4096.0);
    let summary = DiskSummary::from_reading(&space, rates);
    assert_eq!(summary.read_text(), "3.0 KB/s");
    assert_eq!(summary.write_text(), "1.0 KB/s");
    assert!((summary.read_fraction() - 0.75).abs() < f64::EPSILON);
    assert!((summary.write_fraction() - 0.25).abs() < f64::EPSILON);
}

#[test]
fn shows_flat_graphs_before_any_disk_activity() {
    let space = DiskSpace::new(100, 40);
    let summary = DiskSummary::from_reading(&space, DiskRates::default());
    assert!(summary.read_fraction().abs() < f64::EPSILON);
    assert!(summary.write_fraction().abs() < f64::EPSILON);
}

#[test]
fn shows_read_and_write_speeds_with_arrows() {
    let summary = DiskSummary::from_reading(
        &DiskSpace::new(100 * 1_073_741_824, 25 * 1_073_741_824),
        DiskRates::new(2_097_152.0, 524_288.0).with_peak(4_194_304.0),
    );
    assert_eq!(summary.rates_text(), "\u{2193}2.00 \u{2191}0.50 MB/s");
}
