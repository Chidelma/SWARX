pub struct ByteFormatter;

impl ByteFormatter {
    const BYTES_PER_GIGABYTE: u128 = 1_073_741_824;
    const TENTHS_PER_UNIT: u128 = 10;
    const GIGABYTE_UNIT: &'static str = "GB";

    #[must_use]
    pub fn gigabytes(bytes: u64) -> String {
        let tenths = Self::gigabyte_tenths(bytes);
        format!("{} {}", Self::tenths_text(tenths), Self::GIGABYTE_UNIT)
    }

    fn gigabyte_tenths(bytes: u64) -> u128 {
        let scaled = u128::from(bytes) * Self::TENTHS_PER_UNIT;
        (scaled + Self::BYTES_PER_GIGABYTE / 2) / Self::BYTES_PER_GIGABYTE
    }

    fn tenths_text(tenths: u128) -> String {
        let whole = tenths / Self::TENTHS_PER_UNIT;
        let fraction = tenths % Self::TENTHS_PER_UNIT;
        if fraction == 0 {
            return whole.to_string();
        }
        format!("{whole}.{fraction}")
    }
}
