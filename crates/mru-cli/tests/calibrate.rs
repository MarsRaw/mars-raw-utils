use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

use std::fs;

fn test_calibrate_with_file_and_profile(
    in_file: &str,
    profile: &str,
    out_file: &str,
    out_metadata: &str,
) {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["calibrate", "-i", in_file, "-P", profile])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
    assert!(Path::new(out_file).exists());
    assert!(Path::new(out_metadata).exists());

    fs::remove_file(out_file).expect("Failed to delete");
    fs::remove_file(out_metadata).expect("Failed to delete");
}

fn test_calibrate_with_file(in_file: &str, out_file: &str, out_metadata: &str) {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["calibrate", "-i", in_file])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
    assert!(Path::new(out_file).exists());
    assert!(Path::new(out_metadata).exists());

    fs::remove_file(out_file).expect("Failed to delete");
    fs::remove_file(out_metadata).expect("Failed to delete");
}

#[test]
fn calibrate_msl_mastcam_1() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX.jpg",
        "msl_mcam_rad",
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX-rjcal-rad-metadata.json",
    );
}

#[test]
fn calibrate_msl_mastcam_2() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX.jpg",
        "msl_mcam_rad",
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX-rjcal-rad-metadata.json",
    );
}

#[test]
fn calibrate_msl_navcam() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    );
}

#[test]
fn calibrate_msl_mahli() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX.jpg",
        "msl_mahli_rad",
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX-rjcal-rad-metadata.json",
    );
}

#[test]
fn calibrate_msl_chemcam() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_.JPG",
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_-rjcal.tif",
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_-rjcal-metadata.json",
    );
}

#[test]
fn calibrate_msl_mardi() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX.jpg",
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX-rjcal.tif",
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX-rjcal-metadata.json",
    );
}

#[test]
fn calibrate_psyche_a() {
    test_calibrate_with_file(
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3.png",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal-metadata.json",
    );
}

#[test]
fn calibrate_psyche_b() {
    test_calibrate_with_file(
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR.png",
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR-rjcal.tif",
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR-rjcal-metadata.json",
    );
}
