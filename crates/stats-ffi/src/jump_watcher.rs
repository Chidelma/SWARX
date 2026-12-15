use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stats_core::JumpDetector;

#[derive(Debug, Default, uniffi::Object)]
pub struct JumpWatcher {
    detector: Mutex<JumpDetector>,
}

#[uniffi::export]
impl JumpWatcher {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn observe(&self, fraction: f64) -> bool {
        self.lock_detector().next(fraction)
    }
}

impl JumpWatcher {
    fn lock_detector(&self) -> MutexGuard<'_, JumpDetector> {
        self.detector.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
