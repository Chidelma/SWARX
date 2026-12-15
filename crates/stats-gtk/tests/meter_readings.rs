#![cfg(target_os = "linux")]

use stats_core::{CpuSummary, CpuUsage};
use stats_gtk::{MeterReadings, ReadingState};

#[test]
fn waiting_readings_show_dashes_for_every_meter() {
    assert_eq!(
        MeterReadings::waiting().status_text(),
        "CPU --, GPU --, Memory --, Network --, Disk --, Battery --"
    );
}

#[test]
fn the_status_text_names_each_meter() {
    let readings = MeterReadings {
        cpu: ReadingState::Loaded(CpuSummary::from_usage(CpuUsage::new(0.25, 0.12))),
        memory: ReadingState::Failed("no access".to_owned()),
        ..MeterReadings::waiting()
    };
    assert_eq!(
        readings.status_text(),
        "CPU 37%, GPU --, Memory unavailable, Network --, Disk --, Battery --"
    );
}
