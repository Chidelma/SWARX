#![cfg(target_os = "linux")]

use ksni::Tray;
use swarx_gtk::{SwarxTray, TrayEvent, TrayMeter};

#[test]
fn uses_the_application_id() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(
        SwarxTray::new(sender, TrayMeter::Memory).id(),
        "com.chidelma.Swarx.memory"
    );
}

#[test]
fn a_click_asks_to_toggle_the_overview() {
    let (sender, receiver) = async_channel::unbounded();
    let mut tray = SwarxTray::new(sender, TrayMeter::Memory);
    tray.activate(0, 0);
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::ToggleOverview));
}

#[test]
fn the_menu_has_two_actions_and_a_separator() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(SwarxTray::new(sender, TrayMeter::Memory).menu().len(), 3);
}

#[test]
fn a_closed_window_does_not_stop_the_tray() {
    let (sender, receiver) = async_channel::unbounded();
    drop(receiver);
    let mut tray = SwarxTray::new(sender, TrayMeter::Memory);
    tray.activate(0, 0);
    assert_eq!(tray.title(), "Swarx");
}

#[test]
fn the_tool_tip_waits_for_the_first_reading() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(
        SwarxTray::new(sender, TrayMeter::Memory)
            .tool_tip()
            .description,
        "--"
    );
}

#[test]
fn the_tool_tip_shows_the_latest_status_text() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = SwarxTray::new(sender, TrayMeter::Memory);
    tray.set_status_text("CPU 37%, Memory 48%".to_owned());
    assert_eq!(tray.tool_tip().description, "CPU 37%, Memory 48%");
}

#[test]
fn the_tool_tip_is_titled_with_the_meter() {
    let (sender, _receiver) = async_channel::unbounded();
    assert_eq!(
        SwarxTray::new(sender, TrayMeter::Memory).tool_tip().title,
        "Memory"
    );
}

#[test]
fn there_is_no_battery_tray() {
    assert_eq!(TrayMeter::ALL.len(), 5);
}

#[test]
fn a_badge_shows_in_place_of_the_icon() {
    let (sender, _receiver) = async_channel::unbounded();
    let mut tray = SwarxTray::new(sender, TrayMeter::Cpu);
    tray.set_badge(vec![ksni::Icon {
        width: 1,
        height: 1,
        data: vec![255, 0, 0, 0],
    }]);
    assert_eq!(tray.icon_pixmap().len(), 1);
}
