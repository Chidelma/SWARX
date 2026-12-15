#![cfg(target_os = "linux")]

use ksni::Tray;
use stats_core::{CpuSummary, CpuUsage, MemorySummary, NetworkSummary};
use stats_gtk::{ReadingState, StatsTray, TrayEvent};

#[test]
fn uses_the_application_id() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(StatsTray::new(sender).id(), "com.chidelma.Stats");
}

#[test]
fn a_click_asks_to_toggle_the_overview() {
    let (sender, receiver) = async_channel::unbounded();
    let mut tray = StatsTray::new(sender);
    tray.activate(0, 0);
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::ToggleOverview));
}

#[test]
fn the_menu_has_two_actions_and_a_separator() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(StatsTray::new(sender).menu().len(), 3);
}

#[test]
fn a_closed_window_does_not_stop_the_tray() {
    let (sender, receiver) = async_channel::unbounded();
    drop(receiver);
    let mut tray = StatsTray::new(sender);
    tray.activate(0, 0);
    assert_eq!(tray.title(), "Stats");
}

#[test]
fn the_tool_tip_waits_for_the_first_reading() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(
        StatsTray::new(sender).tool_tip().description,
        "CPU --, Memory --, Network --"
    );
}

#[test]
fn the_tool_tip_shows_the_latest_status_text() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = StatsTray::new(sender);
    tray.set_status_text("CPU 37%, Memory 48%".to_owned());
    assert_eq!(tray.tool_tip().description, "CPU 37%, Memory 48%");
}

#[test]
fn the_status_text_names_each_meter() {
    let cpu = ReadingState::Loaded(CpuSummary::from_usage(CpuUsage::new(0.25, 0.12)));
    let memory: ReadingState<MemorySummary> = ReadingState::Failed("no access".to_owned());
    let network: ReadingState<NetworkSummary> = ReadingState::Waiting;
    assert_eq!(
        StatsTray::status_text(&cpu, &memory, &network),
        "CPU 37%, Memory unavailable, Network --"
    );
}
