#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphPoint {
    x: f64,
    y: f64,
}

impl GraphPoint {
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn x(&self) -> f64 {
        self.x
    }

    #[must_use]
    pub const fn y(&self) -> f64 {
        self.y
    }
}
