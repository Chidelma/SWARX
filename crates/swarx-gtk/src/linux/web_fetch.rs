use std::path::Path;
use std::process::{Command, Output};

pub struct WebFetch;

impl WebFetch {
    const PROGRAM: &'static str = "curl";
    const OPTIONS: [&'static str; 8] = [
        "--fail",
        "--silent",
        "--show-error",
        "--location",
        "--max-time",
        "600",
        "--user-agent",
        "Swarx",
    ];
    const OUTPUT_FLAG: &'static str = "--output";

    pub fn text(url: &str) -> Result<String, String> {
        let output = Self::run(Command::new(Self::PROGRAM).args(Self::OPTIONS).arg(url))?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn file(url: &str, path: &Path) -> Result<(), String> {
        Self::run(
            Command::new(Self::PROGRAM)
                .args(Self::OPTIONS)
                .arg(Self::OUTPUT_FLAG)
                .arg(path)
                .arg(url),
        )?;
        Ok(())
    }

    fn run(command: &mut Command) -> Result<Output, String> {
        let output = command.output().map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        Ok(output)
    }
}
