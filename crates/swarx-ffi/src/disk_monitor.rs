use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use swarx_core::DiskMeter;

use crate::{BridgeError, DiskLoad};

#[derive(Debug, uniffi::Object)]
pub struct DiskMonitor {
    meter: Mutex<DiskMeter>,
}

#[uniffi::export]
impl DiskMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(DiskMeter::start()),
        })
    }

    pub fn read_load(&self) -> Result<DiskLoad, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(DiskLoad::from(summary))
    }
}

impl DiskMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, DiskMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
