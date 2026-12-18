use std::ffi::CString;
use std::fs;
use std::mem::MaybeUninit;
use std::path::Path;

use crate::{
    BlockStatParser, BoundedCall, CifsStatsParser, DiskCounters, DiskSpace, DriveInfo, MountEntry,
    MountTableParser, NfsMountStatsParser, ProbeError,
};

pub(crate) struct LinuxDriveReader;

impl LinuxDriveReader {
    const MOUNTS_PATH: &'static str = "/proc/self/mounts";
    const BLOCK_PATH: &'static str = "/sys/class/block";
    const STAT_FILE: &'static str = "stat";
    const NFS_STATS_PATH: &'static str = "/proc/self/mountstats";
    const CIFS_STATS_PATH: &'static str = "/proc/fs/cifs/Stats";
    const SUCCESS: i32 = 0;

    pub(crate) fn read() -> Result<Vec<DriveInfo>, ProbeError> {
        let text = fs::read_to_string(Self::MOUNTS_PATH)
            .map_err(|error| ProbeError::file(Self::MOUNTS_PATH, error))?;
        Ok(MountTableParser::external_drives(&text)
            .iter()
            .filter_map(Self::drive)
            .collect())
    }

    fn drive(entry: &MountEntry) -> Option<DriveInfo> {
        if entry.is_network() {
            return Self::network_drive(entry);
        }
        Some(DriveInfo::new(
            entry.device().to_owned(),
            entry.name().to_owned(),
            Self::space(entry.mount_point())?,
            Self::counters(entry.device()),
        ))
    }

    fn network_drive(entry: &MountEntry) -> Option<DriveInfo> {
        let mount_point = entry.mount_point().to_owned();
        let space = BoundedCall::run(entry.mount_point(), move || Self::space(&mount_point))?;
        Some(DriveInfo::new(
            entry.device().to_owned(),
            entry.name().to_owned(),
            space,
            Self::network_counters(entry),
        ))
    }

    fn network_counters(entry: &MountEntry) -> Option<DiskCounters> {
        let nfs = fs::read_to_string(Self::NFS_STATS_PATH).unwrap_or_default();
        NfsMountStatsParser::counters(&nfs, entry.mount_point()).or_else(|| {
            let cifs = fs::read_to_string(Self::CIFS_STATS_PATH).ok()?;
            CifsStatsParser::counters(&cifs, entry.device())
        })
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
        let resolved = fs::canonicalize(device).ok()?;
        let name = resolved.file_name()?;
        let stat = Path::new(Self::BLOCK_PATH).join(name).join(Self::STAT_FILE);
        BlockStatParser::parse(&fs::read_to_string(stat).ok()?)
    }
}
