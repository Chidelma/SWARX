use swarx_probe::{MemoryInfo, MemoryPressure};

use crate::{ByteFormatter, PercentFormatter, TextKey, UiText};

#[derive(Clone, Debug, PartialEq)]
pub struct MemorySummary {
    percent_text: String,
    used_text: String,
    available_text: String,
    total_text: String,
    usage_text: String,
    pressure_text: String,
    fraction: f64,
}

impl MemorySummary {
    const WARNING_AVAILABLE_FRACTION: f64 = 0.2;
    const CRITICAL_AVAILABLE_FRACTION: f64 = 0.1;

    #[must_use]
    pub fn from_info(info: &MemoryInfo) -> Self {
        Self::from_reading(info, None)
    }

    #[must_use]
    pub fn from_reading(info: &MemoryInfo, pressure: Option<MemoryPressure>) -> Self {
        let level = pressure
            .unwrap_or_else(|| Self::pressure_from_available(1.0 - Self::used_fraction(info)));
        let fraction = PercentFormatter::clamp(Self::used_fraction(info));
        Self {
            percent_text: PercentFormatter::percent(fraction),
            used_text: ByteFormatter::gigabytes(info.used_bytes()),
            available_text: ByteFormatter::gigabytes(info.available_bytes()),
            total_text: ByteFormatter::gigabytes(info.total_bytes()),
            usage_text: ByteFormatter::usage(info.used_bytes(), info.total_bytes()),
            pressure_text: UiText::get(Self::pressure_key(level)).to_owned(),
            fraction,
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn used_text(&self) -> &str {
        &self.used_text
    }

    #[must_use]
    pub fn available_text(&self) -> &str {
        &self.available_text
    }

    #[must_use]
    pub fn total_text(&self) -> &str {
        &self.total_text
    }

    #[must_use]
    pub fn usage_text(&self) -> &str {
        &self.usage_text
    }

    #[must_use]
    pub fn pressure_text(&self) -> &str {
        &self.pressure_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    fn pressure_from_available(available: f64) -> MemoryPressure {
        if available < Self::CRITICAL_AVAILABLE_FRACTION {
            return MemoryPressure::Critical;
        }
        if available < Self::WARNING_AVAILABLE_FRACTION {
            return MemoryPressure::Warning;
        }
        MemoryPressure::Normal
    }

    const fn pressure_key(level: MemoryPressure) -> TextKey {
        match level {
            MemoryPressure::Normal => TextKey::MemoryPressureNormal,
            MemoryPressure::Warning => TextKey::MemoryPressureWarning,
            MemoryPressure::Critical => TextKey::MemoryPressureCritical,
        }
    }

    fn used_fraction(info: &MemoryInfo) -> f64 {
        info.used_bytes() as f64 / info.total_bytes() as f64
    }
}
