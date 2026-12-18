use swarx_core::{DiskSummary, RateFormatter};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DiskLoad {
    pub percent_text: String,
    pub free_text: String,
    pub rates_text: String,
    pub read_mark: String,
    pub write_mark: String,
    pub activity_text: String,
    pub read_text: String,
    pub write_text: String,
    pub fraction: f64,
    pub read_fraction: f64,
    pub write_fraction: f64,
}

impl From<DiskSummary> for DiskLoad {
    fn from(summary: DiskSummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            free_text: summary.free_text().to_owned(),
            rates_text: summary.rates_text().to_owned(),
            read_mark: RateFormatter::read_mark().to_owned(),
            write_mark: RateFormatter::write_mark().to_owned(),
            activity_text: summary.activity_text().to_owned(),
            read_text: summary.read_text().to_owned(),
            write_text: summary.write_text().to_owned(),
            fraction: summary.fraction(),
            read_fraction: summary.read_fraction(),
            write_fraction: summary.write_fraction(),
        }
    }
}
