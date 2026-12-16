use crate::{TextKey, UiText};

pub struct DurationFormatter;

impl DurationFormatter {
    const MINUTES_PER_HOUR: u32 = 60;
    const UNKNOWN_TEXT: &'static str = "--";

    #[must_use]
    pub fn minutes(minutes: Option<u32>) -> String {
        minutes.map_or_else(|| Self::UNKNOWN_TEXT.to_owned(), Self::known_minutes)
    }

    fn known_minutes(minutes: u32) -> String {
        let hours = minutes / Self::MINUTES_PER_HOUR;
        let rest = minutes % Self::MINUTES_PER_HOUR;
        if hours == 0 {
            return UiText::fill(TextKey::DurationMinutes, &[("minutes", &rest.to_string())]);
        }
        UiText::fill(
            TextKey::DurationHours,
            &[
                ("hours", &hours.to_string()),
                ("minutes", &rest.to_string()),
            ],
        )
    }
}
