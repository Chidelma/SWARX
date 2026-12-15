#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuUsage {
    fraction: f64,
    memory_bytes: Option<u64>,
}

impl GpuUsage {
    #[must_use]
    pub const fn new(fraction: f64, memory_bytes: Option<u64>) -> Self {
        Self {
            fraction,
            memory_bytes,
        }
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
