#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetworkCounters {
    received_bytes: u64,
    sent_bytes: u64,
}

impl NetworkCounters {
    #[must_use]
    pub const fn new(received_bytes: u64, sent_bytes: u64) -> Self {
        Self {
            received_bytes,
            sent_bytes,
        }
    }

    #[must_use]
    pub const fn received_bytes(&self) -> u64 {
        self.received_bytes
    }

    #[must_use]
    pub const fn sent_bytes(&self) -> u64 {
        self.sent_bytes
    }

    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self::new(
            self.received_bytes.saturating_add(other.received_bytes),
            self.sent_bytes.saturating_add(other.sent_bytes),
        )
    }
}
