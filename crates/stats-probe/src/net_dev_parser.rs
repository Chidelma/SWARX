use crate::{InterfaceCounters, NetworkCounters, ProbeError};

pub struct NetDevParser;

impl NetDevParser {
    const NAME: &'static str = "/proc/net/dev";
    const HEADER_LINES: usize = 2;
    const LOOPBACK_NAME: &'static str = "lo";
    const NAME_SEPARATOR: char = ':';
    const SENT_FIELD_INDEX: usize = 8;

    pub fn parse(text: &str) -> Result<NetworkCounters, ProbeError> {
        Ok(InterfaceCounters::total(&Self::parse_interfaces(text)?))
    }

    pub fn parse_interfaces(text: &str) -> Result<Vec<InterfaceCounters>, ProbeError> {
        let lines = text
            .lines()
            .skip(Self::HEADER_LINES)
            .map(Self::parse_line)
            .collect::<Result<Vec<Option<InterfaceCounters>>, ProbeError>>()?;
        Ok(lines.into_iter().flatten().collect())
    }

    fn parse_line(line: &str) -> Result<Option<InterfaceCounters>, ProbeError> {
        let (name, fields) = line.split_once(Self::NAME_SEPARATOR).ok_or_else(|| {
            ProbeError::invalid_value(
                Self::NAME,
                &format!("the line {line:?} has no interface name"),
            )
        })?;
        Self::count_unless_loopback(name.trim(), fields)
    }

    fn count_unless_loopback(
        name: &str,
        fields: &str,
    ) -> Result<Option<InterfaceCounters>, ProbeError> {
        if name == Self::LOOPBACK_NAME {
            return Ok(None);
        }
        Self::parse_counters(name, fields).map(Some)
    }

    fn parse_counters(name: &str, fields: &str) -> Result<InterfaceCounters, ProbeError> {
        let values: Vec<&str> = fields.split_whitespace().collect();
        let received = Self::parse_field(name, values.first().copied())?;
        let sent = Self::parse_field(name, values.get(Self::SENT_FIELD_INDEX).copied())?;
        Ok(InterfaceCounters::new(
            name.to_owned(),
            NetworkCounters::new(received, sent),
        ))
    }

    fn parse_field(name: &str, field: Option<&str>) -> Result<u64, ProbeError> {
        field.and_then(|text| text.parse().ok()).ok_or_else(|| {
            ProbeError::invalid_value(Self::NAME, &format!("the counters of {name} are not valid"))
        })
    }
}
