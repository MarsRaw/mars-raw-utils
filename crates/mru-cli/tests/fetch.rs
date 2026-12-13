use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_msl_navcam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "msl-fetch",
            "-c",
            "NAV_LEFT",
            "NAV_RIGHT",
            "-s",
            "5100",
            "-N",
            "2",
            "-o",
        ])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_msl_mastcam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-fetch", "-c", "MASTCAM", "-s", "5100", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_msl_mahli_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-fetch", "-c", "MAHLI", "-s", "5101", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_msl_chemcam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-fetch", "-c", "CHEMCAM", "-s", "5100", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_psyche_a_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "psyche-fetch",
            "-c",
            "A",
            "-d",
            "2026-05-16",
            "-N",
            "2",
            "-o",
        ])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_psyche_b_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "psyche-fetch",
            "-c",
            "B",
            "-d",
            "2026-05-30",
            "-N",
            "2",
            "-o",
        ])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}
