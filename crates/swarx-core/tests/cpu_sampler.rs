use swarx_core::{CpuSampler, CpuUsage};
use swarx_probe::CpuTimes;

#[test]
fn measures_the_share_of_time_since_the_last_sample() {
    let mut sampler = CpuSampler::new(CpuTimes::new(100, 50, 850));
    let usage = sampler.next(CpuTimes::new(130, 60, 910));
    assert_eq!(usage, CpuUsage::new(0.3, 0.1));
}

#[test]
fn compares_each_sample_with_the_one_before_it() {
    let mut sampler = CpuSampler::new(CpuTimes::new(0, 0, 0));
    sampler.next(CpuTimes::new(50, 0, 50));
    let usage = sampler.next(CpuTimes::new(50, 25, 125));
    assert_eq!(usage, CpuUsage::new(0.0, 0.25));
}

#[test]
fn shows_no_use_when_no_time_passed() {
    let mut sampler = CpuSampler::new(CpuTimes::new(10, 10, 10));
    assert_eq!(sampler.next(CpuTimes::new(10, 10, 10)), CpuUsage::default());
}

#[test]
fn shows_no_use_when_a_counter_restarts() {
    let mut sampler = CpuSampler::new(CpuTimes::new(500, 500, 500));
    assert_eq!(sampler.next(CpuTimes::new(1, 1, 1)), CpuUsage::default());
}

#[test]
fn adds_user_and_system_use_into_the_total() {
    assert!((CpuUsage::new(0.25, 0.5).total_fraction() - 0.75).abs() < f64::EPSILON);
}
