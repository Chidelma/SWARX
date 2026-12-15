use stats_probe::{BatteryInfo, BatteryState};

use crate::{DurationFormatter, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct BatterySummary {
    percent_text: String,
    state_text: String,
    time_text: String,
    fraction: f64,
}

impl BatterySummary {
    #[must_use]
    pub fn from_info(info: &BatteryInfo) -> Self {
        let fraction = PercentFormatter::clamp(info.fraction());
        Self {
            percent_text: PercentFormatter::percent(fraction),
            state_text: Self::describe_state(info.state()).to_owned(),
            time_text: DurationFormatter::minutes(info.minutes_remaining()),
            fraction,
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

    const fn describe_state(state: BatteryState) -> &'static str {
        match state {
            BatteryState::Charging => "Charging",
            BatteryState::Discharging => "On battery",
            BatteryState::Full => "Fully charged",
            BatteryState::NotCharging => "Plugged in, not charging",
        }
    }
}
