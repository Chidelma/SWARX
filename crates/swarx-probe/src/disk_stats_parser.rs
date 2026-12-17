use crate::{DiskCounters, ProbeError};

pub struct DiskStatsParser;

impl DiskStatsParser {
    const NAME: &'static str = "/proc/diskstats";
    const NAME_FIELD_INDEX: usize = 2;
    const SECTORS_READ_FIELD_INDEX: usize = 5;
    const SECTORS_WRITTEN_FIELD_INDEX: usize = 9;
    const BYTES_PER_SECTOR: u64 = 512;

    pub fn parse(text: &str, disk_names: &[String]) -> Result<DiskCounters, ProbeError> {
        text.lines()
            .map(|line| Self::parse_line(line, disk_names))
            .try_fold(DiskCounters::default(), |total, counters| {
                Ok(total.plus(counters?))
            })
    }

    fn parse_line(line: &str, disk_names: &[String]) -> Result<DiskCounters, ProbeError> {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let name = fields
            .get(Self::NAME_FIELD_INDEX)
            .copied()
            .unwrap_or_default();
        Self::count_listed_disk(name, &fields, disk_names)
    }

    fn count_listed_disk(
        name: &str,
        fields: &[&str],
        disk_names: &[String],
    ) -> Result<DiskCounters, ProbeError> {
        if !disk_names.iter().any(|disk_name| disk_name == name) {
            return Ok(DiskCounters::default());
        }
        let read = Self::sector_bytes(name, fields.get(Self::SECTORS_READ_FIELD_INDEX))?;
        let written = Self::sector_bytes(name, fields.get(Self::SECTORS_WRITTEN_FIELD_INDEX))?;
        Ok(DiskCounters::new(read, written))
    }

    fn sector_bytes(name: &str, field: Option<&&str>) -> Result<u64, ProbeError> {
        field
            .and_then(|text| text.parse::<u64>().ok())
            .map(|sectors| sectors.saturating_mul(Self::BYTES_PER_SECTOR))
            .ok_or_else(|| {
                ProbeError::invalid_value(
                    Self::NAME,
                    &format!("the counters of {name} are not valid"),
                )
            })
    }
}
