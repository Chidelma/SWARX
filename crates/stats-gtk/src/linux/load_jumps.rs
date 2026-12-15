use stats_core::JumpDetector;

use crate::linux::MeterReadings;

#[derive(Clone, Copy, Debug, Default)]
pub struct LoadJumps {
    detectors: [JumpDetector; 3],
}

impl LoadJumps {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next(&mut self, readings: &MeterReadings) -> bool {
        let fractions = [
            readings.cpu.fraction(),
            readings.gpu.fraction(),
            readings.memory.fraction(),
        ];
        self.observe(fractions)
    }

    fn observe(&mut self, fractions: [f64; 3]) -> bool {
        let mut jumped = false;
        for (detector, fraction) in self.detectors.iter_mut().zip(fractions) {
            jumped |= detector.next(fraction);
        }
        jumped
    }
}
