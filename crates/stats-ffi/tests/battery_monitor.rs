use stats_ffi::BatteryMonitor;

#[test]
fn reads_the_battery_or_says_there_is_none() {
    let text = BatteryMonitor::new()
        .read_load()
        .map_or_else(|error| error.to_string(), |load| load.percent_text);
    assert!(
        text.ends_with('%') || text == "This computer has no battery",
        "{text}"
    );
}
