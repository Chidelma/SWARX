use std::ptr;

use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;

use crate::windows_disk_performance::WindowsDiskPerformance;
use crate::{DiskCounters, DiskSpace, ProbeError};

pub(crate) struct WindowsDiskReader;

impl WindowsDiskReader {
    const SPACE_NAME: &'static str = "GetDiskFreeSpaceExW";
    const DIRECTORY_NAME: &'static str = "GetSystemWindowsDirectoryW";
    const PATH_CAPACITY: usize = 260;
    const DRIVE_ROOT_LENGTH: usize = 3;
    const MAXIMUM_DRIVES: u32 = 16;
    const FAILURE: i32 = 0;

    pub(crate) fn read_space() -> Result<DiskSpace, ProbeError> {
        let root = Self::system_drive_root()?;
        Self::space_of(&root).ok_or_else(|| ProbeError::last_system_error(Self::SPACE_NAME))
    }

    pub(crate) fn read_counters() -> Result<DiskCounters, ProbeError> {
        let drives: Vec<DiskCounters> = (0..Self::MAXIMUM_DRIVES)
            .filter_map(|index| {
                WindowsDiskPerformance::read(&format!("\\\\.\\PhysicalDrive{index}"))
            })
            .collect();
        Self::sum_drives(&drives)
    }

    pub(crate) fn space_of(root: &[u16]) -> Option<DiskSpace> {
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
        (status != Self::FAILURE).then(|| DiskSpace::new(total, available))
    }

    pub(crate) fn system_drive_root() -> Result<Vec<u16>, ProbeError> {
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
}
