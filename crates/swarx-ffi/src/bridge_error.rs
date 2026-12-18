use swarx_core::UpdateError;
use swarx_probe::ProbeError;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeError {
    #[error("{message}")]
    Probe { message: String },
    #[error("{message}")]
    Update { message: String },
}

impl From<ProbeError> for BridgeError {
    fn from(error: ProbeError) -> Self {
        Self::Probe {
            message: error.to_string(),
        }
    }
}

impl From<UpdateError> for BridgeError {
    fn from(error: UpdateError) -> Self {
        Self::Update {
            message: error.to_string(),
        }
    }
}

impl From<std::io::Error> for BridgeError {
    fn from(error: std::io::Error) -> Self {
        Self::Update {
            message: error.to_string(),
        }
    }
}
