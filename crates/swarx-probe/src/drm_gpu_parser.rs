use crate::{GpuUsage, ProbeError};

pub struct DrmGpuParser;

impl DrmGpuParser {
    const NAME: &'static str = "gpu_busy_percent";
    const PERCENT: f64 = 100.0;

    pub fn parse(busy_text: &str, memory_text: Option<&str>) -> Result<GpuUsage, ProbeError> {
        let percent: f64 = busy_text.trim().parse().map_err(|_| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("{:?} is not a number", busy_text.trim()),
            )
        })?;
        Ok(GpuUsage::new(
            (percent / Self::PERCENT).clamp(0.0, 1.0),
            memory_text.and_then(|text| text.trim().parse().ok()),
        ))
    }
}
