use swarx_probe::{BlockStatParser, DiskCounters};

#[test]
fn reads_sectors_read_and_written_as_bytes() {
    let text = "    4021     1032   281362     3120     9000      200    40000    80000        0    10000    83120";
    assert_eq!(
        BlockStatParser::parse(text),
        Some(DiskCounters::new(281_362 * 512, 40_000 * 512))
    );
}

#[test]
fn refuses_a_short_line() {
    assert_eq!(BlockStatParser::parse("1 2 3"), None);
}

#[test]
fn refuses_text_that_is_not_a_number() {
    assert_eq!(BlockStatParser::parse("1 2 x 4 5 6 7"), None);
}
