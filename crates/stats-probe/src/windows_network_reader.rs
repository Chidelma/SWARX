use std::ptr;
use std::slice;

use windows_sys::Win32::Foundation::NO_ERROR;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_ROW2, MIB_IF_TABLE2,
};

use crate::{NetworkCounters, ProbeError};

pub(crate) struct WindowsNetworkReader;

impl WindowsNetworkReader {
    const NAME: &'static str = "GetIfTable2";
    const HARDWARE_INTERFACE_FLAG: u8 = 1;

    pub(crate) fn read() -> Result<NetworkCounters, ProbeError> {
        let mut table: *mut MIB_IF_TABLE2 = ptr::null_mut();
        let status = unsafe { GetIfTable2(&raw mut table) };
        Self::check_status(status)?;
        let counters = Self::sum_rows(Self::rows(table));
        unsafe { FreeMibTable(table.cast()) };
        Ok(counters)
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

    fn sum_rows(rows: &[MIB_IF_ROW2]) -> NetworkCounters {
        rows.iter()
            .filter(|row| Self::is_counted(row))
            .fold(NetworkCounters::default(), |total, row| {
                total.plus(NetworkCounters::new(row.InOctets, row.OutOctets))
            })
    }

    fn is_counted(row: &MIB_IF_ROW2) -> bool {
        let hardware =
            row.InterfaceAndOperStatusFlags._bitfield & Self::HARDWARE_INTERFACE_FLAG != 0;
        hardware && row.Type != IF_TYPE_SOFTWARE_LOOPBACK
    }
}
