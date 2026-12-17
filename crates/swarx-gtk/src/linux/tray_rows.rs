use swarx_core::LoadLevel;

use crate::linux::{MeterReading, ReadingState};

#[derive(Clone, Debug, PartialEq)]
pub struct TrayRows {
    pub top: String,
    pub bottom: String,
    pub top_color: [f64; 3],
    pub bottom_color: [f64; 3],
}

impl TrayRows {
    const WAITING_TEXT: &'static str = "--";
    const PLAIN: [f64; 3] = [1.0, 1.0, 1.0];
    const QUIET: [f64; 3] = [0.82, 0.82, 0.82];
    const HIGH: [f64; 3] = [0.99, 0.88, 0.0];
    const CRITICAL: [f64; 3] = [1.0, 0.6, 0.64];
    const DOWNLOAD: [f64; 3] = [0.38, 0.8, 1.0];
    const UPLOAD: [f64; 3] = [0.84, 0.55, 1.0];

    #[must_use]
    pub fn from_state<T: MeterReading>(state: &ReadingState<T>) -> Self {
        match state {
            ReadingState::Loaded(reading) => Self::from_reading(reading),
            ReadingState::Waiting | ReadingState::Failed(_) => Self::waiting(),
        }
    }

    fn from_reading<T: MeterReading>(reading: &T) -> Self {
        if reading.shows_rates() {
            return Self::rates(reading);
        }
        Self {
            top: reading.bar_value(),
            bottom: reading.bar_detail(),
            top_color: Self::level_color(reading.level()),
            bottom_color: Self::QUIET,
        }
    }

    fn rates<T: MeterReading>(reading: &T) -> Self {
        Self {
            top: reading.bar_value(),
            bottom: reading.bar_detail(),
            top_color: Self::DOWNLOAD,
            bottom_color: Self::UPLOAD,
        }
    }

    fn waiting() -> Self {
        Self {
            top: Self::WAITING_TEXT.to_owned(),
            bottom: String::new(),
            top_color: Self::PLAIN,
            bottom_color: Self::QUIET,
        }
    }

    const fn level_color(level: LoadLevel) -> [f64; 3] {
        match level {
            LoadLevel::Normal => Self::PLAIN,
            LoadLevel::High => Self::HIGH,
            LoadLevel::Critical => Self::CRITICAL,
        }
    }

    #[must_use]
    pub fn text(&self) -> String {
        format!("{} {}", self.top, self.bottom)
            .trim_end()
            .to_owned()
    }
}
