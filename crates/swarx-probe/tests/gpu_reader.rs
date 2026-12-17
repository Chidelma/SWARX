use swarx_probe::GpuReader;

#[test]
fn reads_the_gpu_or_reports_that_there_is_none() {
    let usage = GpuReader::start()
        .read()
        .expect("the GPU state should be readable");
    assert!(usage.is_none_or(|gpu| (0.0..=1.0).contains(&gpu.fraction())));
}
