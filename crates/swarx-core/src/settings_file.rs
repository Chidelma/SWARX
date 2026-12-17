use std::fs;
use std::path::{Path, PathBuf};

use swarx_probe::ProbeError;

use crate::SwarxSettings;

#[derive(Clone, Debug)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[must_use]
    pub fn load(&self) -> SwarxSettings {
        fs::read_to_string(&self.path).map_or_else(
            |_| SwarxSettings::default(),
            |text| SwarxSettings::from_text(&text),
        )
    }

    pub fn save(&self, settings: &SwarxSettings) -> Result<(), ProbeError> {
        Self::create_folder(self.path.parent())?;
        fs::write(&self.path, settings.to_text())
            .map_err(|error| Self::file_error(&self.path, error))
    }

    fn create_folder(folder: Option<&Path>) -> Result<(), ProbeError> {
        let Some(folder) = folder else {
            return Ok(());
        };
        fs::create_dir_all(folder).map_err(|error| Self::file_error(folder, error))
    }

    fn file_error(path: &Path, error: std::io::Error) -> ProbeError {
        ProbeError::file(&path.to_string_lossy(), error)
    }
}
