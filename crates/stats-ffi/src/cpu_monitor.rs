use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stats_core::CpuMeter;

use crate::{BridgeError, CpuLoad};

#[derive(Debug, uniffi::Object)]
pub struct CpuMonitor {
    meter: Mutex<CpuMeter>,
}

#[uniffi::export]
impl CpuMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(CpuMeter::start()),
        })
    }

    pub fn read_load(&self) -> Result<CpuLoad, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(CpuLoad::from(summary))
    }
}

impl CpuMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, CpuMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
