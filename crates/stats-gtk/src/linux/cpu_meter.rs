use stats_core::{CpuSampler, CpuSummary};
use stats_probe::{CpuReader, CpuTimes, ProbeError};

use crate::linux::CpuState;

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

    pub fn read(&mut self) -> CpuState {
        self.next_state(CpuReader.read())
    }

    pub fn next_state(&mut self, current: Result<CpuTimes, ProbeError>) -> CpuState {
        Self::classify(self.sampler.as_mut(), current)
    }

    fn classify(
        sampler: Result<&mut CpuSampler, &mut String>,
        current: Result<CpuTimes, ProbeError>,
    ) -> CpuState {
        match (sampler, current) {
            (Err(message), _) => CpuState::Failed(message.clone()),
            (_, Err(error)) => CpuState::Failed(error.to_string()),
            (Ok(sampler), Ok(times)) => {
                CpuState::Loaded(CpuSummary::from_usage(sampler.next(times)))
            }
        }
    }
}
