use stats_core::{BatterySummary, CpuSummary, DiskSummary, MemorySummary, NetworkSummary};

use crate::linux::ReadingState;

#[derive(Clone, Debug, PartialEq)]
pub struct MeterReadings {
    pub cpu: ReadingState<CpuSummary>,
    pub memory: ReadingState<MemorySummary>,
    pub network: ReadingState<NetworkSummary>,
    pub disk: ReadingState<DiskSummary>,
    pub battery: ReadingState<BatterySummary>,
}

impl MeterReadings {
    #[must_use]
    pub const fn waiting() -> Self {
        Self {
            cpu: ReadingState::Waiting,
            memory: ReadingState::Waiting,
            network: ReadingState::Waiting,
            disk: ReadingState::Waiting,
            battery: ReadingState::Waiting,
        }
    }

    #[must_use]
    pub fn status_text(&self) -> String {
        format!(
            "CPU {}, Memory {}, Network {}, Disk {}, Battery {}",
            self.cpu.headline_text(),
            self.memory.headline_text(),
            self.network.headline_text(),
            self.disk.headline_text(),
            self.battery.headline_text()
        )
    }
}
