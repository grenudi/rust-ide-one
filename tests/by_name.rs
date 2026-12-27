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
        !error && text.contains("E0382") && !text.contains("NOT CHECKED YET"),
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
        !text.contains("did not load"),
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

/// The core of what an agent must be able to trust: of two worktrees of one repository, a sound and a broken one, each is
/// told its own truth - whichever was written first (cargo judges by the files' times), whichever is asked first, and
/// again after the two have changed roles. Each age and order has a repository and a broker of its own.
#[test]
fn a_sound_and_a_broken_worktree_are_each_told_their_own_truth_in_every_order() {
    const SOUND: &str = "pub fn boot_image() -> usize {\n    vec![1].len()\n}\n";
    const BROKEN: &str =
        "pub fn boot_image() -> usize {\n    let v = vec![1];\n    drop(v);\n    v.len()\n}\n";
    let steps = |tree: &Path| tree.join("procedures/steps/src/lib.rs");
    std::thread::scope(|scope| {
        for (n, (sound_written_first, sound_asked_first)) in
            [(true, true), (true, false), (false, true), (false, false)]
                .into_iter()
                .enumerate()
        {
            scope.spawn(move || {
                let (base, fresh) = fresh_worktree(&format!("truth-{n}"));
                let lab = base.join("lab");
                let set = |sound: &Path, broken: &Path| {
                    let mut texts = [(steps(sound), SOUND), (steps(broken), BROKEN)];
                    if !sound_written_first {
                        texts.reverse();
                    }
                    for (file, text) in texts {
                        write(&file, text);
                        std::thread::sleep(std::time::Duration::from_millis(1100));
                    }
                };
                set(&lab, &fresh);
                let broker = BrokerEnv::new(&base);
                let (mut front, _) = common::Mcp::start(broker.front(), &lab);
                let mut told = |sound: &Path, broken: &Path, when: &str| {
                    let mut order = [(sound, true), (broken, false)];
                    if !sound_asked_first {
                        order.reverse();
                    }
                    for (tree, is_sound) in order {
                        let asked = json!({"filePath": steps(tree)});
                        let (error, text) = call(&mut front, "diagnostics", asked);
                        let at = format!("{when}, written first: sound {sound_written_first}, asked first: sound {sound_asked_first}");
                        assert!(!error && !text.contains("NOT CHECKED YET"), "{at}: {text}");
                        assert_eq!(text.contains("E0382"), !is_sound, "{at}: {text}");
                        assert_eq!(text.starts_with("No diagnostics found"), is_sound, "{at}: {text}");
                    }
                };
                told(&lab, &fresh, "at first");
                told(&lab, &fresh, "asked again");
                set(&fresh, &lab);
                told(&fresh, &lab, "roles changed");
            });
        }
    });
}

#[test]
fn what_a_worktrees_own_build_script_makes_is_in_no_other_worktree() {
    let (base, fresh) = fresh_worktree("own-build");
    let lab = base.join("lab");
    for (tree, made) in [(&lab, "from_the_lab"), (&fresh, "from_the_fresh")] {
        let steps = tree.join("procedures/steps");
        write(
            &steps.join("build.rs"),
            &format!("fn main() {{\n    let out = std::env::var(\"OUT_DIR\").unwrap();\n    std::fs::write(format!(\"{{out}}/made.rs\"), \"pub fn {made}() -> u32 {{ crate::made_use() }}\").unwrap();\n    println!(\"cargo:rerun-if-changed=build.rs\");\n}}\n"),
        );
        write(
            &steps.join("src/lib.rs"),
            "include!(concat!(env!(\"OUT_DIR\"), \"/made.rs\"));\n\npub fn made_use() -> u32 {\n    1\n}\n",
        );
    }
    let broker = BrokerEnv::new(&base);
    let (mut front, _) = common::Mcp::start(broker.front(), &lab);
    let mut ask = |tree: &Path| {
        let place = tree.join("procedures/steps");
        let (error, text) = call(
            &mut front,
            "references",
            json!({"symbolName": "made_use", "path": place}),
        );
        assert!(!error, "{text}");
        text
    };
    let text = ask(&lab);
    assert!(text.contains("from_the_lab"), "{text}");
    let text = ask(&fresh);
    assert!(
        text.contains("from_the_fresh") && !text.contains("from_the_lab"),
        "{text}"
    );
}

#[test]
fn with_the_shared_server_two_worktrees_and_two_sessions_have_one_rust_analyzer() {
    let (base, fresh) = fresh_worktree("by-name-shared");
    let lab = base.join("lab");
    let steps = |tree: &Path| tree.join("procedures/steps/src/lib.rs");
    write(
        &steps(&fresh),
        "pub fn boot_image() -> u32 {\n    1\n}\n\npub fn only_fresh() -> u32 {\n    boot_image()\n}\n",
    );
    let broker = BrokerEnv::new(&base).with("RUST_IDE_BROKER_SHARED", "true");
    let (mut one, _) = common::Mcp::start(broker.front(), &lab);
    let (mut two, _) = common::Mcp::start(broker.front(), &fresh);
    let asked = json!({"symbolName": "boot_image"});
    let ask = |front: &mut common::Mcp, own: &Path, other: &Path| {
        let (error, text) = call(front, "references", asked.clone());
        assert!(!error, "{text}");
        let place = |tree: &Path| format!("{}/", tree.display());
        assert!(text.contains(&place(own)), "{text}");
        assert!(
            !text.contains(&place(other)),
            "another agent's worktree: {text}"
        );
        text
    };
    let text = ask(&mut one, &lab, &fresh);
    assert!(
        text.contains("References in File: 2"),
        "twice() uses it twice: {text}"
    );
    let text = ask(&mut two, &fresh, &lab);
    assert!(
        text.contains("At: L6:C5") && text.contains("tools/dtb/src/main.rs"),
        "{text}"
    );
    let status = broker.status();
    let bridges = status["bridges"].as_array().expect("bridges");
    assert_eq!(bridges.len(), 1, "one server for the repository: {status}");
    let held = bridges[0]["worktrees"].as_array().map(Vec::len);
    assert_eq!(held, Some(4), "two workspaces of each worktree: {status}");

    let pid = bridges[0]["pid"].as_u64().expect("its pid");
    let killed = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .status()
        .expect("kill");
    assert!(killed.success());
    let (error, text) = call(&mut two, "references", asked.clone());
    assert!(
        !error || text.contains("not ready yet"),
        "never none: {text}"
    );
    ask(&mut one, &lab, &fresh);
}

#[test]
fn a_shared_broker_outlives_the_worktree_it_began_in_and_guesses_at_no_path() {
    let (base, fresh) = fresh_worktree("broker-place");
    let lab = base.join("lab");
    write(
        &fresh.join("procedures/steps/src/lib.rs"),
        "/// Of the fresh one.\npub fn boot_image() -> u32 {\n    2\n}\n",
    );
    let broker = BrokerEnv::new(&base).with("RUST_IDE_BROKER_SHARED", "true");
    // the first to ask starts the broker, from a worktree that is then removed
    let (mut first, _) = common::Mcp::start(broker.front(), &fresh.join("procedures/steps"));
    let at = |file: PathBuf| json!({"filePath": file, "line": 2, "column": 8});
    let (error, text) = call(
        &mut first,
        "hover",
        at(fresh.join("procedures/steps/src/lib.rs")),
    );
    assert!(!error && text.contains("Of the fresh one"), "{text}");
    // a relative path could be in any worktree
    let (error, text) = call(&mut first, "hover", at("src/lib.rs".into()));
    assert!(error && text.contains("must be a whole path"), "{text}");
    let edits = json!({"filePath": "src/lib.rs", "edits": [{"startLine": 1, "endLine": 1, "newText": "x"}]});
    let (error, text) = call(&mut first, "edit_file", edits);
    assert!(
        error && text.contains("Nothing was read or changed"),
        "{text}"
    );
    let (mut second, _) = common::Mcp::start(broker.front(), &lab.join("tools/dtb"));
    let main = json!({"filePath": lab.join("tools/dtb/src/main.rs"), "line": 1, "column": 4});
    let (error, text) = call(&mut second, "hover", main);
    assert!(!error && text.contains("fn main"), "{text}");
    git(&lab, &["worktree", "remove", "--force", "../fresh"]);
    git(&lab, &["worktree", "add", "-q", "--detach", "../later"]);
    let steps = base.join("later/procedures/steps");
    let (mut third, _) = common::Mcp::start(broker.front(), &steps);
    let (error, text) = call(
        &mut third,
        "references",
        json!({"symbolName": "boot_image"}),
    );
    assert!(
        !error && text.contains("References in File: 2"),
        "a new worktree joins: {text}"
    );

    // a front from before 0.2.0 sends edit_file to the broker
    let file = steps.join("src/lib.rs");
    let request = json!({"op": "call", "key": {"root": steps, "server": "rust-analyzer"}, "name": "edit_file",
        "arguments": {"filePath": file, "edits": [{"startLine": 1, "endLine": 1, "newText": "// edited"}]}});
    use std::io::{BufRead, Write};
    let mut socket = std::os::unix::net::UnixStream::connect(&broker.socket).expect("the broker");
    writeln!(socket, "{request}").expect("asked");
    let mut answer = String::new();
    std::io::BufReader::new(socket)
        .read_line(&mut answer)
        .expect("answered");
    assert!(
        answer.contains("Successfully applied text edits. 1 lines removed, 1 lines added."),
        "{answer}"
    );
    let text = std::fs::read_to_string(&file).expect("the file");
    assert!(text.starts_with("// edited\n"), "{text}");
}
