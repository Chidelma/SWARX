use stats_probe::{CpuReader, CpuTimes, ProbeError};

use crate::{CpuSampler, CpuSummary};

#[derive(Debug)]
pub struct CpuMeter {
    sampler: Result<CpuSampler, String>,
}

impl CpuMeter {
    #[must_use]
    pub fn start() -> Self {
        Self::from_first(CpuReader.read())
    }

    #[must_use]
    pub fn from_first(first: Result<CpuTimes, ProbeError>) -> Self {
        Self {
            sampler: first
                .map(CpuSampler::new)
                .map_err(|error| error.to_string()),
        }
    }

    pub fn read(&mut self) -> Result<CpuSummary, ProbeError> {
        self.next(CpuReader.read())
    }

    pub fn next(
        &mut self,
        current: Result<CpuTimes, ProbeError>,
    ) -> Result<CpuSummary, ProbeError> {
        Self::measure(self.sampler.as_mut(), current)
    }

    fn measure(
        sampler: Result<&mut CpuSampler, &mut String>,
        current: Result<CpuTimes, ProbeError>,
    ) -> Result<CpuSummary, ProbeError> {
        let sampler = sampler.map_err(|message| ProbeError::unavailable(message))?;
        Ok(CpuSummary::from_usage(sampler.next(current?)))
    }
}
