use std::sync::Arc;

use swarx_core::LoadLevel;

use crate::MeterLevel;

#[derive(Debug, Default, uniffi::Object)]
pub struct LoadScale;

#[uniffi::export]
impl LoadScale {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self)
    }

    #[must_use]
    pub fn level(&self, fraction: f64) -> MeterLevel {
        LoadLevel::for_fraction(fraction).into()
    }
}
