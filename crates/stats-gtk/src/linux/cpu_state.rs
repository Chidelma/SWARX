use stats_core::CpuSummary;

#[derive(Clone, Debug, PartialEq)]
pub enum CpuState {
    Waiting,
    Loaded(CpuSummary),
    Failed(String),
}

impl CpuState {
    const WAITING_TEXT: &'static str = "--";
    const FAILED_TEXT: &'static str = "unavailable";

    #[must_use]
    pub fn tray_text(&self) -> String {
        format!("CPU {}", self.total_text())
    }

    #[must_use]
    pub fn total_text(&self) -> String {
        self.describe_total()
    }

    fn describe_total(&self) -> String {
        match self {
            Self::Waiting => Self::WAITING_TEXT.to_owned(),
            Self::Loaded(summary) => summary.total_text().to_owned(),
            Self::Failed(_) => Self::FAILED_TEXT.to_owned(),
        }
    }
}
