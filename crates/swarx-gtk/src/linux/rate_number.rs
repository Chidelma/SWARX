pub struct RateNumber;

impl RateNumber {
    const UNIT_SEPARATOR: char = ' ';

    #[must_use]
    pub fn with_arrow(arrow: &str, rate: &str) -> String {
        format!("{arrow}{}", Self::number(rate))
    }

    fn number(rate: &str) -> &str {
        rate.split(Self::UNIT_SEPARATOR).next().unwrap_or(rate)
    }
}
