#[cfg(target_os = "linux")]
use crate::linux_disk_reader::LinuxDiskReader as PlatformDiskReader;
#[cfg(target_os = "macos")]
use crate::macos_disk_reader::MacosDiskReader as PlatformDiskReader;
#[cfg(target_os = "windows")]
use crate::windows_disk_reader::WindowsDiskReader as PlatformDiskReader;
use crate::{DiskCounters, DiskSpace, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct DiskReader;

impl DiskReader {
    pub fn read_space(self) -> Result<DiskSpace, ProbeError> {
        PlatformDiskReader::read_space()
    }

    pub fn read_counters(self) -> Result<DiskCounters, ProbeError> {
        PlatformDiskReader::read_counters()
    }
}
