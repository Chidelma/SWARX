use crate::BatteryState;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatteryInfo {
    fraction: f64,
    state: BatteryState,
    minutes_remaining: Option<u32>,
}

impl BatteryInfo {
    #[must_use]
    pub const fn new(fraction: f64, state: BatteryState, minutes_remaining: Option<u32>) -> Self {
        Self {
            fraction,
            state,
            minutes_remaining,
        }
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }

    #[must_use]
    pub const fn state(&self) -> BatteryState {
        self.state
    }

    #[must_use]
    pub const fn minutes_remaining(&self) -> Option<u32> {
        self.minutes_remaining
    }
}
