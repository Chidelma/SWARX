#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MountEntry {
    device: String,
    mount_point: String,
    network: bool,
}

impl MountEntry {
    const PATH_SEPARATOR: char = '/';

    #[must_use]
    pub const fn new(device: String, mount_point: String) -> Self {
        Self {
            device,
            mount_point,
            network: false,
        }
    }

    #[must_use]
    pub const fn network_share(device: String, mount_point: String) -> Self {
        Self {
            device,
            mount_point,
            network: true,
        }
    }

    #[must_use]
    pub fn device(&self) -> &str {
        &self.device
    }

    #[must_use]
    pub fn mount_point(&self) -> &str {
        &self.mount_point
    }

    #[must_use]
    pub const fn is_network(&self) -> bool {
        self.network
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.mount_point
            .trim_end_matches(Self::PATH_SEPARATOR)
            .rsplit(Self::PATH_SEPARATOR)
            .next()
            .unwrap_or_default()
    }
}
