#![cfg(target_os = "linux")]

use swarx_core::HostSummary;
use swarx_gtk::OverviewState;
use swarx_probe::{HostInfo, ProbeError};

#[test]
fn loaded_state_holds_the_host_summary() {
    let info = HostInfo::new("Raspberry Pi 5".to_owned(), 4, 8_589_934_592);
    let state = OverviewState::from_result(Ok(info.clone()));
    assert_eq!(state, OverviewState::Loaded(HostSummary::from_info(&info)));
}

#[test]
fn failed_state_holds_the_probe_message() {
    let error = ProbeError::invalid_value("sysinfo", "no memory size");
    let state = OverviewState::from_result(Err(error));
    assert_eq!(
        state,
        OverviewState::Failed("the system value sysinfo is not valid: no memory size".to_owned())
    );
}

#[test]
fn reads_this_computer() {
    let state = OverviewState::read();
    assert!(matches!(state, OverviewState::Loaded(_)));
}
