use swarx_probe::{BatteryInfo, BatteryState};

use crate::{BatteryForecast, DurationFormatter, PercentFormatter, TextKey, UiText};

#[derive(Clone, Debug, PartialEq)]
pub struct BatterySummary {
    percent_text: String,
    state_text: String,
    time_text: String,
    fraction: f64,
    forecast: Option<BatteryForecast>,
}

impl BatterySummary {
    #[must_use]
    pub fn from_info(info: &BatteryInfo) -> Self {
        let fraction = PercentFormatter::clamp(info.fraction());
        Self {
            percent_text: PercentFormatter::percent(fraction),
            state_text: UiText::get(Self::state_key(info.state())).to_owned(),
            time_text: DurationFormatter::minutes(info.minutes_remaining()),
            fraction,
            forecast: BatteryForecast::from_info(info),
        }
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn state_text(&self) -> &str {
        &self.state_text
    }

    #[must_use]
    pub fn time_text(&self) -> &str {
        &self.time_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    #[must_use]
    pub const fn forecast(&self) -> Option<BatteryForecast> {
        self.forecast
    }

    const fn state_key(state: BatteryState) -> TextKey {
        match state {
            BatteryState::Charging => TextKey::BatteryCharging,
            BatteryState::Discharging => TextKey::BatteryDischarging,
            BatteryState::Full => TextKey::BatteryFull,
            BatteryState::NotCharging => TextKey::BatteryNotCharging,
        }
    }
}
