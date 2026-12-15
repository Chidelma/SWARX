use crate::{CpuUsage, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct CpuSummary {
    total_text: String,
    user_text: String,
    system_text: String,
    total_fraction: f64,
}

impl CpuSummary {
    #[must_use]
    pub fn from_usage(usage: CpuUsage) -> Self {
        let total_fraction = PercentFormatter::clamp(usage.total_fraction());
        Self {
            total_text: PercentFormatter::percent(total_fraction),
            user_text: PercentFormatter::percent(usage.user_fraction()),
            system_text: PercentFormatter::percent(usage.system_fraction()),
            total_fraction,
        }
    }

    #[must_use]
    pub fn total_text(&self) -> &str {
        &self.total_text
    }

    #[must_use]
    pub fn user_text(&self) -> &str {
        &self.user_text
    }

    #[must_use]
    pub fn system_text(&self) -> &str {
        &self.system_text
    }

    #[must_use]
    pub const fn total_fraction(&self) -> f64 {
        self.total_fraction
    }
}
