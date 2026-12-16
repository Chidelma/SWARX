use swarx_probe::ProbeError;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeError {
    #[error("{message}")]
    Probe { message: String },
}

impl From<ProbeError> for BridgeError {
    fn from(error: ProbeError) -> Self {
        Self::Probe {
            message: error.to_string(),
        }
    }
}
