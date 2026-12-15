use stats_probe::{NetDevParser, NetworkCounters};

const SAMPLE: &str = "Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo:  999999     100    0    0    0     0          0         0   999999     100    0    0    0     0       0          0
  eth0:    1000      10    0    0    0     0          0         0      400       4    0    0    0     0       0          0
 wlan0:     500       5    0    0    0     0          0         0      100       1    0    0    0     0       0          0
";

#[test]
fn adds_every_interface_except_loopback() {
    let counters = NetDevParser::parse(SAMPLE).expect("the sample should parse");
    assert_eq!(counters, NetworkCounters::new(1500, 500));
}

#[test]
fn reads_no_traffic_without_interfaces() {
    let counters = NetDevParser::parse("header one\nheader two\n").expect("an empty list is valid");
    assert_eq!(counters, NetworkCounters::default());
}

#[test]
fn reports_a_line_without_a_name() {
    let error = NetDevParser::parse("one\ntwo\nbroken line\n").expect_err("the line has no name");
    assert_eq!(
        error.to_string(),
        "the system value /proc/net/dev is not valid: the line \"broken line\" has no interface name"
    );
}

#[test]
fn reports_counters_that_are_not_numbers() {
    let error =
        NetDevParser::parse("one\ntwo\neth0: x 1 2 3 4 5 6 7 8\n").expect_err("x is not a number");
    assert_eq!(
        error.to_string(),
        "the system value /proc/net/dev is not valid: the counters of eth0 are not valid"
    );
}

#[test]
fn lists_each_interface_except_loopback() {
    let text = "Inter-|   Receive\n face |bytes\n    lo: 100 0 0 0 0 0 0 0 100 0 0 0 0 0 0 0\n  eth0: 300 0 0 0 0 0 0 0 200 0 0 0 0 0 0 0\n  wlan0: 10 0 0 0 0 0 0 0 20 0 0 0 0 0 0 0\n";
    let interfaces =
        stats_probe::NetDevParser::parse_interfaces(text).expect("the text should parse");
    let names: Vec<&str> = interfaces
        .iter()
        .map(stats_probe::InterfaceCounters::name)
        .collect();
    assert_eq!(names, vec!["eth0", "wlan0"]);
    assert_eq!(
        stats_probe::InterfaceCounters::busiest(&interfaces)
            .map(stats_probe::InterfaceCounters::name),
        Some("eth0")
    );
}
