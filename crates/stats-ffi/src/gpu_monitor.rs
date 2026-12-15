use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stats_core::GpuMeter;

use crate::{BridgeError, GpuLoad};

#[derive(Debug, uniffi::Object)]
pub struct GpuMonitor {
    meter: Mutex<GpuMeter>,
}

#[uniffi::export]
impl GpuMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(GpuMeter::start()),
        })
    }

    pub fn read_load(&self) -> Result<GpuLoad, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(GpuLoad::from(summary))
    }
}

impl GpuMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, GpuMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
