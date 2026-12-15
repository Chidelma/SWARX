#[cfg(target_os = "linux")]
use crate::linux_host_reader::LinuxHostReader as PlatformHostReader;
#[cfg(target_os = "macos")]
use crate::macos_host_reader::MacosHostReader as PlatformHostReader;
#[cfg(target_os = "windows")]
use crate::windows_host_reader::WindowsHostReader as PlatformHostReader;
use crate::{HostInfo, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct HostReader;

impl HostReader {
    pub fn read(self) -> Result<HostInfo, ProbeError> {
        PlatformHostReader::read()
    }
}
