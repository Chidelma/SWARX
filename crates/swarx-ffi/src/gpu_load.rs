use swarx_core::GpuSummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct GpuLoad {
    pub percent_text: String,
    pub memory_text: String,
    pub in_use_text: String,
    pub peak_text: String,
    pub fraction: f64,
}

impl From<GpuSummary> for GpuLoad {
    fn from(summary: GpuSummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            memory_text: summary.memory_text().to_owned(),
            in_use_text: summary.in_use_text().to_owned(),
            peak_text: summary.peak_text().to_owned(),
            fraction: summary.fraction(),
        }
    }
}
