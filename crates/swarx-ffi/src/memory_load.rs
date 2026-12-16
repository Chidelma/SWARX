use swarx_core::MemorySummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MemoryLoad {
    pub percent_text: String,
    pub used_text: String,
    pub available_text: String,
    pub total_text: String,
    pub usage_text: String,
    pub pressure_text: String,
    pub fraction: f64,
}

impl From<MemorySummary> for MemoryLoad {
    fn from(summary: MemorySummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            used_text: summary.used_text().to_owned(),
            available_text: summary.available_text().to_owned(),
            total_text: summary.total_text().to_owned(),
            usage_text: summary.usage_text().to_owned(),
            pressure_text: summary.pressure_text().to_owned(),
            fraction: summary.fraction(),
        }
    }
}
