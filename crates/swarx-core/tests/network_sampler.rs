use std::time::{Duration, Instant};

use swarx_core::{NetworkRates, NetworkSampler};
use swarx_probe::NetworkCounters;

#[test]
fn divides_the_new_bytes_by_the_time_between_readings() {
    let start = Instant::now();
    let mut sampler = NetworkSampler::new(NetworkCounters::new(1000, 500), start);
    let rates = sampler.next(
        NetworkCounters::new(5000, 1500),
        start + Duration::from_secs(2),
    );
    assert_eq!(rates, NetworkRates::new(2000.0, 500.0, 2500.0));
}

#[test]
fn remembers_the_highest_total_rate() {
    let start = Instant::now();
    let mut sampler = NetworkSampler::new(NetworkCounters::new(0, 0), start);
    sampler.next(
        NetworkCounters::new(3000, 1000),
        start + Duration::from_secs(1),
    );
    let rates = sampler.next(
        NetworkCounters::new(3100, 1000),
        start + Duration::from_secs(2),
    );
    assert!((rates.peak_bytes_per_second() - 4000.0).abs() < f64::EPSILON);
    assert!((rates.download_bytes_per_second() - 100.0).abs() < f64::EPSILON);
}

#[test]
fn shows_no_traffic_when_no_time_passed() {
    let start = Instant::now();
    let mut sampler = NetworkSampler::new(NetworkCounters::new(0, 0), start);
    assert_eq!(
        sampler.next(NetworkCounters::new(100, 100), start),
        NetworkRates::default()
    );
}

#[test]
fn shows_no_traffic_when_a_counter_restarts() {
    let start = Instant::now();
    let mut sampler = NetworkSampler::new(NetworkCounters::new(900, 900), start);
    let rates = sampler.next(NetworkCounters::new(1, 1), start + Duration::from_secs(1));
    assert_eq!(rates, NetworkRates::default());
}
