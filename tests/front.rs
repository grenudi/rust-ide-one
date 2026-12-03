//! Proofs of the lazy front (item rust-ide-bridge-lazy-per-call): a session in a folder with no Rust project starts no
//! bridge and no rust-analyzer; a session that works on a project elsewhere - by a file path in a tool call - gets
//! rename and references from a bridge started for that project then; the front's tool list is the bridge's own;
//! an idle bridge is stopped; what each bridge held is recorded; the session's end ends everything.

mod common;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn front(log: &Path) -> Command {
    let mut command = Command::new(common::installed().join("bin/rust-ide-front"));
    command.env("RUST_IDE_FRONT_MEMORY_LOG", log);
    command
}

/// A workspace for a session to enter, apart from the folder the session itself started in.
fn session_and_project(name: &str) -> (PathBuf, PathBuf) {
    let project = common::lint_workspace(name);
    let session = project.with_file_name(format!("session-plain-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&session).expect("a folder with no Cargo project, beside the project");
    (session, project)
}

fn names_of(listed: &serde_json::Value) -> Vec<String> {
    listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect()
}

#[test]
fn a_session_in_a_folder_with_no_rust_project_starts_nothing() {
    let (session, project) = session_and_project("front-none");
    let (mut front, took) = common::Mcp::start(front(&project.join("mem.jsonl")), &session);
    let listed = front.ask("tools/list", json!({}));
    assert_eq!(names_of(&listed).len(), 6);
    let by_name = front.ask(
        "tools/call",
        json!({"name": "references", "arguments": {"symbolName": "anything"}}),
    );
    assert_eq!(
        by_name["result"]["isError"], true,
        "no Rust project known: refused in words"
    );
    assert_eq!(
        common::family(front.child.id()),
        vec![front.child.id()],
        "the front alone: no bridge, no rust-analyzer"
    );
    assert!(
        took < Duration::from_secs(2),
        "answered initialize after {took:?}"
    );
}

#[test]
fn working_on_a_project_elsewhere_starts_its_bridge_and_renames() {
    let (session, project) = session_and_project("front-rename");
    let file = project.join("src/lib.rs");
    let (mut front, _) = common::Mcp::start(front(&project.join("mem.jsonl")), &session);
    let began = Instant::now();
    let said = loop {
        let answer = front.ask(
            "tools/call",
            json!({"name": "rename_symbol", "arguments": {"filePath": file, "line": 1, "column": 8, "newName": "length_of"}}),
        );
        let text = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let loading = text.contains("No references found")
            || text.contains("content modified")
            || text.is_empty();
        if !loading || began.elapsed() > Duration::from_secs(300) {
            break text;
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    assert!(said.starts_with("Successfully renamed"), "{said}");
    assert!(std::fs::read_to_string(&file)
        .expect("file")
        .contains("pub fn length_of("));
    assert!(
        common::family(front.child.id()).len() > 2,
        "the front started a bridge and its rust-analyzer"
    );
    let refs = front.ask(
        "tools/call",
        json!({"name": "references", "arguments": {"symbolName": "length_of"}}),
    );
    assert_ne!(
        refs["result"]["isError"], true,
        "a call by name goes to the project last worked in: {refs}"
    );
}

#[test]
fn the_fronts_tools_are_the_bridges_own() {
    let ws = common::lint_workspace("front-tools");
    let (mut bridge, _) = common::Mcp::start(common::bridge(&ws), &ws);
    let real = bridge.ask("tools/list", json!({}));
    let ours: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/bridge-tools.json")).expect("fixture");
    assert_eq!(
        real["result"], ours,
        "the bridge's tool list changed: capture tests/fixtures/bridge-tools.json again"
    );
}

#[test]
fn the_sessions_end_ends_the_bridge_and_records_what_it_held() {
    let (session, project) = session_and_project("front-end");
    let log = project.join("mem.jsonl");
    let (mut front, _) = common::Mcp::start(front(&log), &session);
    let began = Instant::now();
    while front
        .ask("tools/call", json!({"name": "hover", "arguments": {"filePath": project.join("src/lib.rs"), "line": 1, "column": 8}}))["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .is_empty()
    {
        assert!(began.elapsed() < Duration::from_secs(300), "never answered");
        std::thread::sleep(Duration::from_secs(2));
    }
    let family = common::family(front.child.id());
    assert!(family.len() > 2);
    std::thread::sleep(Duration::from_secs(21));
    front.close_input();
    let ended = Instant::now();
    while ended.elapsed() < Duration::from_secs(20) && family.iter().any(|p| common::alive(*p)) {
        std::thread::sleep(Duration::from_millis(200));
    }
    let left: Vec<u32> = family
        .iter()
        .copied()
        .filter(|p| common::alive(*p))
        .collect();
    assert!(
        left.is_empty(),
        "still running after the session ended: {left:?}"
    );
    let lines: Vec<serde_json::Value> = std::fs::read_to_string(&log)
        .expect("a memory log")
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect();
    let whys: Vec<&str> = lines.iter().filter_map(|l| l["why"].as_str()).collect();
    assert!(
        whys.contains(&"after start") && whys.contains(&"session ended"),
        "{whys:?}"
    );
    assert!(
        lines
            .iter()
            .all(|l| l["peak_resident_mib"].as_u64().unwrap_or(0) > 50
                && l["processes"].as_u64().unwrap_or(0) >= 2),
        "{lines:?}"
    );
}

#[test]
fn an_idle_bridge_is_stopped() {
    let (session, project) = session_and_project("front-idle");
    let mut command = front(&project.join("mem.jsonl"));
    command.env("RUST_IDE_FRONT_IDLE_MINUTES", "1");
    let (mut front, _) = common::Mcp::start(command, &session);
    front.ask("tools/call", json!({"name": "hover", "arguments": {"filePath": project.join("src/lib.rs"), "line": 1, "column": 8}}));
    assert!(
        common::family(front.child.id()).len() > 1,
        "the bridge started"
    );
    let began = Instant::now();
    while common::family(front.child.id()).len() > 1 && began.elapsed() < Duration::from_secs(150) {
        std::thread::sleep(Duration::from_secs(2));
    }
    assert_eq!(
        common::family(front.child.id()),
        vec![front.child.id()],
        "the idle bridge and its rust-analyzer are gone, the front stays"
    );
}

/// The scenario of the brief, on a real workspace: a session that starts in /home/mll (no Cargo project there)
/// starts nothing; entering a worktree of another repository by a file path gets references and hover from a bridge
/// started for that project. FRONT_REAL_FILE is a Rust file in it, LINE and COLUMN a symbol (a detached read worktree
/// is fine: nothing is renamed).
#[test]
#[ignore = "names a real workspace: FRONT_REAL_FILE, FRONT_REAL_LINE, FRONT_REAL_COLUMN"]
fn a_session_in_home_enters_a_real_worktree() {
    let file = PathBuf::from(std::env::var("FRONT_REAL_FILE").expect("FRONT_REAL_FILE"));
    let at = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .expect(name)
    };
    let home = PathBuf::from(std::env::var("HOME").expect("HOME"));
    let log = common::lint_workspace("front-real").join("mem.jsonl");
    let (mut front, _) = common::Mcp::start(front(&log), &home);
    assert_eq!(
        common::family(front.child.id()),
        vec![front.child.id()],
        "in /home/mll: nothing started"
    );
    let began = Instant::now();
    let hover = loop {
        let answer = front.ask(
            "tools/call",
            json!({"name": "hover", "arguments": {"filePath": file, "line": at("FRONT_REAL_LINE"), "column": at("FRONT_REAL_COLUMN")}}),
        );
        let text = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if (!text.is_empty() && !text.contains("No hover") && !text.contains("content modified"))
            || began.elapsed() > Duration::from_secs(600)
        {
            break text;
        }
        std::thread::sleep(Duration::from_secs(3));
    };
    assert!(!hover.is_empty() && !hover.contains("No hover"), "{hover}");
    eprintln!(
        "front-real: hover answered after {:?}: {}",
        began.elapsed(),
        hover.chars().take(120).collect::<String>()
    );
    let refs = front.ask(
        "tools/call",
        json!({"name": "references", "arguments": {"symbolName": "after_scripts"}}),
    );
    let text = refs["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    eprintln!(
        "front-real: references: {}",
        text.chars().take(200).collect::<String>()
    );
    assert_ne!(refs["result"]["isError"], true, "{refs}");
    assert!(
        common::family(front.child.id()).len() > 2,
        "a bridge and its rust-analyzer run for the project"
    );
}

#[test]
fn a_front_that_is_killed_leaves_no_bridge_behind() {
    let (session, project) = session_and_project("front-kill");
    let (mut front, _) = common::Mcp::start(front(&project.join("mem.jsonl")), &session);
    let began = Instant::now();
    while front
        .ask("tools/call", json!({"name": "hover", "arguments": {"filePath": project.join("src/lib.rs"), "line": 1, "column": 8}}))["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .is_empty()
    {
        assert!(began.elapsed() < Duration::from_secs(300), "never answered");
        std::thread::sleep(Duration::from_secs(2));
    }
    let family = common::family(front.child.id());
    assert!(family.len() > 2, "a bridge runs");
    let front_pid = front.child.id();
    Command::new("kill")
        .arg("-KILL")
        .arg(front_pid.to_string())
        .status()
        .expect("kill");
    let killed = Instant::now();
    while killed.elapsed() < Duration::from_secs(20)
        && family.iter().any(|p| *p != front_pid && common::alive(*p))
    {
        std::thread::sleep(Duration::from_millis(200));
    }
    let left: Vec<u32> = family
        .iter()
        .copied()
        .filter(|p| *p != front_pid && common::alive(*p))
        .collect();
    assert!(
        left.is_empty(),
        "the bridge outlived its killed front: {left:?}"
    );
}
