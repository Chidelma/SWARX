use crate::{LatestRelease, ReleaseVersion, UpdateError, UpdateSource, UpdateTarget};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateOffer {
    latest_text: String,
    newer: bool,
    package_name: String,
    package_url: String,
    checksums_url: String,
    page_url: String,
}

impl UpdateOffer {
    pub fn from_release(
        release: &LatestRelease,
        current_text: &str,
        target: UpdateTarget,
    ) -> Result<Self, UpdateError> {
        let package_name = target.package_name(release.version());
        Ok(Self {
            latest_text: release.version().text(),
            newer: Self::is_after(release.version(), current_text),
            package_url: Self::trusted_url(release, &package_name)?,
            checksums_url: Self::trusted_url(release, UpdateSource::CHECKSUMS_NAME)?,
            page_url: release.page_url().to_owned(),
            package_name,
        })
    }

    #[must_use]
    pub fn latest_text(&self) -> &str {
        &self.latest_text
    }

    #[must_use]
    pub const fn is_newer(&self) -> bool {
        self.newer
    }

    #[must_use]
    pub fn package_name(&self) -> &str {
        &self.package_name
    }

    #[must_use]
    pub fn package_url(&self) -> &str {
        &self.package_url
    }

    #[must_use]
    pub fn checksums_url(&self) -> &str {
        &self.checksums_url
    }

    #[must_use]
    pub fn page_url(&self) -> &str {
        &self.page_url
    }

    fn is_after(latest: ReleaseVersion, current_text: &str) -> bool {
        ReleaseVersion::parse(current_text).is_none_or(|current| latest > current)
    }

    fn trusted_url(release: &LatestRelease, name: &str) -> Result<String, UpdateError> {
        let url = release
            .asset_url(name)
            .ok_or_else(|| UpdateError::MissingPackage(name.to_owned()))?;
        if !UpdateSource::is_trusted(url) {
            return Err(UpdateError::UntrustedAddress(url.to_owned()));
        }
        Ok(url.to_owned())
    }
}
