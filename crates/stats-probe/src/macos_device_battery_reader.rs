use std::ffi::CStr;

use crate::macos_io_registry::MacosIoRegistry;
use crate::{DeviceBattery, ProbeError};

pub(crate) struct MacosDeviceBatteryReader;

impl MacosDeviceBatteryReader {
    const SERVICE_CLASS: &'static CStr = c"AppleDeviceManagementHIDEventService";
    const PERCENT_KEY: &'static CStr = c"BatteryPercent";
    const NAME_KEY: &'static CStr = c"Product";
    const UNKNOWN_NAME: &'static str = "Unknown device";
    const PERCENT: f64 = 100.0;

    pub(crate) fn read() -> Result<Vec<DeviceBattery>, ProbeError> {
        let iterator = MacosIoRegistry::matching_services(Self::SERVICE_CLASS)?;
        let devices = Self::collect_devices(iterator);
        MacosIoRegistry::release(iterator);
        Ok(devices)
    }

    fn collect_devices(iterator: u32) -> Vec<DeviceBattery> {
        let mut devices = Vec::new();
        while let Some(service) = MacosIoRegistry::next_service(iterator) {
            devices.extend(Self::read_service(service));
            MacosIoRegistry::release(service);
        }
        devices
    }

    fn read_service(service: u32) -> Option<DeviceBattery> {
        let percent = MacosIoRegistry::property_number_if_present(service, Self::PERCENT_KEY)?;
        let name = MacosIoRegistry::property_text(service, Self::NAME_KEY)
            .unwrap_or_else(|| Self::UNKNOWN_NAME.to_owned());
        Some(DeviceBattery::new(
            name,
            (percent as f64 / Self::PERCENT).clamp(0.0, 1.0),
        ))
    }
}
