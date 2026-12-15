use stats_core::ByteFormatter;

#[test]
fn shows_whole_gigabytes_without_a_fraction() {
    assert_eq!(ByteFormatter::gigabytes(25_769_803_776), "24 GB");
}

#[test]
fn shows_one_decimal_for_part_gigabytes() {
    assert_eq!(ByteFormatter::gigabytes(8_271_000_000), "7.7 GB");
}

#[test]
fn rounds_to_the_nearest_tenth() {
    assert_eq!(ByteFormatter::gigabytes(2_104_533_975), "2 GB");
}

#[test]
fn shows_zero_bytes_as_zero_gigabytes() {
    assert_eq!(ByteFormatter::gigabytes(0), "0 GB");
}

#[test]
fn handles_the_largest_value() {
    assert_eq!(ByteFormatter::gigabytes(u64::MAX), "17179869184 GB");
}
