#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuTimes {
    user: u64,
    system: u64,
    idle: u64,
}

impl CpuTimes {
    #[must_use]
    pub const fn new(user: u64, system: u64, idle: u64) -> Self {
        Self { user, system, idle }
    }

    #[must_use]
    pub const fn user(&self) -> u64 {
        self.user
    }

    #[must_use]
    pub const fn system(&self) -> u64 {
        self.system
    }

    #[must_use]
    pub const fn idle(&self) -> u64 {
        self.idle
    }
}
