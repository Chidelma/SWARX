use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;

use core_foundation_sys::base::{CFAllocatorRef, CFRelease, CFTypeRef, kCFAllocatorDefault};
use core_foundation_sys::dictionary::{
    CFDictionaryGetValue, CFDictionaryRef, CFMutableDictionaryRef,
};
use core_foundation_sys::number::{CFNumberGetValue, CFNumberRef, kCFNumberSInt64Type};
use core_foundation_sys::string::{CFStringCreateWithCString, CFStringRef, kCFStringEncodingUTF8};

use crate::{DiskCounters, DiskSpace, ProbeError};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingServices(
        main_port: u32,
        matching: CFDictionaryRef,
        iterator: *mut u32,
    ) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: CFStringRef,
        allocator: CFAllocatorRef,
        options: u32,
    ) -> CFTypeRef;
}

pub(crate) struct MacosDiskReader;

impl MacosDiskReader {
    const ROOT: &'static CStr = c"/";
    const ROOT_NAME: &'static str = "statfs /";
    const DRIVER_CLASS: &'static CStr = c"IOBlockStorageDriver";
    const DRIVER_NAME: &'static str = "IOBlockStorageDriver";
    const STATISTICS_KEY: &'static CStr = c"Statistics";
    const READ_KEY: &'static CStr = c"Bytes (Read)";
    const WRITE_KEY: &'static CStr = c"Bytes (Write)";
    const DEFAULT_MAIN_PORT: u32 = 0;
    const NO_OBJECT: u32 = 0;
    const NO_OPTIONS: u32 = 0;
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
        let iterator = Self::matching_drivers()?;
        let counters = Self::sum_drivers(iterator);
        unsafe { IOObjectRelease(iterator) };
        Ok(counters)
    }

    fn check_root_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::ROOT_NAME))
    }

    fn matching_drivers() -> Result<u32, ProbeError> {
        let mut iterator = Self::NO_OBJECT;
        let status = unsafe {
            let matching = IOServiceMatching(Self::DRIVER_CLASS.as_ptr());
            IOServiceGetMatchingServices(Self::DEFAULT_MAIN_PORT, matching, &raw mut iterator)
        };
        Self::check_driver_status(status)?;
        Ok(iterator)
    }

    fn check_driver_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::invalid_value(
            Self::DRIVER_NAME,
            &format!("IOKit returned error {status}"),
        ))
    }

    fn sum_drivers(iterator: u32) -> DiskCounters {
        let mut total = DiskCounters::default();
        while let Some(driver) = Self::next_driver(iterator) {
            total = total.plus(Self::driver_counters(driver));
            unsafe { IOObjectRelease(driver) };
        }
        total
    }

    fn next_driver(iterator: u32) -> Option<u32> {
        let driver = unsafe { IOIteratorNext(iterator) };
        (driver != Self::NO_OBJECT).then_some(driver)
    }

    fn driver_counters(driver: u32) -> DiskCounters {
        let key = Self::create_string(Self::STATISTICS_KEY);
        let statistics = unsafe {
            IORegistryEntryCreateCFProperty(driver, key, kCFAllocatorDefault, Self::NO_OPTIONS)
        };
        unsafe { CFRelease(key.cast()) };
        Self::read_statistics(statistics.cast())
    }

    fn read_statistics(statistics: CFDictionaryRef) -> DiskCounters {
        if statistics.is_null() {
            return DiskCounters::default();
        }
        let counters = DiskCounters::new(
            Self::number(statistics, Self::READ_KEY),
            Self::number(statistics, Self::WRITE_KEY),
        );
        unsafe { CFRelease(statistics.cast()) };
        counters
    }

    fn number(dictionary: CFDictionaryRef, name: &CStr) -> u64 {
        let key = Self::create_string(name);
        let value = unsafe { CFDictionaryGetValue(dictionary, key.cast()) };
        unsafe { CFRelease(key.cast()) };
        Self::number_value(value.cast())
    }

    fn number_value(number: CFNumberRef) -> u64 {
        if number.is_null() {
            return 0;
        }
        let mut value = 0_i64;
        unsafe { CFNumberGetValue(number, kCFNumberSInt64Type, (&raw mut value).cast()) };
        u64::try_from(value).unwrap_or_default()
    }

    fn create_string(text: &CStr) -> CFStringRef {
        unsafe {
            CFStringCreateWithCString(kCFAllocatorDefault, text.as_ptr(), kCFStringEncodingUTF8)
        }
    }
}
