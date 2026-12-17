use crate::BatteryState;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupplyLevels {
    now: f64,
    full: f64,
    rate: f64,
}

impl SupplyLevels {
    const MINUTES_PER_HOUR: f64 = 60.0;

    #[must_use]
    pub fn parse(now: &str, full: &str, rate: &str) -> Option<Self> {
        Some(Self {
            now: Self::number(now)?,
            full: Self::number(full)?,
            rate: Self::number(rate)?.abs(),
        })
    }

    #[must_use]
    pub const fn from_numbers(now: f64, full: f64, rate: f64) -> Self {
        Self {
            now,
            full,
            rate: rate.abs(),
        }
    }

    #[must_use]
    pub fn minutes_remaining(&self, state: BatteryState) -> Option<u32> {
        let amount = self.amount_left(state)?;
        self.minutes_for(amount)
    }

    fn amount_left(&self, state: BatteryState) -> Option<f64> {
        match state {
            BatteryState::Discharging => Some(self.now),
            BatteryState::Charging => Some((self.full - self.now).max(0.0)),
            BatteryState::Full | BatteryState::NotCharging => None,
        }
    }

    fn minutes_for(&self, amount: f64) -> Option<u32> {
        if self.rate <= 0.0 {
            return None;
        }
        let minutes = (amount / self.rate * Self::MINUTES_PER_HOUR).round();
        u32::try_from(minutes as u64).ok()
    }

    fn number(text: &str) -> Option<f64> {
        text.trim().parse().ok()
    }
}
