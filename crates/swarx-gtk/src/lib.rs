#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{
    AutostartEntry, FlashSetting, LoadJumps, MeterReading, MeterReadings, OverviewState,
    ReadingState, SwarxApplication, SwarxTray, TrayBadge, TrayEvent, TrayMeter, TrayRows,
    UpdateFlow, UpdateSetting,
};
