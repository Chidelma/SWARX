use crate::{CoreFormatter, CpuUsage, PercentFormatter};

#[derive(Clone, Debug, PartialEq)]
pub struct CpuSummary {
    percent_text: String,
    user_text: String,
    system_text: String,
    fraction: f64,
    core_fractions: Vec<f64>,
    cores_text: String,
}

impl CpuSummary {
    const UNKNOWN_TEXT: &'static str = "--";

    #[must_use]
    pub fn from_usage(usage: CpuUsage) -> Self {
        let fraction = PercentFormatter::clamp(usage.total_fraction());
        Self {
            percent_text: PercentFormatter::percent(fraction),
            user_text: PercentFormatter::percent(usage.user_fraction()),
            system_text: PercentFormatter::percent(usage.system_fraction()),
            fraction,
            core_fractions: Vec::new(),
            cores_text: Self::UNKNOWN_TEXT.to_owned(),
        }
    }

    #[must_use]
    pub fn with_cores(self, core_fractions: Vec<f64>) -> Self {
        Self {
            cores_text: CoreFormatter::in_use(self.fraction, core_fractions.len()),
            core_fractions,
            ..self
        }
    }

    #[must_use]
    pub fn core_fractions(&self) -> &[f64] {
        &self.core_fractions
    }

    #[must_use]
    pub fn cores_text(&self) -> &str {
        &self.cores_text
    }

    #[must_use]
    pub fn percent_text(&self) -> &str {
        &self.percent_text
    }

    #[must_use]
    pub fn user_text(&self) -> &str {
        &self.user_text
    }

    #[must_use]
    pub fn system_text(&self) -> &str {
        &self.system_text
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}
