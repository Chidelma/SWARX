use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};

use crate::DiskCounters;

pub(crate) struct WindowsDiskPerformance;

impl WindowsDiskPerformance {
    const NO_ACCESS: u32 = 0;
    const FAILURE: i32 = 0;

    pub(crate) fn read(path: &str) -> Option<DiskCounters> {
        let handle = Self::open(path)?;
        let counters = Self::query(handle);
        unsafe { CloseHandle(handle) };
        counters
    }

    pub(crate) fn open(path: &str) -> Option<HANDLE> {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                Self::NO_ACCESS,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            )
        };
        (handle != INVALID_HANDLE_VALUE).then_some(handle)
    }

    fn query(handle: HANDLE) -> Option<DiskCounters> {
        let mut performance = DISK_PERFORMANCE::default();
        let mut returned = 0_u32;
        let status = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_PERFORMANCE,
                ptr::null(),
                0,
                (&raw mut performance).cast(),
                size_of::<DISK_PERFORMANCE>() as u32,
                &raw mut returned,
                ptr::null_mut(),
            )
        };
        (status != Self::FAILURE).then(|| Self::counters_of(&performance))
    }

    fn counters_of(performance: &DISK_PERFORMANCE) -> DiskCounters {
        DiskCounters::new(
            u64::try_from(performance.BytesRead).unwrap_or_default(),
            u64::try_from(performance.BytesWritten).unwrap_or_default(),
        )
    }
}
