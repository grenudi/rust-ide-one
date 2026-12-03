//! Trial of rust-ide-bridge-trial: zeenix/rust-analyzer-mcp against the proofs the patched mcp-language-server
//! passes (rename, rename-after-edit, bridge-ends), asked of the live process. Ignored: it runs only with
//! the installed composition (the flake packages the trial bridge as .#rust-analyzer-mcp; RUST_ANALYZER_MCP names another build), and the numbers it prints are the
//! trial's record (research rust-ide-bridge-trial-measured).

mod common;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const FIXTURE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    ),
    (
        "src/lib.rs",
        "pub mod part;\npub mod plan;\n\npub fn both(text: &str) -> (usize, usize) {\n    use plan::read;\n    (\"é\".len() + read(text), part::read(text))\n}\n",
    ),
    ("src/plan.rs", "pub fn read(text: &str) -> usize {\n    text.len()\n}\n"),
    ("src/part.rs", "pub fn read(text: &str) -> usize {\n    text.lines().count()\n}\n"),
];

fn workspace(name: &str) -> PathBuf {
    let ws = common::lint_workspace(name);
    for (path, text) in FIXTURE {
        std::fs::write(ws.join(path), text).expect("fixture file");
    }
    ws
}

/// The trial binary, started the way its README says: rust-analyzer found on PATH - here the installed wrapper.
fn trial_bridge(ws: &Path) -> Command {
    let binary = std::env::var_os("RUST_ANALYZER_MCP")
        .map(PathBuf::from)
        .unwrap_or_else(|| common::built("rust-analyzer-mcp").join("bin/rust-analyzer-mcp"));
    let shim = ws.join("shim");
    std::fs::create_dir_all(&shim).expect("shim");
    let _ = std::os::unix::fs::symlink(
        common::installed().join("bin/rust-ide-analyzer"),
        shim.join("rust-analyzer"),
    );
    let mut command = Command::new(binary);
    command
        .env("PATH", format!("{}:/usr/bin:/bin", shim.display()))
        .arg(ws);
    command
}

fn call(bridge: &mut common::Mcp, name: &str, arguments: Value) -> String {
    let answer = bridge.ask("tools/call", json!({"name": name, "arguments": arguments}));
    answer["result"]["content"][0]["text"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| format!("error reply: {}", answer["error"]))
}

/// Applies the returned edits (byte ranges, later ones first within a file): what an agent does with them.
fn apply(said: &str) -> usize {
    let answer: Value = serde_json::from_str(said).expect("the rename answers JSON");
    let mut applied = 0;
    for change in answer["changes"].as_array().expect("changes") {
        let file = change["file"].as_str().expect("file");
        let mut text = std::fs::read_to_string(file).expect("file");
        let mut edits: Vec<&Value> = change["edits"].as_array().expect("edits").iter().collect();
        edits.sort_by_key(|e| std::cmp::Reverse(e["byte_range"][0].as_u64()));
        for e in edits {
            assert_eq!(e["old_text"], "read", "the edit covers the old name: {e}");
            let from = e["byte_range"][0].as_u64().expect("from") as usize;
            let to = e["byte_range"][1].as_u64().expect("to") as usize;
            text.replace_range(from..to, e["new_text"].as_str().expect("new_text"));
            applied += 1;
        }
        std::fs::write(file, text).expect("write");
    }
    applied
}

/// Asks rust_analyzer_rename, again while it answers anything but the edits; returns its answer.
fn rename(bridge: &mut common::Mcp, file: &Path, line: u32, character: u32, to: &str) -> String {
    let began = Instant::now();
    loop {
        let said = call(
            bridge,
            "rust_analyzer_rename",
            json!({"file_path": file, "line": line, "character": character, "new_name": to}),
        );
        if said.starts_with('{') || began.elapsed() > Duration::from_secs(300) {
            return said;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[test]
#[ignore = "a trial, not a proof: run with --ignored on the installed composition"]
fn the_trial_bridge_renames_and_the_edits_apply() {
    let ws = workspace("trial");
    let (mut bridge, took) = common::Mcp::start(trial_bridge(&ws), &ws);
    eprintln!("trial: initialize answered in {took:?}");
    let listed = bridge.ask("tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    eprintln!("trial: tools {names:?}");
    let began = Instant::now();
    let said = rename(&mut bridge, &ws.join("src/plan.rs"), 0, 7, "read_plan");
    eprintln!(
        "trial: rename answered after {:?}, {} bytes, applied:false - the call changed no file",
        began.elapsed(),
        said.len()
    );
    let answer: Value = serde_json::from_str(&said).expect("JSON");
    assert_eq!(answer["applied"], false, "the call itself changes no file");
    let edits = apply(&said);
    let read = |p: &str| std::fs::read_to_string(ws.join(p)).expect("file");
    assert!(read("src/plan.rs").contains("pub fn read_plan("));
    assert!(read("src/lib.rs").contains("use plan::read_plan;"));
    assert!(read("src/lib.rs").contains("(\"é\".len() + read_plan(text), part::read(text))"));
    assert!(
        read("src/part.rs").contains("pub fn read("),
        "the other read is left as it was"
    );
    let checked = Command::new("cargo")
        .args(["check", "--quiet"])
        .current_dir(&ws)
        .env("CARGO_TARGET_DIR", ws.join("target"))
        .status()
        .expect("cargo");
    assert!(
        checked.success(),
        "cargo check after applying {edits} edits"
    );
    eprintln!("trial: applying {edits} edits by byte range left the workspace compiling");
}

#[test]
#[ignore = "a trial, not a proof: run with --ignored on the installed composition"]
fn the_trial_bridge_renames_from_fresh_text_after_an_edit() {
    let ws = workspace("trial-fresh");
    let file = ws.join("src/plan.rs");
    let (mut bridge, _) = common::Mcp::start(trial_bridge(&ws), &ws);
    let began = Instant::now();
    while !call(
        &mut bridge,
        "rust_analyzer_hover",
        json!({"file_path": file, "line": 0, "character": 7}),
    )
    .contains("read")
    {
        assert!(began.elapsed() < Duration::from_secs(300), "never ready");
        std::thread::sleep(Duration::from_secs(2));
    }
    let edited = "// added on disk\n// and another line\npub fn read(text: &str) -> usize {\n    text.len()\n}\n";
    std::fs::write(&file, edited).expect("edit on disk");
    let said = rename(&mut bridge, &file, 2, 7, "read_plan");
    let answer: Value = serde_json::from_str(&said).unwrap_or_else(|_| panic!("not JSON: {said}"));
    let change = answer["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .find(|c| {
            c["file"]
                .as_str()
                .is_some_and(|f| f.ends_with("src/plan.rs"))
        })
        .expect("a change in plan.rs");
    let first = &change["edits"][0];
    eprintln!(
        "trial: after an edit on disk the rename's first edit is at line {} byte_range {}",
        first["line"], first["byte_range"]
    );
    assert_eq!(
        first["line"], 2,
        "it renamed against the edited text: {first}"
    );
}

#[test]
#[ignore = "a trial, not a proof: run with --ignored on the installed composition"]
fn the_trial_bridge_ends_with_its_input() {
    let ws = workspace("trial-ends");
    let (mut bridge, _) = common::Mcp::start(trial_bridge(&ws), &ws);
    // rust-analyzer starts with the first request, not with the bridge: ask once, then take the family.
    call(
        &mut bridge,
        "rust_analyzer_hover",
        json!({"file_path": ws.join("src/plan.rs"), "line": 0, "character": 7}),
    );
    std::thread::sleep(Duration::from_secs(3));
    let family = common::family(bridge.child.id());
    eprintln!("trial: process family before closing: {family:?}");
    bridge.close_input();
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(15) && family.iter().any(|p| common::alive(*p)) {
        std::thread::sleep(Duration::from_millis(200));
    }
    let left: Vec<u32> = family
        .iter()
        .copied()
        .filter(|p| common::alive(*p))
        .collect();
    eprintln!("trial: still running 15 s after the input closed: {left:?}");
    for pid in &left {
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }
    assert!(
        family.len() > 1,
        "the trial bridge started a language server: {family:?}"
    );
    assert!(left.is_empty());
}
