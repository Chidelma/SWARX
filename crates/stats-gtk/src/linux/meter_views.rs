use crate::linux::MeterView;

#[derive(Clone, Debug)]
pub struct MeterViews {
    cpu: MeterView,
    memory: MeterView,
}

impl MeterViews {
    const CPU_TITLE: &'static str = "CPU";
    const CPU_DETAILS: [&'static str; 2] = ["User", "System"];
    const MEMORY_TITLE: &'static str = "Memory";
    const MEMORY_DETAILS: [&'static str; 2] = ["Used", "Available"];

    #[must_use]
    pub fn new() -> Self {
        Self {
            cpu: MeterView::new(Self::CPU_TITLE, Self::CPU_DETAILS),
            memory: MeterView::new(Self::MEMORY_TITLE, Self::MEMORY_DETAILS),
        }
    }

    #[must_use]
    pub fn cpu(&self) -> &MeterView {
        &self.cpu
    }

    #[must_use]
    pub fn memory(&self) -> &MeterView {
        &self.memory
    }
}

impl Default for MeterViews {
    fn default() -> Self {
        Self::new()
    }
}
