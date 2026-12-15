use std::time::{Duration, Instant};

use stats_core::DeviceBatteryMeter;
use stats_probe::{DeviceBattery, ProbeError};

fn mouse() -> Result<Vec<DeviceBattery>, ProbeError> {
    Ok(vec![DeviceBattery::new("Mouse".to_owned(), 0.4)])
}

#[test]
fn keeps_the_list_for_thirty_seconds() {
    let start = Instant::now();
    let mut meter = DeviceBatteryMeter::new();
    meter
        .next(start, mouse)
        .expect("the first reading should succeed");
    let summary = meter
        .next(start + Duration::from_secs(10), || Ok(Vec::new()))
        .expect("the kept list should be returned");
    assert_eq!(summary.headline_text(), "1 device");
}

#[test]
fn reads_again_after_thirty_seconds() {
    let start = Instant::now();
    let mut meter = DeviceBatteryMeter::new();
    meter
        .next(start, mouse)
        .expect("the first reading should succeed");
    let summary = meter
        .next(start + Duration::from_secs(31), || Ok(Vec::new()))
        .expect("the new reading should succeed");
    assert_eq!(summary.headline_text(), "None");
}

#[test]
fn passes_on_a_reading_error() {
    let error = DeviceBatteryMeter::new()
        .next(Instant::now(), || Err(ProbeError::unavailable("no access")))
        .expect_err("the reading failed");
    assert_eq!(error.to_string(), "no access");
}

#[test]
fn reads_this_computer() {
    assert!(DeviceBatteryMeter::new().read().is_ok());
}
