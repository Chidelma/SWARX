#![cfg(target_os = "linux")]

use stats_core::{CpuSummary, CpuUsage};
use stats_gtk::CpuState;

#[test]
fn the_tray_text_shows_the_total_use() {
    let state = CpuState::Loaded(CpuSummary::from_usage(CpuUsage::new(0.25, 0.12)));
    assert_eq!(state.tray_text(), "CPU 37%");
}

#[test]
fn the_tray_text_waits_for_the_first_reading() {
    assert_eq!(CpuState::Waiting.tray_text(), "CPU --");
}

#[test]
fn the_tray_text_says_when_the_cpu_cannot_be_read() {
    assert_eq!(
        CpuState::Failed("no access".to_owned()).tray_text(),
        "CPU unavailable"
    );
}
