use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};
use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;

use crate::{DiskCounters, DiskSpace, ProbeError};

pub(crate) struct WindowsDiskReader;

impl WindowsDiskReader {
    const SPACE_NAME: &'static str = "GetDiskFreeSpaceExW";
    const DIRECTORY_NAME: &'static str = "GetSystemWindowsDirectoryW";
    const COUNTERS_NAME: &'static str = "IOCTL_DISK_PERFORMANCE";
    const PATH_CAPACITY: usize = 260;
    const DRIVE_ROOT_LENGTH: usize = 3;
    const MAXIMUM_DRIVES: u32 = 16;
    const NO_ACCESS: u32 = 0;
    const FAILURE: i32 = 0;

    pub(crate) fn read_space() -> Result<DiskSpace, ProbeError> {
        let root = Self::system_drive_root()?;
        let mut available = 0_u64;
        let mut total = 0_u64;
        let status = unsafe {
            GetDiskFreeSpaceExW(
                root.as_ptr(),
                &raw mut available,
                &raw mut total,
                ptr::null_mut(),
            )
        };
        Self::check_status(status, Self::SPACE_NAME)?;
        Ok(DiskSpace::new(total, available))
    }

    pub(crate) fn read_counters() -> Result<DiskCounters, ProbeError> {
        let drives: Vec<DiskCounters> = (0..Self::MAXIMUM_DRIVES)
            .filter_map(Self::drive_counters)
            .collect();
        Self::sum_drives(&drives)
    }

    fn system_drive_root() -> Result<Vec<u16>, ProbeError> {
        let mut buffer = [0_u16; Self::PATH_CAPACITY];
        let length =
            unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
        Self::check_directory_length(length)?;
        let mut root = buffer[..Self::DRIVE_ROOT_LENGTH].to_vec();
        root.push(0);
        Ok(root)
    }

    fn check_directory_length(length: u32) -> Result<(), ProbeError> {
        if length as usize >= Self::DRIVE_ROOT_LENGTH {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::DIRECTORY_NAME))
    }

    fn check_status(status: i32, name: &str) -> Result<(), ProbeError> {
        if status != Self::FAILURE {
            return Ok(());
        }
        Err(ProbeError::last_system_error(name))
    }

    fn sum_drives(drives: &[DiskCounters]) -> Result<DiskCounters, ProbeError> {
        if drives.is_empty() {
            return Err(ProbeError::unavailable(
                "Windows did not report disk activity for any drive",
            ));
        }
        Ok(drives
            .iter()
            .fold(DiskCounters::default(), |total, drive| total.plus(*drive)))
    }

    fn drive_counters(index: u32) -> Option<DiskCounters> {
        let handle = Self::open_drive(index)?;
        let counters = Self::query_performance(handle);
        unsafe { CloseHandle(handle) };
        counters
    }

    fn open_drive(index: u32) -> Option<HANDLE> {
        let path: Vec<u16> = format!("\\\\.\\PhysicalDrive{index}")
            .encode_utf16()
            .chain([0])
            .collect();
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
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

    fn query_performance(handle: HANDLE) -> Option<DiskCounters> {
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
        Self::check_status(status, Self::COUNTERS_NAME)
            .ok()
            .map(|()| Self::counters_of(&performance))
    }

    fn counters_of(performance: &DISK_PERFORMANCE) -> DiskCounters {
        DiskCounters::new(
            u64::try_from(performance.BytesRead).unwrap_or_default(),
            u64::try_from(performance.BytesWritten).unwrap_or_default(),
        )
    }
}
