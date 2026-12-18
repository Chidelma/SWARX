use swarx_core::{MeterKind, SettingsFile, SwarxSettings};

#[test]
fn starts_with_every_meter_shown_and_the_cpu_in_the_tray() {
    let settings = SwarxSettings::default();
    assert!(settings.hidden_meters().is_empty());
    assert_eq!(settings.tray_meter(), MeterKind::Cpu);
    assert!(settings.show_icons());
    assert!(settings.flash_on_jump());
    assert!(settings.check_updates());
}

#[test]
fn reads_back_the_text_it_writes() {
    let settings = SwarxSettings::new(
        vec![MeterKind::Gpu, MeterKind::Disk],
        MeterKind::Memory,
        false,
        false,
    )
    .with_check_updates(false);
    assert_eq!(SwarxSettings::from_text(&settings.to_text()), settings);
}

#[test]
fn keeps_defaults_for_unknown_keys_and_bad_values() {
    let settings = SwarxSettings::from_text(
        "colour=blue\ntray_meter=fan\nshow_icons=maybe\nhidden_meters=gpu, fan\n",
    );
    assert_eq!(
        settings,
        SwarxSettings::new(vec![MeterKind::Gpu], MeterKind::Cpu, true, true)
    );
}

#[test]
fn saves_and_loads_a_settings_file() {
    let folder = std::env::temp_dir().join(format!("swarx-settings-{}", std::process::id()));
    let file = SettingsFile::new(folder.join("nested").join("settings.txt"));
    let settings = SwarxSettings::new(vec![MeterKind::Battery], MeterKind::Network, true, false);
    file.save(&settings).expect("the settings should be saved");
    assert_eq!(file.load(), settings);
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}

#[test]
fn loads_defaults_when_the_file_is_missing() {
    let file = SettingsFile::new(
        std::env::temp_dir()
            .join("swarx-settings-missing")
            .join("settings.txt"),
    );
    assert_eq!(file.load(), SwarxSettings::default());
}
