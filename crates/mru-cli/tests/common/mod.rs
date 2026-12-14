use assert_cmd::Command;
use predicates::prelude::*;

use std::{fs, path::Path};

#[allow(unused)]
pub fn test_calibrate_with_file_and_profile(
    in_file: &str,
    profile: &str,
    out_file: &str,
    out_metadata: &str,
    delete: bool,
) {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["calibrate", "-i", in_file, "-P", profile])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
    assert!(Path::new(out_file).exists());
    assert!(Path::new(out_metadata).exists());

    if delete {
        fs::remove_file(out_file).expect("Failed to delete");
        fs::remove_file(out_metadata).expect("Failed to delete");
    }
}

#[allow(unused)]
pub fn test_calibrate_with_file(in_file: &str, out_file: &str, out_metadata: &str, delete: bool) {
    Command::cargo_bin("mru")
        .unwrap() // your binary name
        .args(["calibrate", "-i", in_file])
        .assert()
        .success()
        .stderr(predicate::str::contains("error").not());
    assert!(Path::new(out_file).exists());
    assert!(Path::new(out_metadata).exists());

    if delete {
        fs::remove_file(out_file).expect("Failed to delete");
        fs::remove_file(out_metadata).expect("Failed to delete");
    }
}
