use std::fs;

use crate::{NetDevParser, NetworkCounters, ProbeError};

pub(crate) struct LinuxNetworkReader;

impl LinuxNetworkReader {
    const PATH: &'static str = "/proc/net/dev";

    pub(crate) fn read() -> Result<NetworkCounters, ProbeError> {
        let text =
            fs::read_to_string(Self::PATH).map_err(|error| ProbeError::file(Self::PATH, error))?;
        NetDevParser::parse(&text)
    }
}
