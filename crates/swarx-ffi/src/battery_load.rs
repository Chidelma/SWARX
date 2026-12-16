use swarx_core::BatterySummary;

use crate::ChargeForecast;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BatteryLoad {
    pub percent_text: String,
    pub state_text: String,
    pub time_text: String,
    pub fraction: f64,
    pub forecast: Option<ChargeForecast>,
}

impl From<BatterySummary> for BatteryLoad {
    fn from(summary: BatterySummary) -> Self {
        Self {
            percent_text: summary.percent_text().to_owned(),
            state_text: summary.state_text().to_owned(),
            time_text: summary.time_text().to_owned(),
            fraction: summary.fraction(),
            forecast: summary.forecast().map(ChargeForecast::from),
        }
    }
}
