use crate::{TextKey, UiText};

pub struct ByteFormatter;

impl ByteFormatter {
    const BYTES_PER_GIGABYTE: u128 = 1_073_741_824;
    const TENTHS_PER_UNIT: u128 = 10;
    const GIGABYTE_UNIT: TextKey = TextKey::UnitGigabytes;
    const BYTES_PER_MEGABYTE: u128 = 1_048_576;
    const MEGABYTE_UNIT: TextKey = TextKey::UnitMegabytes;
    const WHOLE_FROM_TENTHS: u128 = 1000;

    #[must_use]
    pub fn gigabytes(bytes: u64) -> String {
        let tenths = Self::gigabyte_tenths(bytes);
        format!(
            "{} {}",
            Self::tenths_text(tenths),
            UiText::get(Self::GIGABYTE_UNIT)
        )
    }

    #[must_use]
    pub fn usage(used_bytes: u64, total_bytes: u64) -> String {
        format!(
            "{}/{} {}",
            Self::short_gigabytes(used_bytes),
            Self::short_gigabytes(total_bytes),
            UiText::get(Self::GIGABYTE_UNIT)
        )
    }

    fn short_gigabytes(bytes: u64) -> String {
        let tenths = Self::gigabyte_tenths(bytes);
        if tenths >= Self::WHOLE_FROM_TENTHS {
            return ((tenths + Self::TENTHS_PER_UNIT / 2) / Self::TENTHS_PER_UNIT).to_string();
        }
        Self::tenths_text(tenths)
    }

    #[must_use]
    pub fn size(bytes: u64) -> String {
        if u128::from(bytes) >= Self::BYTES_PER_GIGABYTE {
            return Self::gigabytes(bytes);
        }
        format!(
            "{} {}",
            u128::from(bytes) / Self::BYTES_PER_MEGABYTE,
            UiText::get(Self::MEGABYTE_UNIT)
        )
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
        format!(
            "{whole}{}{fraction}",
            UiText::get(TextKey::NumberDecimalSeparator)
        )
    }
}
