use swarx_core::DriveRow;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DriveItem {
    pub name: String,
    pub percent_text: String,
    pub read_text: String,
    pub write_text: String,
    pub has_speed: bool,
    pub fraction: f64,
}

impl From<&DriveRow> for DriveItem {
    fn from(row: &DriveRow) -> Self {
        Self {
            name: row.name().to_owned(),
            percent_text: row.percent_text().to_owned(),
            read_text: row.read_text().to_owned(),
            write_text: row.write_text().to_owned(),
            has_speed: row.has_speed(),
            fraction: row.fraction(),
        }
    }
}
