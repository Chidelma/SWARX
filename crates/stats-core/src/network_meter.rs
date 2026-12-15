use std::time::Instant;

use stats_probe::{InterfaceCounters, NetworkCounters, NetworkReader, ProbeError};

use crate::{NetworkSampler, NetworkSummary};

#[derive(Debug)]
pub struct NetworkMeter {
    sampler: Result<NetworkSampler, String>,
}

impl NetworkMeter {
    #[must_use]
    pub fn start() -> Self {
        Self::from_first(NetworkReader.read(), Instant::now())
    }

    #[must_use]
    pub fn from_first(first: Result<NetworkCounters, ProbeError>, time: Instant) -> Self {
        Self {
            sampler: first
                .map(|counters| NetworkSampler::new(counters, time))
                .map_err(|error| error.to_string()),
        }
    }

    pub fn read(&mut self) -> Result<NetworkSummary, ProbeError> {
        let interfaces = NetworkReader.read_interfaces()?;
        let summary = self.next(Ok(InterfaceCounters::total(&interfaces)), Instant::now())?;
        Ok(summary
            .with_interface(InterfaceCounters::busiest(&interfaces).map(InterfaceCounters::name)))
    }

    pub fn next(
        &mut self,
        current: Result<NetworkCounters, ProbeError>,
        time: Instant,
    ) -> Result<NetworkSummary, ProbeError> {
        let sampler = self
            .sampler
            .as_mut()
            .map_err(|message| ProbeError::unavailable(message))?;
        Ok(NetworkSummary::from_rates(sampler.next(current?, time)))
    }
}
