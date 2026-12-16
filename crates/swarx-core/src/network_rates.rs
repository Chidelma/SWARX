#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NetworkRates {
    download_bytes_per_second: f64,
    upload_bytes_per_second: f64,
    peak_bytes_per_second: f64,
}

impl NetworkRates {
    #[must_use]
    pub const fn new(
        download_bytes_per_second: f64,
        upload_bytes_per_second: f64,
        peak_bytes_per_second: f64,
    ) -> Self {
        Self {
            download_bytes_per_second,
            upload_bytes_per_second,
            peak_bytes_per_second,
        }
    }

    #[must_use]
    pub const fn download_bytes_per_second(&self) -> f64 {
        self.download_bytes_per_second
    }

    #[must_use]
    pub const fn upload_bytes_per_second(&self) -> f64 {
        self.upload_bytes_per_second
    }

    #[must_use]
    pub const fn peak_bytes_per_second(&self) -> f64 {
        self.peak_bytes_per_second
    }

    #[must_use]
    pub fn total_bytes_per_second(&self) -> f64 {
        self.download_bytes_per_second + self.upload_bytes_per_second
    }
}
