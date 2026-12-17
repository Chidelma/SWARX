use gtk::glib::DateTime;
use gtk::prelude::*;
use gtk::{Align, Label, Orientation};
use swarx_core::{BatteryForecast, TextKey, UiText};

use crate::linux::CardStyle;

#[derive(Clone, Debug)]
pub struct ForecastRow {
    root: gtk::Box,
    end: Label,
}

impl ForecastRow {
    const NOW_LABEL: TextKey = TextKey::GraphNow;
    const NAME_STYLE: &'static str = "dim-label";
    const CLOCK_FORMAT: &'static str = "%R";
    const UNKNOWN_TIME: &'static str = "--";

    #[must_use]
    pub fn new() -> Self {
        let row = Self {
            root: gtk::Box::new(Orientation::Horizontal, 0),
            end: Self::caption("", Align::End),
        };
        row.root
            .append(&Self::caption(UiText::get(Self::NOW_LABEL), Align::Start));
        row.root.append(&row.end);
        row.root.set_visible(false);
        row
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn show(&self, forecast: Option<BatteryForecast>) {
        self.root.set_visible(forecast.is_some());
        self.end.set_label(&Self::end_text(forecast));
    }

    fn end_text(forecast: Option<BatteryForecast>) -> String {
        forecast
            .map(|forecast| forecast.end_text(&Self::clock_after(forecast.minutes_left())))
            .unwrap_or_default()
    }

    fn clock_after(minutes: u32) -> String {
        DateTime::now_local()
            .and_then(|now| now.add_minutes(i32::try_from(minutes).unwrap_or(i32::MAX)))
            .and_then(|time| time.format(Self::CLOCK_FORMAT))
            .map_or_else(|_| Self::UNKNOWN_TIME.to_owned(), |text| text.to_string())
    }

    fn caption(text: &str, align: Align) -> Label {
        let label = Label::builder()
            .label(text)
            .halign(align)
            .hexpand(true)
            .build();
        label.add_css_class(Self::NAME_STYLE);
        label.add_css_class(CardStyle::DETAIL);
        label
    }
}

impl Default for ForecastRow {
    fn default() -> Self {
        Self::new()
    }
}
