use std::time::{Duration, Instant};

use stats_core::{DiskMeter, DiskRates, DiskSummary};
use stats_probe::{DiskCounters, DiskSpace, ProbeError};

#[test]
fn measures_activity_since_the_first_reading() {
    let start = Instant::now();
    let space = DiskSpace::new(100, 50);
    let mut meter = DiskMeter::from_first(Ok(DiskCounters::new(0, 0)), start);
    let summary = meter
        .next(
            &space,
            Ok(DiskCounters::new(2048, 1024)),
            start + Duration::from_secs(1),
        )
        .expect("the reading should succeed");
    assert_eq!(
        summary,
        DiskSummary::from_reading(&space, DiskRates::new(2048.0, 1024.0).with_peak(2048.0))
    );
}

#[test]
fn keeps_reporting_why_the_first_reading_failed() {
    let mut meter =
        DiskMeter::from_first(Err(ProbeError::unavailable("no counters")), Instant::now());
    let error = meter
        .next(
            &DiskSpace::new(1, 1),
            Ok(DiskCounters::default()),
            Instant::now(),
        )
        .expect_err("the meter never started");
    assert_eq!(error.to_string(), "no counters");
}

#[test]
fn reads_this_computer() {
    let mut meter = DiskMeter::start();
    assert!(meter.read().is_ok());
}
