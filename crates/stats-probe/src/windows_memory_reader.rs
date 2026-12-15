use crate::windows_memory_status::WindowsMemoryStatus;
use crate::{MemoryInfo, ProbeError};

pub(crate) struct WindowsMemoryReader;

impl WindowsMemoryReader {
    pub(crate) fn read() -> Result<MemoryInfo, ProbeError> {
        let status = WindowsMemoryStatus::read()?;
        Ok(MemoryInfo::new(status.ullTotalPhys, status.ullAvailPhys))
    }
}
