use swarx_core::ReleaseVersion;

#[test]
fn reads_a_release_tag() {
    let version = ReleaseVersion::parse("v26.51.04").expect("a version");
    assert_eq!(version.text(), "26.51.04");
}

#[test]
fn reads_a_version_without_leading_zeros() {
    assert_eq!(
        ReleaseVersion::parse("26.51.4"),
        ReleaseVersion::parse("v26.51.04")
    );
}

#[test]
fn ignores_the_build_part() {
    assert_eq!(
        ReleaseVersion::parse("26.51.04+d539257"),
        ReleaseVersion::parse("26.51.04")
    );
}

#[test]
fn keeps_the_second_release_of_a_day() {
    let version = ReleaseVersion::parse("v26.51.04-2").expect("a version");
    assert_eq!(version.text(), "26.51.04-2");
    assert!(version > ReleaseVersion::parse("26.51.04").expect("a version"));
}

#[test]
fn orders_by_year_then_week_then_day() {
    let older = ReleaseVersion::parse("26.51.04").expect("a version");
    let newer = ReleaseVersion::parse("26.52.01").expect("a version");
    let next_year = ReleaseVersion::parse("27.01.01").expect("a version");
    assert!(older < newer);
    assert!(newer < next_year);
}

#[test]
fn refuses_text_that_is_not_a_version() {
    assert_eq!(ReleaseVersion::parse("latest"), None);
    assert_eq!(ReleaseVersion::parse("26.51"), None);
}
