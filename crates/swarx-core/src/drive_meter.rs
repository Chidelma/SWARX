use std::collections::HashMap;
use std::time::Instant;

use swarx_probe::{DiskCounters, DriveInfo, DriveReader, ProbeError};

use crate::{DriveRow, DriveSummary, RateCalculator};

#[derive(Debug, Default)]
pub struct DriveMeter {
    previous: HashMap<String, (DiskCounters, Instant)>,
}

impl DriveMeter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&mut self) -> Result<DriveSummary, ProbeError> {
        Ok(self.next(&DriveReader.read()?, Instant::now()))
    }

    pub fn next(&mut self, drives: &[DriveInfo], time: Instant) -> DriveSummary {
        let rows = drives
            .iter()
            .map(|drive| DriveRow::from_reading(drive, self.rates(drive, time)))
            .collect();
        self.remember(drives, time);
        DriveSummary::from_rows(rows)
    }

    fn rates(&self, drive: &DriveInfo, time: Instant) -> Option<(f64, f64)> {
        let current = drive.counters()?;
        let Some((previous, previous_time)) = self.previous.get(drive.id()) else {
            return Some((0.0, 0.0));
        };
        let seconds = time.saturating_duration_since(*previous_time).as_secs_f64();
        Some((
            RateCalculator::per_second(current.read_bytes(), previous.read_bytes(), seconds),
            RateCalculator::per_second(current.written_bytes(), previous.written_bytes(), seconds),
        ))
    }

    fn remember(&mut self, drives: &[DriveInfo], time: Instant) {
        self.previous = drives
            .iter()
            .filter_map(|drive| Some((drive.id().to_owned(), (drive.counters()?, time))))
            .collect();
    }
}
