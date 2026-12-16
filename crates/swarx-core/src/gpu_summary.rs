use swarx_probe::GpuUsage;

use crate::{ByteFormatter, CoreFormatter, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct GpuSummary {
    percent_text: String,
    memory_text: String,
    in_use_text: String,
    peak_text: String,
    fraction: f64,
}

impl GpuSummary {
    const UNKNOWN_TEXT: &'static str = "--";

    #[must_use]
    pub fn from_usage(usage: &GpuUsage, peak_fraction: f64) -> Self {
        let fraction = PercentFormatter::clamp(usage.fraction());
        let memory_text = usage
            .memory_bytes()
            .map_or_else(|| Self::UNKNOWN_TEXT.to_owned(), ByteFormatter::size);
        Self {
            percent_text: PercentFormatter::percent(fraction),
            in_use_text: Self::in_use(usage, fraction, &memory_text),
            memory_text,
            peak_text: PercentFormatter::percent(PercentFormatter::clamp(peak_fraction)),
            fraction,
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    fn in_use(usage: &GpuUsage, fraction: f64, memory_text: &str) -> String {
        usage.core_count().map_or_else(
            || memory_text.to_owned(),
            |count| CoreFormatter::in_use(fraction, count as usize),
        )
    }

    #[must_use]
    pub fn in_use_text(&self) -> &str {
        &self.in_use_text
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
