use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{DeviceBattery, DeviceBatteryParser, ProbeError};

pub(crate) struct LinuxDeviceBatteryReader;

impl LinuxDeviceBatteryReader {
    const SUPPLY_PATH: &'static str = "/sys/class/power_supply";
    const SCOPE_FILE: &'static str = "scope";
    const CAPACITY_FILE: &'static str = "capacity";
    const MODEL_FILE: &'static str = "model_name";
    const DEVICE_SCOPE: &'static str = "Device";

    pub(crate) fn read() -> Result<Vec<DeviceBattery>, ProbeError> {
        Self::supply_folders()?
            .iter()
            .filter(|path| Self::is_device(path))
            .map(|path| Self::read_device(path))
            .collect()
    }

    fn supply_folders() -> Result<Vec<PathBuf>, ProbeError> {
        match fs::read_dir(Self::SUPPLY_PATH) {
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
        Err(ProbeError::file(Self::SUPPLY_PATH, error))
    }

    fn is_device(path: &Path) -> bool {
        Self::read_text(path, Self::SCOPE_FILE)
            .is_ok_and(|scope| scope.trim() == Self::DEVICE_SCOPE)
    }

    fn read_device(path: &Path) -> Result<DeviceBattery, ProbeError> {
        let capacity_path = path.join(Self::CAPACITY_FILE);
        let capacity = fs::read_to_string(&capacity_path)
            .map_err(|error| ProbeError::file(&capacity_path.to_string_lossy(), error))?;
        DeviceBatteryParser::parse(&Self::device_name(path), &capacity)
    }

    fn device_name(path: &Path) -> String {
        Self::read_text(path, Self::MODEL_FILE).unwrap_or_else(|_| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
    }

    fn read_text(path: &Path, name: &str) -> io::Result<String> {
        fs::read_to_string(path.join(name))
    }
}
