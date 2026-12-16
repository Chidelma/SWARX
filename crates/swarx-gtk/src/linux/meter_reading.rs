use swarx_core::{
    BatteryForecast, BatterySummary, CpuSummary, DiskSummary, GpuSummary, LoadLevel, MemorySummary,
    NetworkSummary,
};

use crate::linux::RateNumber;

pub trait MeterReading {
    fn headline_text(&self) -> &str;

    fn fraction(&self) -> f64;

    fn detail_values(&self) -> Vec<&str>;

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

    fn bar_value(&self) -> String {
        self.headline_text().to_owned()
    }

    fn bar_detail(&self) -> String {
        String::new()
    }

    fn shows_rates(&self) -> bool {
        false
    }

    fn forecast(&self) -> Option<BatteryForecast> {
        None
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

    fn detail_values(&self) -> Vec<&str> {
        vec![self.user_text(), self.system_text()]
    }

    fn bar_fractions(&self) -> &[f64] {
        self.core_fractions()
    }

    fn bar_detail(&self) -> String {
        self.cores_text().to_owned()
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

    fn detail_values(&self) -> Vec<&str> {
        vec![self.used_text(), self.pressure_text()]
    }

    fn bar_detail(&self) -> String {
        self.used_text().to_owned()
    }
}

impl MeterReading for NetworkSummary {
    fn headline_text(&self) -> &str {
        self.headline_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> Vec<&str> {
        vec![
            self.download_text(),
            self.upload_text(),
            self.interface_text(),
        ]
    }

    fn history_fraction(&self) -> f64 {
        self.download_fraction()
    }

    fn second_fraction(&self) -> Option<f64> {
        Some(self.upload_fraction())
    }

    fn bar_value(&self) -> String {
        RateNumber::with_arrow("\u{2193}", self.download_text())
    }

    fn bar_detail(&self) -> String {
        RateNumber::with_arrow("\u{2191}", self.upload_text())
    }

    fn shows_rates(&self) -> bool {
        true
    }
}

impl MeterReading for DiskSummary {
    fn level(&self) -> LoadLevel {
        LoadLevel::for_fraction(self.fraction())
    }

    fn history_fraction(&self) -> f64 {
        self.read_fraction()
    }

    fn second_fraction(&self) -> Option<f64> {
        Some(self.write_fraction())
    }

    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> Vec<&str> {
        vec![self.read_text(), self.write_text(), self.free_text()]
    }

    fn bar_detail(&self) -> String {
        RateNumber::without_unit(self.rates_text())
    }
}

impl MeterReading for BatterySummary {
    fn headline_text(&self) -> &str {
        self.percent_text()
    }

    fn fraction(&self) -> f64 {
        self.fraction()
    }

    fn detail_values(&self) -> Vec<&str> {
        vec![self.state_text(), self.time_text()]
    }

    fn forecast(&self) -> Option<BatteryForecast> {
        self.forecast()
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

    fn detail_values(&self) -> Vec<&str> {
        vec![self.memory_text(), self.peak_text()]
    }

    fn bar_detail(&self) -> String {
        self.in_use_text().to_owned()
    }
}
