#[cfg(target_os = "linux")]
use crate::linux_drive_reader::LinuxDriveReader as PlatformDriveReader;
#[cfg(target_os = "macos")]
use crate::macos_drive_reader::MacosDriveReader as PlatformDriveReader;
#[cfg(target_os = "windows")]
use crate::windows_drive_reader::WindowsDriveReader as PlatformDriveReader;
use crate::{DriveInfo, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct DriveReader;

impl DriveReader {
    pub fn read(self) -> Result<Vec<DriveInfo>, ProbeError> {
        PlatformDriveReader::read()
    }
}
