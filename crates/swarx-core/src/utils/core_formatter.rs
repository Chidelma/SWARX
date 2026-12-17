use crate::{DecimalFormatter, TextKey, UiText};

pub struct CoreFormatter;

impl CoreFormatter {
    const TENTHS_PER_CORE: f64 = 10.0;
    const COUNT_NAME: &'static str = "count";

    #[must_use]
    pub fn in_use(fraction: f64, core_count: usize) -> String {
        let count = DecimalFormatter::tenths(Self::tenths_in_use(fraction, core_count));
        UiText::fill(TextKey::HostCoreCount, &[(Self::COUNT_NAME, &count)])
    }

    fn tenths_in_use(fraction: f64, core_count: usize) -> u128 {
        (fraction.clamp(0.0, 1.0) * core_count as f64 * Self::TENTHS_PER_CORE).round() as u128
    }
}
