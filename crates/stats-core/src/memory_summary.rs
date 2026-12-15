use stats_probe::MemoryInfo;

use crate::{ByteFormatter, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct MemorySummary {
    percent_text: String,
    used_text: String,
    available_text: String,
    total_text: String,
    fraction: f64,
}

impl MemorySummary {
    #[must_use]
    pub fn from_info(info: &MemoryInfo) -> Self {
        let fraction = PercentFormatter::clamp(Self::used_fraction(info));
        Self {
            percent_text: PercentFormatter::percent(fraction),
            used_text: ByteFormatter::gigabytes(info.used_bytes()),
            available_text: ByteFormatter::gigabytes(info.available_bytes()),
            total_text: ByteFormatter::gigabytes(info.total_bytes()),
            fraction,
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn used_text(&self) -> &str {
        &self.used_text
    }

    #[must_use]
    pub fn available_text(&self) -> &str {
        &self.available_text
    }

    #[must_use]
    pub fn total_text(&self) -> &str {
        &self.total_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    fn used_fraction(info: &MemoryInfo) -> f64 {
        info.used_bytes() as f64 / info.total_bytes() as f64
    }
}
