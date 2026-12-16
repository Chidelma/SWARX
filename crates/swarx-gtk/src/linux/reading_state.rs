use swarx_core::{TextKey, UiText};
use swarx_probe::ProbeError;

use crate::linux::MeterReading;

#[derive(Clone, Debug, PartialEq)]
pub enum ReadingState<T> {
    Waiting,
    Loaded(T),
    Failed(String),
}

impl<T> ReadingState<T> {
    const WAITING_TEXT: &'static str = "--";
    const FAILED_TEXT: TextKey = TextKey::ReadingUnavailable;

    #[must_use]
    pub fn from_result(result: Result<T, ProbeError>) -> Self {
        Self::classify(result)
    }

    #[must_use]
    pub fn describe(&self, loaded_text: impl FnOnce(&T) -> String) -> String {
        match self {
            Self::Waiting => Self::WAITING_TEXT.to_owned(),
            Self::Loaded(reading) => loaded_text(reading),
            Self::Failed(_) => UiText::get(Self::FAILED_TEXT).to_owned(),
        }
    }

    fn classify(result: Result<T, ProbeError>) -> Self {
        match result {
            Ok(reading) => Self::Loaded(reading),
            Err(error) => Self::Failed(error.to_string()),
        }
    }
}

impl<T: MeterReading> ReadingState<T> {
    #[must_use]
    pub fn headline_text(&self) -> String {
        self.describe(|reading| reading.headline_text().to_owned())
    }

    #[must_use]
    pub fn fraction(&self) -> f64 {
        match self {
            Self::Loaded(reading) => reading.fraction(),
            Self::Waiting | Self::Failed(_) => 0.0,
        }
    }
}
