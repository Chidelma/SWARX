#[cfg(target_os = "linux")]
use crate::linux_device_battery_reader::LinuxDeviceBatteryReader as PlatformDeviceBatteryReader;
#[cfg(target_os = "macos")]
use crate::macos_device_battery_reader::MacosDeviceBatteryReader as PlatformDeviceBatteryReader;
#[cfg(target_os = "windows")]
use crate::windows_device_battery_reader::WindowsDeviceBatteryReader as PlatformDeviceBatteryReader;
use crate::{DeviceBattery, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceBatteryReader;

impl DeviceBatteryReader {
    pub fn read(self) -> Result<Vec<DeviceBattery>, ProbeError> {
        PlatformDeviceBatteryReader::read()
    }
}
