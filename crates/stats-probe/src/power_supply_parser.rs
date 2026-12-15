use crate::{BatteryInfo, BatteryState, ProbeError};

pub struct PowerSupplyParser;

impl PowerSupplyParser {
    const NAME: &'static str = "/sys/class/power_supply capacity";
    const PERCENT: f64 = 100.0;

    pub fn parse(capacity: &str, status: &str) -> Result<BatteryInfo, ProbeError> {
        let percent: f64 = capacity.trim().parse().map_err(|_| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("{:?} is not a number", capacity.trim()),
            )
        })?;
        Ok(BatteryInfo::new(
            (percent / Self::PERCENT).clamp(0.0, 1.0),
            BatteryState::from_status_text(status),
            None,
        ))
    }
}
