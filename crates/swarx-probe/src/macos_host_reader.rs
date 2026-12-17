use std::ffi::CStr;

use crate::macos_sysctl::MacosSysctl;
use crate::{HostInfo, ProbeError};

pub(crate) struct MacosHostReader;

impl MacosHostReader {
    const MODEL_NAME: &'static CStr = c"hw.model";
    const PROCESSOR_COUNT_NAME: &'static CStr = c"hw.logicalcpu";
    pub(crate) const MEMORY_NAME: &'static CStr = c"hw.memsize";

    pub(crate) fn read() -> Result<HostInfo, ProbeError> {
        let model = MacosSysctl::read_string(Self::MODEL_NAME)?;
        let processor_count = MacosSysctl::read_u32(Self::PROCESSOR_COUNT_NAME)?;
        let memory_bytes = MacosSysctl::read_u64(Self::MEMORY_NAME)?;
        Ok(HostInfo::new(model, processor_count, memory_bytes))
    }
}
