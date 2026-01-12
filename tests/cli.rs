use assert_cmd::{Command, cargo, pkg_name};
use tempfile::tempdir;

fn bin() -> Command {
    cargo::cargo_bin_cmd!(pkg_name!())
}

#[test]
fn help_works() {
    bin().arg("--help").assert().success();
}

#[test]
fn creates_directory() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("a");
    // let mut cmd = cargo::cargo_bin_cmd!(pkg_name!());

    bin().arg(dir.to_str().unwrap()).assert().success();
}

#[test]
fn verbose_goes_to_stderr() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("v");

    bin()
        .args(["-v", dir.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::contains("Created directory"));
}
