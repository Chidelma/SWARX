use std::fs;

use crate::{InterfaceCounters, NetDevParser, ProbeError};

pub(crate) struct LinuxNetworkReader;

impl LinuxNetworkReader {
    const PATH: &'static str = "/proc/net/dev";

    pub(crate) fn read() -> Result<Vec<InterfaceCounters>, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        NetDevParser::parse_interfaces(&text)
    }
}
