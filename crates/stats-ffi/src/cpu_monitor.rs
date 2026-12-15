use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stats_core::{CpuSampler, CpuSummary};
use stats_probe::CpuReader;

use crate::{BridgeError, CpuLoad};

#[derive(Debug, uniffi::Object)]
pub struct CpuMonitor {
    reader: CpuReader,
    sampler: Mutex<CpuSampler>,
}

#[uniffi::export]
impl CpuMonitor {
    #[uniffi::constructor]
    pub fn new() -> Result<Arc<Self>, BridgeError> {
        let reader = CpuReader;
        let sampler = CpuSampler::new(reader.read()?);
        Ok(Arc::new(Self {
            reader,
            sampler: Mutex::new(sampler),
        }))
    }

    pub fn read_load(&self) -> Result<CpuLoad, BridgeError> {
        let times = self.reader.read()?;
        let usage = self.lock_sampler().next(times);
        Ok(CpuLoad::from(CpuSummary::from_usage(usage)))
    }
}

impl CpuMonitor {
    fn lock_sampler(&self) -> MutexGuard<'_, CpuSampler> {
        self.sampler.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
