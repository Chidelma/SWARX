use std::time::Instant;

use stats_probe::DiskCounters;

use crate::{DiskRates, RateCalculator};

#[derive(Clone, Copy, Debug)]
pub struct DiskSampler {
    previous: DiskCounters,
    previous_time: Instant,
}

impl DiskSampler {
    #[must_use]
    pub const fn new(first: DiskCounters, time: Instant) -> Self {
        Self {
            previous: first,
            previous_time: time,
        }
    }

    pub fn next(&mut self, current: DiskCounters, time: Instant) -> DiskRates {
        let seconds = time
            .saturating_duration_since(self.previous_time)
            .as_secs_f64();
        let rates = DiskRates::new(
            RateCalculator::per_second(current.read_bytes(), self.previous.read_bytes(), seconds),
            RateCalculator::per_second(
                current.written_bytes(),
                self.previous.written_bytes(),
                seconds,
            ),
        );
        self.previous = current;
        self.previous_time = time;
        rates
    }
}
