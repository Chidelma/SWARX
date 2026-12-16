#[cfg(target_os = "linux")]
use crate::linux_gpu_reader::LinuxGpuReader as PlatformGpuReader;
#[cfg(target_os = "macos")]
use crate::macos_gpu_reader::MacosGpuReader as PlatformGpuReader;
#[cfg(target_os = "windows")]
use crate::windows_gpu_reader::WindowsGpuReader as PlatformGpuReader;
use crate::{GpuUsage, ProbeError};

#[derive(Debug)]
pub struct GpuReader {
    platform: PlatformGpuReader,
}

impl GpuReader {
    #[must_use]
    pub fn start() -> Self {
        Self {
            platform: PlatformGpuReader::start(),
        }
    }

    pub fn read(&mut self) -> Result<Option<GpuUsage>, ProbeError> {
        self.platform.read()
    }
}
