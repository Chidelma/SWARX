use swarx_core::GpuMeter;
use swarx_probe::{GpuUsage, ProbeError};

#[test]
fn remembers_the_highest_use() {
    let mut meter = GpuMeter::start();
    meter
        .next(Ok(Some(GpuUsage::new(0.6, None))))
        .expect("the reading should succeed");
    let summary = meter
        .next(Ok(Some(GpuUsage::new(0.2, None))))
        .expect("the reading should succeed");
    assert_eq!(summary.percent_text(), "20%");
    assert_eq!(summary.peak_text(), "60%");
}

#[test]
fn says_when_the_computer_reports_no_gpu_use() {
    let error = GpuMeter::start()
        .next(Ok(None))
        .expect_err("there is no GPU reading");
    assert_eq!(error.to_string(), "This computer does not report GPU use");
}

#[test]
fn passes_on_a_reading_error() {
    let error = GpuMeter::start()
        .next(Err(ProbeError::unavailable("no access")))
        .expect_err("the reading failed");
    assert_eq!(error.to_string(), "no access");
}
