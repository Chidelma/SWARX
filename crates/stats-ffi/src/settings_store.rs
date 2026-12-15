use std::sync::Arc;

use stats_core::{SettingsFile, StatsSettings};

use crate::{AppSettings, BridgeError};

#[derive(Debug, uniffi::Object)]
pub struct SettingsStore {
    file: SettingsFile,
}

#[uniffi::export]
impl SettingsStore {
    #[uniffi::constructor]
    #[must_use]
    pub fn new(path: String) -> Arc<Self> {
        Arc::new(Self {
            file: SettingsFile::new(path),
        })
    }

    #[must_use]
    pub fn load(&self) -> AppSettings {
        AppSettings::from(self.file.load())
    }

    pub fn save(&self, settings: AppSettings) -> Result<(), BridgeError> {
        self.file.save(&StatsSettings::from(settings))?;
        Ok(())
    }
}
