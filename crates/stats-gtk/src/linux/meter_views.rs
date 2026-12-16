use gtk::prelude::*;
use stats_core::{BatterySummary, TextKey, UiText};

use crate::linux::{DeviceListView, MeterReadings, MeterView, ReadingState};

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
    const CPU_TITLE: TextKey = TextKey::MeterCpu;
    const CPU_DETAILS: [TextKey; 2] = [TextKey::DetailCpuUser, TextKey::DetailCpuSystem];
    const GPU_TITLE: TextKey = TextKey::MeterGpu;
    const GPU_DETAILS: [TextKey; 2] = [TextKey::DetailGpuMemory, TextKey::DetailGpuPeak];
    const MEMORY_TITLE: TextKey = TextKey::MeterMemory;
    const MEMORY_DETAILS: [TextKey; 2] = [TextKey::DetailMemoryUsed, TextKey::DetailMemoryPressure];
    const NETWORK_TITLE: TextKey = TextKey::MeterNetwork;
    const NETWORK_DETAILS: [TextKey; 2] = [
        TextKey::DetailNetworkInterface,
        TextKey::DetailNetworkActivity,
    ];
    const DISK_TITLE: TextKey = TextKey::MeterDisk;
    const DISK_DETAILS: [TextKey; 2] = [TextKey::DetailDiskFree, TextKey::DetailDiskActivity];
    const BATTERY_TITLE: TextKey = TextKey::MeterBattery;
    const BATTERY_DETAILS: [TextKey; 2] = [TextKey::DetailBatteryState, TextKey::DetailBatteryTime];

    #[must_use]
    pub fn new() -> Self {
        Self {
            cpu: Self::meter(Self::CPU_TITLE, Self::CPU_DETAILS),
            gpu: Self::meter(Self::GPU_TITLE, Self::GPU_DETAILS),
            memory: Self::meter(Self::MEMORY_TITLE, Self::MEMORY_DETAILS),
            network: Self::meter(Self::NETWORK_TITLE, Self::NETWORK_DETAILS),
            disk: Self::meter(Self::DISK_TITLE, Self::DISK_DETAILS),
            battery: Self::meter(Self::BATTERY_TITLE, Self::BATTERY_DETAILS),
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
        self.show_battery(&readings.battery);
        self.devices.update(&readings.devices);
    }

    fn show_battery(&self, battery: &ReadingState<BatterySummary>) {
        self.battery
            .widget()
            .set_visible(matches!(battery, ReadingState::Loaded(_)));
    }

    fn meter(title: TextKey, details: [TextKey; 2]) -> MeterView {
        MeterView::new(UiText::get(title), details.map(UiText::get))
    }
}

impl Default for MeterViews {
    fn default() -> Self {
        Self::new()
    }
}
