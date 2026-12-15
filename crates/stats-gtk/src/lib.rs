#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{
    MeterReading, MeterReadings, OverviewState, ReadingState, StatsApplication, StatsTray,
    TrayEvent,
};
