use crate::DiskCounters;

pub struct BlockStatParser;

impl BlockStatParser {
    const SECTORS_READ_FIELD_INDEX: usize = 2;
    const SECTORS_WRITTEN_FIELD_INDEX: usize = 6;
    const BYTES_PER_SECTOR: u64 = 512;

    #[must_use]
    pub fn parse(text: &str) -> Option<DiskCounters> {
        let fields: Vec<&str> = text.split_whitespace().collect();
        Some(DiskCounters::new(
            Self::sector_bytes(fields.get(Self::SECTORS_READ_FIELD_INDEX))?,
            Self::sector_bytes(fields.get(Self::SECTORS_WRITTEN_FIELD_INDEX))?,
        ))
    }

    fn sector_bytes(field: Option<&&str>) -> Option<u64> {
        field
            .and_then(|text| text.parse::<u64>().ok())
            .map(|sectors| sectors.saturating_mul(Self::BYTES_PER_SECTOR))
    }
}
