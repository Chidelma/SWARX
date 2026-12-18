use swarx_probe::{DiskCounters, NfsMountStatsParser};

const STATS: &str = "\
device /dev/sda1 mounted on / with fstype ext4
device server:/home mounted on /mnt/home with fstype nfs4 statvers=1.1
\topts:\trw,vers=4.2
\tbytes:\t1000 200 30 4 0 0 0 0
device server:/photo mounted on /mnt/my\\040photos with fstype nfs statvers=1.1
\tbytes:\t5 6 7 8 0 0 0 0
device server:/empty mounted on /mnt/empty with fstype nfs statvers=1.1
device server:/next mounted on /mnt/next with fstype nfs statvers=1.1
\tbytes:\t9 9 9 9 0 0 0 0
";

#[test]
fn adds_normal_and_direct_bytes() {
    assert_eq!(
        NfsMountStatsParser::counters(STATS, "/mnt/home"),
        Some(DiskCounters::new(1030, 204))
    );
}

#[test]
fn finds_a_mount_point_with_a_space() {
    assert_eq!(
        NfsMountStatsParser::counters(STATS, "/mnt/my photos"),
        Some(DiskCounters::new(12, 14))
    );
}

#[test]
fn does_not_take_the_bytes_of_the_next_mount() {
    assert_eq!(NfsMountStatsParser::counters(STATS, "/mnt/empty"), None);
}

#[test]
fn finds_nothing_for_an_unknown_mount() {
    assert_eq!(NfsMountStatsParser::counters(STATS, "/mnt/other"), None);
}
