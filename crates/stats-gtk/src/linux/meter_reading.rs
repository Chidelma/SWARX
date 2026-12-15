use stats_core::{CpuSummary, MemorySummary};

pub trait MeterReading {
    fn percent_text(&self) -> &str;

    fn fraction(&self) -> f64;

    fn detail_values(&self) -> [&str; 2];
}

impl MeterReading for CpuSummary {
    fn percent_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.user_text(), self.system_text()]
    }
}

impl MeterReading for MemorySummary {
    fn percent_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.used_text(), self.available_text()]
    }
}
