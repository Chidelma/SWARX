use stats_core::{BatteryMeter, BatterySummary};
use stats_probe::{BatteryInfo, BatteryState, ProbeError};

#[test]
fn summarizes_a_battery() {
    let info = BatteryInfo::new(0.5, BatteryState::Charging, Some(30));
    assert_eq!(
        BatteryMeter::summarize(Ok(Some(info))).ok(),
        Some(BatterySummary::from_info(&info))
    );
}

#[test]
fn says_when_there_is_no_battery() {
    let error = BatteryMeter::summarize(Ok(None)).expect_err("there is no battery");
    assert_eq!(error.to_string(), "This computer has no battery");
}

#[test]
fn passes_on_a_reading_error() {
    let error = BatteryMeter::summarize(Err(ProbeError::unavailable("no access")))
        .expect_err("the reading failed");
    assert_eq!(error.to_string(), "no access");
}
