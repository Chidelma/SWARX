use swarx_probe::{MemoryReader, ProbeError};

use crate::MemorySummary;

#[derive(Clone, Copy, Debug, Default)]
pub struct MemoryMeter;

impl MemoryMeter {
    pub fn read(self) -> Result<MemorySummary, ProbeError> {
        let info = MemoryReader.read()?;
        let pressure = MemoryReader.read_pressure()?;
        Ok(MemorySummary::from_reading(&info, pressure))
    }
}
