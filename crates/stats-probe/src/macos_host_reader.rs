use std::ffi::CStr;
use std::ptr;

use crate::{HostInfo, ProbeError};

pub(crate) struct MacosHostReader;

impl MacosHostReader {
    const MODEL_NAME: &'static CStr = c"hw.model";
    const PROCESSOR_COUNT_NAME: &'static CStr = c"hw.logicalcpu";
    const MEMORY_NAME: &'static CStr = c"hw.memsize";
    const SUCCESS: i32 = 0;

    pub(crate) fn read() -> Result<HostInfo, ProbeError> {
        let model = Self::read_string(Self::MODEL_NAME)?;
        let processor_count = Self::read_u32(Self::PROCESSOR_COUNT_NAME)?;
        let memory_bytes = Self::read_u64(Self::MEMORY_NAME)?;
        Ok(HostInfo::new(model, processor_count, memory_bytes))
    }

    fn read_string(name: &CStr) -> Result<String, ProbeError> {
        let length = Self::read_length(name)?;
        let mut buffer = vec![0_u8; length];
        Self::fill(name, &mut buffer)?;
        Self::decode_string(name, &buffer)
    }

    fn read_u32(name: &CStr) -> Result<u32, ProbeError> {
        let mut bytes = [0_u8; size_of::<u32>()];
        Self::fill(name, &mut bytes)?;
        Ok(u32::from_ne_bytes(bytes))
    }

    fn read_u64(name: &CStr) -> Result<u64, ProbeError> {
        let mut bytes = [0_u8; size_of::<u64>()];
        Self::fill(name, &mut bytes)?;
        Ok(u64::from_ne_bytes(bytes))
    }

    fn read_length(name: &CStr) -> Result<usize, ProbeError> {
        let mut length = 0_usize;
        let status = unsafe {
            libc::sysctlbyname(
                name.as_ptr(),
                ptr::null_mut(),
                &raw mut length,
                ptr::null_mut(),
                0,
            )
        };
        Self::check_status(name, status)?;
        Ok(length)
    }

    fn fill(name: &CStr, buffer: &mut [u8]) -> Result<(), ProbeError> {
        let mut length = buffer.len();
        let status = unsafe {
            libc::sysctlbyname(
                name.as_ptr(),
                buffer.as_mut_ptr().cast(),
                &raw mut length,
                ptr::null_mut(),
                0,
            )
        };
        Self::check_status(name, status)
    }

    fn check_status(name: &CStr, status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(&name.to_string_lossy()))
    }

    fn decode_string(name: &CStr, buffer: &[u8]) -> Result<String, ProbeError> {
        let text = CStr::from_bytes_until_nul(buffer).map_err(|error| {
            ProbeError::invalid_value(&name.to_string_lossy(), &error.to_string())
        })?;
        Ok(text.to_string_lossy().into_owned())
    }
}
