use stats_probe::{NetworkCounters, NetworkReader};

#[test]
fn reads_the_network_counters() {
    assert!(NetworkReader.read().is_ok());
}

#[test]
fn counters_never_go_backwards() {
    let first = NetworkReader.read().expect("counters should be readable");
    let second = NetworkReader.read().expect("counters should be readable");
    assert!(second.received_bytes() >= first.received_bytes());
    assert!(second.sent_bytes() >= first.sent_bytes());
}

#[test]
fn adds_two_sets_of_counters() {
    let total = NetworkCounters::new(1, 2).plus(NetworkCounters::new(10, 20));
    assert_eq!(total, NetworkCounters::new(11, 22));
}
