use stats_core::{BatteryMeter, CpuMeter, DiskMeter, GpuMeter, MemorySummary, NetworkMeter};
use stats_probe::{MemoryReader, ProbeError};

use crate::linux::{MeterReadings, ReadingState};

#[derive(Debug)]
pub struct LiveMeters {
    cpu: CpuMeter,
    gpu: GpuMeter,
    network: NetworkMeter,
    disk: DiskMeter,
}

impl LiveMeters {
    #[must_use]
    pub fn start() -> Self {
        Self {
            cpu: CpuMeter::start(),
            gpu: GpuMeter::start(),
            network: NetworkMeter::start(),
            disk: DiskMeter::start(),
        }
    }

    pub fn read(&mut self) -> MeterReadings {
        MeterReadings {
            cpu: ReadingState::from_result(self.cpu.read()),
            gpu: ReadingState::from_result(self.gpu.read()),
            memory: ReadingState::from_result(Self::read_memory()),
            network: ReadingState::from_result(self.network.read()),
            disk: ReadingState::from_result(self.disk.read()),
            battery: ReadingState::from_result(BatteryMeter.read()),
        }
    }

    fn read_memory() -> Result<MemorySummary, ProbeError> {
        let info = MemoryReader.read()?;
        Ok(MemorySummary::from_info(&info))
    }
}
