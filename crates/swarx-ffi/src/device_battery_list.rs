use swarx_core::DeviceBatterySummary;

use crate::DeviceBatteryItem;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DeviceBatteryList {
    pub headline_text: String,
    pub items: Vec<DeviceBatteryItem>,
    pub message_text: String,
}

impl From<DeviceBatterySummary> for DeviceBatteryList {
    fn from(summary: DeviceBatterySummary) -> Self {
        Self {
            headline_text: summary.headline_text().to_owned(),
            items: summary.rows().iter().map(DeviceBatteryItem::from).collect(),
            message_text: summary.message_text().to_owned(),
        }
    }
}
