use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseVersion {
    year: u32,
    month: u32,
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
    const WEEK_AND_DAY_FACTOR: u32 = 100;
    const MONTHS: RangeInclusive<u32> = 1..=12;
    const WEEKS: RangeInclusive<u32> = 1..=6;
    const DAYS: RangeInclusive<u32> = 1..=7;

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let plain = text.trim().trim_start_matches(Self::TAG_PREFIX);
        let release = plain.split(Self::BUILD_MARK).next()?;
        let (date, sequence) = Self::split_sequence(release)?;
        let [year, month, week, day] = Self::date_parts(&Self::numbers(date)?)?;
        Self::checked(Self {
            year,
            month,
            week,
            day,
            sequence,
        })
    }

    #[must_use]
    pub fn text(self) -> String {
        let date = format!(
            "{:02}.{:02}.{:02}.{:02}",
            self.year, self.month, self.week, self.day
        );
        Self::with_sequence(date, self.sequence)
    }

    fn split_sequence(text: &str) -> Option<(&str, u32)> {
        let Some((date, sequence)) = text.split_once(Self::SEQUENCE_MARK) else {
            return Some((text, Self::FIRST_RELEASE_OF_DAY));
        };
        Some((date, sequence.parse().ok()?))
    }

    fn numbers(date: &str) -> Option<Vec<u32>> {
        date.split(Self::PART_MARK)
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()
    }

    fn date_parts(numbers: &[u32]) -> Option<[u32; 4]> {
        match *numbers {
            [year, month, week, day] => Some([year, month, week, day]),
            [year, month, week_and_day] => Some([
                year,
                month,
                week_and_day / Self::WEEK_AND_DAY_FACTOR,
                week_and_day % Self::WEEK_AND_DAY_FACTOR,
            ]),
            _ => None,
        }
    }

    fn checked(version: Self) -> Option<Self> {
        let valid = Self::MONTHS.contains(&version.month)
            && Self::WEEKS.contains(&version.week)
            && Self::DAYS.contains(&version.day);
        valid.then_some(version)
    }

    fn with_sequence(date: String, sequence: u32) -> String {
        if sequence == Self::FIRST_RELEASE_OF_DAY {
            return date;
        }
        format!("{date}{}{sequence}", Self::SEQUENCE_MARK)
    }
}
