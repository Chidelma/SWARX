#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    NotCharging,
}

impl BatteryState {
    #[must_use]
    pub const fn from_flags(full: bool, charging: bool, plugged_in: bool) -> Self {
        match (full, charging, plugged_in) {
            (true, _, _) => Self::Full,
            (_, true, _) => Self::Charging,
            (_, _, true) => Self::NotCharging,
            _ => Self::Discharging,
        }
    }

    #[must_use]
    pub fn from_status_text(status: &str) -> Self {
        match status.trim() {
            "Charging" => Self::Charging,
            "Discharging" => Self::Discharging,
            "Full" => Self::Full,
            _ => Self::NotCharging,
        }
    }
}
