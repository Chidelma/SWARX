use stats_ffi::{GraphCoordinate, HistoryRecorder};

#[test]
fn records_values_and_returns_the_area() {
    let recorder = HistoryRecorder::new();
    recorder.push(1.0);
    assert_eq!(
        recorder.area_points(59.0, 10.0),
        vec![
            GraphCoordinate { x: 59.0, y: 10.0 },
            GraphCoordinate { x: 59.0, y: 0.0 },
            GraphCoordinate { x: 59.0, y: 10.0 },
        ]
    );
}
