use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextTable {
    entries: HashMap<String, String>,
}

impl TextTable {
    const SEPARATOR: char = '=';

    #[must_use]
    pub fn parse(source: &str) -> Self {
        Self {
            entries: source.lines().filter_map(Self::entry).collect(),
        }
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }

    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }

    fn entry(line: &str) -> Option<(String, String)> {
        let (name, text) = line.split_once(Self::SEPARATOR)?;
        Some((name.trim().to_owned(), text.trim().to_owned()))
    }
}
