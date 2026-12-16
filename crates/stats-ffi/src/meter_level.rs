use stats_core::LoadLevel;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum MeterLevel {
    Normal,
    High,
    Critical,
}

impl From<LoadLevel> for MeterLevel {
    fn from(level: LoadLevel) -> Self {
        match level {
            LoadLevel::Normal => Self::Normal,
            LoadLevel::High => Self::High,
            LoadLevel::Critical => Self::Critical,
        }
    }
}
