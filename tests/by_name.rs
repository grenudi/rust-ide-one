//! Proof `references-in-fresh-worktrees`: the first call by name (`references`, `definition`) an agent makes in a fresh
//! git worktree of a repository with no Cargo.toml at its root (as google-walleye-lab: its workspace is
//! procedures/steps, its procedures are scripts with their manifest inside) finds the symbol in every workspace that uses it;
//! a call follows its caller out of a worktree that was deleted; and a call made while the workspace still loads
//! waits for it, never saying "none". Each test failed on rust-ide-one 0.1.2 with mcp-language-server 0.1.1-2.

mod common;
use common::BrokerEnv;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, text).expect("file");
}

fn git(folder: &Path, args: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "user.name=proof", "-c", "user.email=proof@localhost"])
        .args(args)
        .status()
        .expect("git");
    assert!(done.success(), "git {args:?}");
}

/// A lab repository and one fresh worktree of it, beside each other: (a folder for the broker, the worktree).
fn fresh_worktree(name: &str) -> (PathBuf, PathBuf) {
    let base = common::lint_workspace(name)
        .canonicalize()
        .expect("canonical");
    std::fs::remove_file(base.join("Cargo.toml")).expect("no Cargo project around the lab");
    let lab = base.join("lab");
    let manifest = |name: &str, dependencies: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{dependencies}\n[workspace]\n")
    };
    write(
        &lab.join("procedures/steps/Cargo.toml"),
        &manifest("steps", ""),
    );
    write(
        &lab.join("procedures/steps/src/lib.rs"),
        "/// Its name is loosely like the function's: a search among types alone finds this one only.\npub struct BootImageTable;\n\npub fn boot_image() -> u32 {\n    1\n}\n\npub fn twice() -> u32 {\n    boot_image() + boot_image()\n}\n\npub struct Phone;\n\nimpl Phone {\n    pub fn ready() -> bool {\n        true\n    }\n}\n\npub struct Lab;\n\nimpl Lab {\n    pub fn ready() -> bool {\n        Phone::ready()\n    }\n}\n",
    );
    write(
        &lab.join("tools/dtb/Cargo.toml"),
        &manifest("dtb", "steps = { path = \"../../procedures/steps\" }\n"),
    );
    write(
        &lab.join("tools/dtb/src/main.rs"),
        "fn main() {\n    println!(\"{}\", steps::boot_image());\n}\n",
    );
    write(
        &lab.join("procedures/boot-on-the-phone.rs"),
        "#!/usr/bin/env rust-script\n//! ```cargo\n//! [dependencies]\n//! steps = { path = \"steps\" }\n//! ```\nfn main() {\n    steps::boot_image();\n}\n",
    );
    git(&base, &["init", "-q", "lab"]);
    git(&lab, &["add", "."]);
    git(&lab, &["commit", "-qm", "the lab"]);
    git(&lab, &["worktree", "add", "-q", "../fresh"]);
    (base.clone(), base.join("fresh"))
}

/// The answer to one call: whether it is an error, and its text.
fn call(front: &mut common::Mcp, tool: &str, arguments: serde_json::Value) -> (bool, String) {
    let answer = front.ask("tools/call", json!({"name": tool, "arguments": arguments}));
    (
        answer["result"]["isError"] == true,
        answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}

#[test]
fn the_first_references_in_a_fresh_worktree_come_from_every_workspace_and_name_the_scripts() {
    let (base, fresh) = fresh_worktree("by-name-fresh");
    let broker = BrokerEnv::new(&base);
    let (mut front, _) = common::Mcp::start(broker.front(), &fresh);
    let (error, text) = call(
        &mut front,
        "references",
        json!({"symbolName": "boot_image"}),
    );
    assert!(!error, "{text}");
    for file in [
        "procedures/steps/src/lib.rs",
        "tools/dtb/src/main.rs",
        "procedures/boot-on-the-phone.rs:7",
    ] {
        assert!(
            text.contains(&fresh.join(file).display().to_string()),
            "{file} is missing: {text}"
        );
    }
    let (error, text) = call(
        &mut front,
        "definition",
        json!({"symbolName": "Phone::ready"}),
    );
    assert!(
        !error && text.contains("L14") || text.contains("L15"),
        "{text}"
    );
    let (error, text) = call(
        &mut front,
        "references",
        json!({"symbolName": "Phone::ready"}),
    );
    assert!(!error && text.contains("References in File: 1"), "{text}");
    assert_eq!(
        checked(&base),
        Vec::<String>::new(),
        "finding references compiled nothing: no server checks a workspace unasked"
    );
    std::fs::write(
        fresh.join("procedures/steps/src/lib.rs"),
        "pub fn boot_image() -> u32 {\n    let v: Vec<u32> = vec![1];\n    drop(v);\n    v.len() as u32\n}\n",
    )
    .expect("an error only the compiler finds");
    let (error, text) = call(
        &mut front,
        "diagnostics",
        json!({"filePath": fresh.join("procedures/steps/src/lib.rs")}),
    );
    assert!(
        !error && text.contains("E0382") && !text.contains("NOT COMPLETE"),
        "the first diagnostics hold the compiler's own finding: {text}"
    );
}

/// The crates of the lab that a check compiled in the bridges' build folders: each leaves a fingerprint folder.
fn checked(base: &Path) -> Vec<String> {
    let out = Command::new("find")
        .arg(base.join("bridge-build"))
        .args(["-path", "*.fingerprint/*", "-name", "steps-*"])
        .output()
        .expect("find");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn a_call_follows_its_caller_out_of_a_deleted_worktree() {
    let (base, fresh) = fresh_worktree("by-name-gone");
    let lab = base.join("lab");
    let broker = BrokerEnv::new(&base);
    let (mut front, _) = common::Mcp::start(broker.front(), &lab);
    let (error, text) = call(
        &mut front,
        "hover",
        json!({"filePath": fresh.join("procedures/steps/src/lib.rs"), "line": 4, "column": 8}),
    );
    assert!(!error && text.contains("boot_image"), "{text}");
    git(&lab, &["worktree", "remove", "--force", "../fresh"]);
    let (error, text) = call(
        &mut front,
        "references",
        json!({"symbolName": "twice", "path": lab.join("procedures/steps")}),
    );
    assert!(
        !error && text.contains("nothing in this workspace refers to it"),
        "{text}"
    );
    assert!(
        !text.contains("did not load this workspace whole"),
        "our own settings are no fault of the workspace: {text}"
    );
    let (error, text) = call(
        &mut front,
        "references",
        json!({"symbolName": "boot_image", "callerFolder": lab}),
    );
    assert!(!error && !text.contains("/fresh/"), "{text}");
    assert!(
        text.contains(&lab.join("tools/dtb/src/main.rs").display().to_string()),
        "{text}"
    );
    let built: Vec<_> = std::fs::read_dir(base.join("bridge-build"))
        .expect("the build home")
        .flatten()
        .filter(|d| d.path().join("debug").exists())
        .map(|d| d.file_name())
        .collect();
    assert!(
        built.len() <= 1,
        "the lab and its worktree build in one folder: {built:?}"
    );
}

#[test]
fn a_call_made_while_the_workspace_loads_waits_for_it() {
    let base = common::lint_workspace("by-name-loads")
        .canonicalize()
        .expect("canonical");
    write(
        &base.join("build.rs"),
        "fn main() {\n    std::thread::sleep(std::time::Duration::from_secs(5));\n    let out = std::env::var(\"OUT_DIR\").unwrap();\n    std::fs::write(format!(\"{out}/made.rs\"), \"pub fn made() -> u32 { crate::late() }\").unwrap();\n}\n",
    );
    write(
        &base.join("src/lib.rs"),
        "include!(concat!(env!(\"OUT_DIR\"), \"/made.rs\"));\n\npub fn late() -> u32 {\n    1\n}\n",
    );
    let broker = BrokerEnv::new(&base);
    let (mut front, _) = common::Mcp::start(broker.front(), &base);
    let (error, text) = call(&mut front, "references", json!({"symbolName": "late"}));
    assert!(
        !error && text.contains("made.rs"),
        "the use in the file the build makes is found by the first call: {text}"
    );
}

#[test]
fn the_plugins_hook_tells_the_front_the_callers_folder() {
    use std::io::Write;
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::plugin().join("hooks/hooks.json")).expect("hooks.json"),
    )
    .expect("JSON");
    let entry = &hooks["hooks"]["PreToolUse"][0];
    assert_eq!(
        entry["matcher"],
        "mcp__plugin_rust-ide-one_rust__(references|definition)"
    );
    // the launcher runs the package's front; here the one under proof
    let mut hook = Command::new(common::installed().join("bin/rust-ide-front"))
        .arg("--caller-folder")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("the hook runs");
    write!(
        hook.stdin.take().expect("input"),
        "{}",
        json!({"cwd": "/w", "tool_input": {"symbolName": "x"}})
    )
    .expect("told");
    let out = hook.wait_with_output().expect("ended");
    let answer: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
    assert_eq!(
        answer["hookSpecificOutput"]["updatedInput"],
        json!({"symbolName": "x", "callerFolder": "/w"})
    );
}
