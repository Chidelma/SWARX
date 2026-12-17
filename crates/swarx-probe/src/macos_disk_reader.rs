use std::ffi::CStr;
use std::mem::MaybeUninit;

use core_foundation_sys::dictionary::CFDictionaryRef;

use crate::macos_io_registry::MacosIoRegistry;
use crate::{DiskCounters, DiskSpace, ProbeError};

pub(crate) struct MacosDiskReader;

impl MacosDiskReader {
    const ROOT: &'static CStr = c"/";
    const ROOT_NAME: &'static str = "statfs /";
    pub(crate) const DRIVER_CLASS: &'static CStr = c"IOBlockStorageDriver";
    const STATISTICS_KEY: &'static CStr = c"Statistics";
    const READ_KEY: &'static CStr = c"Bytes (Read)";
    const WRITE_KEY: &'static CStr = c"Bytes (Write)";
    const SUCCESS: i32 = 0;

    pub(crate) fn read_space() -> Result<DiskSpace, ProbeError> {
        let mut info = MaybeUninit::<libc::statfs>::zeroed();
        let status = unsafe { libc::statfs(Self::ROOT.as_ptr(), info.as_mut_ptr()) };
        Self::check_root_status(status)?;
        let info = unsafe { info.assume_init() };
        let block_size = u64::from(info.f_bsize);
        Ok(DiskSpace::new(
            info.f_blocks.saturating_mul(block_size),
            info.f_bavail.saturating_mul(block_size),
        ))
    }

    pub(crate) fn read_counters() -> Result<DiskCounters, ProbeError> {
        let iterator = MacosIoRegistry::matching_services(Self::DRIVER_CLASS)?;
        let counters = Self::sum_drivers(iterator);
        MacosIoRegistry::release(iterator);
        Ok(counters)
    }

    fn check_root_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::ROOT_NAME))
    }

    fn sum_drivers(iterator: u32) -> DiskCounters {
        let mut total = DiskCounters::default();
        while let Some(driver) = MacosIoRegistry::next_service(iterator) {
            total = total.plus(Self::driver_counters(driver));
            MacosIoRegistry::release(driver);
        }
        total
    }

    pub(crate) fn driver_counters(driver: u32) -> DiskCounters {
        let statistics = MacosIoRegistry::copy_property(driver, Self::STATISTICS_KEY);
        let counters = Self::read_statistics(statistics.cast());
        MacosIoRegistry::release_value(statistics);
        counters
    }

    fn read_statistics(statistics: CFDictionaryRef) -> DiskCounters {
        if statistics.is_null() {
            return DiskCounters::default();
        }
        DiskCounters::new(
            Self::number(statistics, Self::READ_KEY),
            Self::number(statistics, Self::WRITE_KEY),
        )
    }

    fn number(statistics: CFDictionaryRef, key: &CStr) -> u64 {
        u64::try_from(MacosIoRegistry::dictionary_number(statistics, key)).unwrap_or_default()
    }
}
