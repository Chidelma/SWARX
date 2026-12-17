#[cfg(target_os = "linux")]
use crate::linux_memory_reader::LinuxMemoryReader as PlatformMemoryReader;
#[cfg(target_os = "macos")]
use crate::macos_memory_reader::MacosMemoryReader as PlatformMemoryReader;
#[cfg(target_os = "windows")]
use crate::windows_memory_reader::WindowsMemoryReader as PlatformMemoryReader;
use crate::{MemoryInfo, MemoryPressure, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryReader;

impl MemoryReader {
    pub fn read(self) -> Result<MemoryInfo, ProbeError> {
        PlatformMemoryReader::read()
    }

    pub fn read_pressure(self) -> Result<Option<MemoryPressure>, ProbeError> {
        PlatformMemoryReader::read_pressure()
    }
}
