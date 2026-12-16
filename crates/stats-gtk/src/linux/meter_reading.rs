use stats_core::{
    BatterySummary, CpuSummary, DiskSummary, GpuSummary, LoadLevel, MemorySummary, NetworkSummary,
};

pub trait MeterReading {
    fn headline_text(&self) -> &str;

    fn fraction(&self) -> f64;

    fn detail_values(&self) -> [&str; 2];

    fn level(&self) -> LoadLevel {
        LoadLevel::Normal
    }

    fn history_fraction(&self) -> f64 {
        self.fraction()
    }

    fn second_fraction(&self) -> Option<f64> {
        None
    }

    fn bar_fractions(&self) -> &[f64] {
        &[]
    }
}

impl MeterReading for CpuSummary {
    fn level(&self) -> LoadLevel {
        LoadLevel::for_fraction(self.fraction())
    }

    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.user_text(), self.system_text()]
    }

    fn bar_fractions(&self) -> &[f64] {
        self.core_fractions()
    }
}

impl MeterReading for MemorySummary {
    fn level(&self) -> LoadLevel {
        LoadLevel::for_fraction(self.fraction())
    }

    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.used_text(), self.pressure_text()]
    }
}

impl MeterReading for NetworkSummary {
    fn headline_text(&self) -> &str {
        self.headline_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.download_text(), self.upload_text()]
    }

    fn history_fraction(&self) -> f64 {
        self.download_fraction()
    }

    fn second_fraction(&self) -> Option<f64> {
        Some(self.upload_fraction())
    }
}

impl MeterReading for DiskSummary {
    fn level(&self) -> LoadLevel {
        LoadLevel::for_fraction(self.fraction())
    }

    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.free_text(), self.activity_text()]
    }
}

impl MeterReading for BatterySummary {
    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.state_text(), self.time_text()]
    }
}

impl MeterReading for GpuSummary {
    fn level(&self) -> LoadLevel {
        LoadLevel::for_fraction(self.fraction())
    }

    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> [&str; 2] {
        [self.memory_text(), self.peak_text()]
    }
}
