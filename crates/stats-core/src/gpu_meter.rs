use stats_probe::{GpuReader, GpuUsage, ProbeError};

use crate::GpuSummary;

#[derive(Debug)]
pub struct GpuMeter {
    reader: GpuReader,
    peak_fraction: f64,
}

impl GpuMeter {
    const NO_GPU_MESSAGE: &'static str = "This computer does not report GPU use";

    #[must_use]
    pub fn start() -> Self {
        Self {
            reader: GpuReader::start(),
            peak_fraction: 0.0,
        }
    }

    pub fn read(&mut self) -> Result<GpuSummary, ProbeError> {
        let reading = self.reader.read();
        self.next(reading)
    }

    pub fn next(
        &mut self,
        reading: Result<Option<GpuUsage>, ProbeError>,
    ) -> Result<GpuSummary, ProbeError> {
        let usage = reading?.ok_or_else(|| ProbeError::unavailable(Self::NO_GPU_MESSAGE))?;
        self.peak_fraction = self.peak_fraction.max(usage.fraction());
        Ok(GpuSummary::from_usage(&usage, self.peak_fraction))
    }
}
