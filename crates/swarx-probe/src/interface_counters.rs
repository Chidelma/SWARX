use crate::NetworkCounters;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceCounters {
    name: String,
    counters: NetworkCounters,
}

impl InterfaceCounters {
    #[must_use]
    pub const fn new(name: String, counters: NetworkCounters) -> Self {
        Self { name, counters }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn counters(&self) -> NetworkCounters {
        self.counters
    }

    #[must_use]
    pub fn total(interfaces: &[Self]) -> NetworkCounters {
        interfaces
            .iter()
            .map(Self::counters)
            .fold(NetworkCounters::default(), NetworkCounters::plus)
    }

    #[must_use]
    pub fn busiest(interfaces: &[Self]) -> Option<&Self> {
        interfaces
            .iter()
            .max_by_key(|interface| interface.total_bytes())
    }

    const fn total_bytes(&self) -> u64 {
        self.counters
            .received_bytes()
            .saturating_add(self.counters.sent_bytes())
    }
}
