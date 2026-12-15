use std::time::Instant;

use stats_probe::NetworkCounters;

use crate::NetworkRates;

#[derive(Clone, Copy, Debug)]
pub struct NetworkSampler {
    previous: NetworkCounters,
    previous_time: Instant,
    peak_bytes_per_second: f64,
}

impl NetworkSampler {
    #[must_use]
    pub const fn new(first: NetworkCounters, time: Instant) -> Self {
        Self {
            previous: first,
            previous_time: time,
            peak_bytes_per_second: 0.0,
        }
    }

    pub fn next(&mut self, current: NetworkCounters, time: Instant) -> NetworkRates {
        let seconds = time
            .saturating_duration_since(self.previous_time)
            .as_secs_f64();
        let download = Self::per_second(
            current.received_bytes(),
            self.previous.received_bytes(),
            seconds,
        );
        let upload = Self::per_second(current.sent_bytes(), self.previous.sent_bytes(), seconds);
        self.peak_bytes_per_second = self.peak_bytes_per_second.max(download + upload);
        self.previous = current;
        self.previous_time = time;
        NetworkRates::new(download, upload, self.peak_bytes_per_second)
    }

    fn per_second(current: u64, previous: u64, seconds: f64) -> f64 {
        if seconds <= 0.0 {
            return 0.0;
        }
        current.saturating_sub(previous) as f64 / seconds
    }
}
