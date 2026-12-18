use crate::{TextKey, UiText};

pub struct RateFormatter;

impl RateFormatter {
    const DOWN_ARROW: char = '\u{2193}';
    const UP_ARROW: char = '\u{2191}';
    const UNITS: [TextKey; 4] = [
        TextKey::UnitBytesPerSecond,
        TextKey::UnitKilobytesPerSecond,
        TextKey::UnitMegabytesPerSecond,
        TextKey::UnitGigabytesPerSecond,
    ];
    const STEP: f64 = 1024.0;
    const DECIMAL_LIMIT: f64 = 10.0;
    const POINT: char = '.';
    const MEGABYTE: f64 = Self::STEP * Self::STEP;

    #[must_use]
    pub fn rate(bytes_per_second: f64) -> String {
        let (value, unit_index) = Self::scale(bytes_per_second.max(0.0));
        format!(
            "{} {}",
            Self::number_text(value, unit_index),
            UiText::get(Self::UNITS[unit_index])
        )
    }

    #[must_use]
    pub fn megabytes(bytes_per_second: f64) -> String {
        format!(
            "{} {}",
            Self::megabyte_number(bytes_per_second),
            Self::megabyte_unit()
        )
    }

    #[must_use]
    pub fn megabyte_number(bytes_per_second: f64) -> String {
        let value = bytes_per_second.max(0.0) / Self::MEGABYTE;
        Self::localized(&format!("{value:.2}"))
    }

    #[must_use]
    pub fn megabyte_unit() -> &'static str {
        UiText::get(TextKey::UnitMegabytesPerSecond)
    }

    fn localized(number: &str) -> String {
        number.replace(Self::POINT, UiText::get(TextKey::NumberDecimalSeparator))
    }

    fn scale(bytes_per_second: f64) -> (f64, usize) {
        let mut value = bytes_per_second;
        let mut unit_index = 0;
        while value >= Self::STEP && unit_index < Self::UNITS.len() - 1 {
            value /= Self::STEP;
            unit_index += 1;
        }
        (value, unit_index)
    }

    fn number_text(value: f64, unit_index: usize) -> String {
        if unit_index == 0 || value >= Self::DECIMAL_LIMIT {
            return format!("{value:.0}");
        }
        Self::localized(&format!("{value:.1}"))
    }

    #[must_use]
    pub fn read_mark() -> &'static str {
        UiText::get(TextKey::RateReadMark)
    }

    #[must_use]
    pub fn write_mark() -> &'static str {
        UiText::get(TextKey::RateWriteMark)
    }

    #[must_use]
    pub fn marked_pair(read_bytes_per_second: f64, write_bytes_per_second: f64) -> String {
        format!(
            "{}{} {}{} {}",
            Self::read_mark(),
            Self::megabyte_number(read_bytes_per_second),
            Self::write_mark(),
            Self::megabyte_number(write_bytes_per_second),
            Self::megabyte_unit()
        )
    }

    #[must_use]
    pub fn arrow_pair(down_bytes_per_second: f64, up_bytes_per_second: f64) -> String {
        format!(
            "{}{} {}{} {}",
            Self::DOWN_ARROW,
            Self::megabyte_number(down_bytes_per_second),
            Self::UP_ARROW,
            Self::megabyte_number(up_bytes_per_second),
            Self::megabyte_unit()
        )
    }
}
