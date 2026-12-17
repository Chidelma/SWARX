use crate::{DiskCounters, DiskSpace};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveInfo {
    id: String,
    name: String,
    space: DiskSpace,
    counters: Option<DiskCounters>,
}

impl DriveInfo {
    #[must_use]
    pub const fn new(
        id: String,
        name: String,
        space: DiskSpace,
        counters: Option<DiskCounters>,
    ) -> Self {
        Self {
            id,
            name,
            space,
            counters,
        }
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn space(&self) -> DiskSpace {
        self.space
    }

    #[must_use]
    pub const fn counters(&self) -> Option<DiskCounters> {
        self.counters
    }
}
