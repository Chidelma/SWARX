use stats_probe::{BatteryInfo, BatteryReader, ProbeError};

use crate::BatterySummary;

#[derive(Clone, Copy, Debug, Default)]
pub struct BatteryMeter;

impl BatteryMeter {
    const NO_BATTERY_MESSAGE: &'static str = "This computer has no battery";

    pub fn read(self) -> Result<BatterySummary, ProbeError> {
        Self::summarize(BatteryReader.read())
    }

    pub fn summarize(
        reading: Result<Option<BatteryInfo>, ProbeError>,
    ) -> Result<BatterySummary, ProbeError> {
        let info = reading?.ok_or_else(|| ProbeError::unavailable(Self::NO_BATTERY_MESSAGE))?;
        Ok(BatterySummary::from_info(&info))
    }
}
