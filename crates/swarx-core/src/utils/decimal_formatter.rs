use crate::{TextKey, UiText};

pub struct DecimalFormatter;

impl DecimalFormatter {
    const TENTHS_PER_UNIT: u128 = 10;

    #[must_use]
    pub fn tenths(tenths: u128) -> String {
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
