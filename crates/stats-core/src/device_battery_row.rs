use stats_probe::DeviceBattery;

use crate::PercentFormatter;

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceBatteryRow {
    name: String,
    percent_text: String,
    fraction: f64,
}

impl DeviceBatteryRow {
    #[must_use]
    pub fn from_device(device: &DeviceBattery) -> Self {
        let fraction = PercentFormatter::clamp(device.fraction());
        Self {
            name: device.name().to_owned(),
            percent_text: PercentFormatter::percent(fraction),
            fraction,
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}
