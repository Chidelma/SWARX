#![cfg(target_os = "linux")]

use swarx_core::{DiskRates, DiskSummary, NetworkRates, NetworkSummary};
use swarx_gtk::{MeterReadings, ReadingState, TrayBadge, TrayMeter, TrayRows};
use swarx_probe::DiskSpace;

#[test]
fn a_waiting_meter_shows_dashes() {
    let rows = TrayMeter::Cpu.rows(&MeterReadings::waiting());
    assert_eq!(rows.top, "--");
    assert_eq!(rows.bottom, "");
}

#[test]
fn the_disk_shows_its_percentage_over_its_read_and_write_speeds() {
    let summary = DiskSummary::from_reading(
        &DiskSpace::new(100 * 1_073_741_824, 25 * 1_073_741_824),
        DiskRates::new(0.0, 0.0).with_peak(1.0),
    );
    let rows = TrayRows::from_state(&ReadingState::Loaded(summary));
    assert_eq!(rows.top, "75%");
    assert_eq!(rows.bottom, "\u{2193}0.00 \u{2191}0.00");
}

#[test]
fn the_network_shows_download_over_upload_without_the_unit() {
    let summary =
        NetworkSummary::from_rates(NetworkRates::new(2_097_152.0, 524_288.0, 2_621_440.0));
    let rows = TrayRows::from_state(&ReadingState::Loaded(summary));
    assert_eq!(rows.top, "\u{2193}2.00");
    assert_eq!(rows.bottom, "\u{2191}0.50");
}

#[test]
fn a_badge_is_a_square_picture() {
    let badge = TrayBadge::render(&TrayMeter::Memory.rows(&MeterReadings::waiting()));
    assert_eq!(badge.len(), 1);
    assert_eq!(badge[0].data.len(), 64 * 64 * 4);
}
