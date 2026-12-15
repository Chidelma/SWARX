use stats_probe::{MemoryPressure, PressureStallParser};

const LOW: &str = "some avg10=1.50 avg60=0.40 avg300=0.10 total=1234\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n";

#[test]
fn reads_low_pressure_as_normal() {
    assert_eq!(
        PressureStallParser::parse(LOW).expect("the text should parse"),
        MemoryPressure::Normal
    );
}

#[test]
fn reads_medium_pressure_as_a_warning() {
    let text = "some avg10=12.00 avg60=0.40 avg300=0.10 total=1234\n";
    assert_eq!(
        PressureStallParser::parse(text).expect("the text should parse"),
        MemoryPressure::Warning
    );
}

#[test]
fn reads_high_pressure_as_critical() {
    let text = "some avg10=45.10 avg60=0.40 avg300=0.10 total=1234\n";
    assert_eq!(
        PressureStallParser::parse(text).expect("the text should parse"),
        MemoryPressure::Critical
    );
}

#[test]
fn reports_text_without_a_some_line() {
    let error = PressureStallParser::parse("full avg10=0.00\n").expect_err("there is no some line");
    assert_eq!(
        error.to_string(),
        "the system value /proc/pressure/memory is not valid: it has no some avg10 value"
    );
}
