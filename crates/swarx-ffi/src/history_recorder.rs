use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use swarx_core::FractionHistory;

use crate::GraphCoordinate;

#[derive(Debug, Default, uniffi::Object)]
pub struct HistoryRecorder {
    history: Mutex<FractionHistory>,
}

#[uniffi::export]
impl HistoryRecorder {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn push(&self, fraction: f64) {
        self.lock_history().push(fraction);
    }

    #[must_use]
    pub fn area_points(&self, width: f64, height: f64) -> Vec<GraphCoordinate> {
        self.lock_history()
            .area_points(width, height)
            .into_iter()
            .map(GraphCoordinate::from)
            .collect()
    }
}

impl HistoryRecorder {
    fn lock_history(&self) -> MutexGuard<'_, FractionHistory> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
