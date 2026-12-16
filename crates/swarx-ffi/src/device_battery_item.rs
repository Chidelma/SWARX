use swarx_core::DeviceBatteryRow;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DeviceBatteryItem {
    pub name: String,
    pub percent_text: String,
    pub fraction: f64,
}

impl From<&DeviceBatteryRow> for DeviceBatteryItem {
    fn from(row: &DeviceBatteryRow) -> Self {
        Self {
            name: row.name().to_owned(),
            percent_text: row.percent_text().to_owned(),
            fraction: row.fraction(),
        }
    }
}
