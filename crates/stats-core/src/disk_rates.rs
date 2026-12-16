#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiskRates {
    read_bytes_per_second: f64,
    write_bytes_per_second: f64,
    peak_bytes_per_second: f64,
}

impl DiskRates {
    #[must_use]
    pub const fn new(read_bytes_per_second: f64, write_bytes_per_second: f64) -> Self {
        Self {
            read_bytes_per_second,
            write_bytes_per_second,
            peak_bytes_per_second: 0.0,
        }
    }

    #[must_use]
    pub const fn with_peak(self, peak_bytes_per_second: f64) -> Self {
        Self {
            peak_bytes_per_second,
            ..self
        }
    }

    #[must_use]
    pub const fn peak_bytes_per_second(&self) -> f64 {
        self.peak_bytes_per_second
    }

    #[must_use]
    pub const fn read_bytes_per_second(&self) -> f64 {
        self.read_bytes_per_second
    }

    #[must_use]
    pub const fn write_bytes_per_second(&self) -> f64 {
        self.write_bytes_per_second
    }
}
