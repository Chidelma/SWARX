use swarx_core::{
    BatteryMeter, CpuMeter, DiskMeter, DriveMeter, GpuMeter, MemoryMeter, MemorySummary,
    NetworkMeter,
};
use swarx_probe::ProbeError;

use crate::linux::{MeterReadings, ReadingState};

#[derive(Debug)]
pub struct LiveMeters {
    cpu: CpuMeter,
    gpu: GpuMeter,
    network: NetworkMeter,
    disk: DiskMeter,
    drives: DriveMeter,
}

impl LiveMeters {
    #[must_use]
    pub fn start() -> Self {
        Self {
            cpu: CpuMeter::start(),
            gpu: GpuMeter::start(),
            network: NetworkMeter::start(),
            disk: DiskMeter::start(),
            drives: DriveMeter::new(),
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
            drives: ReadingState::from_result(self.drives.read()),
        }
    }

    fn read_memory() -> Result<MemorySummary, ProbeError> {
        MemoryMeter.read()
    }
}
