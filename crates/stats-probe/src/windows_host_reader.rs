use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount};
use windows_sys::w;

use crate::{HostInfo, ProbeError};

pub(crate) struct WindowsHostReader;

impl WindowsHostReader {
    const FALLBACK_MODEL: &'static str = "Windows";
    const MODEL_CAPACITY: usize = 256;
    const MODEL_CAPACITY_BYTES: u32 = 512;
    const PROCESSOR_COUNT_NAME: &'static str = "GetActiveProcessorCount";
    const MEMORY_NAME: &'static str = "GlobalMemoryStatusEx";
    const FAILURE: i32 = 0;
    const NO_PROCESSORS: u32 = 0;

    pub(crate) fn read() -> Result<HostInfo, ProbeError> {
        let model = Self::read_model();
        let processor_count = Self::read_processor_count()?;
        let memory_bytes = Self::read_memory_bytes()?;
        Ok(HostInfo::new(model, processor_count, memory_bytes))
    }

    fn read_model() -> String {
        Self::read_registry_model().unwrap_or_else(|| Self::FALLBACK_MODEL.to_owned())
    }

    fn read_registry_model() -> Option<String> {
        let mut buffer = [0_u16; Self::MODEL_CAPACITY];
        let mut size = Self::MODEL_CAPACITY_BYTES;
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
                w!("SystemProductName"),
                RRF_RT_REG_SZ,
                ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &raw mut size,
            )
        };
        (status == ERROR_SUCCESS).then(|| Self::decode_model(&buffer))
    }

    fn decode_model(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
            .trim()
            .to_owned()
    }

    fn read_processor_count() -> Result<u32, ProbeError> {
        let count = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) };
        Self::check_processor_count(count)
    }

    fn check_processor_count(count: u32) -> Result<u32, ProbeError> {
        if count == Self::NO_PROCESSORS {
            return Err(ProbeError::last_system_error(Self::PROCESSOR_COUNT_NAME));
        }
        Ok(count)
    }

    fn read_memory_bytes() -> Result<u64, ProbeError> {
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = u32::try_from(size_of::<MEMORYSTATUSEX>())
            .map_err(|error| ProbeError::invalid_value(Self::MEMORY_NAME, &error.to_string()))?;
        let result = unsafe { GlobalMemoryStatusEx(&raw mut status) };
        Self::check_memory_result(result)?;
        Ok(status.ullTotalPhys)
    }

    fn check_memory_result(result: i32) -> Result<(), ProbeError> {
        if result == Self::FAILURE {
            return Err(ProbeError::last_system_error(Self::MEMORY_NAME));
        }
        Ok(())
    }
}
