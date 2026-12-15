#![cfg(target_os = "linux")]

use stats_core::{CpuSummary, CpuUsage};
use stats_gtk::{CpuMeter, CpuState};
use stats_probe::{CpuTimes, ProbeError};

#[test]
fn shows_the_use_since_the_first_reading() {
    let mut meter = CpuMeter::from_first(Ok(CpuTimes::new(0, 0, 0)));
    let state = meter.next_state(Ok(CpuTimes::new(30, 10, 60)));
    assert_eq!(
        state,
        CpuState::Loaded(CpuSummary::from_usage(CpuUsage::new(0.3, 0.1)))
    );
}

#[test]
fn shows_why_the_first_reading_failed() {
    let mut meter = CpuMeter::from_first(Err(ProbeError::invalid_value("/proc/stat", "empty")));
    let state = meter.next_state(Ok(CpuTimes::new(1, 1, 1)));
    assert_eq!(
        state,
        CpuState::Failed("the system value /proc/stat is not valid: empty".to_owned())
    );
}

#[test]
fn shows_why_a_later_reading_failed() {
    let mut meter = CpuMeter::from_first(Ok(CpuTimes::new(0, 0, 0)));
    let state = meter.next_state(Err(ProbeError::invalid_value("/proc/stat", "empty")));
    assert_eq!(
        state,
        CpuState::Failed("the system value /proc/stat is not valid: empty".to_owned())
    );
}

#[test]
fn reads_this_computer() {
    let mut meter = CpuMeter::start();
    assert!(matches!(meter.read(), CpuState::Loaded(_)));
}
