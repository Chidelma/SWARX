use crate::windows_memory_status::WindowsMemoryStatus;
use crate::{MemoryInfo, MemoryPressure, ProbeError};

pub(crate) struct WindowsMemoryReader;

impl WindowsMemoryReader {
    pub(crate) fn read() -> Result<MemoryInfo, ProbeError> {
        let status = WindowsMemoryStatus::read()?;
        Ok(MemoryInfo::new(status.ullTotalPhys, status.ullAvailPhys))
    }

    pub(crate) const fn read_pressure() -> Result<Option<MemoryPressure>, ProbeError> {
        Ok(None)
    }
}
