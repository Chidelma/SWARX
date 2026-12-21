use crate::{DiskCounters, DiskSpace, DriveKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveInfo {
    id: String,
    name: String,
    space: DiskSpace,
    counters: Option<DiskCounters>,
    kind: DriveKind,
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
            kind: DriveKind::External,
        }
    }

    #[must_use]
    pub const fn with_kind(mut self, kind: DriveKind) -> Self {
        self.kind = kind;
        self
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

    #[must_use]
    pub const fn kind(&self) -> DriveKind {
        self.kind
    }
}
