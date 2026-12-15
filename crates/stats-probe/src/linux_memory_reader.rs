use std::fs;

use crate::{MeminfoParser, MemoryInfo, ProbeError};

pub(crate) struct LinuxMemoryReader;

impl LinuxMemoryReader {
    const PATH: &'static str = "/proc/meminfo";

    pub(crate) fn read() -> Result<MemoryInfo, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        MeminfoParser::parse(&text)
    }
}
