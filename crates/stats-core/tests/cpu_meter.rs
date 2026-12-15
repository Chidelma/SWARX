use stats_core::{CpuMeter, CpuSummary, CpuUsage};
use stats_probe::{CpuTimes, ProbeError};

#[test]
fn measures_the_use_since_the_first_reading() {
    let mut meter = CpuMeter::from_first(Ok(CpuTimes::new(0, 0, 0)));
    let summary = meter
        .next(Ok(CpuTimes::new(30, 10, 60)))
        .expect("the reading should succeed");
    assert_eq!(summary, CpuSummary::from_usage(CpuUsage::new(0.3, 0.1)));
}

#[test]
fn keeps_reporting_why_the_first_reading_failed() {
    let mut meter = CpuMeter::from_first(Err(ProbeError::invalid_value("/proc/stat", "empty")));
    let error = meter
        .next(Ok(CpuTimes::new(1, 1, 1)))
        .expect_err("the meter never started");
    assert_eq!(
        error.to_string(),
        "the system value /proc/stat is not valid: empty"
    );
}

#[test]
fn reports_why_a_later_reading_failed() {
    let mut meter = CpuMeter::from_first(Ok(CpuTimes::new(0, 0, 0)));
    let error = meter
        .next(Err(ProbeError::invalid_value("/proc/stat", "empty")))
        .expect_err("the reading failed");
    assert_eq!(
        error.to_string(),
        "the system value /proc/stat is not valid: empty"
    );
}

#[test]
fn reads_this_computer() {
    let mut meter = CpuMeter::start();
    assert!(meter.read().is_ok());
}
