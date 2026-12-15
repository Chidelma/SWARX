use stats_ffi::GpuMonitor;

#[test]
fn reads_the_gpu_or_says_it_reports_none() {
    let text = GpuMonitor::new()
        .read_load()
        .map_or_else(|error| error.to_string(), |load| load.percent_text);
    assert!(
        text.ends_with('%') || text == "This computer does not report GPU use",
        "{text}"
    );
}
