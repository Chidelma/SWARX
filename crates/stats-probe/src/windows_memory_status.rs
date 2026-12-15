use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use crate::ProbeError;

pub(crate) struct WindowsMemoryStatus;

impl WindowsMemoryStatus {
    const NAME: &'static str = "GlobalMemoryStatusEx";
    const FAILURE: i32 = 0;

    pub(crate) fn read() -> Result<MEMORYSTATUSEX, ProbeError> {
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = u32::try_from(size_of::<MEMORYSTATUSEX>())
            .map_err(|error| ProbeError::invalid_value(Self::NAME, &error.to_string()))?;
        let result = unsafe { GlobalMemoryStatusEx(&raw mut status) };
        Self::check_result(result)?;
        Ok(status)
    }

    fn check_result(result: i32) -> Result<(), ProbeError> {
        if result == Self::FAILURE {
            return Err(ProbeError::last_system_error(Self::NAME));
        }
        Ok(())
    }
}
