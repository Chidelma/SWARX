use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{DrmGpuParser, GpuUsage, ProbeError};

#[derive(Debug)]
pub(crate) struct LinuxGpuReader;

impl LinuxGpuReader {
    const DRM_PATH: &'static str = "/sys/class/drm";
    const BUSY_FILE: &'static str = "device/gpu_busy_percent";
    const MEMORY_FILE: &'static str = "device/mem_info_vram_used";

    pub(crate) const fn start() -> Self {
        Self
    }

    pub(crate) fn read(&mut self) -> Result<Option<GpuUsage>, ProbeError> {
        Self::find_card()?
            .map(|card| Self::read_card(&card))
            .transpose()
    }

    fn find_card() -> Result<Option<PathBuf>, ProbeError> {
        Ok(Self::drm_folders()?
            .into_iter()
            .find(|path| path.join(Self::BUSY_FILE).exists()))
    }

    fn drm_folders() -> Result<Vec<PathBuf>, ProbeError> {
        match fs::read_dir(Self::DRM_PATH) {
            Ok(entries) => Ok(entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect()),
            Err(error) => Self::missing_means_empty(error),
        }
    }

    fn missing_means_empty(error: io::Error) -> Result<Vec<PathBuf>, ProbeError> {
        if error.kind() == io::ErrorKind::NotFound {
            return Ok(Vec::new());
        }
        Err(ProbeError::file(Self::DRM_PATH, error))
    }

    fn read_card(card: &Path) -> Result<GpuUsage, ProbeError> {
        let busy_path = card.join(Self::BUSY_FILE);
        let busy = fs::read_to_string(&busy_path)
            .map_err(|error| ProbeError::file(&busy_path.to_string_lossy(), error))?;
        let memory = fs::read_to_string(card.join(Self::MEMORY_FILE)).ok();
        DrmGpuParser::parse(&busy, memory.as_deref())
    }
}
