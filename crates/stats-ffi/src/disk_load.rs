use stats_core::DiskSummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiskLoad {
    pub percent_text: String,
    pub free_text: String,
    pub activity_text: String,
    pub fraction: f64,
}

impl From<DiskSummary> for DiskLoad {
    fn from(summary: DiskSummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            free_text: summary.free_text().to_owned(),
            activity_text: summary.activity_text().to_owned(),
            fraction: summary.fraction(),
        }
    }
}
