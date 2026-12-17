#![cfg(target_os = "linux")]

use swarx_gtk::{FlashSetting, LoadJumps, MeterReadings};

#[test]
fn starts_enabled_and_remembers_a_change() {
    let folder = std::env::temp_dir().join(format!("swarx-flash-{}", std::process::id()));
    let setting = FlashSetting::in_folder(&folder);
    assert!(setting.is_enabled());
    setting.set_enabled(false);
    assert!(!FlashSetting::in_folder(&folder).is_enabled());
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}

#[test]
fn sees_no_jump_while_every_meter_waits() {
    let mut jumps = LoadJumps::new();
    assert!(!jumps.next(&MeterReadings::waiting()));
    assert!(!jumps.next(&MeterReadings::waiting()));
}
