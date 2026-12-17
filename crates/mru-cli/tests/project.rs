use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;

mod common;
use common::test_calibrate_with_file;

#[test]
fn test_project_msl_nav_left_cylindrical() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-p",
            "equirectangular",
            "-P",
            "ground",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_project_msl_nav_right_cylindrical() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-p",
            "equirectangular",
            "-P",
            "ground",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-cyl-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_project_msl_nav_left_polar() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-p",
            "polar-stereographic",
            "-P",
            "ground-angle",
            "-z",
            "110",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-pol.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-pol-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-pol.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-pol-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_project_msl_nav_right_polar() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
            "-p",
            "polar-stereographic",
            "-P",
            "ground-angle",
            "-z",
            "110",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-pol.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-pol-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-pol.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/msl-raw/NRB_850247516EDR_F1270990NCAM00385M_-rjcal-pol-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_project_m20_nav_left_cylindrical() {
    test_calibrate_with_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled.tif",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif",
            "-p",
            "equirectangular",
            "-P",
            "ground",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-cyl.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-cyl-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-cyl.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-cyl-metadata.json",
    )
    .expect("Failed to delete");
}

#[test]
fn test_project_m20_nav_left_polar() {
    test_calibrate_with_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled.tif",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-metadata.json",
        false,
    );

    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args([
            "project",
            "-i",
            "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif",
            "-p",
            "polar-stereographic",
            "-P",
            "ground-angle",
            "-z",
            "110"
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());

    assert!(
        Path::new("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-pol.tif")
            .exists()
    );
    assert!(
        Path::new(
            "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-pol-metadata.json"
        )
        .exists()
    );

    fs::remove_file("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-metadata.json",
    )
    .expect("Failed to delete");

    fs::remove_file("tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-pol.tif")
        .expect("Failed to delete");
    fs::remove_file(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-pol-metadata.json",
    )
    .expect("Failed to delete");
}
