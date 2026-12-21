use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::slice;

use crate::macos_disk_reader::MacosDiskReader;
use crate::macos_io_registry::MacosIoRegistry;
use crate::macos_volume_name::MacosVolumeName;
use crate::{DiskCounters, DiskSpace, DriveInfo, DriveKind, MountEntry, ProbeError};

pub(crate) struct MacosDriveReader;

impl MacosDriveReader {
    const MOUNTS_NAME: &'static str = "getmntinfo";
    const VOLUMES_FOLDER: &'static str = "/Volumes/";
    const DEVICE_PREFIX: &'static str = "/dev/";
    const NO_FLAGS: u32 = 0;
    const NETWORK_TYPES: [&'static str; 4] = ["nfs", "smbfs", "afpfs", "webdav"];
    const ROOT_FOLDER: &'static str = "/";
    const PROTOCOL_KEY: &'static CStr = c"Protocol Characteristics";
    const LOCATION_KEY: &'static CStr = c"Physical Interconnect Location";
    const INTERNAL_LOCATION: &'static CStr = c"Internal";

    pub(crate) fn read() -> Result<Vec<DriveInfo>, ProbeError> {
        Ok(Self::mounts()?
            .iter()
            .filter(|info| Self::is_shown(info))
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

    fn is_shown(info: &libc::statfs) -> bool {
        let hidden = info.f_flags & libc::MNT_DONTBROWSE as u32 != Self::NO_FLAGS;
        let shown = Self::is_local(info) || Self::is_network(info);
        shown && !hidden && Self::is_drive_folder(&Self::text(&info.f_mntonname))
    }

    fn is_drive_folder(mount_point: &str) -> bool {
        mount_point == Self::ROOT_FOLDER || mount_point.starts_with(Self::VOLUMES_FOLDER)
    }

    fn is_local(info: &libc::statfs) -> bool {
        info.f_flags & libc::MNT_LOCAL as u32 != Self::NO_FLAGS
    }

    fn is_network(info: &libc::statfs) -> bool {
        Self::NETWORK_TYPES.contains(&Self::text(&info.f_fstypename).as_str())
    }

    fn entry(info: &libc::statfs) -> MountEntry {
        let device = Self::text(&info.f_mntfromname);
        let mount_point = Self::text(&info.f_mntonname);
        if Self::is_local(info) {
            return MountEntry::new(device, mount_point);
        }
        MountEntry::network_share(device, mount_point)
    }

    fn drive(info: &libc::statfs) -> DriveInfo {
        let entry = Self::entry(info);
        let block_size = u64::from(info.f_bsize);
        DriveInfo::new(
            entry.device().to_owned(),
            Self::name(&entry),
            DiskSpace::new(
                info.f_blocks.saturating_mul(block_size),
                info.f_bavail.saturating_mul(block_size),
            ),
            Self::counters(&entry),
        )
        .with_kind(Self::kind(&entry))
    }

    fn name(entry: &MountEntry) -> String {
        if entry.mount_point() != Self::ROOT_FOLDER {
            return entry.name().to_owned();
        }
        MacosVolumeName::read(entry.mount_point()).unwrap_or_else(|| Self::ROOT_FOLDER.to_owned())
    }

    fn kind(entry: &MountEntry) -> DriveKind {
        if entry.is_network() {
            return DriveKind::Network;
        }
        Self::local_kind(entry).unwrap_or(DriveKind::External)
    }

    fn local_kind(entry: &MountEntry) -> Option<DriveKind> {
        let name = CString::new(entry.device().strip_prefix(Self::DEVICE_PREFIX)?).ok()?;
        let service = MacosIoRegistry::bsd_service(&name)?;
        let internal = MacosIoRegistry::parent_dictionary_has_text(
            service,
            Self::PROTOCOL_KEY,
            Self::LOCATION_KEY,
            Self::INTERNAL_LOCATION,
        );
        MacosIoRegistry::release(service);
        Some(if internal {
            DriveKind::Internal
        } else {
            DriveKind::External
        })
    }

    fn text(characters: &[c_char]) -> String {
        unsafe { CStr::from_ptr(characters.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    fn counters(entry: &MountEntry) -> Option<DiskCounters> {
        if entry.is_network() {
            return None;
        }
        let name = CString::new(entry.device().strip_prefix(Self::DEVICE_PREFIX)?).ok()?;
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
