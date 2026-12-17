use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_dsn_events() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["dsn-events"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}

#[test]
fn test_dsn_events_future_mro() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["dsn-events", "-f", "-o", "MRO"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}

#[test]
fn test_dsn_status() {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["dsn-status"])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
}
