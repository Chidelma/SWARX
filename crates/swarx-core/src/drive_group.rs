use swarx_probe::DriveKind;

use crate::{DriveRow, TextKey};

#[derive(Clone, Debug, PartialEq)]
pub struct DriveGroup {
    kind: DriveKind,
    rows: Vec<DriveRow>,
}

impl DriveGroup {
    #[must_use]
    pub const fn new(kind: DriveKind, rows: Vec<DriveRow>) -> Self {
        Self { kind, rows }
    }

    #[must_use]
    pub const fn kind(&self) -> DriveKind {
        self.kind
    }

    #[must_use]
    pub const fn title_key(&self) -> TextKey {
        match self.kind {
            DriveKind::Internal => TextKey::DriveInternal,
            DriveKind::External => TextKey::DriveExternal,
            DriveKind::Network => TextKey::DriveNetwork,
        }
    }

    #[must_use]
    pub fn rows(&self) -> &[DriveRow] {
        &self.rows
    }

    fn add(&mut self, row: DriveRow) {
        self.rows.push(row);
    }

    pub(crate) fn add_row(groups: &mut Vec<Self>, row: &DriveRow) {
        if let Some(group) = groups.last_mut().filter(|group| group.kind == row.kind()) {
            group.add(row.clone());
            return;
        }
        groups.push(Self::new(row.kind(), vec![row.clone()]));
    }
}
