use swarx_core::PackageCheck;

const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn file_with(text: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "swarx-package-{}-{}",
        std::process::id(),
        text.len()
    ));
    std::fs::write(&path, text).expect("the test file should be written");
    path
}

#[test]
fn hashes_a_file() {
    let path = file_with("abc");
    assert_eq!(PackageCheck::sha256_of(&path).expect("a hash"), ABC_SHA256);
    std::fs::remove_file(path).expect("the test file should be removed");
}

#[test]
fn accepts_a_package_that_matches_the_list() {
    let path = file_with("abc");
    let list = format!("{ABC_SHA256}  Swarx.pkg\n0000  Other.zip\n");
    assert!(PackageCheck::matches(&path, &list, "Swarx.pkg").expect("a check"));
    std::fs::remove_file(path).expect("the test file should be removed");
}

#[test]
fn refuses_a_package_that_differs() {
    let path = file_with("abcd");
    let list = format!("{ABC_SHA256}  Swarx.pkg\n");
    assert!(!PackageCheck::matches(&path, &list, "Swarx.pkg").expect("a check"));
    std::fs::remove_file(path).expect("the test file should be removed");
}

#[test]
fn refuses_a_package_missing_from_the_list() {
    assert_eq!(
        PackageCheck::expected("1234  Other.zip\n", "Swarx.pkg"),
        None
    );
}

#[test]
fn reads_the_binary_mark_of_sha256sum() {
    assert_eq!(
        PackageCheck::expected("ABCD *Swarx.pkg\n", "Swarx.pkg").as_deref(),
        Some("abcd")
    );
}
