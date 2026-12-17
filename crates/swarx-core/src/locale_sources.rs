pub struct LocaleSources;

impl LocaleSources {
    const NO_SOURCE: &'static str = "";

    #[must_use]
    pub fn find(language: &str) -> &'static str {
        Self::source_for(language)
    }

    #[must_use]
    pub fn languages() -> Vec<&'static str> {
        Self::all().iter().map(|(language, _)| *language).collect()
    }

    fn source_for(language: &str) -> &'static str {
        for (code, source) in Self::all() {
            if *code == language {
                return source;
            }
        }
        Self::NO_SOURCE
    }

    fn all() -> &'static [(&'static str, &'static str)] {
        include!(concat!(env!("OUT_DIR"), "/locale_sources.rs"))
    }
}
