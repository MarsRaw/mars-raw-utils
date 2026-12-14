use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;

mod common;
use common::test_calibrate_with_file;

#[test]
fn test_mesh_msl_nav() {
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
            "stereo-mesh",
            "-l",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-r",
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-d",
            "3",
            "-k",
            "19",
            "-D",
            "4",
            "-o",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj").exists()
    );
    assert!(
        Path::new("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj.mtl")
            .exists()
    );
    assert!(
        Path::new("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj-metadata.json"
        )
        .exists()
    );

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

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj")
        .expect("Failed to delete");
    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj.mtl")
        .expect("Failed to delete");
    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.obj-metadata.json",
    )
    .expect("Failed to delete");
}
