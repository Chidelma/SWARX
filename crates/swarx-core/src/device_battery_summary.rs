use swarx_probe::DeviceBattery;

use crate::{DeviceBatteryRow, TextKey, UiText};

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceBatterySummary {
    headline_text: String,
    rows: Vec<DeviceBatteryRow>,
    message_text: String,
}

impl DeviceBatterySummary {
    #[must_use]
    pub fn from_devices(devices: &[DeviceBattery]) -> Self {
        let mut rows: Vec<DeviceBatteryRow> =
            devices.iter().map(DeviceBatteryRow::from_device).collect();
        rows.sort_by(|first, second| first.name().cmp(second.name()));
        Self {
            headline_text: Self::count_text(rows.len()),
            message_text: Self::message_for(rows.len()).to_owned(),
            rows,
        }
    }

    #[must_use]
    pub fn headline_text(&self) -> &str {
        &self.headline_text
    }

    #[must_use]
    pub fn rows(&self) -> &[DeviceBatteryRow] {
        &self.rows
    }

    #[must_use]
    pub fn message_text(&self) -> &str {
        &self.message_text
    }

    fn count_text(count: usize) -> String {
        match count {
            0 => UiText::get(TextKey::DevicesNone).to_owned(),
            1 => UiText::get(TextKey::DevicesOne).to_owned(),
            _ => UiText::fill(TextKey::DevicesMany, &[("count", &count.to_string())]),
        }
    }

    fn message_for(count: usize) -> &'static str {
        if count == 0 {
            return UiText::get(TextKey::DevicesEmpty);
        }
        ""
    }
}
