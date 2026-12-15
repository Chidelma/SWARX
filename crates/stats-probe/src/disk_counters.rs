#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskCounters {
    read_bytes: u64,
    written_bytes: u64,
}

impl DiskCounters {
    #[must_use]
    pub const fn new(read_bytes: u64, written_bytes: u64) -> Self {
        Self {
            read_bytes,
            written_bytes,
        }
    }

    #[must_use]
    pub const fn read_bytes(&self) -> u64 {
        self.read_bytes
    }

    #[must_use]
    pub const fn written_bytes(&self) -> u64 {
        self.written_bytes
    }

    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self::new(
            self.read_bytes.saturating_add(other.read_bytes),
            self.written_bytes.saturating_add(other.written_bytes),
        )
    }
}
