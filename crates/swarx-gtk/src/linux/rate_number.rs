pub struct RateNumber;

impl RateNumber {
    const UNIT_SEPARATOR: char = ' ';

    #[must_use]
    pub fn with_arrow(arrow: &str, rate: &str) -> String {
        format!("{arrow}{}", Self::number(rate))
    }

    #[must_use]
    pub fn without_unit(rates: &str) -> String {
        rates
            .rsplit_once(Self::UNIT_SEPARATOR)
            .map_or(rates, |(numbers, _)| numbers)
            .to_owned()
    }

    fn number(rate: &str) -> &str {
        rate.split(Self::UNIT_SEPARATOR).next().unwrap_or(rate)
    }
}
