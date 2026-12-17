use crate::{CpuTimes, ProbeError};

pub struct ProcStatParser;

impl ProcStatParser {
    const NAME: &'static str = "/proc/stat";
    const TOTAL_LINE_PREFIX: &'static str = "cpu ";
    const CORE_LINE_PREFIX: &'static str = "cpu";
    const FIELD_COUNT: usize = 8;

    pub fn parse(text: &str) -> Result<CpuTimes, ProbeError> {
        let line = Self::find_total_line(text)?;
        let fields = Self::parse_fields(line)?;
        Ok(Self::to_times(fields))
    }

    pub fn parse_cores(text: &str) -> Result<Vec<CpuTimes>, ProbeError> {
        text.lines()
            .filter(|line| Self::is_core_line(line))
            .map(|line| Self::parse_fields(line).map(Self::to_times))
            .collect()
    }

    fn is_core_line(line: &str) -> bool {
        line.strip_prefix(Self::CORE_LINE_PREFIX)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|first| first.is_ascii_digit())
    }

    fn find_total_line(text: &str) -> Result<&str, ProbeError> {
        text.lines()
            .find(|line| line.starts_with(Self::TOTAL_LINE_PREFIX))
            .ok_or_else(|| ProbeError::invalid_value(Self::NAME, "it has no total cpu line"))
    }

    fn parse_fields(line: &str) -> Result<[u64; Self::FIELD_COUNT], ProbeError> {
        let fields = line
            .split_whitespace()
            .skip(1)
            .take(Self::FIELD_COUNT)
            .map(Self::parse_field)
            .collect::<Result<Vec<u64>, ProbeError>>()?;
        Self::check_field_count(fields)
    }

    fn parse_field(field: &str) -> Result<u64, ProbeError> {
        field
            .parse()
            .map_err(|_| ProbeError::invalid_value(Self::NAME, &format!("{field} is not a number")))
    }

    fn check_field_count(fields: Vec<u64>) -> Result<[u64; Self::FIELD_COUNT], ProbeError> {
        let count = fields.len();
        fields.try_into().map_err(|_| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("the cpu line has {count} values, not {}", Self::FIELD_COUNT),
            )
        })
    }

    fn to_times(fields: [u64; Self::FIELD_COUNT]) -> CpuTimes {
        let [
            user,
            nice,
            system,
            idle,
            io_wait,
            interrupt,
            soft_interrupt,
            steal,
        ] = fields;
        CpuTimes::new(
            user + nice,
            system + interrupt + soft_interrupt + steal,
            idle + io_wait,
        )
    }
}
