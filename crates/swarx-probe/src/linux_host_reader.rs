use std::fs;

use crate::{HostInfo, ProbeError};

pub(crate) struct LinuxHostReader;

impl LinuxHostReader {
    const MODEL_PATHS: [&'static str; 2] = [
        "/sys/devices/virtual/dmi/id/product_name",
        "/proc/device-tree/model",
    ];
    const FALLBACK_MODEL: &'static str = "Linux";
    const PROCESSOR_COUNT_NAME: &'static str = "_SC_NPROCESSORS_ONLN";
    const MEMORY_NAME: &'static str = "sysinfo";
    const SUCCESS: i32 = 0;

    pub(crate) fn read() -> Result<HostInfo, ProbeError> {
        let model = Self::read_model();
        let processor_count = Self::read_processor_count()?;
        let memory_bytes = Self::read_memory_bytes()?;
        Ok(HostInfo::new(model, processor_count, memory_bytes))
    }

    fn read_model() -> String {
        Self::MODEL_PATHS
            .iter()
            .find_map(|path| Self::read_model_file(path))
            .unwrap_or_else(|| Self::FALLBACK_MODEL.to_owned())
    }

    fn read_model_file(path: &str) -> Option<String> {
        let text = fs::read_to_string(path).ok()?;
        let model =
            text.trim_matches(|character: char| character == '\0' || character.is_whitespace());
        (!model.is_empty()).then(|| model.to_owned())
    }

    fn read_processor_count() -> Result<u32, ProbeError> {
        let count = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
        u32::try_from(count).map_err(|_| ProbeError::last_system_error(Self::PROCESSOR_COUNT_NAME))
    }

    #[allow(clippy::useless_conversion)]
    fn read_memory_bytes() -> Result<u64, ProbeError> {
        let mut info: libc::sysinfo = unsafe { std::mem::zeroed() };
        let status = unsafe { libc::sysinfo(&raw mut info) };
        Self::check_status(status)?;
        Ok(u64::from(info.totalram) * u64::from(info.mem_unit))
    }

    fn check_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::MEMORY_NAME))
    }
}
