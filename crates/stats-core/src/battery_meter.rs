use stats_probe::{BatteryInfo, BatteryReader, ProbeError};

use crate::{BatterySummary, TextKey, UiText};

#[derive(Clone, Copy, Debug, Default)]
pub struct BatteryMeter;

impl BatteryMeter {
    pub fn read(self) -> Result<BatterySummary, ProbeError> {
        Self::summarize(BatteryReader.read())
    }

    pub fn summarize(
        reading: Result<Option<BatteryInfo>, ProbeError>,
    ) -> Result<BatterySummary, ProbeError> {
        let info = reading?
            .ok_or_else(|| ProbeError::unavailable(UiText::get(TextKey::BatteryMissing)))?;
        Ok(BatterySummary::from_info(&info))
    }
}
