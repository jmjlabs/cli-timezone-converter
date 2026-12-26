use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn converts_ist_to_utc_and_london() {
    Command::cargo_bin("cli-timezone-converter")
        .unwrap()
        .args([
            "--from",
            "Asia/Kolkata",
            "--to",
            "UTC",
            "--to",
            "Europe/London",
            "--datetime",
            "2026-12-14 17:30",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("2026-12-14 12:00:00 UTC"));
}
