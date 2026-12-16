use swarx_core::{TextKey, UiText};

use crate::linux::{MeterReadings, TrayRows};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayMeter {
    Cpu,
    Gpu,
    Memory,
    Network,
    Disk,
}

impl TrayMeter {
    pub const ALL: [Self; 5] = [
        Self::Cpu,
        Self::Gpu,
        Self::Memory,
        Self::Network,
        Self::Disk,
    ];

    #[must_use]
    pub fn rows(self, readings: &MeterReadings) -> TrayRows {
        match self {
            Self::Cpu => TrayRows::from_state(&readings.cpu),
            Self::Gpu => TrayRows::from_state(&readings.gpu),
            Self::Memory => TrayRows::from_state(&readings.memory),
            Self::Network => TrayRows::from_state(&readings.network),
            Self::Disk => TrayRows::from_state(&readings.disk),
        }
    }

    #[must_use]
    pub fn title(self) -> &'static str {
        UiText::get(self.title_key())
    }

    const fn title_key(self) -> TextKey {
        match self {
            Self::Cpu => TextKey::MeterCpu,
            Self::Gpu => TextKey::MeterGpu,
            Self::Memory => TextKey::MeterMemory,
            Self::Network => TextKey::MeterNetwork,
            Self::Disk => TextKey::MeterDisk,
        }
    }

    #[must_use]
    pub const fn id_suffix(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
            Self::Network => "network",
            Self::Disk => "disk",
        }
    }
}
