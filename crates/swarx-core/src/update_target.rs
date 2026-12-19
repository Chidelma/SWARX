use crate::ReleaseVersion;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateTarget {
    MacosUniversal,
    WindowsX64,
    WindowsArm64,
    LinuxX64,
    LinuxArm64,
}

impl UpdateTarget {
    const NAME_PREFIX: &'static str = "Swarx-v";

    #[must_use]
    pub const fn current() -> Option<Self> {
        if cfg!(target_os = "macos") {
            return Some(Self::MacosUniversal);
        }
        if cfg!(target_os = "windows") {
            return Some(Self::pick(Self::WindowsX64, Self::WindowsArm64));
        }
        if cfg!(target_os = "linux") {
            return Some(Self::pick(Self::LinuxX64, Self::LinuxArm64));
        }
        None
    }

    #[must_use]
    pub fn package_name(self, version: ReleaseVersion) -> String {
        format!("{}{}-{}", Self::NAME_PREFIX, version.text(), self.suffix())
    }

    const fn pick(intel: Self, arm: Self) -> Self {
        if cfg!(target_arch = "aarch64") {
            return arm;
        }
        intel
    }

    const fn suffix(self) -> &'static str {
        match self {
            Self::MacosUniversal => "macos-universal.pkg",
            Self::WindowsX64 => "win-x64.zip",
            Self::WindowsArm64 => "win-arm64.zip",
            Self::LinuxX64 => "linux-x64.deb",
            Self::LinuxArm64 => "linux-arm64.deb",
        }
    }
}
