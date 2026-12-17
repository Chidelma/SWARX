use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::slice;

use crate::macos_disk_reader::MacosDiskReader;
use crate::macos_io_registry::MacosIoRegistry;
use crate::{DiskCounters, DiskSpace, DriveInfo, MountEntry, ProbeError};

pub(crate) struct MacosDriveReader;

impl MacosDriveReader {
    const MOUNTS_NAME: &'static str = "getmntinfo";
    const VOLUMES_FOLDER: &'static str = "/Volumes/";
    const DEVICE_PREFIX: &'static str = "/dev/";
    const NO_FLAGS: u32 = 0;

    pub(crate) fn read() -> Result<Vec<DriveInfo>, ProbeError> {
        Ok(Self::mounts()?
            .iter()
            .filter(|info| Self::is_external(info))
            .map(Self::drive)
            .collect())
    }

    fn mounts() -> Result<&'static [libc::statfs], ProbeError> {
        let mut list: *mut libc::statfs = ptr::null_mut();
        let count = unsafe { libc::getmntinfo(&raw mut list, libc::MNT_NOWAIT) };
        let length = usize::try_from(count)
            .ok()
            .filter(|length| *length > 0)
            .ok_or_else(|| ProbeError::last_system_error(Self::MOUNTS_NAME))?;
        Ok(unsafe { slice::from_raw_parts(list, length) })
    }

    fn is_external(info: &libc::statfs) -> bool {
        let local = info.f_flags & libc::MNT_LOCAL as u32 != Self::NO_FLAGS;
        let hidden = info.f_flags & libc::MNT_DONTBROWSE as u32 != Self::NO_FLAGS;
        local && !hidden && Self::text(&info.f_mntonname).starts_with(Self::VOLUMES_FOLDER)
    }

    fn drive(info: &libc::statfs) -> DriveInfo {
        let entry = MountEntry::new(
            Self::text(&info.f_mntfromname),
            Self::text(&info.f_mntonname),
        );
        let block_size = u64::from(info.f_bsize);
        DriveInfo::new(
            entry.device().to_owned(),
            entry.name().to_owned(),
            DiskSpace::new(
                info.f_blocks.saturating_mul(block_size),
                info.f_bavail.saturating_mul(block_size),
            ),
            Self::counters(entry.device()),
        )
    }

    fn text(characters: &[c_char]) -> String {
        unsafe { CStr::from_ptr(characters.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    fn counters(device: &str) -> Option<DiskCounters> {
        let name = CString::new(device.strip_prefix(Self::DEVICE_PREFIX)?).ok()?;
        let driver = Self::storage_driver(MacosIoRegistry::bsd_service(&name)?)?;
        let counters = MacosDiskReader::driver_counters(driver);
        MacosIoRegistry::release(driver);
        Some(counters)
    }

    fn storage_driver(entry: u32) -> Option<u32> {
        let mut current = entry;
        while !MacosIoRegistry::conforms_to(current, MacosDiskReader::DRIVER_CLASS) {
            let parent = MacosIoRegistry::parent(current);
            MacosIoRegistry::release(current);
            current = parent?;
        }
        Some(current)
    }
}
