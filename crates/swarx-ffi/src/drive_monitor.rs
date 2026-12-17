use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use swarx_core::DriveMeter;

use crate::{BridgeError, DriveList};

#[derive(Debug, uniffi::Object)]
pub struct DriveMonitor {
    meter: Mutex<DriveMeter>,
}

#[uniffi::export]
impl DriveMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(DriveMeter::new()),
        })
    }

    pub fn read_list(&self) -> Result<DriveList, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(DriveList::from(summary))
    }
}

impl DriveMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, DriveMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
