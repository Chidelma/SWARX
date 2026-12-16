use swarx_probe::{CpuReader, CpuTimes, ProbeError};

use crate::{CoreSampler, CpuSampler, CpuSummary};

#[derive(Debug)]
pub struct CpuMeter {
    sampler: Result<CpuSampler, String>,
    cores: CoreSampler,
}

impl CpuMeter {
    #[must_use]
    pub fn start() -> Self {
        Self {
            cores: CoreSampler::new(&CpuReader.read_cores().unwrap_or_default()),
            ..Self::from_first(CpuReader.read())
        }
    }

    #[must_use]
    pub fn from_first(first: Result<CpuTimes, ProbeError>) -> Self {
        Self {
            sampler: first
                .map(CpuSampler::new)
                .map_err(|error| error.to_string()),
            cores: CoreSampler::default(),
        }
    }

    pub fn read(&mut self) -> Result<CpuSummary, ProbeError> {
        let summary = self.next(CpuReader.read())?;
        let cores = self.cores.next(&CpuReader.read_cores().unwrap_or_default());
        Ok(summary.with_cores(cores))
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
