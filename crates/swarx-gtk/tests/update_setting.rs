#![cfg(target_os = "linux")]

use swarx_gtk::{FlashSetting, UpdateFlow, UpdateSetting};

#[test]
fn starts_enabled_and_remembers_a_change() {
    let folder = std::env::temp_dir().join(format!("swarx-update-{}", std::process::id()));
    let setting = UpdateSetting::in_folder(&folder);
    assert!(setting.is_enabled());
    setting.set_enabled(false);
    assert!(!UpdateSetting::in_folder(&folder).is_enabled());
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}

#[test]
fn keeps_the_update_choice_when_the_flash_changes() {
    let folder = std::env::temp_dir().join(format!("swarx-update-flash-{}", std::process::id()));
    UpdateSetting::in_folder(&folder).set_enabled(false);
    FlashSetting::in_folder(&folder).set_enabled(false);
    assert!(!UpdateSetting::in_folder(&folder).is_enabled());
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}

#[test]
fn knows_its_own_version() {
    assert!(!UpdateFlow::current_version().is_empty());
}
