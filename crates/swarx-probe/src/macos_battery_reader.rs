use std::ffi::CStr;

use crate::macos_io_registry::MacosIoRegistry;
use crate::{BatteryInfo, BatteryState, ProbeError};

pub(crate) struct MacosBatteryReader;

impl MacosBatteryReader {
    const BATTERY_CLASS: &'static CStr = c"AppleSmartBattery";
    const INSTALLED_KEY: &'static CStr = c"BatteryInstalled";
    const CURRENT_KEY: &'static CStr = c"CurrentCapacity";
    const MAXIMUM_KEY: &'static CStr = c"MaxCapacity";
    const CHARGING_KEY: &'static CStr = c"IsCharging";
    const PLUGGED_IN_KEY: &'static CStr = c"ExternalConnected";
    const FULL_KEY: &'static CStr = c"FullyCharged";
    const MINUTES_KEY: &'static CStr = c"TimeRemaining";
    const UNKNOWN_MINUTES: i64 = 65_535;

    pub(crate) fn read() -> Result<Option<BatteryInfo>, ProbeError> {
        let iterator = MacosIoRegistry::matching_services(Self::BATTERY_CLASS)?;
        let battery = MacosIoRegistry::next_service(iterator);
        MacosIoRegistry::release(iterator);
        Ok(battery.and_then(Self::read_service))
    }

    fn read_service(service: u32) -> Option<BatteryInfo> {
        let info = Self::read_installed(service);
        MacosIoRegistry::release(service);
        info
    }

    fn read_installed(service: u32) -> Option<BatteryInfo> {
        if !MacosIoRegistry::property_flag(service, Self::INSTALLED_KEY) {
            return None;
        }
        Some(BatteryInfo::new(
            Self::fraction(service),
            Self::state(service),
            Self::minutes(MacosIoRegistry::property_number(service, Self::MINUTES_KEY)),
        ))
    }

    fn fraction(service: u32) -> f64 {
        let current = MacosIoRegistry::property_number(service, Self::CURRENT_KEY) as f64;
        let maximum = MacosIoRegistry::property_number(service, Self::MAXIMUM_KEY) as f64;
        (current / maximum).clamp(0.0, 1.0)
    }

    fn state(service: u32) -> BatteryState {
        BatteryState::from_flags(
            MacosIoRegistry::property_flag(service, Self::FULL_KEY),
            MacosIoRegistry::property_flag(service, Self::CHARGING_KEY),
            MacosIoRegistry::property_flag(service, Self::PLUGGED_IN_KEY),
        )
    }

    fn minutes(value: i64) -> Option<u32> {
        if !(1..Self::UNKNOWN_MINUTES).contains(&value) {
            return None;
        }
        u32::try_from(value).ok()
    }
}
