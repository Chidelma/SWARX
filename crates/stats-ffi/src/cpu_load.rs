use stats_core::CpuSummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CpuLoad {
    pub total_text: String,
    pub user_text: String,
    pub system_text: String,
    pub total_fraction: f64,
}

impl From<CpuSummary> for CpuLoad {
    fn from(summary: CpuSummary) -> Self {
        Self {
            total_text: summary.total_text().to_owned(),
            user_text: summary.user_text().to_owned(),
            system_text: summary.system_text().to_owned(),
            total_fraction: summary.total_fraction(),
        }
    }
}
