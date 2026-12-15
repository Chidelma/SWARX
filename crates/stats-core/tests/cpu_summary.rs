use stats_core::{CpuSummary, CpuUsage};

#[test]
fn shows_each_share_as_a_percent() {
    let summary = CpuSummary::from_usage(CpuUsage::new(0.3, 0.12));
    assert_eq!(summary.percent_text(), "42%");
    assert_eq!(summary.user_text(), "30%");
    assert_eq!(summary.system_text(), "12%");
    assert!((summary.fraction() - 0.42).abs() < 1e-9);
}

#[test]
fn keeps_the_total_fraction_at_most_one() {
    let summary = CpuSummary::from_usage(CpuUsage::new(0.7, 0.5));
    assert!((summary.fraction() - 1.0).abs() < f64::EPSILON);
    assert_eq!(summary.percent_text(), "100%");
}
