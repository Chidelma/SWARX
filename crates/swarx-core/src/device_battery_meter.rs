use std::time::{Duration, Instant};

use swarx_probe::{DeviceBattery, DeviceBatteryReader, ProbeError};

use crate::DeviceBatterySummary;

#[derive(Debug, Default)]
pub struct DeviceBatteryMeter {
    latest: Option<(Instant, DeviceBatterySummary)>,
}

impl DeviceBatteryMeter {
    const REFRESH_INTERVAL: Duration = Duration::from_secs(30);

    #[must_use]
    pub const fn new() -> Self {
        Self { latest: None }
    }

    pub fn read(&mut self) -> Result<DeviceBatterySummary, ProbeError> {
        self.next(Instant::now(), || DeviceBatteryReader.read())
    }

    pub fn next(
        &mut self,
        now: Instant,
        read: impl FnOnce() -> Result<Vec<DeviceBattery>, ProbeError>,
    ) -> Result<DeviceBatterySummary, ProbeError> {
        self.fresh_summary(now)
            .map_or_else(|| self.reload(now, read), Ok)
    }

    fn fresh_summary(&self, now: Instant) -> Option<DeviceBatterySummary> {
        self.latest
            .as_ref()
            .filter(|(time, _)| now.saturating_duration_since(*time) < Self::REFRESH_INTERVAL)
            .map(|(_, summary)| summary.clone())
    }

    fn reload(
        &mut self,
        now: Instant,
        read: impl FnOnce() -> Result<Vec<DeviceBattery>, ProbeError>,
    ) -> Result<DeviceBatterySummary, ProbeError> {
        let summary = DeviceBatterySummary::from_devices(&read()?);
        self.latest = Some((now, summary.clone()));
        Ok(summary)
    }
}
