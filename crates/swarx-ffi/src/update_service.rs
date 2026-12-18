use std::path::Path;
use std::sync::Arc;

use swarx_core::{
    LatestRelease, PackageCheck, UpdateError, UpdateOffer, UpdateSource, UpdateTarget,
};

use crate::{AvailableUpdate, BridgeError};

#[derive(Debug, uniffi::Object)]
pub struct UpdateService;

#[uniffi::export]
impl UpdateService {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self)
    }

    #[must_use]
    pub fn latest_release_url(&self) -> String {
        UpdateSource::LATEST_RELEASE_URL.to_owned()
    }

    pub fn offer(
        &self,
        answer: String,
        current_version: String,
    ) -> Result<AvailableUpdate, BridgeError> {
        let release = LatestRelease::from_json(&answer)?;
        let target = UpdateTarget::current()
            .ok_or_else(|| UpdateError::MissingPackage(current_version.clone()))?;
        let offer = UpdateOffer::from_release(&release, &current_version, target)?;
        Ok(AvailableUpdate::from(offer))
    }

    pub fn package_matches(
        &self,
        path: String,
        checksums: String,
        package_name: String,
    ) -> Result<bool, BridgeError> {
        Ok(PackageCheck::matches(
            Path::new(&path),
            &checksums,
            &package_name,
        )?)
    }
}
