use stats_probe::HostInfo;

use crate::ByteFormatter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostSummary {
    model: String,
    processor_count_text: String,
    memory_text: String,
}

impl HostSummary {
    #[must_use]
    pub fn from_info(info: &HostInfo) -> Self {
        Self {
            model: info.model().to_owned(),
            processor_count_text: info.processor_count().to_string(),
            memory_text: ByteFormatter::gigabytes(info.memory_bytes()),
        }
    }

    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    #[must_use]
    pub fn processor_count_text(&self) -> &str {
        &self.processor_count_text
    }

    #[must_use]
    pub fn memory_text(&self) -> &str {
        &self.memory_text
    }
}
