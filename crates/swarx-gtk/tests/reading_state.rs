#![cfg(target_os = "linux")]

use swarx_core::{
    BatterySummary, CpuSummary, CpuUsage, DiskRates, DiskSummary, GpuSummary, MemorySummary,
    NetworkRates, NetworkSummary,
};
use swarx_gtk::{MeterReading, ReadingState};
use swarx_probe::{BatteryInfo, BatteryState, DiskSpace, GpuUsage, MemoryInfo, ProbeError};

#[test]
fn a_reading_shows_its_headline() {
    let state = ReadingState::from_result(Ok(CpuSummary::from_usage(CpuUsage::new(0.25, 0.12))));
    assert_eq!(state.headline_text(), "37%");
}

#[test]
fn waiting_shows_dashes() {
    assert_eq!(ReadingState::<CpuSummary>::Waiting.headline_text(), "--");
}

#[test]
fn a_failure_keeps_its_message() {
    let state: ReadingState<MemorySummary> =
        ReadingState::from_result(Err(ProbeError::invalid_value("/proc/meminfo", "empty")));
    assert_eq!(
        state,
        ReadingState::Failed("the system value /proc/meminfo is not valid: empty".to_owned())
    );
    assert_eq!(state.headline_text(), "unavailable");
}

#[test]
fn cpu_details_are_user_then_system() {
    let summary = CpuSummary::from_usage(CpuUsage::new(0.25, 0.12));
    assert_eq!(summary.detail_values(), ["25%", "12%"]);
}

#[test]
fn memory_details_are_used_then_pressure() {
    let summary = MemorySummary::from_info(&MemoryInfo::new(4_294_967_296, 1_073_741_824));
    assert_eq!(MeterReading::detail_values(&summary), ["3 GB", "Normal"]);
    assert!((MeterReading::fraction(&summary) - 0.75).abs() < f64::EPSILON);
}

#[test]
fn network_details_are_download_then_upload() {
    let summary =
        NetworkSummary::from_rates(NetworkRates::new(2_097_152.0, 524_288.0, 2_621_440.0))
            .with_interface(Some("eth0"));
    assert_eq!(
        MeterReading::detail_values(&summary),
        ["2.00 MB/s", "0.50 MB/s", "eth0"]
    );
    assert!((MeterReading::history_fraction(&summary) - 0.8).abs() < f64::EPSILON);
    assert!(MeterReading::second_fraction(&summary).is_some());
    assert_eq!(
        ReadingState::Loaded(summary).headline_text(),
        "\u{2193}2.00 \u{2191}0.50 MB/s"
    );
}

#[test]
fn disk_details_are_read_then_write_then_free_space() {
    let summary = DiskSummary::from_reading(
        &DiskSpace::new(4_294_967_296, 1_073_741_824),
        DiskRates::new(0.0, 2048.0).with_peak(2048.0),
    );
    assert_eq!(
        MeterReading::detail_values(&summary),
        ["0 B/s", "2.0 KB/s", "1 GB"]
    );
    assert!(MeterReading::history_fraction(&summary).abs() < f64::EPSILON);
    assert_eq!(MeterReading::second_fraction(&summary), Some(1.0));
    assert_eq!(ReadingState::Loaded(summary).headline_text(), "75%");
}

#[test]
fn battery_details_are_state_then_time() {
    let summary =
        BatterySummary::from_info(&BatteryInfo::new(0.5, BatteryState::Charging, Some(45)));
    assert_eq!(
        MeterReading::detail_values(&summary),
        ["Charging", "45 min"]
    );
    assert_eq!(ReadingState::Loaded(summary).headline_text(), "50%");
}

#[test]
fn gpu_details_are_memory_then_peak() {
    let summary = GpuSummary::from_usage(&GpuUsage::new(0.25, None), 0.5);
    assert_eq!(MeterReading::detail_values(&summary), ["--", "50%"]);
    assert_eq!(ReadingState::Loaded(summary).headline_text(), "25%");
}
