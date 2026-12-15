use stats_core::{NetworkRates, NetworkSummary};

#[test]
fn shows_download_and_upload_with_arrows() {
    let summary = NetworkSummary::from_rates(NetworkRates::new(1536.0, 512.0, 4096.0));
    assert_eq!(summary.headline_text(), "\u{2193}1.5 KB/s \u{2191}512 B/s");
    assert_eq!(summary.download_text(), "1.5 KB/s");
    assert_eq!(summary.upload_text(), "512 B/s");
    assert!((summary.fraction() - 0.5).abs() < f64::EPSILON);
}

#[test]
fn shows_an_empty_bar_before_any_traffic() {
    let summary = NetworkSummary::from_rates(NetworkRates::default());
    assert!(summary.fraction().abs() < f64::EPSILON);
}
