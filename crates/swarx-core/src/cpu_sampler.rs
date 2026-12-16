use swarx_probe::CpuTimes;

use crate::CpuUsage;

#[derive(Clone, Copy, Debug)]
pub struct CpuSampler {
    previous: CpuTimes,
}

impl CpuSampler {
    #[must_use]
    pub const fn new(first: CpuTimes) -> Self {
        Self { previous: first }
    }

    pub fn next(&mut self, current: CpuTimes) -> CpuUsage {
        let usage = Self::usage_between(self.previous, current);
        self.previous = current;
        usage
    }

    fn usage_between(previous: CpuTimes, current: CpuTimes) -> CpuUsage {
        let user = current.user().saturating_sub(previous.user());
        let system = current.system().saturating_sub(previous.system());
        let idle = current.idle().saturating_sub(previous.idle());
        Self::fractions(user, system, user + system + idle)
    }

    fn fractions(user: u64, system: u64, total: u64) -> CpuUsage {
        if total == 0 {
            return CpuUsage::default();
        }
        CpuUsage::new(user as f64 / total as f64, system as f64 / total as f64)
    }
}
