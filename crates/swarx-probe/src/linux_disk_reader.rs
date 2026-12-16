use std::ffi::CStr;
use std::fs;
use std::mem::MaybeUninit;
use std::path::Path;

use crate::{DiskCounters, DiskSpace, DiskStatsParser, ProbeError};

pub(crate) struct LinuxDiskReader;

impl LinuxDiskReader {
    const ROOT: &'static CStr = c"/";
    const ROOT_NAME: &'static str = "statvfs /";
    const SWARX_PATH: &'static str = "/proc/diskstats";
    const BLOCK_PATH: &'static str = "/sys/block";
    const DEVICE_FOLDER: &'static str = "device";
    const SUCCESS: i32 = 0;

    pub(crate) fn read_space() -> Result<DiskSpace, ProbeError> {
        let mut info = MaybeUninit::<libc::statvfs>::zeroed();
        let status = unsafe { libc::statvfs(Self::ROOT.as_ptr(), info.as_mut_ptr()) };
        Self::check_status(status)?;
        let info = unsafe { info.assume_init() };
        Ok(DiskSpace::new(
            info.f_blocks.saturating_mul(info.f_frsize),
            info.f_bavail.saturating_mul(info.f_frsize),
        ))
    }

    pub(crate) fn read_counters() -> Result<DiskCounters, ProbeError> {
        let text = fs::read_to_string(Self::SWARX_PATH)
            .map_err(|error| ProbeError::file(Self::SWARX_PATH, error))?;
        DiskStatsParser::parse(&text, &Self::physical_disk_names()?)
    }

    fn check_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::ROOT_NAME))
    }

    fn physical_disk_names() -> Result<Vec<String>, ProbeError> {
        let entries = fs::read_dir(Self::BLOCK_PATH)
            .map_err(|error| ProbeError::file(Self::BLOCK_PATH, error))?;
        Ok(entries
            .filter_map(Result::ok)
            .filter(|entry| Self::has_device(&entry.path()))
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect())
    }

    fn has_device(path: &Path) -> bool {
        path.join(Self::DEVICE_FOLDER).exists()
    }
}
