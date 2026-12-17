use swarx_core::DriveSummary;

use crate::DriveItem;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DriveList {
    pub items: Vec<DriveItem>,
}

impl From<DriveSummary> for DriveList {
    fn from(summary: DriveSummary) -> Self {
        Self {
            items: summary.rows().iter().map(DriveItem::from).collect(),
        }
    }
}
