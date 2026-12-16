#[derive(Clone, Copy, Debug, Default)]
pub struct JumpDetector {
    previous: Option<f64>,
}

impl JumpDetector {
    pub const THRESHOLD: f64 = 0.25;

    #[must_use]
    pub const fn new() -> Self {
        Self { previous: None }
    }

    pub fn next(&mut self, fraction: f64) -> bool {
        let jumped = Self::is_jump(self.previous, fraction);
        self.previous = Some(fraction);
        jumped
    }

    fn is_jump(previous: Option<f64>, current: f64) -> bool {
        previous.is_some_and(|before| current - before >= Self::THRESHOLD)
    }
}
