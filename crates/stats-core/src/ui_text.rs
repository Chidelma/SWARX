use std::sync::OnceLock;

use crate::{TextCatalog, TextKey};

pub struct UiText;

impl UiText {
    #[must_use]
    pub fn get(key: TextKey) -> &'static str {
        Self::catalog().text(key)
    }

    #[must_use]
    pub fn fill(key: TextKey, values: &[(&str, &str)]) -> String {
        Self::catalog().fill(key, values)
    }

    fn catalog() -> &'static TextCatalog {
        static CATALOG: OnceLock<TextCatalog> = OnceLock::new();
        CATALOG.get_or_init(TextCatalog::for_system)
    }
}
