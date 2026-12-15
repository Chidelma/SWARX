use stats_core::{MeterKind, StatsSettings};

use crate::MeterChoice;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AppSettings {
    pub hidden_meters: Vec<MeterChoice>,
    pub tray_meter: MeterChoice,
    pub show_icons: bool,
    pub flash_on_jump: bool,
}

impl From<StatsSettings> for AppSettings {
    fn from(settings: StatsSettings) -> Self {
        Self {
            hidden_meters: settings
                .hidden_meters()
                .iter()
                .copied()
                .map(MeterChoice::from)
                .collect(),
            tray_meter: MeterChoice::from(settings.tray_meter()),
            show_icons: settings.show_icons(),
            flash_on_jump: settings.flash_on_jump(),
        }
    }
}

impl From<AppSettings> for StatsSettings {
    fn from(settings: AppSettings) -> Self {
        Self::new(
            settings
                .hidden_meters
                .into_iter()
                .map(MeterKind::from)
                .collect(),
            MeterKind::from(settings.tray_meter),
            settings.show_icons,
            settings.flash_on_jump,
        )
    }
}
