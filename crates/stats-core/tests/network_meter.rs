use std::time::{Duration, Instant};

use stats_core::{NetworkMeter, NetworkRates, NetworkSummary};
use stats_probe::{NetworkCounters, ProbeError};

#[test]
fn measures_the_rates_since_the_first_reading() {
    let start = Instant::now();
    let mut meter = NetworkMeter::from_first(Ok(NetworkCounters::new(0, 0)), start);
    let summary = meter
        .next(
            Ok(NetworkCounters::new(2048, 1024)),
            start + Duration::from_secs(1),
        )
        .expect("the reading should succeed");
    assert_eq!(
        summary,
        NetworkSummary::from_rates(NetworkRates::new(2048.0, 1024.0, 3072.0))
    );
}

#[test]
fn keeps_reporting_why_the_first_reading_failed() {
    let mut meter = NetworkMeter::from_first(
        Err(ProbeError::invalid_value("/proc/net/dev", "empty")),
        Instant::now(),
    );
    let error = meter
        .next(Ok(NetworkCounters::new(1, 1)), Instant::now())
        .expect_err("the meter never started");
    assert_eq!(
        error.to_string(),
        "the system value /proc/net/dev is not valid: empty"
    );
}

#[test]
fn reads_this_computer() {
    let mut meter = NetworkMeter::start();
    assert!(meter.read().is_ok());
}
