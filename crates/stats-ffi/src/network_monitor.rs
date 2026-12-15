use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stats_core::NetworkMeter;

use crate::{BridgeError, NetworkLoad};

#[derive(Debug, uniffi::Object)]
pub struct NetworkMonitor {
    meter: Mutex<NetworkMeter>,
}

#[uniffi::export]
impl NetworkMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            meter: Mutex::new(NetworkMeter::start()),
        })
    }

    pub fn read_load(&self) -> Result<NetworkLoad, BridgeError> {
        let summary = self.lock_meter().read()?;
        Ok(NetworkLoad::from(summary))
    }
}

impl NetworkMonitor {
    fn lock_meter(&self) -> MutexGuard<'_, NetworkMeter> {
        self.meter.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
