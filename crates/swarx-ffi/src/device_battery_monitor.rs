use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use swarx_core::DeviceBatteryMeter;

use crate::{BridgeError, DeviceBatteryList};

#[derive(Debug, uniffi::Object)]
pub struct DeviceBatteryMonitor {
    meter: Mutex<DeviceBatteryMeter>,
}

#[uniffi::export]
impl DeviceBatteryMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(DeviceBatteryMeter::new()),
        })
    }

    pub fn read_list(&self) -> Result<DeviceBatteryList, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(DeviceBatteryList::from(summary))
    }
}

impl DeviceBatteryMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, DeviceBatteryMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
