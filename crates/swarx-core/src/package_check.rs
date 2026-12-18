use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

pub struct PackageCheck;

impl PackageCheck {
    const BUFFER_SIZE: usize = 64 * 1024;
    const STAR_MARK: char = '*';

    pub fn matches(path: &Path, checksums: &str, package_name: &str) -> io::Result<bool> {
        let actual = Self::sha256_of(path)?;
        Ok(Self::expected(checksums, package_name).is_some_and(|expected| expected == actual))
    }

    pub fn sha256_of(path: &Path) -> io::Result<String> {
        let mut file = File::open(path)?;
        let hasher = Self::hash_all(&mut file)?;
        Ok(Self::hex(&hasher.finalize()))
    }

    fn hash_all(file: &mut File) -> io::Result<Sha256> {
        let mut hasher = Sha256::new();
        let mut buffer = vec![0_u8; Self::BUFFER_SIZE];
        let mut count = file.read(&mut buffer)?;
        while count > 0 {
            hasher.update(&buffer[..count]);
            count = file.read(&mut buffer)?;
        }
        Ok(hasher)
    }

    #[must_use]
    pub fn expected(checksums: &str, package_name: &str) -> Option<String> {
        checksums
            .lines()
            .filter_map(|line| line.split_once(char::is_whitespace))
            .find(|(_, name)| name.trim().trim_start_matches(Self::STAR_MARK) == package_name)
            .map(|(hash, _)| hash.to_lowercase())
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
