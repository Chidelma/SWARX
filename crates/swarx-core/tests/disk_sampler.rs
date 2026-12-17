use std::time::{Duration, Instant};

use swarx_core::{DiskRates, DiskSampler};
use swarx_probe::DiskCounters;

#[test]
fn divides_the_new_bytes_by_the_time_between_readings() {
    let start = Instant::now();
    let mut sampler = DiskSampler::new(DiskCounters::new(1000, 0), start);
    let rates = sampler.next(
        DiskCounters::new(3000, 4000),
        start + Duration::from_secs(2),
    );
    assert_eq!(rates, DiskRates::new(1000.0, 2000.0).with_peak(2000.0));
}

#[test]
fn measures_from_the_latest_reading() {
    let start = Instant::now();
    let mut sampler = DiskSampler::new(DiskCounters::new(0, 0), start);
    sampler.next(DiskCounters::new(500, 500), start + Duration::from_secs(1));
    let rates = sampler.next(DiskCounters::new(600, 500), start + Duration::from_secs(2));
    assert_eq!(rates, DiskRates::new(100.0, 0.0).with_peak(500.0));
}

#[test]
fn shows_no_activity_when_no_time_passed() {
    let start = Instant::now();
    let mut sampler = DiskSampler::new(DiskCounters::new(0, 0), start);
    assert_eq!(
        sampler.next(DiskCounters::new(9, 9), start),
        DiskRates::default()
    );
}
