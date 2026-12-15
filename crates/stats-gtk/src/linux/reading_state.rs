use stats_probe::ProbeError;

use crate::linux::MeterReading;

#[derive(Clone, Debug, PartialEq)]
pub enum ReadingState<T> {
    Waiting,
    Loaded(T),
    Failed(String),
}

impl<T: MeterReading> ReadingState<T> {
    const WAITING_TEXT: &'static str = "--";
    const FAILED_TEXT: &'static str = "unavailable";

    #[must_use]
    pub fn from_result(result: Result<T, ProbeError>) -> Self {
        Self::classify(result)
    }

    #[must_use]
    pub fn headline_text(&self) -> String {
        self.describe_headline()
    }

    fn classify(result: Result<T, ProbeError>) -> Self {
        match result {
            Ok(reading) => Self::Loaded(reading),
            Err(error) => Self::Failed(error.to_string()),
        }
    }

    fn describe_headline(&self) -> String {
        match self {
            Self::Waiting => Self::WAITING_TEXT.to_owned(),
            Self::Loaded(reading) => reading.headline_text().to_owned(),
            Self::Failed(_) => Self::FAILED_TEXT.to_owned(),
        }
    }
}
