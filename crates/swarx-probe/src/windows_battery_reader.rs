use std::mem::size_of;
use std::ptr::null;

use windows_sys::Win32::System::Power::{
    CallNtPowerInformation, GetSystemPowerStatus, SYSTEM_BATTERY_STATE, SYSTEM_POWER_STATUS,
    SystemBatteryState,
};

use crate::{BatteryInfo, BatteryState, ProbeError, SupplyLevels};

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
    const NT_SUCCESS: i32 = 0;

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
        let state = Self::state(status);
        Some(BatteryInfo::new(
            (f64::from(status.BatteryLifePercent) / Self::PERCENT).clamp(0.0, 1.0),
            state,
            Self::minutes(status.BatteryLifeTime, state),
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

    fn minutes(seconds: u32, state: BatteryState) -> Option<u32> {
        Self::reported_minutes(seconds, state).or_else(|| Self::minutes_from_rate(state))
    }

    fn reported_minutes(seconds: u32, state: BatteryState) -> Option<u32> {
        match state {
            BatteryState::Discharging => Self::minutes_to_empty(seconds),
            _ => None,
        }
    }

    fn minutes_to_empty(seconds: u32) -> Option<u32> {
        (seconds != Self::UNKNOWN_SECONDS).then_some(seconds / Self::SECONDS_PER_MINUTE)
    }

    fn minutes_from_rate(state: BatteryState) -> Option<u32> {
        let battery = Self::read_battery_state()?;
        SupplyLevels::from_numbers(
            f64::from(battery.RemainingCapacity),
            f64::from(battery.MaxCapacity),
            f64::from(battery.Rate.cast_signed()),
        )
        .minutes_remaining(state)
    }

    fn read_battery_state() -> Option<SYSTEM_BATTERY_STATE> {
        let mut battery = SYSTEM_BATTERY_STATE::default();
        let status = unsafe {
            CallNtPowerInformation(
                SystemBatteryState,
                null(),
                0,
                (&raw mut battery).cast(),
                size_of::<SYSTEM_BATTERY_STATE>() as u32,
            )
        };
        (status == Self::NT_SUCCESS).then_some(battery)
    }
}
