use swarx_probe::DiskSpace;

use crate::{ByteFormatter, DiskRates, PercentFormatter, RateFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct DiskSummary {
    percent_text: String,
    free_text: String,
    used_text: String,
    usage_text: String,
    activity_text: String,
    read_text: String,
    write_text: String,
    fraction: f64,
    read_fraction: f64,
    write_fraction: f64,
}

impl DiskSummary {
    #[must_use]
    pub fn from_reading(space: &DiskSpace, rates: DiskRates) -> Self {
        let fraction = PercentFormatter::clamp(Self::used_fraction(space));
        Self {
            percent_text: PercentFormatter::percent(fraction),
            free_text: ByteFormatter::gigabytes(space.available_bytes()),
            used_text: ByteFormatter::gigabytes(space.used_bytes()),
            usage_text: ByteFormatter::usage(space.used_bytes(), space.total_bytes()),
            activity_text: format!(
                "{} / {}",
                RateFormatter::rate(rates.read_bytes_per_second()),
                RateFormatter::rate(rates.write_bytes_per_second())
            ),
            read_text: RateFormatter::rate(rates.read_bytes_per_second()),
            write_text: RateFormatter::rate(rates.write_bytes_per_second()),
            fraction,
            read_fraction: Self::share(rates.read_bytes_per_second(), &rates),
            write_fraction: Self::share(rates.write_bytes_per_second(), &rates),
        }
    }

    fn share(bytes_per_second: f64, rates: &DiskRates) -> f64 {
        PercentFormatter::clamp(bytes_per_second / rates.peak_bytes_per_second())
    }

    #[must_use]
    pub fn read_text(&self) -> &str {
        &self.read_text
    }

    #[must_use]
    pub fn write_text(&self) -> &str {
        &self.write_text
    }

    #[must_use]
    pub const fn read_fraction(&self) -> f64 {
        self.read_fraction
    }

    #[must_use]
    pub const fn write_fraction(&self) -> f64 {
        self.write_fraction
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
    pub fn used_text(&self) -> &str {
        &self.used_text
    }

    #[must_use]
    pub fn usage_text(&self) -> &str {
        &self.usage_text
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
