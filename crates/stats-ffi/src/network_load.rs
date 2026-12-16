use stats_core::NetworkSummary;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NetworkLoad {
    pub headline_text: String,
    pub download_text: String,
    pub upload_text: String,
    pub activity_text: String,
    pub interface_text: String,
    pub fraction: f64,
    pub download_fraction: f64,
    pub upload_fraction: f64,
}

impl From<NetworkSummary> for NetworkLoad {
    fn from(summary: NetworkSummary) -> Self {
        Self {
            headline_text: summary.headline_text().to_owned(),
            download_text: summary.download_text().to_owned(),
            upload_text: summary.upload_text().to_owned(),
            activity_text: summary.activity_text().to_owned(),
            interface_text: summary.interface_text().to_owned(),
            fraction: summary.fraction(),
            download_fraction: summary.download_fraction(),
            upload_fraction: summary.upload_fraction(),
        }
    }
}
