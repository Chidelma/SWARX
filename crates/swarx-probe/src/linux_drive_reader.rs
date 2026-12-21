use std::ffi::CString;
use std::fs;
use std::mem::MaybeUninit;
use std::path::Path;

use crate::{
    BlockStatParser, BoundedCall, DiskCounters, DiskSpace, DriveInfo, DriveKind, MountEntry,
    MountTableParser, ProbeError,
};

pub(crate) struct LinuxDriveReader;

impl LinuxDriveReader {
    const MOUNTS_PATH: &'static str = "/proc/self/mounts";
    const BLOCK_PATH: &'static str = "/sys/class/block";
    const STAT_FILE: &'static str = "stat";
    const SUCCESS: i32 = 0;
    const ROOT_FOLDER: &'static str = "/";
    const LABELS_PATH: &'static str = "/dev/disk/by-label";
    const EXTERNAL_BUSES: [&'static str; 2] = ["/usb", "/mmc"];

    pub(crate) fn read() -> Result<Vec<DriveInfo>, ProbeError> {
        let text = fs::read_to_string(Self::MOUNTS_PATH)
            .map_err(|error| ProbeError::file(Self::MOUNTS_PATH, error))?;
        Ok(MountTableParser::listed_drives(&text)
            .iter()
            .filter_map(Self::drive)
            .collect())
    }

    fn drive(entry: &MountEntry) -> Option<DriveInfo> {
        if entry.is_network() {
            return Self::network_drive(entry);
        }
        Some(
            DriveInfo::new(
                entry.device().to_owned(),
                Self::name(entry),
                Self::space(entry.mount_point())?,
                Self::counters(entry.device()),
            )
            .with_kind(Self::local_kind(entry)),
        )
    }

    fn name(entry: &MountEntry) -> String {
        if entry.mount_point() != Self::ROOT_FOLDER {
            return entry.name().to_owned();
        }
        Self::label(entry.device()).unwrap_or_else(|| Self::ROOT_FOLDER.to_owned())
    }

    fn label(device: &str) -> Option<String> {
        let target = fs::canonicalize(device).ok()?;
        fs::read_dir(Self::LABELS_PATH)
            .ok()?
            .filter_map(Result::ok)
            .find(|link| fs::canonicalize(link.path()).is_ok_and(|path| path == target))
            .map(|link| MountTableParser::unescape(&link.file_name().to_string_lossy()))
    }

    fn local_kind(entry: &MountEntry) -> DriveKind {
        if entry.mount_point() == Self::ROOT_FOLDER || !Self::is_on_external_bus(entry.device()) {
            return DriveKind::Internal;
        }
        DriveKind::External
    }

    fn is_on_external_bus(device: &str) -> bool {
        Self::block_path(device)
            .and_then(|path| fs::canonicalize(path).ok())
            .is_some_and(|path| {
                let text = path.to_string_lossy();
                Self::EXTERNAL_BUSES.iter().any(|bus| text.contains(bus))
            })
    }

    fn block_path(device: &str) -> Option<std::path::PathBuf> {
        let resolved = fs::canonicalize(device).ok()?;
        Some(Path::new(Self::BLOCK_PATH).join(resolved.file_name()?))
    }

    fn network_drive(entry: &MountEntry) -> Option<DriveInfo> {
        let mount_point = entry.mount_point().to_owned();
        let space = BoundedCall::run(entry.mount_point(), move || Self::space(&mount_point))?;
        Some(
            DriveInfo::new(
                entry.device().to_owned(),
                entry.name().to_owned(),
                space,
                None,
            )
            .with_kind(DriveKind::Network),
        )
    }

    fn space(mount_point: &str) -> Option<DiskSpace> {
        let path = CString::new(mount_point).ok()?;
        let mut info = MaybeUninit::<libc::statvfs>::zeroed();
        let status = unsafe { libc::statvfs(path.as_ptr(), info.as_mut_ptr()) };
        (status == Self::SUCCESS).then(|| Self::space_of(&unsafe { info.assume_init() }))
    }

    fn space_of(info: &libc::statvfs) -> DiskSpace {
        DiskSpace::new(
            info.f_blocks.saturating_mul(info.f_frsize),
            info.f_bavail.saturating_mul(info.f_frsize),
        )
    }

    fn counters(device: &str) -> Option<DiskCounters> {
        let stat = Self::block_path(device)?.join(Self::STAT_FILE);
        BlockStatParser::parse(&fs::read_to_string(stat).ok()?)
    }
}
