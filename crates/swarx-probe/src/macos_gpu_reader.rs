use std::ffi::CStr;

use core_foundation_sys::dictionary::CFDictionaryRef;

use crate::macos_io_registry::MacosIoRegistry;
use crate::{GpuUsage, ProbeError};

#[derive(Debug)]
pub(crate) struct MacosGpuReader;

impl MacosGpuReader {
    const ACCELERATOR_CLASS: &'static CStr = c"IOAccelerator";
    const STATISTICS_KEY: &'static CStr = c"PerformanceStatistics";
    const UTILIZATION_KEY: &'static CStr = c"Device Utilization %";
    const MEMORY_KEY: &'static CStr = c"In use system memory";
    const CORE_COUNT_KEY: &'static CStr = c"gpu-core-count";
    const PERCENT: f64 = 100.0;

    pub(crate) const fn start() -> Self {
        Self
    }

    pub(crate) fn read(&mut self) -> Result<Option<GpuUsage>, ProbeError> {
        let iterator = MacosIoRegistry::matching_services(Self::ACCELERATOR_CLASS)?;
        let usage = MacosIoRegistry::next_service(iterator).and_then(Self::read_service);
        MacosIoRegistry::release(iterator);
        Ok(usage)
    }

    fn read_service(service: u32) -> Option<GpuUsage> {
        let statistics = MacosIoRegistry::copy_property(service, Self::STATISTICS_KEY);
        let cores = MacosIoRegistry::property_number_if_present(service, Self::CORE_COUNT_KEY);
        let usage = Self::usage_of(statistics.cast()).map(|usage| Self::with_cores(usage, cores));
        MacosIoRegistry::release_value(statistics);
        MacosIoRegistry::release(service);
        usage
    }

    fn with_cores(usage: GpuUsage, cores: Option<i64>) -> GpuUsage {
        match cores.and_then(|count| u32::try_from(count).ok()) {
            Some(count) => usage.with_cores(count),
            None => usage,
        }
    }

    fn usage_of(statistics: CFDictionaryRef) -> Option<GpuUsage> {
        if statistics.is_null() {
            return None;
        }
        let percent = MacosIoRegistry::dictionary_number(statistics, Self::UTILIZATION_KEY) as f64;
        let memory = MacosIoRegistry::dictionary_number(statistics, Self::MEMORY_KEY);
        Some(GpuUsage::new(
            (percent / Self::PERCENT).clamp(0.0, 1.0),
            u64::try_from(memory).ok(),
        ))
    }
}
