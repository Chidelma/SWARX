use crate::{NetworkRates, PercentFormatter, RateFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct NetworkSummary {
    headline_text: String,
    download_text: String,
    upload_text: String,
    fraction: f64,
}

impl NetworkSummary {
    const DOWN_ARROW: char = '\u{2193}';
    const UP_ARROW: char = '\u{2191}';

    #[must_use]
    pub fn from_rates(rates: NetworkRates) -> Self {
        let download_text = RateFormatter::rate(rates.download_bytes_per_second());
        let upload_text = RateFormatter::rate(rates.upload_bytes_per_second());
        Self {
            headline_text: format!(
                "{}{download_text} {}{upload_text}",
                Self::DOWN_ARROW,
                Self::UP_ARROW
            ),
            download_text,
            upload_text,
            fraction: PercentFormatter::clamp(
                rates.total_bytes_per_second() / rates.peak_bytes_per_second(),
            ),
        }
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
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}
