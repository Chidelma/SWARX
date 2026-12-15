use std::time::Instant;

use stats_probe::{DiskCounters, DiskReader, DiskSpace, ProbeError};

use crate::{DiskSampler, DiskSummary};

#[derive(Debug)]
pub struct DiskMeter {
    sampler: Result<DiskSampler, String>,
}

impl DiskMeter {
    #[must_use]
    pub fn start() -> Self {
        Self::from_first(DiskReader.read_counters(), Instant::now())
    }

    #[must_use]
    pub fn from_first(first: Result<DiskCounters, ProbeError>, time: Instant) -> Self {
        Self {
            sampler: first
                .map(|counters| DiskSampler::new(counters, time))
                .map_err(|error| error.to_string()),
        }
    }

    pub fn read(&mut self) -> Result<DiskSummary, ProbeError> {
        let space = DiskReader.read_space()?;
        self.next(&space, DiskReader.read_counters(), Instant::now())
    }

    pub fn next(
        &mut self,
        space: &DiskSpace,
        counters: Result<DiskCounters, ProbeError>,
        time: Instant,
    ) -> Result<DiskSummary, ProbeError> {
        let sampler = self
            .sampler
            .as_mut()
            .map_err(|message| ProbeError::unavailable(message))?;
        Ok(DiskSummary::from_reading(
            space,
            sampler.next(counters?, time),
        ))
    }
}
