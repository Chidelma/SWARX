#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseVersion {
    year: u32,
    week: u32,
    day: u32,
    sequence: u32,
}

impl ReleaseVersion {
    const TAG_PREFIX: char = 'v';
    const BUILD_MARK: char = '+';
    const SEQUENCE_MARK: char = '-';
    const PART_MARK: char = '.';
    const FIRST_RELEASE_OF_DAY: u32 = 0;

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let plain = text.trim().trim_start_matches(Self::TAG_PREFIX);
        let release = plain.split(Self::BUILD_MARK).next()?;
        let (date, sequence) = Self::split_sequence(release)?;
        let [year, week, day] = Self::parts(date)?;
        Some(Self {
            year,
            week,
            day,
            sequence,
        })
    }

    #[must_use]
    pub fn text(self) -> String {
        let date = format!("{:02}.{:02}.{:02}", self.year, self.week, self.day);
        Self::with_sequence(date, self.sequence)
    }

    fn split_sequence(text: &str) -> Option<(&str, u32)> {
        let Some((date, sequence)) = text.split_once(Self::SEQUENCE_MARK) else {
            return Some((text, Self::FIRST_RELEASE_OF_DAY));
        };
        Some((date, sequence.parse().ok()?))
    }

    fn parts(date: &str) -> Option<[u32; 3]> {
        let values: Vec<u32> = date
            .split(Self::PART_MARK)
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        values.try_into().ok()
    }

    fn with_sequence(date: String, sequence: u32) -> String {
        if sequence == Self::FIRST_RELEASE_OF_DAY {
            return date;
        }
        format!("{date}{}{sequence}", Self::SEQUENCE_MARK)
    }
}
