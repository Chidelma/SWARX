use swarx_probe::{BatteryInfo, BatteryState};

use crate::{GraphPoint, PercentFormatter, TextKey, UiText};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatteryForecast {
    start: f64,
    end: f64,
    minutes_left: u32,
}

impl BatteryForecast {
    const EMPTY: f64 = 0.0;
    const FULL: f64 = 1.0;
    const TIME_FIELD: &'static str = "time";

    #[must_use]
    pub fn from_info(info: &BatteryInfo) -> Option<Self> {
        Some(Self {
            start: PercentFormatter::clamp(info.fraction()),
            end: Self::end_for(info.state())?,
            minutes_left: info.minutes_remaining()?,
        })
    }

    #[must_use]
    pub const fn minutes_left(&self) -> u32 {
        self.minutes_left
    }

    #[must_use]
    pub fn filling(&self) -> bool {
        self.end >= Self::FULL
    }

    #[must_use]
    pub fn end_text(&self, clock_text: &str) -> String {
        UiText::fill(self.end_key(), &[(Self::TIME_FIELD, clock_text)])
    }

    fn end_key(&self) -> TextKey {
        if self.filling() {
            return TextKey::BatteryFullAt;
        }
        TextKey::BatteryEmptyAt
    }

    #[must_use]
    pub fn area_points(&self, width: f64, height: f64) -> Vec<GraphPoint> {
        vec![
            GraphPoint::new(0.0, height * (Self::FULL - self.start)),
            GraphPoint::new(width, height * (Self::FULL - self.end)),
            GraphPoint::new(width, height),
            GraphPoint::new(0.0, height),
        ]
    }

    const fn end_for(state: BatteryState) -> Option<f64> {
        match state {
            BatteryState::Discharging => Some(Self::EMPTY),
            BatteryState::Charging => Some(Self::FULL),
            BatteryState::Full | BatteryState::NotCharging => None,
        }
    }
}
