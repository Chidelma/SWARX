use swarx_core::HostSummary;
use swarx_probe::{HostInfo, HostReader, ProbeError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverviewState {
    Loaded(HostSummary),
    Failed(String),
}

impl OverviewState {
    #[must_use]
    pub fn read() -> Self {
        Self::from_result(HostReader.read())
    }

    #[must_use]
    pub fn from_result(result: Result<HostInfo, ProbeError>) -> Self {
        Self::classify(result)
    }

    fn classify(result: Result<HostInfo, ProbeError>) -> Self {
        match result {
            Ok(info) => Self::Loaded(HostSummary::from_info(&info)),
            Err(error) => Self::Failed(error.to_string()),
        }
    }
}
