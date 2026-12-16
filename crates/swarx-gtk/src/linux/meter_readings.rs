use swarx_core::{
    BatterySummary, CpuSummary, DeviceBatterySummary, DiskSummary, GpuSummary, MemorySummary,
    NetworkSummary, TextKey, UiText,
};

use crate::linux::ReadingState;

#[derive(Clone, Debug, PartialEq)]
pub struct MeterReadings {
    pub cpu: ReadingState<CpuSummary>,
    pub gpu: ReadingState<GpuSummary>,
    pub memory: ReadingState<MemorySummary>,
    pub network: ReadingState<NetworkSummary>,
    pub disk: ReadingState<DiskSummary>,
    pub battery: ReadingState<BatterySummary>,
    pub devices: ReadingState<DeviceBatterySummary>,
}

impl MeterReadings {
    #[must_use]
    pub const fn waiting() -> Self {
        Self {
            cpu: ReadingState::Waiting,
            gpu: ReadingState::Waiting,
            memory: ReadingState::Waiting,
            network: ReadingState::Waiting,
            disk: ReadingState::Waiting,
            battery: ReadingState::Waiting,
            devices: ReadingState::Waiting,
        }
    }

    #[must_use]
    pub fn status_text(&self) -> String {
        UiText::fill(
            TextKey::TrayStatus,
            &[
                ("cpu", &self.cpu.headline_text()),
                ("gpu", &self.gpu.headline_text()),
                ("memory", &self.memory.headline_text()),
                ("network", &self.network.headline_text()),
                ("disk", &self.disk.headline_text()),
                ("battery", &self.battery.headline_text()),
            ],
        )
    }
}
