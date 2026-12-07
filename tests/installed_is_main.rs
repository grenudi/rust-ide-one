//! Proof `installed-is-main`: what the proofs run against is this checkout's build: pacman's installed version of
//! rust-ide-one is the one packaging/arch/.SRCINFO declares. A stale install (a version moved, not installed) fails here.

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
    // pacman -Q prints "NAME VERSION"
    assert_eq!(
        run("pacman", &["-Q", "rust-ide-one"]),
        format!("rust-ide-one {}", declared_version()),
        "the installed package is not this checkout's version"
    );
}
