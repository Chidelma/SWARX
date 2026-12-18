pub struct UpdateSource;

impl UpdateSource {
    pub const LATEST_RELEASE_URL: &'static str =
        "https://api.github.com/repos/Chidelma/SWARX/releases/latest";
    pub const CHECKSUMS_NAME: &'static str = "SHA256SUMS.txt";
    const DOWNLOAD_PREFIX: &'static str = "https://github.com/Chidelma/SWARX/releases/download/";

    #[must_use]
    pub fn is_trusted(url: &str) -> bool {
        url.starts_with(Self::DOWNLOAD_PREFIX)
    }
}
