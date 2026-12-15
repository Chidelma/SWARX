use crate::{NetworkCounters, ProbeError};

pub struct NetDevParser;

impl NetDevParser {
    const NAME: &'static str = "/proc/net/dev";
    const HEADER_LINES: usize = 2;
    const LOOPBACK_NAME: &'static str = "lo";
    const NAME_SEPARATOR: char = ':';
    const SENT_FIELD_INDEX: usize = 8;

    pub fn parse(text: &str) -> Result<NetworkCounters, ProbeError> {
        text.lines()
            .skip(Self::HEADER_LINES)
            .map(Self::parse_line)
            .try_fold(NetworkCounters::default(), |total, counters| {
                Ok(total.plus(counters?))
            })
    }

    fn parse_line(line: &str) -> Result<NetworkCounters, ProbeError> {
        let (name, fields) = line.split_once(Self::NAME_SEPARATOR).ok_or_else(|| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("the line {line:?} has no interface name"),
            )
        })?;
        Self::count_unless_loopback(name.trim(), fields)
    }

    fn count_unless_loopback(name: &str, fields: &str) -> Result<NetworkCounters, ProbeError> {
        if name == Self::LOOPBACK_NAME {
            return Ok(NetworkCounters::default());
        }
        Self::parse_counters(name, fields)
    }

    fn parse_counters(name: &str, fields: &str) -> Result<NetworkCounters, ProbeError> {
        let values: Vec<&str> = fields.split_whitespace().collect();
        let received = Self::parse_field(name, values.first().copied())?;
        let sent = Self::parse_field(name, values.get(Self::SENT_FIELD_INDEX).copied())?;
        Ok(NetworkCounters::new(received, sent))
    }

    fn parse_field(name: &str, field: Option<&str>) -> Result<u64, ProbeError> {
        field.and_then(|text| text.parse().ok()).ok_or_else(|| {
            ProbeError::invalid_value(Self::NAME, &format!("the counters of {name} are not valid"))
        })
    }
}
