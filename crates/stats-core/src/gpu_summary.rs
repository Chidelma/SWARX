use stats_probe::GpuUsage;

use crate::{ByteFormatter, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct GpuSummary {
    percent_text: String,
    memory_text: String,
    peak_text: String,
    fraction: f64,
}

impl GpuSummary {
    const UNKNOWN_TEXT: &'static str = "--";

    #[must_use]
    pub fn from_usage(usage: &GpuUsage, peak_fraction: f64) -> Self {
        let fraction = PercentFormatter::clamp(usage.fraction());
        Self {
            percent_text: PercentFormatter::percent(fraction),
            memory_text: usage
                .memory_bytes()
                .map_or_else(|| Self::UNKNOWN_TEXT.to_owned(), ByteFormatter::gigabytes),
            peak_text: PercentFormatter::percent(PercentFormatter::clamp(peak_fraction)),
            fraction,
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn memory_text(&self) -> &str {
        &self.memory_text
    }

    #[must_use]
    pub fn peak_text(&self) -> &str {
        &self.peak_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}
