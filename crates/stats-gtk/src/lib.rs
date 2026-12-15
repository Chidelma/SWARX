#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{CpuMeter, CpuState, OverviewState, StatsApplication, StatsTray, TrayEvent};
