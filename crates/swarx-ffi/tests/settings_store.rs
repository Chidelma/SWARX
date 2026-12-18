use swarx_ffi::{AppSettings, MeterChoice, SettingsStore};

#[test]
fn saves_and_loads_settings_through_the_bridge() {
    let folder = std::env::temp_dir().join(format!("swarx-ffi-settings-{}", std::process::id()));
    let store = SettingsStore::new(folder.join("settings.txt").to_string_lossy().into_owned());
    let settings = AppSettings {
        hidden_meters: vec![MeterChoice::Gpu],
        tray_meter: MeterChoice::Disk,
        show_icons: false,
        flash_on_jump: true,
        check_updates: false,
    };
    store
        .save(settings.clone())
        .expect("the settings should be saved");
    assert_eq!(store.load(), settings);
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}
