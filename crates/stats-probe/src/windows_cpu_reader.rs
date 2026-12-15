use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Threading::GetSystemTimes;

use crate::{CpuTimes, ProbeError};

pub(crate) struct WindowsCpuReader;

impl WindowsCpuReader {
    const NAME: &'static str = "GetSystemTimes";
    const FAILURE: i32 = 0;
    const HIGH_PART_SHIFT: u32 = 32;

    pub(crate) fn read() -> Result<CpuTimes, ProbeError> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let result = unsafe { GetSystemTimes(&raw mut idle, &raw mut kernel, &raw mut user) };
        Self::check_result(result)?;
        Ok(Self::to_times(
            Self::ticks(user),
            Self::ticks(kernel),
            Self::ticks(idle),
        ))
    }

    fn check_result(result: i32) -> Result<(), ProbeError> {
        if result == Self::FAILURE {
            return Err(ProbeError::last_system_error(Self::NAME));
        }
        Ok(())
    }

    fn ticks(time: FILETIME) -> u64 {
        (u64::from(time.dwHighDateTime) << Self::HIGH_PART_SHIFT) | u64::from(time.dwLowDateTime)
    }

    fn to_times(user: u64, kernel: u64, idle: u64) -> CpuTimes {
        CpuTimes::new(user, kernel.saturating_sub(idle), idle)
    }
}
