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

#[test]
fn test_m20_mastcam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "MASTCAM", "-s", "2024", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_navcam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "m20-fetch",
            "-c",
            "NAVCAM_LEFT",
            "NAVCAM_RIGHT",
            "-s",
            "2022",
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
fn test_m20_supercam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "SUPERCAM", "-s", "2066", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_watson_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "WATSON", "-s", "2066", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_pixl_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "PIXL", "-s", "2066", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_sherloc_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "SHERLOC", "-s", "2066", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_skycam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "SKYCAM", "-s", "2032", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 2);
}

#[test]
fn test_m20_heli_rte_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "HELI_RTE", "-s", "1069", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_heli_nav_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "HELI_NAV", "-s", "1069", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_m20_cachecam_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-fetch", "-c", "CACHECAM", "-s", "2018", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_nsyt_icc_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["nsyt-fetch", "-c", "ICC", "-s", "1", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 2);
}

#[test]
fn test_nsyt_idc_fetch() {
    let tmp = assert_fs::TempDir::new().unwrap();
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["nsyt-fetch", "-c", "IDC", "-s", "1", "-N", "2", "-o"])
        .arg(tmp.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // -N was set to 2 images. 2 images + 2 metadata json files = 4 expected files
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}

#[test]
fn test_msl_latest() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-latest"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains("Total: "));
}

#[test]
fn test_m20_latest() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-latest"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains("Total: "));
}

#[test]
fn test_nsyt_latest() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["nsyt-latest"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains("Total: "));
}

#[test]
fn test_msl_runon() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-run-on", "-s", "5094"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains("FHAZ00337"));
}

#[test]
fn test_m20_runon() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-run-on", "-s", "2022"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains("ZCAM03022"));
}
