use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_msl_location() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-location"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains(
            "Total Traverse Distance (kilometers): ",
        ));
}

#[test]
fn test_msl_location_all_points() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-location", "-a"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}

#[test]
fn test_m20_location() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-location"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains(
            "Total Traverse Distance (kilometers): ",
        ));
}

#[test]
fn test_m20_location_all_points() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-location", "-a"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}
