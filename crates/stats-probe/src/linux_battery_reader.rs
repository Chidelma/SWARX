use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{BatteryInfo, PowerSupplyParser, ProbeError, SupplyLevels};

pub(crate) struct LinuxBatteryReader;

impl LinuxBatteryReader {
    const SUPPLY_PATH: &'static str = "/sys/class/power_supply";
    const TYPE_FILE: &'static str = "type";
    const SCOPE_FILE: &'static str = "scope";
    const CAPACITY_FILE: &'static str = "capacity";
    const STATUS_FILE: &'static str = "status";
    const BATTERY_TYPE: &'static str = "Battery";
    const DEVICE_SCOPE: &'static str = "Device";
    const ENERGY_FILES: [&'static str; 3] = ["energy_now", "energy_full", "power_now"];
    const CHARGE_FILES: [&'static str; 3] = ["charge_now", "charge_full", "current_now"];

    pub(crate) fn read() -> Result<Option<BatteryInfo>, ProbeError> {
        Self::find_battery()?
            .map(|path| Self::read_battery(&path))
            .transpose()
    }

    fn find_battery() -> Result<Option<PathBuf>, ProbeError> {
        Ok(Self::supply_folders()?
            .into_iter()
            .find(|path| Self::is_system_battery(path)))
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

    fn is_system_battery(path: &Path) -> bool {
        let kind = Self::read_text(path, Self::TYPE_FILE).unwrap_or_default();
        let scope = Self::read_text(path, Self::SCOPE_FILE).unwrap_or_default();
        matches!((kind.trim(), scope.trim()), (Self::BATTERY_TYPE, scope) if scope != Self::DEVICE_SCOPE)
    }

    fn read_battery(path: &Path) -> Result<BatteryInfo, ProbeError> {
        let capacity = Self::read_required(path, Self::CAPACITY_FILE)?;
        let status = Self::read_required(path, Self::STATUS_FILE)?;
        PowerSupplyParser::parse(&capacity, &status, Self::read_levels(path))
    }

    fn read_levels(path: &Path) -> Option<SupplyLevels> {
        Self::levels_from(path, Self::ENERGY_FILES)
            .or_else(|| Self::levels_from(path, Self::CHARGE_FILES))
    }

    fn levels_from(path: &Path, names: [&str; 3]) -> Option<SupplyLevels> {
        let [now, full, rate] = names.map(|name| Self::read_text(path, name).ok());
        SupplyLevels::parse(&now?, &full?, &rate?)
    }

    fn read_required(path: &Path, name: &str) -> Result<String, ProbeError> {
        let file = path.join(name);
        Self::read_text(path, name)
            .map_err(|error| ProbeError::file(&file.to_string_lossy(), error))
    }

    fn read_text(path: &Path, name: &str) -> io::Result<String> {
        fs::read_to_string(path.join(name))
    }
}
