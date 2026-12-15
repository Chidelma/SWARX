use stats_core::GpuSummary;
use stats_probe::GpuUsage;

#[test]
fn shows_percent_memory_and_peak() {
    let summary = GpuSummary::from_usage(&GpuUsage::new(0.13, Some(322_158_592)), 0.4);
    assert_eq!(summary.percent_text(), "13%");
    assert_eq!(summary.memory_text(), "307 MB");
    assert_eq!(summary.peak_text(), "40%");
    assert!((summary.fraction() - 0.13).abs() < f64::EPSILON);
}

#[test]
fn shows_dashes_for_unknown_memory() {
    let summary = GpuSummary::from_usage(&GpuUsage::new(0.0, None), 0.0);
    assert_eq!(summary.memory_text(), "--");
}
