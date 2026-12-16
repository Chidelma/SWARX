use swarx_core::ByteFormatter;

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

#[test]
fn shows_sizes_below_one_gigabyte_in_megabytes() {
    assert_eq!(ByteFormatter::size(322_158_592), "307 MB");
    assert_eq!(ByteFormatter::size(0), "0 MB");
}

#[test]
fn shows_sizes_from_one_gigabyte_in_gigabytes() {
    assert_eq!(ByteFormatter::size(1_073_741_824), "1 GB");
}

#[test]
fn shows_usage_as_used_over_total() {
    assert_eq!(
        ByteFormatter::usage(11_166_914_970, 17_179_869_184),
        "10.4/16 GB"
    );
}

#[test]
fn shows_usage_from_one_hundred_gigabytes_without_tenths() {
    assert_eq!(
        ByteFormatter::usage(263_066_746_470, 536_870_912_000),
        "245/500 GB"
    );
}
