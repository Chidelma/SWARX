use serde_json::Value;

use crate::{ReleaseAsset, ReleaseVersion, UpdateError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LatestRelease {
    version: ReleaseVersion,
    page_url: String,
    assets: Vec<ReleaseAsset>,
}

impl LatestRelease {
    const TAG_FIELD: &'static str = "tag_name";
    const PAGE_FIELD: &'static str = "html_url";
    const ASSETS_FIELD: &'static str = "assets";
    const NAME_FIELD: &'static str = "name";
    const URL_FIELD: &'static str = "browser_download_url";

    pub fn from_json(text: &str) -> Result<Self, UpdateError> {
        let answer: Value = serde_json::from_str(text)
            .map_err(|error| UpdateError::UnreadableAnswer(error.to_string()))?;
        let tag = Self::text_field(&answer, Self::TAG_FIELD)?;
        Ok(Self {
            version: ReleaseVersion::parse(tag)
                .ok_or_else(|| UpdateError::UnreadableAnswer(tag.to_owned()))?,
            page_url: Self::text_field(&answer, Self::PAGE_FIELD)?.to_owned(),
            assets: Self::assets(&answer),
        })
    }

    #[must_use]
    pub const fn version(&self) -> ReleaseVersion {
        self.version
    }

    #[must_use]
    pub fn page_url(&self) -> &str {
        &self.page_url
    }

    #[must_use]
    pub fn asset_url(&self, name: &str) -> Option<&str> {
        self.assets
            .iter()
            .find(|asset| asset.name() == name)
            .map(ReleaseAsset::url)
    }

    fn text_field<'a>(value: &'a Value, field: &str) -> Result<&'a str, UpdateError> {
        value[field]
            .as_str()
            .ok_or_else(|| UpdateError::UnreadableAnswer(field.to_owned()))
    }

    fn assets(answer: &Value) -> Vec<ReleaseAsset> {
        answer[Self::ASSETS_FIELD]
            .as_array()
            .map(|assets| assets.iter().filter_map(Self::asset).collect())
            .unwrap_or_default()
    }

    fn asset(value: &Value) -> Option<ReleaseAsset> {
        Some(ReleaseAsset::new(
            value[Self::NAME_FIELD].as_str()?.to_owned(),
            value[Self::URL_FIELD].as_str()?.to_owned(),
        ))
    }
}
