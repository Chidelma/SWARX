use crate::{TextKey, UiText};

pub struct RateFormatter;

impl RateFormatter {
    const UNITS: [TextKey; 4] = [
        TextKey::UnitBytesPerSecond,
        TextKey::UnitKilobytesPerSecond,
        TextKey::UnitMegabytesPerSecond,
        TextKey::UnitGigabytesPerSecond,
    ];
    const STEP: f64 = 1024.0;
    const DECIMAL_LIMIT: f64 = 10.0;
    const POINT: char = '.';

    #[must_use]
    pub fn rate(bytes_per_second: f64) -> String {
        let (value, unit_index) = Self::scale(bytes_per_second.max(0.0));
        format!(
            "{} {}",
            Self::number_text(value, unit_index),
            UiText::get(Self::UNITS[unit_index])
        )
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
        format!("{value:.1}").replace(Self::POINT, UiText::get(TextKey::NumberDecimalSeparator))
    }
}
