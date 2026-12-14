use std::fs;
use std::path::Path;

mod common;
use common::test_calibrate_with_file;

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_anaglyph_msl_nav() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    test_calibrate_with_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "anaglyph",
            "-l",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-r",
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-m",
            "-o",
            "tests/testdata/msl-raw/anaglyph.tif",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(Path::new("tests/testdata/msl-raw/anaglyph.tif").exists());

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/anaglyph.tif").expect("Failed to delete");
}
