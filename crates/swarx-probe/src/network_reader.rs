#[cfg(target_os = "linux")]
use crate::linux_network_reader::LinuxNetworkReader as PlatformNetworkReader;
#[cfg(target_os = "macos")]
use crate::macos_network_reader::MacosNetworkReader as PlatformNetworkReader;
#[cfg(target_os = "windows")]
use crate::windows_network_reader::WindowsNetworkReader as PlatformNetworkReader;
use crate::{InterfaceCounters, NetworkCounters, ProbeError};

#[derive(Clone, Copy, Debug, Default)]
pub struct NetworkReader;

impl NetworkReader {
    pub fn read(self) -> Result<NetworkCounters, ProbeError> {
        Ok(InterfaceCounters::total(&self.read_interfaces()?))
    }

    pub fn read_interfaces(self) -> Result<Vec<InterfaceCounters>, ProbeError> {
        PlatformNetworkReader::read()
    }
}
