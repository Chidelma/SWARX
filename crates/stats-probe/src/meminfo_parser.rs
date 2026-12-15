use crate::{MemoryInfo, ProbeError};

pub struct MeminfoParser;

impl MeminfoParser {
    const NAME: &'static str = "/proc/meminfo";
    const TOTAL_KEY: &'static str = "MemTotal:";
    const AVAILABLE_KEY: &'static str = "MemAvailable:";
    const KILOBYTE_UNIT: &'static str = "kB";
    const BYTES_PER_KILOBYTE: u64 = 1024;

    pub fn parse(text: &str) -> Result<MemoryInfo, ProbeError> {
        let total = Self::read_value(text, Self::TOTAL_KEY)?;
        let available = Self::read_value(text, Self::AVAILABLE_KEY)?;
        Ok(MemoryInfo::new(total, available))
    }

    fn read_value(text: &str, key: &str) -> Result<u64, ProbeError> {
        let line = Self::find_line(text, key)?;
        let kilobytes = Self::parse_kilobytes(line, key)?;
        Ok(kilobytes.saturating_mul(Self::BYTES_PER_KILOBYTE))
    }

    fn find_line<'text>(text: &'text str, key: &str) -> Result<&'text str, ProbeError> {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .ok_or_else(|| ProbeError::invalid_value(Self::NAME, &format!("it has no {key} line")))
    }

    fn parse_kilobytes(line: &str, key: &str) -> Result<u64, ProbeError> {
        line.trim()
            .trim_end_matches(Self::KILOBYTE_UNIT)
            .trim()
            .parse()
            .map_err(|_| {
                ProbeError::invalid_value(Self::NAME, &format!("the {key} value is not a number"))
            })
    }
}
