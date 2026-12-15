pub struct PercentList;

impl PercentList {
    const PERCENT: f64 = 100.0;
    const SEPARATOR: &'static str = ", ";

    #[must_use]
    pub fn describe(fractions: &[f64]) -> String {
        let parts: Vec<String> = fractions.iter().copied().map(Self::percent).collect();
        parts.join(Self::SEPARATOR)
    }

    fn percent(fraction: f64) -> String {
        format!("{:.0}%", (fraction * Self::PERCENT).round())
    }
}
