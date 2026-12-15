use std::collections::VecDeque;

use crate::{GraphPoint, PercentFormatter};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FractionHistory {
    values: VecDeque<f64>,
}

impl FractionHistory {
    pub const CAPACITY: usize = 60;

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, fraction: f64) {
        self.drop_oldest_when_full();
        self.values.push_back(PercentFormatter::clamp(fraction));
    }

    #[must_use]
    pub fn values(&self) -> Vec<f64> {
        self.values.iter().copied().collect()
    }

    #[must_use]
    pub fn area_points(&self, width: f64, height: f64) -> Vec<GraphPoint> {
        let line = self.line_points(width, height);
        Self::close_area(line, height)
    }

    fn drop_oldest_when_full(&mut self) {
        if self.values.len() >= Self::CAPACITY {
            self.values.pop_front();
        }
    }

    fn line_points(&self, width: f64, height: f64) -> Vec<GraphPoint> {
        let first_slot = Self::CAPACITY - self.values.len();
        let step = width / (Self::CAPACITY - 1) as f64;
        self.values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                GraphPoint::new((first_slot + index) as f64 * step, height * (1.0 - value))
            })
            .collect()
    }

    fn close_area(line: Vec<GraphPoint>, height: f64) -> Vec<GraphPoint> {
        let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
            return Vec::new();
        };
        let mut area = vec![GraphPoint::new(first.x(), height)];
        area.extend(line);
        area.push(GraphPoint::new(last.x(), height));
        area
    }
}
