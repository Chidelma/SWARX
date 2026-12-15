use stats_core::RateFormatter;

#[test]
fn shows_small_rates_in_whole_bytes() {
    assert_eq!(RateFormatter::rate(512.4), "512 B/s");
}

#[test]
fn shows_one_decimal_below_ten_units() {
    assert_eq!(RateFormatter::rate(1536.0), "1.5 KB/s");
}

#[test]
fn shows_whole_numbers_from_ten_units() {
    assert_eq!(RateFormatter::rate(12.0 * 1024.0 * 1024.0), "12 MB/s");
}

#[test]
fn stops_at_gigabytes() {
    assert_eq!(
        RateFormatter::rate(2048.0 * 1024.0 * 1024.0 * 1024.0),
        "2048 GB/s"
    );
}

#[test]
fn shows_zero_for_no_traffic() {
    assert_eq!(RateFormatter::rate(0.0), "0 B/s");
}

#[test]
fn never_shows_a_negative_rate() {
    assert_eq!(RateFormatter::rate(-5.0), "0 B/s");
}
