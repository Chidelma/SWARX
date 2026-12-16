use swarx_ffi::BridgeError;
use swarx_probe::ProbeError;

#[test]
fn keeps_the_probe_message() {
    let error = BridgeError::from(ProbeError::invalid_value("hw.model", "no end marker"));
    assert_eq!(
        error.to_string(),
        "the system value hw.model is not valid: no end marker"
    );
}
