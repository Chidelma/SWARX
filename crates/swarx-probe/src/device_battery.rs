#[derive(Clone, Debug, PartialEq)]
pub struct DeviceBattery {
    name: String,
    fraction: f64,
}

impl DeviceBattery {
    #[must_use]
    pub const fn new(name: String, fraction: f64) -> Self {
        Self { name, fraction }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}
