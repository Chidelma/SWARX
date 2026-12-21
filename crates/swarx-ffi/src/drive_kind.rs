#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DriveKind {
    Internal,
    External,
    Network,
}

impl From<swarx_probe::DriveKind> for DriveKind {
    fn from(kind: swarx_probe::DriveKind) -> Self {
        match kind {
            swarx_probe::DriveKind::Internal => Self::Internal,
            swarx_probe::DriveKind::External => Self::External,
            swarx_probe::DriveKind::Network => Self::Network,
        }
    }
}
