use std::fs;
use std::io;

use crate::{MeminfoParser, MemoryInfo, MemoryPressure, PressureStallParser, ProbeError};

pub(crate) struct LinuxMemoryReader;

impl LinuxMemoryReader {
    const PATH: &'static str = "/proc/meminfo";
    const PRESSURE_PATH: &'static str = "/proc/pressure/memory";

    pub(crate) fn read() -> Result<MemoryInfo, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        MeminfoParser::parse(&text)
    }

    pub(crate) fn read_pressure() -> Result<Option<MemoryPressure>, ProbeError> {
        match fs::read_to_string(Self::PRESSURE_PATH) {
            Ok(text) => PressureStallParser::parse(&text).map(Some),
            Err(error) => Self::missing_means_unknown(error),
        }
    }

    fn missing_means_unknown(error: io::Error) -> Result<Option<MemoryPressure>, ProbeError> {
        if error.kind() == io::ErrorKind::NotFound {
            return Ok(None);
        }
        Err(ProbeError::file(Self::PRESSURE_PATH, error))
    }
}
