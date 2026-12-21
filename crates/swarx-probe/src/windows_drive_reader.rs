use std::ptr;

use windows_sys::Win32::NetworkManagement::WNet::WNetGetConnectionW;
use windows_sys::Win32::Storage::FileSystem::{
    GetDriveTypeW, GetLogicalDriveStringsW, GetVolumeInformationW,
};

use crate::windows_disk_performance::WindowsDiskPerformance;
use crate::windows_disk_reader::WindowsDiskReader;
use crate::windows_drive_bus::WindowsDriveBus;
use crate::{BoundedCall, DiskSpace, DriveInfo, DriveKind, ProbeError};

pub(crate) struct WindowsDriveReader;

impl WindowsDriveReader {
    const DRIVES_NAME: &'static str = "GetLogicalDriveStringsW";
    const LIST_CAPACITY: usize = 512;
    const LABEL_CAPACITY: usize = 261;
    const REMOVABLE_DRIVE: u32 = 2;
    const FIXED_DRIVE: u32 = 3;
    const NETWORK_DRIVE: u32 = 4;
    const SHARE_CAPACITY: usize = 1024;
    const NO_ERROR: u32 = 0;
    const LETTER_LENGTH: usize = 2;
    const FAILURE: u32 = 0;
    const END: u16 = 0;

    pub(crate) fn read() -> Result<Vec<DriveInfo>, ProbeError> {
        let system = WindowsDiskReader::system_drive_root()?;
        Ok(Self::drive_roots()?
            .iter()
            .filter(|root| Self::is_shown(root))
            .filter_map(|root| Self::any_drive(root, &system))
            .collect())
    }

    fn drive_roots() -> Result<Vec<Vec<u16>>, ProbeError> {
        let mut buffer = [0_u16; Self::LIST_CAPACITY];
        let length = unsafe { GetLogicalDriveStringsW(buffer.len() as u32, buffer.as_mut_ptr()) };
        if length == Self::FAILURE {
            return Err(ProbeError::last_system_error(Self::DRIVES_NAME));
        }
        Ok(buffer[..length as usize]
            .split(|character| *character == Self::END)
            .filter(|root| !root.is_empty())
            .map(|root| root.iter().copied().chain([Self::END]).collect())
            .collect())
    }

    fn is_shown(root: &[u16]) -> bool {
        Self::is_local(root) || Self::is_network(root)
    }

    fn is_system(root: &[u16], system: &[u16]) -> bool {
        String::from_utf16_lossy(root).eq_ignore_ascii_case(&String::from_utf16_lossy(system))
    }

    fn is_removable(root: &[u16]) -> bool {
        unsafe { GetDriveTypeW(root.as_ptr()) == Self::REMOVABLE_DRIVE }
    }

    fn local_kind(root: &[u16], system: &[u16], device: &str) -> DriveKind {
        if Self::is_system(root, system) {
            return DriveKind::Internal;
        }
        if Self::is_removable(root) || WindowsDriveBus::is_external(device) {
            return DriveKind::External;
        }
        DriveKind::Internal
    }

    fn is_local(root: &[u16]) -> bool {
        let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
        kind == Self::REMOVABLE_DRIVE || kind == Self::FIXED_DRIVE
    }

    fn is_network(root: &[u16]) -> bool {
        unsafe { GetDriveTypeW(root.as_ptr()) == Self::NETWORK_DRIVE }
    }

    fn any_drive(root: &[u16], system: &[u16]) -> Option<DriveInfo> {
        if !Self::is_network(root) {
            return Self::drive(root, system);
        }
        Self::network_drive(root)
    }

    fn network_drive(root: &[u16]) -> Option<DriveInfo> {
        let letter = String::from_utf16_lossy(&root[..Self::LETTER_LENGTH]);
        let share = Self::share(&letter);
        let (space, name) = Self::bounded_space_and_name(root, &letter)?;
        Some(
            DriveInfo::new(share.unwrap_or_else(|| letter.clone()), name, space, None)
                .with_kind(DriveKind::Network),
        )
    }

    fn bounded_space_and_name(root: &[u16], letter: &str) -> Option<(DiskSpace, String)> {
        let owned_root = root.to_vec();
        let owned_letter = letter.to_owned();
        BoundedCall::run(letter, move || {
            Some((
                WindowsDiskReader::space_of(&owned_root)?,
                Self::name(&owned_root, &owned_letter),
            ))
        })
    }

    fn share(letter: &str) -> Option<String> {
        let local: Vec<u16> = letter.encode_utf16().chain([Self::END]).collect();
        let mut buffer = [0_u16; Self::SHARE_CAPACITY];
        let mut length = buffer.len() as u32;
        let status =
            unsafe { WNetGetConnectionW(local.as_ptr(), buffer.as_mut_ptr(), &raw mut length) };
        (status == Self::NO_ERROR).then(|| Self::text(&buffer))
    }

    fn text(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|character| *character == Self::END)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }

    fn drive(root: &[u16], system: &[u16]) -> Option<DriveInfo> {
        let letter = String::from_utf16_lossy(&root[..Self::LETTER_LENGTH]);
        let device = format!("\\\\.\\{letter}");
        Some(
            DriveInfo::new(
                letter.clone(),
                Self::name(root, &letter),
                WindowsDiskReader::space_of(root)?,
                WindowsDiskPerformance::read(&device),
            )
            .with_kind(Self::local_kind(root, system, &device)),
        )
    }

    fn name(root: &[u16], letter: &str) -> String {
        let label = Self::label(root);
        if label.is_empty() {
            return letter.to_owned();
        }
        format!("{label} ({letter})")
    }

    fn label(root: &[u16]) -> String {
        let mut buffer = [0_u16; Self::LABEL_CAPACITY];
        let status = unsafe {
            GetVolumeInformationW(
                root.as_ptr(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            )
        };
        if status == 0 {
            return String::new();
        }
        Self::text(&buffer)
    }
}
