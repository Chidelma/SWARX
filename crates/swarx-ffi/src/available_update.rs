use swarx_core::UpdateOffer;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AvailableUpdate {
    pub latest_text: String,
    pub is_newer: bool,
    pub package_name: String,
    pub package_url: String,
    pub checksums_url: String,
    pub page_url: String,
}

impl From<UpdateOffer> for AvailableUpdate {
    fn from(offer: UpdateOffer) -> Self {
        Self {
            latest_text: offer.latest_text().to_owned(),
            is_newer: offer.is_newer(),
            package_name: offer.package_name().to_owned(),
            package_url: offer.package_url().to_owned(),
            checksums_url: offer.checksums_url().to_owned(),
            page_url: offer.page_url().to_owned(),
        }
    }
}
