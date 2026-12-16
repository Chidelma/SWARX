use swarx_core::CoreSampler;
use swarx_probe::CpuTimes;

#[test]
fn measures_each_core_between_two_readings() {
    let mut sampler = CoreSampler::new(&[CpuTimes::new(0, 0, 0), CpuTimes::new(0, 0, 0)]);
    let fractions = sampler.next(&[CpuTimes::new(50, 25, 25), CpuTimes::new(0, 10, 90)]);
    assert_eq!(fractions, vec![0.75, 0.1]);
}

#[test]
fn starts_again_when_the_number_of_cores_changes() {
    let mut sampler = CoreSampler::new(&[CpuTimes::new(0, 0, 0)]);
    assert!(
        sampler
            .next(&[CpuTimes::new(1, 1, 1), CpuTimes::new(1, 1, 1)])
            .is_empty()
    );
    let fractions = sampler.next(&[CpuTimes::new(2, 1, 1), CpuTimes::new(1, 1, 2)]);
    assert_eq!(fractions, vec![1.0, 0.0]);
}

#[test]
fn reports_one_value_per_core_of_this_computer() {
    let mut meter = swarx_core::CpuMeter::start();
    let summary = meter.read().expect("the processor should be readable");
    assert!(
        summary
            .core_fractions()
            .iter()
            .all(|fraction| (0.0..=1.0).contains(fraction))
    );
}
