use std::ffi::CStr;
use std::ptr;

use crate::{InterfaceCounters, NetworkCounters, ProbeError};

pub(crate) struct MacosNetworkReader;

impl MacosNetworkReader {
    const NAME: &'static str = "NET_RT_IFLIST2";
    const SUCCESS: i32 = 0;

    pub(crate) fn read() -> Result<Vec<InterfaceCounters>, ProbeError> {
        let buffer = Self::read_interface_list()?;
        Ok(Self::collect_interfaces(&buffer))
    }

    fn management_base() -> [libc::c_int; 6] {
        [libc::CTL_NET, libc::PF_ROUTE, 0, 0, libc::NET_RT_IFLIST2, 0]
    }

    fn read_interface_list() -> Result<Vec<u8>, ProbeError> {
        let mut name = Self::management_base();
        let mut length = 0_usize;
        Self::call_sysctl(&mut name, ptr::null_mut(), &mut length)?;
        let mut buffer = vec![0_u8; length];
        Self::call_sysctl(&mut name, buffer.as_mut_ptr(), &mut length)?;
        buffer.truncate(length);
        Ok(buffer)
    }

    fn call_sysctl(
        name: &mut [libc::c_int; 6],
        buffer: *mut u8,
        length: &mut usize,
    ) -> Result<(), ProbeError> {
        let status = unsafe {
            libc::sysctl(
                name.as_mut_ptr(),
                6,
                buffer.cast(),
                length,
                ptr::null_mut(),
                0,
            )
        };
        Self::check_status(status)
    }

    fn check_status(status: i32) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::last_system_error(Self::NAME))
    }

    fn collect_interfaces(buffer: &[u8]) -> Vec<InterfaceCounters> {
        let mut interfaces = Vec::new();
        let mut offset = 0;
        while let Some(length) = Self::message_length(buffer, offset) {
            interfaces.extend(Self::message_interface(&buffer[offset..offset + length]));
            offset += length;
        }
        interfaces
    }

    fn message_length(buffer: &[u8], offset: usize) -> Option<usize> {
        let header = buffer.get(offset..offset + size_of::<libc::if_msghdr>())?;
        let message = unsafe { ptr::read_unaligned(header.as_ptr().cast::<libc::if_msghdr>()) };
        let length = usize::from(message.ifm_msglen);
        (length > 0 && offset + length <= buffer.len()).then_some(length)
    }

    fn message_interface(message: &[u8]) -> Option<InterfaceCounters> {
        Self::read_interface_message(message)
            .filter(Self::is_counted)
            .map(|header| {
                InterfaceCounters::new(
                    Self::interface_name(header.ifm_index),
                    NetworkCounters::new(header.ifm_data.ifi_ibytes, header.ifm_data.ifi_obytes),
                )
            })
    }

    fn interface_name(index: u16) -> String {
        let mut buffer = [0 as libc::c_char; libc::IF_NAMESIZE];
        let name = unsafe { libc::if_indextoname(u32::from(index), buffer.as_mut_ptr()) };
        if name.is_null() {
            return index.to_string();
        }
        unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned()
    }

    fn read_interface_message(message: &[u8]) -> Option<libc::if_msghdr2> {
        let bytes = message.get(..size_of::<libc::if_msghdr2>())?;
        Some(unsafe { ptr::read_unaligned(bytes.as_ptr().cast::<libc::if_msghdr2>()) })
    }

    fn is_counted(header: &libc::if_msghdr2) -> bool {
        i32::from(header.ifm_type) == libc::RTM_IFINFO2
            && header.ifm_flags & libc::IFF_LOOPBACK == 0
    }
}
