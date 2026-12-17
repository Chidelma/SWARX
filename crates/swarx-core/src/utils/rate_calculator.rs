pub struct RateCalculator;

impl RateCalculator {
    #[must_use]
    pub fn per_second(current: u64, previous: u64, seconds: f64) -> f64 {
        if seconds <= 0.0 {
            return 0.0;
        }
        current.saturating_sub(previous) as f64 / seconds
    }
}
