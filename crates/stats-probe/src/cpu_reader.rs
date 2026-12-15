#[cfg(target_os = "linux")]
use crate::linux_cpu_reader::LinuxCpuReader as PlatformCpuReader;
#[cfg(target_os = "macos")]
use crate::macos_cpu_reader::MacosCpuReader as PlatformCpuReader;
#[cfg(target_os = "windows")]
use crate::windows_cpu_reader::WindowsCpuReader as PlatformCpuReader;
use crate::{CpuTimes, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct CpuReader;

impl CpuReader {
    pub fn read(self) -> Result<CpuTimes, ProbeError> {
        PlatformCpuReader::read()
    }

    pub fn read_cores(self) -> Result<Vec<CpuTimes>, ProbeError> {
        PlatformCpuReader::read_cores()
    }
}
