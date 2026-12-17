use swarx_core::{BatteryForecast, GraphPoint};
use swarx_probe::{BatteryInfo, BatteryState};

fn forecast(fraction: f64, state: BatteryState, minutes: Option<u32>) -> Option<BatteryForecast> {
    BatteryForecast::from_info(&BatteryInfo::new(fraction, state, minutes))
}

#[test]
fn falls_from_the_charge_to_empty_on_battery() {
    let forecast = forecast(0.75, BatteryState::Discharging, Some(90)).expect("a forecast");
    assert_eq!(forecast.minutes_left(), 90);
    assert!(!forecast.filling());
    assert_eq!(
        forecast.area_points(100.0, 40.0),
        [
            GraphPoint::new(0.0, 10.0),
            GraphPoint::new(100.0, 40.0),
            GraphPoint::new(100.0, 40.0),
            GraphPoint::new(0.0, 40.0),
        ]
    );
}

#[test]
fn rises_from_the_charge_to_full_while_charging() {
    let forecast = forecast(0.25, BatteryState::Charging, Some(45)).expect("a forecast");
    assert!(forecast.filling());
    assert_eq!(
        forecast.area_points(1.0, 1.0)[0],
        GraphPoint::new(0.0, 0.75)
    );
    assert_eq!(forecast.area_points(1.0, 1.0)[1], GraphPoint::new(1.0, 0.0));
}

#[test]
fn has_no_forecast_without_a_time() {
    assert_eq!(forecast(0.5, BatteryState::Discharging, None), None);
}

#[test]
fn has_no_forecast_when_full_or_not_charging() {
    assert_eq!(forecast(1.0, BatteryState::Full, Some(10)), None);
    assert_eq!(forecast(0.8, BatteryState::NotCharging, Some(10)), None);
}

#[test]
fn names_the_clock_time_it_runs_out() {
    let forecast = forecast(0.5, BatteryState::Discharging, Some(60)).expect("a forecast");
    assert_eq!(forecast.end_text("14:30"), "Empty at 14:30");
}

#[test]
fn names_the_clock_time_it_is_full() {
    let forecast = forecast(0.5, BatteryState::Charging, Some(60)).expect("a forecast");
    assert_eq!(forecast.end_text("09:05"), "Full at 09:05");
}
