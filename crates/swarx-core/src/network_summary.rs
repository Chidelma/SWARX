use crate::{NetworkRates, PercentFormatter, RateFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkSummary {
    headline_text: String,
    download_text: String,
    upload_text: String,
    activity_text: String,
    interface_text: String,
    fraction: f64,
    download_fraction: f64,
    upload_fraction: f64,
}

impl NetworkSummary {
    const DOWN_ARROW: char = '\u{2193}';
    const UP_ARROW: char = '\u{2191}';
    const UNKNOWN_TEXT: &'static str = "--";

    #[must_use]
    pub fn from_rates(rates: NetworkRates) -> Self {
        let download_text = RateFormatter::megabytes(rates.download_bytes_per_second());
        let upload_text = RateFormatter::megabytes(rates.upload_bytes_per_second());
        Self {
            headline_text: Self::headline(&rates),
            activity_text: format!("{download_text} / {upload_text}"),
            interface_text: Self::UNKNOWN_TEXT.to_owned(),
            download_text,
            upload_text,
            fraction: Self::share(rates.total_bytes_per_second(), &rates),
            download_fraction: Self::share(rates.download_bytes_per_second(), &rates),
            upload_fraction: Self::share(rates.upload_bytes_per_second(), &rates),
        }
    }

    fn share(bytes_per_second: f64, rates: &NetworkRates) -> f64 {
        PercentFormatter::clamp(bytes_per_second / rates.peak_bytes_per_second())
    }

    fn headline(rates: &NetworkRates) -> String {
        format!(
            "{}{} {}{} {}",
            Self::DOWN_ARROW,
            RateFormatter::megabyte_number(rates.download_bytes_per_second()),
            Self::UP_ARROW,
            RateFormatter::megabyte_number(rates.upload_bytes_per_second()),
            RateFormatter::megabyte_unit()
        )
    }

    #[must_use]
    pub fn headline_text(&self) -> &str {
        &self.headline_text
    }

    #[must_use]
    pub fn download_text(&self) -> &str {
        &self.download_text
    }

    #[must_use]
    pub fn upload_text(&self) -> &str {
        &self.upload_text
    }

    #[must_use]
    pub fn activity_text(&self) -> &str {
        &self.activity_text
    }

    #[must_use]
    pub fn interface_text(&self) -> &str {
        &self.interface_text
    }

    #[must_use]
    pub fn with_interface(self, name: Option<&str>) -> Self {
        Self {
            interface_text: name.unwrap_or(Self::UNKNOWN_TEXT).to_owned(),
            ..self
        }
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    #[must_use]
    pub const fn download_fraction(&self) -> f64 {
        self.download_fraction
    }

    #[must_use]
    pub const fn upload_fraction(&self) -> f64 {
        self.upload_fraction
    }
}
