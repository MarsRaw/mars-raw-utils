use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_msl_weather() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["msl-weather"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains(
            "Source: Rover Environmental Monitoring Station (REMS)",
        ));
}

#[test]
fn test_m20_weather() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["m20-weather"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not())
        .stdout(predicate::str::contains(
            "Source: Mars Environmental Dynamics Analyzer (MEDA)",
        ));
}
