//! Proof `installed-is-main`: the gc root holds the build of this checkout's flake - its derivation equals
//! what nix evaluates from the flake now. A stale install (a pin moved, not installed) fails here.

mod common;
use std::process::Command;

fn nix(args: &[&str]) -> String {
    let out = Command::new("nix")
        .args(["--extra-experimental-features", "nix-command flakes"])
        .args(args)
        .current_dir(common::checkout())
        .output()
        .expect("nix runs");
    assert!(
        out.status.success(),
        "nix {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("text")
        .trim()
        .to_string()
}

#[test]
fn the_installed_build_is_the_flakes() {
    let root = common::installed();
    let installed = nix(&["path-info", "--derivation", root.to_str().expect("path")]);
    let attr = format!(
        ".#packages.{}-linux.composition.drvPath",
        std::env::consts::ARCH
    );
    let evaluated = nix(&["eval", "--raw", &attr]);
    assert_eq!(
        installed, evaluated,
        "the install is not the flake's build: run `nix run .#install`"
    );
}
