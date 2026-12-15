#![cfg(target_os = "linux")]

use ksni::Tray;
use stats_gtk::{StatsTray, TrayEvent};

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
        "CPU --, GPU --, Memory --, Network --, Disk --, Battery --"
    );
}

#[test]
fn the_tool_tip_shows_the_latest_status_text() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = StatsTray::new(sender);
    tray.set_status_text("CPU 37%, Memory 48%".to_owned());
    assert_eq!(tray.tool_tip().description, "CPU 37%, Memory 48%");
}
