pub struct PercentFormatter;

impl PercentFormatter {
    const PERCENT_PER_UNIT: f64 = 100.0;
    const LOWEST: f64 = 0.0;
    const HIGHEST: f64 = 1.0;

    #[must_use]
    pub fn percent(fraction: f64) -> String {
        format!("{}%", Self::whole_percent(Self::clamp(fraction)))
    }

    #[must_use]
    pub fn clamp(fraction: f64) -> f64 {
        Self::finite_or_lowest(fraction).clamp(Self::LOWEST, Self::HIGHEST)
    }

    fn finite_or_lowest(fraction: f64) -> f64 {
        if fraction.is_finite() {
            return fraction;
        }
        Self::LOWEST
    }

    fn whole_percent(fraction: f64) -> u32 {
        (fraction * Self::PERCENT_PER_UNIT).round() as u32
    }
}
