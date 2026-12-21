use swarx_probe::{DriveInfo, DriveKind};

use crate::{PercentFormatter, RateFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct DriveRow {
    name: String,
    percent_text: String,
    read_text: String,
    write_text: String,
    has_speed: bool,
    fraction: f64,
    kind: DriveKind,
}

impl DriveRow {
    const UNKNOWN_RATE: &'static str = "--";

    #[must_use]
    pub fn from_reading(drive: &DriveInfo, rates: Option<(f64, f64)>) -> Self {
        let fraction = PercentFormatter::clamp(Self::used_fraction(drive));
        Self {
            name: drive.name().to_owned(),
            percent_text: PercentFormatter::percent(fraction),
            read_text: Self::rate_text(rates.map(|(read, _)| read)),
            write_text: Self::rate_text(rates.map(|(_, write)| write)),
            has_speed: drive.counters().is_some(),
            fraction,
            kind: drive.kind(),
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn read_text(&self) -> &str {
        &self.read_text
    }

    #[must_use]
    pub fn write_text(&self) -> &str {
        &self.write_text
    }

    #[must_use]
    pub const fn has_speed(&self) -> bool {
        self.has_speed
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    #[must_use]
    pub const fn kind(&self) -> DriveKind {
        self.kind
    }

    fn used_fraction(drive: &DriveInfo) -> f64 {
        let space = drive.space();
        space.used_bytes() as f64 / space.total_bytes() as f64
    }

    fn rate_text(bytes_per_second: Option<f64>) -> String {
        bytes_per_second.map_or_else(|| Self::UNKNOWN_RATE.to_owned(), RateFormatter::rate)
    }
}
