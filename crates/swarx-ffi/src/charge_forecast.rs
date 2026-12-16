use swarx_core::BatteryForecast;

use crate::GraphCoordinate;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChargeForecast {
    pub minutes_left: u32,
    pub filling: bool,
    pub points: Vec<GraphCoordinate>,
}

impl ChargeForecast {
    const UNIT: f64 = 1.0;
}

impl From<BatteryForecast> for ChargeForecast {
    fn from(forecast: BatteryForecast) -> Self {
        Self {
            minutes_left: forecast.minutes_left(),
            filling: forecast.filling(),
            points: forecast
                .area_points(Self::UNIT, Self::UNIT)
                .into_iter()
                .map(GraphCoordinate::from)
                .collect(),
        }
    }
}
