use std::time::{Duration, Instant};

use swarx_core::{DriveGroup, DriveMeter, DriveRow, TextKey, UiText};
use swarx_probe::{DiskCounters, DiskSpace, DriveInfo, DriveKind};

const GIGABYTE: u64 = 1_000_000_000;
const MEGABYTE: u64 = 1_048_576;

fn drive(name: &str, read: u64, written: u64) -> DriveInfo {
    DriveInfo::new(
        format!("/dev/{name}"),
        name.to_owned(),
        DiskSpace::new(100 * GIGABYTE, 25 * GIGABYTE),
        Some(DiskCounters::new(read, written)),
    )
}

#[test]
fn shows_the_used_share_of_each_drive() {
    let summary = DriveMeter::new().next(&[drive("Backup", 0, 0)], Instant::now());
    assert_eq!(summary.rows()[0].name(), "Backup");
    assert_eq!(summary.rows()[0].percent_text(), "75%");
    assert!((summary.rows()[0].fraction() - 0.75).abs() < 1e-9);
}

#[test]
fn starts_each_drive_at_no_activity() {
    let summary = DriveMeter::new().next(&[drive("Backup", 5 * MEGABYTE, 0)], Instant::now());
    assert_eq!(summary.rows()[0].read_text(), "0 B/s");
}

#[test]
fn shows_read_and_write_speed_since_the_last_reading() {
    let mut meter = DriveMeter::new();
    let start = Instant::now();
    meter.next(&[drive("Backup", 0, 0)], start);
    let summary = meter.next(
        &[drive("Backup", 2 * MEGABYTE, 4 * MEGABYTE)],
        start + Duration::from_secs(2),
    );
    assert_eq!(summary.rows()[0].read_text(), "1.0 MB/s");
    assert_eq!(summary.rows()[0].write_text(), "2.0 MB/s");
    assert!(summary.rows()[0].has_speed());
}

#[test]
fn has_no_speed_when_a_drive_reports_no_counts() {
    let silent = DriveInfo::new(
        "E:".to_owned(),
        "Card".to_owned(),
        DiskSpace::new(GIGABYTE, GIGABYTE),
        None,
    );
    let summary = DriveMeter::new().next(&[silent], Instant::now());
    assert!(!summary.rows()[0].has_speed());
    assert_eq!(summary.rows()[0].percent_text(), "0%");
}

#[test]
fn lists_drives_by_name() {
    let summary =
        DriveMeter::new().next(&[drive("Zeta", 0, 0), drive("Alpha", 0, 0)], Instant::now());
    let names: Vec<&str> = summary.rows().iter().map(|row| row.name()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
}

#[test]
fn an_empty_list_has_no_rows() {
    assert!(
        DriveMeter::new()
            .next(&[], Instant::now())
            .rows()
            .is_empty()
    );
}

#[test]
fn groups_internal_then_external_then_network_drives() {
    let drives = [
        drive("Share", 0, 0).with_kind(DriveKind::Network),
        drive("Photos", 0, 0),
        drive("System", 0, 0).with_kind(DriveKind::Internal),
        drive("Backup", 0, 0),
    ];
    let groups = DriveMeter::new().next(&drives, Instant::now()).groups();
    let kinds: Vec<DriveKind> = groups.iter().map(DriveGroup::kind).collect();
    let external: Vec<&str> = groups[1].rows().iter().map(DriveRow::name).collect();
    assert_eq!(
        kinds,
        [DriveKind::Internal, DriveKind::External, DriveKind::Network]
    );
    assert_eq!(external, ["Backup", "Photos"]);
}

#[test]
fn leaves_out_a_group_with_no_drives() {
    let groups = DriveMeter::new()
        .next(&[drive("Backup", 0, 0)], Instant::now())
        .groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].kind(), DriveKind::External);
}

#[test]
fn names_each_group() {
    let drives = [
        drive("System", 0, 0).with_kind(DriveKind::Internal),
        drive("Backup", 0, 0),
        drive("Share", 0, 0).with_kind(DriveKind::Network),
    ];
    let groups = DriveMeter::new().next(&drives, Instant::now()).groups();
    let titles: Vec<&str> = groups
        .iter()
        .map(|group| UiText::get(group.title_key()))
        .collect();
    assert_eq!(
        titles,
        [
            UiText::get(TextKey::DriveInternal),
            UiText::get(TextKey::DriveExternal),
            UiText::get(TextKey::DriveNetwork)
        ]
    );
    assert_eq!(UiText::get(TextKey::DriveInternal), "Internal");
}
