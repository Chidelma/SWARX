#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsset {
    name: String,
    url: String,
}

impl ReleaseAsset {
    #[must_use]
    pub const fn new(name: String, url: String) -> Self {
        Self { name, url }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }
}
