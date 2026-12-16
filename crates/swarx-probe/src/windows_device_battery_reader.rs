use std::ptr;

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDevicePropertyW,
};
use windows_sys::Win32::Devices::Properties::DEVPKEY_Device_FriendlyName;
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::GUID;

use crate::{DeviceBattery, ProbeError};

pub(crate) struct WindowsDeviceBatteryReader;

impl WindowsDeviceBatteryReader {
    const NAME: &'static str = "SetupDiGetClassDevsW";
    const BATTERY_KEY: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x104e_a319_6ee2_4701_bd47_8ddb_f425_bbe5),
        pid: 2,
    };
    const INVALID_SET: HDEVINFO = -1;
    const NAME_CAPACITY: usize = 256;
    const UNKNOWN_NAME: &'static str = "Unknown device";
    const FAILURE: i32 = 0;
    const PERCENT: f64 = 100.0;

    pub(crate) fn read() -> Result<Vec<DeviceBattery>, ProbeError> {
        let set = Self::open_device_set()?;
        let devices = Self::collect_devices(set);
        unsafe { SetupDiDestroyDeviceInfoList(set) };
        Ok(devices)
    }

    fn open_device_set() -> Result<HDEVINFO, ProbeError> {
        let set = unsafe {
            SetupDiGetClassDevsW(
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_ALLCLASSES,
            )
        };
        Self::check_set(set)
    }

    fn check_set(set: HDEVINFO) -> Result<HDEVINFO, ProbeError> {
        if set != Self::INVALID_SET {
            return Ok(set);
        }
        Err(ProbeError::last_system_error(Self::NAME))
    }

    fn collect_devices(set: HDEVINFO) -> Vec<DeviceBattery> {
        let mut devices = Vec::new();
        let mut index = 0;
        while let Some(device) = Self::device_at(set, index) {
            devices.extend(Self::read_device(set, &device));
            index += 1;
        }
        devices
    }

    fn device_at(set: HDEVINFO, index: u32) -> Option<SP_DEVINFO_DATA> {
        let mut device = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..SP_DEVINFO_DATA::default()
        };
        let status = unsafe { SetupDiEnumDeviceInfo(set, index, &raw mut device) };
        (status != Self::FAILURE).then_some(device)
    }

    fn read_device(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Option<DeviceBattery> {
        let mut percent = 0_u8;
        Self::read_property(
            set,
            device,
            &Self::BATTERY_KEY,
            (&raw mut percent).cast(),
            1,
        )?;
        Some(DeviceBattery::new(
            Self::device_name(set, device),
            (f64::from(percent) / Self::PERCENT).clamp(0.0, 1.0),
        ))
    }

    fn device_name(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> String {
        let mut buffer = [0_u16; Self::NAME_CAPACITY];
        let size = (buffer.len() * size_of::<u16>()) as u32;
        Self::read_property(
            set,
            device,
            &DEVPKEY_Device_FriendlyName,
            buffer.as_mut_ptr().cast(),
            size,
        )
        .map_or_else(
            || Self::UNKNOWN_NAME.to_owned(),
            |()| Self::text_of(&buffer),
        )
    }

    fn read_property(
        set: HDEVINFO,
        device: &SP_DEVINFO_DATA,
        key: &DEVPROPKEY,
        buffer: *mut u8,
        size: u32,
    ) -> Option<()> {
        let mut property_type = 0_u32;
        let status = unsafe {
            SetupDiGetDevicePropertyW(
                set,
                device,
                key,
                &raw mut property_type,
                buffer,
                size,
                ptr::null_mut(),
                0,
            )
        };
        (status != Self::FAILURE).then_some(())
    }

    fn text_of(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }
}
