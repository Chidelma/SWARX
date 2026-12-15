use crate::linux::{DeviceListView, MeterReadings, MeterView};

#[derive(Clone, Debug)]
pub struct MeterViews {
    cpu: MeterView,
    gpu: MeterView,
    memory: MeterView,
    network: MeterView,
    disk: MeterView,
    battery: MeterView,
    devices: DeviceListView,
}

impl MeterViews {
    const CPU_TITLE: &'static str = "CPU";
    const CPU_DETAILS: [&'static str; 2] = ["User", "System"];
    const GPU_TITLE: &'static str = "GPU";
    const GPU_DETAILS: [&'static str; 2] = ["Memory in use", "Highest this session"];
    const MEMORY_TITLE: &'static str = "Memory";
    const MEMORY_DETAILS: [&'static str; 2] = ["Used", "Pressure"];
    const NETWORK_TITLE: &'static str = "Network";
    const NETWORK_DETAILS: [&'static str; 2] = ["Interface", "Download / upload"];
    const DISK_TITLE: &'static str = "Disk";
    const DISK_DETAILS: [&'static str; 2] = ["Free", "Read / write"];
    const BATTERY_TITLE: &'static str = "Battery";
    const BATTERY_DETAILS: [&'static str; 2] = ["State", "Time remaining"];

    #[must_use]
    pub fn new() -> Self {
        Self {
            cpu: MeterView::new(Self::CPU_TITLE, Self::CPU_DETAILS),
            gpu: MeterView::new(Self::GPU_TITLE, Self::GPU_DETAILS),
            memory: MeterView::new(Self::MEMORY_TITLE, Self::MEMORY_DETAILS),
            network: MeterView::new(Self::NETWORK_TITLE, Self::NETWORK_DETAILS),
            disk: MeterView::new(Self::DISK_TITLE, Self::DISK_DETAILS),
            battery: MeterView::new(Self::BATTERY_TITLE, Self::BATTERY_DETAILS),
            devices: DeviceListView::new(),
        }
    }

    #[must_use]
    pub fn all(&self) -> [&MeterView; 6] {
        [
            &self.cpu,
            &self.gpu,
            &self.memory,
            &self.network,
            &self.disk,
            &self.battery,
        ]
    }

    #[must_use]
    pub fn devices(&self) -> &DeviceListView {
        &self.devices
    }

    pub fn update(&self, readings: &MeterReadings) {
        self.cpu.update(&readings.cpu);
        self.gpu.update(&readings.gpu);
        self.memory.update(&readings.memory);
        self.network.update(&readings.network);
        self.disk.update(&readings.disk);
        self.battery.update(&readings.battery);
        self.devices.update(&readings.devices);
    }
}

impl Default for MeterViews {
    fn default() -> Self {
        Self::new()
    }
}
