use swarx_core::{CpuSummary, CpuUsage};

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

#[test]
fn shows_the_cores_in_use_from_the_load_and_the_core_count() {
    let summary = CpuSummary::from_usage(CpuUsage::new(0.25, 0.12)).with_cores(vec![0.0; 12]);
    assert_eq!(summary.cores_text(), "4.4 cores");
}

#[test]
fn shows_whole_cores_without_a_tenth() {
    let summary = CpuSummary::from_usage(CpuUsage::new(0.4, 0.1)).with_cores(vec![0.0; 10]);
    assert_eq!(summary.cores_text(), "5 cores");
}
