use crate::DiskCounters;

pub struct CifsStatsParser;

impl CifsStatsParser {
    const SHARE_MARK: &'static str = ") ";
    const READ_LABEL: &'static str = "Bytes read:";
    const WRITE_LABEL: &'static str = "Bytes written:";
    const PATH_SEPARATOR: char = '/';
    const SHARE_SEPARATOR: char = '\\';

    #[must_use]
    pub fn counters(text: &str, device: &str) -> Option<DiskCounters> {
        let share = device.replace(Self::PATH_SEPARATOR, &Self::SHARE_SEPARATOR.to_string());
        let mut lines = text.lines();
        lines.find(|line| {
            Self::share_of(line).is_some_and(|name| name.eq_ignore_ascii_case(&share))
        })?;
        let bytes_line = lines
            .take_while(|line| Self::share_of(line).is_none())
            .find(|line| line.contains(Self::READ_LABEL))?;
        Some(DiskCounters::new(
            Self::number_after(bytes_line, Self::READ_LABEL)?,
            Self::number_after(bytes_line, Self::WRITE_LABEL)?,
        ))
    }

    fn share_of(line: &str) -> Option<&str> {
        let (number, share) = line.split_once(Self::SHARE_MARK)?;
        number.trim().parse::<u32>().ok()?;
        Some(share.trim())
    }

    fn number_after(line: &str, label: &str) -> Option<u64> {
        let (_, rest) = line.split_once(label)?;
        rest.split_whitespace().next()?.parse().ok()
    }
}
