use std::sync::Arc;

use stats_core::MemorySummary;
use stats_probe::MemoryReader;

use crate::{BridgeError, MemoryLoad};

#[derive(Debug, Default, uniffi::Object)]
pub struct MemoryMonitor {
    reader: MemoryReader,
}

#[uniffi::export]
impl MemoryMonitor {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn read_load(&self) -> Result<MemoryLoad, BridgeError> {
        let info = self.reader.read()?;
        Ok(MemoryLoad::from(MemorySummary::from_info(&info)))
    }
}
