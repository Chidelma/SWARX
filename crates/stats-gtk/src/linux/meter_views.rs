use crate::linux::MeterView;

#[derive(Clone, Debug)]
pub struct MeterViews {
    cpu: MeterView,
    memory: MeterView,
    network: MeterView,
}

impl MeterViews {
    const CPU_TITLE: &'static str = "CPU";
    const CPU_DETAILS: [&'static str; 2] = ["User", "System"];
    const MEMORY_TITLE: &'static str = "Memory";
    const MEMORY_DETAILS: [&'static str; 2] = ["Used", "Available"];
    const NETWORK_TITLE: &'static str = "Network";
    const NETWORK_DETAILS: [&'static str; 2] = ["Download", "Upload"];

    #[must_use]
    pub fn new() -> Self {
        Self {
            cpu: MeterView::new(Self::CPU_TITLE, Self::CPU_DETAILS),
            memory: MeterView::new(Self::MEMORY_TITLE, Self::MEMORY_DETAILS),
            network: MeterView::new(Self::NETWORK_TITLE, Self::NETWORK_DETAILS),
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

    #[must_use]
    pub fn network(&self) -> &MeterView {
        &self.network
    }
}

impl Default for MeterViews {
    fn default() -> Self {
        Self::new()
    }
}
