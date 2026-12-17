use gtk::prelude::*;
use swarx_core::{BatterySummary, TextKey, UiText};

use crate::linux::{DriveListView, MeterReadings, MeterView, ReadingState};

#[derive(Clone, Debug)]
pub struct MeterViews {
    cpu: MeterView,
    gpu: MeterView,
    memory: MeterView,
    network: MeterView,
    disk: MeterView,
    battery: MeterView,
    drives: DriveListView,
}

impl MeterViews {
    const CPU_TITLE: TextKey = TextKey::MeterCpu;
    const CPU_DETAILS: &'static [TextKey] = &[TextKey::DetailCpuUser, TextKey::DetailCpuSystem];
    const GPU_TITLE: TextKey = TextKey::MeterGpu;
    const GPU_DETAILS: &'static [TextKey] = &[TextKey::DetailGpuMemory, TextKey::DetailGpuPeak];
    const MEMORY_TITLE: TextKey = TextKey::MeterMemory;
    const MEMORY_DETAILS: &'static [TextKey] =
        &[TextKey::DetailMemoryUsed, TextKey::DetailMemoryPressure];
    const NETWORK_TITLE: TextKey = TextKey::MeterNetwork;
    const NETWORK_DETAILS: &'static [TextKey] = &[
        TextKey::DetailNetworkDownload,
        TextKey::DetailNetworkUpload,
        TextKey::DetailNetworkInterface,
    ];
    const DISK_TITLE: TextKey = TextKey::MeterDisk;
    const DISK_DETAILS: &'static [TextKey] = &[
        TextKey::DetailDiskRead,
        TextKey::DetailDiskWrite,
        TextKey::DetailDiskFree,
    ];
    const BATTERY_TITLE: TextKey = TextKey::MeterBattery;
    const BATTERY_DETAILS: &'static [TextKey] =
        &[TextKey::DetailBatteryState, TextKey::DetailBatteryTime];

    #[must_use]
    pub fn new() -> Self {
        Self {
            cpu: Self::meter(Self::CPU_TITLE, Self::CPU_DETAILS),
            gpu: Self::meter(Self::GPU_TITLE, Self::GPU_DETAILS),
            memory: Self::meter(Self::MEMORY_TITLE, Self::MEMORY_DETAILS),
            network: Self::meter(Self::NETWORK_TITLE, Self::NETWORK_DETAILS),
            disk: Self::meter(Self::DISK_TITLE, Self::DISK_DETAILS),
            battery: Self::meter(Self::BATTERY_TITLE, Self::BATTERY_DETAILS),
            drives: DriveListView::new(),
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
    pub fn cards(&self) -> Vec<gtk::Widget> {
        self.all()
            .iter()
            .map(|meter| meter.widget().clone().upcast())
            .chain([self.drives.widget().clone().upcast()])
            .collect()
    }

    pub fn update(&self, readings: &MeterReadings) {
        self.cpu.update(&readings.cpu);
        self.gpu.update(&readings.gpu);
        self.memory.update(&readings.memory);
        self.network.update(&readings.network);
        self.disk.update(&readings.disk);
        self.battery.update(&readings.battery);
        self.show_battery(&readings.battery);
        self.drives.update(&readings.drives);
    }

    fn show_battery(&self, battery: &ReadingState<BatterySummary>) {
        self.battery
            .widget()
            .set_visible(matches!(battery, ReadingState::Loaded(_)));
    }

    fn meter(title: TextKey, details: &[TextKey]) -> MeterView {
        let names: Vec<&str> = details.iter().copied().map(UiText::get).collect();
        MeterView::new(UiText::get(title), &names)
    }
}

impl Default for MeterViews {
    fn default() -> Self {
        Self::new()
    }
}
