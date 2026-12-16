#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadLevel {
    Normal,
    High,
    Critical,
}

impl LoadLevel {
    pub const HIGH_FROM: f64 = 0.75;
    pub const CRITICAL_FROM: f64 = 0.90;

    #[must_use]
    pub fn for_fraction(fraction: f64) -> Self {
        if fraction >= Self::CRITICAL_FROM {
            return Self::Critical;
        }
        Self::below_critical(fraction)
    }

    fn below_critical(fraction: f64) -> Self {
        if fraction >= Self::HIGH_FROM {
            return Self::High;
        }
        Self::Normal
    }
}
