use crate::{DriveItem, DriveKind};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DriveGroup {
    pub kind: DriveKind,
    pub items: Vec<DriveItem>,
}

impl From<&swarx_core::DriveGroup> for DriveGroup {
    fn from(group: &swarx_core::DriveGroup) -> Self {
        Self {
            kind: DriveKind::from(group.kind()),
            items: group.rows().iter().map(DriveItem::from).collect(),
        }
    }
}
