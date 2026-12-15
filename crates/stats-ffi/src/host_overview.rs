use stats_core::HostSummary;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HostOverview {
    pub model: String,
    pub processor_count_text: String,
    pub memory_text: String,
}

impl From<HostSummary> for HostOverview {
    fn from(summary: HostSummary) -> Self {
        Self {
            model: summary.model().to_owned(),
            processor_count_text: summary.processor_count_text().to_owned(),
            memory_text: summary.memory_text().to_owned(),
        }
    }
}
