use swarx_core::GraphPoint;

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct GraphCoordinate {
    pub x: f64,
    pub y: f64,
}

impl From<GraphPoint> for GraphCoordinate {
    fn from(point: GraphPoint) -> Self {
        Self {
            x: point.x(),
            y: point.y(),
        }
    }
}
