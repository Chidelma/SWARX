#![cfg(target_os = "linux")]

use swarx_gtk::ReadingState;

#[test]
fn describes_a_loaded_reading_with_its_own_text() {
    let state = ReadingState::Loaded("ready".to_owned());
    assert_eq!(state.describe(Clone::clone), "ready");
}

#[test]
fn describes_waiting_and_failed_states_like_the_meters() {
    let waiting: ReadingState<String> = ReadingState::Waiting;
    let failed: ReadingState<String> = ReadingState::Failed("no access".to_owned());
    assert_eq!(waiting.describe(|_| String::new()), "--");
    assert_eq!(failed.describe(|_| String::new()), "unavailable");
}
