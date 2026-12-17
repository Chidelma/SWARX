#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostInfo {
    model: String,
    processor_count: u32,
    memory_bytes: u64,
}

impl HostInfo {
    #[must_use]
    pub fn new(model: String, processor_count: u32, memory_bytes: u64) -> Self {
        Self {
            model,
            processor_count,
            memory_bytes,
        }
    }

    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    #[must_use]
    pub fn processor_count(&self) -> u32 {
        self.processor_count
    }

    #[must_use]
    pub fn memory_bytes(&self) -> u64 {
        self.memory_bytes
    }
}
