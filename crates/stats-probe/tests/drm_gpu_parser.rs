use stats_probe::{DrmGpuParser, GpuUsage};

#[test]
fn reads_the_busy_percent_and_memory() {
    let usage = DrmGpuParser::parse("42\n", Some("1073741824\n")).expect("the values should parse");
    assert_eq!(usage, GpuUsage::new(0.42, Some(1_073_741_824)));
}

#[test]
fn memory_is_optional() {
    let usage = DrmGpuParser::parse("7", None).expect("the value should parse");
    assert_eq!(usage.memory_bytes(), None);
}

#[test]
fn reports_a_busy_value_that_is_not_a_number() {
    let error = DrmGpuParser::parse("busy", None).expect_err("busy is not a number");
    assert_eq!(
        error.to_string(),
        "the system value gpu_busy_percent is not valid: \"busy\" is not a number"
    );
}
