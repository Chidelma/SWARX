use stats_probe::DiskSpace;

use crate::{ByteFormatter, DiskRates, PercentFormatter, RateFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct DiskSummary {
    percent_text: String,
    free_text: String,
    activity_text: String,
    fraction: f64,
}

impl DiskSummary {
    #[must_use]
    pub fn from_reading(space: &DiskSpace, rates: DiskRates) -> Self {
        let fraction = PercentFormatter::clamp(Self::used_fraction(space));
        Self {
            percent_text: PercentFormatter::percent(fraction),
            free_text: ByteFormatter::gigabytes(space.available_bytes()),
            activity_text: format!(
                "{} / {}",
                RateFormatter::rate(rates.read_bytes_per_second()),
                RateFormatter::rate(rates.write_bytes_per_second())
            ),
            fraction,
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn free_text(&self) -> &str {
        &self.free_text
    }

    #[must_use]
    pub fn activity_text(&self) -> &str {
        &self.activity_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    fn used_fraction(space: &DiskSpace) -> f64 {
        space.used_bytes() as f64 / space.total_bytes() as f64
    }
}
