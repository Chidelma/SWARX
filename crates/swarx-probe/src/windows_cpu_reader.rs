use windows_sys::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemProcessorPerformanceInformation,
};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::System::WindowsProgramming::SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION;

use crate::{CpuTimes, ProbeError};

pub(crate) struct WindowsCpuReader;

impl WindowsCpuReader {
    const NAME: &'static str = "GetSystemTimes";
    const CORES_NAME: &'static str = "NtQuerySystemInformation";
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

    pub(crate) fn read_cores() -> Result<Vec<CpuTimes>, ProbeError> {
        let mut entries =
            vec![SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION::default(); Self::processor_count()];
        let entry_size = size_of::<SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION>();
        let mut returned = 0_u32;
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessorPerformanceInformation,
                entries.as_mut_ptr().cast(),
                (entries.len() * entry_size) as u32,
                &raw mut returned,
            )
        };
        Self::check_status(status)?;
        entries.truncate(returned as usize / entry_size);
        Ok(entries.iter().map(Self::entry_times).collect())
    }

    fn processor_count() -> usize {
        let mut info = SYSTEM_INFO::default();
        unsafe { GetSystemInfo(&raw mut info) };
        info.dwNumberOfProcessors as usize
    }

    fn check_status(status: i32) -> Result<(), ProbeError> {
        if status >= 0 {
            return Ok(());
        }
        Err(ProbeError::invalid_value(
            Self::CORES_NAME,
            &format!("it returned status {status:#x}"),
        ))
    }

    fn entry_times(entry: &SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION) -> CpuTimes {
        Self::to_times(
            entry.UserTime.cast_unsigned(),
            entry.KernelTime.cast_unsigned(),
            entry.IdleTime.cast_unsigned(),
        )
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
