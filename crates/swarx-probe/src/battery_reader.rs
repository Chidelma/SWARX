#[cfg(target_os = "linux")]
use crate::linux_battery_reader::LinuxBatteryReader as PlatformBatteryReader;
#[cfg(target_os = "macos")]
use crate::macos_battery_reader::MacosBatteryReader as PlatformBatteryReader;
#[cfg(target_os = "windows")]
use crate::windows_battery_reader::WindowsBatteryReader as PlatformBatteryReader;
use crate::{BatteryInfo, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct BatteryReader;

impl BatteryReader {
    pub fn read(self) -> Result<Option<BatteryInfo>, ProbeError> {
        PlatformBatteryReader::read()
    }
}
