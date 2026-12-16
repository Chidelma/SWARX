use std::sync::Arc;

use swarx_core::MemoryMeter;

use crate::{BridgeError, MemoryLoad};

#[derive(Debug, Default, uniffi::Object)]
pub struct MemoryMonitor {
    meter: MemoryMeter,
}

#[uniffi::export]
impl MemoryMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn read_load(&self) -> Result<MemoryLoad, BridgeError> {
        Ok(MemoryLoad::from(self.meter.read()?))
    }
}
