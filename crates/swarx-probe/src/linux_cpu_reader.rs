use std::fs;

use crate::{CpuTimes, ProbeError, ProcStatParser};

pub(crate) struct LinuxCpuReader;

impl LinuxCpuReader {
    const PATH: &'static str = "/proc/stat";

    pub(crate) fn read() -> Result<CpuTimes, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        ProcStatParser::parse(&text)
    }

    pub(crate) fn read_cores() -> Result<Vec<CpuTimes>, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        ProcStatParser::parse_cores(&text)
    }
}
