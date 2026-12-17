use crate::DriveRow;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriveSummary {
    rows: Vec<DriveRow>,
}

impl DriveSummary {
    #[must_use]
    pub fn from_rows(mut rows: Vec<DriveRow>) -> Self {
        rows.sort_by(|first, second| first.name().cmp(second.name()));
        Self { rows }
    }

    #[must_use]
    pub fn rows(&self) -> &[DriveRow] {
        &self.rows
    }
}
