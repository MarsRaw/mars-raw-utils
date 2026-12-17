use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

mod common;
use common::test_calibrate_with_file;

#[test]
fn test_surface_info() {
    // Info on raw file, standard output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // Info on raw file, table output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
            "-t",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    // Info on calibrated file, standard output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // Info on calibrated file, table output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-t",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_nonsurface_info() {
    // Info on raw file, standard output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3.png",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // Info on raw file, table output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3.png",
            "-t",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    test_calibrate_with_file(
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3.png",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal-metadata.json",
        false,
    );

    // Info on calibrated file, standard output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    // Info on calibrated file, table output
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "info",
            "-i",
            "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif",
            "-t",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    fs::remove_file("tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file("tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal-metadata.json")
        .expect("Failed to delete");
}
