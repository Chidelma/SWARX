use swarx_probe::CpuTimes;

use crate::{CpuSampler, PercentFormatter};

#[derive(Clone, Debug, Default)]
pub struct CoreSampler {
    samplers: Vec<CpuSampler>,
}

impl CoreSampler {
    #[must_use]
    pub fn new(first: &[CpuTimes]) -> Self {
        Self {
            samplers: first.iter().copied().map(CpuSampler::new).collect(),
        }
    }

    pub fn next(&mut self, current: &[CpuTimes]) -> Vec<f64> {
        self.measure_or_restart(current)
    }

    fn measure_or_restart(&mut self, current: &[CpuTimes]) -> Vec<f64> {
        if current.len() != self.samplers.len() {
            *self = Self::new(current);
            return Vec::new();
        }
        self.measure(current)
    }

    fn measure(&mut self, current: &[CpuTimes]) -> Vec<f64> {
        self.samplers
            .iter_mut()
            .zip(current)
            .map(|(sampler, times)| PercentFormatter::clamp(sampler.next(*times).total_fraction()))
            .collect()
    }
}
