use swarx_core::ReleaseVersion;

#[test]
fn reads_a_release_tag() {
    let version = ReleaseVersion::parse("v26.12.04.01").expect("a version");
    assert_eq!(version.text(), "26.12.04.01");
}

#[test]
fn reads_a_version_without_leading_zeros() {
    assert_eq!(
        ReleaseVersion::parse("26.12.4.1"),
        ReleaseVersion::parse("v26.12.04.01")
    );
}

#[test]
fn reads_the_three_number_package_version() {
    assert_eq!(
        ReleaseVersion::parse("26.12.401"),
        ReleaseVersion::parse("26.12.04.01")
    );
}

#[test]
fn ignores_the_build_part() {
    assert_eq!(
        ReleaseVersion::parse("26.12.04.01+d539257"),
        ReleaseVersion::parse("26.12.04.01")
    );
}

#[test]
fn keeps_the_second_release_of_a_day() {
    let version = ReleaseVersion::parse("v26.12.04.01-2").expect("a version");
    assert_eq!(version.text(), "26.12.04.01-2");
    assert!(version > ReleaseVersion::parse("26.12.04.01").expect("a version"));
}

#[test]
fn orders_by_year_then_month_then_week_then_day() {
    let older = ReleaseVersion::parse("26.12.03.07").expect("a version");
    let newer = ReleaseVersion::parse("26.12.04.01").expect("a version");
    let next_month = ReleaseVersion::parse("27.01.01.04").expect("a version");
    assert!(older < newer);
    assert!(newer < next_month);
}

#[test]
fn refuses_text_that_is_not_a_version() {
    assert_eq!(ReleaseVersion::parse("latest"), None);
    assert_eq!(ReleaseVersion::parse("26.12"), None);
}

#[test]
fn refuses_a_version_in_the_old_week_of_the_year_form() {
    assert_eq!(ReleaseVersion::parse("26.51.06"), None);
}

#[test]
fn refuses_a_day_that_is_not_a_weekday() {
    assert_eq!(ReleaseVersion::parse("26.12.04.08"), None);
}

#[test]
fn reads_a_sixth_week() {
    assert!(ReleaseVersion::parse("26.11.06.01").is_some());
}

#[test]
fn refuses_a_week_past_the_sixth() {
    assert_eq!(ReleaseVersion::parse("26.12.07.01"), None);
}
