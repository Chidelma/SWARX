use swarx_probe::{MeminfoParser, MemoryInfo};

const SAMPLE: &str = "MemTotal:       16384000 kB\nMemFree:         1024000 kB\nMemAvailable:    4096000 kB\nBuffers:          100 kB\n";

#[test]
fn reads_the_total_and_available_memory_in_bytes() {
    let info = MeminfoParser::parse(SAMPLE).expect("the sample should parse");
    assert_eq!(info, MemoryInfo::new(16_777_216_000, 4_194_304_000));
}

#[test]
fn reports_a_missing_available_line() {
    let error =
        MeminfoParser::parse("MemTotal: 100 kB\n").expect_err("there is no MemAvailable line");
    assert_eq!(
        error.to_string(),
        "the system value /proc/meminfo is not valid: it has no MemAvailable: line"
    );
}

#[test]
fn reports_a_value_that_is_not_a_number() {
    let error = MeminfoParser::parse("MemTotal: lots kB\nMemAvailable: 1 kB\n")
        .expect_err("lots is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /proc/meminfo is not valid: the MemTotal: value is not a number"
    );
}
