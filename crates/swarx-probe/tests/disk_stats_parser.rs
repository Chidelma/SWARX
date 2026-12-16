use swarx_probe::{DiskCounters, DiskStatsParser};

const SAMPLE: &str = "   8       0 sda 100 0 2000 0 50 0 4000 0 0 0 0 0 0 0 0
   8       1 sda1 90 0 1800 0 40 0 3000 0 0 0 0 0 0 0 0
   7       0 loop0 10 0 999 0 0 0 0 0 0 0 0 0 0 0 0
 259       0 nvme0n1 5 0 10 0 5 0 20 0 0 0 0 0 0 0 0
";

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn adds_only_the_listed_whole_disks() {
    let counters = DiskStatsParser::parse(SAMPLE, &names(&["sda", "nvme0n1"]))
        .expect("the sample should parse");
    assert_eq!(counters, DiskCounters::new(2010 * 512, 4020 * 512));
}

#[test]
fn reads_nothing_without_listed_disks() {
    let counters = DiskStatsParser::parse(SAMPLE, &[]).expect("the sample should parse");
    assert_eq!(counters, DiskCounters::default());
}

#[test]
fn reports_counters_that_are_not_numbers() {
    let error = DiskStatsParser::parse("8 0 sda 1 0 x 0 1 0 2", &names(&["sda"]))
        .expect_err("x is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /proc/diskstats is not valid: the counters of sda are not valid"
    );
}

#[test]
fn reports_a_short_line_of_a_listed_disk() {
    assert!(DiskStatsParser::parse("8 0 sda 1", &names(&["sda"])).is_err());
}
