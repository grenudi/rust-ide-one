//! Proof `build-folder-begins-from-siblings`: cargo itself, in the folders src/builds.rs makes. A sound worktree is checked,
//! then a broken one of the same repository, whose folder begins from the sound one's: it is told its own error, however
//! the repository or the machine sets cargo up, and the third-party crate it needs is not compiled again. Each case was
//! wrong in a draft of 0.1.5 (its review, 2026-12-24) or in the released 0.1.4.
use rust_ide_one::builds::folder_for;
use std::path::{Path, PathBuf};
use std::process::Command;

const SOUND: &str = "pub fn n() -> usize {\n    third::one()\n}\n";
const BROKEN: &str = "pub fn n() -> usize {\n    \"no number\"\n}\n";

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, text).expect("file");
}

fn run(command: &mut Command) {
    let out = command.output().expect("it runs");
    assert!(out.status.success(), "{command:?}: {out:?}");
}

/// Two worktrees of a repository whose crate needs one third-party crate, from a vendored registry, and one by path.
fn worktrees(name: &str, config: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = std::env::var_os("AGENT_BUILD")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("builds-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let repo = base.join("sound");
    let vendor = base.join("vendor");
    let krate = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2021\"\n{more}")
    };
    write(&vendor.join("third/Cargo.toml"), &krate("third", ""));
    write(
        &vendor.join("third/src/lib.rs"),
        "pub fn one() -> usize { 1 }\n",
    );
    write(&vendor.join("third/.cargo-checksum.json"), "{\"files\":{}}");
    write(
        &repo.join(".cargo/config.toml"),
        &format!("[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"{}\"\n{}", vendor.display(), config.replace("BASE", &base.display().to_string())),
    );
    write(
        &repo.join("Cargo.toml"),
        &krate("steps", "[features]\ndefault = [\"extra\"]\n[dependencies]\nthird = \"1\"\nextra = { path = \"extra\", optional = true }\n[workspace]\n"),
    );
    write(&repo.join("extra/Cargo.toml"), &krate("extra", ""));
    write(&repo.join("extra/src/lib.rs"), "pub fn e() {}\n");
    write(&repo.join("src/lib.rs"), SOUND);
    let git = |args: &[&str]| {
        run(Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
            .args(args));
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["commit", "-qm", "both"]);
    git(&["worktree", "add", "-q", "../broken"]);
    let broken = base.join("broken");
    write(&broken.join("src/lib.rs"), BROKEN);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    (base, repo, broken)
}

/// A check as the broker's servers run it: whether it passed, and the crates it compiled.
fn check(home: &Path, root: &Path) -> (bool, String) {
    let folder = folder_for(home, root).expect("a folder");
    let out = Command::new("cargo")
        .args(["check", "--offline"])
        .current_dir(root)
        .envs(rust_ide_one::builds::env_of(&folder))
        .output()
        .expect("cargo");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn each_is_told_its_own(name: &str, config: &str) {
    let (base, sound, broken) = worktrees(name, config);
    let home = base.join("home");
    let (passed, said) = check(&home, &sound);
    assert!(passed && said.contains("Checking third"), "{said}");
    let (passed, said) = check(&home, &broken);
    assert!(
        !passed && said.contains("E0308"),
        "{name}: broken code was said to be clean: {said}"
    );
    assert!(
        !said.contains("Checking third"),
        "{name}: third-party work was done again: {said}"
    );
    let (passed, said) = check(&home, &sound);
    assert!(passed, "{name}: {said}");
}

#[test]
fn a_plain_repository() {
    each_is_told_its_own("plain", "");
}

#[test]
fn a_repository_that_sets_a_target() {
    let host = Command::new("rustc").arg("-vV").output().expect("rustc");
    let host = String::from_utf8_lossy(&host.stdout).into_owned();
    let triple = host
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .expect("host");
    each_is_told_its_own("target", &format!("[build]\ntarget = \"{triple}\"\n"));
}

#[test]
fn a_machine_that_sets_a_build_dir_for_all() {
    each_is_told_its_own("build-dir", "[build]\nbuild-dir = \"BASE/one-for-all\"\n");
}

#[test]
fn a_crate_by_path_that_only_the_sibling_uses() {
    let (base, sound, broken) = worktrees("optional", "");
    let home = base.join("home");
    assert!(check(&home, &sound).0);
    // off and broken here when the folder is begun, on afterwards
    let manifest = std::fs::read_to_string(broken.join("Cargo.toml")).expect("manifest");
    write(
        &broken.join("Cargo.toml"),
        &manifest.replace("default = [\"extra\"]", "default = []"),
    );
    write(&broken.join("src/lib.rs"), SOUND);
    write(
        &broken.join("extra/src/lib.rs"),
        "pub fn e() -> u8 { \"no number\" }\n",
    );
    run(Command::new("touch")
        .args(["-d", "2020-01-01"])
        .arg(broken.join("extra/src/lib.rs")));
    assert!(check(&home, &broken).0, "extra is off");
    write(&broken.join("Cargo.toml"), &manifest);
    let (passed, said) = check(&home, &broken);
    assert!(
        !passed && said.contains("E0308"),
        "extra is broken here: {said}"
    );
}

#[test]
fn many_starts_for_one_workspace_at_once_have_one_whole_folder() {
    let (base, sound, broken) = worktrees("at-once", "");
    let home = base.join("home");
    assert!(check(&home, &sound).0);
    let folders: Vec<PathBuf> = std::thread::scope(|s| {
        let starts: Vec<_> = (0..8)
            .map(|_| s.spawn(|| folder_for(&home, &broken).expect("a folder")))
            .collect();
        starts
            .into_iter()
            .map(|t| t.join().expect("started"))
            .collect()
    });
    assert!(folders.windows(2).all(|w| w[0] == w[1]));
    let beside = folders[0].parent().expect("the repository's");
    let left: Vec<String> = std::fs::read_dir(beside)
        .expect("folders")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".new"))
        .collect();
    assert!(left.is_empty(), "nothing half made is left: {left:?}");
    let (passed, said) = check(&home, &broken);
    assert!(!passed && !said.contains("Checking third"), "{said}");
}

/// Writes a fork of the third-party crate, whose `one` returns this type and value.
fn fork(root: &Path, returns: &str, value: &str) {
    write(
        &root.join("fork/Cargo.toml"),
        "[package]\nname = \"third\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
    );
    write(
        &root.join("fork/src/lib.rs"),
        &format!("pub fn one() -> {returns} {{ {value} }}\n"),
    );
}

/// Puts that fork in the crate's place.
fn patch(root: &Path) {
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("manifest");
    write(
        &root.join("Cargo.toml"),
        &format!("{manifest}[patch.crates-io]\nthird = {{ path = \"fork\" }}\n"),
    );
}

#[test]
fn a_fork_by_path_in_the_sibling_is_not_taken_for_the_third_party_crate_of_its_name() {
    let (base, sound, other) = worktrees("fork", "");
    let home = base.join("home");
    write(&other.join("src/lib.rs"), SOUND);
    // both have a fork, written before anything is built: cargo judges by the files' times
    fork(&sound, "usize", "2");
    fork(&other, "&'static str", "\"no number\"");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    patch(&sound);
    assert!(check(&home, &sound).0);
    // the other does not use its own yet when its folder is begun, and does afterwards: it does not fit
    let (passed, said) = check(&home, &other);
    assert!(
        passed && said.contains("Checking third"),
        "the sibling's fork is no third-party build: {said}"
    );
    patch(&other);
    let (passed, said) = check(&home, &other);
    assert!(
        !passed && said.contains("E0308"),
        "its own fork does not fit: {said}"
    );
}

#[test]
fn a_macro_that_reads_what_its_build_script_made_is_built_anew() {
    let (base, sound, other) = worktrees("macro", "");
    let home = base.join("home");
    let vendored = base.join("vendor/mac");
    write(&vendored.join("Cargo.toml"), "[package]\nname = \"mac\"\nversion = \"1.0.0\"\nedition = \"2021\"\n[lib]\nproc-macro = true\n");
    write(&vendored.join(".cargo-checksum.json"), "{\"files\":{}}");
    write(&vendored.join("build.rs"), "fn main() {\n    let out = std::env::var(\"OUT_DIR\").unwrap();\n    std::fs::write(format!(\"{out}/n\"), \"7\").unwrap();\n    println!(\"cargo:rerun-if-changed=build.rs\");\n}\n");
    write(&vendored.join("src/lib.rs"), "#[proc_macro]\npub fn n(_: proc_macro::TokenStream) -> proc_macro::TokenStream {\n    std::fs::read_to_string(concat!(env!(\"OUT_DIR\"), \"/n\")).expect(\"made\").parse().unwrap()\n}\n");
    for root in [&sound, &other] {
        let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("manifest");
        write(
            &root.join("Cargo.toml"),
            &manifest.replace("third = \"1\"\n", "third = \"1\"\nmac = \"1\"\n"),
        );
        let _ = std::fs::remove_file(root.join("Cargo.lock"));
        write(
            &root.join("src/lib.rs"),
            "pub fn n() -> usize {\n    third::one() + mac::n!()\n}\n",
        );
    }
    let (passed, said) = check(&home, &sound);
    assert!(passed, "{said}");
    let of_sound = folder_for(&home, &sound).expect("its folder");
    assert!(check(&home, &other).0);
    std::fs::remove_dir_all(of_sound).expect("the sibling goes");
    write(
        &other.join("src/lib.rs"),
        "pub fn n() -> usize {\n    third::one() + mac::n!() + 1\n}\n",
    );
    let (passed, said) = check(&home, &other);
    assert!(
        passed,
        "nothing of it was tied to the sibling's folder: {said}"
    );
}

#[test]
fn a_new_folder_begins_from_the_sibling_that_has_built_most_not_the_one_used_last() {
    let (base, checked, other) = worktrees("fullest", "");
    let home = base.join("home");
    // a worktree that was only looked at has a folder with nothing checked, and is the last one used
    let looked_at = base.join("looked-at");
    run(Command::new("git")
        .arg("-C")
        .arg(&checked)
        .args(["worktree", "add", "-q", "--detach"])
        .arg(&looked_at));
    folder_for(&home, &looked_at).expect("a folder");
    assert!(check(&home, &checked).0);
    std::thread::sleep(std::time::Duration::from_millis(50));
    folder_for(&home, &looked_at).expect("used again");
    let (passed, said) = check(&home, &other);
    assert!(!passed && said.contains("E0308"), "its own error: {said}");
    assert!(
        !said.contains("Checking third"),
        "third-party work was done again: {said}"
    );
    // and what is full is kept to begin from, even when its worktree is gone
    run(Command::new("git")
        .arg("-C")
        .arg(&other)
        .args(["worktree", "remove", "--force"])
        .arg(&looked_at));
    let kept = folder_for(&home, &checked).expect("its folder");
    rust_ide_one::builds::prune(&home, &other);
    assert!(kept.exists());
}
