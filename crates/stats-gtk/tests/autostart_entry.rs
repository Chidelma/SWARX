#![cfg(target_os = "linux")]

use std::path::PathBuf;

use stats_gtk::AutostartEntry;

fn temporary_folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("stats-autostart-{name}-{}", std::process::id()))
}

#[test]
fn writes_a_desktop_file_when_enabled() {
    let folder = temporary_folder("enable");
    let entry = AutostartEntry::new(&folder, "/opt/stats/stats-gtk");
    entry
        .set_enabled(true)
        .expect("the entry should be written");
    let text = std::fs::read_to_string(folder.join("autostart/stats.desktop"))
        .expect("the file should exist");
    assert!(entry.is_enabled());
    assert!(text.contains("Exec=\"/opt/stats/stats-gtk\""));
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}

#[test]
fn removes_the_desktop_file_when_disabled() {
    let folder = temporary_folder("disable");
    let entry = AutostartEntry::new(&folder, "/opt/stats/stats-gtk");
    entry
        .set_enabled(true)
        .expect("the entry should be written");
    entry
        .set_enabled(false)
        .expect("the entry should be removed");
    assert!(!entry.is_enabled());
    entry
        .set_enabled(false)
        .expect("removing a missing entry is fine");
    std::fs::remove_dir_all(&folder).expect("the test folder should be removed");
}
