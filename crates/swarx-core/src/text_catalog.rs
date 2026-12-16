use crate::{LocaleSources, TextKey, TextTable};

#[derive(Clone, Debug, PartialEq)]
pub struct TextCatalog {
    chosen: TextTable,
    english: TextTable,
}

impl TextCatalog {
    const ENGLISH: &'static str = "en";
    const LOCALE_SEPARATORS: [char; 4] = ['-', '_', '.', '@'];

    #[must_use]
    pub fn for_system() -> Self {
        Self::for_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    #[must_use]
    pub fn for_locale(locale: &str) -> Self {
        let chosen = TextTable::parse(LocaleSources::find(&Self::language_of(locale)));
        Self::from_tables(chosen, TextTable::parse(LocaleSources::find(Self::ENGLISH)))
    }

    #[must_use]
    pub const fn from_tables(chosen: TextTable, english: TextTable) -> Self {
        Self { chosen, english }
    }

    #[must_use]
    pub fn text(&self, key: TextKey) -> &str {
        self.lookup(key)
    }

    #[must_use]
    pub fn fill(&self, key: TextKey, values: &[(&str, &str)]) -> String {
        Self::replace_all(self.lookup(key), values)
    }

    fn lookup(&self, key: TextKey) -> &str {
        self.chosen
            .get(key.name())
            .or_else(|| self.english.get(key.name()))
            .unwrap_or(key.name())
    }

    fn replace_all(template: &str, values: &[(&str, &str)]) -> String {
        let mut text = template.to_owned();
        for (name, value) in values {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }

    fn language_of(locale: &str) -> String {
        let language = locale
            .split(Self::LOCALE_SEPARATORS)
            .next()
            .unwrap_or_default();
        language.to_ascii_lowercase()
    }
}
