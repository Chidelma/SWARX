use std::collections::HashSet;
use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

pub struct BoundedCall;

impl BoundedCall {
    pub const WAIT: Duration = Duration::from_millis(500);

    pub fn run<T, F>(key: &str, work: F) -> Option<T>
    where
        T: Send + 'static,
        F: FnOnce() -> Option<T> + Send + 'static,
    {
        let receiver = Self::start(key).then(|| Self::spawn(key, work))?;
        receiver.recv_timeout(Self::WAIT).ok().flatten()
    }

    fn spawn<T, F>(key: &str, work: F) -> mpsc::Receiver<Option<T>>
    where
        T: Send + 'static,
        F: FnOnce() -> Option<T> + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        let owned_key = key.to_owned();
        thread::spawn(move || {
            let _ = sender.send(work());
            Self::finish(&owned_key);
        });
        receiver
    }

    fn start(key: &str) -> bool {
        Self::busy_keys().insert(key.to_owned())
    }

    fn finish(key: &str) {
        Self::busy_keys().remove(key);
    }

    fn busy_keys() -> MutexGuard<'static, HashSet<String>> {
        static BUSY: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
        BUSY.get_or_init(Mutex::default)
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
