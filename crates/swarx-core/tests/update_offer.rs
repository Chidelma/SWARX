use swarx_core::{LatestRelease, UpdateError, UpdateOffer, UpdateTarget};

const DOWNLOAD: &str = "https://github.com/Chidelma/SWARX/releases/download/v26.12.04.01/";

fn answer(package_url: &str) -> String {
    format!(
        r#"{{
            "tag_name": "v26.12.04.01",
            "html_url": "https://github.com/Chidelma/SWARX/releases/tag/v26.12.04.01",
            "assets": [
                {{"name": "Swarx-v26.12.04.01-macos-universal.pkg", "browser_download_url": "{package_url}"}},
                {{"name": "SHA256SUMS.txt", "browser_download_url": "{DOWNLOAD}SHA256SUMS.txt"}}
            ]
        }}"#
    )
}

fn release() -> LatestRelease {
    LatestRelease::from_json(&answer(&format!(
        "{DOWNLOAD}Swarx-v26.12.04.01-macos-universal.pkg"
    )))
    .expect("a release")
}

#[test]
fn offers_a_newer_release() {
    let offer = UpdateOffer::from_release(&release(), "26.12.3.7", UpdateTarget::MacosUniversal)
        .expect("an offer");
    assert!(offer.is_newer());
    assert_eq!(offer.latest_text(), "26.12.04.01");
    assert_eq!(
        offer.package_name(),
        "Swarx-v26.12.04.01-macos-universal.pkg"
    );
    assert_eq!(offer.checksums_url(), format!("{DOWNLOAD}SHA256SUMS.txt"));
}

#[test]
fn says_the_same_release_is_not_newer() {
    let offer = UpdateOffer::from_release(&release(), "26.12.04.01", UpdateTarget::MacosUniversal)
        .expect("an offer");
    assert!(!offer.is_newer());
}

#[test]
fn offers_the_release_to_a_version_in_the_old_form() {
    let offer = UpdateOffer::from_release(&release(), "26.51.6", UpdateTarget::MacosUniversal)
        .expect("an offer");
    assert!(offer.is_newer());
}

#[test]
fn says_a_missing_package_for_this_system() {
    let error = UpdateOffer::from_release(&release(), "26.12.3.7", UpdateTarget::LinuxX64)
        .expect_err("no Linux package");
    assert_eq!(
        error,
        UpdateError::MissingPackage("Swarx-v26.12.04.01-linux-x64.deb".to_owned())
    );
}

#[test]
fn refuses_a_package_outside_the_swarx_releases() {
    let release =
        LatestRelease::from_json(&answer("https://example.com/Swarx.pkg")).expect("a release");
    let error = UpdateOffer::from_release(&release, "26.12.3.7", UpdateTarget::MacosUniversal)
        .expect_err("an untrusted address");
    assert!(matches!(error, UpdateError::UntrustedAddress(_)));
}

#[test]
fn refuses_an_answer_without_a_tag() {
    assert!(matches!(
        LatestRelease::from_json("{\"message\": \"Not Found\"}"),
        Err(UpdateError::UnreadableAnswer(_))
    ));
}

#[test]
fn names_the_package_for_each_system() {
    let release = release();
    assert_eq!(
        UpdateTarget::WindowsArm64.package_name(release.version()),
        "Swarx-v26.12.04.01-win-arm64.zip"
    );
    assert_eq!(
        UpdateTarget::LinuxX64.package_name(release.version()),
        "Swarx-v26.12.04.01-linux-x64.deb"
    );
}

#[test]
fn knows_this_computer() {
    assert!(UpdateTarget::current().is_some());
}
