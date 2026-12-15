use stats_probe::DeviceBattery;

use crate::DeviceBatteryRow;

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceBatterySummary {
    headline_text: String,
    rows: Vec<DeviceBatteryRow>,
    message_text: String,
}

impl DeviceBatterySummary {
    const NONE_TEXT: &'static str = "None";
    const ONE_DEVICE_TEXT: &'static str = "1 device";
    const EMPTY_MESSAGE: &'static str = "No connected device reports a battery";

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
            0 => Self::NONE_TEXT.to_owned(),
            1 => Self::ONE_DEVICE_TEXT.to_owned(),
            _ => format!("{count} devices"),
        }
    }

    const fn message_for(count: usize) -> &'static str {
        if count == 0 {
            return Self::EMPTY_MESSAGE;
        }
        ""
    }
}
