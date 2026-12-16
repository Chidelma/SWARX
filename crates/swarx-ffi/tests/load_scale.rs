use swarx_ffi::{LoadScale, MeterLevel};

#[test]
fn the_scale_names_each_level() {
    let scale = LoadScale::new();
    assert_eq!(scale.level(0.2), MeterLevel::Normal);
    assert_eq!(scale.level(0.8), MeterLevel::High);
    assert_eq!(scale.level(0.95), MeterLevel::Critical);
}
