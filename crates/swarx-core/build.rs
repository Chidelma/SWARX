use std::env;
use std::fs;
use std::path::{Path, PathBuf};

struct LocaleIndex;

impl LocaleIndex {
    const FOLDER: &'static str = "locales";
    const EXTENSION: &'static str = "txt";
    const OUTPUT: &'static str = "locale_sources.rs";

    fn write() {
        let folder = Path::new(&Self::variable("CARGO_MANIFEST_DIR")).join(Self::FOLDER);
        println!("cargo:rerun-if-changed={}", folder.display());
        let entries = Self::entries(&folder);
        let output = Path::new(&Self::variable("OUT_DIR")).join(Self::OUTPUT);
        fs::write(output, format!("&[{}]", entries.join(" ")))
            .expect("the build script could not write the locale list");
    }

    fn variable(name: &str) -> String {
        env::var(name).expect("cargo sets the build script variables")
    }

    fn entries(folder: &Path) -> Vec<String> {
        let mut entries: Vec<String> = Self::text_files(folder)
            .iter()
            .map(|path| Self::entry(path))
            .collect();
        entries.sort();
        entries
    }

    fn text_files(folder: &Path) -> Vec<PathBuf> {
        fs::read_dir(folder)
            .expect("the locales folder must exist")
            .map(|entry| entry.expect("the locales folder must be readable").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == Self::EXTENSION))
            .collect()
    }

    fn entry(path: &Path) -> String {
        let language = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("a locale file name must be text");
        println!("cargo:rerun-if-changed={}", path.display());
        format!(
            "({language:?}, include_str!({:?})),",
            path.display().to_string()
        )
    }
}

fn main() {
    LocaleIndex::write();
}
