use crate::{DeviceBattery, ProbeError};

pub struct DeviceBatteryParser;

impl DeviceBatteryParser {
    const NAME: &'static str = "device battery capacity";
    const PERCENT: f64 = 100.0;

    pub fn parse(name: &str, capacity: &str) -> Result<DeviceBattery, ProbeError> {
        let percent: f64 = capacity.trim().parse().map_err(|_| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("{:?} is not a number", capacity.trim()),
            )
        })?;
        Ok(DeviceBattery::new(
            name.trim().to_owned(),
            (percent / Self::PERCENT).clamp(0.0, 1.0),
        ))
    }
}
