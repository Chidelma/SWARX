#![cfg(target_os = "linux")]

use stats_core::DeviceBatterySummary;
use stats_gtk::ReadingState;

#[test]
fn describes_a_loaded_list_with_its_own_text() {
    let state = ReadingState::Loaded(DeviceBatterySummary::from_devices(&[]));
    assert_eq!(
        state.describe(|summary| summary.headline_text().to_owned()),
        "None"
    );
}

#[test]
fn describes_waiting_and_failed_states_like_the_meters() {
    let waiting: ReadingState<DeviceBatterySummary> = ReadingState::Waiting;
    let failed: ReadingState<DeviceBatterySummary> = ReadingState::Failed("no access".to_owned());
    assert_eq!(waiting.describe(|_| String::new()), "--");
    assert_eq!(failed.describe(|_| String::new()), "unavailable");
}
