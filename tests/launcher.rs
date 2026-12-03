//! The launcher's own surface, run as a program: help needs nothing, and a missing declaration is named.

use std::process::Command;

fn launcher() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rust-ide-zed"));
    command.env_remove("RUST_IDE_ZED_CONFIG");
    command
}

#[test]
fn help_needs_no_configuration() {
    let out = launcher().arg("--help").output().expect("runs");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("--font") && text.contains("--size") && text.contains("RUST_IDE_ZED_CONFIG"),
        "{text}"
    );
}

#[test]
fn a_missing_declaration_is_named() {
    let out = launcher().arg("--explain").output().expect("runs");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("RUST_IDE_ZED_CONFIG is not set"));
}

#[test]
fn a_misspelled_option_is_refused() {
    let out = launcher().arg("--fnot").output().expect("runs");
    assert!(!out.status.success());
}
