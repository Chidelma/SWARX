use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR,
    STORAGE_PROPERTY_QUERY, StorageDeviceProperty,
};

use crate::windows_disk_performance::WindowsDiskPerformance;

pub(crate) struct WindowsDriveBus;

impl WindowsDriveBus {
    const EXTERNAL_BUSES: [i32; 4] = [4, 7, 12, 13];
    const REPLY_WORDS: usize = 128;
    const FAILURE: i32 = 0;

    pub(crate) fn is_external(path: &str) -> bool {
        WindowsDiskPerformance::open(path).is_some_and(|handle| {
            let bus = Self::bus_type(handle);
            unsafe { CloseHandle(handle) };
            bus.is_some_and(|bus| Self::EXTERNAL_BUSES.contains(&bus))
        })
    }

    fn bus_type(handle: HANDLE) -> Option<i32> {
        let query = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceProperty,
            QueryType: PropertyStandardQuery,
            AdditionalParameters: [0],
        };
        let mut reply = [0_u64; Self::REPLY_WORDS];
        let mut returned = 0_u32;
        let status = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                (&raw const query).cast(),
                size_of::<STORAGE_PROPERTY_QUERY>() as u32,
                reply.as_mut_ptr().cast(),
                size_of_val(&reply) as u32,
                &raw mut returned,
                ptr::null_mut(),
            )
        };
        let descriptor = unsafe { ptr::read(reply.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>()) };
        (status != Self::FAILURE).then_some(descriptor.BusType)
    }
}
