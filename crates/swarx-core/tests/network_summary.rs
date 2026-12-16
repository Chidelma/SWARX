use swarx_core::{NetworkRates, NetworkSummary};

#[test]
fn shows_download_and_upload_with_arrows() {
    let summary =
        NetworkSummary::from_rates(NetworkRates::new(1_572_864.0, 524_288.0, 4_194_304.0));
    assert_eq!(summary.headline_text(), "\u{2193}1.50 \u{2191}0.50 MB/s");
    assert_eq!(summary.download_text(), "1.50 MB/s");
    assert_eq!(summary.upload_text(), "0.50 MB/s");
    assert!((summary.fraction() - 0.5).abs() < f64::EPSILON);
}

#[test]
fn shows_an_empty_bar_before_any_traffic() {
    let summary = NetworkSummary::from_rates(NetworkRates::default());
    assert!(summary.fraction().abs() < f64::EPSILON);
}

#[test]
fn shows_download_and_upload_together_and_the_interface_name() {
    let summary = swarx_core::NetworkSummary::from_rates(swarx_core::NetworkRates::new(
        1_572_864.0,
        524_288.0,
        2_097_152.0,
    ))
    .with_interface(Some("en0"));
    assert_eq!(summary.activity_text(), "1.50 MB/s / 0.50 MB/s");
    assert_eq!(summary.interface_text(), "en0");
}

#[test]
fn shows_dashes_when_no_interface_is_known() {
    let summary =
        swarx_core::NetworkSummary::from_rates(swarx_core::NetworkRates::new(0.0, 0.0, 1.0))
            .with_interface(None);
    assert_eq!(summary.interface_text(), "--");
}

#[test]
fn splits_the_graph_into_download_and_upload() {
    let summary = NetworkSummary::from_rates(NetworkRates::new(3072.0, 1024.0, 4096.0));
    assert!((summary.download_fraction() - 0.75).abs() < f64::EPSILON);
    assert!((summary.upload_fraction() - 0.25).abs() < f64::EPSILON);
}
