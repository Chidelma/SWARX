use swarx_probe::{MountEntry, MountTableParser};

const MOUNTS: &str = "\
/dev/nvme0n1p2 / ext4 rw,relatime 0 0
/dev/nvme0n1p1 /boot/efi vfat rw 0 0
tmpfs /run tmpfs rw 0 0
/dev/loop3 /snap/core/1 squashfs ro 0 0
/dev/sdb1 /media/sam/My\\040Passport exfat rw 0 0
/dev/sdc1 /run/media/sam/BACKUP ext4 rw 0 0
/dev/mapper/vault /mnt/vault ext4 rw 0 0
/dev/sdb1 /media/sam/again exfat rw 0 0
server:/share /mnt/share nfs4 rw 0 0
//nas/media /home/sam/media cifs rw 0 0
proc /proc proc rw 0 0
";

#[test]
fn lists_only_drives_mounted_for_people() {
    let devices: Vec<String> = MountTableParser::listed_drives(MOUNTS)
        .iter()
        .map(|entry| entry.device().to_owned())
        .collect();
    assert_eq!(
        devices,
        [
            "/dev/nvme0n1p2",
            "/dev/sdb1",
            "/dev/sdc1",
            "/dev/mapper/vault",
            "server:/share",
            "//nas/media"
        ]
    );
}

#[test]
fn marks_network_shares() {
    let network: Vec<bool> = MountTableParser::listed_drives(MOUNTS)
        .iter()
        .map(MountEntry::is_network)
        .collect();
    assert_eq!(network, [false, false, false, false, true, true]);
}

#[test]
fn decodes_spaces_in_mount_points() {
    let drives = MountTableParser::listed_drives(MOUNTS);
    assert_eq!(drives[1].mount_point(), "/media/sam/My Passport");
    assert_eq!(drives[1].name(), "My Passport");
}

#[test]
fn keeps_a_backslash_that_is_not_an_escape() {
    let drives = MountTableParser::listed_drives("/dev/sdd1 /media/a\\b ext4 rw 0 0");
    assert_eq!(drives[0].mount_point(), "/media/a\\b");
}

#[test]
fn lists_the_root_drive() {
    let drives = MountTableParser::listed_drives("/dev/sda2 / ext4 rw 0 0");
    assert_eq!(drives[0].mount_point(), "/");
}

#[test]
fn finds_nothing_without_drives() {
    assert!(MountTableParser::listed_drives("tmpfs /run tmpfs rw 0 0").is_empty());
}

#[test]
fn names_a_drive_after_its_folder() {
    let entry = MountEntry::new("/dev/disk7s1".to_owned(), "/Volumes/ANVIL/".to_owned());
    assert_eq!(entry.name(), "ANVIL");
}
