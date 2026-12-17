#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuUsage {
    fraction: f64,
    memory_bytes: Option<u64>,
    core_count: Option<u32>,
}

impl GpuUsage {
    #[must_use]
    pub const fn new(fraction: f64, memory_bytes: Option<u64>) -> Self {
        Self {
            fraction,
            memory_bytes,
            core_count: None,
        }
    }

    #[must_use]
    pub const fn with_cores(self, core_count: u32) -> Self {
        Self {
            core_count: Some(core_count),
            ..self
        }
    }

    #[must_use]
    pub const fn core_count(&self) -> Option<u32> {
        self.core_count
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    #[must_use]
    pub const fn memory_bytes(&self) -> Option<u64> {
        self.memory_bytes
    }
}
