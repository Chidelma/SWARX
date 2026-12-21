use swarx_core::{DriveSummary, RateFormatter};

use crate::{DriveGroup, DriveItem};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DriveList {
    pub items: Vec<DriveItem>,
    pub groups: Vec<DriveGroup>,
    pub read_mark: String,
    pub write_mark: String,
}

impl From<DriveSummary> for DriveList {
    fn from(summary: DriveSummary) -> Self {
        Self {
            items: summary.rows().iter().map(DriveItem::from).collect(),
            groups: summary.groups().iter().map(DriveGroup::from).collect(),
            read_mark: RateFormatter::read_mark().to_owned(),
            write_mark: RateFormatter::write_mark().to_owned(),
        }
    }
}
