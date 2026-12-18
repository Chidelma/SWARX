use swarx_probe::{CifsStatsParser, DiskCounters};

const STATS: &str = "\
Resources in use
CIFS Session: 1
Share (unique mount targets): 2
1) \\\\nas\\media
SMBs: 61
Bytes read: 4096  Bytes written: 512
Open files: 0 total (local), 0 open on server
2) \\\\nas\\backup
SMBs: 3
Bytes read: 10  Bytes written: 20
";

#[test]
fn reads_the_bytes_of_a_share() {
    assert_eq!(
        CifsStatsParser::counters(STATS, "//nas/media"),
        Some(DiskCounters::new(4096, 512))
    );
}

#[test]
fn matches_the_share_without_case() {
    assert_eq!(
        CifsStatsParser::counters(STATS, "//NAS/Backup"),
        Some(DiskCounters::new(10, 20))
    );
}

#[test]
fn finds_nothing_for_an_unknown_share() {
    assert_eq!(CifsStatsParser::counters(STATS, "//nas/other"), None);
}
