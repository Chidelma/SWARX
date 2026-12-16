use crate::{MemoryPressure, ProbeError};

pub struct PressureStallParser;

impl PressureStallParser {
    const NAME: &'static str = "/proc/pressure/memory";
    const SOME_LINE_PREFIX: &'static str = "some ";
    const AVERAGE_PREFIX: &'static str = "avg10=";
    const WARNING_PERCENT: f64 = 10.0;
    const CRITICAL_PERCENT: f64 = 30.0;

    pub fn parse(text: &str) -> Result<MemoryPressure, ProbeError> {
        let average = Self::find_average(text)?;
        let percent = Self::parse_percent(average)?;
        Ok(Self::level_for(percent))
    }

    fn find_average(text: &str) -> Result<&str, ProbeError> {
        text.lines()
            .find(|line| line.starts_with(Self::SOME_LINE_PREFIX))
            .and_then(|line| {
                line.split_whitespace()
                    .find_map(|field| field.strip_prefix(Self::AVERAGE_PREFIX))
            })
            .ok_or_else(|| ProbeError::invalid_value(Self::NAME, "it has no some avg10 value"))
    }

    fn parse_percent(average: &str) -> Result<f64, ProbeError> {
        average.parse().map_err(|_| {
            ProbeError::invalid_value(Self::NAME, &format!("{average} is not a number"))
        })
    }

    fn level_for(percent: f64) -> MemoryPressure {
        if percent >= Self::CRITICAL_PERCENT {
            return MemoryPressure::Critical;
        }
        if percent >= Self::WARNING_PERCENT {
            return MemoryPressure::Warning;
        }
        MemoryPressure::Normal
    }
}
