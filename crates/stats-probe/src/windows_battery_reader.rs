use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

use crate::{BatteryInfo, BatteryState, ProbeError};

pub(crate) struct WindowsBatteryReader;

impl WindowsBatteryReader {
    const NAME: &'static str = "GetSystemPowerStatus";
    const NO_BATTERY_FLAG: u8 = 128;
    const UNKNOWN_FLAG: u8 = 255;
    const CHARGING_FLAG: u8 = 8;
    const PLUGGED_IN: u8 = 1;
    const FULL_PERCENT: u8 = 100;
    const UNKNOWN_SECONDS: u32 = u32::MAX;
    const SECONDS_PER_MINUTE: u32 = 60;
    const PERCENT: f64 = 100.0;
    const FAILURE: i32 = 0;

    pub(crate) fn read() -> Result<Option<BatteryInfo>, ProbeError> {
        let mut status = SYSTEM_POWER_STATUS::default();
        let result = unsafe { GetSystemPowerStatus(&raw mut status) };
        Self::check_result(result)?;
        Ok(Self::battery_of(&status))
    }

    fn check_result(result: i32) -> Result<(), ProbeError> {
        if result != Self::FAILURE {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::NAME))
    }

    fn battery_of(status: &SYSTEM_POWER_STATUS) -> Option<BatteryInfo> {
        if matches!(
            status.BatteryFlag,
            Self::NO_BATTERY_FLAG | Self::UNKNOWN_FLAG
        ) {
            return None;
        }
        Some(BatteryInfo::new(
            (f64::from(status.BatteryLifePercent) / Self::PERCENT).clamp(0.0, 1.0),
            Self::state(status),
            Self::minutes(status.BatteryLifeTime),
        ))
    }

    fn state(status: &SYSTEM_POWER_STATUS) -> BatteryState {
        let plugged_in = status.ACLineStatus == Self::PLUGGED_IN;
        BatteryState::from_flags(
            matches!(
                (plugged_in, status.BatteryLifePercent),
                (true, Self::FULL_PERCENT)
            ),
            status.BatteryFlag & Self::CHARGING_FLAG != 0,
            plugged_in,
        )
    }

    fn minutes(seconds: u32) -> Option<u32> {
        (seconds != Self::UNKNOWN_SECONDS).then_some(seconds / Self::SECONDS_PER_MINUTE)
    }
}
