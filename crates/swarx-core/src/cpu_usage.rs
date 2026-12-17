#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CpuUsage {
    user_fraction: f64,
    system_fraction: f64,
}

impl CpuUsage {
    #[must_use]
    pub const fn new(user_fraction: f64, system_fraction: f64) -> Self {
        Self {
            user_fraction,
            system_fraction,
        }
    }

    #[must_use]
    pub const fn user_fraction(&self) -> f64 {
        self.user_fraction
    }

    #[must_use]
    pub const fn system_fraction(&self) -> f64 {
        self.system_fraction
    }

    #[must_use]
    pub fn total_fraction(&self) -> f64 {
        self.user_fraction + self.system_fraction
    }
}
