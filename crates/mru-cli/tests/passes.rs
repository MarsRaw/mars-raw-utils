use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_passes() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["passes"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}

#[test]
fn test_passes_future_msl_mro() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["passes", "-f", "-o", "MRO", "-l", "MSL"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}

#[test]
fn test_passes_future_m20_mro_predict_data() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["passes", "-f", "-o", "MRO", "-l", "M20", "-p"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}
