//! Proof `installed-is-main`: what the proofs run against is this checkout's build. For the Arch package, pacman's
//! installed version is the one packaging/arch/.SRCINFO declares; for the nix install (until it retires), the gc root
//! holds the build of this checkout's flake - its derivation equals what nix evaluates from the flake now. A stale
//! install (a version or pin moved, not installed) fails here.

mod common;
use std::process::Command;

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .current_dir(common::checkout())
        .output()
        .unwrap_or_else(|e| panic!("{program} runs: {e}"));
    assert!(
        out.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("text")
        .trim()
        .to_string()
}

fn nix(args: &[&str]) -> String {
    let mut all = vec!["--extra-experimental-features", "nix-command flakes"];
    all.extend_from_slice(args);
    run("nix", &all)
}

/// `pkgver-pkgrel` as the declaration says it.
fn declared_version() -> String {
    let srcinfo = std::fs::read_to_string(common::checkout().join("packaging/arch/.SRCINFO"))
        .expect("packaging/arch/.SRCINFO");
    let field = |key: &str| {
        srcinfo
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix(&format!("{key} = "))
                    .map(str::to_string)
            })
            .unwrap_or_else(|| panic!("{key} in .SRCINFO"))
    };
    format!("{}-{}", field("pkgver"), field("pkgrel"))
}

#[test]
fn the_installed_build_is_this_checkouts() {
    if common::is_package() {
        // pacman -Q prints "NAME VERSION"
        assert_eq!(
            run("pacman", &["-Q", "rust-ide-one"]),
            format!("rust-ide-one {}", declared_version()),
            "the installed package is not this checkout's version"
        );
        return;
    }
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
