use swarx_probe::DriveReader;

#[test]
fn reads_the_drives_of_this_computer() {
    let drives = DriveReader.read().expect("the drives of this computer");
    for drive in &drives {
        assert!(!drive.name().is_empty(), "{drive:?}");
        assert!(
            drive.space().total_bytes() >= drive.space().used_bytes(),
            "{drive:?}"
        );
    }
}
