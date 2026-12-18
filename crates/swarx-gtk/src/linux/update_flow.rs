use std::path::{Path, PathBuf};

use swarx_core::{
    LatestRelease, PackageCheck, TextKey, UiText, UpdateOffer, UpdateSource, UpdateTarget,
};

use crate::linux::WebFetch;

pub struct UpdateFlow;

impl UpdateFlow {
    const FOLDER: &'static str = "swarx";
    const UPDATES_FOLDER: &'static str = "updates";
    const NO_PACKAGE: &'static str = "this system";

    #[must_use]
    pub fn current_version() -> &'static str {
        option_env!("SWARX_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
    }

    #[must_use]
    pub fn folder() -> PathBuf {
        gtk::glib::user_cache_dir()
            .join(Self::FOLDER)
            .join(Self::UPDATES_FOLDER)
    }

    pub fn check(current: &str) -> Result<UpdateOffer, String> {
        let answer = WebFetch::text(UpdateSource::LATEST_RELEASE_URL)?;
        let release = LatestRelease::from_json(&answer).map_err(|error| error.to_string())?;
        let target = UpdateTarget::current().ok_or_else(|| Self::NO_PACKAGE.to_owned())?;
        UpdateOffer::from_release(&release, current, target).map_err(|error| error.to_string())
    }

    pub fn download(offer: &UpdateOffer, folder: &Path) -> Result<PathBuf, String> {
        let checksums = WebFetch::text(offer.checksums_url())?;
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        let package = folder.join(offer.package_name());
        WebFetch::file(offer.package_url(), &package)?;
        Self::verified(package, &checksums, offer.package_name())
    }

    fn verified(package: PathBuf, checksums: &str, name: &str) -> Result<PathBuf, String> {
        let matches =
            PackageCheck::matches(&package, checksums, name).map_err(|error| error.to_string())?;
        if !matches {
            let _ = std::fs::remove_file(&package);
            return Err(UiText::get(TextKey::UpdateChecksumMismatch).to_owned());
        }
        Ok(package)
    }
}
