use stats_probe::{CpuTimes, ProcStatParser};

const SAMPLE: &str = "cpu  100 5 40 800 20 3 2 1 0 0\ncpu0 50 2 20 400 10 1 1 0 0 0\nintr 12345\n";

#[test]
fn adds_the_fields_into_user_system_and_idle_time() {
    let times = ProcStatParser::parse(SAMPLE).expect("the sample should parse");
    assert_eq!(times, CpuTimes::new(105, 46, 820));
}

#[test]
fn reports_a_missing_total_line() {
    let error =
        ProcStatParser::parse("cpu0 1 2 3 4 5 6 7 8\n").expect_err("there is no total line");
    assert_eq!(
        error.to_string(),
        "the system value /proc/stat is not valid: it has no total cpu line"
    );
}

#[test]
fn reports_a_value_that_is_not_a_number() {
    let error = ProcStatParser::parse("cpu  1 2 x 4 5 6 7 8\n").expect_err("x is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /proc/stat is not valid: x is not a number"
    );
}

#[test]
fn reports_a_line_with_too_few_values() {
    let error = ProcStatParser::parse("cpu  1 2 3 4\n").expect_err("the line is too short");
    assert_eq!(
        error.to_string(),
        "the system value /proc/stat is not valid: the cpu line has 4 values, not 8"
    );
}
