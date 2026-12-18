use crate::{DiskCounters, MountTableParser};

pub struct NfsMountStatsParser;

impl NfsMountStatsParser {
    const DEVICE_WORD: &'static str = "device";
    const MOUNTED_ON: &'static str = " mounted on ";
    const WITH_TYPE: &'static str = " with fstype ";
    const BYTES_LABEL: &'static str = "bytes:";
    const NORMAL_READ: usize = 0;
    const NORMAL_WRITE: usize = 1;
    const DIRECT_READ: usize = 2;
    const DIRECT_WRITE: usize = 3;

    #[must_use]
    pub fn counters(text: &str, mount_point: &str) -> Option<DiskCounters> {
        let mut lines = text.lines();
        lines.find(|line| Self::mount_point_of(line).as_deref() == Some(mount_point))?;
        let bytes_line = lines
            .take_while(|line| !line.starts_with(Self::DEVICE_WORD))
            .find_map(|line| line.trim().strip_prefix(Self::BYTES_LABEL))?;
        Self::parse_bytes(bytes_line)
    }

    fn mount_point_of(line: &str) -> Option<String> {
        let rest = line.strip_prefix(Self::DEVICE_WORD)?;
        let (_, after) = rest.split_once(Self::MOUNTED_ON)?;
        let (escaped, _) = after.split_once(Self::WITH_TYPE)?;
        Some(MountTableParser::unescape(escaped))
    }

    fn parse_bytes(line: &str) -> Option<DiskCounters> {
        let values: Vec<u64> = line
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        Some(DiskCounters::new(
            values.get(Self::NORMAL_READ)? + values.get(Self::DIRECT_READ)?,
            values.get(Self::NORMAL_WRITE)? + values.get(Self::DIRECT_WRITE)?,
        ))
    }
}
