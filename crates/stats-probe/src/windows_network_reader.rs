use std::ptr;
use std::slice;

use windows_sys::Win32::Foundation::NO_ERROR;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_ROW2, MIB_IF_TABLE2,
};

use crate::{InterfaceCounters, NetworkCounters, ProbeError};

pub(crate) struct WindowsNetworkReader;

impl WindowsNetworkReader {
    const NAME: &'static str = "GetIfTable2";
    const HARDWARE_INTERFACE_FLAG: u8 = 1;

    pub(crate) fn read() -> Result<Vec<InterfaceCounters>, ProbeError> {
        let mut table: *mut MIB_IF_TABLE2 = ptr::null_mut();
        let status = unsafe { GetIfTable2(&raw mut table) };
        Self::check_status(status)?;
        let interfaces = Self::collect_rows(Self::rows(table));
        unsafe { FreeMibTable(table.cast()) };
        Ok(interfaces)
    }

    fn check_status(status: u32) -> Result<(), ProbeError> {
        if status == NO_ERROR {
            return Ok(());
        }
        Err(ProbeError::invalid_value(
            Self::NAME,
            &format!("it returned error {status}"),
        ))
    }

    fn rows<'table>(table: *const MIB_IF_TABLE2) -> &'table [MIB_IF_ROW2] {
        unsafe {
            let count = (*table).NumEntries as usize;
            slice::from_raw_parts((&raw const (*table).Table).cast::<MIB_IF_ROW2>(), count)
        }
    }

    fn collect_rows(rows: &[MIB_IF_ROW2]) -> Vec<InterfaceCounters> {
        rows.iter()
            .filter(|row| Self::is_counted(row))
            .map(Self::interface_of)
            .collect()
    }

    fn interface_of(row: &MIB_IF_ROW2) -> InterfaceCounters {
        InterfaceCounters::new(
            Self::text_of(&row.Alias),
            NetworkCounters::new(row.InOctets, row.OutOctets),
        )
    }

    fn text_of(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }

    fn is_counted(row: &MIB_IF_ROW2) -> bool {
        let hardware =
            row.InterfaceAndOperStatusFlags._bitfield & Self::HARDWARE_INTERFACE_FLAG != 0;
        hardware && row.Type != IF_TYPE_SOFTWARE_LOOPBACK
    }
}
