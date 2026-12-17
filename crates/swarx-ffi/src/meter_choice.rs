use swarx_core::MeterKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum MeterChoice {
    Cpu,
    Gpu,
    Memory,
    Network,
    Disk,
    Battery,
}

impl From<MeterKind> for MeterChoice {
    fn from(kind: MeterKind) -> Self {
        match kind {
            MeterKind::Cpu => Self::Cpu,
            MeterKind::Gpu => Self::Gpu,
            MeterKind::Memory => Self::Memory,
            MeterKind::Network => Self::Network,
            MeterKind::Disk => Self::Disk,
            MeterKind::Battery => Self::Battery,
        }
    }
}

impl From<MeterChoice> for MeterKind {
    fn from(choice: MeterChoice) -> Self {
        match choice {
            MeterChoice::Cpu => Self::Cpu,
            MeterChoice::Gpu => Self::Gpu,
            MeterChoice::Memory => Self::Memory,
            MeterChoice::Network => Self::Network,
            MeterChoice::Disk => Self::Disk,
            MeterChoice::Battery => Self::Battery,
        }
    }
}
