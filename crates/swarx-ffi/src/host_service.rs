use std::sync::Arc;

use swarx_core::HostSummary;
use swarx_probe::HostReader;

use crate::{BridgeError, HostOverview};

#[derive(Debug, Default, uniffi::Object)]
pub struct HostService {
    reader: HostReader,
}

#[uniffi::export]
impl HostService {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn read_overview(&self) -> Result<HostOverview, BridgeError> {
        let info = self.reader.read()?;
        Ok(HostOverview::from(HostSummary::from_info(&info)))
    }
}
