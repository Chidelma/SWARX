use crate::{DriveGroup, DriveRow};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriveSummary {
    rows: Vec<DriveRow>,
}

impl DriveSummary {
    #[must_use]
    pub fn from_rows(mut rows: Vec<DriveRow>) -> Self {
        rows.sort_by(|first, second| {
            (first.kind(), first.name()).cmp(&(second.kind(), second.name()))
        });
        Self { rows }
    }

    #[must_use]
    pub fn rows(&self) -> &[DriveRow] {
        &self.rows
    }

    #[must_use]
    pub fn groups(&self) -> Vec<DriveGroup> {
        let mut groups = Vec::new();
        for row in &self.rows {
            DriveGroup::add_row(&mut groups, row);
        }
        groups
    }
}
