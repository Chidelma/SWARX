use swarx_core::CpuSummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CpuLoad {
    pub percent_text: String,
    pub user_text: String,
    pub system_text: String,
    pub fraction: f64,
    pub core_fractions: Vec<f64>,
    pub cores_text: String,
}

impl From<CpuSummary> for CpuLoad {
    fn from(summary: CpuSummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            user_text: summary.user_text().to_owned(),
            system_text: summary.system_text().to_owned(),
            fraction: summary.fraction(),
            core_fractions: summary.core_fractions().to_vec(),
            cores_text: summary.cores_text().to_owned(),
        }
    }
}
