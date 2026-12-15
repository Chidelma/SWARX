use std::sync::Arc;

use stats_core::BatteryMeter;

use crate::{BatteryLoad, BridgeError};

#[derive(Debug, Default, uniffi::Object)]
pub struct BatteryMonitor {
    meter: BatteryMeter,
}

#[uniffi::export]
impl BatteryMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn read_load(&self) -> Result<BatteryLoad, BridgeError> {
        Ok(BatteryLoad::from(self.meter.read()?))
    }
}
